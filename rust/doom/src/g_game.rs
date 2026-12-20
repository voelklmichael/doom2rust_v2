use crate::types::*;
use crate::src::am_map::{AM_Responder, AM_Stop, AM_Ticker};
use crate::src::d_main::{D_AdvanceDemo, D_PageTicker};
use crate::src::f_finale::{F_Responder, F_StartFinale, F_Ticker};
use crate::src::hu_stuff::{HU_Responder, HU_Ticker, HU_dequeueChatChar};
use crate::src::i_system::{I_Error, I_Quit};
use crate::src::i_timer::{I_GetTime};
use crate::src::m_argv::{M_CheckParm, M_CheckParmWithArgs};
use crate::src::m_controls::{key_weapon1, key_weapon2, key_weapon3, key_weapon4, key_weapon5, key_weapon6, key_weapon7, key_weapon8};
use crate::src::m_menu::{M_StartControlPanel};
use crate::src::m_misc::{M_StringCopy, M_TempFile, M_WriteFile, M_snprintf};
use crate::src::m_random::{M_ClearRandom, P_Random};
use crate::src::p_map::{P_CheckPosition};
use crate::src::p_mobj::{P_RemoveMobj, P_SpawnMobj, P_SpawnPlayer};
use crate::src::p_saveg::{P_ArchivePlayers, P_ArchiveSpecials, P_ArchiveThinkers, P_ArchiveWorld, P_ReadSaveGameEOF, P_ReadSaveGameHeader, P_SaveGameFile, P_TempSaveGameFile, P_UnArchivePlayers, P_UnArchiveSpecials, P_UnArchiveThinkers, P_UnArchiveWorld, P_WriteSaveGameEOF, P_WriteSaveGameHeader};
use crate::src::p_setup::{P_SetupLevel, playerstarts};
use crate::src::p_tick::{P_Ticker};
use crate::src::r_data::{R_FlatNumForName, R_TextureNumForName};
use crate::src::r_draw::{R_FillBackScreen};
use crate::src::r_main::{R_ExecuteSetViewSize, R_PointInSubsector};
use crate::src::s_sound::{S_PauseSound, S_ResumeSound, S_StartSound};
use crate::src::st_stuff::{ST_Responder, ST_Ticker};
use crate::src::statdump::{StatCopy};
use crate::src::v_video::{V_ScreenShot};
use crate::src::w_wad::{W_CacheLumpName, W_CheckNumForName, W_ReleaseLumpName};
use crate::src::wi_stuff::{WI_End, WI_Start, WI_Ticker};
use crate::src::z_zone::{Z_CheckHeap, Z_Free, Z_Malloc};
use crate::src::game::GAME;
extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn remove(__filename: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn rename(
        __old: *const ::core::ffi::c_char,
        __new: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn ftell(__stream: *mut FILE) -> ::core::ffi::c_long;
}
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
static mut weapon_keys: [*mut ::core::ffi::c_int; 8] = unsafe {
    [
        &raw const key_weapon1 as *mut ::core::ffi::c_int,
        &raw const key_weapon2 as *mut ::core::ffi::c_int,
        &raw const key_weapon3 as *mut ::core::ffi::c_int,
        &raw const key_weapon4 as *mut ::core::ffi::c_int,
        &raw const key_weapon5 as *mut ::core::ffi::c_int,
        &raw const key_weapon6 as *mut ::core::ffi::c_int,
        &raw const key_weapon7 as *mut ::core::ffi::c_int,
        &raw const key_weapon8 as *mut ::core::ffi::c_int,
    ]
};
#[no_mangle]
pub unsafe extern "C" fn G_CmdChecksum(mut cmd: *mut ticcmd_t) -> ::core::ffi::c_int {
    let mut i: size_t = 0;
    let mut sum: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    i = 0 as size_t;
    while i
        < (::core::mem::size_of::<ticcmd_t>() as usize)
            .wrapping_div(4 as usize)
            .wrapping_sub(1 as usize)
    {
        sum += *(cmd as *mut ::core::ffi::c_int).offset(i as isize);
        i = i.wrapping_add(1);
    }
    return sum;
}
unsafe extern "C" fn WeaponSelectable(mut weapon: weapontype_t) -> boolean {
    if weapon as ::core::ffi::c_uint == wp_supershotgun as ::core::ffi::c_int as ::core::ffi::c_uint
        && (if GAME.doomstat.gamemission as ::core::ffi::c_uint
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
        return false_0 as boolean;
    }
    if (weapon as ::core::ffi::c_uint == wp_plasma as ::core::ffi::c_int as ::core::ffi::c_uint
        || weapon as ::core::ffi::c_uint == wp_bfg as ::core::ffi::c_int as ::core::ffi::c_uint)
        && GAME.doomstat.gamemission as ::core::ffi::c_uint == doom as ::core::ffi::c_int as ::core::ffi::c_uint
        && GAME.doomstat.gamemode as ::core::ffi::c_uint == shareware as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return false_0 as boolean;
    }
    if GAME.g_game.players[GAME.g_game.consoleplayer as usize].weaponowned[weapon as usize] == 0 {
        return false_0 as boolean;
    }
    if weapon as ::core::ffi::c_uint == wp_fist as ::core::ffi::c_int as ::core::ffi::c_uint
        && GAME.g_game.players[GAME.g_game.consoleplayer as usize].weaponowned[wp_chainsaw as ::core::ffi::c_int as usize]
            != 0
        && GAME.g_game.players[GAME.g_game.consoleplayer as usize].powers[pw_strength as ::core::ffi::c_int as usize] == 0
    {
        return false_0 as boolean;
    }
    return true_0 as boolean;
}
unsafe extern "C" fn G_NextWeapon(mut direction: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut weapon: weapontype_t = wp_fist;
    let mut start_i: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    if GAME.g_game.players[GAME.g_game.consoleplayer as usize].pendingweapon as ::core::ffi::c_uint
        == wp_nochange as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        weapon = GAME.g_game.players[GAME.g_game.consoleplayer as usize].readyweapon;
    } else {
        weapon = GAME.g_game.players[GAME.g_game.consoleplayer as usize].pendingweapon;
    }
    i = 0 as ::core::ffi::c_int;
    while (i as usize)
        < (::core::mem::size_of::<[C2RustUnnamed_8f3a1846; 9]>() as usize)
            .wrapping_div(::core::mem::size_of::<C2RustUnnamed_8f3a1846>() as usize)
    {
        if GAME.g_game.weapon_order_table[i as usize].weapon as ::core::ffi::c_uint
            == weapon as ::core::ffi::c_uint
        {
            break;
        }
        i += 1;
    }
    start_i = i;
    loop {
        i += direction;
        i = (i as usize)
            .wrapping_add(
                (::core::mem::size_of::<[C2RustUnnamed_8f3a1846; 9]>() as usize)
                    .wrapping_div(::core::mem::size_of::<C2RustUnnamed_8f3a1846>() as usize),
            )
            .wrapping_rem(
                (::core::mem::size_of::<[C2RustUnnamed_8f3a1846; 9]>() as usize)
                    .wrapping_div(::core::mem::size_of::<C2RustUnnamed_8f3a1846>() as usize),
            ) as ::core::ffi::c_int;
        if !(i != start_i && WeaponSelectable(GAME.g_game.weapon_order_table[i as usize].weapon) == 0) {
            break;
        }
    }
    return GAME.g_game.weapon_order_table[i as usize].weapon_num as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn G_BuildTiccmd(mut cmd: *mut ticcmd_t, mut maketic: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    let mut strafe: boolean = 0;
    let mut bstrafe: boolean = 0;
    let mut speed: ::core::ffi::c_int = 0;
    let mut tspeed: ::core::ffi::c_int = 0;
    let mut forward: ::core::ffi::c_int = 0;
    let mut side: ::core::ffi::c_int = 0;
    memset(
        cmd as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ticcmd_t>() as size_t,
    );
    (*cmd).consistancy = GAME.g_game.consistancy[GAME.g_game.consoleplayer as usize][(maketic % BACKUPTICS) as usize];
    strafe = (GAME.g_game.gamekeydown[GAME.m_controls.key_strafe as usize] != 0
        || *GAME.g_game.mousebuttons.offset(GAME.m_controls.mousebstrafe as isize) != 0
        || *GAME.g_game.joybuttons.offset(GAME.m_controls.joybstrafe as isize) != 0) as ::core::ffi::c_int
        as boolean;
    speed = (GAME.m_controls.key_speed >= NUMKEYS
        || GAME.m_controls.joybspeed >= MAX_JOY_BUTTONS
        || GAME.g_game.gamekeydown[GAME.m_controls.key_speed as usize] != 0
        || *GAME.g_game.joybuttons.offset(GAME.m_controls.joybspeed as isize) != 0) as ::core::ffi::c_int;
    side = 0 as ::core::ffi::c_int;
    forward = side;
    if GAME.g_game.joyxmove < 0 as ::core::ffi::c_int
        || GAME.g_game.joyxmove > 0 as ::core::ffi::c_int
        || GAME.g_game.gamekeydown[GAME.m_controls.key_right as usize] != 0
        || GAME.g_game.gamekeydown[GAME.m_controls.key_left as usize] != 0
    {
        GAME.g_game.turnheld += GAME.d_loop.ticdup;
    } else {
        GAME.g_game.turnheld = 0 as ::core::ffi::c_int;
    }
    if GAME.g_game.turnheld < SLOWTURNTICS {
        tspeed = 2 as ::core::ffi::c_int;
    } else {
        tspeed = speed;
    }
    if strafe != 0 {
        if GAME.g_game.gamekeydown[GAME.m_controls.key_right as usize] != 0 {
            side += GAME.g_game.sidemove[speed as usize] as ::core::ffi::c_int;
        }
        if GAME.g_game.gamekeydown[GAME.m_controls.key_left as usize] != 0 {
            side -= GAME.g_game.sidemove[speed as usize] as ::core::ffi::c_int;
        }
        if GAME.g_game.joyxmove > 0 as ::core::ffi::c_int {
            side += GAME.g_game.sidemove[speed as usize] as ::core::ffi::c_int;
        }
        if GAME.g_game.joyxmove < 0 as ::core::ffi::c_int {
            side -= GAME.g_game.sidemove[speed as usize] as ::core::ffi::c_int;
        }
    } else {
        if GAME.g_game.gamekeydown[GAME.m_controls.key_right as usize] != 0 {
            (*cmd).angleturn = ((*cmd).angleturn as ::core::ffi::c_int
                - GAME.g_game.angleturn[tspeed as usize] as ::core::ffi::c_int)
                as ::core::ffi::c_short;
        }
        if GAME.g_game.gamekeydown[GAME.m_controls.key_left as usize] != 0 {
            (*cmd).angleturn = ((*cmd).angleturn as ::core::ffi::c_int
                + GAME.g_game.angleturn[tspeed as usize] as ::core::ffi::c_int)
                as ::core::ffi::c_short;
        }
        if GAME.g_game.joyxmove > 0 as ::core::ffi::c_int {
            (*cmd).angleturn = ((*cmd).angleturn as ::core::ffi::c_int
                - GAME.g_game.angleturn[tspeed as usize] as ::core::ffi::c_int)
                as ::core::ffi::c_short;
        }
        if GAME.g_game.joyxmove < 0 as ::core::ffi::c_int {
            (*cmd).angleturn = ((*cmd).angleturn as ::core::ffi::c_int
                + GAME.g_game.angleturn[tspeed as usize] as ::core::ffi::c_int)
                as ::core::ffi::c_short;
        }
    }
    if GAME.g_game.gamekeydown[GAME.m_controls.key_up as usize] != 0 {
        forward += GAME.g_game.forwardmove[speed as usize] as ::core::ffi::c_int;
    }
    if GAME.g_game.gamekeydown[GAME.m_controls.key_down as usize] != 0 {
        forward -= GAME.g_game.forwardmove[speed as usize] as ::core::ffi::c_int;
    }
    if GAME.g_game.joyymove < 0 as ::core::ffi::c_int {
        forward += GAME.g_game.forwardmove[speed as usize] as ::core::ffi::c_int;
    }
    if GAME.g_game.joyymove > 0 as ::core::ffi::c_int {
        forward -= GAME.g_game.forwardmove[speed as usize] as ::core::ffi::c_int;
    }
    if GAME.g_game.gamekeydown[GAME.m_controls.key_strafeleft as usize] != 0
        || *GAME.g_game.joybuttons.offset(GAME.m_controls.joybstrafeleft as isize) != 0
        || *GAME.g_game.mousebuttons.offset(GAME.m_controls.mousebstrafeleft as isize) != 0
        || GAME.g_game.joystrafemove < 0 as ::core::ffi::c_int
    {
        side -= GAME.g_game.sidemove[speed as usize] as ::core::ffi::c_int;
    }
    if GAME.g_game.gamekeydown[GAME.m_controls.key_straferight as usize] != 0
        || *GAME.g_game.joybuttons.offset(GAME.m_controls.joybstraferight as isize) != 0
        || *GAME.g_game.mousebuttons.offset(GAME.m_controls.mousebstraferight as isize) != 0
        || GAME.g_game.joystrafemove > 0 as ::core::ffi::c_int
    {
        side += GAME.g_game.sidemove[speed as usize] as ::core::ffi::c_int;
    }
    (*cmd).chatchar = HU_dequeueChatChar() as byte;
    if GAME.g_game.gamekeydown[GAME.m_controls.key_fire as usize] != 0
        || *GAME.g_game.mousebuttons.offset(GAME.m_controls.mousebfire as isize) != 0
        || *GAME.g_game.joybuttons.offset(GAME.m_controls.joybfire as isize) != 0
    {
        (*cmd).buttons =
            ((*cmd).buttons as ::core::ffi::c_int | BT_ATTACK as ::core::ffi::c_int) as byte;
    }
    if GAME.g_game.gamekeydown[GAME.m_controls.key_use as usize] != 0
        || *GAME.g_game.joybuttons.offset(GAME.m_controls.joybuse as isize) != 0
        || *GAME.g_game.mousebuttons.offset(GAME.m_controls.mousebuse as isize) != 0
    {
        (*cmd).buttons =
            ((*cmd).buttons as ::core::ffi::c_int | BT_USE as ::core::ffi::c_int) as byte;
        GAME.g_game.dclicks = 0 as ::core::ffi::c_int;
    }
    if GAME.g_game.gamestate as ::core::ffi::c_uint == GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint
        && GAME.g_game.next_weapon != 0 as ::core::ffi::c_int
    {
        i = G_NextWeapon(GAME.g_game.next_weapon);
        (*cmd).buttons =
            ((*cmd).buttons as ::core::ffi::c_int | BT_CHANGE as ::core::ffi::c_int) as byte;
        (*cmd).buttons = ((*cmd).buttons as ::core::ffi::c_int
            | i << BT_WEAPONSHIFT as ::core::ffi::c_int) as byte;
    } else {
        i = 0 as ::core::ffi::c_int;
        while (i as usize)
            < (::core::mem::size_of::<[*mut ::core::ffi::c_int; 8]>() as usize)
                .wrapping_div(::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
        {
            let mut key: ::core::ffi::c_int = *weapon_keys[i as usize];
            if GAME.g_game.gamekeydown[key as usize] != 0 {
                (*cmd).buttons = ((*cmd).buttons as ::core::ffi::c_int
                    | BT_CHANGE as ::core::ffi::c_int) as byte;
                (*cmd).buttons = ((*cmd).buttons as ::core::ffi::c_int
                    | i << BT_WEAPONSHIFT as ::core::ffi::c_int)
                    as byte;
                break;
            } else {
                i += 1;
            }
        }
    }
    GAME.g_game.next_weapon = 0 as ::core::ffi::c_int;
    if *GAME.g_game.mousebuttons.offset(GAME.m_controls.mousebforward as isize) != 0 {
        forward += GAME.g_game.forwardmove[speed as usize] as ::core::ffi::c_int;
    }
    if *GAME.g_game.mousebuttons.offset(GAME.m_controls.mousebbackward as isize) != 0 {
        forward -= GAME.g_game.forwardmove[speed as usize] as ::core::ffi::c_int;
    }
    if GAME.m_controls.dclick_use != 0 {
        if *GAME.g_game.mousebuttons.offset(GAME.m_controls.mousebforward as isize) != GAME.g_game.dclickstate
            && GAME.g_game.dclicktime > 1 as ::core::ffi::c_int
        {
            GAME.g_game.dclickstate = *GAME.g_game.mousebuttons.offset(GAME.m_controls.mousebforward as isize);
            if GAME.g_game.dclickstate != 0 {
                GAME.g_game.dclicks += 1;
            }
            if GAME.g_game.dclicks == 2 as ::core::ffi::c_int {
                (*cmd).buttons =
                    ((*cmd).buttons as ::core::ffi::c_int | BT_USE as ::core::ffi::c_int) as byte;
                GAME.g_game.dclicks = 0 as ::core::ffi::c_int;
            } else {
                GAME.g_game.dclicktime = 0 as ::core::ffi::c_int;
            }
        } else {
            GAME.g_game.dclicktime += GAME.d_loop.ticdup;
            if GAME.g_game.dclicktime > 20 as ::core::ffi::c_int {
                GAME.g_game.dclicks = 0 as ::core::ffi::c_int;
                GAME.g_game.dclickstate = 0 as boolean;
            }
        }
        bstrafe = (*GAME.g_game.mousebuttons.offset(GAME.m_controls.mousebstrafe as isize) != 0
            || *GAME.g_game.joybuttons.offset(GAME.m_controls.joybstrafe as isize) != 0) as ::core::ffi::c_int
            as boolean;
        if bstrafe != GAME.g_game.dclickstate2 && GAME.g_game.dclicktime2 > 1 as ::core::ffi::c_int {
            GAME.g_game.dclickstate2 = bstrafe;
            if GAME.g_game.dclickstate2 != 0 {
                GAME.g_game.dclicks2 += 1;
            }
            if GAME.g_game.dclicks2 == 2 as ::core::ffi::c_int {
                (*cmd).buttons =
                    ((*cmd).buttons as ::core::ffi::c_int | BT_USE as ::core::ffi::c_int) as byte;
                GAME.g_game.dclicks2 = 0 as ::core::ffi::c_int;
            } else {
                GAME.g_game.dclicktime2 = 0 as ::core::ffi::c_int;
            }
        } else {
            GAME.g_game.dclicktime2 += GAME.d_loop.ticdup;
            if GAME.g_game.dclicktime2 > 20 as ::core::ffi::c_int {
                GAME.g_game.dclicks2 = 0 as ::core::ffi::c_int;
                GAME.g_game.dclickstate2 = 0 as boolean;
            }
        }
    }
    forward += GAME.g_game.mousey;
    if strafe != 0 {
        side += GAME.g_game.mousex * 2 as ::core::ffi::c_int;
    } else {
        (*cmd).angleturn = ((*cmd).angleturn as ::core::ffi::c_int
            - GAME.g_game.mousex * 0x8 as ::core::ffi::c_int)
            as ::core::ffi::c_short;
    }
    if GAME.g_game.mousex == 0 as ::core::ffi::c_int {
        GAME.g_game.testcontrols_mousespeed = 0 as ::core::ffi::c_int;
    }
    GAME.g_game.mousey = 0 as ::core::ffi::c_int;
    GAME.g_game.mousex = GAME.g_game.mousey;
    if forward > GAME.g_game.forwardmove[1 as ::core::ffi::c_int as usize] {
        forward = GAME.g_game.forwardmove[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
    } else if forward < -GAME.g_game.forwardmove[1 as ::core::ffi::c_int as usize] {
        forward = -GAME.g_game.forwardmove[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
    }
    if side > GAME.g_game.forwardmove[1 as ::core::ffi::c_int as usize] {
        side = GAME.g_game.forwardmove[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
    } else if side < -GAME.g_game.forwardmove[1 as ::core::ffi::c_int as usize] {
        side = -GAME.g_game.forwardmove[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
    }
    (*cmd).forwardmove =
        ((*cmd).forwardmove as ::core::ffi::c_int + forward) as ::core::ffi::c_schar;
    (*cmd).sidemove = ((*cmd).sidemove as ::core::ffi::c_int + side) as ::core::ffi::c_schar;
    if GAME.g_game.sendpause != 0 {
        GAME.g_game.sendpause = false_0 as boolean;
        (*cmd).buttons =
            (BT_SPECIAL as ::core::ffi::c_int | BTS_PAUSE as ::core::ffi::c_int) as byte;
    }
    if GAME.g_game.sendsave != 0 {
        GAME.g_game.sendsave = false_0 as boolean;
        (*cmd).buttons = (BT_SPECIAL as ::core::ffi::c_int
            | BTS_SAVEGAME as ::core::ffi::c_int
            | GAME.g_game.savegameslot << BTS_SAVESHIFT as ::core::ffi::c_int) as byte;
    }
    if GAME.g_game.lowres_turn != 0 {
        static mut carry: ::core::ffi::c_short = 0 as ::core::ffi::c_short;
        let mut desired_angleturn: ::core::ffi::c_short = 0;
        desired_angleturn = ((*cmd).angleturn as ::core::ffi::c_int + carry as ::core::ffi::c_int)
            as ::core::ffi::c_short;
        (*cmd).angleturn = (desired_angleturn as ::core::ffi::c_int + 128 as ::core::ffi::c_int
            & 0xff00 as ::core::ffi::c_int) as ::core::ffi::c_short;
        carry = (desired_angleturn as ::core::ffi::c_int - (*cmd).angleturn as ::core::ffi::c_int)
            as ::core::ffi::c_short;
    }
}
#[no_mangle]
pub unsafe extern "C" fn G_DoLoadLevel() {
    let mut i: ::core::ffi::c_int = 0;
    GAME.r_sky.skyflatnum = R_FlatNumForName(&mut GAME, 
        b"F_SKY1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    if GAME.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        && (GAME.doomstat.gameversion as ::core::ffi::c_uint
            == exe_final2 as ::core::ffi::c_int as ::core::ffi::c_uint
            || GAME.doomstat.gameversion as ::core::ffi::c_uint
                == exe_chex as ::core::ffi::c_int as ::core::ffi::c_uint)
    {
        let mut skytexturename: *mut ::core::ffi::c_char =
            ::core::ptr::null_mut::<::core::ffi::c_char>();
        if GAME.g_game.gamemap < 12 as ::core::ffi::c_int {
            skytexturename =
                b"SKY1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        } else if GAME.g_game.gamemap < 21 as ::core::ffi::c_int {
            skytexturename =
                b"SKY2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        } else {
            skytexturename =
                b"SKY3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
        skytexturename = skytexturename;
        GAME.r_sky.skytexture = R_TextureNumForName(&mut GAME, skytexturename);
    }
    GAME.g_game.levelstarttic = GAME.d_loop.gametic;
    if GAME.d_main.wipegamestate as ::core::ffi::c_uint == GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        GAME.d_main.wipegamestate = 4294967295 as gamestate_t;
    }
    GAME.g_game.gamestate = GS_LEVEL;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        GAME.g_game.turbodetected[i as usize] = false_0 as boolean;
        if GAME.g_game.playeringame[i as usize] != 0
            && GAME.g_game.players[i as usize].playerstate as ::core::ffi::c_uint
                == PST_DEAD as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            GAME.g_game.players[i as usize].playerstate = PST_REBORN;
        }
        memset(
            &raw mut (*(&raw mut GAME.g_game.players as *mut player_t).offset(i as isize)).frags
                as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<[::core::ffi::c_int; 4]>() as size_t,
        );
        i += 1;
    }
    P_SetupLevel(GAME.alias(), GAME.g_game.gameepisode, GAME.g_game.gamemap, 0 as ::core::ffi::c_int, GAME.g_game.gameskill);
    GAME.g_game.displayplayer = GAME.g_game.consoleplayer;
    GAME.g_game.gameaction = ga_nothing;
    Z_CheckHeap(&mut GAME);
    memset(
        &raw mut GAME.g_game.gamekeydown as *mut boolean as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[boolean; 256]>() as size_t,
    );
    GAME.g_game.joystrafemove = 0 as ::core::ffi::c_int;
    GAME.g_game.joyymove = GAME.g_game.joystrafemove;
    GAME.g_game.joyxmove = GAME.g_game.joyymove;
    GAME.g_game.mousey = 0 as ::core::ffi::c_int;
    GAME.g_game.mousex = GAME.g_game.mousey;
    GAME.g_game.paused = false_0 as boolean;
    GAME.g_game.sendsave = GAME.g_game.paused;
    GAME.g_game.sendpause = GAME.g_game.sendsave;
    memset(
        &raw mut GAME.g_game.mousearray as *mut boolean as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[boolean; 9]>() as size_t,
    );
    memset(
        &raw mut GAME.g_game.joyarray as *mut boolean as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[boolean; 21]>() as size_t,
    );
    if GAME.g_game.testcontrols != 0 {
        GAME.g_game.players[GAME.g_game.consoleplayer as usize].message = b"Press escape to quit.\0" as *const u8
            as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    }
}
unsafe extern "C" fn SetJoyButtons(mut buttons_mask: ::core::ffi::c_uint) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < MAX_JOY_BUTTONS {
        let mut button_on: ::core::ffi::c_int =
            (buttons_mask & ((1 as ::core::ffi::c_int) << i) as ::core::ffi::c_uint
                != 0 as ::core::ffi::c_uint) as ::core::ffi::c_int;
        if *GAME.g_game.joybuttons.offset(i as isize) == 0 && button_on != 0 {
            if i == GAME.m_controls.joybprevweapon {
                GAME.g_game.next_weapon = -(1 as ::core::ffi::c_int);
            } else if i == GAME.m_controls.joybnextweapon {
                GAME.g_game.next_weapon = 1 as ::core::ffi::c_int;
            }
        }
        *GAME.g_game.joybuttons.offset(i as isize) = button_on as boolean;
        i += 1;
    }
}
unsafe extern "C" fn SetMouseButtons(mut buttons_mask: ::core::ffi::c_uint) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < MAX_MOUSE_BUTTONS {
        let mut button_on: ::core::ffi::c_uint =
            (buttons_mask & ((1 as ::core::ffi::c_int) << i) as ::core::ffi::c_uint
                != 0 as ::core::ffi::c_uint) as ::core::ffi::c_int
                as ::core::ffi::c_uint;
        if *GAME.g_game.mousebuttons.offset(i as isize) == 0 && button_on != 0 {
            if i == GAME.m_controls.mousebprevweapon {
                GAME.g_game.next_weapon = -(1 as ::core::ffi::c_int);
            } else if i == GAME.m_controls.mousebnextweapon {
                GAME.g_game.next_weapon = 1 as ::core::ffi::c_int;
            }
        }
        *GAME.g_game.mousebuttons.offset(i as isize) = button_on as boolean;
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn G_Responder(mut ev: *mut event_t) -> boolean {
    if GAME.g_game.gamestate as ::core::ffi::c_uint == GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*ev).type_0 as ::core::ffi::c_uint
            == ev_keydown as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*ev).data1 == GAME.m_controls.key_spy
        && (GAME.g_game.singledemo != 0 || GAME.g_game.deathmatch == 0)
    {
        loop {
            GAME.g_game.displayplayer += 1;
            if GAME.g_game.displayplayer == MAXPLAYERS {
                GAME.g_game.displayplayer = 0 as ::core::ffi::c_int;
            }
            if !(GAME.g_game.playeringame[GAME.g_game.displayplayer as usize] == 0 && GAME.g_game.displayplayer != GAME.g_game.consoleplayer) {
                break;
            }
        }
        return true_0 as boolean;
    }
    if GAME.g_game.gameaction as ::core::ffi::c_uint == ga_nothing as ::core::ffi::c_int as ::core::ffi::c_uint
        && GAME.g_game.singledemo == 0
        && (GAME.g_game.demoplayback != 0
            || GAME.g_game.gamestate as ::core::ffi::c_uint
                == GS_DEMOSCREEN as ::core::ffi::c_int as ::core::ffi::c_uint)
    {
        if (*ev).type_0 as ::core::ffi::c_uint
            == ev_keydown as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*ev).type_0 as ::core::ffi::c_uint
                == ev_mouse as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*ev).data1 != 0
            || (*ev).type_0 as ::core::ffi::c_uint
                == ev_joystick as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*ev).data1 != 0
        {
            M_StartControlPanel();
            return true_0 as boolean;
        }
        return false_0 as boolean;
    }
    if GAME.g_game.gamestate as ::core::ffi::c_uint == GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint {
        if HU_Responder(ev) != 0 {
            return true_0 as boolean;
        }
        if ST_Responder(ev) != 0 {
            return true_0 as boolean;
        }
        if AM_Responder(ev) != 0 {
            return true_0 as boolean;
        }
    }
    if GAME.g_game.gamestate as ::core::ffi::c_uint == GS_FINALE as ::core::ffi::c_int as ::core::ffi::c_uint {
        if F_Responder(ev) != 0 {
            return true_0 as boolean;
        }
    }
    if GAME.g_game.testcontrols != 0
        && (*ev).type_0 as ::core::ffi::c_uint
            == ev_mouse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        GAME.g_game.testcontrols_mousespeed = abs((*ev).data2);
    }
    if (*ev).type_0 as ::core::ffi::c_uint
        == ev_keydown as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*ev).data1 == GAME.m_controls.key_prevweapon
    {
        GAME.g_game.next_weapon = -(1 as ::core::ffi::c_int);
    } else if (*ev).type_0 as ::core::ffi::c_uint
        == ev_keydown as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*ev).data1 == GAME.m_controls.key_nextweapon
    {
        GAME.g_game.next_weapon = 1 as ::core::ffi::c_int;
    }
    match (*ev).type_0 as ::core::ffi::c_uint {
        0 => {
            if (*ev).data1 == GAME.m_controls.key_pause {
                GAME.g_game.sendpause = true_0 as boolean;
            } else if (*ev).data1 < NUMKEYS {
                GAME.g_game.gamekeydown[(*ev).data1 as usize] = true_0 as boolean;
            }
            return true_0 as boolean;
        }
        1 => {
            if (*ev).data1 < NUMKEYS {
                GAME.g_game.gamekeydown[(*ev).data1 as usize] = false_0 as boolean;
            }
            return false_0 as boolean;
        }
        2 => {
            SetMouseButtons((*ev).data1 as ::core::ffi::c_uint);
            GAME.g_game.mousex = (*ev).data2 * (GAME.m_menu.mouseSensitivity + 5 as ::core::ffi::c_int)
                / 10 as ::core::ffi::c_int;
            GAME.g_game.mousey = (*ev).data3 * (GAME.m_menu.mouseSensitivity + 5 as ::core::ffi::c_int)
                / 10 as ::core::ffi::c_int;
            return true_0 as boolean;
        }
        3 => {
            SetJoyButtons((*ev).data1 as ::core::ffi::c_uint);
            GAME.g_game.joyxmove = (*ev).data2;
            GAME.g_game.joyymove = (*ev).data3;
            GAME.g_game.joystrafemove = (*ev).data4;
            return true_0 as boolean;
        }
        _ => {}
    }
    return false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn G_Ticker() {
    let mut i: ::core::ffi::c_int = 0;
    let mut buf: ::core::ffi::c_int = 0;
    let mut cmd: *mut ticcmd_t = ::core::ptr::null_mut::<ticcmd_t>();
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if GAME.g_game.playeringame[i as usize] != 0
            && GAME.g_game.players[i as usize].playerstate as ::core::ffi::c_uint
                == PST_REBORN as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            G_DoReborn(i);
        }
        i += 1;
    }
    while GAME.g_game.gameaction as ::core::ffi::c_uint
        != ga_nothing as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        match GAME.g_game.gameaction as ::core::ffi::c_uint {
            1 => {
                G_DoLoadLevel();
            }
            2 => {
                G_DoNewGame();
            }
            3 => {
                G_DoLoadGame();
            }
            4 => {
                G_DoSaveGame();
            }
            5 => {
                G_DoPlayDemo();
            }
            6 => {
                G_DoCompleted();
            }
            7 => {
                F_StartFinale();
            }
            8 => {
                G_DoWorldDone();
            }
            9 => {
                V_ScreenShot(&mut GAME, 
                    b"DOOM%02i.%s\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                );
                GAME.g_game.players[GAME.g_game.consoleplayer as usize].message = b"screen shot\0" as *const u8
                    as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                GAME.g_game.gameaction = ga_nothing;
            }
            0 | _ => {}
        }
    }
    buf = GAME.d_loop.gametic / GAME.d_loop.ticdup % BACKUPTICS;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if GAME.g_game.playeringame[i as usize] != 0 {
            cmd = &raw mut (*(&raw mut GAME.g_game.players as *mut player_t).offset(i as isize)).cmd;
            memcpy(
                cmd as *mut ::core::ffi::c_void,
                GAME.d_net.netcmds.offset(i as isize) as *mut ticcmd_t as *const ::core::ffi::c_void,
                ::core::mem::size_of::<ticcmd_t>() as size_t,
            );
            if GAME.g_game.demoplayback != 0 {
                G_ReadDemoTiccmd(cmd);
            }
            if GAME.g_game.demorecording != 0 {
                G_WriteDemoTiccmd(cmd);
            }
            if (*cmd).forwardmove as ::core::ffi::c_int > TURBOTHRESHOLD {
                GAME.g_game.turbodetected[i as usize] = true_0 as boolean;
            }
            if GAME.d_loop.gametic & 31 as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                && (GAME.d_loop.gametic >> 5 as ::core::ffi::c_int) % MAXPLAYERS == i
                && GAME.g_game.turbodetected[i as usize] != 0
            {
                static mut turbomessage: [::core::ffi::c_char; 80] = [0; 80];
                M_snprintf(
                    &raw mut turbomessage as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 80]>() as size_t,
                    b"%s is turbo!\0" as *const u8 as *const ::core::ffi::c_char,
                    GAME.hu_stuff.player_names[i as usize],
                );
                GAME.g_game.players[GAME.g_game.consoleplayer as usize].message =
                    &raw mut turbomessage as *mut ::core::ffi::c_char;
                GAME.g_game.turbodetected[i as usize] = false_0 as boolean;
            }
            if GAME.g_game.netgame != 0 && GAME.g_game.netdemo == 0 && GAME.d_loop.gametic % GAME.d_loop.ticdup == 0 {
                if GAME.d_loop.gametic > BACKUPTICS
                    && GAME.g_game.consistancy[i as usize][buf as usize] as ::core::ffi::c_int
                        != (*cmd).consistancy as ::core::ffi::c_int
                {
                    I_Error(
                        b"consistency failure (%i should be %i)\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (*cmd).consistancy as ::core::ffi::c_int,
                        GAME.g_game.consistancy[i as usize][buf as usize] as ::core::ffi::c_int,
                    );
                }
                if !GAME.g_game.players[i as usize].mo.is_null() {
                    GAME.g_game.consistancy[i as usize][buf as usize] = (*GAME.g_game.players[i as usize].mo).x as byte;
                } else {
                    GAME.g_game.consistancy[i as usize][buf as usize] = GAME.m_random.rndindex as byte;
                }
            }
        }
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if GAME.g_game.playeringame[i as usize] != 0 {
            if GAME.g_game.players[i as usize].cmd.buttons as ::core::ffi::c_int
                & BT_SPECIAL as ::core::ffi::c_int
                != 0
            {
                match GAME.g_game.players[i as usize].cmd.buttons as ::core::ffi::c_int
                    & BT_SPECIALMASK as ::core::ffi::c_int
                {
                    1 => {
                        GAME.g_game.paused ^= 1 as boolean;
                        if GAME.g_game.paused != 0 {
                            S_PauseSound(&mut GAME);
                        } else {
                            S_ResumeSound(&mut GAME);
                        }
                    }
                    2 => {
                        if GAME.g_game.savedescription[0 as ::core::ffi::c_int as usize] == 0 {
                            M_StringCopy(
                                &raw mut GAME.g_game.savedescription as *mut ::core::ffi::c_char,
                                b"NET GAME\0" as *const u8 as *const ::core::ffi::c_char,
                                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
                            );
                        }
                        GAME.g_game.savegameslot = (GAME.g_game.players[i as usize].cmd.buttons as ::core::ffi::c_int
                            & BTS_SAVEMASK as ::core::ffi::c_int)
                            >> BTS_SAVESHIFT as ::core::ffi::c_int;
                        GAME.g_game.gameaction = ga_savegame;
                    }
                    _ => {}
                }
            }
        }
        i += 1;
    }
    if GAME.g_game.oldgamestate as ::core::ffi::c_uint
        == GS_INTERMISSION as ::core::ffi::c_int as ::core::ffi::c_uint
        && GAME.g_game.gamestate as ::core::ffi::c_uint
            != GS_INTERMISSION as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        WI_End();
    }
    GAME.g_game.oldgamestate = GAME.g_game.gamestate;
    match GAME.g_game.gamestate as ::core::ffi::c_uint {
        0 => {
            P_Ticker(&mut GAME);
            ST_Ticker();
            AM_Ticker();
            HU_Ticker();
        }
        1 => {
            WI_Ticker();
        }
        2 => {
            F_Ticker();
        }
        3 => {
            D_PageTicker();
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn G_InitPlayer(mut player: ::core::ffi::c_int) {
    G_PlayerReborn(player);
}
#[no_mangle]
pub unsafe extern "C" fn G_PlayerFinishLevel(mut player: ::core::ffi::c_int) {
    let mut p: *mut player_t = ::core::ptr::null_mut::<player_t>();
    p = (&raw mut GAME.g_game.players as *mut player_t).offset(player as isize) as *mut player_t;
    memset(
        &raw mut (*p).powers as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[::core::ffi::c_int; 6]>() as size_t,
    );
    memset(
        &raw mut (*p).cards as *mut boolean as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[boolean; 6]>() as size_t,
    );
    (*(*p).mo).flags &= !(MF_SHADOW as ::core::ffi::c_int);
    (*p).extralight = 0 as ::core::ffi::c_int;
    (*p).fixedcolormap = 0 as ::core::ffi::c_int;
    (*p).damagecount = 0 as ::core::ffi::c_int;
    (*p).bonuscount = 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn G_PlayerReborn(mut player: ::core::ffi::c_int) {
    let mut p: *mut player_t = ::core::ptr::null_mut::<player_t>();
    let mut i: ::core::ffi::c_int = 0;
    let mut frags: [::core::ffi::c_int; 4] = [0; 4];
    let mut killcount: ::core::ffi::c_int = 0;
    let mut itemcount: ::core::ffi::c_int = 0;
    let mut secretcount: ::core::ffi::c_int = 0;
    memcpy(
        &raw mut frags as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
        &raw mut (*(&raw mut GAME.g_game.players as *mut player_t).offset(player as isize)).frags
            as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_int; 4]>() as size_t,
    );
    killcount = GAME.g_game.players[player as usize].killcount;
    itemcount = GAME.g_game.players[player as usize].itemcount;
    secretcount = GAME.g_game.players[player as usize].secretcount;
    p = (&raw mut GAME.g_game.players as *mut player_t).offset(player as isize) as *mut player_t;
    memset(
        p as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<player_t>() as size_t,
    );
    memcpy(
        &raw mut (*(&raw mut GAME.g_game.players as *mut player_t).offset(player as isize)).frags
            as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
        &raw mut frags as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_int; 4]>() as size_t,
    );
    GAME.g_game.players[player as usize].killcount = killcount;
    GAME.g_game.players[player as usize].itemcount = itemcount;
    GAME.g_game.players[player as usize].secretcount = secretcount;
    (*p).attackdown = true_0;
    (*p).usedown = (*p).attackdown;
    (*p).playerstate = PST_LIVE;
    (*p).health = deh_initial_health;
    (*p).pendingweapon = wp_pistol;
    (*p).readyweapon = (*p).pendingweapon;
    (*p).weaponowned[wp_fist as ::core::ffi::c_int as usize] = true_0 as boolean;
    (*p).weaponowned[wp_pistol as ::core::ffi::c_int as usize] = true_0 as boolean;
    (*p).ammo[am_clip as ::core::ffi::c_int as usize] = deh_initial_bullets;
    i = 0 as ::core::ffi::c_int;
    while i < NUMAMMO as ::core::ffi::c_int {
        (*p).maxammo[i as usize] = GAME.p_inter.maxammo[i as usize];
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn G_CheckSpot(
    mut playernum: ::core::ffi::c_int,
    mut mthing: *mut mapthing_t,
) -> boolean {
    let mut x: fixed_t = 0;
    let mut y: fixed_t = 0;
    let mut ss: *mut subsector_t = ::core::ptr::null_mut::<subsector_t>();
    let mut mo: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut i: ::core::ffi::c_int = 0;
    if GAME.g_game.players[playernum as usize].mo.is_null() {
        i = 0 as ::core::ffi::c_int;
        while i < playernum {
            if (*GAME.g_game.players[i as usize].mo).x == ((*mthing).x as ::core::ffi::c_int) << FRACBITS
                && (*GAME.g_game.players[i as usize].mo).y == ((*mthing).y as ::core::ffi::c_int) << FRACBITS
            {
                return false_0 as boolean;
            }
            i += 1;
        }
        return true_0 as boolean;
    }
    x = (((*mthing).x as ::core::ffi::c_int) << FRACBITS) as fixed_t;
    y = (((*mthing).y as ::core::ffi::c_int) << FRACBITS) as fixed_t;
    if P_CheckPosition(GAME.alias(), GAME.g_game.players[playernum as usize].mo, x, y) == 0 {
        return false_0 as boolean;
    }
    if GAME.g_game.bodyqueslot >= BODYQUESIZE {
        P_RemoveMobj(GAME.alias(), GAME.g_game.bodyque[(GAME.g_game.bodyqueslot % BODYQUESIZE) as usize]);
    }
    GAME.g_game.bodyque[(GAME.g_game.bodyqueslot % BODYQUESIZE) as usize] = GAME.g_game.players[playernum as usize].mo;
    GAME.g_game.bodyqueslot += 1;
    ss = R_PointInSubsector(&mut GAME, x, y);
    let mut xa: fixed_t = 0;
    let mut ya: fixed_t = 0;
    let mut an: ::core::ffi::c_int = 0;
    an = (ANG45 >> ANGLETOFINESHIFT)
        * ((*mthing).angle as ::core::ffi::c_int / 45 as ::core::ffi::c_int);
    match an {
        4096 => {
            xa = GAME.tables.finetangent[2048 as ::core::ffi::c_int as usize];
            ya = GAME.tables.finetangent[0 as ::core::ffi::c_int as usize];
        }
        5120 => {
            xa = GAME.tables.finetangent[3072 as ::core::ffi::c_int as usize];
            ya = GAME.tables.finetangent[1024 as ::core::ffi::c_int as usize];
        }
        6144 => {
            xa = GAME.tables.finesine[0 as ::core::ffi::c_int as usize];
            ya = GAME.tables.finetangent[2048 as ::core::ffi::c_int as usize];
        }
        7168 => {
            xa = GAME.tables.finesine[1024 as ::core::ffi::c_int as usize];
            ya = GAME.tables.finetangent[3072 as ::core::ffi::c_int as usize];
        }
        0 | 1024 | 2048 | 3072 => {
            xa = *GAME.tables.finecosine.offset(an as isize);
            ya = GAME.tables.finesine[an as usize];
        }
        _ => {
            I_Error(
                b"G_CheckSpot: unexpected angle %d\n\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                an,
            );
            ya = 0 as ::core::ffi::c_int as fixed_t;
            xa = ya;
        }
    }
    mo = P_SpawnMobj(&mut GAME, 
        x + 20 as fixed_t * xa,
        y + 20 as fixed_t * ya,
        (*(*ss).sector).floorheight,
        MT_TFOG,
    );
    if GAME.g_game.players[GAME.g_game.consoleplayer as usize].viewz != 1 as ::core::ffi::c_int {
        S_StartSound(&mut GAME, 
            mo as *mut ::core::ffi::c_void,
            sfx_telept as ::core::ffi::c_int,
        );
    }
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn G_DeathMatchSpawnPlayer(mut playernum: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut selections: ::core::ffi::c_int = 0;
    selections = GAME.p_setup.deathmatch_p.offset_from(&raw mut GAME.p_setup.deathmatchstarts as *mut mapthing_t)
        as ::core::ffi::c_long as ::core::ffi::c_int;
    if selections < 4 as ::core::ffi::c_int {
        I_Error(
            b"Only %i deathmatch spots, 4 required\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            selections,
        );
    }
    j = 0 as ::core::ffi::c_int;
    while j < 20 as ::core::ffi::c_int {
        i = P_Random(&mut GAME) % selections;
        if G_CheckSpot(
            playernum,
            (&raw mut GAME.p_setup.deathmatchstarts as *mut mapthing_t).offset(i as isize) as *mut mapthing_t,
        ) != 0
        {
            GAME.p_setup.deathmatchstarts[i as usize].type_0 =
                (playernum + 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
            P_SpawnPlayer(GAME.alias(), 
                (&raw mut GAME.p_setup.deathmatchstarts as *mut mapthing_t).offset(i as isize)
                    as *mut mapthing_t,
            );
            return;
        }
        j += 1;
    }
    P_SpawnPlayer(&mut GAME, 
        (&raw mut playerstarts as *mut mapthing_t).offset(playernum as isize) as *mut mapthing_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn G_DoReborn(mut playernum: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    if GAME.g_game.netgame == 0 {
        GAME.g_game.gameaction = ga_loadlevel;
    } else {
        (*GAME.g_game.players[playernum as usize].mo).player = ::core::ptr::null_mut::<player_s>();
        if GAME.g_game.deathmatch != 0 {
            G_DeathMatchSpawnPlayer(playernum);
            return;
        }
        if G_CheckSpot(
            playernum,
            (&raw mut playerstarts as *mut mapthing_t).offset(playernum as isize)
                as *mut mapthing_t,
        ) != 0
        {
            P_SpawnPlayer(&mut GAME, 
                (&raw mut playerstarts as *mut mapthing_t).offset(playernum as isize)
                    as *mut mapthing_t,
            );
            return;
        }
        i = 0 as ::core::ffi::c_int;
        while i < MAXPLAYERS {
            if G_CheckSpot(
                playernum,
                (&raw mut playerstarts as *mut mapthing_t).offset(i as isize) as *mut mapthing_t,
            ) != 0
            {
                playerstarts[i as usize].type_0 =
                    (playernum + 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
                P_SpawnPlayer(&mut GAME, 
                    (&raw mut playerstarts as *mut mapthing_t).offset(i as isize)
                        as *mut mapthing_t,
                );
                playerstarts[i as usize].type_0 =
                    (i + 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
                return;
            }
            i += 1;
        }
        P_SpawnPlayer(&mut GAME, 
            (&raw mut playerstarts as *mut mapthing_t).offset(playernum as isize)
                as *mut mapthing_t,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn G_ScreenShot() {
    GAME.g_game.gameaction = ga_screenshot;
}
#[no_mangle]
pub unsafe extern "C" fn G_ExitLevel() {
    GAME.g_game.secretexit = false_0 as boolean;
    GAME.g_game.gameaction = ga_completed;
}
#[no_mangle]
pub unsafe extern "C" fn G_SecretExitLevel() {
    if GAME.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        && W_CheckNumForName(&mut GAME, 
            b"map31\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        ) < 0 as ::core::ffi::c_int
    {
        GAME.g_game.secretexit = false_0 as boolean;
    } else {
        GAME.g_game.secretexit = true_0 as boolean;
    }
    GAME.g_game.gameaction = ga_completed;
}
#[no_mangle]
pub unsafe extern "C" fn G_DoCompleted() {
    let mut i: ::core::ffi::c_int = 0;
    GAME.g_game.gameaction = ga_nothing;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if GAME.g_game.playeringame[i as usize] != 0 {
            G_PlayerFinishLevel(i);
        }
        i += 1;
    }
    if GAME.am_map.automapactive != 0 {
        AM_Stop();
    }
    if GAME.doomstat.gamemode as ::core::ffi::c_uint != commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        if GAME.doomstat.gameversion as ::core::ffi::c_uint
            == exe_chex as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if GAME.g_game.gamemap == 5 as ::core::ffi::c_int {
                GAME.g_game.gameaction = ga_victory;
                return;
            }
        } else {
            match GAME.g_game.gamemap {
                8 => {
                    GAME.g_game.gameaction = ga_victory;
                    return;
                }
                9 => {
                    i = 0 as ::core::ffi::c_int;
                    while i < MAXPLAYERS {
                        GAME.g_game.players[i as usize].didsecret = true_0 as boolean;
                        i += 1;
                    }
                }
                _ => {}
            }
        }
    }
    if GAME.g_game.gamemap == 8 as ::core::ffi::c_int
        && GAME.doomstat.gamemode as ::core::ffi::c_uint
            != commercial as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        GAME.g_game.gameaction = ga_victory;
        return;
    }
    if GAME.g_game.gamemap == 9 as ::core::ffi::c_int
        && GAME.doomstat.gamemode as ::core::ffi::c_uint
            != commercial as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        i = 0 as ::core::ffi::c_int;
        while i < MAXPLAYERS {
            GAME.g_game.players[i as usize].didsecret = true_0 as boolean;
            i += 1;
        }
    }
    GAME.g_game.wminfo.didsecret = GAME.g_game.players[GAME.g_game.consoleplayer as usize].didsecret;
    GAME.g_game.wminfo.epsd = GAME.g_game.gameepisode - 1 as ::core::ffi::c_int;
    GAME.g_game.wminfo.last = GAME.g_game.gamemap - 1 as ::core::ffi::c_int;
    if GAME.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        if GAME.g_game.secretexit != 0 {
            match GAME.g_game.gamemap {
                15 => {
                    GAME.g_game.wminfo.next = 30 as ::core::ffi::c_int;
                }
                31 => {
                    GAME.g_game.wminfo.next = 31 as ::core::ffi::c_int;
                }
                _ => {}
            }
        } else {
            match GAME.g_game.gamemap {
                31 | 32 => {
                    GAME.g_game.wminfo.next = 15 as ::core::ffi::c_int;
                }
                _ => {
                    GAME.g_game.wminfo.next = GAME.g_game.gamemap;
                }
            }
        }
    } else if GAME.g_game.secretexit != 0 {
        GAME.g_game.wminfo.next = 8 as ::core::ffi::c_int;
    } else if GAME.g_game.gamemap == 9 as ::core::ffi::c_int {
        match GAME.g_game.gameepisode {
            1 => {
                GAME.g_game.wminfo.next = 3 as ::core::ffi::c_int;
            }
            2 => {
                GAME.g_game.wminfo.next = 5 as ::core::ffi::c_int;
            }
            3 => {
                GAME.g_game.wminfo.next = 6 as ::core::ffi::c_int;
            }
            4 => {
                GAME.g_game.wminfo.next = 2 as ::core::ffi::c_int;
            }
            _ => {}
        }
    } else {
        GAME.g_game.wminfo.next = GAME.g_game.gamemap;
    }
    GAME.g_game.wminfo.maxkills = GAME.g_game.totalkills;
    GAME.g_game.wminfo.maxitems = GAME.g_game.totalitems;
    GAME.g_game.wminfo.maxsecret = GAME.g_game.totalsecret;
    GAME.g_game.wminfo.maxfrags = 0 as ::core::ffi::c_int;
    if GAME.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        GAME.g_game.wminfo.partime = TICRATE * GAME.g_game.cpars[(GAME.g_game.gamemap - 1 as ::core::ffi::c_int) as usize];
    } else if GAME.g_game.gameepisode < 4 as ::core::ffi::c_int {
        GAME.g_game.wminfo.partime = TICRATE * GAME.g_game.pars[GAME.g_game.gameepisode as usize][GAME.g_game.gamemap as usize];
    } else {
        GAME.g_game.wminfo.partime = TICRATE * GAME.g_game.cpars[GAME.g_game.gamemap as usize];
    }
    GAME.g_game.wminfo.pnum = GAME.g_game.consoleplayer;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        GAME.g_game.wminfo.plyr[i as usize].in_0 = GAME.g_game.playeringame[i as usize];
        GAME.g_game.wminfo.plyr[i as usize].skills = GAME.g_game.players[i as usize].killcount;
        GAME.g_game.wminfo.plyr[i as usize].sitems = GAME.g_game.players[i as usize].itemcount;
        GAME.g_game.wminfo.plyr[i as usize].ssecret = GAME.g_game.players[i as usize].secretcount;
        GAME.g_game.wminfo.plyr[i as usize].stime = GAME.p_tick.leveltime;
        memcpy(
            &raw mut (*(&raw mut GAME.g_game.wminfo.plyr as *mut wbplayerstruct_t).offset(i as isize)).frags
                as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
            &raw mut (*(&raw mut GAME.g_game.players as *mut player_t).offset(i as isize)).frags
                as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[::core::ffi::c_int; 4]>() as size_t,
        );
        i += 1;
    }
    GAME.g_game.gamestate = GS_INTERMISSION;
    GAME.g_game.viewactive = false_0 as boolean;
    GAME.am_map.automapactive = false_0 as boolean;
    StatCopy(GAME.alias(), &raw mut GAME.g_game.wminfo);
    WI_Start(&raw mut GAME.g_game.wminfo);
}
#[no_mangle]
pub unsafe extern "C" fn G_WorldDone() {
    GAME.g_game.gameaction = ga_worlddone;
    if GAME.g_game.secretexit != 0 {
        GAME.g_game.players[GAME.g_game.consoleplayer as usize].didsecret = true_0 as boolean;
    }
    if GAME.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        let mut current_block_3: u64;
        match GAME.g_game.gamemap {
            15 | 31 => {
                if GAME.g_game.secretexit == 0 {
                    current_block_3 = 6937071982253665452;
                } else {
                    current_block_3 = 13866612752861702745;
                }
            }
            6 | 11 | 20 | 30 => {
                current_block_3 = 13866612752861702745;
            }
            _ => {
                current_block_3 = 6937071982253665452;
            }
        }
        match current_block_3 {
            13866612752861702745 => {
                F_StartFinale();
            }
            _ => {}
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn G_DoWorldDone() {
    GAME.g_game.gamestate = GS_LEVEL;
    GAME.g_game.gamemap = GAME.g_game.wminfo.next + 1 as ::core::ffi::c_int;
    G_DoLoadLevel();
    GAME.g_game.gameaction = ga_nothing;
    GAME.g_game.viewactive = true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn G_LoadGame(mut name: *mut ::core::ffi::c_char) {
    M_StringCopy(
        &raw mut GAME.g_game.savename as *mut ::core::ffi::c_char,
        name,
        ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
    );
    GAME.g_game.gameaction = ga_loadgame;
}
#[no_mangle]
pub unsafe extern "C" fn G_DoLoadGame() {
    let mut savedleveltime: ::core::ffi::c_int = 0;
    GAME.g_game.gameaction = ga_nothing;
    GAME.p_saveg.save_stream = fopen(
        &raw mut GAME.g_game.savename as *mut ::core::ffi::c_char,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if GAME.p_saveg.save_stream.is_null() {
        return;
    }
    GAME.p_saveg.savegame_error = false_0 as boolean;
    if P_ReadSaveGameHeader(&mut GAME) == 0 {
        fclose(GAME.p_saveg.save_stream);
        return;
    }
    savedleveltime = GAME.p_tick.leveltime;
    G_InitNew(GAME.g_game.gameskill, GAME.g_game.gameepisode, GAME.g_game.gamemap);
    GAME.p_tick.leveltime = savedleveltime;
    P_UnArchivePlayers(&mut GAME);
    P_UnArchiveWorld(&mut GAME);
    P_UnArchiveThinkers(&mut GAME);
    P_UnArchiveSpecials(&mut GAME);
    if P_ReadSaveGameEOF(&mut GAME) == 0 {
        I_Error(
            b"Bad savegame\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    fclose(GAME.p_saveg.save_stream);
    if GAME.r_main.setsizeneeded != 0 {
        R_ExecuteSetViewSize(&mut GAME);
    }
    R_FillBackScreen(&mut GAME);
}
#[no_mangle]
pub unsafe extern "C" fn G_SaveGame(
    mut slot: ::core::ffi::c_int,
    mut description: *mut ::core::ffi::c_char,
) {
    GAME.g_game.savegameslot = slot;
    M_StringCopy(
        &raw mut GAME.g_game.savedescription as *mut ::core::ffi::c_char,
        description,
        ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
    );
    GAME.g_game.sendsave = true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn G_DoSaveGame() {
    let mut savegame_file: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut temp_savegame_file: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut recovery_savegame_file: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    recovery_savegame_file = ::core::ptr::null_mut::<::core::ffi::c_char>();
    temp_savegame_file = P_TempSaveGameFile(&mut GAME);
    savegame_file = P_SaveGameFile(GAME.alias(), GAME.g_game.savegameslot);
    GAME.p_saveg.save_stream = fopen(
        temp_savegame_file,
        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if GAME.p_saveg.save_stream.is_null() {
        recovery_savegame_file = M_TempFile(
            b"recovery.dsg\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        GAME.p_saveg.save_stream = fopen(
            recovery_savegame_file,
            b"wb\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut FILE;
        if GAME.p_saveg.save_stream.is_null() {
            I_Error(
                b"Failed to open either '%s' or '%s' to write savegame.\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                temp_savegame_file,
                recovery_savegame_file,
            );
        }
    }
    GAME.p_saveg.savegame_error = false_0 as boolean;
    P_WriteSaveGameHeader(GAME.alias(), &raw mut GAME.g_game.savedescription as *mut ::core::ffi::c_char);
    P_ArchivePlayers(&mut GAME);
    P_ArchiveWorld(&mut GAME);
    P_ArchiveThinkers(&mut GAME);
    P_ArchiveSpecials(&mut GAME);
    P_WriteSaveGameEOF(&mut GAME);
    if GAME.g_game.vanilla_savegame_limit != 0 && ftell(GAME.p_saveg.save_stream) > SAVEGAMESIZE as ::core::ffi::c_long {
        I_Error(
            b"Savegame buffer overrun\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    fclose(GAME.p_saveg.save_stream);
    if !recovery_savegame_file.is_null() {
        I_Error(
            b"Failed to open savegame file '%s' for writing.\nBut your game has been saved to '%s' for recovery.\0"
                as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            temp_savegame_file,
            recovery_savegame_file,
        );
    }
    remove(savegame_file);
    rename(temp_savegame_file, savegame_file);
    GAME.g_game.gameaction = ga_nothing;
    M_StringCopy(
        &raw mut GAME.g_game.savedescription as *mut ::core::ffi::c_char,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
    );
    GAME.g_game.players[GAME.g_game.consoleplayer as usize].message =
        b"game saved.\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    R_FillBackScreen(&mut GAME);
}
#[no_mangle]
pub unsafe extern "C" fn G_DeferedInitNew(
    mut skill: skill_t,
    mut episode: ::core::ffi::c_int,
    mut map: ::core::ffi::c_int,
) {
    GAME.g_game.d_skill = skill;
    GAME.g_game.d_episode = episode;
    GAME.g_game.d_map = map;
    GAME.g_game.gameaction = ga_newgame;
}
#[no_mangle]
pub unsafe extern "C" fn G_DoNewGame() {
    GAME.g_game.demoplayback = false_0 as boolean;
    GAME.g_game.netdemo = false_0 as boolean;
    GAME.g_game.netgame = false_0 as boolean;
    GAME.g_game.deathmatch = false_0;
    GAME.g_game.playeringame[3 as ::core::ffi::c_int as usize] = 0 as boolean;
    GAME.g_game.playeringame[2 as ::core::ffi::c_int as usize] = GAME.g_game.playeringame[3 as ::core::ffi::c_int as usize];
    GAME.g_game.playeringame[1 as ::core::ffi::c_int as usize] = GAME.g_game.playeringame[2 as ::core::ffi::c_int as usize];
    GAME.d_main.respawnparm = false_0 as boolean;
    GAME.d_main.fastparm = false_0 as boolean;
    GAME.d_main.nomonsters = false_0 as boolean;
    GAME.g_game.consoleplayer = 0 as ::core::ffi::c_int;
    G_InitNew(GAME.g_game.d_skill, GAME.g_game.d_episode, GAME.g_game.d_map);
    GAME.g_game.gameaction = ga_nothing;
}
#[no_mangle]
pub unsafe extern "C" fn G_InitNew(
    mut skill: skill_t,
    mut episode: ::core::ffi::c_int,
    mut map: ::core::ffi::c_int,
) {
    let mut skytexturename: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut i: ::core::ffi::c_int = 0;
    if GAME.g_game.paused != 0 {
        GAME.g_game.paused = false_0 as boolean;
        S_ResumeSound(&mut GAME);
    }
    if skill as ::core::ffi::c_int > sk_nightmare as ::core::ffi::c_int {
        skill = sk_nightmare;
    }
    if GAME.doomstat.gameversion as ::core::ffi::c_uint
        >= exe_ultimate as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if episode == 0 as ::core::ffi::c_int {
            episode = 4 as ::core::ffi::c_int;
        }
    } else {
        if episode < 1 as ::core::ffi::c_int {
            episode = 1 as ::core::ffi::c_int;
        }
        if episode > 3 as ::core::ffi::c_int {
            episode = 3 as ::core::ffi::c_int;
        }
    }
    if episode > 1 as ::core::ffi::c_int
        && GAME.doomstat.gamemode as ::core::ffi::c_uint == shareware as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        episode = 1 as ::core::ffi::c_int;
    }
    if map < 1 as ::core::ffi::c_int {
        map = 1 as ::core::ffi::c_int;
    }
    if map > 9 as ::core::ffi::c_int
        && GAME.doomstat.gamemode as ::core::ffi::c_uint
            != commercial as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        map = 9 as ::core::ffi::c_int;
    }
    M_ClearRandom(&mut GAME);
    if skill as ::core::ffi::c_int == sk_nightmare as ::core::ffi::c_int || GAME.d_main.respawnparm != 0 {
        GAME.g_game.respawnmonsters = true_0 as boolean;
    } else {
        GAME.g_game.respawnmonsters = false_0 as boolean;
    }
    if GAME.d_main.fastparm != 0
        || skill as ::core::ffi::c_int == sk_nightmare as ::core::ffi::c_int
            && GAME.g_game.gameskill as ::core::ffi::c_int != sk_nightmare as ::core::ffi::c_int
    {
        i = S_SARG_RUN1 as ::core::ffi::c_int;
        while i <= S_SARG_PAIN2 as ::core::ffi::c_int {
            GAME.info.states[i as usize].tics >>= 1 as ::core::ffi::c_int;
            i += 1;
        }
        GAME.info.mobjinfo[MT_BRUISERSHOT as ::core::ffi::c_int as usize].speed =
            20 as ::core::ffi::c_int * FRACUNIT;
        GAME.info.mobjinfo[MT_HEADSHOT as ::core::ffi::c_int as usize].speed =
            20 as ::core::ffi::c_int * FRACUNIT;
        GAME.info.mobjinfo[MT_TROOPSHOT as ::core::ffi::c_int as usize].speed =
            20 as ::core::ffi::c_int * FRACUNIT;
    } else if skill as ::core::ffi::c_int != sk_nightmare as ::core::ffi::c_int
        && GAME.g_game.gameskill as ::core::ffi::c_int == sk_nightmare as ::core::ffi::c_int
    {
        i = S_SARG_RUN1 as ::core::ffi::c_int;
        while i <= S_SARG_PAIN2 as ::core::ffi::c_int {
            GAME.info.states[i as usize].tics <<= 1 as ::core::ffi::c_int;
            i += 1;
        }
        GAME.info.mobjinfo[MT_BRUISERSHOT as ::core::ffi::c_int as usize].speed =
            15 as ::core::ffi::c_int * FRACUNIT;
        GAME.info.mobjinfo[MT_HEADSHOT as ::core::ffi::c_int as usize].speed =
            10 as ::core::ffi::c_int * FRACUNIT;
        GAME.info.mobjinfo[MT_TROOPSHOT as ::core::ffi::c_int as usize].speed =
            10 as ::core::ffi::c_int * FRACUNIT;
    }
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        GAME.g_game.players[i as usize].playerstate = PST_REBORN;
        i += 1;
    }
    GAME.g_game.usergame = true_0 as boolean;
    GAME.g_game.paused = false_0 as boolean;
    GAME.g_game.demoplayback = false_0 as boolean;
    GAME.am_map.automapactive = false_0 as boolean;
    GAME.g_game.viewactive = true_0 as boolean;
    GAME.g_game.gameepisode = episode;
    GAME.g_game.gamemap = map;
    GAME.g_game.gameskill = skill;
    GAME.g_game.viewactive = true_0 as boolean;
    if GAME.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        if GAME.g_game.gamemap < 12 as ::core::ffi::c_int {
            skytexturename =
                b"SKY1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        } else if GAME.g_game.gamemap < 21 as ::core::ffi::c_int {
            skytexturename =
                b"SKY2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        } else {
            skytexturename =
                b"SKY3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
    } else {
        match GAME.g_game.gameepisode {
            2 => {
                skytexturename = b"SKY2\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
            3 => {
                skytexturename = b"SKY3\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
            4 => {
                skytexturename = b"SKY4\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
            1 | _ => {
                skytexturename = b"SKY1\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
        }
    }
    skytexturename = skytexturename;
    GAME.r_sky.skytexture = R_TextureNumForName(&mut GAME, skytexturename);
    G_DoLoadLevel();
}
#[no_mangle]
pub unsafe extern "C" fn G_ReadDemoTiccmd(mut cmd: *mut ticcmd_t) {
    if *GAME.g_game.demo_p as ::core::ffi::c_int == DEMOMARKER {
        G_CheckDemoStatus();
        return;
    }
    let fresh18 = GAME.g_game.demo_p;
    GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
    (*cmd).forwardmove = *fresh18 as ::core::ffi::c_schar;
    let fresh19 = GAME.g_game.demo_p;
    GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
    (*cmd).sidemove = *fresh19 as ::core::ffi::c_schar;
    if GAME.g_game.longtics != 0 {
        let fresh20 = GAME.g_game.demo_p;
        GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
        (*cmd).angleturn = *fresh20 as ::core::ffi::c_short;
        let fresh21 = GAME.g_game.demo_p;
        GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
        (*cmd).angleturn = ((*cmd).angleturn as ::core::ffi::c_int
            | (*fresh21 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
            as ::core::ffi::c_short;
    } else {
        let fresh22 = GAME.g_game.demo_p;
        GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
        (*cmd).angleturn = ((*fresh22 as ::core::ffi::c_uchar as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as ::core::ffi::c_short;
    }
    let fresh23 = GAME.g_game.demo_p;
    GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
    (*cmd).buttons = *fresh23 as ::core::ffi::c_uchar as byte;
}
unsafe extern "C" fn IncreaseDemoBuffer() {
    let mut current_length: ::core::ffi::c_int = 0;
    let mut new_demobuffer: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut new_demop: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut new_length: ::core::ffi::c_int = 0;
    current_length = GAME.g_game.demoend.offset_from(GAME.g_game.demobuffer) as ::core::ffi::c_long as ::core::ffi::c_int;
    new_length = current_length * 2 as ::core::ffi::c_int;
    new_demobuffer = Z_Malloc(&mut GAME, 
        new_length,
        PU_STATIC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut byte;
    new_demop =
        new_demobuffer.offset(GAME.g_game.demo_p.offset_from(GAME.g_game.demobuffer) as ::core::ffi::c_long as isize);
    memcpy(
        new_demobuffer as *mut ::core::ffi::c_void,
        GAME.g_game.demobuffer as *const ::core::ffi::c_void,
        current_length as size_t,
    );
    Z_Free(GAME.alias(), GAME.g_game.demobuffer as *mut ::core::ffi::c_void);
    GAME.g_game.demobuffer = new_demobuffer;
    GAME.g_game.demo_p = new_demop;
    GAME.g_game.demoend = GAME.g_game.demobuffer.offset(new_length as isize);
}
#[no_mangle]
pub unsafe extern "C" fn G_WriteDemoTiccmd(mut cmd: *mut ticcmd_t) {
    let mut demo_start: *mut byte = ::core::ptr::null_mut::<byte>();
    if GAME.g_game.gamekeydown[GAME.m_controls.key_demo_quit as usize] != 0 {
        G_CheckDemoStatus();
    }
    demo_start = GAME.g_game.demo_p;
    let fresh12 = GAME.g_game.demo_p;
    GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
    *fresh12 = (*cmd).forwardmove as byte;
    let fresh13 = GAME.g_game.demo_p;
    GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
    *fresh13 = (*cmd).sidemove as byte;
    if GAME.g_game.longtics != 0 {
        let fresh14 = GAME.g_game.demo_p;
        GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
        *fresh14 = ((*cmd).angleturn as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) as byte;
        let fresh15 = GAME.g_game.demo_p;
        GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
        *fresh15 = ((*cmd).angleturn as ::core::ffi::c_int >> 8 as ::core::ffi::c_int
            & 0xff as ::core::ffi::c_int) as byte;
    } else {
        let fresh16 = GAME.g_game.demo_p;
        GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
        *fresh16 = ((*cmd).angleturn as ::core::ffi::c_int >> 8 as ::core::ffi::c_int) as byte;
    }
    let fresh17 = GAME.g_game.demo_p;
    GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
    *fresh17 = (*cmd).buttons;
    GAME.g_game.demo_p = demo_start;
    if GAME.g_game.demo_p > GAME.g_game.demoend.offset(-(16 as ::core::ffi::c_int as isize)) {
        if GAME.g_game.vanilla_demo_limit != 0 {
            G_CheckDemoStatus();
            return;
        } else {
            IncreaseDemoBuffer();
        }
    }
    G_ReadDemoTiccmd(cmd);
}
#[no_mangle]
pub unsafe extern "C" fn G_RecordDemo(mut name: *mut ::core::ffi::c_char) {
    let mut demoname_size: size_t = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut maxsize: ::core::ffi::c_int = 0;
    GAME.g_game.usergame = false_0 as boolean;
    demoname_size = strlen(name).wrapping_add(5 as size_t);
    GAME.g_game.demoname = Z_Malloc(&mut GAME, 
        demoname_size as ::core::ffi::c_int,
        PU_STATIC as ::core::ffi::c_int,
        NULL_0,
    ) as *mut ::core::ffi::c_char;
    M_snprintf(
        GAME.g_game.demoname,
        demoname_size,
        b"%s.lmp\0" as *const u8 as *const ::core::ffi::c_char,
        name,
    );
    maxsize = 0x20000 as ::core::ffi::c_int;
    i = M_CheckParmWithArgs(&mut GAME, 
        b"-maxdemo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    );
    if i != 0 {
        maxsize = atoi(*GAME.m_argv.myargv.offset((i + 1 as ::core::ffi::c_int) as isize))
            * 1024 as ::core::ffi::c_int;
    }
    GAME.g_game.demobuffer = Z_Malloc(&mut GAME, maxsize, PU_STATIC as ::core::ffi::c_int, NULL_0) as *mut byte;
    GAME.g_game.demoend = GAME.g_game.demobuffer.offset(maxsize as isize);
    GAME.g_game.demorecording = true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn G_VanillaVersionCode() -> ::core::ffi::c_int {
    match GAME.doomstat.gameversion as ::core::ffi::c_uint {
        0 => {
            I_Error(
                b"Doom 1.2 does not have a version code!\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
        }
        1 => {}
        2 => return 107 as ::core::ffi::c_int,
        3 => return 108 as ::core::ffi::c_int,
        4 | _ => return 109 as ::core::ffi::c_int,
    }
    return 106 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn G_BeginRecording() {
    let mut i: ::core::ffi::c_int = 0;
    GAME.g_game.longtics = (M_CheckParm(&mut GAME, 
        b"-longtics\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean;
    GAME.g_game.lowres_turn = (GAME.g_game.longtics == 0) as ::core::ffi::c_int as boolean;
    GAME.g_game.demo_p = GAME.g_game.demobuffer;
    if GAME.g_game.longtics != 0 {
        let fresh0 = GAME.g_game.demo_p;
        GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
        *fresh0 = DOOM_191_VERSION as byte;
    } else {
        let fresh1 = GAME.g_game.demo_p;
        GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
        *fresh1 = G_VanillaVersionCode() as byte;
    }
    let fresh2 = GAME.g_game.demo_p;
    GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
    *fresh2 = GAME.g_game.gameskill as byte;
    let fresh3 = GAME.g_game.demo_p;
    GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
    *fresh3 = GAME.g_game.gameepisode as byte;
    let fresh4 = GAME.g_game.demo_p;
    GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
    *fresh4 = GAME.g_game.gamemap as byte;
    let fresh5 = GAME.g_game.demo_p;
    GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
    *fresh5 = GAME.g_game.deathmatch as byte;
    let fresh6 = GAME.g_game.demo_p;
    GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
    *fresh6 = GAME.d_main.respawnparm as byte;
    let fresh7 = GAME.g_game.demo_p;
    GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
    *fresh7 = GAME.d_main.fastparm as byte;
    let fresh8 = GAME.g_game.demo_p;
    GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
    *fresh8 = GAME.d_main.nomonsters as byte;
    let fresh9 = GAME.g_game.demo_p;
    GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
    *fresh9 = GAME.g_game.consoleplayer as byte;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        let fresh10 = GAME.g_game.demo_p;
        GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
        *fresh10 = GAME.g_game.playeringame[i as usize] as byte;
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn G_DeferedPlayDemo(mut name: *mut ::core::ffi::c_char) {
    GAME.g_game.defdemoname = name;
    GAME.g_game.gameaction = ga_playdemo;
}
unsafe extern "C" fn DemoVersionDescription(
    mut version: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    static mut resultbuf: [::core::ffi::c_char; 16] = [0; 16];
    match version {
        104 => {
            return b"v1.4\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        105 => {
            return b"v1.5\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        106 => {
            return b"v1.6/v1.666\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        107 => {
            return b"v1.7/v1.7a\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        108 => {
            return b"v1.8\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        109 => {
            return b"v1.9\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        _ => {}
    }
    if version >= 0 as ::core::ffi::c_int && version <= 4 as ::core::ffi::c_int {
        return b"v1.0/v1.1/v1.2\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    } else {
        M_snprintf(
            &raw mut resultbuf as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t,
            b"%i.%i (unknown)\0" as *const u8 as *const ::core::ffi::c_char,
            version / 100 as ::core::ffi::c_int,
            version % 100 as ::core::ffi::c_int,
        );
        return &raw mut resultbuf as *mut ::core::ffi::c_char;
    };
}
#[no_mangle]
pub unsafe extern "C" fn G_DoPlayDemo() {
    let mut skill: skill_t = sk_baby;
    let mut i: ::core::ffi::c_int = 0;
    let mut episode: ::core::ffi::c_int = 0;
    let mut map: ::core::ffi::c_int = 0;
    let mut demoversion: ::core::ffi::c_int = 0;
    GAME.g_game.gameaction = ga_nothing;
    GAME.g_game.demo_p = W_CacheLumpName(GAME.alias(), GAME.g_game.defdemoname, PU_STATIC as ::core::ffi::c_int) as *mut byte;
    GAME.g_game.demobuffer = GAME.g_game.demo_p;
    let fresh24 = GAME.g_game.demo_p;
    GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
    demoversion = *fresh24 as ::core::ffi::c_int;
    if demoversion == G_VanillaVersionCode() {
        GAME.g_game.longtics = false_0 as boolean;
    } else if demoversion == DOOM_191_VERSION {
        GAME.g_game.longtics = true_0 as boolean;
    } else {
        let mut message: *mut ::core::ffi::c_char = b"Demo is from a different game version!\n(read %i, should be %i)\n\n*** You may need to upgrade your version of Doom to v1.9. ***\n    See: https://www.doomworld.com/classicdoom/info/patches.php\n    This appears to be %s.\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        printf(
            message,
            demoversion,
            G_VanillaVersionCode(),
            DemoVersionDescription(demoversion),
        );
    }
    let fresh25 = GAME.g_game.demo_p;
    GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
    skill = *fresh25 as skill_t;
    let fresh26 = GAME.g_game.demo_p;
    GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
    episode = *fresh26 as ::core::ffi::c_int;
    let fresh27 = GAME.g_game.demo_p;
    GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
    map = *fresh27 as ::core::ffi::c_int;
    let fresh28 = GAME.g_game.demo_p;
    GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
    GAME.g_game.deathmatch = *fresh28 as ::core::ffi::c_int;
    let fresh29 = GAME.g_game.demo_p;
    GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
    GAME.d_main.respawnparm = *fresh29 as boolean;
    let fresh30 = GAME.g_game.demo_p;
    GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
    GAME.d_main.fastparm = *fresh30 as boolean;
    let fresh31 = GAME.g_game.demo_p;
    GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
    GAME.d_main.nomonsters = *fresh31 as boolean;
    let fresh32 = GAME.g_game.demo_p;
    GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
    GAME.g_game.consoleplayer = *fresh32 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        let fresh33 = GAME.g_game.demo_p;
        GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
        GAME.g_game.playeringame[i as usize] = *fresh33 as boolean;
        i += 1;
    }
    if GAME.g_game.playeringame[1 as ::core::ffi::c_int as usize] != 0
        || M_CheckParm(&mut GAME, 
            b"-solo-net\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        ) > 0 as ::core::ffi::c_int
        || M_CheckParm(&mut GAME, 
            b"-netdemo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        ) > 0 as ::core::ffi::c_int
    {
        GAME.g_game.netgame = true_0 as boolean;
        GAME.g_game.netdemo = true_0 as boolean;
    }
    GAME.g_game.precache = false_0 as boolean;
    G_InitNew(skill, episode, map);
    GAME.g_game.precache = true_0 as boolean;
    GAME.g_game.starttime = I_GetTime(&mut GAME);
    GAME.g_game.usergame = false_0 as boolean;
    GAME.g_game.demoplayback = true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn G_TimeDemo(mut name: *mut ::core::ffi::c_char) {
    GAME.g_game.nodrawers = M_CheckParm(&mut GAME, 
        b"-nodraw\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) as boolean;
    GAME.g_game.timingdemo = true_0 as boolean;
    GAME.d_loop.singletics = true_0 as boolean;
    GAME.g_game.defdemoname = name;
    GAME.g_game.gameaction = ga_playdemo;
}
#[no_mangle]
pub unsafe extern "C" fn G_CheckDemoStatus() -> boolean {
    let mut endtime: ::core::ffi::c_int = 0;
    if GAME.g_game.timingdemo != 0 {
        let mut fps: ::core::ffi::c_float = 0.;
        let mut realtics: ::core::ffi::c_int = 0;
        endtime = I_GetTime(&mut GAME);
        realtics = endtime - GAME.g_game.starttime;
        fps = GAME.d_loop.gametic as ::core::ffi::c_float * TICRATE as ::core::ffi::c_float
            / realtics as ::core::ffi::c_float;
        GAME.g_game.timingdemo = false_0 as boolean;
        GAME.g_game.demoplayback = false_0 as boolean;
        I_Error(
            b"timed %i gametics in %i realtics (%f fps)\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            GAME.d_loop.gametic,
            realtics,
            fps as ::core::ffi::c_double,
        );
    }
    if GAME.g_game.demoplayback != 0 {
        W_ReleaseLumpName(GAME.alias(), GAME.g_game.defdemoname);
        GAME.g_game.demoplayback = false_0 as boolean;
        GAME.g_game.netdemo = false_0 as boolean;
        GAME.g_game.netgame = false_0 as boolean;
        GAME.g_game.deathmatch = false_0;
        GAME.g_game.playeringame[3 as ::core::ffi::c_int as usize] = 0 as boolean;
        GAME.g_game.playeringame[2 as ::core::ffi::c_int as usize] =
            GAME.g_game.playeringame[3 as ::core::ffi::c_int as usize];
        GAME.g_game.playeringame[1 as ::core::ffi::c_int as usize] =
            GAME.g_game.playeringame[2 as ::core::ffi::c_int as usize];
        GAME.d_main.respawnparm = false_0 as boolean;
        GAME.d_main.fastparm = false_0 as boolean;
        GAME.d_main.nomonsters = false_0 as boolean;
        GAME.g_game.consoleplayer = 0 as ::core::ffi::c_int;
        if GAME.g_game.singledemo != 0 {
            I_Quit(&mut GAME);
        } else {
            D_AdvanceDemo();
        }
        return true_0 as boolean;
    }
    if GAME.g_game.demorecording != 0 {
        let fresh11 = GAME.g_game.demo_p;
        GAME.g_game.demo_p = GAME.g_game.demo_p.offset(1);
        *fresh11 = DEMOMARKER as byte;
        M_WriteFile(
            GAME.g_game.demoname,
            GAME.g_game.demobuffer as *mut ::core::ffi::c_void,
            GAME.g_game.demo_p.offset_from(GAME.g_game.demobuffer) as ::core::ffi::c_long as ::core::ffi::c_int,
        );
        Z_Free(GAME.alias(), GAME.g_game.demobuffer as *mut ::core::ffi::c_void);
        GAME.g_game.demorecording = false_0 as boolean;
        I_Error(
            b"Demo %s recorded\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            GAME.g_game.demoname,
        );
    }
    return false_0 as boolean;
}
unsafe extern "C" fn run_static_initializers() {
    GAME.g_game.joybuttons = (&raw mut GAME.g_game.joyarray as *mut boolean).offset(1 as ::core::ffi::c_int as isize)
        as *mut boolean;
    GAME.g_game.mousebuttons = (&raw mut GAME.g_game.mousearray as *mut boolean).offset(1 as ::core::ffi::c_int as isize)
        as *mut boolean;
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];

pub struct GGameState {
    pub oldgamestate: gamestate_t,
    pub gameaction: gameaction_t,
    pub gamestate: gamestate_t,
    pub gameskill: skill_t,
    pub respawnmonsters: boolean,
    pub gameepisode: ::core::ffi::c_int,
    pub gamemap: ::core::ffi::c_int,
    pub paused: boolean,
    pub sendpause: boolean,
    pub sendsave: boolean,
    pub usergame: boolean,
    pub timingdemo: boolean,
    pub nodrawers: boolean,
    pub starttime: ::core::ffi::c_int,
    pub viewactive: boolean,
    pub netgame: boolean,
    pub playeringame: [boolean; 4],
    pub players: [player_t; 4],
    pub turbodetected: [boolean; 4],
    pub displayplayer: ::core::ffi::c_int,
    pub levelstarttic: ::core::ffi::c_int,
    pub totalkills: ::core::ffi::c_int,
    pub totalitems: ::core::ffi::c_int,
    pub totalsecret: ::core::ffi::c_int,
    pub demoname: *mut ::core::ffi::c_char,
    pub demorecording: boolean,
    pub longtics: boolean,
    pub demoplayback: boolean,
    pub netdemo: boolean,
    pub demobuffer: *mut byte,
    pub demo_p: *mut byte,
    pub demoend: *mut byte,
    pub singledemo: boolean,
    pub precache: boolean,
    pub testcontrols: boolean,
    pub testcontrols_mousespeed: ::core::ffi::c_int,
    pub wminfo: wbstartstruct_t,
    pub next_weapon: ::core::ffi::c_int,
    pub weapon_order_table: [C2RustUnnamed_8f3a1846; 9],
    pub gamekeydown: [boolean; 256],
    pub turnheld: ::core::ffi::c_int,
    pub mousearray: [boolean; 9],
    pub mousebuttons: *mut boolean,
    pub mousex: ::core::ffi::c_int,
    pub mousey: ::core::ffi::c_int,
    pub dclicktime: ::core::ffi::c_int,
    pub dclickstate: boolean,
    pub dclicks: ::core::ffi::c_int,
    pub dclicktime2: ::core::ffi::c_int,
    pub dclickstate2: boolean,
    pub dclicks2: ::core::ffi::c_int,
    pub joyxmove: ::core::ffi::c_int,
    pub joyymove: ::core::ffi::c_int,
    pub joystrafemove: ::core::ffi::c_int,
    pub joyarray: [boolean; 21],
    pub joybuttons: *mut boolean,
    pub savegameslot: ::core::ffi::c_int,
    pub savedescription: [::core::ffi::c_char; 32],
    pub bodyque: [*mut mobj_t; 32],
    pub bodyqueslot: ::core::ffi::c_int,
    pub vanilla_savegame_limit: ::core::ffi::c_int,
    pub vanilla_demo_limit: ::core::ffi::c_int,
    pub pars: [[::core::ffi::c_int; 10]; 4],
    pub cpars: [::core::ffi::c_int; 32],
    pub secretexit: boolean,
    pub savename: [::core::ffi::c_char; 256],
    pub d_skill: skill_t,
    pub d_episode: ::core::ffi::c_int,
    pub d_map: ::core::ffi::c_int,
    pub defdemoname: *mut ::core::ffi::c_char,
    pub timelimit: ::core::ffi::c_int,
    pub deathmatch: ::core::ffi::c_int,
    pub consoleplayer: ::core::ffi::c_int,
    pub lowres_turn: boolean,
    pub consistancy: [[byte; 128]; 4],
    pub forwardmove: [fixed_t; 2],
    pub sidemove: [fixed_t; 2],
    pub angleturn: [fixed_t; 3],
}
impl GGameState {
    pub const fn new() -> Self {
        Self {
            oldgamestate: GS_LEVEL,
            gameaction: ga_nothing,
            gamestate: GS_LEVEL,
            gameskill: sk_baby,
            respawnmonsters: 0,
            gameepisode: 0,
            gamemap: 0,
            paused: 0,
            sendpause: 0,
            sendsave: 0,
            usergame: 0,
            timingdemo: 0,
            nodrawers: 0,
            starttime: 0,
            viewactive: 0,
            netgame: 0,
            playeringame: [0; 4],
            players: [player_s {
    mo: ::core::ptr::null::<mobj_t>() as *mut mobj_t,
    playerstate: PST_LIVE,
    cmd: ticcmd_t {
        forwardmove: 0,
        sidemove: 0,
        angleturn: 0,
        chatchar: 0,
        buttons: 0,
        consistancy: 0,
        buttons2: 0,
        inventory: 0,
        lookfly: 0,
        arti: 0,
    },
    viewz: 0,
    viewheight: 0,
    deltaviewheight: 0,
    bob: 0,
    health: 0,
    armorpoints: 0,
    armortype: 0,
    powers: [0; 6],
    cards: [0; 6],
    backpack: 0,
    frags: [0; 4],
    readyweapon: wp_fist,
    pendingweapon: wp_fist,
    weaponowned: [0; 9],
    ammo: [0; 4],
    maxammo: [0; 4],
    attackdown: 0,
    usedown: 0,
    cheats: 0,
    refire: 0,
    killcount: 0,
    itemcount: 0,
    secretcount: 0,
    message: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    damagecount: 0,
    bonuscount: 0,
    attacker: ::core::ptr::null::<mobj_t>() as *mut mobj_t,
    extralight: 0,
    fixedcolormap: 0,
    colormap: 0,
    psprites: [pspdef_t {
        state: ::core::ptr::null::<state_t>() as *mut state_t,
        tics: 0,
        sx: 0,
        sy: 0,
    }; 2],
    didsecret: 0,
}; 4],
            turbodetected: [0; 4],
            displayplayer: 0,
            levelstarttic: 0,
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            demoname: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
            demorecording: 0,
            longtics: 0,
            demoplayback: 0,
            netdemo: 0,
            demobuffer: ::core::ptr::null::<byte>() as *mut byte,
            demo_p: ::core::ptr::null::<byte>() as *mut byte,
            demoend: ::core::ptr::null::<byte>() as *mut byte,
            singledemo: 0,
            precache: true_0 as boolean,
            testcontrols: false_0 as boolean,
            testcontrols_mousespeed: 0,
            wminfo: wbstartstruct_t {
    epsd: 0,
    didsecret: 0,
    last: 0,
    next: 0,
    maxkills: 0,
    maxitems: 0,
    maxsecret: 0,
    maxfrags: 0,
    partime: 0,
    pnum: 0,
    plyr: [wbplayerstruct_t {
        in_0: 0,
        skills: 0,
        sitems: 0,
        ssecret: 0,
        stime: 0,
        frags: [0; 4],
        score: 0,
    }; 4],
},
            next_weapon: 0 as ::core::ffi::c_int,
            weapon_order_table: [
    C2RustUnnamed_8f3a1846 {
        weapon: wp_fist,
        weapon_num: wp_fist,
    },
    C2RustUnnamed_8f3a1846 {
        weapon: wp_chainsaw,
        weapon_num: wp_fist,
    },
    C2RustUnnamed_8f3a1846 {
        weapon: wp_pistol,
        weapon_num: wp_pistol,
    },
    C2RustUnnamed_8f3a1846 {
        weapon: wp_shotgun,
        weapon_num: wp_shotgun,
    },
    C2RustUnnamed_8f3a1846 {
        weapon: wp_supershotgun,
        weapon_num: wp_shotgun,
    },
    C2RustUnnamed_8f3a1846 {
        weapon: wp_chaingun,
        weapon_num: wp_chaingun,
    },
    C2RustUnnamed_8f3a1846 {
        weapon: wp_missile,
        weapon_num: wp_missile,
    },
    C2RustUnnamed_8f3a1846 {
        weapon: wp_plasma,
        weapon_num: wp_plasma,
    },
    C2RustUnnamed_8f3a1846 {
        weapon: wp_bfg,
        weapon_num: wp_bfg,
    },
],
            gamekeydown: [0; 256],
            turnheld: 0,
            mousearray: [0; 9],
            mousebuttons: ::core::ptr::null::<boolean>() as *mut boolean,
            mousex: 0,
            mousey: 0,
            dclicktime: 0,
            dclickstate: 0,
            dclicks: 0,
            dclicktime2: 0,
            dclickstate2: 0,
            dclicks2: 0,
            joyxmove: 0,
            joyymove: 0,
            joystrafemove: 0,
            joyarray: [0; 21],
            joybuttons: ::core::ptr::null::<boolean>() as *mut boolean,
            savegameslot: 0,
            savedescription: [0; 32],
            bodyque: [::core::ptr::null::<mobj_t>() as *mut mobj_t; 32],
            bodyqueslot: 0,
            vanilla_savegame_limit: 1 as ::core::ffi::c_int,
            vanilla_demo_limit: 1 as ::core::ffi::c_int,
            pars: [
    [0 as ::core::ffi::c_int; 10],
    [
        0 as ::core::ffi::c_int,
        30 as ::core::ffi::c_int,
        75 as ::core::ffi::c_int,
        120 as ::core::ffi::c_int,
        90 as ::core::ffi::c_int,
        165 as ::core::ffi::c_int,
        180 as ::core::ffi::c_int,
        180 as ::core::ffi::c_int,
        30 as ::core::ffi::c_int,
        165 as ::core::ffi::c_int,
    ],
    [
        0 as ::core::ffi::c_int,
        90 as ::core::ffi::c_int,
        90 as ::core::ffi::c_int,
        90 as ::core::ffi::c_int,
        120 as ::core::ffi::c_int,
        90 as ::core::ffi::c_int,
        360 as ::core::ffi::c_int,
        240 as ::core::ffi::c_int,
        30 as ::core::ffi::c_int,
        170 as ::core::ffi::c_int,
    ],
    [
        0 as ::core::ffi::c_int,
        90 as ::core::ffi::c_int,
        45 as ::core::ffi::c_int,
        90 as ::core::ffi::c_int,
        150 as ::core::ffi::c_int,
        90 as ::core::ffi::c_int,
        90 as ::core::ffi::c_int,
        165 as ::core::ffi::c_int,
        30 as ::core::ffi::c_int,
        135 as ::core::ffi::c_int,
    ],
],
            cpars: [
    30 as ::core::ffi::c_int,
    90 as ::core::ffi::c_int,
    120 as ::core::ffi::c_int,
    120 as ::core::ffi::c_int,
    90 as ::core::ffi::c_int,
    150 as ::core::ffi::c_int,
    120 as ::core::ffi::c_int,
    120 as ::core::ffi::c_int,
    270 as ::core::ffi::c_int,
    90 as ::core::ffi::c_int,
    210 as ::core::ffi::c_int,
    150 as ::core::ffi::c_int,
    150 as ::core::ffi::c_int,
    150 as ::core::ffi::c_int,
    210 as ::core::ffi::c_int,
    150 as ::core::ffi::c_int,
    420 as ::core::ffi::c_int,
    150 as ::core::ffi::c_int,
    210 as ::core::ffi::c_int,
    150 as ::core::ffi::c_int,
    240 as ::core::ffi::c_int,
    150 as ::core::ffi::c_int,
    180 as ::core::ffi::c_int,
    150 as ::core::ffi::c_int,
    150 as ::core::ffi::c_int,
    300 as ::core::ffi::c_int,
    330 as ::core::ffi::c_int,
    420 as ::core::ffi::c_int,
    300 as ::core::ffi::c_int,
    180 as ::core::ffi::c_int,
    120 as ::core::ffi::c_int,
    30 as ::core::ffi::c_int,
],
            secretexit: 0,
            savename: [0; 256],
            d_skill: sk_baby,
            d_episode: 0,
            d_map: 0,
            defdemoname: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
            timelimit: 0,
            deathmatch: 0,
            consoleplayer: 0,
            lowres_turn: 0,
            consistancy: [[0; 128]; 4],
            forwardmove: [0x19 as ::core::ffi::c_int, 0x32 as ::core::ffi::c_int],
            sidemove: [0x18 as ::core::ffi::c_int, 0x28 as ::core::ffi::c_int],
            angleturn: [
    640 as ::core::ffi::c_int,
    1280 as ::core::ffi::c_int,
    320 as ::core::ffi::c_int,
],
        }
    }
}
