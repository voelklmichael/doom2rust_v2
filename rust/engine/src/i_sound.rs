//! Sound/music backend stub: tracks channels without mixing (C: i_sound.c).
use crate::game::GameState;
use crate::host::SoundCmd;
use crate::prelude::*;
use crate::sim::Sim;
use crate::types::*;
use crate::w_wad::{check_num_for_name, lump_vec};
/// Lump number of the `DS*` lump of sound `sfxinfo` (following its link), -1 if the WAD has none.
pub fn get_sfx_lump_num(g: &mut Sim, sfxinfo: usize) -> Option<usize> {
    let src = g.sounds.s_sfx[sfxinfo].link.unwrap_or(sfxinfo);
    let name = g.sounds.s_sfx[src].name;
    let len = name.iter().position(|&c| c == 0).unwrap_or(name.len());
    let lump = format!("ds{}", String::from_utf8_lossy(&name[..len]));
    check_num_for_name(g.w_wad, &lump)
}
pub fn update_sound_params(g: &mut GameState, channel: usize, vol: i32, sep: i32) {
    g.host.sound(SoundCmd::UpdateSfx { channel, vol, sep });
}
/// Starts the sound on `channel`; the handle is the channel number.
pub fn i_start_sound(g: &mut Sim, sfxinfo: usize, channel: usize, vol: i32, sep: i32) -> usize {
    let lump = g.sounds.s_sfx[sfxinfo].lumpnum;
    if let Some(lump) = lump {
        let data = lump_vec(g.w_wad, lump);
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
pub fn i_stop_sound(g: &mut Sim, channel: usize) {
    g.host.sound(SoundCmd::StopSfx { channel });
}
pub fn sound_is_playing(g: &mut Sim, channel: usize) -> bool {
    g.host.sfx_playing(channel)
}
pub fn init_music(g: &mut GameState) {
    if check_num_for_name(&g.w_wad, "GENMIDI").is_some() {
        let genmidi = crate::w_wad::lump_vec_name(&g.w_wad, "GENMIDI");
        g.host.sound(SoundCmd::InitMusic { genmidi: &genmidi });
    }
}
pub fn shutdown_music() {}
pub fn i_set_music_volume(g: &mut GameState, volume: i32) {
    g.host.sound(SoundCmd::SetMusicVolume(volume));
}
pub fn pause_song(g: &mut GameState) {
    g.host.sound(SoundCmd::PauseSong);
}
pub fn resume_song(g: &mut Sim) {
    g.host.sound(SoundCmd::ResumeSong);
}
/// Keeps the MUS data until the song is played; the handle is always 1.
pub fn register_song(g: &mut Sim, data: &[u8]) -> usize {
    g.i_sound.song = data.to_vec();
    1
}
pub fn un_register_song(g: &mut Sim) {
    g.i_sound.song = Vec::new();
}
pub fn play_song(g: &mut Sim, looping: bool) {
    let data = core::mem::take(&mut g.i_sound.song);
    g.host.sound(SoundCmd::PlaySong {
        data: &data,
        looping,
    });
    g.i_sound.song = data;
}
pub fn stop_song(g: &mut Sim) {
    g.host.sound(SoundCmd::StopSong);
}
pub struct SongState {
    pub song: Vec<u8>,
}
impl SongState {
    pub const fn new() -> Self {
        Self { song: Vec::new() }
    }
}

pub const SND_MUSICDEVICE: i32 = Snddevice::Sb as i32;
