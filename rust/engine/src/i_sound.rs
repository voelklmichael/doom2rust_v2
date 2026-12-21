//! Sound/music backend stub: tracks channels without mixing (C: i_sound.c).
use crate::game::GameState;
#[allow(unused_imports)]
use crate::prelude::*;
use crate::types::*;
// The port has no sound or music backend: in the C code `sound_module`/`music_module` were always NULL,
// so every entry point below was a no-op returning 0/false/NULL. They are kept so the callers in
// `s_sound.rs` stay unchanged until a real backend exists.
pub fn I_InitSound(_g: &mut GameState, _use_sfx_prefix: bool) {}
pub fn I_ShutdownSound(_g: &mut GameState) {}
pub fn I_GetSfxLumpNum(_g: &mut GameState, _sfxinfo: usize) -> i32 {
    0
}
pub fn I_UpdateSound(_g: &mut GameState) {}
pub fn I_UpdateSoundParams(_g: &mut GameState, _channel: i32, _vol: i32, _sep: i32) {}
pub fn I_StartSound(
    _g: &mut GameState,
    _sfxinfo: usize,
    _channel: i32,
    _vol: i32,
    _sep: i32,
) -> i32 {
    0
}
pub fn I_StopSound(_g: &mut GameState, _channel: i32) {}
pub fn I_SoundIsPlaying(_g: &mut GameState, _channel: i32) -> bool {
    false
}
pub fn I_PrecacheSounds(_g: &mut GameState, _num_sounds: i32) {}
pub fn I_InitMusic(_g: &mut GameState) {}
pub fn I_ShutdownMusic() {}
pub fn I_SetMusicVolume(_g: &mut GameState, _volume: i32) {}
pub fn I_PauseSong(_g: &mut GameState) {}
pub fn I_ResumeSong(_g: &mut GameState) {}
pub fn I_RegisterSong(_g: &mut GameState, _data: &[u8]) -> usize {
    0
}
pub fn I_UnRegisterSong(_g: &mut GameState, _handle: usize) {}
pub fn I_PlaySong(_g: &mut GameState, _handle: usize, _looping: bool) {}
pub fn I_StopSong(_g: &mut GameState) {}
pub fn I_MusicIsPlaying(_g: &mut GameState) -> bool {
    false
}

pub struct ISoundState {
    pub snd_samplerate: i32,
    pub snd_cachesize: i32,
    pub snd_maxslicetime_ms: i32,
    pub snd_musicdevice: i32,
    pub snd_sfxdevice: i32,
    pub snd_sbport: i32,
    pub snd_sbirq: i32,
    pub snd_sbdma: i32,
    pub snd_mport: i32,
}
impl ISoundState {
    pub const fn new() -> Self {
        Self {
            snd_samplerate: 44100,
            snd_cachesize: 64 * 1024 * 1024,
            snd_maxslicetime_ms: 28,
            snd_musicdevice: SNDDEVICE_SB as i32,
            snd_sfxdevice: SNDDEVICE_SB as i32,
            snd_sbport: 0,
            snd_sbirq: 0,
            snd_sbdma: 0,
            snd_mport: 0,
        }
    }
}

impl Default for ISoundState {
    fn default() -> Self {
        Self::new()
    }
}
