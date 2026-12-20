use crate::types::*;
use crate::src::i_sound::{I_GetSfxLumpNum, I_MusicIsPlaying, I_PauseSong, I_PlaySong, I_PrecacheSounds, I_RegisterSong, I_ResumeSong, I_SetMusicVolume, I_ShutdownMusic, I_ShutdownSound, I_SoundIsPlaying, I_StartSound, I_StopSong, I_StopSound, I_UnRegisterSong, I_UpdateSound, I_UpdateSoundParams};
use crate::src::i_system::{I_AtExit, I_Error};
use crate::src::m_fixed::{FixedMul};
use crate::src::m_misc::{M_snprintf};
use crate::src::r_main::{R_PointToAngle2};
use crate::src::w_wad::{W_CacheLumpNum, W_GetNumForName, W_LumpLength, W_ReleaseLumpNum};
use crate::src::z_zone::{Z_Malloc};
use crate::src::game::GAME;
extern "C" {
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn S_Init(
    mut sfxVolume_0: ::core::ffi::c_int,
    mut musicVolume_0: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    I_PrecacheSounds(
        &raw mut GAME.sounds.S_sfx as *mut sfxinfo_t,
        NUMSFX as ::core::ffi::c_int,
    );
    S_SetSfxVolume(sfxVolume_0);
    S_SetMusicVolume(musicVolume_0);
    GAME.s_sound.channels = Z_Malloc(GAME.alias(), 
        (GAME.s_sound.snd_channels as usize).wrapping_mul(::core::mem::size_of::<channel_t>() as usize)
            as ::core::ffi::c_int,
        PU_STATIC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut channel_t;
    i = 0 as ::core::ffi::c_int;
    while i < GAME.s_sound.snd_channels {
        let ref mut fresh0 = (*GAME.s_sound.channels.offset(i as isize)).sfxinfo;
        *fresh0 = ::core::ptr::null_mut::<sfxinfo_t>();
        i += 1;
    }
    GAME.s_sound.mus_paused = 0 as boolean;
    i = 1 as ::core::ffi::c_int;
    while i < NUMSFX as ::core::ffi::c_int {
        let ref mut fresh1 = (*(&raw mut GAME.sounds.S_sfx as *mut sfxinfo_t).offset(i as isize)).usefulness;
        *fresh1 = -(1 as ::core::ffi::c_int);
        (*(&raw mut GAME.sounds.S_sfx as *mut sfxinfo_t).offset(i as isize)).lumpnum = *fresh1;
        i += 1;
    }
    I_AtExit(&mut GAME, 
        Some(S_Shutdown as unsafe extern "C" fn() -> ()),
        true_0 as boolean,
    );
}
#[no_mangle]
pub unsafe extern "C" fn S_Shutdown() {
    I_ShutdownSound();
    I_ShutdownMusic();
}
unsafe extern "C" fn S_StopChannel(mut cnum: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    let mut c: *mut channel_t = ::core::ptr::null_mut::<channel_t>();
    c = GAME.s_sound.channels.offset(cnum as isize) as *mut channel_t;
    if !(*c).sfxinfo.is_null() {
        if I_SoundIsPlaying((*c).handle) != 0 {
            I_StopSound((*c).handle);
        }
        i = 0 as ::core::ffi::c_int;
        while i < GAME.s_sound.snd_channels {
            if cnum != i && (*c).sfxinfo == (*GAME.s_sound.channels.offset(i as isize)).sfxinfo {
                break;
            }
            i += 1;
        }
        (*(*c).sfxinfo).usefulness -= 1;
        (*c).sfxinfo = ::core::ptr::null_mut::<sfxinfo_t>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn S_Start() {
    let mut cnum: ::core::ffi::c_int = 0;
    let mut mnum: ::core::ffi::c_int = 0;
    cnum = 0 as ::core::ffi::c_int;
    while cnum < GAME.s_sound.snd_channels {
        if !(*GAME.s_sound.channels.offset(cnum as isize)).sfxinfo.is_null() {
            S_StopChannel(cnum);
        }
        cnum += 1;
    }
    GAME.s_sound.mus_paused = 0 as boolean;
    if GAME.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        mnum = mus_runnin as ::core::ffi::c_int + GAME.g_game.gamemap - 1 as ::core::ffi::c_int;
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
        if GAME.g_game.gameepisode < 4 as ::core::ffi::c_int {
            mnum = mus_e1m1 as ::core::ffi::c_int
                + (GAME.g_game.gameepisode - 1 as ::core::ffi::c_int) * 9 as ::core::ffi::c_int
                + GAME.g_game.gamemap
                - 1 as ::core::ffi::c_int;
        } else {
            mnum = spmus[(GAME.g_game.gamemap - 1 as ::core::ffi::c_int) as usize];
        }
    }
    S_ChangeMusic(mnum, true_0);
}
#[no_mangle]
pub unsafe extern "C" fn S_StopSound(mut origin: *mut mobj_t) {
    let mut cnum: ::core::ffi::c_int = 0;
    cnum = 0 as ::core::ffi::c_int;
    while cnum < GAME.s_sound.snd_channels {
        if !(*GAME.s_sound.channels.offset(cnum as isize)).sfxinfo.is_null()
            && (*GAME.s_sound.channels.offset(cnum as isize)).origin == origin
        {
            S_StopChannel(cnum);
            break;
        } else {
            cnum += 1;
        }
    }
}
unsafe extern "C" fn S_GetChannel(
    mut origin: *mut mobj_t,
    mut sfxinfo: *mut sfxinfo_t,
) -> ::core::ffi::c_int {
    let mut cnum: ::core::ffi::c_int = 0;
    let mut c: *mut channel_t = ::core::ptr::null_mut::<channel_t>();
    cnum = 0 as ::core::ffi::c_int;
    while cnum < GAME.s_sound.snd_channels {
        if (*GAME.s_sound.channels.offset(cnum as isize)).sfxinfo.is_null() {
            break;
        }
        if !origin.is_null() && (*GAME.s_sound.channels.offset(cnum as isize)).origin == origin {
            S_StopChannel(cnum);
            break;
        } else {
            cnum += 1;
        }
    }
    if cnum == GAME.s_sound.snd_channels {
        cnum = 0 as ::core::ffi::c_int;
        while cnum < GAME.s_sound.snd_channels {
            if (*(*GAME.s_sound.channels.offset(cnum as isize)).sfxinfo).priority >= (*sfxinfo).priority {
                break;
            }
            cnum += 1;
        }
        if cnum == GAME.s_sound.snd_channels {
            return -(1 as ::core::ffi::c_int);
        } else {
            S_StopChannel(cnum);
        }
    }
    c = GAME.s_sound.channels.offset(cnum as isize) as *mut channel_t;
    (*c).sfxinfo = sfxinfo;
    (*c).origin = origin;
    return cnum;
}
unsafe extern "C" fn S_AdjustSoundParams(
    mut listener: *mut mobj_t,
    mut source: *mut mobj_t,
    mut vol: *mut ::core::ffi::c_int,
    mut sep: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut approx_dist: fixed_t = 0;
    let mut adx: fixed_t = 0;
    let mut ady: fixed_t = 0;
    let mut angle: angle_t = 0;
    adx = abs((*listener).x as ::core::ffi::c_int - (*source).x as ::core::ffi::c_int) as fixed_t;
    ady = abs((*listener).y as ::core::ffi::c_int - (*source).y as ::core::ffi::c_int) as fixed_t;
    approx_dist = adx + ady - ((if adx < ady { adx } else { ady }) >> 1 as ::core::ffi::c_int);
    if GAME.g_game.gamemap != 8 as ::core::ffi::c_int && approx_dist > S_CLIPPING_DIST {
        return 0 as ::core::ffi::c_int;
    }
    angle = R_PointToAngle2((*listener).x, (*listener).y, (*source).x, (*source).y);
    if angle > (*listener).angle {
        angle = angle.wrapping_sub((*listener).angle);
    } else {
        angle = angle.wrapping_add((0xffffffff as angle_t).wrapping_sub((*listener).angle));
    }
    angle >>= ANGLETOFINESHIFT;
    *sep = (128 as fixed_t - (FixedMul(S_STEREO_SWING, GAME.tables.finesine[angle as usize]) >> FRACBITS))
        as ::core::ffi::c_int;
    if approx_dist < S_CLOSE_DIST {
        *vol = GAME.s_sound.snd_SfxVolume;
    } else if GAME.g_game.gamemap == 8 as ::core::ffi::c_int {
        if approx_dist > S_CLIPPING_DIST {
            approx_dist = S_CLIPPING_DIST as fixed_t;
        }
        *vol = 15 as ::core::ffi::c_int
            + (GAME.s_sound.snd_SfxVolume - 15 as ::core::ffi::c_int)
                * (S_CLIPPING_DIST - approx_dist as ::core::ffi::c_int >> FRACBITS)
                / S_ATTENUATOR;
    } else {
        *vol = GAME.s_sound.snd_SfxVolume * (S_CLIPPING_DIST - approx_dist as ::core::ffi::c_int >> FRACBITS)
            / S_ATTENUATOR;
    }
    return (*vol > 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn S_StartSound(
    mut origin_p: *mut ::core::ffi::c_void,
    mut sfx_id: ::core::ffi::c_int,
) {
    let mut sfx: *mut sfxinfo_t = ::core::ptr::null_mut::<sfxinfo_t>();
    let mut origin: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut rc: ::core::ffi::c_int = 0;
    let mut sep: ::core::ffi::c_int = 0;
    let mut cnum: ::core::ffi::c_int = 0;
    let mut volume: ::core::ffi::c_int = 0;
    origin = origin_p as *mut mobj_t;
    volume = GAME.s_sound.snd_SfxVolume;
    if sfx_id < 1 as ::core::ffi::c_int || sfx_id > NUMSFX as ::core::ffi::c_int {
        I_Error(
            b"Bad sfx #: %d\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            sfx_id,
        );
    }
    sfx = (&raw mut GAME.sounds.S_sfx as *mut sfxinfo_t).offset(sfx_id as isize) as *mut sfxinfo_t;
    if !(*sfx).link.is_null() {
        volume += (*sfx).volume;
        if volume < 1 as ::core::ffi::c_int {
            return;
        }
        if volume > GAME.s_sound.snd_SfxVolume {
            volume = GAME.s_sound.snd_SfxVolume;
        }
    }
    if !origin.is_null() && origin != GAME.g_game.players[GAME.g_game.consoleplayer as usize].mo {
        rc = S_AdjustSoundParams(
            GAME.g_game.players[GAME.g_game.consoleplayer as usize].mo,
            origin,
            &raw mut volume,
            &raw mut sep,
        );
        if (*origin).x == (*GAME.g_game.players[GAME.g_game.consoleplayer as usize].mo).x
            && (*origin).y == (*GAME.g_game.players[GAME.g_game.consoleplayer as usize].mo).y
        {
            sep = NORM_SEP;
        }
        if rc == 0 {
            return;
        }
    } else {
        sep = NORM_SEP;
    }
    S_StopSound(origin);
    cnum = S_GetChannel(origin, sfx);
    if cnum < 0 as ::core::ffi::c_int {
        return;
    }
    let fresh2 = (*sfx).usefulness;
    (*sfx).usefulness = (*sfx).usefulness + 1;
    if fresh2 < 0 as ::core::ffi::c_int {
        (*sfx).usefulness = 1 as ::core::ffi::c_int;
    }
    if (*sfx).lumpnum < 0 as ::core::ffi::c_int {
        (*sfx).lumpnum = I_GetSfxLumpNum(sfx);
    }
    (*GAME.s_sound.channels.offset(cnum as isize)).handle = I_StartSound(sfx, cnum, volume, sep);
}
#[no_mangle]
pub unsafe extern "C" fn S_PauseSound() {
    if !GAME.s_sound.mus_playing.is_null() && GAME.s_sound.mus_paused == 0 {
        I_PauseSong();
        GAME.s_sound.mus_paused = true_0 as boolean;
    }
}
#[no_mangle]
pub unsafe extern "C" fn S_ResumeSound() {
    if !GAME.s_sound.mus_playing.is_null() && GAME.s_sound.mus_paused != 0 {
        I_ResumeSong();
        GAME.s_sound.mus_paused = false_0 as boolean;
    }
}
#[no_mangle]
pub unsafe extern "C" fn S_UpdateSounds(mut listener: *mut mobj_t) {
    let mut audible: ::core::ffi::c_int = 0;
    let mut cnum: ::core::ffi::c_int = 0;
    let mut volume: ::core::ffi::c_int = 0;
    let mut sep: ::core::ffi::c_int = 0;
    let mut sfx: *mut sfxinfo_t = ::core::ptr::null_mut::<sfxinfo_t>();
    let mut c: *mut channel_t = ::core::ptr::null_mut::<channel_t>();
    I_UpdateSound();
    let mut current_block_20: u64;
    cnum = 0 as ::core::ffi::c_int;
    while cnum < GAME.s_sound.snd_channels {
        c = GAME.s_sound.channels.offset(cnum as isize) as *mut channel_t;
        sfx = (*c).sfxinfo;
        if !(*c).sfxinfo.is_null() {
            if I_SoundIsPlaying((*c).handle) != 0 {
                volume = GAME.s_sound.snd_SfxVolume;
                sep = NORM_SEP;
                if !(*sfx).link.is_null() {
                    volume += (*sfx).volume;
                    if volume < 1 as ::core::ffi::c_int {
                        S_StopChannel(cnum);
                        current_block_20 = 10680521327981672866;
                    } else {
                        if volume > GAME.s_sound.snd_SfxVolume {
                            volume = GAME.s_sound.snd_SfxVolume;
                        }
                        current_block_20 = 17860125682698302841;
                    }
                } else {
                    current_block_20 = 17860125682698302841;
                }
                match current_block_20 {
                    10680521327981672866 => {}
                    _ => {
                        if !(*c).origin.is_null() && listener != (*c).origin {
                            audible = S_AdjustSoundParams(
                                listener,
                                (*c).origin,
                                &raw mut volume,
                                &raw mut sep,
                            );
                            if audible == 0 {
                                S_StopChannel(cnum);
                            } else {
                                I_UpdateSoundParams((*c).handle, volume, sep);
                            }
                        }
                    }
                }
            } else {
                S_StopChannel(cnum);
            }
        }
        cnum += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn S_SetMusicVolume(mut volume: ::core::ffi::c_int) {
    if volume < 0 as ::core::ffi::c_int || volume > 127 as ::core::ffi::c_int {
        I_Error(
            b"Attempt to set music volume at %d\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            volume,
        );
    }
    I_SetMusicVolume(volume);
}
#[no_mangle]
pub unsafe extern "C" fn S_SetSfxVolume(mut volume: ::core::ffi::c_int) {
    if volume < 0 as ::core::ffi::c_int || volume > 127 as ::core::ffi::c_int {
        I_Error(
            b"Attempt to set sfx volume at %d\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            volume,
        );
    }
    GAME.s_sound.snd_SfxVolume = volume;
}
#[no_mangle]
pub unsafe extern "C" fn S_StartMusic(mut m_id: ::core::ffi::c_int) {
    S_ChangeMusic(m_id, false_0);
}
#[no_mangle]
pub unsafe extern "C" fn S_ChangeMusic(
    mut musicnum: ::core::ffi::c_int,
    mut looping: ::core::ffi::c_int,
) {
    let mut music: *mut musicinfo_t = ::core::ptr::null_mut::<musicinfo_t>();
    let mut namebuf: [::core::ffi::c_char; 9] = [0; 9];
    let mut handle: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    if musicnum == mus_intro as ::core::ffi::c_int
        && (GAME.i_sound.snd_musicdevice == SNDDEVICE_ADLIB as ::core::ffi::c_int
            || GAME.i_sound.snd_musicdevice == SNDDEVICE_SB as ::core::ffi::c_int)
    {
        musicnum = mus_introa as ::core::ffi::c_int;
    }
    if musicnum <= mus_None as ::core::ffi::c_int || musicnum >= NUMMUSIC as ::core::ffi::c_int {
        I_Error(
            b"Bad music number %d\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            musicnum,
        );
    } else {
        music =
            (&raw mut GAME.sounds.S_music as *mut musicinfo_t).offset(musicnum as isize) as *mut musicinfo_t;
    }
    if GAME.s_sound.mus_playing == music {
        return;
    }
    S_StopMusic();
    if (*music).lumpnum == 0 {
        M_snprintf(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
            b"d_%s\0" as *const u8 as *const ::core::ffi::c_char,
            (*music).name,
        );
        (*music).lumpnum = W_GetNumForName(&mut GAME, &raw mut namebuf as *mut ::core::ffi::c_char);
    }
    (*music).data = W_CacheLumpNum(&mut GAME, (*music).lumpnum, PU_STATIC as ::core::ffi::c_int);
    handle = I_RegisterSong(
        (*music).data,
        W_LumpLength(&mut GAME, (*music).lumpnum as ::core::ffi::c_uint),
    );
    (*music).handle = handle;
    I_PlaySong(handle, looping as boolean);
    GAME.s_sound.mus_playing = music;
}
#[no_mangle]
pub unsafe extern "C" fn S_MusicPlaying() -> boolean {
    return I_MusicIsPlaying();
}
#[no_mangle]
pub unsafe extern "C" fn S_StopMusic() {
    if !GAME.s_sound.mus_playing.is_null() {
        if GAME.s_sound.mus_paused != 0 {
            I_ResumeSong();
        }
        I_StopSong();
        I_UnRegisterSong((*GAME.s_sound.mus_playing).handle);
        W_ReleaseLumpNum(GAME.alias(), (*GAME.s_sound.mus_playing).lumpnum);
        (*GAME.s_sound.mus_playing).data = NULL;
        GAME.s_sound.mus_playing = ::core::ptr::null_mut::<musicinfo_t>();
    }
}

pub struct SSoundState {
    pub channels: *mut channel_t,
    pub sfxVolume: ::core::ffi::c_int,
    pub musicVolume: ::core::ffi::c_int,
    pub snd_SfxVolume: ::core::ffi::c_int,
    pub mus_paused: boolean,
    pub mus_playing: *mut musicinfo_t,
    pub snd_channels: ::core::ffi::c_int,
}
impl SSoundState {
    pub const fn new() -> Self {
        Self {
            channels: ::core::ptr::null::<channel_t>() as *mut channel_t,
            sfxVolume: 8 as ::core::ffi::c_int,
            musicVolume: 8 as ::core::ffi::c_int,
            snd_SfxVolume: 0,
            mus_paused: 0,
            mus_playing: ::core::ptr::null::<musicinfo_t>() as *mut musicinfo_t,
            snd_channels: 8 as ::core::ffi::c_int,
        }
    }
}
