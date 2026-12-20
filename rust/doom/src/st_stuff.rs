use crate::types::*;
use crate::src::g_game::{G_DeferedInitNew};
use crate::src::i_video::{I_SetPalette};
use crate::src::m_cheat::{cht_CheckCheat, cht_GetParam};
use crate::src::m_misc::{M_snprintf};
use crate::src::m_random::{M_Random};
use crate::src::p_inter::{P_GivePower};
use crate::src::r_main::{R_PointToAngle2};
use crate::src::s_sound::{S_ChangeMusic};
use crate::src::st_lib::{STlib_init, STlib_initBinIcon, STlib_initMultIcon, STlib_initNum, STlib_initPercent, STlib_updateBinIcon, STlib_updateMultIcon, STlib_updateNum, STlib_updatePercent};
use crate::src::v_video::{V_CopyRect, V_DrawPatch, V_RestoreBuffer, V_UseBuffer};
use crate::src::w_wad::{W_CacheLumpName, W_CacheLumpNum, W_GetNumForName, W_ReleaseLumpName};
use crate::src::z_zone::{Z_Malloc};
use crate::src::game::GAME;
extern "C" {
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
}
pub const AM_MSGENTERED: ::core::ffi::c_int = 1634559232;
pub const AM_MSGEXITED: ::core::ffi::c_int = 1634564096;
#[no_mangle]
pub unsafe extern "C" fn ST_refreshBackground() {
    if GAME.st_stuff.st_statusbaron != 0 {
        V_UseBuffer(GAME.alias(), GAME.st_stuff.st_backing_screen);
        V_DrawPatch(GAME.alias(), ST_X, 0 as ::core::ffi::c_int, GAME.st_stuff.sbar);
        if GAME.g_game.netgame != 0 {
            V_DrawPatch(GAME.alias(), ST_FX, 0 as ::core::ffi::c_int, GAME.st_stuff.faceback);
        }
        V_RestoreBuffer(&mut GAME);
        V_CopyRect(GAME.alias(), 
            ST_X,
            0 as ::core::ffi::c_int,
            GAME.st_stuff.st_backing_screen,
            ST_WIDTH,
            ST_HEIGHT,
            ST_X,
            ST_Y,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn ST_Responder(mut ev: *mut event_t) -> boolean {
    let mut i: ::core::ffi::c_int = 0;
    if (*ev).type_0 as ::core::ffi::c_uint == ev_keyup as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*ev).data1 as ::core::ffi::c_uint & 0xffff0000 as ::core::ffi::c_uint
            == AM_MSGHEADER as ::core::ffi::c_uint
    {
        match (*ev).data1 {
            AM_MSGENTERED => {
                GAME.st_stuff.st_gamestate = AutomapState;
                GAME.st_stuff.st_firsttime = true_0 as boolean;
            }
            AM_MSGEXITED => {
                GAME.st_stuff.st_gamestate = FirstPersonState;
            }
            _ => {}
        }
    } else if (*ev).type_0 as ::core::ffi::c_uint
        == ev_keydown as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if GAME.g_game.netgame == 0 && GAME.g_game.gameskill as ::core::ffi::c_int != sk_nightmare as ::core::ffi::c_int {
            if cht_CheckCheat(&raw mut GAME.st_stuff.cheat_god, (*ev).data2 as ::core::ffi::c_char) != 0 {
                (*GAME.st_stuff.plyr).cheats ^= CF_GODMODE as ::core::ffi::c_int;
                if (*GAME.st_stuff.plyr).cheats & CF_GODMODE as ::core::ffi::c_int != 0 {
                    if !(*GAME.st_stuff.plyr).mo.is_null() {
                        (*(*GAME.st_stuff.plyr).mo).health = 100 as ::core::ffi::c_int;
                    }
                    (*GAME.st_stuff.plyr).health = deh_god_mode_health;
                    (*GAME.st_stuff.plyr).message = b"Degreelessness Mode On\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                } else {
                    (*GAME.st_stuff.plyr).message = b"Degreelessness Mode Off\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                }
            } else if cht_CheckCheat(&raw mut GAME.st_stuff.cheat_ammonokey, (*ev).data2 as ::core::ffi::c_char)
                != 0
            {
                (*GAME.st_stuff.plyr).armorpoints = deh_idfa_armor;
                (*GAME.st_stuff.plyr).armortype = deh_idfa_armor_class;
                i = 0 as ::core::ffi::c_int;
                while i < NUMWEAPONS as ::core::ffi::c_int {
                    (*GAME.st_stuff.plyr).weaponowned[i as usize] = true_0 as boolean;
                    i += 1;
                }
                i = 0 as ::core::ffi::c_int;
                while i < NUMAMMO as ::core::ffi::c_int {
                    (*GAME.st_stuff.plyr).ammo[i as usize] = (*GAME.st_stuff.plyr).maxammo[i as usize];
                    i += 1;
                }
                (*GAME.st_stuff.plyr).message = b"Ammo (no keys) Added\0" as *const u8
                    as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            } else if cht_CheckCheat(&raw mut GAME.st_stuff.cheat_ammo, (*ev).data2 as ::core::ffi::c_char) != 0 {
                (*GAME.st_stuff.plyr).armorpoints = deh_idkfa_armor;
                (*GAME.st_stuff.plyr).armortype = deh_idkfa_armor_class;
                i = 0 as ::core::ffi::c_int;
                while i < NUMWEAPONS as ::core::ffi::c_int {
                    (*GAME.st_stuff.plyr).weaponowned[i as usize] = true_0 as boolean;
                    i += 1;
                }
                i = 0 as ::core::ffi::c_int;
                while i < NUMAMMO as ::core::ffi::c_int {
                    (*GAME.st_stuff.plyr).ammo[i as usize] = (*GAME.st_stuff.plyr).maxammo[i as usize];
                    i += 1;
                }
                i = 0 as ::core::ffi::c_int;
                while i < NUMCARDS as ::core::ffi::c_int {
                    (*GAME.st_stuff.plyr).cards[i as usize] = true_0 as boolean;
                    i += 1;
                }
                (*GAME.st_stuff.plyr).message = b"Very Happy Ammo Added\0" as *const u8
                    as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            } else if cht_CheckCheat(&raw mut GAME.st_stuff.cheat_mus, (*ev).data2 as ::core::ffi::c_char) != 0 {
                let mut buf: [::core::ffi::c_char; 3] = [0; 3];
                let mut musnum: ::core::ffi::c_int = 0;
                (*GAME.st_stuff.plyr).message = b"Music Change\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                cht_GetParam(&raw mut GAME.st_stuff.cheat_mus, &raw mut buf as *mut ::core::ffi::c_char);
                if GAME.doomstat.gamemode as ::core::ffi::c_uint
                    == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
                    || (GAME.doomstat.gameversion as ::core::ffi::c_uint)
                        < exe_ultimate as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    musnum = mus_runnin as ::core::ffi::c_int
                        + (buf[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                            - '0' as i32)
                            * 10 as ::core::ffi::c_int
                        + buf[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                        - '0' as i32
                        - 1 as ::core::ffi::c_int;
                    if (buf[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int - '0' as i32)
                        * 10 as ::core::ffi::c_int
                        + buf[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                        - '0' as i32
                        > 35 as ::core::ffi::c_int
                    {
                        (*GAME.st_stuff.plyr).message = b"IMPOSSIBLE SELECTION\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char;
                    } else {
                        S_ChangeMusic(&mut GAME, musnum, 1 as ::core::ffi::c_int);
                    }
                } else {
                    musnum = mus_e1m1 as ::core::ffi::c_int
                        + (buf[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                            - '1' as i32)
                            * 9 as ::core::ffi::c_int
                        + (buf[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                            - '1' as i32);
                    if (buf[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int - '1' as i32)
                        * 9 as ::core::ffi::c_int
                        + buf[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                        - '1' as i32
                        > 31 as ::core::ffi::c_int
                    {
                        (*GAME.st_stuff.plyr).message = b"IMPOSSIBLE SELECTION\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char;
                    } else {
                        S_ChangeMusic(&mut GAME, musnum, 1 as ::core::ffi::c_int);
                    }
                }
            } else if (if GAME.doomstat.gamemission as ::core::ffi::c_uint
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
                && cht_CheckCheat(&raw mut GAME.st_stuff.cheat_noclip, (*ev).data2 as ::core::ffi::c_char) != 0
                || (if GAME.doomstat.gamemission as ::core::ffi::c_uint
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
                    && cht_CheckCheat(
                        &raw mut GAME.st_stuff.cheat_commercial_noclip,
                        (*ev).data2 as ::core::ffi::c_char,
                    ) != 0
            {
                (*GAME.st_stuff.plyr).cheats ^= CF_NOCLIP as ::core::ffi::c_int;
                if (*GAME.st_stuff.plyr).cheats & CF_NOCLIP as ::core::ffi::c_int != 0 {
                    (*GAME.st_stuff.plyr).message = b"No Clipping Mode ON\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                } else {
                    (*GAME.st_stuff.plyr).message = b"No Clipping Mode OFF\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                }
            }
            i = 0 as ::core::ffi::c_int;
            while i < 6 as ::core::ffi::c_int {
                if cht_CheckCheat(
                    (&raw mut GAME.st_stuff.cheat_powerup as *mut cheatseq_t).offset(i as isize)
                        as *mut cheatseq_t,
                    (*ev).data2 as ::core::ffi::c_char,
                ) != 0
                {
                    if (*GAME.st_stuff.plyr).powers[i as usize] == 0 {
                        P_GivePower(GAME.st_stuff.plyr, i);
                    } else if i != pw_strength as ::core::ffi::c_int {
                        (*GAME.st_stuff.plyr).powers[i as usize] = 1 as ::core::ffi::c_int;
                    } else {
                        (*GAME.st_stuff.plyr).powers[i as usize] = 0 as ::core::ffi::c_int;
                    }
                    (*GAME.st_stuff.plyr).message = b"Power-up Toggled\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                }
                i += 1;
            }
            if cht_CheckCheat(
                (&raw mut GAME.st_stuff.cheat_powerup as *mut cheatseq_t).offset(6 as ::core::ffi::c_int as isize)
                    as *mut cheatseq_t,
                (*ev).data2 as ::core::ffi::c_char,
            ) != 0
            {
                (*GAME.st_stuff.plyr).message = b"inVuln, Str, Inviso, Rad, Allmap, or Lite-amp\0" as *const u8
                    as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            } else if cht_CheckCheat(&raw mut GAME.st_stuff.cheat_choppers, (*ev).data2 as ::core::ffi::c_char)
                != 0
            {
                (*GAME.st_stuff.plyr).weaponowned[wp_chainsaw as ::core::ffi::c_int as usize] = true_0 as boolean;
                (*GAME.st_stuff.plyr).powers[pw_invulnerability as ::core::ffi::c_int as usize] = true_0;
                (*GAME.st_stuff.plyr).message = b"... doesn't suck - GM\0" as *const u8
                    as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            } else if cht_CheckCheat(&raw mut GAME.st_stuff.cheat_mypos, (*ev).data2 as ::core::ffi::c_char) != 0
            {
                static mut buf_0: [::core::ffi::c_char; 52] = [0; 52];
                M_snprintf(
                    &raw mut buf_0 as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 52]>() as size_t,
                    b"ang=0x%x;x,y=(0x%x,0x%x)\0" as *const u8 as *const ::core::ffi::c_char,
                    (*GAME.g_game.players[GAME.g_game.consoleplayer as usize].mo).angle,
                    (*GAME.g_game.players[GAME.g_game.consoleplayer as usize].mo).x,
                    (*GAME.g_game.players[GAME.g_game.consoleplayer as usize].mo).y,
                );
                (*GAME.st_stuff.plyr).message = &raw mut buf_0 as *mut ::core::ffi::c_char;
            }
        }
        if GAME.g_game.netgame == 0
            && cht_CheckCheat(&raw mut GAME.st_stuff.cheat_clev, (*ev).data2 as ::core::ffi::c_char) != 0
        {
            let mut buf_1: [::core::ffi::c_char; 3] = [0; 3];
            let mut epsd: ::core::ffi::c_int = 0;
            let mut map: ::core::ffi::c_int = 0;
            cht_GetParam(
                &raw mut GAME.st_stuff.cheat_clev,
                &raw mut buf_1 as *mut ::core::ffi::c_char,
            );
            if GAME.doomstat.gamemode as ::core::ffi::c_uint
                == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                epsd = 1 as ::core::ffi::c_int;
                map = (buf_1[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int - '0' as i32)
                    * 10 as ::core::ffi::c_int
                    + buf_1[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                    - '0' as i32;
            } else {
                epsd = buf_1[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int - '0' as i32;
                map = buf_1[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int - '0' as i32;
            }
            if GAME.doomstat.gameversion as ::core::ffi::c_uint
                == exe_chex as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                epsd = 1 as ::core::ffi::c_int;
            }
            if epsd < 1 as ::core::ffi::c_int {
                return false_0 as boolean;
            }
            if map < 1 as ::core::ffi::c_int {
                return false_0 as boolean;
            }
            if GAME.doomstat.gamemode as ::core::ffi::c_uint
                == retail as ::core::ffi::c_int as ::core::ffi::c_uint
                && (epsd > 4 as ::core::ffi::c_int || map > 9 as ::core::ffi::c_int)
            {
                return false_0 as boolean;
            }
            if GAME.doomstat.gamemode as ::core::ffi::c_uint
                == registered as ::core::ffi::c_int as ::core::ffi::c_uint
                && (epsd > 3 as ::core::ffi::c_int || map > 9 as ::core::ffi::c_int)
            {
                return false_0 as boolean;
            }
            if GAME.doomstat.gamemode as ::core::ffi::c_uint
                == shareware as ::core::ffi::c_int as ::core::ffi::c_uint
                && (epsd > 1 as ::core::ffi::c_int || map > 9 as ::core::ffi::c_int)
            {
                return false_0 as boolean;
            }
            if GAME.doomstat.gamemode as ::core::ffi::c_uint
                == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
                && (epsd > 1 as ::core::ffi::c_int || map > 40 as ::core::ffi::c_int)
            {
                return false_0 as boolean;
            }
            (*GAME.st_stuff.plyr).message = b"Changing Level...\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            G_DeferedInitNew(GAME.alias(), GAME.g_game.gameskill, epsd, map);
        }
    }
    return false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn ST_calcPainOffset() -> ::core::ffi::c_int {
    let mut health: ::core::ffi::c_int = 0;
    static mut lastcalc: ::core::ffi::c_int = 0;
    static mut oldhealth: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    health = if (*GAME.st_stuff.plyr).health > 100 as ::core::ffi::c_int {
        100 as ::core::ffi::c_int
    } else {
        (*GAME.st_stuff.plyr).health
    };
    if health != oldhealth {
        lastcalc = ST_FACESTRIDE
            * ((100 as ::core::ffi::c_int - health) * ST_NUMPAINFACES / 101 as ::core::ffi::c_int);
        oldhealth = health;
    }
    return lastcalc;
}
#[no_mangle]
pub unsafe extern "C" fn ST_updateFaceWidget() {
    let mut i: ::core::ffi::c_int = 0;
    let mut badguyangle: angle_t = 0;
    let mut diffang: angle_t = 0;
    static mut lastattackdown: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    static mut priority: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut doevilgrin: boolean = 0;
    if priority < 10 as ::core::ffi::c_int {
        if (*GAME.st_stuff.plyr).health == 0 {
            priority = 9 as ::core::ffi::c_int;
            GAME.st_stuff.st_faceindex = ST_DEADFACE;
            GAME.st_stuff.st_facecount = 1 as ::core::ffi::c_int;
        }
    }
    if priority < 9 as ::core::ffi::c_int {
        if (*GAME.st_stuff.plyr).bonuscount != 0 {
            doevilgrin = false_0 as boolean;
            i = 0 as ::core::ffi::c_int;
            while i < NUMWEAPONS as ::core::ffi::c_int {
                if GAME.st_stuff.oldweaponsowned[i as usize] != (*GAME.st_stuff.plyr).weaponowned[i as usize] {
                    doevilgrin = true_0 as boolean;
                    GAME.st_stuff.oldweaponsowned[i as usize] = (*GAME.st_stuff.plyr).weaponowned[i as usize];
                }
                i += 1;
            }
            if doevilgrin != 0 {
                priority = 8 as ::core::ffi::c_int;
                GAME.st_stuff.st_facecount = ST_EVILGRINCOUNT;
                GAME.st_stuff.st_faceindex = ST_calcPainOffset() + ST_EVILGRINOFFSET;
            }
        }
    }
    if priority < 8 as ::core::ffi::c_int {
        if (*GAME.st_stuff.plyr).damagecount != 0 && !(*GAME.st_stuff.plyr).attacker.is_null() && (*GAME.st_stuff.plyr).attacker != (*GAME.st_stuff.plyr).mo
        {
            priority = 7 as ::core::ffi::c_int;
            if (*GAME.st_stuff.plyr).health - GAME.st_stuff.st_oldhealth > ST_MUCHPAIN {
                GAME.st_stuff.st_facecount = ST_TURNCOUNT;
                GAME.st_stuff.st_faceindex = ST_calcPainOffset() + ST_OUCHOFFSET;
            } else {
                badguyangle = R_PointToAngle2(GAME.alias(), 
                    (*(*GAME.st_stuff.plyr).mo).x,
                    (*(*GAME.st_stuff.plyr).mo).y,
                    (*(*GAME.st_stuff.plyr).attacker).x,
                    (*(*GAME.st_stuff.plyr).attacker).y,
                );
                if badguyangle > (*(*GAME.st_stuff.plyr).mo).angle {
                    diffang = badguyangle.wrapping_sub((*(*GAME.st_stuff.plyr).mo).angle);
                    i = (diffang > ANG180) as ::core::ffi::c_int;
                } else {
                    diffang = (*(*GAME.st_stuff.plyr).mo).angle.wrapping_sub(badguyangle);
                    i = (diffang <= ANG180) as ::core::ffi::c_int;
                }
                GAME.st_stuff.st_facecount = ST_TURNCOUNT;
                GAME.st_stuff.st_faceindex = ST_calcPainOffset();
                if diffang < ANG45 as angle_t {
                    GAME.st_stuff.st_faceindex += ST_RAMPAGEOFFSET;
                } else if i != 0 {
                    GAME.st_stuff.st_faceindex += ST_TURNOFFSET;
                } else {
                    GAME.st_stuff.st_faceindex += ST_TURNOFFSET + 1 as ::core::ffi::c_int;
                }
            }
        }
    }
    if priority < 7 as ::core::ffi::c_int {
        if (*GAME.st_stuff.plyr).damagecount != 0 {
            if (*GAME.st_stuff.plyr).health - GAME.st_stuff.st_oldhealth > ST_MUCHPAIN {
                priority = 7 as ::core::ffi::c_int;
                GAME.st_stuff.st_facecount = ST_TURNCOUNT;
                GAME.st_stuff.st_faceindex = ST_calcPainOffset() + ST_OUCHOFFSET;
            } else {
                priority = 6 as ::core::ffi::c_int;
                GAME.st_stuff.st_facecount = ST_TURNCOUNT;
                GAME.st_stuff.st_faceindex = ST_calcPainOffset() + ST_RAMPAGEOFFSET;
            }
        }
    }
    if priority < 6 as ::core::ffi::c_int {
        if (*GAME.st_stuff.plyr).attackdown != 0 {
            if lastattackdown == -(1 as ::core::ffi::c_int) {
                lastattackdown = ST_RAMPAGEDELAY;
            } else {
                lastattackdown -= 1;
                if lastattackdown == 0 {
                    priority = 5 as ::core::ffi::c_int;
                    GAME.st_stuff.st_faceindex = ST_calcPainOffset() + ST_RAMPAGEOFFSET;
                    GAME.st_stuff.st_facecount = 1 as ::core::ffi::c_int;
                    lastattackdown = 1 as ::core::ffi::c_int;
                }
            }
        } else {
            lastattackdown = -(1 as ::core::ffi::c_int);
        }
    }
    if priority < 5 as ::core::ffi::c_int {
        if (*GAME.st_stuff.plyr).cheats & CF_GODMODE as ::core::ffi::c_int != 0
            || (*GAME.st_stuff.plyr).powers[pw_invulnerability as ::core::ffi::c_int as usize] != 0
        {
            priority = 4 as ::core::ffi::c_int;
            GAME.st_stuff.st_faceindex = ST_GODFACE;
            GAME.st_stuff.st_facecount = 1 as ::core::ffi::c_int;
        }
    }
    if GAME.st_stuff.st_facecount == 0 {
        GAME.st_stuff.st_faceindex = ST_calcPainOffset() + GAME.st_stuff.st_randomnumber % 3 as ::core::ffi::c_int;
        GAME.st_stuff.st_facecount = ST_STRAIGHTFACECOUNT;
        priority = 0 as ::core::ffi::c_int;
    }
    GAME.st_stuff.st_facecount -= 1;
}
#[no_mangle]
pub unsafe extern "C" fn ST_updateWidgets() {
    static mut largeammo: ::core::ffi::c_int = 1994 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    if GAME.d_items.weaponinfo[(*GAME.st_stuff.plyr).readyweapon as usize].ammo as ::core::ffi::c_uint
        == am_noammo as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        GAME.st_stuff.w_ready.num = &raw mut largeammo;
    } else {
        GAME.st_stuff.w_ready.num = (&raw mut (*GAME.st_stuff.plyr).ammo as *mut ::core::ffi::c_int).offset(
            (*(&raw mut GAME.d_items.weaponinfo as *mut weaponinfo_t).offset((*GAME.st_stuff.plyr).readyweapon as isize)).ammo
                as isize,
        ) as *mut ::core::ffi::c_int;
    }
    GAME.st_stuff.w_ready.data = (*GAME.st_stuff.plyr).readyweapon as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < 3 as ::core::ffi::c_int {
        GAME.st_stuff.keyboxes[i as usize] = if (*GAME.st_stuff.plyr).cards[i as usize] != 0 {
            i
        } else {
            -(1 as ::core::ffi::c_int)
        };
        if (*GAME.st_stuff.plyr).cards[(i + 3 as ::core::ffi::c_int) as usize] != 0 {
            GAME.st_stuff.keyboxes[i as usize] = i + 3 as ::core::ffi::c_int;
        }
        i += 1;
    }
    ST_updateFaceWidget();
    GAME.st_stuff.st_notdeathmatch = (GAME.g_game.deathmatch == 0) as ::core::ffi::c_int as boolean;
    GAME.st_stuff.st_armson = (GAME.st_stuff.st_statusbaron != 0 && GAME.g_game.deathmatch == 0) as ::core::ffi::c_int as boolean;
    GAME.st_stuff.st_fragson = (GAME.g_game.deathmatch != 0 && GAME.st_stuff.st_statusbaron != 0) as ::core::ffi::c_int as boolean;
    GAME.st_stuff.st_fragscount = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if i != GAME.g_game.consoleplayer {
            GAME.st_stuff.st_fragscount += (*GAME.st_stuff.plyr).frags[i as usize];
        } else {
            GAME.st_stuff.st_fragscount -= (*GAME.st_stuff.plyr).frags[i as usize];
        }
        i += 1;
    }
    GAME.st_stuff.st_msgcounter -= 1;
    if GAME.st_stuff.st_msgcounter == 0 {
        GAME.st_stuff.st_chat = GAME.st_stuff.st_oldchat;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ST_Ticker() {
    GAME.st_stuff.st_clock = GAME.st_stuff.st_clock.wrapping_add(1);
    GAME.st_stuff.st_randomnumber = M_Random(&mut GAME);
    ST_updateWidgets();
    GAME.st_stuff.st_oldhealth = (*GAME.st_stuff.plyr).health;
}
#[no_mangle]
pub unsafe extern "C" fn ST_doPaletteStuff() {
    let mut palette: ::core::ffi::c_int = 0;
    let mut pal: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut cnt: ::core::ffi::c_int = 0;
    let mut bzc: ::core::ffi::c_int = 0;
    cnt = (*GAME.st_stuff.plyr).damagecount;
    if (*GAME.st_stuff.plyr).powers[pw_strength as ::core::ffi::c_int as usize] != 0 {
        bzc = 12 as ::core::ffi::c_int
            - ((*GAME.st_stuff.plyr).powers[pw_strength as ::core::ffi::c_int as usize]
                >> 6 as ::core::ffi::c_int);
        if bzc > cnt {
            cnt = bzc;
        }
    }
    if cnt != 0 {
        palette = cnt + 7 as ::core::ffi::c_int >> 3 as ::core::ffi::c_int;
        if palette >= NUMREDPALS {
            palette = NUMREDPALS - 1 as ::core::ffi::c_int;
        }
        palette += STARTREDPALS;
    } else if (*GAME.st_stuff.plyr).bonuscount != 0 {
        palette = (*GAME.st_stuff.plyr).bonuscount + 7 as ::core::ffi::c_int >> 3 as ::core::ffi::c_int;
        if palette >= NUMBONUSPALS {
            palette = NUMBONUSPALS - 1 as ::core::ffi::c_int;
        }
        palette += STARTBONUSPALS;
    } else if (*GAME.st_stuff.plyr).powers[pw_ironfeet as ::core::ffi::c_int as usize]
        > 4 as ::core::ffi::c_int * 32 as ::core::ffi::c_int
        || (*GAME.st_stuff.plyr).powers[pw_ironfeet as ::core::ffi::c_int as usize] & 8 as ::core::ffi::c_int != 0
    {
        palette = RADIATIONPAL;
    } else {
        palette = 0 as ::core::ffi::c_int;
    }
    if GAME.doomstat.gameversion as ::core::ffi::c_uint == exe_chex as ::core::ffi::c_int as ::core::ffi::c_uint
        && palette >= STARTREDPALS
        && palette < STARTREDPALS + NUMREDPALS
    {
        palette = RADIATIONPAL;
    }
    if palette != GAME.st_stuff.st_palette {
        GAME.st_stuff.st_palette = palette;
        pal = (W_CacheLumpNum(GAME.alias(), GAME.st_stuff.lu_palette, PU_CACHE as ::core::ffi::c_int) as *mut byte)
            .offset((palette * 768 as ::core::ffi::c_int) as isize);
        I_SetPalette(&mut GAME, pal);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ST_drawWidgets(mut refresh: boolean) {
    let mut i: ::core::ffi::c_int = 0;
    GAME.st_stuff.st_armson = (GAME.st_stuff.st_statusbaron != 0 && GAME.g_game.deathmatch == 0) as ::core::ffi::c_int as boolean;
    GAME.st_stuff.st_fragson = (GAME.g_game.deathmatch != 0 && GAME.st_stuff.st_statusbaron != 0) as ::core::ffi::c_int as boolean;
    STlib_updateNum(&raw mut GAME.st_stuff.w_ready, refresh);
    i = 0 as ::core::ffi::c_int;
    while i < 4 as ::core::ffi::c_int {
        STlib_updateNum(
            (&raw mut GAME.st_stuff.w_ammo as *mut st_number_t).offset(i as isize) as *mut st_number_t,
            refresh,
        );
        STlib_updateNum(
            (&raw mut GAME.st_stuff.w_maxammo as *mut st_number_t).offset(i as isize) as *mut st_number_t,
            refresh,
        );
        i += 1;
    }
    STlib_updatePercent(&raw mut GAME.st_stuff.w_health, refresh as ::core::ffi::c_int);
    STlib_updatePercent(&raw mut GAME.st_stuff.w_armor, refresh as ::core::ffi::c_int);
    STlib_updateBinIcon(&raw mut GAME.st_stuff.w_armsbg, refresh);
    i = 0 as ::core::ffi::c_int;
    while i < 6 as ::core::ffi::c_int {
        STlib_updateMultIcon(
            (&raw mut GAME.st_stuff.w_arms as *mut st_multicon_t).offset(i as isize) as *mut st_multicon_t,
            refresh,
        );
        i += 1;
    }
    STlib_updateMultIcon(&raw mut GAME.st_stuff.w_faces, refresh);
    i = 0 as ::core::ffi::c_int;
    while i < 3 as ::core::ffi::c_int {
        STlib_updateMultIcon(
            (&raw mut GAME.st_stuff.w_keyboxes as *mut st_multicon_t).offset(i as isize) as *mut st_multicon_t,
            refresh,
        );
        i += 1;
    }
    STlib_updateNum(&raw mut GAME.st_stuff.w_frags, refresh);
}
#[no_mangle]
pub unsafe extern "C" fn ST_doRefresh() {
    GAME.st_stuff.st_firsttime = false_0 as boolean;
    ST_refreshBackground();
    ST_drawWidgets(true_0 as boolean);
}
#[no_mangle]
pub unsafe extern "C" fn ST_diffDraw() {
    ST_drawWidgets(false_0 as boolean);
}
#[no_mangle]
pub unsafe extern "C" fn ST_Drawer(mut fullscreen: boolean, mut refresh: boolean) {
    GAME.st_stuff.st_statusbaron = (fullscreen == 0 || GAME.am_map.automapactive != 0) as ::core::ffi::c_int as boolean;
    GAME.st_stuff.st_firsttime = (GAME.st_stuff.st_firsttime != 0 || refresh != 0) as ::core::ffi::c_int as boolean;
    ST_doPaletteStuff();
    if GAME.st_stuff.st_firsttime != 0 {
        ST_doRefresh();
    } else {
        ST_diffDraw();
    };
}
unsafe extern "C" fn ST_loadUnloadGraphics(mut callback: load_callback_t) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut facenum: ::core::ffi::c_int = 0;
    let mut namebuf: [::core::ffi::c_char; 9] = [0; 9];
    i = 0 as ::core::ffi::c_int;
    while i < 10 as ::core::ffi::c_int {
        snprintf(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            9 as size_t,
            b"STTNUM%d\0" as *const u8 as *const ::core::ffi::c_char,
            i,
        );
        callback.expect("non-null function pointer")(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            (&raw mut GAME.st_stuff.tallnum as *mut *mut patch_t).offset(i as isize) as *mut *mut patch_t,
        );
        snprintf(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            9 as size_t,
            b"STYSNUM%d\0" as *const u8 as *const ::core::ffi::c_char,
            i,
        );
        callback.expect("non-null function pointer")(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            (&raw mut GAME.st_stuff.shortnum as *mut *mut patch_t).offset(i as isize) as *mut *mut patch_t,
        );
        i += 1;
    }
    callback.expect("non-null function pointer")(
        b"STTPRCNT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut GAME.st_stuff.tallpercent,
    );
    i = 0 as ::core::ffi::c_int;
    while i < NUMCARDS as ::core::ffi::c_int {
        snprintf(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            9 as size_t,
            b"STKEYS%d\0" as *const u8 as *const ::core::ffi::c_char,
            i,
        );
        callback.expect("non-null function pointer")(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            (&raw mut GAME.st_stuff.keys as *mut *mut patch_t).offset(i as isize) as *mut *mut patch_t,
        );
        i += 1;
    }
    callback.expect("non-null function pointer")(
        b"STARMS\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut GAME.st_stuff.armsbg,
    );
    i = 0 as ::core::ffi::c_int;
    while i < 6 as ::core::ffi::c_int {
        snprintf(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            9 as size_t,
            b"STGNUM%d\0" as *const u8 as *const ::core::ffi::c_char,
            i + 2 as ::core::ffi::c_int,
        );
        callback.expect("non-null function pointer")(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            (&raw mut *(&raw mut GAME.st_stuff.arms as *mut [*mut patch_t; 2]).offset(i as isize)
                as *mut *mut patch_t)
                .offset(0 as ::core::ffi::c_int as isize) as *mut *mut patch_t,
        );
        GAME.st_stuff.arms[i as usize][1 as ::core::ffi::c_int as usize] =
            GAME.st_stuff.shortnum[(i + 2 as ::core::ffi::c_int) as usize];
        i += 1;
    }
    snprintf(
        &raw mut namebuf as *mut ::core::ffi::c_char,
        9 as size_t,
        b"STFB%d\0" as *const u8 as *const ::core::ffi::c_char,
        GAME.g_game.consoleplayer,
    );
    callback.expect("non-null function pointer")(
        &raw mut namebuf as *mut ::core::ffi::c_char,
        &raw mut GAME.st_stuff.faceback,
    );
    callback.expect("non-null function pointer")(
        b"STBAR\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut GAME.st_stuff.sbar,
    );
    facenum = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < ST_NUMPAINFACES {
        j = 0 as ::core::ffi::c_int;
        while j < ST_NUMSTRAIGHTFACES {
            snprintf(
                &raw mut namebuf as *mut ::core::ffi::c_char,
                9 as size_t,
                b"STFST%d%d\0" as *const u8 as *const ::core::ffi::c_char,
                i,
                j,
            );
            callback.expect("non-null function pointer")(
                &raw mut namebuf as *mut ::core::ffi::c_char,
                (&raw mut GAME.st_stuff.faces as *mut *mut patch_t).offset(facenum as isize) as *mut *mut patch_t,
            );
            facenum += 1;
            j += 1;
        }
        snprintf(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            9 as size_t,
            b"STFTR%d0\0" as *const u8 as *const ::core::ffi::c_char,
            i,
        );
        callback.expect("non-null function pointer")(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            (&raw mut GAME.st_stuff.faces as *mut *mut patch_t).offset(facenum as isize) as *mut *mut patch_t,
        );
        facenum += 1;
        snprintf(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            9 as size_t,
            b"STFTL%d0\0" as *const u8 as *const ::core::ffi::c_char,
            i,
        );
        callback.expect("non-null function pointer")(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            (&raw mut GAME.st_stuff.faces as *mut *mut patch_t).offset(facenum as isize) as *mut *mut patch_t,
        );
        facenum += 1;
        snprintf(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            9 as size_t,
            b"STFOUCH%d\0" as *const u8 as *const ::core::ffi::c_char,
            i,
        );
        callback.expect("non-null function pointer")(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            (&raw mut GAME.st_stuff.faces as *mut *mut patch_t).offset(facenum as isize) as *mut *mut patch_t,
        );
        facenum += 1;
        snprintf(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            9 as size_t,
            b"STFEVL%d\0" as *const u8 as *const ::core::ffi::c_char,
            i,
        );
        callback.expect("non-null function pointer")(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            (&raw mut GAME.st_stuff.faces as *mut *mut patch_t).offset(facenum as isize) as *mut *mut patch_t,
        );
        facenum += 1;
        snprintf(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            9 as size_t,
            b"STFKILL%d\0" as *const u8 as *const ::core::ffi::c_char,
            i,
        );
        callback.expect("non-null function pointer")(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            (&raw mut GAME.st_stuff.faces as *mut *mut patch_t).offset(facenum as isize) as *mut *mut patch_t,
        );
        facenum += 1;
        i += 1;
    }
    callback.expect("non-null function pointer")(
        b"STFGOD0\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        (&raw mut GAME.st_stuff.faces as *mut *mut patch_t).offset(facenum as isize) as *mut *mut patch_t,
    );
    facenum += 1;
    callback.expect("non-null function pointer")(
        b"STFDEAD0\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        (&raw mut GAME.st_stuff.faces as *mut *mut patch_t).offset(facenum as isize) as *mut *mut patch_t,
    );
    facenum += 1;
}
unsafe extern "C" fn ST_loadCallback(
    mut lumpname: *mut ::core::ffi::c_char,
    mut variable: *mut *mut patch_t,
) {
    *variable = W_CacheLumpName(&mut GAME, lumpname, PU_STATIC as ::core::ffi::c_int) as *mut patch_t;
}
#[no_mangle]
pub unsafe extern "C" fn ST_loadGraphics() {
    ST_loadUnloadGraphics(Some(
        ST_loadCallback as unsafe extern "C" fn(*mut ::core::ffi::c_char, *mut *mut patch_t) -> (),
    ));
}
#[no_mangle]
pub unsafe extern "C" fn ST_loadData() {
    GAME.st_stuff.lu_palette = W_GetNumForName(&mut GAME, 
        b"PLAYPAL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    ST_loadGraphics();
}
unsafe extern "C" fn ST_unloadCallback(
    mut lumpname: *mut ::core::ffi::c_char,
    mut variable: *mut *mut patch_t,
) {
    W_ReleaseLumpName(&mut GAME, lumpname);
    *variable = ::core::ptr::null_mut::<patch_t>();
}
#[no_mangle]
pub unsafe extern "C" fn ST_unloadGraphics() {
    ST_loadUnloadGraphics(Some(
        ST_unloadCallback
            as unsafe extern "C" fn(*mut ::core::ffi::c_char, *mut *mut patch_t) -> (),
    ));
}
#[no_mangle]
pub unsafe extern "C" fn ST_unloadData() {
    ST_unloadGraphics();
}
#[no_mangle]
pub unsafe extern "C" fn ST_initData() {
    let mut i: ::core::ffi::c_int = 0;
    GAME.st_stuff.st_firsttime = true_0 as boolean;
    GAME.st_stuff.plyr = (&raw mut GAME.g_game.players as *mut player_t).offset(GAME.g_game.consoleplayer as isize) as *mut player_t;
    GAME.st_stuff.st_clock = 0 as ::core::ffi::c_uint;
    GAME.st_stuff.st_chatstate = StartChatState;
    GAME.st_stuff.st_gamestate = FirstPersonState;
    GAME.st_stuff.st_statusbaron = true_0 as boolean;
    GAME.st_stuff.st_chat = false_0 as boolean;
    GAME.st_stuff.st_oldchat = GAME.st_stuff.st_chat;
    GAME.st_stuff.st_cursoron = false_0 as boolean;
    GAME.st_stuff.st_faceindex = 0 as ::core::ffi::c_int;
    GAME.st_stuff.st_palette = -(1 as ::core::ffi::c_int);
    GAME.st_stuff.st_oldhealth = -(1 as ::core::ffi::c_int);
    i = 0 as ::core::ffi::c_int;
    while i < NUMWEAPONS as ::core::ffi::c_int {
        GAME.st_stuff.oldweaponsowned[i as usize] = (*GAME.st_stuff.plyr).weaponowned[i as usize];
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < 3 as ::core::ffi::c_int {
        GAME.st_stuff.keyboxes[i as usize] = -(1 as ::core::ffi::c_int);
        i += 1;
    }
    STlib_init();
}
#[no_mangle]
pub unsafe extern "C" fn ST_createWidgets() {
    let mut i: ::core::ffi::c_int = 0;
    STlib_initNum(
        &raw mut GAME.st_stuff.w_ready,
        ST_AMMOX,
        ST_AMMOY,
        &raw mut GAME.st_stuff.tallnum as *mut *mut patch_t,
        (&raw mut (*GAME.st_stuff.plyr).ammo as *mut ::core::ffi::c_int).offset(
            (*(&raw mut GAME.d_items.weaponinfo as *mut weaponinfo_t).offset((*GAME.st_stuff.plyr).readyweapon as isize)).ammo
                as isize,
        ) as *mut ::core::ffi::c_int,
        &raw mut GAME.st_stuff.st_statusbaron,
        ST_AMMOWIDTH,
    );
    GAME.st_stuff.w_ready.data = (*GAME.st_stuff.plyr).readyweapon as ::core::ffi::c_int;
    STlib_initPercent(
        &raw mut GAME.st_stuff.w_health,
        ST_HEALTHX,
        ST_HEALTHY,
        &raw mut GAME.st_stuff.tallnum as *mut *mut patch_t,
        &raw mut (*GAME.st_stuff.plyr).health,
        &raw mut GAME.st_stuff.st_statusbaron,
        GAME.st_stuff.tallpercent,
    );
    STlib_initBinIcon(
        &raw mut GAME.st_stuff.w_armsbg,
        ST_ARMSBGX,
        ST_ARMSBGY,
        GAME.st_stuff.armsbg,
        &raw mut GAME.st_stuff.st_notdeathmatch,
        &raw mut GAME.st_stuff.st_statusbaron,
    );
    i = 0 as ::core::ffi::c_int;
    while i < 6 as ::core::ffi::c_int {
        STlib_initMultIcon(
            (&raw mut GAME.st_stuff.w_arms as *mut st_multicon_t).offset(i as isize) as *mut st_multicon_t,
            ST_ARMSX + i % 3 as ::core::ffi::c_int * ST_ARMSXSPACE,
            ST_ARMSY + i / 3 as ::core::ffi::c_int * ST_ARMSYSPACE,
            &raw mut *(&raw mut GAME.st_stuff.arms as *mut [*mut patch_t; 2]).offset(i as isize)
                as *mut *mut patch_t,
            (&raw mut (*GAME.st_stuff.plyr).weaponowned as *mut boolean)
                .offset((i + 1 as ::core::ffi::c_int) as isize) as *mut boolean
                as *mut ::core::ffi::c_int,
            &raw mut GAME.st_stuff.st_armson,
        );
        i += 1;
    }
    STlib_initNum(
        &raw mut GAME.st_stuff.w_frags,
        ST_FRAGSX,
        ST_FRAGSY,
        &raw mut GAME.st_stuff.tallnum as *mut *mut patch_t,
        &raw mut GAME.st_stuff.st_fragscount,
        &raw mut GAME.st_stuff.st_fragson,
        ST_FRAGSWIDTH,
    );
    STlib_initMultIcon(
        &raw mut GAME.st_stuff.w_faces,
        ST_FACESX,
        ST_FACESY,
        &raw mut GAME.st_stuff.faces as *mut *mut patch_t,
        &raw mut GAME.st_stuff.st_faceindex,
        &raw mut GAME.st_stuff.st_statusbaron,
    );
    STlib_initPercent(
        &raw mut GAME.st_stuff.w_armor,
        ST_ARMORX,
        ST_ARMORY,
        &raw mut GAME.st_stuff.tallnum as *mut *mut patch_t,
        &raw mut (*GAME.st_stuff.plyr).armorpoints,
        &raw mut GAME.st_stuff.st_statusbaron,
        GAME.st_stuff.tallpercent,
    );
    STlib_initMultIcon(
        (&raw mut GAME.st_stuff.w_keyboxes as *mut st_multicon_t).offset(0 as ::core::ffi::c_int as isize)
            as *mut st_multicon_t,
        ST_KEY0X,
        ST_KEY0Y,
        &raw mut GAME.st_stuff.keys as *mut *mut patch_t,
        (&raw mut GAME.st_stuff.keyboxes as *mut ::core::ffi::c_int).offset(0 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_int,
        &raw mut GAME.st_stuff.st_statusbaron,
    );
    STlib_initMultIcon(
        (&raw mut GAME.st_stuff.w_keyboxes as *mut st_multicon_t).offset(1 as ::core::ffi::c_int as isize)
            as *mut st_multicon_t,
        ST_KEY1X,
        ST_KEY1Y,
        &raw mut GAME.st_stuff.keys as *mut *mut patch_t,
        (&raw mut GAME.st_stuff.keyboxes as *mut ::core::ffi::c_int).offset(1 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_int,
        &raw mut GAME.st_stuff.st_statusbaron,
    );
    STlib_initMultIcon(
        (&raw mut GAME.st_stuff.w_keyboxes as *mut st_multicon_t).offset(2 as ::core::ffi::c_int as isize)
            as *mut st_multicon_t,
        ST_KEY2X,
        ST_KEY2Y,
        &raw mut GAME.st_stuff.keys as *mut *mut patch_t,
        (&raw mut GAME.st_stuff.keyboxes as *mut ::core::ffi::c_int).offset(2 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_int,
        &raw mut GAME.st_stuff.st_statusbaron,
    );
    STlib_initNum(
        (&raw mut GAME.st_stuff.w_ammo as *mut st_number_t).offset(0 as ::core::ffi::c_int as isize)
            as *mut st_number_t,
        ST_AMMO0X,
        ST_AMMO0Y,
        &raw mut GAME.st_stuff.shortnum as *mut *mut patch_t,
        (&raw mut (*GAME.st_stuff.plyr).ammo as *mut ::core::ffi::c_int).offset(0 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_int,
        &raw mut GAME.st_stuff.st_statusbaron,
        ST_AMMO0WIDTH,
    );
    STlib_initNum(
        (&raw mut GAME.st_stuff.w_ammo as *mut st_number_t).offset(1 as ::core::ffi::c_int as isize)
            as *mut st_number_t,
        ST_AMMO1X,
        ST_AMMO1Y,
        &raw mut GAME.st_stuff.shortnum as *mut *mut patch_t,
        (&raw mut (*GAME.st_stuff.plyr).ammo as *mut ::core::ffi::c_int).offset(1 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_int,
        &raw mut GAME.st_stuff.st_statusbaron,
        ST_AMMO1WIDTH,
    );
    STlib_initNum(
        (&raw mut GAME.st_stuff.w_ammo as *mut st_number_t).offset(2 as ::core::ffi::c_int as isize)
            as *mut st_number_t,
        ST_AMMO2X,
        ST_AMMO2Y,
        &raw mut GAME.st_stuff.shortnum as *mut *mut patch_t,
        (&raw mut (*GAME.st_stuff.plyr).ammo as *mut ::core::ffi::c_int).offset(2 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_int,
        &raw mut GAME.st_stuff.st_statusbaron,
        ST_AMMO2WIDTH,
    );
    STlib_initNum(
        (&raw mut GAME.st_stuff.w_ammo as *mut st_number_t).offset(3 as ::core::ffi::c_int as isize)
            as *mut st_number_t,
        ST_AMMO3X,
        ST_AMMO3Y,
        &raw mut GAME.st_stuff.shortnum as *mut *mut patch_t,
        (&raw mut (*GAME.st_stuff.plyr).ammo as *mut ::core::ffi::c_int).offset(3 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_int,
        &raw mut GAME.st_stuff.st_statusbaron,
        ST_AMMO3WIDTH,
    );
    STlib_initNum(
        (&raw mut GAME.st_stuff.w_maxammo as *mut st_number_t).offset(0 as ::core::ffi::c_int as isize)
            as *mut st_number_t,
        ST_MAXAMMO0X,
        ST_MAXAMMO0Y,
        &raw mut GAME.st_stuff.shortnum as *mut *mut patch_t,
        (&raw mut (*GAME.st_stuff.plyr).maxammo as *mut ::core::ffi::c_int)
            .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_int,
        &raw mut GAME.st_stuff.st_statusbaron,
        ST_MAXAMMO0WIDTH,
    );
    STlib_initNum(
        (&raw mut GAME.st_stuff.w_maxammo as *mut st_number_t).offset(1 as ::core::ffi::c_int as isize)
            as *mut st_number_t,
        ST_MAXAMMO1X,
        ST_MAXAMMO1Y,
        &raw mut GAME.st_stuff.shortnum as *mut *mut patch_t,
        (&raw mut (*GAME.st_stuff.plyr).maxammo as *mut ::core::ffi::c_int)
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_int,
        &raw mut GAME.st_stuff.st_statusbaron,
        ST_MAXAMMO1WIDTH,
    );
    STlib_initNum(
        (&raw mut GAME.st_stuff.w_maxammo as *mut st_number_t).offset(2 as ::core::ffi::c_int as isize)
            as *mut st_number_t,
        ST_MAXAMMO2X,
        ST_MAXAMMO2Y,
        &raw mut GAME.st_stuff.shortnum as *mut *mut patch_t,
        (&raw mut (*GAME.st_stuff.plyr).maxammo as *mut ::core::ffi::c_int)
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_int,
        &raw mut GAME.st_stuff.st_statusbaron,
        ST_MAXAMMO2WIDTH,
    );
    STlib_initNum(
        (&raw mut GAME.st_stuff.w_maxammo as *mut st_number_t).offset(3 as ::core::ffi::c_int as isize)
            as *mut st_number_t,
        ST_MAXAMMO3X,
        ST_MAXAMMO3Y,
        &raw mut GAME.st_stuff.shortnum as *mut *mut patch_t,
        (&raw mut (*GAME.st_stuff.plyr).maxammo as *mut ::core::ffi::c_int)
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_int,
        &raw mut GAME.st_stuff.st_statusbaron,
        ST_MAXAMMO3WIDTH,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ST_Start() {
    if GAME.st_stuff.st_stopped == 0 {
        ST_Stop();
    }
    ST_initData();
    ST_createWidgets();
    GAME.st_stuff.st_stopped = false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn ST_Stop() {
    if GAME.st_stuff.st_stopped != 0 {
        return;
    }
    I_SetPalette(GAME.alias(), W_CacheLumpNum(GAME.alias(), GAME.st_stuff.lu_palette, PU_CACHE as ::core::ffi::c_int) as *mut byte);
    GAME.st_stuff.st_stopped = true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn ST_Init() {
    ST_loadData();
    GAME.st_stuff.st_backing_screen = Z_Malloc(&mut GAME, 
        ST_WIDTH * ST_HEIGHT,
        PU_STATIC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut byte;
}
unsafe extern "C" fn run_static_initializers() {
    GAME.st_stuff.cheat_clev = cheatseq_t {
        sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
            *b"idclev\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
        sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
        parameter_chars: 2 as ::core::ffi::c_int,
        chars_read: 0 as size_t,
        param_chars_read: 0 as ::core::ffi::c_int,
        parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"\0\0\0\0\0"),
    };
    GAME.st_stuff.cheat_mypos = cheatseq_t {
        sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
            *b"idmypos\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
        sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        parameter_chars: 0 as ::core::ffi::c_int,
        chars_read: 0 as size_t,
        param_chars_read: 0 as ::core::ffi::c_int,
        parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"\0\0\0\0\0"),
    };
    GAME.st_stuff.cheat_choppers = cheatseq_t {
        sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
            *b"idchoppers\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
        sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        parameter_chars: 0 as ::core::ffi::c_int,
        chars_read: 0 as size_t,
        param_chars_read: 0 as ::core::ffi::c_int,
        parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"\0\0\0\0\0"),
    };
    GAME.st_stuff.cheat_powerup = [
        cheatseq_t {
            sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
                *b"idbeholdv\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
            parameter_chars: 0 as ::core::ffi::c_int,
            chars_read: 0 as size_t,
            param_chars_read: 0 as ::core::ffi::c_int,
            parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(
                *b"\0\0\0\0\0",
            ),
        },
        cheatseq_t {
            sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
                *b"idbeholds\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
            parameter_chars: 0 as ::core::ffi::c_int,
            chars_read: 0 as size_t,
            param_chars_read: 0 as ::core::ffi::c_int,
            parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(
                *b"\0\0\0\0\0",
            ),
        },
        cheatseq_t {
            sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
                *b"idbeholdi\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
            parameter_chars: 0 as ::core::ffi::c_int,
            chars_read: 0 as size_t,
            param_chars_read: 0 as ::core::ffi::c_int,
            parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(
                *b"\0\0\0\0\0",
            ),
        },
        cheatseq_t {
            sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
                *b"idbeholdr\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
            parameter_chars: 0 as ::core::ffi::c_int,
            chars_read: 0 as size_t,
            param_chars_read: 0 as ::core::ffi::c_int,
            parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(
                *b"\0\0\0\0\0",
            ),
        },
        cheatseq_t {
            sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
                *b"idbeholda\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
            parameter_chars: 0 as ::core::ffi::c_int,
            chars_read: 0 as size_t,
            param_chars_read: 0 as ::core::ffi::c_int,
            parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(
                *b"\0\0\0\0\0",
            ),
        },
        cheatseq_t {
            sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
                *b"idbeholdl\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
            parameter_chars: 0 as ::core::ffi::c_int,
            chars_read: 0 as size_t,
            param_chars_read: 0 as ::core::ffi::c_int,
            parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(
                *b"\0\0\0\0\0",
            ),
        },
        cheatseq_t {
            sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
                *b"idbehold\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
            parameter_chars: 0 as ::core::ffi::c_int,
            chars_read: 0 as size_t,
            param_chars_read: 0 as ::core::ffi::c_int,
            parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(
                *b"\0\0\0\0\0",
            ),
        },
    ];
    GAME.st_stuff.cheat_commercial_noclip = cheatseq_t {
        sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
            *b"idclip\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
        sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
        parameter_chars: 0 as ::core::ffi::c_int,
        chars_read: 0 as size_t,
        param_chars_read: 0 as ::core::ffi::c_int,
        parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"\0\0\0\0\0"),
    };
    GAME.st_stuff.cheat_noclip = cheatseq_t {
        sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
            *b"idspispopd\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
        sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        parameter_chars: 0 as ::core::ffi::c_int,
        chars_read: 0 as size_t,
        param_chars_read: 0 as ::core::ffi::c_int,
        parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"\0\0\0\0\0"),
    };
    GAME.st_stuff.cheat_mus = cheatseq_t {
        sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
            *b"idmus\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
        sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
        parameter_chars: 2 as ::core::ffi::c_int,
        chars_read: 0 as size_t,
        param_chars_read: 0 as ::core::ffi::c_int,
        parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"\0\0\0\0\0"),
    };
    GAME.st_stuff.cheat_ammo = cheatseq_t {
        sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
            *b"idkfa\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
        sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
        parameter_chars: 0 as ::core::ffi::c_int,
        chars_read: 0 as size_t,
        param_chars_read: 0 as ::core::ffi::c_int,
        parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"\0\0\0\0\0"),
    };
    GAME.st_stuff.cheat_ammonokey = cheatseq_t {
        sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
            *b"idfa\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
        sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        parameter_chars: 0 as ::core::ffi::c_int,
        chars_read: 0 as size_t,
        param_chars_read: 0 as ::core::ffi::c_int,
        parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"\0\0\0\0\0"),
    };
    GAME.st_stuff.cheat_god = cheatseq_t {
        sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
            *b"iddqd\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
        sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
        parameter_chars: 0 as ::core::ffi::c_int,
        chars_read: 0 as size_t,
        param_chars_read: 0 as ::core::ffi::c_int,
        parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"\0\0\0\0\0"),
    };
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];

pub struct StStuffState {
    pub st_backing_screen: *mut byte,
    pub plyr: *mut player_t,
    pub st_firsttime: boolean,
    pub lu_palette: ::core::ffi::c_int,
    pub st_clock: ::core::ffi::c_uint,
    pub st_msgcounter: ::core::ffi::c_int,
    pub st_chatstate: st_chatstateenum_t,
    pub st_gamestate: st_stateenum_t,
    pub st_statusbaron: boolean,
    pub st_chat: boolean,
    pub st_oldchat: boolean,
    pub st_cursoron: boolean,
    pub st_notdeathmatch: boolean,
    pub st_armson: boolean,
    pub st_fragson: boolean,
    pub sbar: *mut patch_t,
    pub tallnum: [*mut patch_t; 10],
    pub tallpercent: *mut patch_t,
    pub shortnum: [*mut patch_t; 10],
    pub keys: [*mut patch_t; 6],
    pub faces: [*mut patch_t; 42],
    pub faceback: *mut patch_t,
    pub armsbg: *mut patch_t,
    pub arms: [[*mut patch_t; 2]; 6],
    pub w_ready: st_number_t,
    pub w_frags: st_number_t,
    pub w_health: st_percent_t,
    pub w_armsbg: st_binicon_t,
    pub w_arms: [st_multicon_t; 6],
    pub w_faces: st_multicon_t,
    pub w_keyboxes: [st_multicon_t; 3],
    pub w_armor: st_percent_t,
    pub w_ammo: [st_number_t; 4],
    pub w_maxammo: [st_number_t; 4],
    pub st_fragscount: ::core::ffi::c_int,
    pub st_oldhealth: ::core::ffi::c_int,
    pub oldweaponsowned: [boolean; 9],
    pub st_facecount: ::core::ffi::c_int,
    pub st_faceindex: ::core::ffi::c_int,
    pub keyboxes: [::core::ffi::c_int; 3],
    pub st_randomnumber: ::core::ffi::c_int,
    pub cheat_mus: cheatseq_t,
    pub cheat_god: cheatseq_t,
    pub cheat_ammo: cheatseq_t,
    pub cheat_ammonokey: cheatseq_t,
    pub cheat_noclip: cheatseq_t,
    pub cheat_commercial_noclip: cheatseq_t,
    pub cheat_powerup: [cheatseq_t; 7],
    pub cheat_choppers: cheatseq_t,
    pub cheat_clev: cheatseq_t,
    pub cheat_mypos: cheatseq_t,
    pub st_palette: ::core::ffi::c_int,
    pub st_stopped: boolean,
}
impl StStuffState {
    pub const fn new() -> Self {
        Self {
            st_backing_screen: ::core::ptr::null::<byte>() as *mut byte,
            plyr: ::core::ptr::null::<player_t>() as *mut player_t,
            st_firsttime: 0,
            lu_palette: 0,
            st_clock: 0,
            st_msgcounter: 0 as ::core::ffi::c_int,
            st_chatstate: StartChatState,
            st_gamestate: AutomapState,
            st_statusbaron: 0,
            st_chat: 0,
            st_oldchat: 0,
            st_cursoron: 0,
            st_notdeathmatch: 0,
            st_armson: 0,
            st_fragson: 0,
            sbar: ::core::ptr::null::<patch_t>() as *mut patch_t,
            tallnum: [::core::ptr::null::<patch_t>() as *mut patch_t; 10],
            tallpercent: ::core::ptr::null::<patch_t>() as *mut patch_t,
            shortnum: [::core::ptr::null::<patch_t>() as *mut patch_t; 10],
            keys: [::core::ptr::null::<patch_t>() as *mut patch_t; 6],
            faces: [::core::ptr::null::<patch_t>() as *mut patch_t; 42],
            faceback: ::core::ptr::null::<patch_t>() as *mut patch_t,
            armsbg: ::core::ptr::null::<patch_t>() as *mut patch_t,
            arms: [[::core::ptr::null::<patch_t>() as *mut patch_t; 2]; 6],
            w_ready: st_number_t {
    x: 0,
    y: 0,
    width: 0,
    oldnum: 0,
    num: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
    on: ::core::ptr::null::<boolean>() as *mut boolean,
    p: ::core::ptr::null::<*mut patch_t>() as *mut *mut patch_t,
    data: 0,
},
            w_frags: st_number_t {
    x: 0,
    y: 0,
    width: 0,
    oldnum: 0,
    num: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
    on: ::core::ptr::null::<boolean>() as *mut boolean,
    p: ::core::ptr::null::<*mut patch_t>() as *mut *mut patch_t,
    data: 0,
},
            w_health: st_percent_t {
    n: st_number_t {
        x: 0,
        y: 0,
        width: 0,
        oldnum: 0,
        num: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
        on: ::core::ptr::null::<boolean>() as *mut boolean,
        p: ::core::ptr::null::<*mut patch_t>() as *mut *mut patch_t,
        data: 0,
    },
    p: ::core::ptr::null::<patch_t>() as *mut patch_t,
},
            w_armsbg: st_binicon_t {
    x: 0,
    y: 0,
    oldval: 0,
    val: ::core::ptr::null::<boolean>() as *mut boolean,
    on: ::core::ptr::null::<boolean>() as *mut boolean,
    p: ::core::ptr::null::<patch_t>() as *mut patch_t,
    data: 0,
},
            w_arms: [st_multicon_t {
    x: 0,
    y: 0,
    oldinum: 0,
    inum: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
    on: ::core::ptr::null::<boolean>() as *mut boolean,
    p: ::core::ptr::null::<*mut patch_t>() as *mut *mut patch_t,
    data: 0,
}; 6],
            w_faces: st_multicon_t {
    x: 0,
    y: 0,
    oldinum: 0,
    inum: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
    on: ::core::ptr::null::<boolean>() as *mut boolean,
    p: ::core::ptr::null::<*mut patch_t>() as *mut *mut patch_t,
    data: 0,
},
            w_keyboxes: [st_multicon_t {
    x: 0,
    y: 0,
    oldinum: 0,
    inum: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
    on: ::core::ptr::null::<boolean>() as *mut boolean,
    p: ::core::ptr::null::<*mut patch_t>() as *mut *mut patch_t,
    data: 0,
}; 3],
            w_armor: st_percent_t {
    n: st_number_t {
        x: 0,
        y: 0,
        width: 0,
        oldnum: 0,
        num: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
        on: ::core::ptr::null::<boolean>() as *mut boolean,
        p: ::core::ptr::null::<*mut patch_t>() as *mut *mut patch_t,
        data: 0,
    },
    p: ::core::ptr::null::<patch_t>() as *mut patch_t,
},
            w_ammo: [st_number_t {
    x: 0,
    y: 0,
    width: 0,
    oldnum: 0,
    num: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
    on: ::core::ptr::null::<boolean>() as *mut boolean,
    p: ::core::ptr::null::<*mut patch_t>() as *mut *mut patch_t,
    data: 0,
}; 4],
            w_maxammo: [st_number_t {
    x: 0,
    y: 0,
    width: 0,
    oldnum: 0,
    num: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
    on: ::core::ptr::null::<boolean>() as *mut boolean,
    p: ::core::ptr::null::<*mut patch_t>() as *mut *mut patch_t,
    data: 0,
}; 4],
            st_fragscount: 0,
            st_oldhealth: -(1 as ::core::ffi::c_int),
            oldweaponsowned: [0; 9],
            st_facecount: 0 as ::core::ffi::c_int,
            st_faceindex: 0 as ::core::ffi::c_int,
            keyboxes: [0; 3],
            st_randomnumber: 0,
            cheat_mus: cheatseq_t {
    sequence: [0; 25],
    sequence_len: 0,
    parameter_chars: 0,
    chars_read: 0,
    param_chars_read: 0,
    parameter_buf: [0; 5],
},
            cheat_god: cheatseq_t {
    sequence: [0; 25],
    sequence_len: 0,
    parameter_chars: 0,
    chars_read: 0,
    param_chars_read: 0,
    parameter_buf: [0; 5],
},
            cheat_ammo: cheatseq_t {
    sequence: [0; 25],
    sequence_len: 0,
    parameter_chars: 0,
    chars_read: 0,
    param_chars_read: 0,
    parameter_buf: [0; 5],
},
            cheat_ammonokey: cheatseq_t {
    sequence: [0; 25],
    sequence_len: 0,
    parameter_chars: 0,
    chars_read: 0,
    param_chars_read: 0,
    parameter_buf: [0; 5],
},
            cheat_noclip: cheatseq_t {
    sequence: [0; 25],
    sequence_len: 0,
    parameter_chars: 0,
    chars_read: 0,
    param_chars_read: 0,
    parameter_buf: [0; 5],
},
            cheat_commercial_noclip: cheatseq_t {
    sequence: [0; 25],
    sequence_len: 0,
    parameter_chars: 0,
    chars_read: 0,
    param_chars_read: 0,
    parameter_buf: [0; 5],
},
            cheat_powerup: [cheatseq_t {
    sequence: [0; 25],
    sequence_len: 0,
    parameter_chars: 0,
    chars_read: 0,
    param_chars_read: 0,
    parameter_buf: [0; 5],
}; 7],
            cheat_choppers: cheatseq_t {
    sequence: [0; 25],
    sequence_len: 0,
    parameter_chars: 0,
    chars_read: 0,
    param_chars_read: 0,
    parameter_buf: [0; 5],
},
            cheat_clev: cheatseq_t {
    sequence: [0; 25],
    sequence_len: 0,
    parameter_chars: 0,
    chars_read: 0,
    param_chars_read: 0,
    parameter_buf: [0; 5],
},
            cheat_mypos: cheatseq_t {
    sequence: [0; 25],
    sequence_len: 0,
    parameter_chars: 0,
    chars_read: 0,
    param_chars_read: 0,
    parameter_buf: [0; 5],
},
            st_palette: 0 as ::core::ffi::c_int,
            st_stopped: true_0 as boolean,
        }
    }
}
