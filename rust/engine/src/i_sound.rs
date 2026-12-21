//! Sound/music backend stub: tracks channels without mixing (C: i_sound.c).
use crate::game::GameState;
use crate::host::SoundCmd;
#[allow(unused_imports)]
use crate::prelude::*;
use crate::types::*;
use crate::w_wad::{W_CheckNumForName, W_LumpVec};
pub fn I_InitSound(_g: &mut GameState, _use_sfx_prefix: bool) {}
pub fn I_ShutdownSound(_g: &mut GameState) {}
/// Lump number of the `DS*` lump of sound `sfxinfo` (following its link), -1 if the WAD has none.
pub fn I_GetSfxLumpNum(g: &mut GameState, sfxinfo: usize) -> i32 {
    let src = g.sounds.S_sfx[sfxinfo].link.unwrap_or(sfxinfo);
    let name = g.sounds.S_sfx[src].name;
    let len = name.iter().position(|&c| c == 0).unwrap_or(name.len());
    let lump = format!("ds{}", String::from_utf8_lossy(&name[..len]));
    W_CheckNumForName(g, &lump)
}
pub fn I_UpdateSound(_g: &mut GameState) {}
pub fn I_UpdateSoundParams(g: &mut GameState, channel: i32, vol: i32, sep: i32) {
    g.host.sound(SoundCmd::UpdateSfx { channel, vol, sep });
}
/// Starts the sound on `channel`; the handle is the channel number.
pub fn I_StartSound(g: &mut GameState, sfxinfo: usize, channel: i32, vol: i32, sep: i32) -> i32 {
    let lump = g.sounds.S_sfx[sfxinfo].lumpnum;
    if lump >= 0 {
        let data = W_LumpVec(g, lump);
        g.host.sound(SoundCmd::StartSfx {
            channel,
            lump,
            data: &data,
            vol,
            sep,
        });
    }
    channel
}
pub fn I_StopSound(g: &mut GameState, channel: i32) {
    g.host.sound(SoundCmd::StopSfx { channel });
}
pub fn I_SoundIsPlaying(g: &mut GameState, channel: i32) -> bool {
    g.host.sfx_playing(channel)
}
pub fn I_PrecacheSounds(_g: &mut GameState, _num_sounds: i32) {}
pub fn I_InitMusic(g: &mut GameState) {
    if W_CheckNumForName(g, "GENMIDI") >= 0 {
        let genmidi = crate::w_wad::W_LumpVecName(g, "GENMIDI");
        g.host.sound(SoundCmd::InitMusic { genmidi: &genmidi });
    }
}
pub fn I_ShutdownMusic() {}
pub fn I_SetMusicVolume(g: &mut GameState, volume: i32) {
    g.host.sound(SoundCmd::SetMusicVolume(volume));
}
pub fn I_PauseSong(g: &mut GameState) {
    g.host.sound(SoundCmd::PauseSong);
}
pub fn I_ResumeSong(g: &mut GameState) {
    g.host.sound(SoundCmd::ResumeSong);
}
/// Keeps the MUS data until the song is played; the handle is always 1.
pub fn I_RegisterSong(g: &mut GameState, data: &[u8]) -> usize {
    g.i_sound.song = data.to_vec();
    1
}
pub fn I_UnRegisterSong(g: &mut GameState, _handle: usize) {
    g.i_sound.song = Vec::new();
}
pub fn I_PlaySong(g: &mut GameState, _handle: usize, looping: bool) {
    let data = core::mem::take(&mut g.i_sound.song);
    g.host.sound(SoundCmd::PlaySong {
        data: &data,
        looping,
    });
    g.i_sound.song = data;
}
pub fn I_StopSong(g: &mut GameState) {
    g.host.sound(SoundCmd::StopSong);
}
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
    pub song: Vec<u8>,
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
            song: Vec::new(),
        }
    }
}

impl Default for ISoundState {
    fn default() -> Self {
        Self::new()
    }
}
