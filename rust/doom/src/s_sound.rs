use crate::types::*;
use crate::src::i_sound::{I_GetSfxLumpNum, I_MusicIsPlaying, I_PauseSong, I_PlaySong, I_PrecacheSounds, I_RegisterSong, I_ResumeSong, I_SetMusicVolume, I_ShutdownMusic, I_ShutdownSound, I_SoundIsPlaying, I_StartSound, I_StopSong, I_StopSound, I_UnRegisterSong, I_UpdateSound, I_UpdateSoundParams};
use crate::src::i_system::{I_AtExit, I_Error};
use crate::src::m_fixed::{FixedMul};

use crate::src::r_main::{R_PointToAngle2};
use crate::src::w_wad::{W_LumpVec, W_GetNumForName, W_ReleaseLumpNum};
use crate::src::game::{GameState};
pub fn S_Init(g: &mut GameState, sfxVolume_0: ::core::ffi::c_int, musicVolume_0: ::core::ffi::c_int) {
    I_PrecacheSounds(g, NUMSFX as ::core::ffi::c_int);
    S_SetSfxVolume(g, sfxVolume_0);
    S_SetMusicVolume(g, musicVolume_0);
    g.s_sound.channels = vec![channel_t { sfxinfo: None, origin: SoundOrigin::None, handle: 0 }; g.s_sound.snd_channels as usize];
    g.s_sound.mus_paused = 0 as boolean;
    for i in 1..NUMSFX as usize {
        g.sounds.S_sfx[i].usefulness = -1;
        g.sounds.S_sfx[i].lumpnum = -1;
    }
    I_AtExit(g, S_Shutdown, true_0 as boolean);
}
pub fn S_Shutdown(g: &mut GameState) {
    I_ShutdownSound(g);
    I_ShutdownMusic();
}
fn S_StopChannel(g: &mut GameState, cnum: ::core::ffi::c_int) {
    let c = g.s_sound.channels[cnum as usize];
    if let Some(sfx) = c.sfxinfo {
        if I_SoundIsPlaying(g, c.handle) != 0 {
            I_StopSound(g, c.handle);
        }
        g.sounds.S_sfx[sfx].usefulness -= 1;
        g.s_sound.channels[cnum as usize].sfxinfo = None;
    }
}
pub fn S_Start(g: &mut GameState) {
    let mut cnum: ::core::ffi::c_int = 0;
    let mut mnum: ::core::ffi::c_int = 0;
    cnum = 0 as ::core::ffi::c_int;
    while cnum < g.s_sound.snd_channels {
        if g.s_sound.channels[cnum as usize].sfxinfo.is_some() {
            S_StopChannel(g, cnum);
        }
        cnum += 1;
    }
    g.s_sound.mus_paused = 0 as boolean;
    if g.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        mnum = mus_runnin as ::core::ffi::c_int + g.g_game.gamemap - 1 as ::core::ffi::c_int;
    } else {
        let mut spmus: [::core::ffi::c_int; 9] = [
            mus_e3m4 as ::core::ffi::c_int,
            mus_e3m2 as ::core::ffi::c_int,
            mus_e3m3 as ::core::ffi::c_int,
            mus_e1m5 as ::core::ffi::c_int,
            mus_e2m7 as ::core::ffi::c_int,
            mus_e2m4 as ::core::ffi::c_int,
            mus_e2m6 as ::core::ffi::c_int,
            mus_e2m5 as ::core::ffi::c_int,
            mus_e1m9 as ::core::ffi::c_int,
        ];
        if g.g_game.gameepisode < 4 as ::core::ffi::c_int {
            mnum = mus_e1m1 as ::core::ffi::c_int
                + (g.g_game.gameepisode - 1 as ::core::ffi::c_int) * 9 as ::core::ffi::c_int
                + g.g_game.gamemap
                - 1 as ::core::ffi::c_int;
        } else {
            mnum = spmus[(g.g_game.gamemap - 1 as ::core::ffi::c_int) as usize];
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
fn S_GetChannel(g: &mut GameState, origin: SoundOrigin, sfxinfo: usize) -> ::core::ffi::c_int {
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
            let prio = g.sounds.S_sfx[g.s_sound.channels[cnum as usize].sfxinfo.expect("all channels are in use")].priority;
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
unsafe fn S_AdjustSoundParams(g: &mut GameState, 
    mut listener: *mut mobj_t,
    source: SoundOrigin,
    mut vol: *mut ::core::ffi::c_int,
    mut sep: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let (sx, sy) = origin_xy(g, source);
    let mut approx_dist: fixed_t = 0;
    let mut adx: fixed_t = 0;
    let mut ady: fixed_t = 0;
    let mut angle: angle_t = 0;
    adx = ((*listener).x as ::core::ffi::c_int - sx as ::core::ffi::c_int).wrapping_abs() as fixed_t;
    ady = ((*listener).y as ::core::ffi::c_int - sy as ::core::ffi::c_int).wrapping_abs() as fixed_t;
    approx_dist = adx + ady - ((if adx < ady { adx } else { ady }) >> 1 as ::core::ffi::c_int);
    if g.g_game.gamemap != 8 as ::core::ffi::c_int && approx_dist > S_CLIPPING_DIST {
        return 0 as ::core::ffi::c_int;
    }
    angle = R_PointToAngle2(g, (*listener).x, (*listener).y, sx, sy);
    if angle > (*listener).angle {
        angle = angle.wrapping_sub((*listener).angle);
    } else {
        angle = angle.wrapping_add((0xffffffff as angle_t).wrapping_sub((*listener).angle));
    }
    angle >>= ANGLETOFINESHIFT;
    *sep = (128 as fixed_t - (FixedMul(S_STEREO_SWING, g.tables.finesine[angle as usize]) >> FRACBITS))
        as ::core::ffi::c_int;
    if approx_dist < S_CLOSE_DIST {
        *vol = g.s_sound.snd_SfxVolume;
    } else if g.g_game.gamemap == 8 as ::core::ffi::c_int {
        if approx_dist > S_CLIPPING_DIST {
            approx_dist = S_CLIPPING_DIST as fixed_t;
        }
        *vol = 15 as ::core::ffi::c_int
            + (g.s_sound.snd_SfxVolume - 15 as ::core::ffi::c_int)
                * (S_CLIPPING_DIST - approx_dist as ::core::ffi::c_int >> FRACBITS)
                / S_ATTENUATOR;
    } else {
        *vol = g.s_sound.snd_SfxVolume * (S_CLIPPING_DIST - approx_dist as ::core::ffi::c_int >> FRACBITS)
            / S_ATTENUATOR;
    }
    return (*vol > 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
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
    pub unsafe fn mobj(m: *mut mobj_t) -> SoundOrigin {
        if m.is_null() { SoundOrigin::None } else { SoundOrigin::Mobj(MobjRef::of(m)) }
    }
    pub unsafe fn sector(g: &GameState, sec: *mut sector_t) -> SoundOrigin {
        SoundOrigin::Sector(sec.offset_from(g.p_setup.sectors.as_ptr() as *mut sector_t) as usize)
    }
}
unsafe fn origin_xy(g: &GameState, o: SoundOrigin) -> (fixed_t, fixed_t) {
    match o {
        SoundOrigin::None => (0, 0),
        SoundOrigin::Mobj(r) => {
            let m = g.p_tick.mobj_ptr(r);
            if m.is_null() { (0, 0) } else { ((*m).x, (*m).y) }
        }
        SoundOrigin::Sector(i) => {
            let so = &g.p_setup.sectors[i].soundorg;
            (so.x, so.y)
        }
    }
}
/// `S_StartSound` without an origin (menus, intermission, HUD): always full volume, centred.
pub fn S_StartSoundNoOrigin(g: &mut GameState, sfx_id: ::core::ffi::c_int) {
    // SAFETY: a null origin is never dereferenced
    unsafe { S_StartSound(g, SoundOrigin::None, sfx_id) }
}
pub unsafe fn S_StartSound(g: &mut GameState, origin: SoundOrigin, sfx_id: ::core::ffi::c_int) {
    let mut sep: ::core::ffi::c_int = 0;
    let mut volume = g.s_sound.snd_SfxVolume;
    if sfx_id < 1 || sfx_id > NUMSFX as ::core::ffi::c_int {
        I_Error(g, &::std::format!("Bad sfx #: {}", sfx_id));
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
    let console_mo = g.g_game.players[g.g_game.consoleplayer as usize].mo.ptr(&g.p_tick);
    if origin != SoundOrigin::None && origin != SoundOrigin::mobj(console_mo) {
        let rc = S_AdjustSoundParams(g, console_mo, origin, &raw mut volume, &raw mut sep);
        let (ox, oy) = origin_xy(g, origin);
        if ox == (*console_mo).x && oy == (*console_mo).y {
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
    let fresh2 = g.sounds.S_sfx[sfx].usefulness;
    g.sounds.S_sfx[sfx].usefulness += 1;
    if fresh2 < 0 {
        g.sounds.S_sfx[sfx].usefulness = 1;
    }
    if g.sounds.S_sfx[sfx].lumpnum < 0 {
        g.sounds.S_sfx[sfx].lumpnum = I_GetSfxLumpNum(g, sfx);
    }
    let h = I_StartSound(g, sfx, cnum, volume, sep);
    g.s_sound.channels[cnum as usize].handle = h;
}
pub fn S_PauseSound(g: &mut GameState) {
    if g.s_sound.mus_playing.is_some() && g.s_sound.mus_paused == 0 {
        I_PauseSong(g);
        g.s_sound.mus_paused = true_0 as boolean;
    }
}
pub fn S_ResumeSound(g: &mut GameState) {
    if g.s_sound.mus_playing.is_some() && g.s_sound.mus_paused != 0 {
        I_ResumeSong(g);
        g.s_sound.mus_paused = false_0 as boolean;
    }
}
pub unsafe fn S_UpdateSounds(g: &mut GameState, listener_ref: MobjRef) {
    let listener = g.p_tick.mobj_ptr(listener_ref);
    I_UpdateSound(g);
    for cnum in 0..g.s_sound.snd_channels {
        let c = g.s_sound.channels[cnum as usize];
        let sfx = match c.sfxinfo {
            Some(s) => s,
            None => continue,
        };
        if I_SoundIsPlaying(g, c.handle) != 0 {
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
                if S_AdjustSoundParams(g, listener, c.origin, &raw mut volume, &raw mut sep) == 0 {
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
pub fn S_SetMusicVolume(g: &mut GameState, mut volume: ::core::ffi::c_int) {
    if volume < 0 as ::core::ffi::c_int || volume > 127 as ::core::ffi::c_int {
        I_Error(g, &::std::format!("Attempt to set music volume at {}", volume));
    }
    I_SetMusicVolume(g, volume);
}
pub fn S_SetSfxVolume(g: &mut GameState, mut volume: ::core::ffi::c_int) {
    if volume < 0 as ::core::ffi::c_int || volume > 127 as ::core::ffi::c_int {
        I_Error(g, &::std::format!("Attempt to set sfx volume at {}", volume));
    }
    g.s_sound.snd_SfxVolume = volume;
}
pub fn S_StartMusic(g: &mut GameState, m_id: ::core::ffi::c_int) {
    S_ChangeMusic(g, m_id, false_0);
}
pub fn S_ChangeMusic(g: &mut GameState, mut musicnum: ::core::ffi::c_int, looping: ::core::ffi::c_int) {
    if musicnum == mus_intro as ::core::ffi::c_int
        && (g.i_sound.snd_musicdevice == SNDDEVICE_ADLIB as ::core::ffi::c_int
            || g.i_sound.snd_musicdevice == SNDDEVICE_SB as ::core::ffi::c_int)
    {
        musicnum = mus_introa as ::core::ffi::c_int;
    }
    if musicnum <= mus_None as ::core::ffi::c_int || musicnum >= NUMMUSIC as ::core::ffi::c_int {
        I_Error(g, &::std::format!("Bad music number {}", musicnum));
    }
    let music = musicnum as usize;
    if g.s_sound.mus_playing == Some(music) {
        return;
    }
    S_StopMusic(g);
    if g.sounds.S_music[music].lumpnum == 0 {
        let namebuf_s: String = ::std::format!("d_{}", g.sounds.S_music[music].name);
        g.sounds.S_music[music].lumpnum = W_GetNumForName(g, &namebuf_s);
    }
    let lumpnum = g.sounds.S_music[music].lumpnum;
    let data = W_LumpVec(g, lumpnum);
    let handle = I_RegisterSong(g, &data);
    g.sounds.S_music[music].handle = handle;
    I_PlaySong(g, handle, looping as boolean);
    g.s_sound.mus_playing = Some(music);
}
pub fn S_StopMusic(g: &mut GameState) {
    if let Some(m) = g.s_sound.mus_playing {
        if g.s_sound.mus_paused != 0 {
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
    pub sfxVolume: ::core::ffi::c_int,
    pub musicVolume: ::core::ffi::c_int,
    pub snd_SfxVolume: ::core::ffi::c_int,
    pub mus_paused: boolean,
    pub mus_playing: Option<usize>,
    pub snd_channels: ::core::ffi::c_int,
}
impl SSoundState {
    pub const fn new() -> Self {
        Self {
            channels: Vec::new(),
            sfxVolume: 8 as ::core::ffi::c_int,
            musicVolume: 8 as ::core::ffi::c_int,
            snd_SfxVolume: 0,
            mus_paused: 0,
            mus_playing: None,
            snd_channels: 8 as ::core::ffi::c_int,
        }
    }
}
