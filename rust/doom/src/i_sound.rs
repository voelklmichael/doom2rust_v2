use crate::types::*;
use crate::src::game::{GameState};
// The port has no sound or music backend: in the C code `sound_module`/`music_module` were always NULL,
// so every entry point below was a no-op returning 0/false/NULL. They are kept so the callers in
// `s_sound.rs` stay unchanged until a real backend exists.
pub fn I_InitSound(_g: &mut GameState, _use_sfx_prefix: boolean) {}
pub fn I_ShutdownSound(_g: &mut GameState) {}
pub fn I_GetSfxLumpNum(_g: &mut GameState, _sfxinfo: *mut sfxinfo_t) -> ::core::ffi::c_int {
    0 as ::core::ffi::c_int
}
pub fn I_UpdateSound(_g: &mut GameState) {}
pub fn I_UpdateSoundParams(
    _g: &mut GameState,
    _channel: ::core::ffi::c_int,
    _vol: ::core::ffi::c_int,
    _sep: ::core::ffi::c_int,
) {
}
pub fn I_StartSound(
    _g: &mut GameState,
    _sfxinfo: *mut sfxinfo_t,
    _channel: ::core::ffi::c_int,
    _vol: ::core::ffi::c_int,
    _sep: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    0 as ::core::ffi::c_int
}
pub fn I_StopSound(_g: &mut GameState, _channel: ::core::ffi::c_int) {}
pub fn I_SoundIsPlaying(_g: &mut GameState, _channel: ::core::ffi::c_int) -> boolean {
    false_0 as boolean
}
pub fn I_PrecacheSounds(_g: &mut GameState, _sounds: *mut sfxinfo_t, _num_sounds: ::core::ffi::c_int) {}
pub fn I_InitMusic(_g: &mut GameState) {}
pub fn I_ShutdownMusic() {}
pub fn I_SetMusicVolume(_g: &mut GameState, _volume: ::core::ffi::c_int) {}
pub fn I_PauseSong(_g: &mut GameState) {}
pub fn I_ResumeSong(_g: &mut GameState) {}
pub fn I_RegisterSong(
    _g: &mut GameState,
    _data: *mut ::core::ffi::c_void,
    _len: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_void {
    NULL
}
pub fn I_UnRegisterSong(_g: &mut GameState, _handle: *mut ::core::ffi::c_void) {}
pub fn I_PlaySong(_g: &mut GameState, _handle: *mut ::core::ffi::c_void, _looping: boolean) {}
pub fn I_StopSong(_g: &mut GameState) {}
pub fn I_MusicIsPlaying(_g: &mut GameState) -> boolean {
    false_0 as boolean
}

pub struct ISoundState {
    pub snd_samplerate: ::core::ffi::c_int,
    pub snd_cachesize: ::core::ffi::c_int,
    pub snd_maxslicetime_ms: ::core::ffi::c_int,
    pub snd_musicdevice: ::core::ffi::c_int,
    pub snd_sfxdevice: ::core::ffi::c_int,
    pub snd_sbport: ::core::ffi::c_int,
    pub snd_sbirq: ::core::ffi::c_int,
    pub snd_sbdma: ::core::ffi::c_int,
    pub snd_mport: ::core::ffi::c_int,
}
impl ISoundState {
    pub const fn new() -> Self {
        Self {
            snd_samplerate: 44100 as ::core::ffi::c_int,
            snd_cachesize: 64 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int,
            snd_maxslicetime_ms: 28 as ::core::ffi::c_int,
            snd_musicdevice: SNDDEVICE_SB as ::core::ffi::c_int,
            snd_sfxdevice: SNDDEVICE_SB as ::core::ffi::c_int,
            snd_sbport: 0 as ::core::ffi::c_int,
            snd_sbirq: 0 as ::core::ffi::c_int,
            snd_sbdma: 0 as ::core::ffi::c_int,
            snd_mport: 0 as ::core::ffi::c_int,
        }
    }
}
