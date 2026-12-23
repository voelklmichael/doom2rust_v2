//! Status bar: face, cheats and per-frame updates (C: st_stuff.c).
use crate::g_game::G_DeferedInitNew;
use crate::i_video::I_SetPaletteBytes;
use crate::m_cheat::{cht_CheckCheat, cht_GetParam};
use crate::prelude::*;
use crate::sim::AsSim;
use crate::types::*;
use crate::w_wad::{PatchH, W_Patch};

use crate::game::GameState;
use crate::m_random::M_Random;
use crate::p_inter::P_GivePower;
use crate::r_main::R_PointToAngle2;
use crate::s_sound::S_ChangeMusic;
use crate::st_lib::{
    st_binicon_t, st_multicon_t, st_number_t, st_percent_t, STlib_init, STlib_initBinIcon,
    STlib_initMultIcon, STlib_initNum, STlib_initPercent, STlib_updateBinIcon,
    STlib_updateMultIcon, STlib_updateNum, STlib_updatePercent, StFont, StOn, StVal,
};
use crate::v_video::{Screen, V_CopyRect, V_DrawPatch, V_RestoreBuffer, V_UseScreen};
use crate::w_wad::{W_GetNumForName, W_LumpVec};
pub const AM_MSGENTERED: i32 = 1634559232;
pub const AM_MSGEXITED: i32 = 1634564096;
pub fn ST_refreshBackground(g: &mut GameState) {
    if g.ui.status_bar.st_statusbaron {
        V_UseScreen(g, Screen::StBacking);
        {
            let __a2 = g.ui.status_bar.sbar;
            V_DrawPatch(g, ST_X, 0, __a2);
        };
        if g.rules.netgame {
            {
                let __a2 = g.ui.status_bar.faceback;
                V_DrawPatch(g, ST_FX, 0, __a2);
            };
        }
        V_RestoreBuffer(g);
        V_CopyRect(
            g,
            ST_X,
            0,
            Screen::StBacking,
            (ST_WIDTH, ST_HEIGHT),
            ST_X,
            ST_Y,
        );
    }
}
pub fn ST_Responder(g: &mut GameState, ev: &event_t) -> bool {
    let _i: i32;
    if ev.type_0 == ev_keyup && ev.data1 as u32 & 0xffff0000_u32 == AM_MSGHEADER as u32 {
        match ev.data1 {
            AM_MSGENTERED => {
                g.ui.status_bar.st_gamestate = AutomapState;
                g.ui.status_bar.st_firsttime = true;
            }
            AM_MSGEXITED => {
                g.ui.status_bar.st_gamestate = FirstPersonState;
            }
            _ => {}
        }
    } else if ev.type_0 == ev_keydown {
        if !g.rules.netgame && g.rules.gameskill != sk_nightmare {
            if cht_CheckCheat(&mut g.ui.status_bar.cheat_god, ev.data2 as i8) {
                g.world.roster.players[g.ui.status_bar.plyr].cheats ^= CF_GODMODE;
                if g.world.roster.players[g.ui.status_bar.plyr].cheats & CF_GODMODE != 0 {
                    if !g.world.roster.players[g.ui.status_bar.plyr]
                        .mo
                        .ptr(&g.world.thinkers)
                        .is_null()
                    {
                        g.world
                            .thinkers
                            .mobj_mut(g.world.roster.players[g.ui.status_bar.plyr].mo)
                            .health = 100;
                    }
                    g.world.roster.players[g.ui.status_bar.plyr].health = deh_god_mode_health;
                    g.world.roster.players[g.ui.status_bar.plyr].message =
                        Some("Degreelessness Mode On");
                } else {
                    g.world.roster.players[g.ui.status_bar.plyr].message =
                        Some("Degreelessness Mode Off");
                }
            } else if cht_CheckCheat(&mut g.ui.status_bar.cheat_ammonokey, ev.data2 as i8) {
                g.world.roster.players[g.ui.status_bar.plyr].armorpoints = deh_idfa_armor;
                g.world.roster.players[g.ui.status_bar.plyr].armortype = deh_idfa_armor_class;
                for i in 0..WEAPON_COUNT {
                    g.world.roster.players[g.ui.status_bar.plyr].weaponowned[i] = true;
                }
                for i in 0..AMMO_COUNT {
                    g.world.roster.players[g.ui.status_bar.plyr].ammo[i] =
                        g.world.roster.players[g.ui.status_bar.plyr].maxammo[i];
                }
                g.world.roster.players[g.ui.status_bar.plyr].message = Some("Ammo (no keys) Added");
            } else if cht_CheckCheat(&mut g.ui.status_bar.cheat_ammo, ev.data2 as i8) {
                g.world.roster.players[g.ui.status_bar.plyr].armorpoints = deh_idkfa_armor;
                g.world.roster.players[g.ui.status_bar.plyr].armortype = deh_idkfa_armor_class;
                for i in 0..WEAPON_COUNT {
                    g.world.roster.players[g.ui.status_bar.plyr].weaponowned[i] = true;
                }
                for i in 0..AMMO_COUNT {
                    g.world.roster.players[g.ui.status_bar.plyr].ammo[i] =
                        g.world.roster.players[g.ui.status_bar.plyr].maxammo[i];
                }
                for i in 0..CARD_COUNT {
                    g.world.roster.players[g.ui.status_bar.plyr].cards[i] = true;
                }
                g.world.roster.players[g.ui.status_bar.plyr].message =
                    Some("Very Happy Ammo Added");
            } else if cht_CheckCheat(&mut g.ui.status_bar.cheat_mus, ev.data2 as i8) {
                let mut buf: [u8; 3] = [0; 3];
                let musnum: i32;
                g.world.roster.players[g.ui.status_bar.plyr].message = Some("Music Change");
                cht_GetParam(&g.ui.status_bar.cheat_mus, &mut buf);
                if g.doomstat.gamemode == commercial || g.doomstat.gameversion < exe_ultimate {
                    musnum =
                        mus_runnin + (buf[0_usize] as i32 - '0' as i32) * 10 + buf[1_usize] as i32
                            - '0' as i32
                            - 1;
                    if (buf[0_usize] as i32 - '0' as i32) * 10 + buf[1_usize] as i32 - '0' as i32
                        > 35
                    {
                        g.world.roster.players[g.ui.status_bar.plyr].message =
                            Some("IMPOSSIBLE SELECTION");
                    } else {
                        S_ChangeMusic(g, musnum, true);
                    }
                } else {
                    musnum = mus_e1m1
                        + (buf[0_usize] as i32 - '1' as i32) * 9
                        + (buf[1_usize] as i32 - '1' as i32);
                    if (buf[0_usize] as i32 - '1' as i32) * 9 + buf[1_usize] as i32 - '1' as i32
                        > 31
                    {
                        g.world.roster.players[g.ui.status_bar.plyr].message =
                            Some("IMPOSSIBLE SELECTION");
                    } else {
                        S_ChangeMusic(g, musnum, true);
                    }
                }
            } else if (if g.doomstat.gamemission == pack_chex {
                doom
            } else if g.doomstat.gamemission == pack_hacx {
                doom2
            } else {
                g.doomstat.gamemission
            }) == doom
                && cht_CheckCheat(&mut g.ui.status_bar.cheat_noclip, ev.data2 as i8)
                || (if g.doomstat.gamemission == pack_chex {
                    doom
                } else if g.doomstat.gamemission == pack_hacx {
                    doom2
                } else {
                    g.doomstat.gamemission
                }) != doom
                    && cht_CheckCheat(&mut g.ui.status_bar.cheat_commercial_noclip, ev.data2 as i8)
            {
                g.world.roster.players[g.ui.status_bar.plyr].cheats ^= CF_NOCLIP;
                if g.world.roster.players[g.ui.status_bar.plyr].cheats & CF_NOCLIP != 0 {
                    g.world.roster.players[g.ui.status_bar.plyr].message =
                        Some("No Clipping Mode ON");
                } else {
                    g.world.roster.players[g.ui.status_bar.plyr].message =
                        Some("No Clipping Mode OFF");
                }
            }
            const POWERS: [powertype_t; 6] = [
                pw_invulnerability,
                pw_strength,
                pw_invisibility,
                pw_ironfeet,
                pw_allmap,
                pw_infrared,
            ];
            for (i, &power) in POWERS.iter().enumerate() {
                if cht_CheckCheat(&mut g.ui.status_bar.cheat_powerup[i], ev.data2 as i8) {
                    if g.world.roster.players[g.ui.status_bar.plyr].powers[power] == 0 {
                        let player = PlayerRef::from_index(g.ui.status_bar.plyr as i64);
                        P_GivePower(&mut g.sim(), player, power);
                    } else if power != pw_strength {
                        g.world.roster.players[g.ui.status_bar.plyr].powers[power] = 1;
                    } else {
                        g.world.roster.players[g.ui.status_bar.plyr].powers[power] = 0;
                    }
                    g.world.roster.players[g.ui.status_bar.plyr].message = Some("Power-up Toggled");
                }
            }
            if cht_CheckCheat(&mut g.ui.status_bar.cheat_powerup[6_usize], ev.data2 as i8) {
                g.world.roster.players[g.ui.status_bar.plyr].message =
                    Some("inVuln, Str, Inviso, Rad, Allmap, or Lite-amp");
            } else if cht_CheckCheat(&mut g.ui.status_bar.cheat_choppers, ev.data2 as i8) {
                g.world.roster.players[g.ui.status_bar.plyr].weaponowned[wp_chainsaw] = true;
                g.world.roster.players[g.ui.status_bar.plyr].powers[pw_invulnerability] = 1;
                g.world.roster.players[g.ui.status_bar.plyr].message =
                    Some("... doesn't suck - GM");
            } else if cht_CheckCheat(&mut g.ui.status_bar.cheat_mypos, ev.data2 as i8) {
                let buf_0 = ::alloc::format!(
                    "ang=0x{:x};x,y=(0x{:x},0x{:x})",
                    g.world
                        .thinkers
                        .mobj(g.world.roster.players[g.rules.consoleplayer].mo)
                        .angle
                        .0,
                    g.world
                        .thinkers
                        .mobj(g.world.roster.players[g.rules.consoleplayer].mo)
                        .x,
                    g.world
                        .thinkers
                        .mobj(g.world.roster.players[g.rules.consoleplayer].mo)
                        .y
                );
                g.world.roster.players[g.ui.status_bar.plyr].message =
                    Some(crate::cstr::intern(g, &buf_0));
            }
        }
        if !g.rules.netgame && cht_CheckCheat(&mut g.ui.status_bar.cheat_clev, ev.data2 as i8) {
            let mut buf_1: [u8; 3] = [0; 3];
            let mut epsd: i32;
            let map: i32;
            cht_GetParam(&g.ui.status_bar.cheat_clev, &mut buf_1);
            if g.doomstat.gamemode == commercial {
                epsd = 1;
                map =
                    (buf_1[0_usize] as i32 - '0' as i32) * 10 + buf_1[1_usize] as i32 - '0' as i32;
            } else {
                epsd = buf_1[0_usize] as i32 - '0' as i32;
                map = buf_1[1_usize] as i32 - '0' as i32;
            }
            if g.doomstat.gameversion == exe_chex {
                epsd = 1;
            }
            if epsd < 1 {
                return false;
            }
            if map < 1 {
                return false;
            }
            if g.doomstat.gamemode == retail && (epsd > 4 || map > 9) {
                return false;
            }
            if g.doomstat.gamemode == registered && (epsd > 3 || map > 9) {
                return false;
            }
            if g.doomstat.gamemode == shareware && (epsd > 1 || map > 9) {
                return false;
            }
            if g.doomstat.gamemode == commercial && (epsd > 1 || map > 40) {
                return false;
            }
            g.world.roster.players[g.ui.status_bar.plyr].message = Some("Changing Level...");
            {
                let __a0 = g.rules.gameskill;
                G_DeferedInitNew(g, __a0, epsd, map);
            };
        }
    }
    false
}
pub fn ST_calcPainOffset(g: &mut GameState) -> i32 {
    let health: i32 = if g.world.roster.players[g.ui.status_bar.plyr].health > 100 {
        100
    } else {
        g.world.roster.players[g.ui.status_bar.plyr].health
    };
    if health != g.ui.status_bar.oldhealth {
        g.ui.status_bar.lastcalc = ST_FACESTRIDE * ((100 - health) * ST_NUMPAINFACES / 101);
        g.ui.status_bar.oldhealth = health;
    }
    g.ui.status_bar.lastcalc
}
pub fn ST_updateFaceWidget(g: &mut GameState) {
    let i: i32;
    let badguyangle: Angle;
    let diffang: Angle;
    let mut doevilgrin: bool;
    if g.ui.status_bar.priority < 10 && g.world.roster.players[g.ui.status_bar.plyr].health == 0 {
        g.ui.status_bar.priority = 9;
        g.ui.status_bar.st_faceindex = ST_DEADFACE;
        g.ui.status_bar.st_facecount = 1;
    }
    if g.ui.status_bar.priority < 9 && g.world.roster.players[g.ui.status_bar.plyr].bonuscount != 0
    {
        doevilgrin = false;
        for i in 0..WEAPON_COUNT {
            if g.ui.status_bar.oldweaponsowned[i]
                != g.world.roster.players[g.ui.status_bar.plyr].weaponowned[i]
            {
                doevilgrin = true;
                g.ui.status_bar.oldweaponsowned[i] =
                    g.world.roster.players[g.ui.status_bar.plyr].weaponowned[i];
            }
        }
        if doevilgrin {
            g.ui.status_bar.priority = 8;
            g.ui.status_bar.st_facecount = ST_EVILGRINCOUNT;
            g.ui.status_bar.st_faceindex = ST_calcPainOffset(g) + ST_EVILGRINOFFSET;
        }
    }
    if g.ui.status_bar.priority < 8
        && g.world.roster.players[g.ui.status_bar.plyr].damagecount != 0
        && !g.world.roster.players[g.ui.status_bar.plyr]
            .attacker
            .ptr(&g.world.thinkers)
            .is_null()
        && g.world.roster.players[g.ui.status_bar.plyr]
            .attacker
            .ptr(&g.world.thinkers)
            != g.world.roster.players[g.ui.status_bar.plyr]
                .mo
                .ptr(&g.world.thinkers)
    {
        g.ui.status_bar.priority = 7;
        if g.world.roster.players[g.ui.status_bar.plyr].health - g.ui.status_bar.st_oldhealth
            > ST_MUCHPAIN
        {
            g.ui.status_bar.st_facecount = ST_TURNCOUNT;
            g.ui.status_bar.st_faceindex = ST_calcPainOffset(g) + ST_OUCHOFFSET;
        } else {
            badguyangle = {
                let __a0 = g
                    .world
                    .thinkers
                    .mobj(g.world.roster.players[g.ui.status_bar.plyr].mo)
                    .x;
                let __a1 = g
                    .world
                    .thinkers
                    .mobj(g.world.roster.players[g.ui.status_bar.plyr].mo)
                    .y;
                let __a2 = g
                    .world
                    .thinkers
                    .mobj(g.world.roster.players[g.ui.status_bar.plyr].attacker)
                    .x;
                let __a3 = g
                    .world
                    .thinkers
                    .mobj(g.world.roster.players[g.ui.status_bar.plyr].attacker)
                    .y;
                R_PointToAngle2(__a0, __a1, __a2, __a3)
            };
            if badguyangle
                > g.world
                    .thinkers
                    .mobj(g.world.roster.players[g.ui.status_bar.plyr].mo)
                    .angle
            {
                diffang = badguyangle.wrapping_sub(
                    g.world
                        .thinkers
                        .mobj(g.world.roster.players[g.ui.status_bar.plyr].mo)
                        .angle,
                );
                i = (diffang > ANG180) as i32;
            } else {
                diffang = g
                    .world
                    .thinkers
                    .mobj(g.world.roster.players[g.ui.status_bar.plyr].mo)
                    .angle
                    .wrapping_sub(badguyangle);
                i = (diffang <= ANG180) as i32;
            }
            g.ui.status_bar.st_facecount = ST_TURNCOUNT;
            g.ui.status_bar.st_faceindex = ST_calcPainOffset(g);
            if diffang < ANG45 {
                g.ui.status_bar.st_faceindex += ST_RAMPAGEOFFSET;
            } else if i != 0 {
                g.ui.status_bar.st_faceindex += ST_TURNOFFSET;
            } else {
                g.ui.status_bar.st_faceindex += ST_TURNOFFSET + 1;
            }
        }
    }
    if g.ui.status_bar.priority < 7 && g.world.roster.players[g.ui.status_bar.plyr].damagecount != 0
    {
        if g.world.roster.players[g.ui.status_bar.plyr].health - g.ui.status_bar.st_oldhealth
            > ST_MUCHPAIN
        {
            g.ui.status_bar.priority = 7;
            g.ui.status_bar.st_facecount = ST_TURNCOUNT;
            g.ui.status_bar.st_faceindex = ST_calcPainOffset(g) + ST_OUCHOFFSET;
        } else {
            g.ui.status_bar.priority = 6;
            g.ui.status_bar.st_facecount = ST_TURNCOUNT;
            g.ui.status_bar.st_faceindex = ST_calcPainOffset(g) + ST_RAMPAGEOFFSET;
        }
    }
    if g.ui.status_bar.priority < 6 {
        if g.world.roster.players[g.ui.status_bar.plyr].attackdown {
            if g.ui.status_bar.lastattackdown == -1 {
                g.ui.status_bar.lastattackdown = ST_RAMPAGEDELAY;
            } else {
                g.ui.status_bar.lastattackdown -= 1;
                if g.ui.status_bar.lastattackdown == 0 {
                    g.ui.status_bar.priority = 5;
                    g.ui.status_bar.st_faceindex = ST_calcPainOffset(g) + ST_RAMPAGEOFFSET;
                    g.ui.status_bar.st_facecount = 1;
                    g.ui.status_bar.lastattackdown = 1;
                }
            }
        } else {
            g.ui.status_bar.lastattackdown = -1;
        }
    }
    if g.ui.status_bar.priority < 5
        && (g.world.roster.players[g.ui.status_bar.plyr].cheats & CF_GODMODE != 0
            || g.world.roster.players[g.ui.status_bar.plyr].powers[pw_invulnerability] != 0)
    {
        g.ui.status_bar.priority = 4;
        g.ui.status_bar.st_faceindex = ST_GODFACE;
        g.ui.status_bar.st_facecount = 1;
    }
    if g.ui.status_bar.st_facecount == 0 {
        g.ui.status_bar.st_faceindex = ST_calcPainOffset(g) + g.ui.status_bar.st_randomnumber % 3;
        g.ui.status_bar.st_facecount = ST_STRAIGHTFACECOUNT;
        g.ui.status_bar.priority = 0;
    }
    g.ui.status_bar.st_facecount -= 1;
}
pub fn ST_updateWidgets(g: &mut GameState) {
    let ready_ammo = crate::d_items::WEAPONINFO
        [g.world.roster.players[g.ui.status_bar.plyr].readyweapon as usize]
        .ammo as usize;
    // am_noammo (>= NUMAMMO) shows `largeammo`, see `st_val`
    g.ui.status_bar.w_ready.num = StVal::Ammo(ready_ammo);
    g.ui.status_bar.w_ready.data = g.world.roster.players[g.ui.status_bar.plyr].readyweapon as i32;
    for i in 0..3 {
        g.ui.status_bar.keyboxes[i as usize] =
            if g.world.roster.players[g.ui.status_bar.plyr].cards[i as usize] {
                i
            } else {
                -1
            };
        if g.world.roster.players[g.ui.status_bar.plyr].cards[(i + 3) as usize] {
            g.ui.status_bar.keyboxes[i as usize] = i + 3;
        }
    }
    ST_updateFaceWidget(g);
    g.ui.status_bar.st_notdeathmatch = g.rules.deathmatch == 0;
    g.ui.status_bar.st_armson = g.ui.status_bar.st_statusbaron && g.rules.deathmatch == 0;
    g.ui.status_bar.st_fragson = g.rules.deathmatch != 0 && g.ui.status_bar.st_statusbaron;
    g.ui.status_bar.st_fragscount = 0;
    for i in 0..MAXPLAYERS {
        if i != g.rules.consoleplayer {
            g.ui.status_bar.st_fragscount += g.world.roster.players[g.ui.status_bar.plyr].frags[i];
        } else {
            g.ui.status_bar.st_fragscount -= g.world.roster.players[g.ui.status_bar.plyr].frags[i];
        }
    }
    g.ui.status_bar.st_msgcounter -= 1;
    if g.ui.status_bar.st_msgcounter == 0 {
        g.ui.status_bar.st_chat = g.ui.status_bar.st_oldchat;
    }
}
pub fn ST_Ticker(g: &mut GameState) {
    g.ui.status_bar.st_clock = g.ui.status_bar.st_clock.wrapping_add(1);
    g.ui.status_bar.st_randomnumber = M_Random(&mut g.m_random);
    ST_updateWidgets(g);
    g.ui.status_bar.st_oldhealth = g.world.roster.players[g.ui.status_bar.plyr].health;
}
pub fn ST_doPaletteStuff(g: &mut GameState) {
    let mut palette: i32;
    let _pal: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut cnt: i32;
    let bzc: i32;
    cnt = g.world.roster.players[g.ui.status_bar.plyr].damagecount;
    if g.world.roster.players[g.ui.status_bar.plyr].powers[pw_strength] != 0 {
        bzc = 12 - (g.world.roster.players[g.ui.status_bar.plyr].powers[pw_strength] >> 6);
        if bzc > cnt {
            cnt = bzc;
        }
    }
    if cnt != 0 {
        palette = (cnt + 7) >> 3;
        if palette >= NUMREDPALS {
            palette = NUMREDPALS - 1;
        }
        palette += STARTREDPALS;
    } else if g.world.roster.players[g.ui.status_bar.plyr].bonuscount != 0 {
        palette = (g.world.roster.players[g.ui.status_bar.plyr].bonuscount + 7) >> 3;
        if palette >= NUMBONUSPALS {
            palette = NUMBONUSPALS - 1;
        }
        palette += STARTBONUSPALS;
    } else if g.world.roster.players[g.ui.status_bar.plyr].powers[pw_ironfeet] > 4 * 32
        || g.world.roster.players[g.ui.status_bar.plyr].powers[pw_ironfeet] & 8 != 0
    {
        palette = RADIATIONPAL;
    } else {
        palette = 0;
    }
    if g.doomstat.gameversion == exe_chex
        && (STARTREDPALS..STARTREDPALS + NUMREDPALS).contains(&palette)
    {
        palette = RADIATIONPAL;
    }
    if palette != g.ui.status_bar.st_palette {
        g.ui.status_bar.st_palette = palette;
        let lump = g.ui.status_bar.lu_palette;
        let all = W_LumpVec(&g.w_wad, lump);
        let at = (palette * 768) as usize;
        I_SetPaletteBytes(&mut g.i_video, &all[at..at + 768]);
    }
}
pub fn ST_drawWidgets(g: &mut GameState, refresh: bool) {
    g.ui.status_bar.st_armson = g.ui.status_bar.st_statusbaron && g.rules.deathmatch == 0;
    g.ui.status_bar.st_fragson = g.rules.deathmatch != 0 && g.ui.status_bar.st_statusbaron;
    macro_rules! upd {
        ($f:ident, $($place:tt)+) => {{
            let w = g.ui.status_bar.$($place)+;
            let w = $f(g, w, refresh);
            g.ui.status_bar.$($place)+ = w;
        }};
    }
    macro_rules! upd_num {
        ($($place:tt)+) => {{
            let w = g.ui.status_bar.$($place)+;
            g.ui.status_bar.$($place)+ = STlib_updateNum(g, w);
        }};
    }
    upd_num!(w_ready);
    for i in 0..4usize {
        upd_num!(w_ammo[i]);
        upd_num!(w_maxammo[i]);
    }
    let w = g.ui.status_bar.w_health;
    g.ui.status_bar.w_health = STlib_updatePercent(g, w, refresh as i32);
    let w = g.ui.status_bar.w_armor;
    g.ui.status_bar.w_armor = STlib_updatePercent(g, w, refresh as i32);
    upd!(STlib_updateBinIcon, w_armsbg);
    for i in 0..6usize {
        upd!(STlib_updateMultIcon, w_arms[i]);
    }
    upd!(STlib_updateMultIcon, w_faces);
    for i in 0..3usize {
        upd!(STlib_updateMultIcon, w_keyboxes[i]);
    }
    upd_num!(w_frags);
}
pub fn ST_doRefresh(g: &mut GameState) {
    g.ui.status_bar.st_firsttime = false;
    ST_refreshBackground(g);
    ST_drawWidgets(g, true);
}
pub fn ST_diffDraw(g: &mut GameState) {
    ST_drawWidgets(g, false);
}
pub fn ST_Drawer(g: &mut GameState, fullscreen: bool, refresh: bool) {
    g.ui.status_bar.st_statusbaron = !fullscreen || g.ui.automap.automapactive;
    g.ui.status_bar.st_firsttime = g.ui.status_bar.st_firsttime || refresh;
    ST_doPaletteStuff(g);
    if g.ui.status_bar.st_firsttime {
        ST_doRefresh(g);
    } else {
        ST_diffDraw(g);
    };
}
fn ST_loadUnloadGraphics(g: &mut GameState) {
    let mut facenum: i32;
    for i in 0..10 {
        let namebuf_s: String = ::alloc::format!("STTNUM{}", i);
        g.ui.status_bar.tallnum[i as usize] = W_Patch(&g.w_wad, &namebuf_s);
        let namebuf_s: String = ::alloc::format!("STYSNUM{}", i);
        g.ui.status_bar.shortnum[i as usize] = W_Patch(&g.w_wad, &namebuf_s);
    }
    g.ui.status_bar.tallpercent = W_Patch(&g.w_wad, "STTPRCNT");
    for i in 0..CARD_COUNT {
        let namebuf_s: String = ::alloc::format!("STKEYS{}", i);
        g.ui.status_bar.keys[i] = W_Patch(&g.w_wad, &namebuf_s);
    }
    g.ui.status_bar.armsbg = W_Patch(&g.w_wad, "STARMS");
    for i in 0..6 {
        let namebuf_s: String = ::alloc::format!("STGNUM{}", i + 2);
        g.ui.status_bar.arms[i as usize][0] = W_Patch(&g.w_wad, &namebuf_s);
        g.ui.status_bar.arms[i as usize][1_usize] = g.ui.status_bar.shortnum[(i + 2) as usize];
    }
    let namebuf_s: String = ::alloc::format!("STFB{}", g.rules.consoleplayer);
    g.ui.status_bar.faceback = W_Patch(&g.w_wad, &namebuf_s);
    g.ui.status_bar.sbar = W_Patch(&g.w_wad, "STBAR");
    facenum = 0;
    for i in 0..ST_NUMPAINFACES {
        for j in 0..ST_NUMSTRAIGHTFACES {
            let namebuf_s: String = ::alloc::format!("STFST{}{}", i, j);
            g.ui.status_bar.faces[facenum as usize] = W_Patch(&g.w_wad, &namebuf_s);
            facenum += 1;
        }
        let namebuf_s: String = ::alloc::format!("STFTR{}0", i);
        g.ui.status_bar.faces[facenum as usize] = W_Patch(&g.w_wad, &namebuf_s);
        facenum += 1;
        let namebuf_s: String = ::alloc::format!("STFTL{}0", i);
        g.ui.status_bar.faces[facenum as usize] = W_Patch(&g.w_wad, &namebuf_s);
        facenum += 1;
        let namebuf_s: String = ::alloc::format!("STFOUCH{}", i);
        g.ui.status_bar.faces[facenum as usize] = W_Patch(&g.w_wad, &namebuf_s);
        facenum += 1;
        let namebuf_s: String = ::alloc::format!("STFEVL{}", i);
        g.ui.status_bar.faces[facenum as usize] = W_Patch(&g.w_wad, &namebuf_s);
        facenum += 1;
        let namebuf_s: String = ::alloc::format!("STFKILL{}", i);
        g.ui.status_bar.faces[facenum as usize] = W_Patch(&g.w_wad, &namebuf_s);
        facenum += 1;
    }
    g.ui.status_bar.faces[facenum as usize] = W_Patch(&g.w_wad, "STFGOD0");
    facenum += 1;
    g.ui.status_bar.faces[facenum as usize] = W_Patch(&g.w_wad, "STFDEAD0");
}
pub fn ST_loadGraphics(g: &mut GameState) {
    ST_loadUnloadGraphics(g);
}
pub fn ST_loadData(g: &mut GameState) {
    g.ui.status_bar.lu_palette = W_GetNumForName(&g.w_wad, "PLAYPAL");
    ST_loadGraphics(g);
}
pub fn ST_initData(g: &mut GameState) {
    g.ui.status_bar.st_firsttime = true;
    g.ui.status_bar.plyr = g.rules.consoleplayer;
    g.ui.status_bar.st_clock = 0_u32;
    g.ui.status_bar.st_chatstate = StartChatState;
    g.ui.status_bar.st_gamestate = FirstPersonState;
    g.ui.status_bar.st_statusbaron = true;
    g.ui.status_bar.st_chat = false;
    g.ui.status_bar.st_oldchat = g.ui.status_bar.st_chat;
    g.ui.status_bar.st_cursoron = false;
    g.ui.status_bar.st_faceindex = 0;
    g.ui.status_bar.st_palette = -1;
    g.ui.status_bar.st_oldhealth = -1;
    for i in 0..WEAPON_COUNT {
        g.ui.status_bar.oldweaponsowned[i] =
            g.world.roster.players[g.ui.status_bar.plyr].weaponowned[i];
    }
    for i in 0..3 {
        g.ui.status_bar.keyboxes[i as usize] = -1;
    }
    STlib_init(g);
}
pub fn ST_createWidgets(g: &mut GameState) {
    let plr = g.world.roster.players[g.ui.status_bar.plyr];
    let ready_ammo = crate::d_items::WEAPONINFO[plr.readyweapon].ammo as usize;
    STlib_initNum(
        &mut g.ui.status_bar.w_ready,
        ST_AMMOX,
        ST_AMMOY,
        StFont::Tall,
        StVal::Ammo(ready_ammo),
        StOn::StatusBar,
        ST_AMMOWIDTH,
    );
    g.ui.status_bar.w_ready.data = plr.readyweapon as i32;
    let tallpercent = g.ui.status_bar.tallpercent;
    STlib_initPercent(
        &mut g.ui.status_bar.w_health,
        ST_HEALTHX,
        ST_HEALTHY,
        StFont::Tall,
        StVal::Health,
        StOn::StatusBar,
        tallpercent,
    );
    let armsbg = g.ui.status_bar.armsbg;
    STlib_initBinIcon(
        &mut g.ui.status_bar.w_armsbg,
        ST_ARMSBGX,
        ST_ARMSBGY,
        armsbg,
        StVal::NotDeathmatch,
        StOn::StatusBar,
    );
    for (i, w) in g.ui.status_bar.w_arms.iter_mut().enumerate().take(6) {
        let ii = i as i32;
        STlib_initMultIcon(
            w,
            ST_ARMSX + ii % 3 * ST_ARMSXSPACE,
            ST_ARMSY + ii / 3 * ST_ARMSYSPACE,
            StFont::Arms(i),
            StVal::WeaponOwned(i + 1),
            StOn::ArmsOn,
        );
    }
    STlib_initNum(
        &mut g.ui.status_bar.w_frags,
        ST_FRAGSX,
        ST_FRAGSY,
        StFont::Tall,
        StVal::FragsCount,
        StOn::FragsOn,
        ST_FRAGSWIDTH,
    );
    STlib_initMultIcon(
        &mut g.ui.status_bar.w_faces,
        ST_FACESX,
        ST_FACESY,
        StFont::Faces,
        StVal::FaceIndex,
        StOn::StatusBar,
    );
    STlib_initPercent(
        &mut g.ui.status_bar.w_armor,
        ST_ARMORX,
        ST_ARMORY,
        StFont::Tall,
        StVal::ArmorPoints,
        StOn::StatusBar,
        tallpercent,
    );
    let keypos = [
        (ST_KEY0X, ST_KEY0Y),
        (ST_KEY1X, ST_KEY1Y),
        (ST_KEY2X, ST_KEY2Y),
    ];
    for (i, (kx, ky)) in keypos.into_iter().enumerate() {
        STlib_initMultIcon(
            &mut g.ui.status_bar.w_keyboxes[i],
            kx,
            ky,
            StFont::Keys,
            StVal::KeyBox(i),
            StOn::StatusBar,
        );
    }
    let ammopos = [
        (ST_AMMO0X, ST_AMMO0Y, ST_AMMO0WIDTH),
        (ST_AMMO1X, ST_AMMO1Y, ST_AMMO1WIDTH),
        (ST_AMMO2X, ST_AMMO2Y, ST_AMMO2WIDTH),
        (ST_AMMO3X, ST_AMMO3Y, ST_AMMO3WIDTH),
    ];
    for (i, (ax, ay, aw)) in ammopos.into_iter().enumerate() {
        STlib_initNum(
            &mut g.ui.status_bar.w_ammo[i],
            ax,
            ay,
            StFont::Short,
            StVal::Ammo(i),
            StOn::StatusBar,
            aw,
        );
    }
    let maxpos = [
        (ST_MAXAMMO0X, ST_MAXAMMO0Y, ST_MAXAMMO0WIDTH),
        (ST_MAXAMMO1X, ST_MAXAMMO1Y, ST_MAXAMMO1WIDTH),
        (ST_MAXAMMO2X, ST_MAXAMMO2Y, ST_MAXAMMO2WIDTH),
        (ST_MAXAMMO3X, ST_MAXAMMO3Y, ST_MAXAMMO3WIDTH),
    ];
    for (i, (ax, ay, aw)) in maxpos.into_iter().enumerate() {
        STlib_initNum(
            &mut g.ui.status_bar.w_maxammo[i],
            ax,
            ay,
            StFont::Short,
            StVal::MaxAmmo(i),
            StOn::StatusBar,
            aw,
        );
    }
}
pub fn ST_Start(g: &mut GameState) {
    if !g.ui.status_bar.st_stopped {
        ST_Stop(g);
    }
    ST_initData(g);
    ST_createWidgets(g);
    g.ui.status_bar.st_stopped = false;
}
pub fn ST_Stop(g: &mut GameState) {
    if g.ui.status_bar.st_stopped {
        return;
    }
    {
        let lump = g.ui.status_bar.lu_palette;
        let __a0 = W_LumpVec(&g.w_wad, lump);
        I_SetPaletteBytes(&mut g.i_video, &__a0);
    };
    g.ui.status_bar.st_stopped = true;
}
pub fn ST_Init(g: &mut GameState) {
    ST_loadData(g);
    g.v_video.status_bar_backing = vec![0u8; (ST_WIDTH * ST_HEIGHT) as usize];
}
pub fn st_stuff_static_init(g: &mut GameState) {
    g.ui.status_bar.cheat_clev = cheatseq_t {
        sequence: *b"idclev\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: ::core::mem::size_of::<[i8; 7]>().wrapping_sub(1_usize),
        parameter_chars: 2,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
    g.ui.status_bar.cheat_mypos = cheatseq_t {
        sequence: *b"idmypos\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: ::core::mem::size_of::<[i8; 8]>().wrapping_sub(1_usize),
        parameter_chars: 0,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
    g.ui.status_bar.cheat_choppers = cheatseq_t {
        sequence: *b"idchoppers\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: ::core::mem::size_of::<[i8; 11]>().wrapping_sub(1_usize),
        parameter_chars: 0,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
    g.ui.status_bar.cheat_powerup = [
        cheatseq_t {
            sequence: *b"idbeholdv\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            sequence_len: ::core::mem::size_of::<[i8; 10]>().wrapping_sub(1_usize),
            parameter_chars: 0,
            chars_read: 0_usize,
            param_chars_read: 0,
            parameter_buf: *b"\0\0\0\0\0",
        },
        cheatseq_t {
            sequence: *b"idbeholds\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            sequence_len: ::core::mem::size_of::<[i8; 10]>().wrapping_sub(1_usize),
            parameter_chars: 0,
            chars_read: 0_usize,
            param_chars_read: 0,
            parameter_buf: *b"\0\0\0\0\0",
        },
        cheatseq_t {
            sequence: *b"idbeholdi\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            sequence_len: ::core::mem::size_of::<[i8; 10]>().wrapping_sub(1_usize),
            parameter_chars: 0,
            chars_read: 0_usize,
            param_chars_read: 0,
            parameter_buf: *b"\0\0\0\0\0",
        },
        cheatseq_t {
            sequence: *b"idbeholdr\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            sequence_len: ::core::mem::size_of::<[i8; 10]>().wrapping_sub(1_usize),
            parameter_chars: 0,
            chars_read: 0_usize,
            param_chars_read: 0,
            parameter_buf: *b"\0\0\0\0\0",
        },
        cheatseq_t {
            sequence: *b"idbeholda\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            sequence_len: ::core::mem::size_of::<[i8; 10]>().wrapping_sub(1_usize),
            parameter_chars: 0,
            chars_read: 0_usize,
            param_chars_read: 0,
            parameter_buf: *b"\0\0\0\0\0",
        },
        cheatseq_t {
            sequence: *b"idbeholdl\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            sequence_len: ::core::mem::size_of::<[i8; 10]>().wrapping_sub(1_usize),
            parameter_chars: 0,
            chars_read: 0_usize,
            param_chars_read: 0,
            parameter_buf: *b"\0\0\0\0\0",
        },
        cheatseq_t {
            sequence: *b"idbehold\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            sequence_len: ::core::mem::size_of::<[i8; 9]>().wrapping_sub(1_usize),
            parameter_chars: 0,
            chars_read: 0_usize,
            param_chars_read: 0,
            parameter_buf: *b"\0\0\0\0\0",
        },
    ];
    g.ui.status_bar.cheat_commercial_noclip = cheatseq_t {
        sequence: *b"idclip\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: ::core::mem::size_of::<[i8; 7]>().wrapping_sub(1_usize),
        parameter_chars: 0,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
    g.ui.status_bar.cheat_noclip = cheatseq_t {
        sequence: *b"idspispopd\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: ::core::mem::size_of::<[i8; 11]>().wrapping_sub(1_usize),
        parameter_chars: 0,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
    g.ui.status_bar.cheat_mus = cheatseq_t {
        sequence: *b"idmus\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: ::core::mem::size_of::<[i8; 6]>().wrapping_sub(1_usize),
        parameter_chars: 2,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
    g.ui.status_bar.cheat_ammo = cheatseq_t {
        sequence: *b"idkfa\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: ::core::mem::size_of::<[i8; 6]>().wrapping_sub(1_usize),
        parameter_chars: 0,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
    g.ui.status_bar.cheat_ammonokey = cheatseq_t {
        sequence: *b"idfa\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: ::core::mem::size_of::<[i8; 5]>().wrapping_sub(1_usize),
        parameter_chars: 0,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
    g.ui.status_bar.cheat_god = cheatseq_t {
        sequence: *b"iddqd\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: ::core::mem::size_of::<[i8; 6]>().wrapping_sub(1_usize),
        parameter_chars: 0,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
}

pub struct StStuffState {
    priority: i32,
    lastattackdown: i32,
    oldhealth: i32,
    lastcalc: i32,
    pub plyr: usize,
    st_firsttime: bool,
    lu_palette: i32,
    st_clock: u32,
    st_msgcounter: i32,
    st_chatstate: st_chatstateenum_t,
    st_gamestate: st_stateenum_t,
    pub st_statusbaron: bool,
    st_chat: bool,
    st_oldchat: bool,
    st_cursoron: bool,
    pub st_notdeathmatch: bool,
    pub st_armson: bool,
    pub st_fragson: bool,
    sbar: PatchH,
    pub tallnum: [PatchH; 10],
    tallpercent: PatchH,
    pub shortnum: [PatchH; 10],
    pub keys: [PatchH; 6],
    pub faces: [PatchH; 42],
    faceback: PatchH,
    armsbg: PatchH,
    pub arms: [[PatchH; 2]; 6],
    w_ready: st_number_t,
    w_frags: st_number_t,
    w_health: st_percent_t,
    w_armsbg: st_binicon_t,
    w_arms: [st_multicon_t; 6],
    w_faces: st_multicon_t,
    w_keyboxes: [st_multicon_t; 3],
    w_armor: st_percent_t,
    w_ammo: [st_number_t; 4],
    w_maxammo: [st_number_t; 4],
    pub st_fragscount: i32,
    st_oldhealth: i32,
    oldweaponsowned: [bool; 9],
    st_facecount: i32,
    pub st_faceindex: i32,
    pub keyboxes: [i32; 3],
    st_randomnumber: i32,
    cheat_mus: cheatseq_t,
    cheat_god: cheatseq_t,
    cheat_ammo: cheatseq_t,
    cheat_ammonokey: cheatseq_t,
    cheat_noclip: cheatseq_t,
    cheat_commercial_noclip: cheatseq_t,
    cheat_powerup: [cheatseq_t; 7],
    cheat_choppers: cheatseq_t,
    cheat_clev: cheatseq_t,
    cheat_mypos: cheatseq_t,
    st_palette: i32,
    st_stopped: bool,
}
const ST_EMPTY_MULTI: st_multicon_t = st_multicon_t::new();
const ST_EMPTY_NUM: st_number_t = st_number_t::new();
impl StStuffState {
    pub const fn new() -> Self {
        Self {
            priority: 0,
            lastattackdown: -1,
            oldhealth: -1,
            lastcalc: 0,
            plyr: 0,
            st_firsttime: false,
            lu_palette: 0,
            st_clock: 0,
            st_msgcounter: 0,
            st_chatstate: StartChatState,
            st_gamestate: AutomapState,
            st_statusbaron: false,
            st_chat: false,
            st_oldchat: false,
            st_cursoron: false,
            st_notdeathmatch: false,
            st_armson: false,
            st_fragson: false,
            sbar: PatchH::NONE,
            tallnum: [PatchH::NONE; 10],
            tallpercent: PatchH::NONE,
            shortnum: [PatchH::NONE; 10],
            keys: [PatchH::NONE; 6],
            faces: [PatchH::NONE; 42],
            faceback: PatchH::NONE,
            armsbg: PatchH::NONE,
            arms: [[PatchH::NONE; 2]; 6],
            w_ready: st_number_t::new(),
            w_frags: st_number_t::new(),
            w_health: st_percent_t::new(),
            w_armsbg: st_binicon_t::new(),
            w_arms: [ST_EMPTY_MULTI; 6],
            w_faces: st_multicon_t::new(),
            w_keyboxes: [ST_EMPTY_MULTI; 3],
            w_armor: st_percent_t::new(),
            w_ammo: [ST_EMPTY_NUM; 4],
            w_maxammo: [ST_EMPTY_NUM; 4],
            st_fragscount: 0,
            st_oldhealth: -1,
            oldweaponsowned: [false; 9],
            st_facecount: 0,
            st_faceindex: 0,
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
            st_palette: 0,
            st_stopped: true,
        }
    }
}

pub const LARGEAMMO: i32 = 1994;
