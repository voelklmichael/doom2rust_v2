#![forbid(unsafe_code)]
use crate::types::SubsectorRef;
use crate::types::MobjRef;
use crate::types::*;
use crate::src::am_map::{AM_Responder, AM_Stop, AM_Ticker};
use crate::src::d_main::{D_AdvanceDemo, D_PageTicker};
use crate::src::f_finale::{F_Responder, F_StartFinale, F_Ticker};
use crate::src::hu_stuff::{HU_Responder, HU_Ticker, HU_dequeueChatChar};
use crate::src::i_system::{I_Error, I_Quit};
use crate::src::i_timer::{I_GetTime};
use crate::src::m_argv::{M_CheckParm, M_CheckParmWithArgs};
use crate::src::m_controls::KEY_WEAPONS;
use crate::src::m_menu::{M_StartControlPanel};
use crate::src::m_misc::{M_TempFile, M_WriteFile};
use crate::src::m_random::{M_ClearRandom, P_Random};
use crate::src::p_map::{P_CheckPosition};
use crate::src::p_mobj::{P_RemoveMobj, P_SpawnMobj, P_SpawnPlayer};
use crate::src::p_saveg::{P_ArchivePlayers, P_ArchiveSpecials, P_ArchiveThinkers, P_ArchiveWorld, P_ReadSaveGameEOF, P_ReadSaveGameHeader, P_SaveGameFile, P_TempSaveGameFile, P_UnArchivePlayers, P_UnArchiveSpecials, P_UnArchiveThinkers, P_UnArchiveWorld, P_WriteSaveGameEOF, P_WriteSaveGameHeader};
use crate::src::p_setup::{P_SetupLevel};
use crate::src::p_tick::{P_Ticker};
use crate::src::r_data::{R_FlatNumForName, R_TextureNumForName};
use crate::src::r_draw::{R_FillBackScreen};
use crate::src::r_main::{R_ExecuteSetViewSize, R_PointInSubsector};
use crate::src::s_sound::{SoundOrigin, S_PauseSound, S_ResumeSound, S_StartSound};
use crate::src::st_stuff::{ST_Responder, ST_Ticker};
use crate::src::statdump::{StatCopy};
use crate::src::v_video::{V_ScreenShot};
use crate::src::w_wad::{W_LumpVecName, W_CheckNumForName, W_ReleaseLumpName};
use crate::src::wi_stuff::{WI_End, WI_Start, WI_Ticker};
use crate::src::game::GameState;
fn WeaponSelectable(g: &mut GameState, weapon: weapontype_t) -> boolean {
    if weapon == wp_supershotgun as i32 as u32
        && (if g.doomstat.gamemission
            == pack_chex as i32 as u32
        {
            doom as i32 as u32
        } else {
            if g.doomstat.gamemission
                == pack_hacx as i32 as u32
            {
                doom2 as i32 as u32
            } else {
                g.doomstat.gamemission
            }
        }) == doom as i32 as u32
    {
        return false_0 as boolean;
    }
    if (weapon == wp_plasma as i32 as u32
        || weapon == wp_bfg as i32 as u32)
        && g.doomstat.gamemission == doom as i32 as u32
        && g.doomstat.gamemode == shareware as i32 as u32
    {
        return false_0 as boolean;
    }
    if g.g_game.players[g.g_game.consoleplayer as usize].weaponowned[weapon as usize] == 0 {
        return false_0 as boolean;
    }
    if weapon == wp_fist as i32 as u32
        && g.g_game.players[g.g_game.consoleplayer as usize].weaponowned[wp_chainsaw as i32 as usize]
            != 0
        && g.g_game.players[g.g_game.consoleplayer as usize].powers[pw_strength as i32 as usize] == 0
    {
        return false_0 as boolean;
    }
    return true_0 as boolean;
}
fn G_NextWeapon(g: &mut GameState, direction: i32) -> i32 {
    let mut weapon: weapontype_t = wp_fist;
    let mut start_i: i32 = 0;
    let mut i: i32 = 0;
    if g.g_game.players[g.g_game.consoleplayer as usize].pendingweapon
        == wp_nochange as i32 as u32
    {
        weapon = g.g_game.players[g.g_game.consoleplayer as usize].readyweapon;
    } else {
        weapon = g.g_game.players[g.g_game.consoleplayer as usize].pendingweapon;
    }
    i = 0;
    while (i as usize)
        < (::core::mem::size_of::<[C2RustUnnamed_8f3a1846; 9]>() as usize)
            .wrapping_div(::core::mem::size_of::<C2RustUnnamed_8f3a1846>() as usize)
    {
        if g.g_game.weapon_order_table[i as usize].weapon
            == weapon as u32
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
            ) as i32;
        if !(i != start_i && WeaponSelectable(g, g.g_game.weapon_order_table[i as usize].weapon) == 0) {
            break;
        }
    }
    return g.g_game.weapon_order_table[i as usize].weapon_num as i32;
}
pub fn G_BuildTiccmd(g: &mut GameState, cmd: &mut ticcmd_t, maketic: i32) {
    let mut i: i32 = 0;
    let mut strafe: boolean = 0;
    let mut bstrafe: boolean = 0;
    let mut speed: i32 = 0;
    let mut tspeed: i32 = 0;
    let mut forward: i32 = 0;
    let mut side: i32 = 0;
    *cmd = ticcmd_t::zeroed();
    cmd.consistancy = g.g_game.consistancy[g.g_game.consoleplayer as usize][(maketic % BACKUPTICS) as usize];
    strafe = (g.g_game.gamekeydown[g.m_controls.key_strafe as usize] != 0
        || g.g_game.mousearray[((g.m_controls.mousebstrafe) + 1) as usize] != 0
        || g.g_game.joyarray[((g.m_controls.joybstrafe) + 1) as usize] != 0) as i32
        as boolean;
    speed = (g.m_controls.key_speed >= NUMKEYS
        || g.m_controls.joybspeed >= MAX_JOY_BUTTONS
        || g.g_game.gamekeydown[g.m_controls.key_speed as usize] != 0
        || g.g_game.joyarray[((g.m_controls.joybspeed) + 1) as usize] != 0) as i32;
    side = 0;
    forward = side;
    if g.g_game.joyxmove < 0
        || g.g_game.joyxmove > 0
        || g.g_game.gamekeydown[g.m_controls.key_right as usize] != 0
        || g.g_game.gamekeydown[g.m_controls.key_left as usize] != 0
    {
        g.g_game.turnheld += g.d_loop.ticdup;
    } else {
        g.g_game.turnheld = 0;
    }
    if g.g_game.turnheld < SLOWTURNTICS {
        tspeed = 2;
    } else {
        tspeed = speed;
    }
    if strafe != 0 {
        if g.g_game.gamekeydown[g.m_controls.key_right as usize] != 0 {
            side += g.g_game.sidemove[speed as usize];
        }
        if g.g_game.gamekeydown[g.m_controls.key_left as usize] != 0 {
            side -= g.g_game.sidemove[speed as usize];
        }
        if g.g_game.joyxmove > 0 {
            side += g.g_game.sidemove[speed as usize];
        }
        if g.g_game.joyxmove < 0 {
            side -= g.g_game.sidemove[speed as usize];
        }
    } else {
        if g.g_game.gamekeydown[g.m_controls.key_right as usize] != 0 {
            cmd.angleturn = (cmd.angleturn as i32
                - g.g_game.angleturn[tspeed as usize])
                as i16;
        }
        if g.g_game.gamekeydown[g.m_controls.key_left as usize] != 0 {
            cmd.angleturn = (cmd.angleturn as i32
                + g.g_game.angleturn[tspeed as usize])
                as i16;
        }
        if g.g_game.joyxmove > 0 {
            cmd.angleturn = (cmd.angleturn as i32
                - g.g_game.angleturn[tspeed as usize])
                as i16;
        }
        if g.g_game.joyxmove < 0 {
            cmd.angleturn = (cmd.angleturn as i32
                + g.g_game.angleturn[tspeed as usize])
                as i16;
        }
    }
    if g.g_game.gamekeydown[g.m_controls.key_up as usize] != 0 {
        forward += g.g_game.forwardmove[speed as usize];
    }
    if g.g_game.gamekeydown[g.m_controls.key_down as usize] != 0 {
        forward -= g.g_game.forwardmove[speed as usize];
    }
    if g.g_game.joyymove < 0 {
        forward += g.g_game.forwardmove[speed as usize];
    }
    if g.g_game.joyymove > 0 {
        forward -= g.g_game.forwardmove[speed as usize];
    }
    if g.g_game.gamekeydown[g.m_controls.key_strafeleft as usize] != 0
        || g.g_game.joyarray[((g.m_controls.joybstrafeleft) + 1) as usize] != 0
        || g.g_game.mousearray[((g.m_controls.mousebstrafeleft) + 1) as usize] != 0
        || g.g_game.joystrafemove < 0
    {
        side -= g.g_game.sidemove[speed as usize];
    }
    if g.g_game.gamekeydown[g.m_controls.key_straferight as usize] != 0
        || g.g_game.joyarray[((g.m_controls.joybstraferight) + 1) as usize] != 0
        || g.g_game.mousearray[((g.m_controls.mousebstraferight) + 1) as usize] != 0
        || g.g_game.joystrafemove > 0
    {
        side += g.g_game.sidemove[speed as usize];
    }
    cmd.chatchar = HU_dequeueChatChar(g) as byte;
    if g.g_game.gamekeydown[g.m_controls.key_fire as usize] != 0
        || g.g_game.mousearray[((g.m_controls.mousebfire) + 1) as usize] != 0
        || g.g_game.joyarray[((g.m_controls.joybfire) + 1) as usize] != 0
    {
        cmd.buttons =
            (cmd.buttons as i32 | BT_ATTACK as i32) as byte;
    }
    if g.g_game.gamekeydown[g.m_controls.key_use as usize] != 0
        || g.g_game.joyarray[((g.m_controls.joybuse) + 1) as usize] != 0
        || g.g_game.mousearray[((g.m_controls.mousebuse) + 1) as usize] != 0
    {
        cmd.buttons =
            (cmd.buttons as i32 | BT_USE as i32) as byte;
        g.g_game.dclicks = 0;
    }
    if g.g_game.gamestate == GS_LEVEL as i32 as u32
        && g.g_game.next_weapon != 0
    {
        i = { let __a0 = g.g_game.next_weapon; G_NextWeapon(g, __a0) };
        cmd.buttons =
            (cmd.buttons as i32 | BT_CHANGE as i32) as byte;
        cmd.buttons = (cmd.buttons as i32
            | i << BT_WEAPONSHIFT as i32) as byte;
    } else {
        i = 0;
        while (i as usize)
            < (KEY_WEAPONS.len())
        {
            let key: i32 = KEY_WEAPONS[i as usize];
            if g.g_game.gamekeydown[key as usize] != 0 {
                cmd.buttons = (cmd.buttons as i32
                    | BT_CHANGE as i32) as byte;
                cmd.buttons = (cmd.buttons as i32
                    | i << BT_WEAPONSHIFT as i32)
                    as byte;
                break;
            } else {
                i += 1;
            }
        }
    }
    g.g_game.next_weapon = 0;
    if g.g_game.mousearray[((g.m_controls.mousebforward) + 1) as usize] != 0 {
        forward += g.g_game.forwardmove[speed as usize];
    }
    if g.g_game.mousearray[((g.m_controls.mousebbackward) + 1) as usize] != 0 {
        forward -= g.g_game.forwardmove[speed as usize];
    }
    if g.m_controls.dclick_use != 0 {
        if g.g_game.mousearray[((g.m_controls.mousebforward) + 1) as usize] != g.g_game.dclickstate
            && g.g_game.dclicktime > 1
        {
            g.g_game.dclickstate = g.g_game.mousearray[((g.m_controls.mousebforward) + 1) as usize];
            if g.g_game.dclickstate != 0 {
                g.g_game.dclicks += 1;
            }
            if g.g_game.dclicks == 2 {
                cmd.buttons =
                    (cmd.buttons as i32 | BT_USE as i32) as byte;
                g.g_game.dclicks = 0;
            } else {
                g.g_game.dclicktime = 0;
            }
        } else {
            g.g_game.dclicktime += g.d_loop.ticdup;
            if g.g_game.dclicktime > 20 {
                g.g_game.dclicks = 0;
                g.g_game.dclickstate = 0 as boolean;
            }
        }
        bstrafe = (g.g_game.mousearray[((g.m_controls.mousebstrafe) + 1) as usize] != 0
            || g.g_game.joyarray[((g.m_controls.joybstrafe) + 1) as usize] != 0) as i32
            as boolean;
        if bstrafe != g.g_game.dclickstate2 && g.g_game.dclicktime2 > 1 {
            g.g_game.dclickstate2 = bstrafe;
            if g.g_game.dclickstate2 != 0 {
                g.g_game.dclicks2 += 1;
            }
            if g.g_game.dclicks2 == 2 {
                cmd.buttons =
                    (cmd.buttons as i32 | BT_USE as i32) as byte;
                g.g_game.dclicks2 = 0;
            } else {
                g.g_game.dclicktime2 = 0;
            }
        } else {
            g.g_game.dclicktime2 += g.d_loop.ticdup;
            if g.g_game.dclicktime2 > 20 {
                g.g_game.dclicks2 = 0;
                g.g_game.dclickstate2 = 0 as boolean;
            }
        }
    }
    forward += g.g_game.mousey;
    if strafe != 0 {
        side += g.g_game.mousex * 2;
    } else {
        cmd.angleturn = (cmd.angleturn as i32
            - g.g_game.mousex * 0x8_i32)
            as i16;
    }
    if g.g_game.mousex == 0 {
        g.g_game.testcontrols_mousespeed = 0;
    }
    g.g_game.mousey = 0;
    g.g_game.mousex = g.g_game.mousey;
    if forward > g.g_game.forwardmove[1 as usize] {
        forward = g.g_game.forwardmove[1 as usize];
    } else if forward < -g.g_game.forwardmove[1 as usize] {
        forward = -g.g_game.forwardmove[1 as usize];
    }
    if side > g.g_game.forwardmove[1 as usize] {
        side = g.g_game.forwardmove[1 as usize];
    } else if side < -g.g_game.forwardmove[1 as usize] {
        side = -g.g_game.forwardmove[1 as usize];
    }
    cmd.forwardmove =
        (cmd.forwardmove as i32 + forward) as i8;
    cmd.sidemove = (cmd.sidemove as i32 + side) as i8;
    if g.g_game.sendpause != 0 {
        g.g_game.sendpause = false_0 as boolean;
        cmd.buttons =
            (BT_SPECIAL as i32 | BTS_PAUSE as i32) as byte;
    }
    if g.g_game.sendsave != 0 {
        g.g_game.sendsave = false_0 as boolean;
        cmd.buttons = (BT_SPECIAL as i32
            | BTS_SAVEGAME as i32
            | g.g_game.savegameslot << BTS_SAVESHIFT as i32) as byte;
    }
    if g.g_game.lowres_turn != 0 {
        let mut desired_angleturn: i16 = 0;
        desired_angleturn = (cmd.angleturn as i32 + g.g_game.carry as i32)
            as i16;
        cmd.angleturn = (desired_angleturn as i32 + 128
            & 0xff00_i32) as i16;
        g.g_game.carry = (desired_angleturn as i32 - cmd.angleturn as i32)
            as i16;
    }
}
pub fn G_DoLoadLevel(g: &mut GameState) {
    let mut i: i32 = 0;
    g.r_sky.skyflatnum = R_FlatNumForName(g, "F_SKY1");
    if g.doomstat.gamemode == commercial as i32 as u32
        && (g.doomstat.gameversion
            == exe_final2 as i32 as u32
            || g.doomstat.gameversion
                == exe_chex as i32 as u32)
    {
        let skytexturename: &str;
        if g.g_game.gamemap < 12 {
            skytexturename = "SKY1";
        } else if g.g_game.gamemap < 21 {
            skytexturename = "SKY2";
        } else {
            skytexturename = "SKY3";
        }
            g.r_sky.skytexture = R_TextureNumForName(g, skytexturename);
    }
    g.g_game.levelstarttic = g.d_loop.gametic;
    if g.d_main.wipegamestate == GS_LEVEL as i32 as u32
    {
        g.d_main.wipegamestate = 4294967295 as gamestate_t;
    }
    g.g_game.gamestate = GS_LEVEL;
    i = 0;
    while i < MAXPLAYERS {
        g.g_game.turbodetected[i as usize] = false_0 as boolean;
        if g.g_game.playeringame[i as usize] != 0
            && g.g_game.players[i as usize].playerstate
                == PST_DEAD as i32 as u32
        {
            g.g_game.players[i as usize].playerstate = PST_REBORN;
        }
        g.g_game.players[(i) as usize].frags.fill(0);
        i += 1;
    }
    { let __a0 = g.g_game.gameepisode; let __a1 = g.g_game.gamemap; let __a3 = g.g_game.gameskill; P_SetupLevel(g, __a0, __a1, 0, __a3); };
    g.g_game.displayplayer = g.g_game.consoleplayer;
    g.g_game.gameaction = ga_nothing;
    g.g_game.gamekeydown.fill(0);
    g.g_game.joystrafemove = 0;
    g.g_game.joyymove = g.g_game.joystrafemove;
    g.g_game.joyxmove = g.g_game.joyymove;
    g.g_game.mousey = 0;
    g.g_game.mousex = g.g_game.mousey;
    g.g_game.paused = false_0 as boolean;
    g.g_game.sendsave = g.g_game.paused;
    g.g_game.sendpause = g.g_game.sendsave;
    g.g_game.mousearray.fill(0);
    g.g_game.joyarray.fill(0);
    if g.g_game.testcontrols != 0 {
        g.g_game.players[g.g_game.consoleplayer as usize].message = Some("Press escape to quit.");
    }
}
fn SetJoyButtons(g: &mut GameState, buttons_mask: u32) {
    let mut i: i32 = 0;
    i = 0;
    while i < MAX_JOY_BUTTONS {
        let button_on: i32 =
            (buttons_mask & (1 << i) as u32
                != 0_u32) as i32;
        if g.g_game.joyarray[((i) + 1) as usize] == 0 && button_on != 0 {
            if i == g.m_controls.joybprevweapon {
                g.g_game.next_weapon = -1;
            } else if i == g.m_controls.joybnextweapon {
                g.g_game.next_weapon = 1;
            }
        }
        g.g_game.joyarray[((i) + 1) as usize] = button_on as boolean;
        i += 1;
    }
}
fn SetMouseButtons(g: &mut GameState, buttons_mask: u32) {
    let mut i: i32 = 0;
    i = 0;
    while i < MAX_MOUSE_BUTTONS {
        let button_on: u32 =
            (buttons_mask & (1 << i) as u32
                != 0_u32) as i32
                as u32;
        if g.g_game.mousearray[((i) + 1) as usize] == 0 && button_on != 0 {
            if i == g.m_controls.mousebprevweapon {
                g.g_game.next_weapon = -1;
            } else if i == g.m_controls.mousebnextweapon {
                g.g_game.next_weapon = 1;
            }
        }
        g.g_game.mousearray[((i) + 1) as usize] = button_on as boolean;
        i += 1;
    }
}
pub fn G_Responder(g: &mut GameState, ev: &event_t) -> boolean {
    if g.g_game.gamestate == GS_LEVEL as i32 as u32
        && ev.type_0
            == ev_keydown as i32 as u32
        && ev.data1 == g.m_controls.key_spy
        && (g.g_game.singledemo != 0 || g.g_game.deathmatch == 0)
    {
        loop {
            g.g_game.displayplayer += 1;
            if g.g_game.displayplayer == MAXPLAYERS {
                g.g_game.displayplayer = 0;
            }
            if !(g.g_game.playeringame[g.g_game.displayplayer as usize] == 0 && g.g_game.displayplayer != g.g_game.consoleplayer) {
                break;
            }
        }
        return true_0 as boolean;
    }
    if g.g_game.gameaction == ga_nothing as i32 as u32
        && g.g_game.singledemo == 0
        && (g.g_game.demoplayback != 0
            || g.g_game.gamestate
                == GS_DEMOSCREEN as i32 as u32)
    {
        if ev.type_0
            == ev_keydown as i32 as u32
            || ev.type_0
                == ev_mouse as i32 as u32
                && ev.data1 != 0
            || ev.type_0
                == ev_joystick as i32 as u32
                && ev.data1 != 0
        {
            M_StartControlPanel(g);
            return true_0 as boolean;
        }
        return false_0 as boolean;
    }
    if g.g_game.gamestate == GS_LEVEL as i32 as u32 {
        if HU_Responder(g, ev) != 0 {
            return true_0 as boolean;
        }
        if ST_Responder(g, ev) != 0 {
            return true_0 as boolean;
        }
        if AM_Responder(g, ev) != 0 {
            return true_0 as boolean;
        }
    }
    if g.g_game.gamestate == GS_FINALE as i32 as u32 {
        if F_Responder(g, ev) != 0 {
            return true_0 as boolean;
        }
    }
    if g.g_game.testcontrols != 0
        && ev.type_0
            == ev_mouse as i32 as u32
    {
        g.g_game.testcontrols_mousespeed = (ev.data2).wrapping_abs();
    }
    if ev.type_0
        == ev_keydown as i32 as u32
        && ev.data1 == g.m_controls.key_prevweapon
    {
        g.g_game.next_weapon = -1;
    } else if ev.type_0
        == ev_keydown as i32 as u32
        && ev.data1 == g.m_controls.key_nextweapon
    {
        g.g_game.next_weapon = 1;
    }
    match ev.type_0 {
        0 => {
            if ev.data1 == g.m_controls.key_pause {
                g.g_game.sendpause = true_0 as boolean;
            } else if ev.data1 < NUMKEYS {
                g.g_game.gamekeydown[ev.data1 as usize] = true_0 as boolean;
            }
            return true_0 as boolean;
        }
        1 => {
            if ev.data1 < NUMKEYS {
                g.g_game.gamekeydown[ev.data1 as usize] = false_0 as boolean;
            }
            return false_0 as boolean;
        }
        2 => {
            SetMouseButtons(g, ev.data1 as u32);
            g.g_game.mousex = ev.data2 * (g.m_menu.mouseSensitivity + 5)
                / 10;
            g.g_game.mousey = ev.data3 * (g.m_menu.mouseSensitivity + 5)
                / 10;
            return true_0 as boolean;
        }
        3 => {
            SetJoyButtons(g, ev.data1 as u32);
            g.g_game.joyxmove = ev.data2;
            g.g_game.joyymove = ev.data3;
            g.g_game.joystrafemove = ev.data4;
            return true_0 as boolean;
        }
        _ => {}
    }
    return false_0 as boolean;
}
pub fn G_Ticker(g: &mut GameState) {
    let mut i: i32 = 0;
    let mut buf: i32 = 0;
    i = 0;
    while i < MAXPLAYERS {
        if g.g_game.playeringame[i as usize] != 0
            && g.g_game.players[i as usize].playerstate
                == PST_REBORN as i32 as u32
        {
            G_DoReborn(g, i);
        }
        i += 1;
    }
    while g.g_game.gameaction
        != ga_nothing as i32 as u32
    {
        match g.g_game.gameaction {
            1 => {
                G_DoLoadLevel(g);
            }
            2 => {
                G_DoNewGame(g);
            }
            3 => {
                G_DoLoadGame(g);
            }
            4 => {
                G_DoSaveGame(g);
            }
            5 => {
                G_DoPlayDemo(g);
            }
            6 => {
                G_DoCompleted(g);
            }
            7 => {
                F_StartFinale(g);
            }
            8 => {
                G_DoWorldDone(g);
            }
            9 => {
                V_ScreenShot(g);
                g.g_game.players[g.g_game.consoleplayer as usize].message = Some("screen shot");
                g.g_game.gameaction = ga_nothing;
            }
            0 | _ => {}
        }
    }
    buf = g.d_loop.gametic / g.d_loop.ticdup % BACKUPTICS;
    i = 0;
    while i < MAXPLAYERS {
        if g.g_game.playeringame[i as usize] != 0 {
            g.g_game.players[i as usize].cmd = g.d_net.netcmds[i as usize];
            if g.g_game.demoplayback != 0 {
                G_ReadDemoTiccmd(g, i as usize);
            }
            if g.g_game.demorecording != 0 {
                G_WriteDemoTiccmd(g, i as usize);
            }
            if g.g_game.players[i as usize].cmd.forwardmove as i32 > TURBOTHRESHOLD {
                g.g_game.turbodetected[i as usize] = true_0 as boolean;
            }
            if g.d_loop.gametic & 31 == 0
                && (g.d_loop.gametic >> 5) % MAXPLAYERS == i
                && g.g_game.turbodetected[i as usize] != 0
            {
                let turbomessage = ::std::format!("{} is turbo!", g.hu_stuff.player_names[i as usize]);
                g.g_game.players[g.g_game.consoleplayer as usize].message = Some(crate::src::cstr::intern(&turbomessage));
                g.g_game.turbodetected[i as usize] = false_0 as boolean;
            }
            if g.g_game.netgame != 0 && g.g_game.netdemo == 0 && g.d_loop.gametic % g.d_loop.ticdup == 0 {
                if g.d_loop.gametic > BACKUPTICS
                    && g.g_game.consistancy[i as usize][buf as usize] as i32
                        != g.g_game.players[i as usize].cmd.consistancy as i32
                {
                    { let __a0 = &::std::format!("consistency failure ({} should be {})", g.g_game.players[i as usize].cmd.consistancy as i32, g.g_game.consistancy[i as usize][buf as usize] as i32); I_Error(g, __a0); };
                }
                if !!g.p_tick.alive(g.g_game.players[i as usize].mo) {
                    g.g_game.consistancy[i as usize][buf as usize] = g.p_tick.mobj(g.g_game.players[i as usize].mo).x as byte;
                } else {
                    g.g_game.consistancy[i as usize][buf as usize] = g.m_random.rndindex as byte;
                }
            }
        }
        i += 1;
    }
    i = 0;
    while i < MAXPLAYERS {
        if g.g_game.playeringame[i as usize] != 0 {
            if g.g_game.players[i as usize].cmd.buttons as i32
                & BT_SPECIAL as i32
                != 0
            {
                match g.g_game.players[i as usize].cmd.buttons as i32
                    & BT_SPECIALMASK as i32
                {
                    1 => {
                        g.g_game.paused ^= 1 as boolean;
                        if g.g_game.paused != 0 {
                            S_PauseSound(g);
                        } else {
                            S_ResumeSound(g);
                        }
                    }
                    2 => {
                        if g.g_game.savedescription.is_empty() {
                            g.g_game.savedescription = String::from("NET g");
                        }
                        g.g_game.savegameslot = (g.g_game.players[i as usize].cmd.buttons as i32
                            & BTS_SAVEMASK as i32)
                            >> BTS_SAVESHIFT as i32;
                        g.g_game.gameaction = ga_savegame;
                    }
                    _ => {}
                }
            }
        }
        i += 1;
    }
    if g.g_game.oldgamestate
        == GS_INTERMISSION as i32 as u32
        && g.g_game.gamestate
            != GS_INTERMISSION as i32 as u32
    {
        WI_End(g);
    }
    g.g_game.oldgamestate = g.g_game.gamestate;
    match g.g_game.gamestate {
        0 => {
            P_Ticker(g);
            ST_Ticker(g);
            AM_Ticker(g);
            HU_Ticker(g);
        }
        1 => {
            WI_Ticker(g);
        }
        2 => {
            F_Ticker(g);
        }
        3 => {
            D_PageTicker(g);
        }
        _ => {}
    };
}
pub fn G_PlayerFinishLevel(g: &mut GameState, player: i32) {
    let p = &mut g.g_game.players[player as usize];
    p.powers.fill(0);
    p.cards.fill(0);
    g.p_tick.mobj_mut(p.mo).flags &= !(MF_SHADOW as i32);
    p.extralight = 0;
    p.fixedcolormap = 0;
    p.damagecount = 0;
    p.bonuscount = 0;
}
pub fn G_PlayerReborn(g: &mut GameState, player: i32) {
    let old = g.g_game.players[player as usize];
    let mut maxammo = [0; 4];
    for i in 0..NUMAMMO as usize {
        maxammo[i] = g.p_inter.maxammo[i];
    }
    let p = &mut g.g_game.players[player as usize];
    *p = player_s::zeroed();
    p.frags = old.frags;
    p.killcount = old.killcount;
    p.itemcount = old.itemcount;
    p.secretcount = old.secretcount;
    p.attackdown = true_0;
    p.usedown = p.attackdown;
    p.playerstate = PST_LIVE;
    p.health = deh_initial_health;
    p.pendingweapon = wp_pistol;
    p.readyweapon = p.pendingweapon;
    p.weaponowned[wp_fist as usize] = true_0 as boolean;
    p.weaponowned[wp_pistol as usize] = true_0 as boolean;
    p.ammo[am_clip as usize] = deh_initial_bullets;
    p.maxammo = maxammo;
}
pub fn G_CheckSpot(g: &mut GameState, 
    playernum: i32,
    mthing: mapthing_t,
) -> boolean {
    let mut x: fixed_t = 0;
    let mut y: fixed_t = 0;
    let mut ss: SubsectorRef = SubsectorRef::NONE;
    let mut mo: MobjRef = MobjRef::NONE;
    let mut i: i32 = 0;
    if !g.p_tick.alive(g.g_game.players[playernum as usize].mo) {
        i = 0;
        while i < playernum {
            if g.p_tick.mobj(g.g_game.players[i as usize].mo).x == (mthing.x as i32) << FRACBITS
                && g.p_tick.mobj(g.g_game.players[i as usize].mo).y == (mthing.y as i32) << FRACBITS
            {
                return false_0 as boolean;
            }
            i += 1;
        }
        return true_0 as boolean;
    }
    x = ((mthing.x as i32) << FRACBITS) as fixed_t;
    y = ((mthing.y as i32) << FRACBITS) as fixed_t;
    let __mo = g.g_game.players[playernum as usize].mo;
    if P_CheckPosition(g, __mo, x, y) == 0 {
        return false_0 as boolean;
    }
    if g.g_game.bodyqueslot >= BODYQUESIZE {
        { let __a0 = g.g_game.bodyque[(g.g_game.bodyqueslot % BODYQUESIZE) as usize]; P_RemoveMobj(g, __a0); };
    }
    g.g_game.bodyque[(g.g_game.bodyqueslot % BODYQUESIZE) as usize] = g.g_game.players[playernum as usize].mo;
    g.g_game.bodyqueslot += 1;
    ss = R_PointInSubsector(g, x, y);
    let mut xa: fixed_t = 0;
    let mut ya: fixed_t = 0;
    let mut an: i32 = 0;
    an = (ANG45 >> ANGLETOFINESHIFT)
        * (mthing.angle as i32 / 45);
    match an {
        4096 => {
            xa = g.tables.finetangent[2048 as usize];
            ya = g.tables.finetangent[0 as usize];
        }
        5120 => {
            xa = g.tables.finetangent[3072 as usize];
            ya = g.tables.finetangent[1024 as usize];
        }
        6144 => {
            xa = g.tables.finesine[0 as usize];
            ya = g.tables.finetangent[2048 as usize];
        }
        7168 => {
            xa = g.tables.finesine[1024 as usize];
            ya = g.tables.finetangent[3072 as usize];
        }
        0 | 1024 | 2048 | 3072 => {
            xa = g.tables.finesine[2048 + (an) as usize];
            ya = g.tables.finesine[an as usize];
        }
        _ => {
            I_Error(g, &::std::format!("G_CheckSpot: unexpected angle {}\n", an));
        }
    }
    mo = P_SpawnMobj(g, 
        x + 20 as fixed_t * xa,
        y + 20 as fixed_t * ya,
        ss.get(&g.p_setup).sector.get(&g.p_setup).floorheight,
        MT_TFOG,
    );
    if g.g_game.players[g.g_game.consoleplayer as usize].viewz != 1 {
        S_StartSound(g, SoundOrigin::Mobj(mo),
            sfx_telept as i32,
        );
    }
    return true_0 as boolean;
}
pub fn G_DeathMatchSpawnPlayer(g: &mut GameState, playernum: i32) {
    let mut i: i32 = 0;
    let mut j: i32 = 0;
    let mut selections: i32 = 0;
    selections = g.p_setup.deathmatch_n as i32;
    if selections < 4 {
        I_Error(g, &::std::format!("Only {} deathmatch spots, 4 required", selections));
    }
    j = 0;
    while j < 20 {
        i = P_Random(g) % selections;
        let __ms = g.p_setup.deathmatchstarts[i as usize];
        if G_CheckSpot(g, playernum, __ms) != 0
        {
            g.p_setup.deathmatchstarts[i as usize].type_0 =
                (playernum + 1) as i16;
            { let __a0 = g.p_setup.deathmatchstarts[i as usize]; P_SpawnPlayer(g, __a0); };
            return;
        }
        j += 1;
    }
    P_SpawnPlayer(g, 
        g.p_setup.playerstarts[playernum as usize],
    );
}
pub fn G_DoReborn(g: &mut GameState, playernum: i32) {
    let mut i: i32 = 0;
    if g.g_game.netgame == 0 {
        g.g_game.gameaction = ga_loadlevel;
    } else {
        g.p_tick.mobj_mut(g.g_game.players[playernum as usize].mo).player = PlayerRef::NONE;
        if g.g_game.deathmatch != 0 {
            G_DeathMatchSpawnPlayer(g, playernum);
            return;
        }
        if G_CheckSpot(g, 
            playernum,
            g.p_setup.playerstarts[playernum as usize],
        ) != 0
        {
            P_SpawnPlayer(g, 
                g.p_setup.playerstarts[playernum as usize],
            );
            return;
        }
        i = 0;
        while i < MAXPLAYERS {
            if G_CheckSpot(g, 
                playernum,
                g.p_setup.playerstarts[i as usize],
            ) != 0
            {
                g.p_setup.playerstarts[i as usize].type_0 =
                    (playernum + 1) as i16;
                P_SpawnPlayer(g, 
                    g.p_setup.playerstarts[i as usize],
                );
                g.p_setup.playerstarts[i as usize].type_0 =
                    (i + 1) as i16;
                return;
            }
            i += 1;
        }
        P_SpawnPlayer(g, 
            g.p_setup.playerstarts[playernum as usize],
        );
    };
}
pub fn G_ScreenShot(g: &mut GameState) {
    g.g_game.gameaction = ga_screenshot;
}
pub fn G_ExitLevel(g: &mut GameState) {
    g.g_game.secretexit = false_0 as boolean;
    g.g_game.gameaction = ga_completed;
}
pub fn G_SecretExitLevel(g: &mut GameState) {
    if g.doomstat.gamemode == commercial as i32 as u32
        && W_CheckNumForName(g, "map31") < 0
    {
        g.g_game.secretexit = false_0 as boolean;
    } else {
        g.g_game.secretexit = true_0 as boolean;
    }
    g.g_game.gameaction = ga_completed;
}
pub fn G_DoCompleted(g: &mut GameState) {
    let mut i: i32 = 0;
    g.g_game.gameaction = ga_nothing;
    i = 0;
    while i < MAXPLAYERS {
        if g.g_game.playeringame[i as usize] != 0 {
            G_PlayerFinishLevel(g, i);
        }
        i += 1;
    }
    if g.am_map.automapactive != 0 {
        AM_Stop(g);
    }
    if g.doomstat.gamemode != commercial as i32 as u32 {
        if g.doomstat.gameversion
            == exe_chex as i32 as u32
        {
            if g.g_game.gamemap == 5 {
                g.g_game.gameaction = ga_victory;
                return;
            }
        } else {
            match g.g_game.gamemap {
                8 => {
                    g.g_game.gameaction = ga_victory;
                    return;
                }
                9 => {
                    i = 0;
                    while i < MAXPLAYERS {
                        g.g_game.players[i as usize].didsecret = true_0 as boolean;
                        i += 1;
                    }
                }
                _ => {}
            }
        }
    }
    if g.g_game.gamemap == 8
        && g.doomstat.gamemode
            != commercial as i32 as u32
    {
        g.g_game.gameaction = ga_victory;
        return;
    }
    if g.g_game.gamemap == 9
        && g.doomstat.gamemode
            != commercial as i32 as u32
    {
        i = 0;
        while i < MAXPLAYERS {
            g.g_game.players[i as usize].didsecret = true_0 as boolean;
            i += 1;
        }
    }
    g.g_game.wminfo.didsecret = g.g_game.players[g.g_game.consoleplayer as usize].didsecret;
    g.g_game.wminfo.epsd = g.g_game.gameepisode - 1;
    g.g_game.wminfo.last = g.g_game.gamemap - 1;
    if g.doomstat.gamemode == commercial as i32 as u32 {
        if g.g_game.secretexit != 0 {
            match g.g_game.gamemap {
                15 => {
                    g.g_game.wminfo.next = 30;
                }
                31 => {
                    g.g_game.wminfo.next = 31;
                }
                _ => {}
            }
        } else {
            match g.g_game.gamemap {
                31 | 32 => {
                    g.g_game.wminfo.next = 15;
                }
                _ => {
                    g.g_game.wminfo.next = g.g_game.gamemap;
                }
            }
        }
    } else if g.g_game.secretexit != 0 {
        g.g_game.wminfo.next = 8;
    } else if g.g_game.gamemap == 9 {
        match g.g_game.gameepisode {
            1 => {
                g.g_game.wminfo.next = 3;
            }
            2 => {
                g.g_game.wminfo.next = 5;
            }
            3 => {
                g.g_game.wminfo.next = 6;
            }
            4 => {
                g.g_game.wminfo.next = 2;
            }
            _ => {}
        }
    } else {
        g.g_game.wminfo.next = g.g_game.gamemap;
    }
    g.g_game.wminfo.maxkills = g.g_game.totalkills;
    g.g_game.wminfo.maxitems = g.g_game.totalitems;
    g.g_game.wminfo.maxsecret = g.g_game.totalsecret;
    g.g_game.wminfo.maxfrags = 0;
    if g.doomstat.gamemode == commercial as i32 as u32 {
        g.g_game.wminfo.partime = TICRATE * g.g_game.cpars[(g.g_game.gamemap - 1) as usize];
    } else if g.g_game.gameepisode < 4 {
        g.g_game.wminfo.partime = TICRATE * g.g_game.pars[g.g_game.gameepisode as usize][g.g_game.gamemap as usize];
    } else {
        g.g_game.wminfo.partime = TICRATE * g.g_game.cpars[g.g_game.gamemap as usize];
    }
    g.g_game.wminfo.pnum = g.g_game.consoleplayer;
    i = 0;
    while i < MAXPLAYERS {
        g.g_game.wminfo.plyr[i as usize].in_0 = g.g_game.playeringame[i as usize];
        g.g_game.wminfo.plyr[i as usize].skills = g.g_game.players[i as usize].killcount;
        g.g_game.wminfo.plyr[i as usize].sitems = g.g_game.players[i as usize].itemcount;
        g.g_game.wminfo.plyr[i as usize].ssecret = g.g_game.players[i as usize].secretcount;
        g.g_game.wminfo.plyr[i as usize].stime = g.p_tick.leveltime;
        g.g_game.wminfo.plyr[i as usize].frags = g.g_game.players[i as usize].frags;
        i += 1;
    }
    g.g_game.gamestate = GS_INTERMISSION;
    g.g_game.viewactive = false_0 as boolean;
    g.am_map.automapactive = false_0 as boolean;
    StatCopy(g);
    WI_Start(g);
}
pub fn G_WorldDone(g: &mut GameState) {
    g.g_game.gameaction = ga_worlddone;
    if g.g_game.secretexit != 0 {
        g.g_game.players[g.g_game.consoleplayer as usize].didsecret = true_0 as boolean;
    }
    if g.doomstat.gamemode == commercial as i32 as u32 {
        let current_block_3: u64;
        match g.g_game.gamemap {
            15 | 31 => {
                if g.g_game.secretexit == 0 {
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
                F_StartFinale(g);
            }
            _ => {}
        }
    }
}
pub fn G_DoWorldDone(g: &mut GameState) {
    g.g_game.gamestate = GS_LEVEL;
    g.g_game.gamemap = g.g_game.wminfo.next + 1;
    G_DoLoadLevel(g);
    g.g_game.gameaction = ga_nothing;
    g.g_game.viewactive = true_0 as boolean;
}
pub fn G_LoadGame(g: &mut GameState, name: &str) {
    g.g_game.savename = name.to_string();
    g.g_game.gameaction = ga_loadgame;
}
pub fn G_DoLoadGame(g: &mut GameState) {
    let mut savedleveltime: i32 = 0;
    g.g_game.gameaction = ga_nothing;
    g.p_saveg.save_stream = crate::src::p_saveg::SaveStream::open_read(::std::path::Path::new(&g.g_game.savename));
    if g.p_saveg.save_stream.is_none() {
        return;
    }
    g.p_saveg.savegame_error = false_0 as boolean;
    if P_ReadSaveGameHeader(g) == 0 {
        g.p_saveg.save_stream.take();
        return;
    }
    savedleveltime = g.p_tick.leveltime;
    { let __a0 = g.g_game.gameskill; let __a1 = g.g_game.gameepisode; let __a2 = g.g_game.gamemap; G_InitNew(g, __a0, __a1, __a2); };
    g.p_tick.leveltime = savedleveltime;
    P_UnArchivePlayers(g);
    P_UnArchiveWorld(g);
    P_UnArchiveThinkers(g);
    P_UnArchiveSpecials(g);
    if P_ReadSaveGameEOF(g) == 0 {
        I_Error(g, &::std::format!("Bad savegame"));
    }
    g.p_saveg.save_stream.take();
    if g.r_main.setsizeneeded != 0 {
        R_ExecuteSetViewSize(g);
    }
    R_FillBackScreen(g);
}
pub fn G_SaveGame(g: &mut GameState, slot: i32, description: &str) {
    g.g_game.savegameslot = slot;
    // vanilla copied into a 32 byte buffer
    g.g_game.savedescription = String::from_utf8_lossy(&description.as_bytes()[..description.len().min(31)]).into_owned();
    g.g_game.sendsave = true_0 as boolean;
}
pub fn G_DoSaveGame(g: &mut GameState) {
    let mut recovery_savegame_file: Option<String> = None;
    let temp_savegame_file = P_TempSaveGameFile(g);
    let savegame_file = P_SaveGameFile(g, g.g_game.savegameslot);
    g.p_saveg.save_stream = crate::src::p_saveg::SaveStream::open_write(::std::path::Path::new(&temp_savegame_file));
    if g.p_saveg.save_stream.is_none() {
        let recovery = M_TempFile("recovery.dsg");
        g.p_saveg.save_stream = crate::src::p_saveg::SaveStream::open_write(::std::path::Path::new(&recovery));
        if g.p_saveg.save_stream.is_none() {
            I_Error(g, &::std::format!("Failed to open either '{}' or '{}' to write savegame.", temp_savegame_file, recovery));
        }
        recovery_savegame_file = Some(recovery);
    }
    g.p_saveg.savegame_error = false_0 as boolean;
    { let d = g.g_game.savedescription.clone(); { P_WriteSaveGameHeader(g, &d); }; }
    P_ArchivePlayers(g);
    P_ArchiveWorld(g);
    P_ArchiveThinkers(g);
    P_ArchiveSpecials(g);
    P_WriteSaveGameEOF(g);
    if g.g_game.vanilla_savegame_limit != 0 && g.p_saveg.save_stream.as_ref().map_or(0, |s| s.tell()) as i64 > SAVEGAMESIZE as i64 {
        I_Error(g, &::std::format!("Savegame buffer overrun"));
    }
    if let Some(s) = g.p_saveg.save_stream.take() {
        s.close();
    }
    if let Some(recovery) = &recovery_savegame_file {
        I_Error(g, &::std::format!("Failed to open savegame file '{}' for writing.\nBut your game has been saved to '{}' for recovery.", temp_savegame_file, recovery));
    }
    let _ = ::std::fs::remove_file(&savegame_file);
    let _ = ::std::fs::rename(&temp_savegame_file, &savegame_file);
    g.g_game.gameaction = ga_nothing;
    g.g_game.savedescription.clear();
    g.g_game.players[g.g_game.consoleplayer as usize].message =
        Some("game saved.");
    R_FillBackScreen(g);
}
pub fn G_DeferedInitNew(g: &mut GameState, 
    skill: skill_t,
    episode: i32,
    map: i32,
) {
    g.g_game.d_skill = skill;
    g.g_game.d_episode = episode;
    g.g_game.d_map = map;
    g.g_game.gameaction = ga_newgame;
}
pub fn G_DoNewGame(g: &mut GameState) {
    g.g_game.demoplayback = false_0 as boolean;
    g.g_game.netdemo = false_0 as boolean;
    g.g_game.netgame = false_0 as boolean;
    g.g_game.deathmatch = false_0;
    g.g_game.playeringame[3 as usize] = 0 as boolean;
    g.g_game.playeringame[2 as usize] = g.g_game.playeringame[3 as usize];
    g.g_game.playeringame[1 as usize] = g.g_game.playeringame[2 as usize];
    g.d_main.respawnparm = false_0 as boolean;
    g.d_main.fastparm = false_0 as boolean;
    g.d_main.nomonsters = false_0 as boolean;
    g.g_game.consoleplayer = 0;
    { let __a0 = g.g_game.d_skill; let __a1 = g.g_game.d_episode; let __a2 = g.g_game.d_map; G_InitNew(g, __a0, __a1, __a2); };
    g.g_game.gameaction = ga_nothing;
}
pub fn G_InitNew(g: &mut GameState, 
    mut skill: skill_t,
    mut episode: i32,
    mut map: i32,
) {
    let skytexturename: &str;
    let mut i: i32 = 0;
    if g.g_game.paused != 0 {
        g.g_game.paused = false_0 as boolean;
        S_ResumeSound(g);
    }
    if skill > sk_nightmare {
        skill = sk_nightmare;
    }
    if g.doomstat.gameversion
        >= exe_ultimate as i32 as u32
    {
        if episode == 0 {
            episode = 4;
        }
    } else {
        if episode < 1 {
            episode = 1;
        }
        if episode > 3 {
            episode = 3;
        }
    }
    if episode > 1
        && g.doomstat.gamemode == shareware as i32 as u32
    {
        episode = 1;
    }
    if map < 1 {
        map = 1;
    }
    if map > 9
        && g.doomstat.gamemode
            != commercial as i32 as u32
    {
        map = 9;
    }
    M_ClearRandom(g);
    if skill == sk_nightmare || g.d_main.respawnparm != 0 {
        g.g_game.respawnmonsters = true_0 as boolean;
    } else {
        g.g_game.respawnmonsters = false_0 as boolean;
    }
    if g.d_main.fastparm != 0
        || skill == sk_nightmare
            && g.g_game.gameskill != sk_nightmare
    {
        i = S_SARG_RUN1 as i32;
        while i <= S_SARG_PAIN2 as i32 {
            g.info.states[i as usize].tics >>= 1;
            i += 1;
        }
        g.info.mobjinfo[MT_BRUISERSHOT as i32 as usize].speed =
            20 * FRACUNIT;
        g.info.mobjinfo[MT_HEADSHOT as i32 as usize].speed =
            20 * FRACUNIT;
        g.info.mobjinfo[MT_TROOPSHOT as i32 as usize].speed =
            20 * FRACUNIT;
    } else if skill != sk_nightmare
        && g.g_game.gameskill == sk_nightmare
    {
        i = S_SARG_RUN1 as i32;
        while i <= S_SARG_PAIN2 as i32 {
            g.info.states[i as usize].tics <<= 1;
            i += 1;
        }
        g.info.mobjinfo[MT_BRUISERSHOT as i32 as usize].speed =
            15 * FRACUNIT;
        g.info.mobjinfo[MT_HEADSHOT as i32 as usize].speed =
            10 * FRACUNIT;
        g.info.mobjinfo[MT_TROOPSHOT as i32 as usize].speed =
            10 * FRACUNIT;
    }
    i = 0;
    while i < MAXPLAYERS {
        g.g_game.players[i as usize].playerstate = PST_REBORN;
        i += 1;
    }
    g.g_game.usergame = true_0 as boolean;
    g.g_game.paused = false_0 as boolean;
    g.g_game.demoplayback = false_0 as boolean;
    g.am_map.automapactive = false_0 as boolean;
    g.g_game.viewactive = true_0 as boolean;
    g.g_game.gameepisode = episode;
    g.g_game.gamemap = map;
    g.g_game.gameskill = skill;
    g.g_game.viewactive = true_0 as boolean;
    if g.doomstat.gamemode == commercial as i32 as u32 {
        if g.g_game.gamemap < 12 {
            skytexturename = "SKY1";
        } else if g.g_game.gamemap < 21 {
            skytexturename = "SKY2";
        } else {
            skytexturename = "SKY3";
        }
    } else {
        match g.g_game.gameepisode {
            2 => {
                skytexturename = "SKY2";
            }
            3 => {
                skytexturename = "SKY3";
            }
            4 => {
                skytexturename = "SKY4";
            }
            1 | _ => {
                skytexturename = "SKY1";
            }
        }
    }
    g.r_sky.skytexture = R_TextureNumForName(g, skytexturename);
    G_DoLoadLevel(g);
}
pub fn G_ReadDemoTiccmd(g: &mut GameState, pnum: usize) {
    let mut cmd = g.g_game.players[pnum].cmd;
    let cmd = &mut cmd;
    if g.g_game.demobuffer[g.g_game.demo_p] as i32 == DEMOMARKER {
        G_CheckDemoStatus(g);
        return;
    }
    let fresh18 = g.g_game.demo_p; g.g_game.demo_p += 1;
    cmd.forwardmove = g.g_game.demobuffer[fresh18] as i8;
    let fresh19 = g.g_game.demo_p; g.g_game.demo_p += 1;
    cmd.sidemove = g.g_game.demobuffer[fresh19] as i8;
    if g.g_game.longtics != 0 {
        let fresh20 = g.g_game.demo_p; g.g_game.demo_p += 1;
        cmd.angleturn = g.g_game.demobuffer[fresh20] as i16;
        let fresh21 = g.g_game.demo_p; g.g_game.demo_p += 1;
        cmd.angleturn = (cmd.angleturn as i32
            | (g.g_game.demobuffer[fresh21] as i32) << 8)
            as i16;
    } else {
        let fresh22 = g.g_game.demo_p; g.g_game.demo_p += 1;
        cmd.angleturn = ((g.g_game.demobuffer[fresh22] as i32)
            << 8) as i16;
    }
    let fresh23 = g.g_game.demo_p; g.g_game.demo_p += 1;
    cmd.buttons = g.g_game.demobuffer[fresh23] as byte;
    g.g_game.players[pnum].cmd = *cmd;
}
fn IncreaseDemoBuffer(g: &mut GameState) {
    let new_length = g.g_game.demoend * 2;
    g.g_game.demobuffer.resize(new_length, 0);
    g.g_game.demoend = new_length;
}
pub fn G_WriteDemoTiccmd(g: &mut GameState, pnum: usize) {
    let cmd = g.g_game.players[pnum].cmd;
    let demo_start: usize;
    if g.g_game.gamekeydown[g.m_controls.key_demo_quit as usize] != 0 {
        G_CheckDemoStatus(g);
    }
    demo_start = g.g_game.demo_p;
    let fresh12 = g.g_game.demo_p; g.g_game.demo_p += 1;
    g.g_game.demobuffer[fresh12] = cmd.forwardmove as byte;
    let fresh13 = g.g_game.demo_p; g.g_game.demo_p += 1;
    g.g_game.demobuffer[fresh13] = cmd.sidemove as byte;
    if g.g_game.longtics != 0 {
        let fresh14 = g.g_game.demo_p; g.g_game.demo_p += 1;
        g.g_game.demobuffer[fresh14] = (cmd.angleturn as i32 & 0xff_i32) as byte;
        let fresh15 = g.g_game.demo_p; g.g_game.demo_p += 1;
        g.g_game.demobuffer[fresh15] = (cmd.angleturn as i32 >> 8
            & 0xff_i32) as byte;
    } else {
        let fresh16 = g.g_game.demo_p; g.g_game.demo_p += 1;
        g.g_game.demobuffer[fresh16] = (cmd.angleturn as i32 >> 8) as byte;
    }
    let fresh17 = g.g_game.demo_p; g.g_game.demo_p += 1;
    g.g_game.demobuffer[fresh17] = cmd.buttons;
    g.g_game.demo_p = demo_start;
    if g.g_game.demo_p + 16 > g.g_game.demoend {
        if g.g_game.vanilla_demo_limit != 0 {
            G_CheckDemoStatus(g);
            return;
        } else {
            IncreaseDemoBuffer(g);
        }
    }
    G_ReadDemoTiccmd(g, pnum);
}
pub fn G_RecordDemo(g: &mut GameState, name: &str) {
    let mut i: i32 = 0;
    let mut maxsize: i32 = 0;
    g.g_game.usergame = false_0 as boolean;
    g.g_game.demoname = ::std::format!("{}.lmp", name);
    maxsize = 0x20000_i32;
    i = M_CheckParmWithArgs(g, "-maxdemo", 1);
    if i != 0 {
        maxsize = crate::src::cstr::atoi_str(&g.m_argv.args[(i + 1) as usize])
            * 1024;
    }
    g.g_game.demobuffer = vec![0u8; maxsize as usize];
    g.g_game.demoend = maxsize as usize;
    g.g_game.demorecording = true_0 as boolean;
}
pub fn G_VanillaVersionCode(g: &mut GameState) -> i32 {
    match g.doomstat.gameversion {
        0 => {
            I_Error(g, &::std::format!("Doom 1.2 does not have a version code!"));
        }
        1 => {}
        2 => return 107,
        3 => return 108,
        4 | _ => return 109,
    }
    return 106;
}
pub fn G_BeginRecording(g: &mut GameState) {
    let mut i: i32 = 0;
    g.g_game.longtics = (M_CheckParm(g, "-longtics") != 0) as i32 as boolean;
    g.g_game.lowres_turn = (g.g_game.longtics == 0) as i32 as boolean;
    g.g_game.demo_p = 0;
    if g.g_game.longtics != 0 {
        let fresh0 = g.g_game.demo_p; g.g_game.demo_p += 1;
        g.g_game.demobuffer[fresh0] = DOOM_191_VERSION as byte;
    } else {
        let fresh1 = g.g_game.demo_p; g.g_game.demo_p += 1;
        g.g_game.demobuffer[fresh1] = G_VanillaVersionCode(g) as byte;
    }
    let fresh2 = g.g_game.demo_p; g.g_game.demo_p += 1;
    g.g_game.demobuffer[fresh2] = g.g_game.gameskill as byte;
    let fresh3 = g.g_game.demo_p; g.g_game.demo_p += 1;
    g.g_game.demobuffer[fresh3] = g.g_game.gameepisode as byte;
    let fresh4 = g.g_game.demo_p; g.g_game.demo_p += 1;
    g.g_game.demobuffer[fresh4] = g.g_game.gamemap as byte;
    let fresh5 = g.g_game.demo_p; g.g_game.demo_p += 1;
    g.g_game.demobuffer[fresh5] = g.g_game.deathmatch as byte;
    let fresh6 = g.g_game.demo_p; g.g_game.demo_p += 1;
    g.g_game.demobuffer[fresh6] = g.d_main.respawnparm as byte;
    let fresh7 = g.g_game.demo_p; g.g_game.demo_p += 1;
    g.g_game.demobuffer[fresh7] = g.d_main.fastparm as byte;
    let fresh8 = g.g_game.demo_p; g.g_game.demo_p += 1;
    g.g_game.demobuffer[fresh8] = g.d_main.nomonsters as byte;
    let fresh9 = g.g_game.demo_p; g.g_game.demo_p += 1;
    g.g_game.demobuffer[fresh9] = g.g_game.consoleplayer as byte;
    i = 0;
    while i < MAXPLAYERS {
        let fresh10 = g.g_game.demo_p; g.g_game.demo_p += 1;
        g.g_game.demobuffer[fresh10] = g.g_game.playeringame[i as usize] as byte;
        i += 1;
    }
}
pub fn G_DeferedPlayDemo(g: &mut GameState, name: &str) {
    g.g_game.defdemoname = name.to_string();
    g.g_game.gameaction = ga_playdemo;
}
fn DemoVersionDescription(version: i32) -> String {
    match version {
        104 => String::from("v1.4"),
        105 => String::from("v1.5"),
        106 => String::from("v1.6/v1.666"),
        107 => String::from("v1.7/v1.7a"),
        108 => String::from("v1.8"),
        109 => String::from("v1.9"),
        _ => {
            if version >= 0 && version <= 4 {
                String::from("v1.0/v1.1/v1.2")
            } else {
                ::std::format!("{}.{} (unknown)", version / 100, version % 100)
            }
        }
    }
}
pub fn G_DoPlayDemo(g: &mut GameState) {
    let mut skill: skill_t = sk_baby;
    let mut i: i32 = 0;
    let mut episode: i32 = 0;
    let mut map: i32 = 0;
    let mut demoversion: i32 = 0;
    g.g_game.gameaction = ga_nothing;
    let defdemo = g.g_game.defdemoname.clone();
    let mut lump = W_LumpVecName(g, &defdemo);
    // a demo without end marker would read past the lump in vanilla; stop at an appended marker instead
    lump.push(DEMOMARKER as byte);
    g.g_game.demobuffer = lump;
    g.g_game.demo_p = 0;
    let fresh24 = g.g_game.demo_p; g.g_game.demo_p += 1;
    demoversion = g.g_game.demobuffer[fresh24] as i32;
    if demoversion == G_VanillaVersionCode(g) {
        g.g_game.longtics = false_0 as boolean;
    } else if demoversion == DOOM_191_VERSION {
        g.g_game.longtics = true_0 as boolean;
    } else {
        ::std::print!(
            "Demo is from a different game version!\n(read {}, should be {})\n\n*** You may need to upgrade your version of Doom to v1.9. ***\n    See: https://www.doomworld.com/classicdoom/info/patches.php\n    This appears to be {}.",
            demoversion,
            G_VanillaVersionCode(g),
            DemoVersionDescription(demoversion)
        );
    }
    let fresh25 = g.g_game.demo_p; g.g_game.demo_p += 1;
    skill = g.g_game.demobuffer[fresh25] as skill_t;
    let fresh26 = g.g_game.demo_p; g.g_game.demo_p += 1;
    episode = g.g_game.demobuffer[fresh26] as i32;
    let fresh27 = g.g_game.demo_p; g.g_game.demo_p += 1;
    map = g.g_game.demobuffer[fresh27] as i32;
    let fresh28 = g.g_game.demo_p; g.g_game.demo_p += 1;
    g.g_game.deathmatch = g.g_game.demobuffer[fresh28] as i32;
    let fresh29 = g.g_game.demo_p; g.g_game.demo_p += 1;
    g.d_main.respawnparm = g.g_game.demobuffer[fresh29] as boolean;
    let fresh30 = g.g_game.demo_p; g.g_game.demo_p += 1;
    g.d_main.fastparm = g.g_game.demobuffer[fresh30] as boolean;
    let fresh31 = g.g_game.demo_p; g.g_game.demo_p += 1;
    g.d_main.nomonsters = g.g_game.demobuffer[fresh31] as boolean;
    let fresh32 = g.g_game.demo_p; g.g_game.demo_p += 1;
    g.g_game.consoleplayer = g.g_game.demobuffer[fresh32] as i32;
    i = 0;
    while i < MAXPLAYERS {
        let fresh33 = g.g_game.demo_p; g.g_game.demo_p += 1;
        g.g_game.playeringame[i as usize] = g.g_game.demobuffer[fresh33] as boolean;
        i += 1;
    }
    if g.g_game.playeringame[1 as usize] != 0
        || M_CheckParm(g, "-solo-net") > 0
        || M_CheckParm(g, "-netdemo") > 0
    {
        g.g_game.netgame = true_0 as boolean;
        g.g_game.netdemo = true_0 as boolean;
    }
    g.g_game.precache = false_0 as boolean;
    G_InitNew(g, skill, episode, map);
    g.g_game.precache = true_0 as boolean;
    g.g_game.starttime = I_GetTime(g);
    g.g_game.usergame = false_0 as boolean;
    g.g_game.demoplayback = true_0 as boolean;
}
pub fn G_TimeDemo(g: &mut GameState, name: &str) {
    g.g_game.nodrawers = M_CheckParm(g, "-nodraw") as boolean;
    g.g_game.timingdemo = true_0 as boolean;
    g.d_loop.singletics = true_0 as boolean;
    g.g_game.defdemoname = name.to_string();
    g.g_game.gameaction = ga_playdemo;
}
pub fn G_CheckDemoStatus(g: &mut GameState) -> boolean {
    let mut endtime: i32 = 0;
    if g.g_game.timingdemo != 0 {
        let mut fps: f32 = 0.;
        let mut realtics: i32 = 0;
        endtime = I_GetTime(g);
        realtics = endtime - g.g_game.starttime;
        fps = g.d_loop.gametic as f32 * TICRATE as f32
            / realtics as f32;
        g.g_game.timingdemo = false_0 as boolean;
        g.g_game.demoplayback = false_0 as boolean;
        { let __a0 = &::std::format!("timed {} gametics in {} realtics ({:.6} fps)", g.d_loop.gametic, realtics, fps as f64); I_Error(g, __a0); };
    }
    if g.g_game.demoplayback != 0 {
        { let __a0 = &g.g_game.defdemoname.clone(); W_ReleaseLumpName(g, __a0); };
        g.g_game.demoplayback = false_0 as boolean;
        g.g_game.netdemo = false_0 as boolean;
        g.g_game.netgame = false_0 as boolean;
        g.g_game.deathmatch = false_0;
        g.g_game.playeringame[3 as usize] = 0 as boolean;
        g.g_game.playeringame[2 as usize] =
            g.g_game.playeringame[3 as usize];
        g.g_game.playeringame[1 as usize] =
            g.g_game.playeringame[2 as usize];
        g.d_main.respawnparm = false_0 as boolean;
        g.d_main.fastparm = false_0 as boolean;
        g.d_main.nomonsters = false_0 as boolean;
        g.g_game.consoleplayer = 0;
        if g.g_game.singledemo != 0 {
            I_Quit(g);
        } else {
            D_AdvanceDemo(g);
        }
        return true_0 as boolean;
    }
    if g.g_game.demorecording != 0 {
        let fresh11 = g.g_game.demo_p; g.g_game.demo_p += 1;
        g.g_game.demobuffer[fresh11] = DEMOMARKER as byte;
        M_WriteFile(&g.g_game.demoname, &g.g_game.demobuffer[..g.g_game.demo_p]);
        g.g_game.demobuffer = Vec::new();
        g.g_game.demorecording = false_0 as boolean;
        { let __a0 = &::std::format!("Demo {} recorded", g.g_game.demoname); I_Error(g, __a0); };
    }
    return false_0 as boolean;
}

pub struct GGameState {
    pub carry: i16,
    pub oldgamestate: gamestate_t,
    pub gameaction: gameaction_t,
    pub gamestate: gamestate_t,
    pub gameskill: skill_t,
    pub respawnmonsters: boolean,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub paused: boolean,
    pub sendpause: boolean,
    pub sendsave: boolean,
    pub usergame: boolean,
    pub timingdemo: boolean,
    pub nodrawers: boolean,
    pub starttime: i32,
    pub viewactive: boolean,
    pub netgame: boolean,
    pub playeringame: [boolean; 4],
    pub players: [player_t; 4],
    pub turbodetected: [boolean; 4],
    pub displayplayer: i32,
    pub levelstarttic: i32,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub demoname: String,
    pub demorecording: boolean,
    pub longtics: boolean,
    pub demoplayback: boolean,
    pub netdemo: boolean,
    pub demobuffer: Vec<u8>,
    pub demo_p: usize,
    pub demoend: usize,
    pub singledemo: boolean,
    pub precache: boolean,
    pub testcontrols: boolean,
    pub testcontrols_mousespeed: i32,
    pub wminfo: wbstartstruct_t,
    pub next_weapon: i32,
    pub weapon_order_table: [C2RustUnnamed_8f3a1846; 9],
    pub gamekeydown: [boolean; 256],
    pub turnheld: i32,
    pub mousearray: [boolean; 9],
    pub mousex: i32,
    pub mousey: i32,
    pub dclicktime: i32,
    pub dclickstate: boolean,
    pub dclicks: i32,
    pub dclicktime2: i32,
    pub dclickstate2: boolean,
    pub dclicks2: i32,
    pub joyxmove: i32,
    pub joyymove: i32,
    pub joystrafemove: i32,
    pub joyarray: [boolean; 21],
    pub savegameslot: i32,
    pub savedescription: String,
    pub bodyque: [MobjRef; 32],
    pub bodyqueslot: i32,
    pub vanilla_savegame_limit: i32,
    pub vanilla_demo_limit: i32,
    pub pars: [[i32; 10]; 4],
    pub cpars: [i32; 32],
    pub secretexit: boolean,
    pub savename: String,
    pub d_skill: skill_t,
    pub d_episode: i32,
    pub d_map: i32,
    pub defdemoname: String,
    pub timelimit: i32,
    pub deathmatch: i32,
    pub consoleplayer: i32,
    pub lowres_turn: boolean,
    pub consistancy: [[byte; 128]; 4],
    pub forwardmove: [fixed_t; 2],
    pub sidemove: [fixed_t; 2],
    pub angleturn: [fixed_t; 3],
}
impl GGameState {
    pub const fn new() -> Self {
        Self {
            carry: 0_i16,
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
            players: [player_s::zeroed(); 4],
            turbodetected: [0; 4],
            displayplayer: 0,
            levelstarttic: 0,
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            demoname: String::new(),
            demorecording: 0,
            longtics: 0,
            demoplayback: 0,
            netdemo: 0,
            demobuffer: Vec::new(),
            demo_p: 0,
            demoend: 0,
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
            next_weapon: 0,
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
            savegameslot: 0,
            savedescription: String::new(),
            bodyque: [MobjRef::NONE; 32],
            bodyqueslot: 0,
            vanilla_savegame_limit: 1,
            vanilla_demo_limit: 1,
            pars: [
    [0; 10],
    [
        0,
        30,
        75,
        120,
        90,
        165,
        180,
        180,
        30,
        165,
    ],
    [
        0,
        90,
        90,
        90,
        120,
        90,
        360,
        240,
        30,
        170,
    ],
    [
        0,
        90,
        45,
        90,
        150,
        90,
        90,
        165,
        30,
        135,
    ],
],
            cpars: [
    30,
    90,
    120,
    120,
    90,
    150,
    120,
    120,
    270,
    90,
    210,
    150,
    150,
    150,
    210,
    150,
    420,
    150,
    210,
    150,
    240,
    150,
    180,
    150,
    150,
    300,
    330,
    420,
    300,
    180,
    120,
    30,
],
            secretexit: 0,
            savename: String::new(),
            d_skill: sk_baby,
            d_episode: 0,
            d_map: 0,
            defdemoname: String::new(),
            timelimit: 0,
            deathmatch: 0,
            consoleplayer: 0,
            lowres_turn: 0,
            consistancy: [[0; 128]; 4],
            forwardmove: [0x19_i32, 0x32_i32],
            sidemove: [0x18_i32, 0x28_i32],
            angleturn: [
    640,
    1280,
    320,
],
        }
    }
}

crate::arr_ref!(PlayerRef, player_t, GGameState, players);
impl PlayerRef {
    pub fn get(self, s: &GGameState) -> &player_t { &s.players[self.index() as usize] }
    pub fn get_mut(self, s: &mut GGameState) -> &mut player_t { &mut s.players[self.index() as usize] }
}
