//! Sound/music backend stub: tracks channels without mixing (C: i_sound.c).
use crate::host::SoundCmd;
use crate::prelude::*;
use crate::sounds::SFX;
use crate::types::*;
/// Lump number of the `DS*` lump of sound `sfxinfo` (following its link), -1 if the WAD has none.
pub fn get_sfx_lump_num(w_wad: &crate::w_wad::Wad, sfxinfo: usize) -> Option<usize> {
    let src = SFX[sfxinfo].link.unwrap_or(sfxinfo);
    let lump = format!("ds{}", SFX[src].name);
    w_wad.check_num_for_name(&lump)
}
pub fn update_sound_params(host: &mut dyn crate::host::Host, channel: usize, vol: i32, sep: i32) {
    host.sound(SoundCmd::UpdateSfx { channel, vol, sep });
}
/// Starts the sound on `channel`; the handle is the channel number.
pub fn i_start_sound(
    sounds: &mut crate::sounds::SoundsState,
    w_wad: &mut crate::w_wad::Wad,
    host: &mut dyn crate::host::Host,
    sfxinfo: usize,
    channel: usize,
    vol: i32,
    sep: i32,
) -> usize {
    let lump = sounds.sfx_lumps[sfxinfo];
    if let Some(lump) = lump {
        let data = w_wad.lump_vec(lump);
        host.sound(SoundCmd::StartSfx {
            channel,
            lump,
            data: &data,
            vol,
            sep,
        });
    }
    channel
}
pub fn i_stop_sound(host: &mut dyn crate::host::Host, channel: usize) {
    host.sound(SoundCmd::StopSfx { channel });
}
pub fn sound_is_playing(host: &mut dyn crate::host::Host, channel: usize) -> bool {
    host.sfx_playing(channel)
}
pub fn init_music(w_wad: &mut crate::w_wad::Wad, host: &mut dyn crate::host::Host) {
    if w_wad.check_num_for_name("GENMIDI").is_some() {
        let genmidi = w_wad.lump_vec_name("GENMIDI");
        host.sound(SoundCmd::InitMusic { genmidi: &genmidi });
    }
}
pub fn shutdown_music() {}
pub fn i_set_music_volume(host: &mut dyn crate::host::Host, volume: i32) {
    host.sound(SoundCmd::SetMusicVolume(volume));
}
pub fn pause_song(host: &mut dyn crate::host::Host) {
    host.sound(SoundCmd::PauseSong);
}
pub fn resume_song(host: &mut dyn crate::host::Host) {
    host.sound(SoundCmd::ResumeSong);
}
/// Keeps the MUS data until the song is played; the handle is always 1.
pub fn register_song(i_sound: &mut crate::i_sound::SongState, data: &[u8]) -> usize {
    i_sound.song = data.to_vec();
    1
}
pub fn un_register_song(i_sound: &mut crate::i_sound::SongState) {
    i_sound.song = Vec::new();
}
pub fn play_song(
    i_sound: &mut crate::i_sound::SongState,
    host: &mut dyn crate::host::Host,
    looping: bool,
) {
    let data = core::mem::take(&mut i_sound.song);
    host.sound(SoundCmd::PlaySong {
        data: &data,
        looping,
    });
    i_sound.song = data;
}
pub fn stop_song(host: &mut dyn crate::host::Host) {
    host.sound(SoundCmd::StopSong);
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
