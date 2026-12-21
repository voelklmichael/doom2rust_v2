//! Sound channels, positional volume and music selection (C: s_sound.c).
use crate::i_sound::{
    I_GetSfxLumpNum, I_PauseSong, I_PlaySong, I_PrecacheSounds, I_RegisterSong, I_ResumeSong,
    I_SetMusicVolume, I_ShutdownMusic, I_ShutdownSound, I_SoundIsPlaying, I_StartSound, I_StopSong,
    I_StopSound, I_UnRegisterSong, I_UpdateSound, I_UpdateSoundParams,
};
use crate::i_system::{I_AtExit, I_Error};
use crate::m_fixed::FixedMul;
#[allow(unused_imports)]
use crate::prelude::*;
use crate::types::SectorRef;
use crate::types::*;

use crate::game::GameState;
use crate::r_main::R_PointToAngle2;
use crate::w_wad::{W_GetNumForName, W_LumpVec, W_ReleaseLumpNum};
pub fn S_Init(g: &mut GameState, sfxVolume_0: i32, musicVolume_0: i32) {
    I_PrecacheSounds(g, NUMSFX as i32);
    S_SetSfxVolume(g, sfxVolume_0);
    S_SetMusicVolume(g, musicVolume_0);
    g.s_sound.channels = vec![
        channel_t {
            sfxinfo: None,
            origin: SoundOrigin::None,
            handle: 0
        };
        g.s_sound.snd_channels as usize
    ];
    g.s_sound.mus_paused = false;
    for sfx in g.sounds.S_sfx.iter_mut().take(NUMSFX as usize).skip(1) {
        sfx.usefulness = -1;
        sfx.lumpnum = -1;
    }
    I_AtExit(g, S_Shutdown, true);
}
pub fn S_Shutdown(g: &mut GameState) {
    I_ShutdownSound(g);
    I_ShutdownMusic();
}
fn S_StopChannel(g: &mut GameState, cnum: i32) {
    let c = g.s_sound.channels[cnum as usize];
    if let Some(sfx) = c.sfxinfo {
        if I_SoundIsPlaying(g, c.handle) {
            I_StopSound(g, c.handle);
        }
        g.sounds.S_sfx[sfx].usefulness -= 1;
        g.s_sound.channels[cnum as usize].sfxinfo = None;
    }
}
pub fn S_Start(g: &mut GameState) {
    let mut cnum: i32;
    let mnum: i32;
    cnum = 0;
    while cnum < g.s_sound.snd_channels {
        if g.s_sound.channels[cnum as usize].sfxinfo.is_some() {
            S_StopChannel(g, cnum);
        }
        cnum += 1;
    }
    g.s_sound.mus_paused = false;
    if g.doomstat.gamemode == commercial {
        mnum = mus_runnin as i32 + g.g_game.gamemap - 1;
    } else {
        let spmus: [i32; 9] = [
            mus_e3m4 as i32,
            mus_e3m2 as i32,
            mus_e3m3 as i32,
            mus_e1m5 as i32,
            mus_e2m7 as i32,
            mus_e2m4 as i32,
            mus_e2m6 as i32,
            mus_e2m5 as i32,
            mus_e1m9 as i32,
        ];
        if g.g_game.gameepisode < 4 {
            mnum = mus_e1m1 as i32 + (g.g_game.gameepisode - 1) * 9 + g.g_game.gamemap - 1;
        } else {
            mnum = spmus[(g.g_game.gamemap - 1) as usize];
        }
    }
    S_ChangeMusic(g, mnum, true_0);
}
pub fn S_StopSound(g: &mut GameState, origin: SoundOrigin) {
    for cnum in 0..g.s_sound.snd_channels {
        let c = g.s_sound.channels[cnum as usize];
        if c.sfxinfo.is_some() && c.origin == origin {
            S_StopChannel(g, cnum);
            break;
        }
    }
}
fn S_GetChannel(g: &mut GameState, origin: SoundOrigin, sfxinfo: usize) -> i32 {
    let mut cnum = 0;
    while cnum < g.s_sound.snd_channels {
        let c = g.s_sound.channels[cnum as usize];
        if c.sfxinfo.is_none() {
            break;
        }
        if origin != SoundOrigin::None && c.origin == origin {
            S_StopChannel(g, cnum);
            break;
        } else {
            cnum += 1;
        }
    }
    if cnum == g.s_sound.snd_channels {
        cnum = 0;
        while cnum < g.s_sound.snd_channels {
            let prio = g.sounds.S_sfx[g.s_sound.channels[cnum as usize]
                .sfxinfo
                .expect("all channels are in use")]
            .priority;
            if prio >= g.sounds.S_sfx[sfxinfo].priority {
                break;
            }
            cnum += 1;
        }
        if cnum == g.s_sound.snd_channels {
            return -1;
        } else {
            S_StopChannel(g, cnum);
        }
    }
    let c = &mut g.s_sound.channels[cnum as usize];
    c.sfxinfo = Some(sfxinfo);
    c.origin = origin;
    cnum
}
fn S_AdjustSoundParams(
    g: &mut GameState,
    listener: MobjRef,
    source: SoundOrigin,
    vol: &mut i32,
    sep: &mut i32,
) -> i32 {
    let listener = *g.p_tick.mobj(listener);
    let (sx, sy) = origin_xy(g, source);
    let mut approx_dist: fixed_t;

    let mut angle: angle_t;
    let adx: fixed_t = (listener.x - sx).wrapping_abs();
    let ady: fixed_t = (listener.y - sy).wrapping_abs();
    approx_dist = adx + ady - ((if adx < ady { adx } else { ady }) >> 1);
    if g.g_game.gamemap != 8 && approx_dist > S_CLIPPING_DIST {
        return 0;
    }
    angle = R_PointToAngle2(g, listener.x, listener.y, sx, sy);
    if angle > listener.angle {
        angle = angle.wrapping_sub(listener.angle);
    } else {
        angle = angle.wrapping_add((0xffffffff as angle_t).wrapping_sub(listener.angle));
    }
    angle >>= ANGLETOFINESHIFT;
    *sep =
        128 as fixed_t - (FixedMul(S_STEREO_SWING, g.tables.finesine[angle as usize]) >> FRACBITS);
    if approx_dist < S_CLOSE_DIST {
        *vol = g.s_sound.snd_SfxVolume;
    } else if g.g_game.gamemap == 8 {
        if approx_dist > S_CLIPPING_DIST {
            approx_dist = S_CLIPPING_DIST;
        }
        *vol = 15
            + (g.s_sound.snd_SfxVolume - 15) * ((S_CLIPPING_DIST - approx_dist) >> FRACBITS)
                / S_ATTENUATOR;
    } else {
        *vol =
            g.s_sound.snd_SfxVolume * ((S_CLIPPING_DIST - approx_dist) >> FRACBITS) / S_ATTENUATOR;
    }
    (*vol > 0) as i32
}
/// Where a sound comes from: nowhere (full volume, centred), a mobj, or a sector's sound origin.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
#[repr(u32)]
pub enum SoundOrigin {
    None,
    Mobj(MobjRef),
    Sector(usize),
}
impl SoundOrigin {
    pub fn mobj(m: MobjRef) -> SoundOrigin {
        if m.is_none() {
            SoundOrigin::None
        } else {
            SoundOrigin::Mobj(m)
        }
    }
    pub fn sector(sec: SectorRef) -> SoundOrigin {
        SoundOrigin::Sector(sec.0 as usize)
    }
}
fn origin_xy(g: &GameState, o: SoundOrigin) -> (fixed_t, fixed_t) {
    match o {
        SoundOrigin::None => (0, 0),
        SoundOrigin::Mobj(r) => {
            if !g.p_tick.alive(r) {
                (0, 0)
            } else {
                let m = g.p_tick.mobj(r);
                (m.x, m.y)
            }
        }
        SoundOrigin::Sector(i) => {
            let so = &g.p_setup.sectors[i].soundorg;
            (so.x, so.y)
        }
    }
}
/// `S_StartSound` without an origin (menus, intermission, HUD): always full volume, centred.
pub fn S_StartSoundNoOrigin(g: &mut GameState, sfx_id: i32) {
    S_StartSound(g, SoundOrigin::None, sfx_id)
}
pub fn S_StartSound(g: &mut GameState, origin: SoundOrigin, sfx_id: i32) {
    let mut sep: i32 = 0;
    let mut volume = g.s_sound.snd_SfxVolume;
    if sfx_id < 1 || sfx_id > NUMSFX as i32 {
        I_Error(g, &::alloc::format!("Bad sfx #: {}", sfx_id));
    }
    let sfx = sfx_id as usize;
    if g.sounds.S_sfx[sfx].link.is_some() {
        volume += g.sounds.S_sfx[sfx].volume;
        if volume < 1 {
            return;
        }
        if volume > g.s_sound.snd_SfxVolume {
            volume = g.s_sound.snd_SfxVolume;
        }
    }
    let console_mo = g.g_game.players[g.g_game.consoleplayer as usize].mo;
    if origin != SoundOrigin::None && origin != SoundOrigin::mobj(console_mo) {
        let rc = S_AdjustSoundParams(g, console_mo, origin, &mut volume, &mut sep);
        let (ox, oy) = origin_xy(g, origin);
        let (cx, cy) = {
            let m = g.p_tick.mobj(console_mo);
            (m.x, m.y)
        };
        if ox == cx && oy == cy {
            sep = NORM_SEP;
        }
        if rc == 0 {
            return;
        }
    } else {
        sep = NORM_SEP;
    }
    S_StopSound(g, origin);
    let cnum = S_GetChannel(g, origin, sfx);
    if cnum < 0 {
        return;
    }
    let old_usefulness = g.sounds.S_sfx[sfx].usefulness;
    g.sounds.S_sfx[sfx].usefulness += 1;
    if old_usefulness < 0 {
        g.sounds.S_sfx[sfx].usefulness = 1;
    }
    if g.sounds.S_sfx[sfx].lumpnum < 0 {
        g.sounds.S_sfx[sfx].lumpnum = I_GetSfxLumpNum(g, sfx);
    }
    let h = I_StartSound(g, sfx, cnum, volume, sep);
    g.s_sound.channels[cnum as usize].handle = h;
}
pub fn S_PauseSound(g: &mut GameState) {
    if g.s_sound.mus_playing.is_some() && !g.s_sound.mus_paused {
        I_PauseSong(g);
        g.s_sound.mus_paused = true;
    }
}
pub fn S_ResumeSound(g: &mut GameState) {
    if g.s_sound.mus_playing.is_some() && g.s_sound.mus_paused {
        I_ResumeSong(g);
        g.s_sound.mus_paused = false;
    }
}
pub fn S_UpdateSounds(g: &mut GameState, listener_ref: MobjRef) {
    let listener = listener_ref;
    I_UpdateSound(g);
    for cnum in 0..g.s_sound.snd_channels {
        let c = g.s_sound.channels[cnum as usize];
        let sfx = match c.sfxinfo {
            Some(s) => s,
            None => continue,
        };
        if I_SoundIsPlaying(g, c.handle) {
            let mut volume = g.s_sound.snd_SfxVolume;
            let mut sep = NORM_SEP;
            if g.sounds.S_sfx[sfx].link.is_some() {
                volume += g.sounds.S_sfx[sfx].volume;
                if volume < 1 {
                    S_StopChannel(g, cnum);
                    continue;
                }
                if volume > g.s_sound.snd_SfxVolume {
                    volume = g.s_sound.snd_SfxVolume;
                }
            }
            if c.origin != SoundOrigin::None && SoundOrigin::mobj(listener) != c.origin {
                if S_AdjustSoundParams(g, listener, c.origin, &mut volume, &mut sep) == 0 {
                    S_StopChannel(g, cnum);
                } else {
                    I_UpdateSoundParams(g, c.handle, volume, sep);
                }
            }
        } else {
            S_StopChannel(g, cnum);
        }
    }
}
pub fn S_SetMusicVolume(g: &mut GameState, volume: i32) {
    if !(0..=127).contains(&volume) {
        I_Error(
            g,
            &::alloc::format!("Attempt to set music volume at {}", volume),
        );
    }
    I_SetMusicVolume(g, volume);
}
pub fn S_SetSfxVolume(g: &mut GameState, volume: i32) {
    if !(0..=127).contains(&volume) {
        I_Error(
            g,
            &::alloc::format!("Attempt to set sfx volume at {}", volume),
        );
    }
    g.s_sound.snd_SfxVolume = volume;
}
pub fn S_StartMusic(g: &mut GameState, m_id: i32) {
    S_ChangeMusic(g, m_id, false_0);
}
pub fn S_ChangeMusic(g: &mut GameState, mut musicnum: i32, looping: i32) {
    if musicnum == mus_intro as i32
        && (g.i_sound.snd_musicdevice == SNDDEVICE_ADLIB as i32
            || g.i_sound.snd_musicdevice == SNDDEVICE_SB as i32)
    {
        musicnum = mus_introa as i32;
    }
    if musicnum <= mus_None as i32 || musicnum >= NUMMUSIC as i32 {
        I_Error(g, &::alloc::format!("Bad music number {}", musicnum));
    }
    let music = musicnum as usize;
    if g.s_sound.mus_playing == Some(music) {
        return;
    }
    S_StopMusic(g);
    if g.sounds.S_music[music].lumpnum == 0 {
        let namebuf_s: String = ::alloc::format!("d_{}", g.sounds.S_music[music].name);
        g.sounds.S_music[music].lumpnum = W_GetNumForName(g, &namebuf_s);
    }
    let lumpnum = g.sounds.S_music[music].lumpnum;
    let data = W_LumpVec(g, lumpnum);
    let handle = I_RegisterSong(g, &data);
    g.sounds.S_music[music].handle = handle;
    I_PlaySong(g, handle, (looping) != 0);
    g.s_sound.mus_playing = Some(music);
}
pub fn S_StopMusic(g: &mut GameState) {
    if let Some(m) = g.s_sound.mus_playing {
        if g.s_sound.mus_paused {
            I_ResumeSong(g);
        }
        I_StopSong(g);
        let (h, l) = (g.sounds.S_music[m].handle, g.sounds.S_music[m].lumpnum);
        I_UnRegisterSong(g, h);
        W_ReleaseLumpNum(g, l);
        g.s_sound.mus_playing = None;
    }
}

pub struct SSoundState {
    pub channels: Vec<channel_t>,
    pub sfxVolume: i32,
    pub musicVolume: i32,
    pub snd_SfxVolume: i32,
    pub mus_paused: bool,
    pub mus_playing: Option<usize>,
    pub snd_channels: i32,
}
impl SSoundState {
    pub const fn new() -> Self {
        Self {
            channels: Vec::new(),
            sfxVolume: 8,
            musicVolume: 8,
            snd_SfxVolume: 0,
            mus_paused: false,
            mus_playing: None,
            snd_channels: 8,
        }
    }
}

impl Default for SSoundState {
    fn default() -> Self {
        Self::new()
    }
}
