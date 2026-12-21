#![forbid(unsafe_code)]
//! Status bar: face, cheats and per-frame updates (C: st_stuff.c).
use crate::src::g_game::G_DeferedInitNew;
use crate::src::i_video::I_SetPaletteBytes;
use crate::src::m_cheat::{cht_CheckCheat, cht_GetParam};
#[allow(unused_imports)]
use crate::src::w_wad::{
    patch_height, patch_leftoffset, patch_topoffset, patch_width, PatchH, W_Patch, W_PatchNum,
};
use crate::types::*;

use crate::src::game::GameState;
use crate::src::m_random::M_Random;
use crate::src::p_inter::P_GivePower;
use crate::src::r_main::R_PointToAngle2;
use crate::src::s_sound::S_ChangeMusic;
use crate::src::st_lib::{
    st_binicon_t, st_multicon_t, st_number_t, st_percent_t, STlib_init, STlib_initBinIcon,
    STlib_initMultIcon, STlib_initNum, STlib_initPercent, STlib_updateBinIcon,
    STlib_updateMultIcon, STlib_updateNum, STlib_updatePercent, StFont, StOn, StVal,
};
use crate::src::v_video::{Screen, V_CopyRect, V_DrawPatch, V_RestoreBuffer, V_UseScreen};
use crate::src::w_wad::{W_GetNumForName, W_LumpVec};
pub const AM_MSGENTERED: i32 = 1634559232;
pub const AM_MSGEXITED: i32 = 1634564096;
pub fn ST_refreshBackground(g: &mut GameState) {
    if g.st_stuff.st_statusbaron {
        V_UseScreen(g, Screen::StBacking);
        {
            let __a2 = g.st_stuff.sbar;
            V_DrawPatch(g, ST_X, 0, __a2);
        };
        if g.g_game.netgame {
            {
                let __a2 = g.st_stuff.faceback;
                V_DrawPatch(g, ST_FX, 0, __a2);
            };
        }
        V_RestoreBuffer(g);
        V_CopyRect(
            g,
            ST_X,
            0,
            Screen::StBacking,
            ST_WIDTH,
            ST_HEIGHT,
            ST_X,
            ST_Y,
        );
    }
}
pub fn ST_Responder(g: &mut GameState, ev: &event_t) -> bool {
    let mut i: i32 = 0;
    if ev.type_0 == ev_keyup as i32 as u32
        && ev.data1 as u32 & 0xffff0000_u32 == AM_MSGHEADER as u32
    {
        match ev.data1 {
            AM_MSGENTERED => {
                g.st_stuff.st_gamestate = AutomapState;
                g.st_stuff.st_firsttime = true;
            }
            AM_MSGEXITED => {
                g.st_stuff.st_gamestate = FirstPersonState;
            }
            _ => {}
        }
    } else if ev.type_0 == ev_keydown as i32 as u32 {
        if !g.g_game.netgame && g.g_game.gameskill != sk_nightmare {
            if cht_CheckCheat(&mut g.st_stuff.cheat_god, ev.data2 as i8) != 0 {
                g.g_game.players[g.st_stuff.plyr].cheats ^= CF_GODMODE as i32;
                if g.g_game.players[g.st_stuff.plyr].cheats & CF_GODMODE as i32 != 0 {
                    if !g.g_game.players[g.st_stuff.plyr]
                        .mo
                        .ptr(&g.p_tick)
                        .is_null()
                    {
                        g.p_tick
                            .mobj_mut(g.g_game.players[g.st_stuff.plyr].mo)
                            .health = 100;
                    }
                    g.g_game.players[g.st_stuff.plyr].health = deh_god_mode_health;
                    g.g_game.players[g.st_stuff.plyr].message = Some("Degreelessness Mode On");
                } else {
                    g.g_game.players[g.st_stuff.plyr].message = Some("Degreelessness Mode Off");
                }
            } else if cht_CheckCheat(&mut g.st_stuff.cheat_ammonokey, ev.data2 as i8) != 0 {
                g.g_game.players[g.st_stuff.plyr].armorpoints = deh_idfa_armor;
                g.g_game.players[g.st_stuff.plyr].armortype = deh_idfa_armor_class;
                i = 0;
                while i < NUMWEAPONS as i32 {
                    g.g_game.players[g.st_stuff.plyr].weaponowned[i as usize] = true;
                    i += 1;
                }
                i = 0;
                while i < NUMAMMO as i32 {
                    g.g_game.players[g.st_stuff.plyr].ammo[i as usize] =
                        g.g_game.players[g.st_stuff.plyr].maxammo[i as usize];
                    i += 1;
                }
                g.g_game.players[g.st_stuff.plyr].message = Some("Ammo (no keys) Added");
            } else if cht_CheckCheat(&mut g.st_stuff.cheat_ammo, ev.data2 as i8) != 0 {
                g.g_game.players[g.st_stuff.plyr].armorpoints = deh_idkfa_armor;
                g.g_game.players[g.st_stuff.plyr].armortype = deh_idkfa_armor_class;
                i = 0;
                while i < NUMWEAPONS as i32 {
                    g.g_game.players[g.st_stuff.plyr].weaponowned[i as usize] = true;
                    i += 1;
                }
                i = 0;
                while i < NUMAMMO as i32 {
                    g.g_game.players[g.st_stuff.plyr].ammo[i as usize] =
                        g.g_game.players[g.st_stuff.plyr].maxammo[i as usize];
                    i += 1;
                }
                i = 0;
                while i < NUMCARDS as i32 {
                    g.g_game.players[g.st_stuff.plyr].cards[i as usize] = true;
                    i += 1;
                }
                g.g_game.players[g.st_stuff.plyr].message = Some("Very Happy Ammo Added");
            } else if cht_CheckCheat(&mut g.st_stuff.cheat_mus, ev.data2 as i8) != 0 {
                let mut buf: [u8; 3] = [0; 3];
                let mut musnum: i32 = 0;
                g.g_game.players[g.st_stuff.plyr].message = Some("Music Change");
                cht_GetParam(&g.st_stuff.cheat_mus, &mut buf);
                if g.doomstat.gamemode == commercial as i32 as u32
                    || g.doomstat.gameversion < exe_ultimate as i32 as u32
                {
                    musnum = mus_runnin as i32
                        + (buf[0_usize] as i32 - '0' as i32) * 10
                        + buf[1_usize] as i32
                        - '0' as i32
                        - 1;
                    if (buf[0_usize] as i32 - '0' as i32) * 10 + buf[1_usize] as i32 - '0' as i32
                        > 35
                    {
                        g.g_game.players[g.st_stuff.plyr].message = Some("IMPOSSIBLE SELECTION");
                    } else {
                        S_ChangeMusic(g, musnum, 1);
                    }
                } else {
                    musnum = mus_e1m1 as i32
                        + (buf[0_usize] as i32 - '1' as i32) * 9
                        + (buf[1_usize] as i32 - '1' as i32);
                    if (buf[0_usize] as i32 - '1' as i32) * 9 + buf[1_usize] as i32 - '1' as i32
                        > 31
                    {
                        g.g_game.players[g.st_stuff.plyr].message = Some("IMPOSSIBLE SELECTION");
                    } else {
                        S_ChangeMusic(g, musnum, 1);
                    }
                }
            } else if (if g.doomstat.gamemission == pack_chex as i32 as u32 {
                doom as i32 as u32
            } else if g.doomstat.gamemission == pack_hacx as i32 as u32 {
                doom2 as i32 as u32
            } else {
                g.doomstat.gamemission
            }) == doom as i32 as u32
                && cht_CheckCheat(&mut g.st_stuff.cheat_noclip, ev.data2 as i8) != 0
                || (if g.doomstat.gamemission == pack_chex as i32 as u32 {
                    doom as i32 as u32
                } else if g.doomstat.gamemission == pack_hacx as i32 as u32 {
                    doom2 as i32 as u32
                } else {
                    g.doomstat.gamemission
                }) != doom as i32 as u32
                    && cht_CheckCheat(&mut g.st_stuff.cheat_commercial_noclip, ev.data2 as i8) != 0
            {
                g.g_game.players[g.st_stuff.plyr].cheats ^= CF_NOCLIP as i32;
                if g.g_game.players[g.st_stuff.plyr].cheats & CF_NOCLIP as i32 != 0 {
                    g.g_game.players[g.st_stuff.plyr].message = Some("No Clipping Mode ON");
                } else {
                    g.g_game.players[g.st_stuff.plyr].message = Some("No Clipping Mode OFF");
                }
            }
            i = 0;
            while i < 6 {
                if cht_CheckCheat(&mut g.st_stuff.cheat_powerup[i as usize], ev.data2 as i8) != 0 {
                    if g.g_game.players[g.st_stuff.plyr].powers[i as usize] == 0 {
                        P_GivePower(g, PlayerRef::from_index(g.st_stuff.plyr as i64), i);
                    } else if i != pw_strength as i32 {
                        g.g_game.players[g.st_stuff.plyr].powers[i as usize] = 1;
                    } else {
                        g.g_game.players[g.st_stuff.plyr].powers[i as usize] = 0;
                    }
                    g.g_game.players[g.st_stuff.plyr].message = Some("Power-up Toggled");
                }
                i += 1;
            }
            if cht_CheckCheat(&mut g.st_stuff.cheat_powerup[6_usize], ev.data2 as i8) != 0 {
                g.g_game.players[g.st_stuff.plyr].message =
                    Some("inVuln, Str, Inviso, Rad, Allmap, or Lite-amp");
            } else if cht_CheckCheat(&mut g.st_stuff.cheat_choppers, ev.data2 as i8) != 0 {
                g.g_game.players[g.st_stuff.plyr].weaponowned[wp_chainsaw as i32 as usize] = true;
                g.g_game.players[g.st_stuff.plyr].powers[pw_invulnerability as i32 as usize] =
                    true_0;
                g.g_game.players[g.st_stuff.plyr].message = Some("... doesn't suck - GM");
            } else if cht_CheckCheat(&mut g.st_stuff.cheat_mypos, ev.data2 as i8) != 0 {
                let buf_0 = ::std::format!(
                    "ang=0x{:x};x,y=(0x{:x},0x{:x})",
                    g.p_tick
                        .mobj(g.g_game.players[g.g_game.consoleplayer as usize].mo)
                        .angle,
                    g.p_tick
                        .mobj(g.g_game.players[g.g_game.consoleplayer as usize].mo)
                        .x,
                    g.p_tick
                        .mobj(g.g_game.players[g.g_game.consoleplayer as usize].mo)
                        .y
                );
                g.g_game.players[g.st_stuff.plyr].message = Some(crate::src::cstr::intern(&buf_0));
            }
        }
        if !g.g_game.netgame && cht_CheckCheat(&mut g.st_stuff.cheat_clev, ev.data2 as i8) != 0 {
            let mut buf_1: [u8; 3] = [0; 3];
            let mut epsd: i32 = 0;
            let mut map: i32 = 0;
            cht_GetParam(&g.st_stuff.cheat_clev, &mut buf_1);
            if g.doomstat.gamemode == commercial as i32 as u32 {
                epsd = 1;
                map =
                    (buf_1[0_usize] as i32 - '0' as i32) * 10 + buf_1[1_usize] as i32 - '0' as i32;
            } else {
                epsd = buf_1[0_usize] as i32 - '0' as i32;
                map = buf_1[1_usize] as i32 - '0' as i32;
            }
            if g.doomstat.gameversion == exe_chex as i32 as u32 {
                epsd = 1;
            }
            if epsd < 1 {
                return false;
            }
            if map < 1 {
                return false;
            }
            if g.doomstat.gamemode == retail as i32 as u32 && (epsd > 4 || map > 9) {
                return false;
            }
            if g.doomstat.gamemode == registered as i32 as u32 && (epsd > 3 || map > 9) {
                return false;
            }
            if g.doomstat.gamemode == shareware as i32 as u32 && (epsd > 1 || map > 9) {
                return false;
            }
            if g.doomstat.gamemode == commercial as i32 as u32 && (epsd > 1 || map > 40) {
                return false;
            }
            g.g_game.players[g.st_stuff.plyr].message = Some("Changing Level...");
            {
                let __a0 = g.g_game.gameskill;
                G_DeferedInitNew(g, __a0, epsd, map);
            };
        }
    }
    false
}
pub fn ST_calcPainOffset(g: &mut GameState) -> i32 {
    let mut health: i32 = 0;
    health = if g.g_game.players[g.st_stuff.plyr].health > 100 {
        100
    } else {
        g.g_game.players[g.st_stuff.plyr].health
    };
    if health != g.st_stuff.oldhealth {
        g.st_stuff.lastcalc = ST_FACESTRIDE * ((100 - health) * ST_NUMPAINFACES / 101);
        g.st_stuff.oldhealth = health;
    }
    g.st_stuff.lastcalc
}
pub fn ST_updateFaceWidget(g: &mut GameState) {
    let mut i: i32 = 0;
    let mut badguyangle: angle_t = 0;
    let mut diffang: angle_t = 0;
    let mut doevilgrin: bool = false;
    if g.st_stuff.priority < 10 && g.g_game.players[g.st_stuff.plyr].health == 0 {
        g.st_stuff.priority = 9;
        g.st_stuff.st_faceindex = ST_DEADFACE;
        g.st_stuff.st_facecount = 1;
    }
    if g.st_stuff.priority < 9 && g.g_game.players[g.st_stuff.plyr].bonuscount != 0 {
        doevilgrin = false;
        i = 0;
        while i < NUMWEAPONS as i32 {
            if g.st_stuff.oldweaponsowned[i as usize]
                != g.g_game.players[g.st_stuff.plyr].weaponowned[i as usize]
            {
                doevilgrin = true;
                g.st_stuff.oldweaponsowned[i as usize] =
                    g.g_game.players[g.st_stuff.plyr].weaponowned[i as usize];
            }
            i += 1;
        }
        if doevilgrin {
            g.st_stuff.priority = 8;
            g.st_stuff.st_facecount = ST_EVILGRINCOUNT;
            g.st_stuff.st_faceindex = ST_calcPainOffset(g) + ST_EVILGRINOFFSET;
        }
    }
    if g.st_stuff.priority < 8
        && g.g_game.players[g.st_stuff.plyr].damagecount != 0
        && !g.g_game.players[g.st_stuff.plyr]
            .attacker
            .ptr(&g.p_tick)
            .is_null()
        && g.g_game.players[g.st_stuff.plyr].attacker.ptr(&g.p_tick)
            != g.g_game.players[g.st_stuff.plyr].mo.ptr(&g.p_tick)
    {
        g.st_stuff.priority = 7;
        if g.g_game.players[g.st_stuff.plyr].health - g.st_stuff.st_oldhealth > ST_MUCHPAIN {
            g.st_stuff.st_facecount = ST_TURNCOUNT;
            g.st_stuff.st_faceindex = ST_calcPainOffset(g) + ST_OUCHOFFSET;
        } else {
            badguyangle = {
                let __a0 = g.p_tick.mobj(g.g_game.players[g.st_stuff.plyr].mo).x;
                let __a1 = g.p_tick.mobj(g.g_game.players[g.st_stuff.plyr].mo).y;
                let __a2 = g.p_tick.mobj(g.g_game.players[g.st_stuff.plyr].attacker).x;
                let __a3 = g.p_tick.mobj(g.g_game.players[g.st_stuff.plyr].attacker).y;
                R_PointToAngle2(g, __a0, __a1, __a2, __a3)
            };
            if badguyangle > g.p_tick.mobj(g.g_game.players[g.st_stuff.plyr].mo).angle {
                diffang = badguyangle
                    .wrapping_sub(g.p_tick.mobj(g.g_game.players[g.st_stuff.plyr].mo).angle);
                i = (diffang > ANG180) as i32;
            } else {
                diffang = g
                    .p_tick
                    .mobj(g.g_game.players[g.st_stuff.plyr].mo)
                    .angle
                    .wrapping_sub(badguyangle);
                i = (diffang <= ANG180) as i32;
            }
            g.st_stuff.st_facecount = ST_TURNCOUNT;
            g.st_stuff.st_faceindex = ST_calcPainOffset(g);
            if diffang < ANG45 as angle_t {
                g.st_stuff.st_faceindex += ST_RAMPAGEOFFSET;
            } else if i != 0 {
                g.st_stuff.st_faceindex += ST_TURNOFFSET;
            } else {
                g.st_stuff.st_faceindex += ST_TURNOFFSET + 1;
            }
        }
    }
    if g.st_stuff.priority < 7 && g.g_game.players[g.st_stuff.plyr].damagecount != 0 {
        if g.g_game.players[g.st_stuff.plyr].health - g.st_stuff.st_oldhealth > ST_MUCHPAIN {
            g.st_stuff.priority = 7;
            g.st_stuff.st_facecount = ST_TURNCOUNT;
            g.st_stuff.st_faceindex = ST_calcPainOffset(g) + ST_OUCHOFFSET;
        } else {
            g.st_stuff.priority = 6;
            g.st_stuff.st_facecount = ST_TURNCOUNT;
            g.st_stuff.st_faceindex = ST_calcPainOffset(g) + ST_RAMPAGEOFFSET;
        }
    }
    if g.st_stuff.priority < 6 {
        if g.g_game.players[g.st_stuff.plyr].attackdown != 0 {
            if g.st_stuff.lastattackdown == -1 {
                g.st_stuff.lastattackdown = ST_RAMPAGEDELAY;
            } else {
                g.st_stuff.lastattackdown -= 1;
                if g.st_stuff.lastattackdown == 0 {
                    g.st_stuff.priority = 5;
                    g.st_stuff.st_faceindex = ST_calcPainOffset(g) + ST_RAMPAGEOFFSET;
                    g.st_stuff.st_facecount = 1;
                    g.st_stuff.lastattackdown = 1;
                }
            }
        } else {
            g.st_stuff.lastattackdown = -1;
        }
    }
    if g.st_stuff.priority < 5
        && (g.g_game.players[g.st_stuff.plyr].cheats & CF_GODMODE as i32 != 0
            || g.g_game.players[g.st_stuff.plyr].powers[pw_invulnerability as i32 as usize] != 0)
    {
        g.st_stuff.priority = 4;
        g.st_stuff.st_faceindex = ST_GODFACE;
        g.st_stuff.st_facecount = 1;
    }
    if g.st_stuff.st_facecount == 0 {
        g.st_stuff.st_faceindex = ST_calcPainOffset(g) + g.st_stuff.st_randomnumber % 3;
        g.st_stuff.st_facecount = ST_STRAIGHTFACECOUNT;
        g.st_stuff.priority = 0;
    }
    g.st_stuff.st_facecount -= 1;
}
pub fn ST_updateWidgets(g: &mut GameState) {
    let mut i: i32 = 0;
    let ready_ammo =
        g.d_items.weaponinfo[g.g_game.players[g.st_stuff.plyr].readyweapon as usize].ammo as usize;
    // am_noammo (>= NUMAMMO) shows `largeammo`, see `st_val`
    g.st_stuff.w_ready.num = StVal::Ammo(ready_ammo);
    g.st_stuff.w_ready.data = g.g_game.players[g.st_stuff.plyr].readyweapon as i32;
    i = 0;
    while i < 3 {
        g.st_stuff.keyboxes[i as usize] = if g.g_game.players[g.st_stuff.plyr].cards[i as usize] {
            i
        } else {
            -1
        };
        if g.g_game.players[g.st_stuff.plyr].cards[(i + 3) as usize] {
            g.st_stuff.keyboxes[i as usize] = i + 3;
        }
        i += 1;
    }
    ST_updateFaceWidget(g);
    g.st_stuff.st_notdeathmatch = g.g_game.deathmatch == 0;
    g.st_stuff.st_armson = g.st_stuff.st_statusbaron && g.g_game.deathmatch == 0;
    g.st_stuff.st_fragson = g.g_game.deathmatch != 0 && g.st_stuff.st_statusbaron;
    g.st_stuff.st_fragscount = 0;
    i = 0;
    while i < MAXPLAYERS {
        if i != g.g_game.consoleplayer {
            g.st_stuff.st_fragscount += g.g_game.players[g.st_stuff.plyr].frags[i as usize];
        } else {
            g.st_stuff.st_fragscount -= g.g_game.players[g.st_stuff.plyr].frags[i as usize];
        }
        i += 1;
    }
    g.st_stuff.st_msgcounter -= 1;
    if g.st_stuff.st_msgcounter == 0 {
        g.st_stuff.st_chat = g.st_stuff.st_oldchat;
    }
}
pub fn ST_Ticker(g: &mut GameState) {
    g.st_stuff.st_clock = g.st_stuff.st_clock.wrapping_add(1);
    g.st_stuff.st_randomnumber = M_Random(g);
    ST_updateWidgets(g);
    g.st_stuff.st_oldhealth = g.g_game.players[g.st_stuff.plyr].health;
}
pub fn ST_doPaletteStuff(g: &mut GameState) {
    let mut palette: i32 = 0;
    let _pal: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut cnt: i32 = 0;
    let mut bzc: i32 = 0;
    cnt = g.g_game.players[g.st_stuff.plyr].damagecount;
    if g.g_game.players[g.st_stuff.plyr].powers[pw_strength as i32 as usize] != 0 {
        bzc = 12 - (g.g_game.players[g.st_stuff.plyr].powers[pw_strength as i32 as usize] >> 6);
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
    } else if g.g_game.players[g.st_stuff.plyr].bonuscount != 0 {
        palette = (g.g_game.players[g.st_stuff.plyr].bonuscount + 7) >> 3;
        if palette >= NUMBONUSPALS {
            palette = NUMBONUSPALS - 1;
        }
        palette += STARTBONUSPALS;
    } else if g.g_game.players[g.st_stuff.plyr].powers[pw_ironfeet as i32 as usize] > 4 * 32
        || g.g_game.players[g.st_stuff.plyr].powers[pw_ironfeet as i32 as usize] & 8 != 0
    {
        palette = RADIATIONPAL;
    } else {
        palette = 0;
    }
    if g.doomstat.gameversion == exe_chex as i32 as u32
        && (STARTREDPALS..STARTREDPALS + NUMREDPALS).contains(&palette)
    {
        palette = RADIATIONPAL;
    }
    if palette != g.st_stuff.st_palette {
        g.st_stuff.st_palette = palette;
        let lump = g.st_stuff.lu_palette;
        let all = W_LumpVec(g, lump);
        let at = (palette * 768) as usize;
        I_SetPaletteBytes(g, &all[at..at + 768]);
    }
}
pub fn ST_drawWidgets(g: &mut GameState, refresh: bool) {
    let _i: i32 = 0;
    g.st_stuff.st_armson = g.st_stuff.st_statusbaron && g.g_game.deathmatch == 0;
    g.st_stuff.st_fragson = g.g_game.deathmatch != 0 && g.st_stuff.st_statusbaron;
    macro_rules! upd {
        ($f:ident, $($place:tt)+) => {{
            let w = g.st_stuff.$($place)+;
            let w = $f(g, w, refresh);
            g.st_stuff.$($place)+ = w;
        }};
    }
    upd!(STlib_updateNum, w_ready);
    for i in 0..4usize {
        upd!(STlib_updateNum, w_ammo[i]);
        upd!(STlib_updateNum, w_maxammo[i]);
    }
    let w = g.st_stuff.w_health;
    g.st_stuff.w_health = STlib_updatePercent(g, w, refresh as i32);
    let w = g.st_stuff.w_armor;
    g.st_stuff.w_armor = STlib_updatePercent(g, w, refresh as i32);
    upd!(STlib_updateBinIcon, w_armsbg);
    for i in 0..6usize {
        upd!(STlib_updateMultIcon, w_arms[i]);
    }
    upd!(STlib_updateMultIcon, w_faces);
    for i in 0..3usize {
        upd!(STlib_updateMultIcon, w_keyboxes[i]);
    }
    upd!(STlib_updateNum, w_frags);
}
pub fn ST_doRefresh(g: &mut GameState) {
    g.st_stuff.st_firsttime = false;
    ST_refreshBackground(g);
    ST_drawWidgets(g, true);
}
pub fn ST_diffDraw(g: &mut GameState) {
    ST_drawWidgets(g, false);
}
pub fn ST_Drawer(g: &mut GameState, fullscreen: bool, refresh: bool) {
    g.st_stuff.st_statusbaron = !fullscreen || g.am_map.automapactive;
    g.st_stuff.st_firsttime = g.st_stuff.st_firsttime || refresh;
    ST_doPaletteStuff(g);
    if g.st_stuff.st_firsttime {
        ST_doRefresh(g);
    } else {
        ST_diffDraw(g);
    };
}
fn ST_loadUnloadGraphics(g: &mut GameState) {
    let mut i: i32 = 0;
    let mut j: i32 = 0;
    let mut facenum: i32 = 0;
    i = 0;
    while i < 10 {
        let namebuf_s: String = ::std::format!("STTNUM{}", i);
        g.st_stuff.tallnum[i as usize] = W_Patch(g, &namebuf_s);
        let namebuf_s: String = ::std::format!("STYSNUM{}", i);
        g.st_stuff.shortnum[i as usize] = W_Patch(g, &namebuf_s);
        i += 1;
    }
    g.st_stuff.tallpercent = W_Patch(g, "STTPRCNT");
    i = 0;
    while i < NUMCARDS as i32 {
        let namebuf_s: String = ::std::format!("STKEYS{}", i);
        g.st_stuff.keys[i as usize] = W_Patch(g, &namebuf_s);
        i += 1;
    }
    g.st_stuff.armsbg = W_Patch(g, "STARMS");
    i = 0;
    while i < 6 {
        let namebuf_s: String = ::std::format!("STGNUM{}", i + 2);
        g.st_stuff.arms[i as usize][0] = W_Patch(g, &namebuf_s);
        g.st_stuff.arms[i as usize][1_usize] = g.st_stuff.shortnum[(i + 2) as usize];
        i += 1;
    }
    let namebuf_s: String = ::std::format!("STFB{}", g.g_game.consoleplayer);
    g.st_stuff.faceback = W_Patch(g, &namebuf_s);
    g.st_stuff.sbar = W_Patch(g, "STBAR");
    facenum = 0;
    i = 0;
    while i < ST_NUMPAINFACES {
        j = 0;
        while j < ST_NUMSTRAIGHTFACES {
            let namebuf_s: String = ::std::format!("STFST{}{}", i, j);
            g.st_stuff.faces[facenum as usize] = W_Patch(g, &namebuf_s);
            facenum += 1;
            j += 1;
        }
        let namebuf_s: String = ::std::format!("STFTR{}0", i);
        g.st_stuff.faces[facenum as usize] = W_Patch(g, &namebuf_s);
        facenum += 1;
        let namebuf_s: String = ::std::format!("STFTL{}0", i);
        g.st_stuff.faces[facenum as usize] = W_Patch(g, &namebuf_s);
        facenum += 1;
        let namebuf_s: String = ::std::format!("STFOUCH{}", i);
        g.st_stuff.faces[facenum as usize] = W_Patch(g, &namebuf_s);
        facenum += 1;
        let namebuf_s: String = ::std::format!("STFEVL{}", i);
        g.st_stuff.faces[facenum as usize] = W_Patch(g, &namebuf_s);
        facenum += 1;
        let namebuf_s: String = ::std::format!("STFKILL{}", i);
        g.st_stuff.faces[facenum as usize] = W_Patch(g, &namebuf_s);
        facenum += 1;
        i += 1;
    }
    g.st_stuff.faces[facenum as usize] = W_Patch(g, "STFGOD0");
    facenum += 1;
    g.st_stuff.faces[facenum as usize] = W_Patch(g, "STFDEAD0");
    facenum += 1;
}
pub fn ST_loadGraphics(g: &mut GameState) {
    ST_loadUnloadGraphics(g);
}
pub fn ST_loadData(g: &mut GameState) {
    g.st_stuff.lu_palette = W_GetNumForName(g, "PLAYPAL");
    ST_loadGraphics(g);
}
pub fn ST_initData(g: &mut GameState) {
    let mut i: i32 = 0;
    g.st_stuff.st_firsttime = true;
    g.st_stuff.plyr = (g.g_game.consoleplayer) as usize;
    g.st_stuff.st_clock = 0_u32;
    g.st_stuff.st_chatstate = StartChatState;
    g.st_stuff.st_gamestate = FirstPersonState;
    g.st_stuff.st_statusbaron = true;
    g.st_stuff.st_chat = false;
    g.st_stuff.st_oldchat = g.st_stuff.st_chat;
    g.st_stuff.st_cursoron = false;
    g.st_stuff.st_faceindex = 0;
    g.st_stuff.st_palette = -1;
    g.st_stuff.st_oldhealth = -1;
    i = 0;
    while i < NUMWEAPONS as i32 {
        g.st_stuff.oldweaponsowned[i as usize] =
            g.g_game.players[g.st_stuff.plyr].weaponowned[i as usize];
        i += 1;
    }
    i = 0;
    while i < 3 {
        g.st_stuff.keyboxes[i as usize] = -1;
        i += 1;
    }
    STlib_init(g);
}
pub fn ST_createWidgets(g: &mut GameState) {
    let plr = g.g_game.players[g.st_stuff.plyr];
    let ready_ammo = g.d_items.weaponinfo[plr.readyweapon as usize].ammo as usize;
    STlib_initNum(
        &mut g.st_stuff.w_ready,
        ST_AMMOX,
        ST_AMMOY,
        StFont::Tall,
        StVal::Ammo(ready_ammo),
        StOn::StatusBar,
        ST_AMMOWIDTH,
    );
    g.st_stuff.w_ready.data = plr.readyweapon as i32;
    let tallpercent = g.st_stuff.tallpercent;
    STlib_initPercent(
        &mut g.st_stuff.w_health,
        ST_HEALTHX,
        ST_HEALTHY,
        StFont::Tall,
        StVal::Health,
        StOn::StatusBar,
        tallpercent,
    );
    let armsbg = g.st_stuff.armsbg;
    STlib_initBinIcon(
        &mut g.st_stuff.w_armsbg,
        ST_ARMSBGX,
        ST_ARMSBGY,
        armsbg,
        StVal::NotDeathmatch,
        StOn::StatusBar,
    );
    for i in 0..6usize {
        let ii = i as i32;
        STlib_initMultIcon(
            &mut g.st_stuff.w_arms[i],
            ST_ARMSX + ii % 3 * ST_ARMSXSPACE,
            ST_ARMSY + ii / 3 * ST_ARMSYSPACE,
            StFont::Arms(i),
            StVal::WeaponOwned(i + 1),
            StOn::ArmsOn,
        );
    }
    STlib_initNum(
        &mut g.st_stuff.w_frags,
        ST_FRAGSX,
        ST_FRAGSY,
        StFont::Tall,
        StVal::FragsCount,
        StOn::FragsOn,
        ST_FRAGSWIDTH,
    );
    STlib_initMultIcon(
        &mut g.st_stuff.w_faces,
        ST_FACESX,
        ST_FACESY,
        StFont::Faces,
        StVal::FaceIndex,
        StOn::StatusBar,
    );
    STlib_initPercent(
        &mut g.st_stuff.w_armor,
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
            &mut g.st_stuff.w_keyboxes[i],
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
            &mut g.st_stuff.w_ammo[i],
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
            &mut g.st_stuff.w_maxammo[i],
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
    if !g.st_stuff.st_stopped {
        ST_Stop(g);
    }
    ST_initData(g);
    ST_createWidgets(g);
    g.st_stuff.st_stopped = false;
}
pub fn ST_Stop(g: &mut GameState) {
    if g.st_stuff.st_stopped {
        return;
    }
    {
        let lump = g.st_stuff.lu_palette;
        let __a0 = W_LumpVec(g, lump);
        I_SetPaletteBytes(g, &__a0);
    };
    g.st_stuff.st_stopped = true;
}
pub fn ST_Init(g: &mut GameState) {
    ST_loadData(g);
    g.st_stuff.st_backing_screen = vec![0u8; (ST_WIDTH * ST_HEIGHT) as usize];
}
pub fn st_stuff_static_init(g: &mut GameState) {
    g.st_stuff.cheat_clev = cheatseq_t {
        sequence: *b"idclev\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: (::core::mem::size_of::<[i8; 7]>() as usize).wrapping_sub(1_usize),
        parameter_chars: 2,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
    g.st_stuff.cheat_mypos = cheatseq_t {
        sequence: *b"idmypos\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: (::core::mem::size_of::<[i8; 8]>() as usize).wrapping_sub(1_usize),
        parameter_chars: 0,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
    g.st_stuff.cheat_choppers = cheatseq_t {
        sequence: *b"idchoppers\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: (::core::mem::size_of::<[i8; 11]>() as usize).wrapping_sub(1_usize),
        parameter_chars: 0,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
    g.st_stuff.cheat_powerup = [
        cheatseq_t {
            sequence: *b"idbeholdv\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            sequence_len: (::core::mem::size_of::<[i8; 10]>() as usize).wrapping_sub(1_usize),
            parameter_chars: 0,
            chars_read: 0_usize,
            param_chars_read: 0,
            parameter_buf: *b"\0\0\0\0\0",
        },
        cheatseq_t {
            sequence: *b"idbeholds\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            sequence_len: (::core::mem::size_of::<[i8; 10]>() as usize).wrapping_sub(1_usize),
            parameter_chars: 0,
            chars_read: 0_usize,
            param_chars_read: 0,
            parameter_buf: *b"\0\0\0\0\0",
        },
        cheatseq_t {
            sequence: *b"idbeholdi\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            sequence_len: (::core::mem::size_of::<[i8; 10]>() as usize).wrapping_sub(1_usize),
            parameter_chars: 0,
            chars_read: 0_usize,
            param_chars_read: 0,
            parameter_buf: *b"\0\0\0\0\0",
        },
        cheatseq_t {
            sequence: *b"idbeholdr\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            sequence_len: (::core::mem::size_of::<[i8; 10]>() as usize).wrapping_sub(1_usize),
            parameter_chars: 0,
            chars_read: 0_usize,
            param_chars_read: 0,
            parameter_buf: *b"\0\0\0\0\0",
        },
        cheatseq_t {
            sequence: *b"idbeholda\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            sequence_len: (::core::mem::size_of::<[i8; 10]>() as usize).wrapping_sub(1_usize),
            parameter_chars: 0,
            chars_read: 0_usize,
            param_chars_read: 0,
            parameter_buf: *b"\0\0\0\0\0",
        },
        cheatseq_t {
            sequence: *b"idbeholdl\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            sequence_len: (::core::mem::size_of::<[i8; 10]>() as usize).wrapping_sub(1_usize),
            parameter_chars: 0,
            chars_read: 0_usize,
            param_chars_read: 0,
            parameter_buf: *b"\0\0\0\0\0",
        },
        cheatseq_t {
            sequence: *b"idbehold\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            sequence_len: (::core::mem::size_of::<[i8; 9]>() as usize).wrapping_sub(1_usize),
            parameter_chars: 0,
            chars_read: 0_usize,
            param_chars_read: 0,
            parameter_buf: *b"\0\0\0\0\0",
        },
    ];
    g.st_stuff.cheat_commercial_noclip = cheatseq_t {
        sequence: *b"idclip\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: (::core::mem::size_of::<[i8; 7]>() as usize).wrapping_sub(1_usize),
        parameter_chars: 0,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
    g.st_stuff.cheat_noclip = cheatseq_t {
        sequence: *b"idspispopd\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: (::core::mem::size_of::<[i8; 11]>() as usize).wrapping_sub(1_usize),
        parameter_chars: 0,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
    g.st_stuff.cheat_mus = cheatseq_t {
        sequence: *b"idmus\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: (::core::mem::size_of::<[i8; 6]>() as usize).wrapping_sub(1_usize),
        parameter_chars: 2,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
    g.st_stuff.cheat_ammo = cheatseq_t {
        sequence: *b"idkfa\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: (::core::mem::size_of::<[i8; 6]>() as usize).wrapping_sub(1_usize),
        parameter_chars: 0,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
    g.st_stuff.cheat_ammonokey = cheatseq_t {
        sequence: *b"idfa\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: (::core::mem::size_of::<[i8; 5]>() as usize).wrapping_sub(1_usize),
        parameter_chars: 0,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
    g.st_stuff.cheat_god = cheatseq_t {
        sequence: *b"iddqd\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: (::core::mem::size_of::<[i8; 6]>() as usize).wrapping_sub(1_usize),
        parameter_chars: 0,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
}

pub struct StStuffState {
    pub largeammo: i32,
    pub priority: i32,
    pub lastattackdown: i32,
    pub oldhealth: i32,
    pub lastcalc: i32,
    pub st_backing_screen: Vec<u8>,
    pub plyr: usize,
    pub st_firsttime: bool,
    pub lu_palette: i32,
    pub st_clock: u32,
    pub st_msgcounter: i32,
    pub st_chatstate: st_chatstateenum_t,
    pub st_gamestate: st_stateenum_t,
    pub st_statusbaron: bool,
    pub st_chat: bool,
    pub st_oldchat: bool,
    pub st_cursoron: bool,
    pub st_notdeathmatch: bool,
    pub st_armson: bool,
    pub st_fragson: bool,
    pub sbar: PatchH,
    pub tallnum: [PatchH; 10],
    pub tallpercent: PatchH,
    pub shortnum: [PatchH; 10],
    pub keys: [PatchH; 6],
    pub faces: [PatchH; 42],
    pub faceback: PatchH,
    pub armsbg: PatchH,
    pub arms: [[PatchH; 2]; 6],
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
    pub st_fragscount: i32,
    pub st_oldhealth: i32,
    pub oldweaponsowned: [bool; 9],
    pub st_facecount: i32,
    pub st_faceindex: i32,
    pub keyboxes: [i32; 3],
    pub st_randomnumber: i32,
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
    pub st_palette: i32,
    pub st_stopped: bool,
}
const ST_EMPTY_MULTI: st_multicon_t = st_multicon_t::new();
const ST_EMPTY_NUM: st_number_t = st_number_t::new();
impl StStuffState {
    pub const fn new() -> Self {
        Self {
            largeammo: 1994,
            priority: 0,
            lastattackdown: -1,
            oldhealth: -1,
            lastcalc: 0,
            st_backing_screen: Vec::new(),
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
