//! Sound effect mixer: DMX (`DS*`) lumps, 8-bit unsigned mono, mixed on up to 16 channels.
use alloc::collections::BTreeMap;
use alloc::sync::Arc;
use alloc::vec::Vec;

const MAX_CHANNELS: usize = 16;

struct Sound {
    rate: u32,
    samples: Vec<u8>,
}

#[derive(Clone)]
struct Voice {
    sound: Arc<Sound>,
    /// position in 16.16 fixed point source samples
    pos: u64,
    step: u64,
    left: i32,
    right: i32,
}

pub struct SfxMixer {
    out_rate: u32,
    cache: BTreeMap<i32, Arc<Sound>>,
    voices: [Option<Voice>; MAX_CHANNELS],
}

/// Doom's volume/separation to left/right gain (0..=127 each), like the original mixer.
fn gains(vol: i32, sep: i32) -> (i32, i32) {
    let vol = vol.clamp(0, 127);
    let sep = sep.clamp(0, 254) + 1;
    let left = vol - ((vol * sep * sep) >> 16);
    let r = sep - 257;
    let right = vol - ((vol * r * r) >> 16);
    (left.clamp(0, 127), right.clamp(0, 127))
}

fn parse(data: &[u8]) -> Option<Sound> {
    if data.len() < 8 || data[0] != 3 || data[1] != 0 {
        return None;
    }
    let rate = u16::from_le_bytes([data[2], data[3]]) as u32;
    let len = u32::from_le_bytes([data[4], data[5], data[6], data[7]]) as usize;
    if len < 32 || data.len() < 8 + len || rate == 0 {
        return None;
    }
    // 16 bytes of padding on both sides of the samples
    Some(Sound {
        rate,
        samples: data[8 + 16..8 + len - 16].to_vec(),
    })
}

impl SfxMixer {
    pub fn new(out_rate: u32) -> Self {
        SfxMixer {
            out_rate,
            cache: BTreeMap::new(),
            voices: Default::default(),
        }
    }

    pub fn start(&mut self, channel: i32, lump: i32, data: &[u8], vol: i32, sep: i32) {
        let Some(slot) = usize::try_from(channel).ok().filter(|&c| c < MAX_CHANNELS) else {
            return;
        };
        let sound = match self.cache.get(&lump) {
            Some(s) => s.clone(),
            None => {
                let Some(s) = parse(data) else {
                    return;
                };
                let s = Arc::new(s);
                self.cache.insert(lump, s.clone());
                s
            }
        };
        let (left, right) = gains(vol, sep);
        let step = ((sound.rate as u64) << 16) / self.out_rate as u64;
        self.voices[slot] = Some(Voice {
            sound,
            pos: 0,
            step,
            left,
            right,
        });
    }

    pub fn update(&mut self, channel: i32, vol: i32, sep: i32) {
        if let Some(Some(v)) = usize::try_from(channel)
            .ok()
            .and_then(|c| self.voices.get_mut(c))
        {
            let (l, r) = gains(vol, sep);
            v.left = l;
            v.right = r;
        }
    }

    pub fn stop(&mut self, channel: i32) {
        if let Some(v) = usize::try_from(channel)
            .ok()
            .and_then(|c| self.voices.get_mut(c))
        {
            *v = None;
        }
    }

    pub fn playing(&self, channel: i32) -> bool {
        usize::try_from(channel)
            .ok()
            .and_then(|c| self.voices.get(c))
            .is_some_and(|v| v.is_some())
    }

    pub fn next_frame(&mut self) -> (i32, i32) {
        let (mut l, mut r) = (0i32, 0i32);
        for slot in self.voices.iter_mut() {
            let Some(v) = slot else { continue };
            let i = (v.pos >> 16) as usize;
            let Some(&s0) = v.sound.samples.get(i) else {
                *slot = None;
                continue;
            };
            let s1 = v.sound.samples.get(i + 1).copied().unwrap_or(s0);
            let frac = (v.pos & 0xffff) as i32;
            let s = (s0 as i32 - 128) * (65536 - frac) + (s1 as i32 - 128) * frac; // 8.16 signed
            let s = s >> 8; // 16-bit range
            l += s * v.left / 127 / 2;
            r += s * v.right / 127 / 2;
            v.pos += v.step;
        }
        (l, r)
    }
}
