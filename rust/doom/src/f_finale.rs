use crate::types::*;
use crate::src::s_sound::{S_ChangeMusic, S_StartMusic, S_StartSound};
use crate::src::v_video::{V_DrawPatch, V_DrawPatchFlipped, V_MarkRect};
use crate::src::w_wad::{W_CacheLumpName, W_CacheLumpNum};
use crate::src::game::GAME;
extern "C" {
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn __ctype_toupper_loc() -> *mut *const __int32_t;
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
}
#[inline]
unsafe extern "C" fn toupper(mut __c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return if __c >= -(128 as ::core::ffi::c_int) && __c < 256 as ::core::ffi::c_int {
        *(*__ctype_toupper_loc()).offset(__c as isize) as ::core::ffi::c_int
    } else {
        __c
    };
}
#[no_mangle]
pub unsafe extern "C" fn F_StartFinale() {
    let mut i: size_t = 0;
    GAME.g_game.gameaction = ga_nothing;
    GAME.g_game.gamestate = GS_FINALE;
    GAME.g_game.viewactive = false_0 as boolean;
    GAME.am_map.automapactive = false_0 as boolean;
    if (if GAME.doomstat.gamemission as ::core::ffi::c_uint
        == pack_chex as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        doom as ::core::ffi::c_int as ::core::ffi::c_uint
    } else {
        (if GAME.doomstat.gamemission as ::core::ffi::c_uint
            == pack_hacx as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            doom2 as ::core::ffi::c_int as ::core::ffi::c_uint
        } else {
            GAME.doomstat.gamemission as ::core::ffi::c_uint
        })
    }) == doom as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        S_ChangeMusic(&mut GAME, mus_victor as ::core::ffi::c_int, true_0);
    } else {
        S_ChangeMusic(&mut GAME, mus_read_m as ::core::ffi::c_int, true_0);
    }
    i = 0 as size_t;
    while i
        < (::core::mem::size_of::<[textscreen_t; 22]>() as usize)
            .wrapping_div(::core::mem::size_of::<textscreen_t>() as usize)
    {
        let mut screen: *mut textscreen_t =
            (&raw mut GAME.f_finale.textscreens as *mut textscreen_t).offset(i as isize) as *mut textscreen_t;
        if GAME.doomstat.gameversion as ::core::ffi::c_uint
            == exe_chex as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*screen).mission as ::core::ffi::c_uint
                == doom as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*screen).level = 5 as ::core::ffi::c_int;
        }
        if (if GAME.doomstat.gamemission as ::core::ffi::c_uint
            == pack_chex as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            doom as ::core::ffi::c_int as ::core::ffi::c_uint
        } else {
            (if GAME.doomstat.gamemission as ::core::ffi::c_uint
                == pack_hacx as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                doom2 as ::core::ffi::c_int as ::core::ffi::c_uint
            } else {
                GAME.doomstat.gamemission as ::core::ffi::c_uint
            })
        }) == (*screen).mission as ::core::ffi::c_uint
            && ((if GAME.doomstat.gamemission as ::core::ffi::c_uint
                == pack_chex as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                doom as ::core::ffi::c_int as ::core::ffi::c_uint
            } else {
                (if GAME.doomstat.gamemission as ::core::ffi::c_uint
                    == pack_hacx as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    doom2 as ::core::ffi::c_int as ::core::ffi::c_uint
                } else {
                    GAME.doomstat.gamemission as ::core::ffi::c_uint
                })
            }) != doom as ::core::ffi::c_int as ::core::ffi::c_uint
                || GAME.g_game.gameepisode == (*screen).episode)
            && GAME.g_game.gamemap == (*screen).level
        {
            GAME.f_finale.finaletext = (*screen).text;
            GAME.f_finale.finaleflat = (*screen).background;
        }
        i = i.wrapping_add(1);
    }
    GAME.f_finale.finaletext = GAME.f_finale.finaletext;
    GAME.f_finale.finaleflat = GAME.f_finale.finaleflat;
    GAME.f_finale.finalestage = F_STAGE_TEXT;
    GAME.f_finale.finalecount = 0 as ::core::ffi::c_uint;
}
#[no_mangle]
pub unsafe extern "C" fn F_Responder(mut event: *mut event_t) -> boolean {
    if GAME.f_finale.finalestage as ::core::ffi::c_uint
        == F_STAGE_CAST as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return F_CastResponder(event);
    }
    return false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn F_Ticker() {
    let mut i: size_t = 0;
    if GAME.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        && GAME.f_finale.finalecount > 50 as ::core::ffi::c_uint
    {
        i = 0 as size_t;
        while i < MAXPLAYERS as size_t {
            if GAME.g_game.players[i as usize].cmd.buttons != 0 {
                break;
            }
            i = i.wrapping_add(1);
        }
        if i < MAXPLAYERS as size_t {
            if GAME.g_game.gamemap == 30 as ::core::ffi::c_int {
                F_StartCast();
            } else {
                GAME.g_game.gameaction = ga_worlddone;
            }
        }
    }
    GAME.f_finale.finalecount = GAME.f_finale.finalecount.wrapping_add(1);
    if GAME.f_finale.finalestage as ::core::ffi::c_uint
        == F_STAGE_CAST as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        F_CastTicker();
        return;
    }
    if GAME.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        return;
    }
    if GAME.f_finale.finalestage as ::core::ffi::c_uint
        == F_STAGE_TEXT as ::core::ffi::c_int as ::core::ffi::c_uint
        && GAME.f_finale.finalecount as size_t
            > strlen(GAME.f_finale.finaletext)
                .wrapping_mul(TEXTSPEED as size_t)
                .wrapping_add(TEXTWAIT as size_t)
    {
        GAME.f_finale.finalecount = 0 as ::core::ffi::c_uint;
        GAME.f_finale.finalestage = F_STAGE_ARTSCREEN;
        GAME.d_main.wipegamestate = 4294967295 as gamestate_t;
        if GAME.g_game.gameepisode == 3 as ::core::ffi::c_int {
            S_StartMusic(&mut GAME, mus_bunny as ::core::ffi::c_int);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn F_TextWrite() {
    let mut src: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut dest: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut w: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut ch: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut c: ::core::ffi::c_int = 0;
    let mut cx: ::core::ffi::c_int = 0;
    let mut cy: ::core::ffi::c_int = 0;
    src = W_CacheLumpName(GAME.alias(), GAME.f_finale.finaleflat, PU_CACHE as ::core::ffi::c_int) as *mut byte;
    dest = GAME.i_video.I_VideoBuffer;
    y = 0 as ::core::ffi::c_int;
    while y < SCREENHEIGHT {
        x = 0 as ::core::ffi::c_int;
        while x < SCREENWIDTH / 64 as ::core::ffi::c_int {
            memcpy(
                dest as *mut ::core::ffi::c_void,
                src.offset(((y & 63 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as isize)
                    as *const ::core::ffi::c_void,
                64 as size_t,
            );
            dest = dest.offset(64 as ::core::ffi::c_int as isize);
            x += 1;
        }
        if SCREENWIDTH & 63 as ::core::ffi::c_int != 0 {
            memcpy(
                dest as *mut ::core::ffi::c_void,
                src.offset(((y & 63 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as isize)
                    as *const ::core::ffi::c_void,
                (SCREENWIDTH & 63 as ::core::ffi::c_int) as size_t,
            );
            dest = dest.offset((SCREENWIDTH & 63 as ::core::ffi::c_int) as isize);
        }
        y += 1;
    }
    V_MarkRect(&mut GAME, 
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        SCREENWIDTH,
        SCREENHEIGHT,
    );
    cx = 10 as ::core::ffi::c_int;
    cy = 10 as ::core::ffi::c_int;
    ch = GAME.f_finale.finaletext;
    count = (GAME.f_finale.finalecount as ::core::ffi::c_int - 10 as ::core::ffi::c_int) / TEXTSPEED;
    if count < 0 as ::core::ffi::c_int {
        count = 0 as ::core::ffi::c_int;
    }
    while count != 0 {
        let fresh2 = ch;
        ch = ch.offset(1);
        c = *fresh2 as ::core::ffi::c_int;
        if c == 0 {
            break;
        }
        if c == '\n' as i32 {
            cx = 10 as ::core::ffi::c_int;
            cy += 11 as ::core::ffi::c_int;
        } else {
            c = ({
                let mut __res: ::core::ffi::c_int = 0;
                if ::core::mem::size_of::<::core::ffi::c_int>() as usize > 1 as usize {
                    if 0 != 0 {
                        let mut __c: ::core::ffi::c_int = c;
                        __res = (if __c < -(128 as ::core::ffi::c_int)
                            || __c > 255 as ::core::ffi::c_int
                        {
                            __c as __int32_t
                        } else {
                            *(*__ctype_toupper_loc()).offset(__c as isize)
                        }) as ::core::ffi::c_int;
                    } else {
                        __res = toupper(c);
                    }
                } else {
                    __res = *(*__ctype_toupper_loc()).offset(c as isize) as ::core::ffi::c_int;
                }
                __res
            }) - HU_FONTSTART;
            if c < 0 as ::core::ffi::c_int || c > HU_FONTSIZE {
                cx += 4 as ::core::ffi::c_int;
            } else {
                w = (*GAME.hu_stuff.hu_font[c as usize]).width as ::core::ffi::c_int;
                if cx + w > SCREENWIDTH {
                    break;
                }
                V_DrawPatch(GAME.alias(), cx, cy, GAME.hu_stuff.hu_font[c as usize]);
                cx += w;
            }
        }
        count -= 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn F_StartCast() {
    GAME.d_main.wipegamestate = 4294967295 as gamestate_t;
    GAME.f_finale.castnum = 0 as ::core::ffi::c_int;
    GAME.f_finale.caststate = (&raw mut GAME.info.states as *mut state_t).offset(
        (*(&raw mut GAME.info.mobjinfo as *mut mobjinfo_t).offset(
            (*(&raw mut GAME.f_finale.castorder as *mut castinfo_t).offset(GAME.f_finale.castnum as isize)).type_0 as isize,
        ))
        .seestate as isize,
    ) as *mut state_t;
    GAME.f_finale.casttics = (*GAME.f_finale.caststate).tics;
    GAME.f_finale.castdeath = false_0 as boolean;
    GAME.f_finale.finalestage = F_STAGE_CAST;
    GAME.f_finale.castframes = 0 as ::core::ffi::c_int;
    GAME.f_finale.castonmelee = 0 as ::core::ffi::c_int;
    GAME.f_finale.castattacking = false_0 as boolean;
    S_ChangeMusic(&mut GAME, mus_evil as ::core::ffi::c_int, true_0);
}
#[no_mangle]
pub unsafe extern "C" fn F_CastTicker() {
    let mut current_block: u64;
    let mut st: ::core::ffi::c_int = 0;
    let mut sfx: ::core::ffi::c_int = 0;
    GAME.f_finale.casttics -= 1;
    if GAME.f_finale.casttics > 0 as ::core::ffi::c_int {
        return;
    }
    if (*GAME.f_finale.caststate).tics == -(1 as ::core::ffi::c_int)
        || (*GAME.f_finale.caststate).nextstate as ::core::ffi::c_uint
            == S_NULL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        GAME.f_finale.castnum += 1;
        GAME.f_finale.castdeath = false_0 as boolean;
        if GAME.f_finale.castorder[GAME.f_finale.castnum as usize].name.is_null() {
            GAME.f_finale.castnum = 0 as ::core::ffi::c_int;
        }
        if GAME.info.mobjinfo[GAME.f_finale.castorder[GAME.f_finale.castnum as usize].type_0 as usize].seesound != 0 {
            S_StartSound(GAME.alias(), 
                NULL,
                GAME.info.mobjinfo[GAME.f_finale.castorder[GAME.f_finale.castnum as usize].type_0 as usize].seesound,
            );
        }
        GAME.f_finale.caststate = (&raw mut GAME.info.states as *mut state_t).offset(
            (*(&raw mut GAME.info.mobjinfo as *mut mobjinfo_t).offset(
                (*(&raw mut GAME.f_finale.castorder as *mut castinfo_t).offset(GAME.f_finale.castnum as isize)).type_0 as isize,
            ))
            .seestate as isize,
        ) as *mut state_t;
        GAME.f_finale.castframes = 0 as ::core::ffi::c_int;
        current_block = 1356832168064818221;
    } else if GAME.f_finale.caststate
        == (&raw mut GAME.info.states as *mut state_t).offset(S_PLAY_ATK1 as ::core::ffi::c_int as isize)
            as *mut state_t
    {
        current_block = 9192626021345379930;
    } else {
        st = (*GAME.f_finale.caststate).nextstate as ::core::ffi::c_int;
        GAME.f_finale.caststate = (&raw mut GAME.info.states as *mut state_t).offset(st as isize) as *mut state_t;
        GAME.f_finale.castframes += 1;
        match st {
            154 => {
                sfx = sfx_dshtgn as ::core::ffi::c_int;
            }
            185 => {
                sfx = sfx_pistol as ::core::ffi::c_int;
            }
            218 => {
                sfx = sfx_shotgn as ::core::ffi::c_int;
            }
            256 => {
                sfx = sfx_vilatk as ::core::ffi::c_int;
            }
            336 => {
                sfx = sfx_skeswg as ::core::ffi::c_int;
            }
            338 => {
                sfx = sfx_skepch as ::core::ffi::c_int;
            }
            340 => {
                sfx = sfx_skeatk as ::core::ffi::c_int;
            }
            383 | 380 | 377 => {
                sfx = sfx_firsht as ::core::ffi::c_int;
            }
            417 | 418 | 419 => {
                sfx = sfx_shotgn as ::core::ffi::c_int;
            }
            454 => {
                sfx = sfx_claw as ::core::ffi::c_int;
            }
            486 => {
                sfx = sfx_sgtatk as ::core::ffi::c_int;
            }
            538 | 567 | 505 => {
                sfx = sfx_firsht as ::core::ffi::c_int;
            }
            590 => {
                sfx = sfx_sklatk as ::core::ffi::c_int;
            }
            616 | 617 => {
                sfx = sfx_shotgn as ::core::ffi::c_int;
            }
            648 => {
                sfx = sfx_plasma as ::core::ffi::c_int;
            }
            685 | 687 | 689 => {
                sfx = sfx_rlaunc as ::core::ffi::c_int;
            }
            710 => {
                sfx = sfx_sklatk as ::core::ffi::c_int;
            }
            _ => {
                sfx = 0 as ::core::ffi::c_int;
            }
        }
        if sfx != 0 {
            S_StartSound(&mut GAME, NULL, sfx);
        }
        current_block = 1356832168064818221;
    }
    match current_block {
        1356832168064818221 => {
            if GAME.f_finale.castframes == 12 as ::core::ffi::c_int {
                GAME.f_finale.castattacking = true_0 as boolean;
                if GAME.f_finale.castonmelee != 0 {
                    GAME.f_finale.caststate = (&raw mut GAME.info.states as *mut state_t).offset(
                        (*(&raw mut GAME.info.mobjinfo as *mut mobjinfo_t).offset(
                            (*(&raw mut GAME.f_finale.castorder as *mut castinfo_t).offset(GAME.f_finale.castnum as isize))
                                .type_0 as isize,
                        ))
                        .meleestate as isize,
                    ) as *mut state_t;
                } else {
                    GAME.f_finale.caststate = (&raw mut GAME.info.states as *mut state_t).offset(
                        (*(&raw mut GAME.info.mobjinfo as *mut mobjinfo_t).offset(
                            (*(&raw mut GAME.f_finale.castorder as *mut castinfo_t).offset(GAME.f_finale.castnum as isize))
                                .type_0 as isize,
                        ))
                        .missilestate as isize,
                    ) as *mut state_t;
                }
                GAME.f_finale.castonmelee ^= 1 as ::core::ffi::c_int;
                if GAME.f_finale.caststate
                    == (&raw mut GAME.info.states as *mut state_t)
                        .offset(S_NULL as ::core::ffi::c_int as isize)
                        as *mut state_t
                {
                    if GAME.f_finale.castonmelee != 0 {
                        GAME.f_finale.caststate = (&raw mut GAME.info.states as *mut state_t).offset(
                            (*(&raw mut GAME.info.mobjinfo as *mut mobjinfo_t).offset(
                                (*(&raw mut GAME.f_finale.castorder as *mut castinfo_t).offset(GAME.f_finale.castnum as isize))
                                    .type_0 as isize,
                            ))
                            .meleestate as isize,
                        ) as *mut state_t;
                    } else {
                        GAME.f_finale.caststate = (&raw mut GAME.info.states as *mut state_t).offset(
                            (*(&raw mut GAME.info.mobjinfo as *mut mobjinfo_t).offset(
                                (*(&raw mut GAME.f_finale.castorder as *mut castinfo_t).offset(GAME.f_finale.castnum as isize))
                                    .type_0 as isize,
                            ))
                            .missilestate as isize,
                        ) as *mut state_t;
                    }
                }
            }
            if GAME.f_finale.castattacking != 0 {
                if GAME.f_finale.castframes == 24 as ::core::ffi::c_int
                    || GAME.f_finale.caststate
                        == (&raw mut GAME.info.states as *mut state_t).offset(
                            (*(&raw mut GAME.info.mobjinfo as *mut mobjinfo_t).offset(
                                (*(&raw mut GAME.f_finale.castorder as *mut castinfo_t).offset(GAME.f_finale.castnum as isize))
                                    .type_0 as isize,
                            ))
                            .seestate as isize,
                        ) as *mut state_t
                {
                    current_block = 9192626021345379930;
                } else {
                    current_block = 168769493162332264;
                }
            } else {
                current_block = 168769493162332264;
            }
        }
        _ => {}
    }
    match current_block {
        9192626021345379930 => {
            GAME.f_finale.castattacking = false_0 as boolean;
            GAME.f_finale.castframes = 0 as ::core::ffi::c_int;
            GAME.f_finale.caststate = (&raw mut GAME.info.states as *mut state_t).offset(
                (*(&raw mut GAME.info.mobjinfo as *mut mobjinfo_t).offset(
                    (*(&raw mut GAME.f_finale.castorder as *mut castinfo_t).offset(GAME.f_finale.castnum as isize)).type_0
                        as isize,
                ))
                .seestate as isize,
            ) as *mut state_t;
        }
        _ => {}
    }
    GAME.f_finale.casttics = (*GAME.f_finale.caststate).tics;
    if GAME.f_finale.casttics == -(1 as ::core::ffi::c_int) {
        GAME.f_finale.casttics = 15 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn F_CastResponder(mut ev: *mut event_t) -> boolean {
    if (*ev).type_0 as ::core::ffi::c_uint
        != ev_keydown as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return false_0 as boolean;
    }
    if GAME.f_finale.castdeath != 0 {
        return true_0 as boolean;
    }
    GAME.f_finale.castdeath = true_0 as boolean;
    GAME.f_finale.caststate = (&raw mut GAME.info.states as *mut state_t).offset(
        (*(&raw mut GAME.info.mobjinfo as *mut mobjinfo_t).offset(
            (*(&raw mut GAME.f_finale.castorder as *mut castinfo_t).offset(GAME.f_finale.castnum as isize)).type_0 as isize,
        ))
        .deathstate as isize,
    ) as *mut state_t;
    GAME.f_finale.casttics = (*GAME.f_finale.caststate).tics;
    GAME.f_finale.castframes = 0 as ::core::ffi::c_int;
    GAME.f_finale.castattacking = false_0 as boolean;
    if GAME.info.mobjinfo[GAME.f_finale.castorder[GAME.f_finale.castnum as usize].type_0 as usize].deathsound != 0 {
        S_StartSound(GAME.alias(), 
            NULL,
            GAME.info.mobjinfo[GAME.f_finale.castorder[GAME.f_finale.castnum as usize].type_0 as usize].deathsound,
        );
    }
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn F_CastPrint(mut text: *mut ::core::ffi::c_char) {
    let mut ch: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut c: ::core::ffi::c_int = 0;
    let mut cx: ::core::ffi::c_int = 0;
    let mut w: ::core::ffi::c_int = 0;
    let mut width: ::core::ffi::c_int = 0;
    ch = text;
    width = 0 as ::core::ffi::c_int;
    while !ch.is_null() {
        let fresh0 = ch;
        ch = ch.offset(1);
        c = *fresh0 as ::core::ffi::c_int;
        if c == 0 {
            break;
        }
        c = ({
            let mut __res: ::core::ffi::c_int = 0;
            if ::core::mem::size_of::<::core::ffi::c_int>() as usize > 1 as usize {
                if 0 != 0 {
                    let mut __c: ::core::ffi::c_int = c;
                    __res =
                        (if __c < -(128 as ::core::ffi::c_int) || __c > 255 as ::core::ffi::c_int {
                            __c as __int32_t
                        } else {
                            *(*__ctype_toupper_loc()).offset(__c as isize)
                        }) as ::core::ffi::c_int;
                } else {
                    __res = toupper(c);
                }
            } else {
                __res = *(*__ctype_toupper_loc()).offset(c as isize) as ::core::ffi::c_int;
            }
            __res
        }) - HU_FONTSTART;
        if c < 0 as ::core::ffi::c_int || c > HU_FONTSIZE {
            width += 4 as ::core::ffi::c_int;
        } else {
            w = (*GAME.hu_stuff.hu_font[c as usize]).width as ::core::ffi::c_int;
            width += w;
        }
    }
    cx = 160 as ::core::ffi::c_int - width / 2 as ::core::ffi::c_int;
    ch = text;
    while !ch.is_null() {
        let fresh1 = ch;
        ch = ch.offset(1);
        c = *fresh1 as ::core::ffi::c_int;
        if c == 0 {
            break;
        }
        c = ({
            let mut __res: ::core::ffi::c_int = 0;
            if ::core::mem::size_of::<::core::ffi::c_int>() as usize > 1 as usize {
                if 0 != 0 {
                    let mut __c: ::core::ffi::c_int = c;
                    __res =
                        (if __c < -(128 as ::core::ffi::c_int) || __c > 255 as ::core::ffi::c_int {
                            __c as __int32_t
                        } else {
                            *(*__ctype_toupper_loc()).offset(__c as isize)
                        }) as ::core::ffi::c_int;
                } else {
                    __res = toupper(c);
                }
            } else {
                __res = *(*__ctype_toupper_loc()).offset(c as isize) as ::core::ffi::c_int;
            }
            __res
        }) - HU_FONTSTART;
        if c < 0 as ::core::ffi::c_int || c > HU_FONTSIZE {
            cx += 4 as ::core::ffi::c_int;
        } else {
            w = (*GAME.hu_stuff.hu_font[c as usize]).width as ::core::ffi::c_int;
            V_DrawPatch(GAME.alias(), cx, 180 as ::core::ffi::c_int, GAME.hu_stuff.hu_font[c as usize]);
            cx += w;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn F_CastDrawer() {
    let mut sprdef: *mut spritedef_t = ::core::ptr::null_mut::<spritedef_t>();
    let mut sprframe: *mut spriteframe_t = ::core::ptr::null_mut::<spriteframe_t>();
    let mut lump: ::core::ffi::c_int = 0;
    let mut flip: boolean = 0;
    let mut patch: *mut patch_t = ::core::ptr::null_mut::<patch_t>();
    V_DrawPatch(GAME.alias(), 
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        W_CacheLumpName(&mut GAME, 
            b"BOSSBACK\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
    F_CastPrint(GAME.f_finale.castorder[GAME.f_finale.castnum as usize].name);
    sprdef = GAME.r_things.sprites.offset((*GAME.f_finale.caststate).sprite as isize) as *mut spritedef_t;
    sprframe = (*sprdef)
        .spriteframes
        .offset(((*GAME.f_finale.caststate).frame & FF_FRAMEMASK) as isize) as *mut spriteframe_t;
    lump = (*sprframe).lump[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
    flip = (*sprframe).flip[0 as ::core::ffi::c_int as usize] as boolean;
    patch = W_CacheLumpNum(GAME.alias(), lump + GAME.r_data.firstspritelump, PU_CACHE as ::core::ffi::c_int) as *mut patch_t;
    if flip != 0 {
        V_DrawPatchFlipped(&mut GAME, 160 as ::core::ffi::c_int, 170 as ::core::ffi::c_int, patch);
    } else {
        V_DrawPatch(&mut GAME, 160 as ::core::ffi::c_int, 170 as ::core::ffi::c_int, patch);
    };
}
#[no_mangle]
pub unsafe extern "C" fn F_DrawPatchCol(
    mut x: ::core::ffi::c_int,
    mut patch: *mut patch_t,
    mut col: ::core::ffi::c_int,
) {
    let mut column: *mut column_t = ::core::ptr::null_mut::<column_t>();
    let mut source: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut dest: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut desttop: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut count: ::core::ffi::c_int = 0;
    column =
        (patch as *mut byte).offset((&raw const (*patch).columnofs as *const ::core::ffi::c_int).offset((col as isize)).read_unaligned() as isize) as *mut column_t;
    desttop = GAME.i_video.I_VideoBuffer.offset(x as isize);
    while (*column).topdelta as ::core::ffi::c_int != 0xff as ::core::ffi::c_int {
        source = (column as *mut byte).offset(3 as ::core::ffi::c_int as isize);
        dest = desttop.offset(((*column).topdelta as ::core::ffi::c_int * SCREENWIDTH) as isize);
        count = (*column).length as ::core::ffi::c_int;
        loop {
            let fresh3 = count;
            count = count - 1;
            if !(fresh3 != 0) {
                break;
            }
            let fresh4 = source;
            source = source.offset(1);
            *dest = *fresh4;
            dest = dest.offset(SCREENWIDTH as isize);
        }
        column = (column as *mut byte)
            .offset((*column).length as ::core::ffi::c_int as isize)
            .offset(4 as ::core::ffi::c_int as isize) as *mut column_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn F_BunnyScroll() {
    let mut scrolled: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_int = 0;
    let mut p1: *mut patch_t = ::core::ptr::null_mut::<patch_t>();
    let mut p2: *mut patch_t = ::core::ptr::null_mut::<patch_t>();
    let mut name: [::core::ffi::c_char; 10] = [0; 10];
    let mut stage: ::core::ffi::c_int = 0;
    static mut laststage: ::core::ffi::c_int = 0;
    p1 = W_CacheLumpName(&mut GAME, 
        b"PFUB2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        PU_LEVEL as ::core::ffi::c_int,
    ) as *mut patch_t;
    p2 = W_CacheLumpName(&mut GAME, 
        b"PFUB1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        PU_LEVEL as ::core::ffi::c_int,
    ) as *mut patch_t;
    V_MarkRect(&mut GAME, 
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        SCREENWIDTH,
        SCREENHEIGHT,
    );
    scrolled = 320 as ::core::ffi::c_int
        - (GAME.f_finale.finalecount as ::core::ffi::c_int - 230 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int;
    if scrolled > 320 as ::core::ffi::c_int {
        scrolled = 320 as ::core::ffi::c_int;
    }
    if scrolled < 0 as ::core::ffi::c_int {
        scrolled = 0 as ::core::ffi::c_int;
    }
    x = 0 as ::core::ffi::c_int;
    while x < SCREENWIDTH {
        if x + scrolled < 320 as ::core::ffi::c_int {
            F_DrawPatchCol(x, p1, x + scrolled);
        } else {
            F_DrawPatchCol(x, p2, x + scrolled - 320 as ::core::ffi::c_int);
        }
        x += 1;
    }
    if GAME.f_finale.finalecount < 1130 as ::core::ffi::c_uint {
        return;
    }
    if GAME.f_finale.finalecount < 1180 as ::core::ffi::c_uint {
        V_DrawPatch(GAME.alias(), 
            (SCREENWIDTH - 13 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                / 2 as ::core::ffi::c_int,
            (SCREENHEIGHT - 8 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
                / 2 as ::core::ffi::c_int,
            W_CacheLumpName(&mut GAME, 
                b"END0\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                PU_CACHE as ::core::ffi::c_int,
            ) as *mut patch_t,
        );
        laststage = 0 as ::core::ffi::c_int;
        return;
    }
    stage = GAME.f_finale.finalecount
        .wrapping_sub(1180 as ::core::ffi::c_uint)
        .wrapping_div(5 as ::core::ffi::c_uint) as ::core::ffi::c_int;
    if stage > 6 as ::core::ffi::c_int {
        stage = 6 as ::core::ffi::c_int;
    }
    if stage > laststage {
        S_StartSound(&mut GAME, NULL, sfx_pistol as ::core::ffi::c_int);
        laststage = stage;
    }
    snprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        10 as size_t,
        b"END%i\0" as *const u8 as *const ::core::ffi::c_char,
        stage,
    );
    V_DrawPatch(GAME.alias(), 
        (SCREENWIDTH - 13 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
            / 2 as ::core::ffi::c_int,
        (SCREENHEIGHT - 8 as ::core::ffi::c_int * 8 as ::core::ffi::c_int)
            / 2 as ::core::ffi::c_int,
        W_CacheLumpName(&mut GAME, 
            &raw mut name as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
}
unsafe extern "C" fn F_ArtScreenDrawer() {
    let mut lumpname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if GAME.g_game.gameepisode == 3 as ::core::ffi::c_int {
        F_BunnyScroll();
    } else {
        match GAME.g_game.gameepisode {
            1 => {
                if GAME.doomstat.gamemode as ::core::ffi::c_uint
                    == retail as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    lumpname = b"CREDIT\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                } else {
                    lumpname = b"HELP2\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                }
            }
            2 => {
                lumpname = b"VICTORY2\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
            4 => {
                lumpname = b"ENDPIC\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
            _ => return,
        }
        lumpname = lumpname;
        V_DrawPatch(GAME.alias(), 
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            W_CacheLumpName(&mut GAME, lumpname, PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn F_Drawer() {
    match GAME.f_finale.finalestage as ::core::ffi::c_uint {
        2 => {
            F_CastDrawer();
        }
        0 => {
            F_TextWrite();
        }
        1 => {
            F_ArtScreenDrawer();
        }
        _ => {}
    };
}

pub struct FFinaleState {
    pub finalestage: finalestage_t,
    pub finalecount: ::core::ffi::c_uint,
    pub textscreens: [textscreen_t; 22],
    pub finaletext: *mut ::core::ffi::c_char,
    pub finaleflat: *mut ::core::ffi::c_char,
    pub castorder: [castinfo_t; 18],
    pub castnum: ::core::ffi::c_int,
    pub casttics: ::core::ffi::c_int,
    pub caststate: *mut state_t,
    pub castdeath: boolean,
    pub castframes: ::core::ffi::c_int,
    pub castonmelee: ::core::ffi::c_int,
    pub castattacking: boolean,
}
impl FFinaleState {
    pub const fn new() -> Self {
        Self {
            finalestage: F_STAGE_TEXT,
            finalecount: 0,
            textscreens: [
    textscreen_t {
        mission: doom,
        episode: 1 as ::core::ffi::c_int,
        level: 8 as ::core::ffi::c_int,
        background: b"FLOOR4_8\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: E1TEXT.as_ptr() as *mut ::core::ffi::c_char,
    },
    textscreen_t {
        mission: doom,
        episode: 2 as ::core::ffi::c_int,
        level: 8 as ::core::ffi::c_int,
        background: b"SFLR6_1\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: E2TEXT.as_ptr() as *mut ::core::ffi::c_char,
    },
    textscreen_t {
        mission: doom,
        episode: 3 as ::core::ffi::c_int,
        level: 8 as ::core::ffi::c_int,
        background: b"MFLR8_4\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: E3TEXT.as_ptr() as *mut ::core::ffi::c_char,
    },
    textscreen_t {
        mission: doom,
        episode: 4 as ::core::ffi::c_int,
        level: 8 as ::core::ffi::c_int,
        background: b"MFLR8_3\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: E4TEXT.as_ptr() as *mut ::core::ffi::c_char,
    },
    textscreen_t {
        mission: doom2,
        episode: 1 as ::core::ffi::c_int,
        level: 6 as ::core::ffi::c_int,
        background: b"SLIME16\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: C1TEXT.as_ptr() as *mut ::core::ffi::c_char,
    },
    textscreen_t {
        mission: doom2,
        episode: 1 as ::core::ffi::c_int,
        level: 11 as ::core::ffi::c_int,
        background: b"RROCK14\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: C2TEXT.as_ptr() as *mut ::core::ffi::c_char,
    },
    textscreen_t {
        mission: doom2,
        episode: 1 as ::core::ffi::c_int,
        level: 20 as ::core::ffi::c_int,
        background: b"RROCK07\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: C3TEXT.as_ptr() as *mut ::core::ffi::c_char,
    },
    textscreen_t {
        mission: doom2,
        episode: 1 as ::core::ffi::c_int,
        level: 30 as ::core::ffi::c_int,
        background: b"RROCK17\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: C4TEXT.as_ptr() as *mut ::core::ffi::c_char,
    },
    textscreen_t {
        mission: doom2,
        episode: 1 as ::core::ffi::c_int,
        level: 15 as ::core::ffi::c_int,
        background: b"RROCK13\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: C5TEXT.as_ptr() as *mut ::core::ffi::c_char,
    },
    textscreen_t {
        mission: doom2,
        episode: 1 as ::core::ffi::c_int,
        level: 31 as ::core::ffi::c_int,
        background: b"RROCK19\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: C6TEXT.as_ptr() as *mut ::core::ffi::c_char,
    },
    textscreen_t {
        mission: pack_tnt,
        episode: 1 as ::core::ffi::c_int,
        level: 6 as ::core::ffi::c_int,
        background: b"SLIME16\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: T1TEXT.as_ptr() as *mut ::core::ffi::c_char,
    },
    textscreen_t {
        mission: pack_tnt,
        episode: 1 as ::core::ffi::c_int,
        level: 11 as ::core::ffi::c_int,
        background: b"RROCK14\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: T2TEXT.as_ptr() as *mut ::core::ffi::c_char,
    },
    textscreen_t {
        mission: pack_tnt,
        episode: 1 as ::core::ffi::c_int,
        level: 20 as ::core::ffi::c_int,
        background: b"RROCK07\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: T3TEXT.as_ptr() as *mut ::core::ffi::c_char,
    },
    textscreen_t {
        mission: pack_tnt,
        episode: 1 as ::core::ffi::c_int,
        level: 30 as ::core::ffi::c_int,
        background: b"RROCK17\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: T4TEXT.as_ptr() as *mut ::core::ffi::c_char,
    },
    textscreen_t {
        mission: pack_tnt,
        episode: 1 as ::core::ffi::c_int,
        level: 15 as ::core::ffi::c_int,
        background: b"RROCK13\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: T5TEXT.as_ptr() as *mut ::core::ffi::c_char,
    },
    textscreen_t {
        mission: pack_tnt,
        episode: 1 as ::core::ffi::c_int,
        level: 31 as ::core::ffi::c_int,
        background: b"RROCK19\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: T6TEXT.as_ptr() as *mut ::core::ffi::c_char,
    },
    textscreen_t {
        mission: pack_plut,
        episode: 1 as ::core::ffi::c_int,
        level: 6 as ::core::ffi::c_int,
        background: b"SLIME16\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: P1TEXT.as_ptr() as *mut ::core::ffi::c_char,
    },
    textscreen_t {
        mission: pack_plut,
        episode: 1 as ::core::ffi::c_int,
        level: 11 as ::core::ffi::c_int,
        background: b"RROCK14\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: P2TEXT.as_ptr() as *mut ::core::ffi::c_char,
    },
    textscreen_t {
        mission: pack_plut,
        episode: 1 as ::core::ffi::c_int,
        level: 20 as ::core::ffi::c_int,
        background: b"RROCK07\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: P3TEXT.as_ptr() as *mut ::core::ffi::c_char,
    },
    textscreen_t {
        mission: pack_plut,
        episode: 1 as ::core::ffi::c_int,
        level: 30 as ::core::ffi::c_int,
        background: b"RROCK17\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: P4TEXT.as_ptr() as *mut ::core::ffi::c_char,
    },
    textscreen_t {
        mission: pack_plut,
        episode: 1 as ::core::ffi::c_int,
        level: 15 as ::core::ffi::c_int,
        background: b"RROCK13\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: P5TEXT.as_ptr() as *mut ::core::ffi::c_char,
    },
    textscreen_t {
        mission: pack_plut,
        episode: 1 as ::core::ffi::c_int,
        level: 31 as ::core::ffi::c_int,
        background: b"RROCK19\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        text: P6TEXT.as_ptr() as *mut ::core::ffi::c_char,
    },
],
            finaletext: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
            finaleflat: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
            castorder: [
    castinfo_t {
        name: CC_ZOMBIE.as_ptr() as *mut ::core::ffi::c_char,
        type_0: MT_POSSESSED,
    },
    castinfo_t {
        name: CC_SHOTGUN.as_ptr() as *mut ::core::ffi::c_char,
        type_0: MT_SHOTGUY,
    },
    castinfo_t {
        name: CC_HEAVY.as_ptr() as *mut ::core::ffi::c_char,
        type_0: MT_CHAINGUY,
    },
    castinfo_t {
        name: CC_IMP.as_ptr() as *mut ::core::ffi::c_char,
        type_0: MT_TROOP,
    },
    castinfo_t {
        name: CC_DEMON.as_ptr() as *mut ::core::ffi::c_char,
        type_0: MT_SERGEANT,
    },
    castinfo_t {
        name: CC_LOST.as_ptr() as *mut ::core::ffi::c_char,
        type_0: MT_SKULL,
    },
    castinfo_t {
        name: CC_CACO.as_ptr() as *mut ::core::ffi::c_char,
        type_0: MT_HEAD,
    },
    castinfo_t {
        name: CC_HELL.as_ptr() as *mut ::core::ffi::c_char,
        type_0: MT_KNIGHT,
    },
    castinfo_t {
        name: CC_BARON.as_ptr() as *mut ::core::ffi::c_char,
        type_0: MT_BRUISER,
    },
    castinfo_t {
        name: CC_ARACH.as_ptr() as *mut ::core::ffi::c_char,
        type_0: MT_BABY,
    },
    castinfo_t {
        name: CC_PAIN.as_ptr() as *mut ::core::ffi::c_char,
        type_0: MT_PAIN,
    },
    castinfo_t {
        name: CC_REVEN.as_ptr() as *mut ::core::ffi::c_char,
        type_0: MT_UNDEAD,
    },
    castinfo_t {
        name: CC_MANCU.as_ptr() as *mut ::core::ffi::c_char,
        type_0: MT_FATSO,
    },
    castinfo_t {
        name: CC_ARCH.as_ptr() as *mut ::core::ffi::c_char,
        type_0: MT_VILE,
    },
    castinfo_t {
        name: CC_SPIDER.as_ptr() as *mut ::core::ffi::c_char,
        type_0: MT_SPIDER,
    },
    castinfo_t {
        name: CC_CYBER.as_ptr() as *mut ::core::ffi::c_char,
        type_0: MT_CYBORG,
    },
    castinfo_t {
        name: CC_HERO.as_ptr() as *mut ::core::ffi::c_char,
        type_0: MT_PLAYER,
    },
    castinfo_t {
        name: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        type_0: MT_PLAYER,
    },
],
            castnum: 0,
            casttics: 0,
            caststate: ::core::ptr::null::<state_t>() as *mut state_t,
            castdeath: 0,
            castframes: 0,
            castonmelee: 0,
            castattacking: 0,
        }
    }
}
