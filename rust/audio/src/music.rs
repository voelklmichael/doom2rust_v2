//! MUS music player driving an OPL2 chip (`oplon`) with the `GENMIDI` instrument bank.
use alloc::vec::Vec;
use oplon::Opl2;

const MUS_TICK_HZ: u32 = 140;
const VOICES: usize = 9;
const NUM_INSTRS: usize = 175;
const INSTR_SIZE: usize = 36;
const OP_OFFSETS: [u8; VOICES] = [0, 1, 2, 8, 9, 10, 16, 17, 18];
/// 2^(i/12) * 1024
const SEMITONES: [u64; 13] = [
    1024, 1085, 1149, 1218, 1290, 1367, 1448, 1534, 1625, 1722, 1825, 1933, 2048,
];
const PERCUSSION: usize = 15;

#[derive(Clone, Copy, Default)]
struct Op {
    tremolo: u8,
    attack: u8,
    sustain: u8,
    waveform: u8,
    scale: u8,
    level: u8,
}

#[derive(Clone, Copy, Default)]
struct InstrVoice {
    modulator: Op,
    feedback: u8,
    carrier: Op,
    base_note_offset: i16,
}

#[derive(Clone, Copy, Default)]
struct Instr {
    flags: u16,
    fixed_note: u8,
    voices: [InstrVoice; 2],
}

fn parse_op(b: &[u8]) -> Op {
    Op {
        tremolo: b[0],
        attack: b[1],
        sustain: b[2],
        waveform: b[3],
        scale: b[4],
        level: b[5],
    }
}

fn parse_voice(b: &[u8]) -> InstrVoice {
    InstrVoice {
        modulator: parse_op(&b[0..6]),
        feedback: b[6],
        carrier: parse_op(&b[7..13]),
        base_note_offset: i16::from_le_bytes([b[14], b[15]]),
    }
}

fn parse_genmidi(data: &[u8]) -> Vec<Instr> {
    if data.len() < 8 + NUM_INSTRS * INSTR_SIZE || &data[..8] != b"#OPL_II#" {
        return Vec::new();
    }
    (0..NUM_INSTRS)
        .map(|i| {
            let b = &data[8 + i * INSTR_SIZE..8 + (i + 1) * INSTR_SIZE];
            Instr {
                flags: u16::from_le_bytes([b[0], b[1]]),
                fixed_note: b[3],
                voices: [parse_voice(&b[4..20]), parse_voice(&b[20..36])],
            }
        })
        .collect()
}

#[derive(Clone, Copy)]
struct Channel {
    instrument: u8,
    volume: u8,
    velocity: u8,
    pan: u8,
    /// pitch bend, 128 = centre
    bend: u8,
}

impl Channel {
    const fn new() -> Self {
        Channel {
            instrument: 0,
            volume: 100,
            velocity: 100,
            pan: 64,
            bend: 128,
        }
    }
}

#[derive(Clone, Copy)]
struct Voice {
    /// (MUS channel, note); None = free
    owner: Option<(u8, u8)>,
    instr: Instr,
    sub: usize,
    velocity: u8,
    age: u32,
    /// note used for the frequency (after fixed pitch / base note offset)
    pitch_note: i32,
    keyed: bool,
}

pub struct MusicPlayer {
    opl: Opl2,
    rate: u32,
    instrs: Vec<Instr>,
    score: Vec<u8>,
    score_pos: usize,
    looping: bool,
    playing: bool,
    paused: bool,
    delay_ticks: u32,
    /// fractional tick accumulator in output samples scaled by 140
    tick_acc: u32,
    channels: [Channel; 16],
    voices: [Voice; VOICES],
    age: u32,
    volume: i32,
}

impl MusicPlayer {
    pub fn new(rate: u32) -> Self {
        let mut p = MusicPlayer {
            opl: Opl2::new(rate),
            rate,
            instrs: Vec::new(),
            score: Vec::new(),
            score_pos: 0,
            looping: false,
            playing: false,
            paused: false,
            delay_ticks: 0,
            tick_acc: 0,
            channels: [Channel::new(); 16],
            voices: [Voice {
                owner: None,
                instr: Instr::default(),
                sub: 0,
                velocity: 0,
                age: 0,
                pitch_note: 0,
                keyed: false,
            }; VOICES],
            age: 0,
            volume: 127,
        };
        p.reset_chip();
        p
    }

    fn reset_chip(&mut self) {
        self.opl = Opl2::new(self.rate);
        self.opl.write_reg(0x01, 0x20); // enable waveform select
        self.opl.write_reg(0xBD, 0x00);
        for v in &mut self.voices {
            v.owner = None;
            v.keyed = false;
        }
    }

    pub fn set_instruments(&mut self, genmidi: &[u8]) {
        self.instrs = parse_genmidi(genmidi);
    }

    pub fn set_volume(&mut self, v: i32) {
        self.volume = v.clamp(0, 127);
    }

    pub fn set_paused(&mut self, p: bool) {
        self.paused = p;
    }

    pub fn stop(&mut self) {
        self.playing = false;
        self.reset_chip();
    }

    pub fn play(&mut self, mus: &[u8], looping: bool) {
        self.stop();
        // "MUS\x1a", score length, score start, ...
        if mus.len() < 16 || &mus[..3] != b"MUS" {
            return;
        }
        let len = u16::from_le_bytes([mus[4], mus[5]]) as usize;
        let start = u16::from_le_bytes([mus[6], mus[7]]) as usize;
        if start >= mus.len() {
            return;
        }
        let end = (start + len).min(mus.len());
        self.score = mus[start..end].to_vec();
        self.score_pos = 0;
        self.looping = looping;
        self.channels = [Channel::new(); 16];
        self.delay_ticks = 0;
        self.tick_acc = 0;
        self.playing = true;
        self.paused = false;
    }

    pub fn next_frame(&mut self) -> (i32, i32) {
        if self.playing && !self.paused {
            self.tick_acc += MUS_TICK_HZ;
            while self.tick_acc >= self.rate {
                self.tick_acc -= self.rate;
                self.tick();
            }
        }
        if !self.playing && !self.opl.any_active() {
            return (0, 0);
        }
        let (l, r) = self.opl.render_frame();
        if self.paused {
            return (0, 0);
        }
        (l * self.volume / 127 * 3, r * self.volume / 127 * 3)
    }

    fn tick(&mut self) {
        if self.delay_ticks > 0 {
            self.delay_ticks -= 1;
            return;
        }
        while self.playing && self.delay_ticks == 0 {
            self.run_event();
        }
        if self.delay_ticks > 0 {
            self.delay_ticks -= 1;
        }
    }

    fn byte(&mut self) -> Option<u8> {
        let b = *self.score.get(self.score_pos)?;
        self.score_pos += 1;
        Some(b)
    }

    fn end_of_score(&mut self) {
        if self.looping {
            self.all_notes_off();
            self.score_pos = 0;
            // guard against an empty loop spinning forever
            self.delay_ticks = 1;
        } else {
            self.playing = false;
        }
    }

    fn run_event(&mut self) {
        let Some(ev) = self.byte() else {
            self.end_of_score();
            return;
        };
        let last = ev & 0x80 != 0;
        let kind = (ev >> 4) & 7;
        let ch = (ev & 15) as usize;
        match kind {
            0 => {
                let Some(n) = self.byte() else {
                    return self.end_of_score();
                };
                self.note_off(ch, n & 127);
            }
            1 => {
                let Some(n) = self.byte() else {
                    return self.end_of_score();
                };
                if n & 0x80 != 0 {
                    let Some(v) = self.byte() else {
                        return self.end_of_score();
                    };
                    self.channels[ch].velocity = v & 127;
                }
                self.note_on(ch, n & 127);
            }
            2 => {
                let Some(b) = self.byte() else {
                    return self.end_of_score();
                };
                self.channels[ch].bend = b;
                self.update_pitch(ch);
            }
            3 => {
                let Some(c) = self.byte() else {
                    return self.end_of_score();
                };
                if c == 10 || c == 11 {
                    self.channel_notes_off(ch);
                }
            }
            4 => {
                let (Some(c), Some(v)) = (self.byte(), self.byte()) else {
                    return self.end_of_score();
                };
                match c {
                    0 => self.channels[ch].instrument = v & 127,
                    3 => {
                        self.channels[ch].volume = v.min(127);
                        self.update_volume(ch);
                    }
                    4 => self.channels[ch].pan = v.min(127),
                    _ => {}
                }
            }
            6 => return self.end_of_score(),
            _ => {}
        }
        if last {
            let mut d: u32 = 0;
            loop {
                let Some(b) = self.byte() else {
                    return self.end_of_score();
                };
                d = d * 128 + (b & 127) as u32;
                if b & 0x80 == 0 {
                    break;
                }
            }
            self.delay_ticks = d;
        }
    }

    fn instrument_for(&self, ch: usize, note: u8) -> Option<Instr> {
        if ch == PERCUSSION {
            if !(35..=81).contains(&note) {
                return None;
            }
            self.instrs.get(128 + (note - 35) as usize).copied()
        } else {
            self.instrs
                .get(self.channels[ch].instrument as usize)
                .copied()
        }
    }

    fn all_notes_off(&mut self) {
        for i in 0..VOICES {
            self.release_voice(i);
        }
    }

    fn channel_notes_off(&mut self, ch: usize) {
        for i in 0..VOICES {
            if matches!(self.voices[i].owner, Some((c, _)) if c as usize == ch) {
                self.release_voice(i);
            }
        }
    }

    fn release_voice(&mut self, i: usize) {
        if self.voices[i].keyed {
            self.opl.write_reg(0xB0 + i as u8, self.b0_cache(i) & !0x20);
            self.voices[i].keyed = false;
        }
        self.voices[i].owner = None;
    }

    fn b0_cache(&self, i: usize) -> u8 {
        let (fnum, block) = self.freq_for(i);
        ((fnum >> 8) as u8 & 3) | (block << 2) | 0x20
    }

    fn note_off(&mut self, ch: usize, note: u8) {
        for i in 0..VOICES {
            if self.voices[i].owner == Some((ch as u8, note)) {
                self.release_voice(i);
            }
        }
    }

    fn alloc_voice(&mut self) -> usize {
        if let Some(i) = (0..VOICES).find(|&i| self.voices[i].owner.is_none()) {
            return i;
        }
        // steal the oldest
        let i = (0..VOICES).min_by_key(|&i| self.voices[i].age).unwrap_or(0);
        self.release_voice(i);
        i
    }

    fn note_on(&mut self, ch: usize, note: u8) {
        let Some(instr) = self.instrument_for(ch, note) else {
            return;
        };
        self.note_off(ch, note);
        let two = instr.flags & 4 != 0;
        let vel = self.channels[ch].velocity;
        for sub in 0..if two { 2 } else { 1 } {
            let i = self.alloc_voice();
            self.age += 1;
            let n = if instr.flags & 1 != 0 {
                instr.fixed_note
            } else {
                note
            };
            let pitch_note = n as i32 + instr.voices[sub].base_note_offset as i32;
            self.voices[i] = Voice {
                owner: Some((ch as u8, note)),
                instr,
                sub,
                velocity: vel,
                age: self.age,
                pitch_note,
                keyed: false,
            };
            self.program_voice(i);
            let (fnum, block) = self.freq_for(i);
            self.opl.write_reg(0xA0 + i as u8, fnum as u8);
            self.opl.write_reg(
                0xB0 + i as u8,
                ((fnum >> 8) as u8 & 3) | (block << 2) | 0x20,
            );
            self.voices[i].keyed = true;
        }
    }

    /// Loads the instrument's operators and levels into the OPL channel of voice `i`.
    fn program_voice(&mut self, i: usize) {
        let v = self.voices[i];
        let iv = v.instr.voices[v.sub];
        let c = i as u8;
        let m = OP_OFFSETS[i];
        let ca = m + 3;
        // key off first so the new patch starts cleanly
        self.opl.write_reg(0xB0 + c, 0);
        for (off, op) in [(m, iv.modulator), (ca, iv.carrier)] {
            self.opl.write_reg(0x20 + off, op.tremolo);
            self.opl.write_reg(0x60 + off, op.attack);
            self.opl.write_reg(0x80 + off, op.sustain);
            self.opl.write_reg(0xE0 + off, op.waveform);
        }
        self.opl.write_reg(0xC0 + c, iv.feedback | 0x30);
        self.apply_levels(i);
    }

    fn voice_volume(&self, i: usize) -> i32 {
        let v = &self.voices[i];
        let ch = v.owner.map_or(0, |(c, _)| c as usize);
        let vel = v.velocity as i32;
        let chv = self.channels[ch].volume as i32;
        let lin = vel * chv / 127;
        lin * lin / 127 // perceptual-ish curve
    }

    fn apply_levels(&mut self, i: usize) {
        let v = self.voices[i];
        let iv = v.instr.voices[v.sub];
        let vol = self.voice_volume(i);
        let atten = |level: u8| -> u8 {
            let base = (level & 0x3f) as i32;
            (base + (63 - 63 * vol / 127)).min(63) as u8
        };
        let m = OP_OFFSETS[i];
        let additive = iv.feedback & 1 != 0;
        let mod_level = if additive {
            atten(iv.modulator.level)
        } else {
            iv.modulator.level & 0x3f
        };
        self.opl
            .write_reg(0x40 + m, (iv.modulator.scale & 0xc0) | mod_level);
        self.opl.write_reg(
            0x40 + m + 3,
            (iv.carrier.scale & 0xc0) | atten(iv.carrier.level),
        );
    }

    fn update_volume(&mut self, ch: usize) {
        for i in 0..VOICES {
            if matches!(self.voices[i].owner, Some((c, _)) if c as usize == ch) {
                self.apply_levels(i);
            }
        }
    }

    fn update_pitch(&mut self, ch: usize) {
        for i in 0..VOICES {
            if matches!(self.voices[i].owner, Some((c, _)) if c as usize == ch) {
                let (fnum, block) = self.freq_for(i);
                self.opl.write_reg(0xA0 + i as u8, fnum as u8);
                let key = if self.voices[i].keyed { 0x20 } else { 0 };
                self.opl
                    .write_reg(0xB0 + i as u8, ((fnum >> 8) as u8 & 3) | (block << 2) | key);
            }
        }
    }

    /// OPL (f-number, block) for voice `i`, with the channel's pitch bend (+-2 semitones).
    fn freq_for(&self, i: usize) -> (u16, u8) {
        let v = &self.voices[i];
        let ch = v.owner.map_or(0, |(c, _)| c as usize);
        let bend = self.channels[ch].bend as i32 - 128; // -128..127
                                                        // pitch in 1/64 semitones
        let p = (v.pitch_note * 64 + bend).max(0) as u64;
        let semis = (p / 64) as usize;
        let frac = p % 64;
        let (oct, s) = (semis / 12, semis % 12);
        let a = SEMITONES[s];
        let b = SEMITONES[s + 1];
        let mult = a * 64 + (b - a) * frac; // 2^(s/12) * 1024 * 64
                                            // block 0, f-number x16 for MIDI note 0 (8.1758 Hz): 172.44 * 16
        let f0 = (2759u64 * mult << oct) >> 16;
        // the lowest block whose f-number (rounded to nearest) fits its 10 bits
        let rounded = |block: u8| (f0 + (8 << block)) >> (4 + block);
        let mut block = 0u8;
        while rounded(block) >= 1024 && block < 7 {
            block += 1;
        }
        let fnum = rounded(block);
        (fnum.min(1023) as u16, block)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a4_frequency_register() {
        let mut p = MusicPlayer::new(44100);
        p.voices[0].owner = Some((0, 69));
        p.voices[0].pitch_note = 69;
        // A4 = 440 Hz = fnum 580 at block 4
        assert_eq!(p.freq_for(0), (580, 4));
        p.voices[0].pitch_note = 0;
        let (f, b) = p.freq_for(0);
        assert!(f > 0 && b == 0, "{f} {b}");
    }
}
