//! Audio backend for the engine's [`SoundCmd`]s: a software mixer for the sound effects and an
//! OPL2 (AdLib) music synthesizer built on `oplon` that plays the MUS lumps with the `GENMIDI` bank.
//!
//! `no_std` + `alloc`, no unsafe, so it runs everywhere (native audio callbacks, wasm).
//! Platform glue only has to call [`Audio::command`] for engine commands and
//! [`Audio::render`] to pull interleaved stereo `i16` samples.
#![no_std]
#![forbid(unsafe_code)]
extern crate alloc;

mod music;
mod sfx;

use alloc::vec::Vec;
use doom_engine::host::SoundCmd;

pub struct Audio {
    sfx: sfx::SfxMixer,
    music: music::MusicPlayer,
}

impl Audio {
    pub fn new(sample_rate: u32) -> Audio {
        Audio {
            sfx: sfx::SfxMixer::new(sample_rate),
            music: music::MusicPlayer::new(sample_rate),
        }
    }

    pub fn command(&mut self, cmd: SoundCmd) {
        match cmd {
            SoundCmd::InitMusic { genmidi } => self.music.set_instruments(genmidi),
            SoundCmd::StartSfx {
                channel,
                lump,
                data,
                vol,
                sep,
            } => self.sfx.start(channel, lump, data, vol, sep),
            SoundCmd::UpdateSfx { channel, vol, sep } => self.sfx.update(channel, vol, sep),
            SoundCmd::StopSfx { channel } => self.sfx.stop(channel),
            SoundCmd::PlaySong { data, looping } => self.music.play(data, looping),
            SoundCmd::StopSong => self.music.stop(),
            SoundCmd::PauseSong => self.music.set_paused(true),
            SoundCmd::ResumeSong => self.music.set_paused(false),
            SoundCmd::SetMusicVolume(v) => self.music.set_volume(v),
        }
    }

    /// Is the effect started on `channel` still playing?
    pub fn sfx_playing(&self, channel: usize) -> bool {
        self.sfx.playing(channel)
    }

    /// Fills `out` with interleaved stereo samples (`out.len()` is even).
    pub fn render(&mut self, out: &mut [i16]) {
        for frame in out.chunks_exact_mut(2) {
            let (ml, mr) = self.music.next_frame();
            let (sl, sr) = self.sfx.next_frame();
            frame[0] = (ml + sl).clamp(-32768, 32767) as i16;
            frame[1] = (mr + sr).clamp(-32768, 32767) as i16;
        }
    }

    /// Renders `frames` stereo frames into a new buffer (testing, offline export).
    pub fn render_vec(&mut self, frames: usize) -> Vec<i16> {
        let mut v = alloc::vec![0i16; frames * 2];
        self.render(&mut v);
        v
    }
}
