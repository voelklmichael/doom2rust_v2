//! Status bar: face, cheats and per-frame updates (C: st_stuff.c).
use crate::g_game::defered_init_new;
use crate::i_video::set_palette_bytes;
use crate::m_cheat::{check_cheat, get_param};
use crate::overlay::Overlay;
use crate::prelude::*;
use crate::sim::AsSim;
use crate::types::*;
use crate::w_wad::{w_patch, PatchH};

use crate::game::GameState;
use crate::m_random::random_2;
use crate::p_inter::give_power;
use crate::r_main::point_to_angle2;
use crate::s_sound::change_music;
use crate::st_lib::{
    init_bin_icon, init_mult_icon, init_num, init_percent, stlib_init, update_bin_icon,
    update_mult_icon, update_num, update_percent, StBinicon, StFont, StMulticon, StNumber, StOn,
    StPercent, StVal,
};
use crate::v_video::{copy_rect, restore_buffer, use_screen, v_draw_patch, Screen};
use crate::w_wad::{get_num_for_name, lump_vec};
pub fn refresh_background(g: &mut Overlay) {
    if g.ui.status_bar.st_statusbaron {
        use_screen(g, Screen::StBacking);
        v_draw_patch(g, ST_X, 0, g.ui.status_bar.sbar);
        if g.rules.netgame {
            v_draw_patch(g, ST_FX, 0, g.ui.status_bar.faceback);
        }
        restore_buffer(g);
        copy_rect(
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
pub fn st_responder(g: &mut GameState, ev: &Event) -> bool {
    let _i: i32;
    if *ev == Event::AutomapEntered {
        g.ui.status_bar.st_gamestate = StStateenum::AutomapState;
        g.ui.status_bar.st_firsttime = true;
    } else if let Event::KeyDown { typed, .. } = *ev {
        if !g.rules.netgame && g.rules.gameskill != Skill::Nightmare {
            if check_cheat(&mut g.ui.status_bar.cheat_god, typed) {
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
                    g.world.roster.players[g.ui.status_bar.plyr].health = DEH_GOD_MODE_HEALTH;
                    g.world.roster.players[g.ui.status_bar.plyr].message =
                        Some("Degreelessness Mode On");
                } else {
                    g.world.roster.players[g.ui.status_bar.plyr].message =
                        Some("Degreelessness Mode Off");
                }
            } else if check_cheat(&mut g.ui.status_bar.cheat_ammonokey, typed) {
                g.world.roster.players[g.ui.status_bar.plyr].armorpoints = DEH_IDFA_ARMOR;
                g.world.roster.players[g.ui.status_bar.plyr].armortype = DEH_IDFA_ARMOR_CLASS;
                for i in 0..WEAPON_COUNT {
                    g.world.roster.players[g.ui.status_bar.plyr].weaponowned[i] = true;
                }
                for i in 0..AMMO_COUNT {
                    g.world.roster.players[g.ui.status_bar.plyr].ammo[i] =
                        g.world.roster.players[g.ui.status_bar.plyr].maxammo[i];
                }
                g.world.roster.players[g.ui.status_bar.plyr].message = Some("Ammo (no keys) Added");
            } else if check_cheat(&mut g.ui.status_bar.cheat_ammo, typed) {
                g.world.roster.players[g.ui.status_bar.plyr].armorpoints = DEH_IDKFA_ARMOR;
                g.world.roster.players[g.ui.status_bar.plyr].armortype = DEH_IDKFA_ARMOR_CLASS;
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
            } else if check_cheat(&mut g.ui.status_bar.cheat_mus, typed) {
                let mut buf: [u8; 3] = [0; 3];
                let musnum: usize;
                g.world.roster.players[g.ui.status_bar.plyr].message = Some("Music Change");
                get_param(&g.ui.status_bar.cheat_mus, &mut buf);
                if g.doomstat.gamemode == GameMode::Commercial
                    || g.doomstat.gameversion < GameVersion::Ultimate
                {
                    let number = (buf[0] as i32 - '0' as i32) * 10 + buf[1] as i32 - '0' as i32;
                    // other characters give numbers that wrap to an invalid track
                    musnum = MUS_RUNNIN.wrapping_add((number - 1) as usize);
                    if number > 35 {
                        g.world.roster.players[g.ui.status_bar.plyr].message =
                            Some("IMPOSSIBLE SELECTION");
                    } else {
                        change_music(g, musnum, true);
                    }
                } else {
                    let number = (buf[0] as i32 - '1' as i32) * 9 + buf[1] as i32 - '1' as i32;
                    musnum = MUS_E1M1.wrapping_add(number as usize);
                    if number > 31 {
                        g.world.roster.players[g.ui.status_bar.plyr].message =
                            Some("IMPOSSIBLE SELECTION");
                    } else {
                        change_music(g, musnum, true);
                    }
                }
            } else if (if g.doomstat.gamemission == GameMission::PackChex {
                GameMission::Doom
            } else if g.doomstat.gamemission == GameMission::PackHacx {
                GameMission::Doom2
            } else {
                g.doomstat.gamemission
            }) == GameMission::Doom
                && check_cheat(&mut g.ui.status_bar.cheat_noclip, typed)
                || (if g.doomstat.gamemission == GameMission::PackChex {
                    GameMission::Doom
                } else if g.doomstat.gamemission == GameMission::PackHacx {
                    GameMission::Doom2
                } else {
                    g.doomstat.gamemission
                }) != GameMission::Doom
                    && check_cheat(&mut g.ui.status_bar.cheat_commercial_noclip, typed)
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
            const POWERS: [PowerType; 6] = [
                PowerType::Invulnerability,
                PowerType::Strength,
                PowerType::Invisibility,
                PowerType::Ironfeet,
                PowerType::Allmap,
                PowerType::Infrared,
            ];
            for (i, &power) in POWERS.iter().enumerate() {
                if check_cheat(&mut g.ui.status_bar.cheat_powerup[i], typed) {
                    if g.world.roster.players[g.ui.status_bar.plyr].powers[power] == 0 {
                        let player = PlayerRef::from_index(g.ui.status_bar.plyr);
                        give_power(&mut g.sim(), player, power);
                    } else if power != PowerType::Strength {
                        g.world.roster.players[g.ui.status_bar.plyr].powers[power] = 1;
                    } else {
                        g.world.roster.players[g.ui.status_bar.plyr].powers[power] = 0;
                    }
                    g.world.roster.players[g.ui.status_bar.plyr].message = Some("Power-up Toggled");
                }
            }
            if check_cheat(&mut g.ui.status_bar.cheat_powerup[6_usize], typed) {
                g.world.roster.players[g.ui.status_bar.plyr].message =
                    Some("inVuln, Str, Inviso, Rad, Allmap, or Lite-amp");
            } else if check_cheat(&mut g.ui.status_bar.cheat_choppers, typed) {
                g.world.roster.players[g.ui.status_bar.plyr].weaponowned[WeaponType::Chainsaw] =
                    true;
                g.world.roster.players[g.ui.status_bar.plyr].powers[PowerType::Invulnerability] = 1;
                g.world.roster.players[g.ui.status_bar.plyr].message =
                    Some("... doesn't suck - GM");
            } else if check_cheat(&mut g.ui.status_bar.cheat_mypos, typed) {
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
        if !g.rules.netgame && check_cheat(&mut g.ui.status_bar.cheat_clev, typed) {
            let mut buf_1: [u8; 3] = [0; 3];
            let mut epsd: i32;
            let map: i32;
            get_param(&g.ui.status_bar.cheat_clev, &mut buf_1);
            if g.doomstat.gamemode == GameMode::Commercial {
                epsd = 1;
                map =
                    (buf_1[0_usize] as i32 - '0' as i32) * 10 + buf_1[1_usize] as i32 - '0' as i32;
            } else {
                epsd = buf_1[0_usize] as i32 - '0' as i32;
                map = buf_1[1_usize] as i32 - '0' as i32;
            }
            if g.doomstat.gameversion == GameVersion::Chex {
                epsd = 1;
            }
            if epsd < 1 {
                return false;
            }
            if map < 1 {
                return false;
            }
            if g.doomstat.gamemode == GameMode::Retail && (epsd > 4 || map > 9) {
                return false;
            }
            if g.doomstat.gamemode == GameMode::Registered && (epsd > 3 || map > 9) {
                return false;
            }
            if g.doomstat.gamemode == GameMode::Shareware && (epsd > 1 || map > 9) {
                return false;
            }
            if g.doomstat.gamemode == GameMode::Commercial && (epsd > 1 || map > 40) {
                return false;
            }
            g.world.roster.players[g.ui.status_bar.plyr].message = Some("Changing Level...");
            defered_init_new(g, g.rules.gameskill, epsd as usize, map as usize);
        }
    }
    false
}
pub fn calc_pain_offset(g: &mut Overlay) -> i32 {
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
pub fn update_face_widget(g: &mut Overlay) {
    let i: i32;
    if g.ui.status_bar.priority < 10 && g.world.roster.players[g.ui.status_bar.plyr].health == 0 {
        g.ui.status_bar.priority = 9;
        g.ui.status_bar.st_faceindex = ST_DEADFACE;
        g.ui.status_bar.st_facecount = 1;
    }
    if g.ui.status_bar.priority < 9 && g.world.roster.players[g.ui.status_bar.plyr].bonuscount != 0
    {
        let mut doevilgrin: bool = false;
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
            g.ui.status_bar.st_faceindex = calc_pain_offset(g) + ST_EVILGRINOFFSET;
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
            g.ui.status_bar.st_faceindex = calc_pain_offset(g) + ST_OUCHOFFSET;
        } else {
            let diffang: Angle;
            let badguyangle: Angle = point_to_angle2(
                g.world
                    .thinkers
                    .mobj(g.world.roster.players[g.ui.status_bar.plyr].mo)
                    .x,
                g.world
                    .thinkers
                    .mobj(g.world.roster.players[g.ui.status_bar.plyr].mo)
                    .y,
                g.world
                    .thinkers
                    .mobj(g.world.roster.players[g.ui.status_bar.plyr].attacker)
                    .x,
                g.world
                    .thinkers
                    .mobj(g.world.roster.players[g.ui.status_bar.plyr].attacker)
                    .y,
            );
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
            g.ui.status_bar.st_faceindex = calc_pain_offset(g);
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
            g.ui.status_bar.st_faceindex = calc_pain_offset(g) + ST_OUCHOFFSET;
        } else {
            g.ui.status_bar.priority = 6;
            g.ui.status_bar.st_facecount = ST_TURNCOUNT;
            g.ui.status_bar.st_faceindex = calc_pain_offset(g) + ST_RAMPAGEOFFSET;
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
                    g.ui.status_bar.st_faceindex = calc_pain_offset(g) + ST_RAMPAGEOFFSET;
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
            || g.world.roster.players[g.ui.status_bar.plyr].powers[PowerType::Invulnerability] != 0)
    {
        g.ui.status_bar.priority = 4;
        g.ui.status_bar.st_faceindex = ST_GODFACE;
        g.ui.status_bar.st_facecount = 1;
    }
    if g.ui.status_bar.st_facecount == 0 {
        g.ui.status_bar.st_faceindex = calc_pain_offset(g) + g.ui.status_bar.st_randomnumber % 3;
        g.ui.status_bar.st_facecount = ST_STRAIGHTFACECOUNT;
        g.ui.status_bar.priority = 0;
    }
    g.ui.status_bar.st_facecount -= 1;
}
pub fn update_widgets(g: &mut Overlay) {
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
    update_face_widget(g);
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
pub fn st_ticker(g: &mut Overlay) {
    g.ui.status_bar.st_clock = g.ui.status_bar.st_clock.wrapping_add(1);
    g.ui.status_bar.st_randomnumber = random_2(g.m_random);
    update_widgets(g);
    g.ui.status_bar.st_oldhealth = g.world.roster.players[g.ui.status_bar.plyr].health;
}
pub fn do_palette_stuff(g: &mut Overlay) {
    let mut palette: i32;
    let _pal: *mut Byte = ::core::ptr::null_mut::<Byte>();
    let mut cnt: i32 = g.world.roster.players[g.ui.status_bar.plyr].damagecount;
    if g.world.roster.players[g.ui.status_bar.plyr].powers[PowerType::Strength] != 0 {
        let bzc: i32 =
            12 - (g.world.roster.players[g.ui.status_bar.plyr].powers[PowerType::Strength] >> 6);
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
    } else if g.world.roster.players[g.ui.status_bar.plyr].powers[PowerType::Ironfeet] > 4 * 32
        || g.world.roster.players[g.ui.status_bar.plyr].powers[PowerType::Ironfeet] & 8 != 0
    {
        palette = RADIATIONPAL;
    } else {
        palette = 0;
    }
    if g.doomstat.gameversion == GameVersion::Chex
        && (STARTREDPALS..STARTREDPALS + NUMREDPALS).contains(&palette)
    {
        palette = RADIATIONPAL;
    }
    if palette != g.ui.status_bar.st_palette {
        g.ui.status_bar.st_palette = palette;
        let lump = g.ui.status_bar.lu_palette;
        let all = lump_vec(g.w_wad, lump);
        let at = (palette * 768) as usize;
        set_palette_bytes(g.i_video, &all[at..at + 768]);
    }
}
pub fn draw_widgets(g: &mut Overlay, refresh: bool) {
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
            g.ui.status_bar.$($place)+ = update_num(g, w);
        }};
    }
    upd_num!(w_ready);
    for i in 0..4usize {
        upd_num!(w_ammo[i]);
        upd_num!(w_maxammo[i]);
    }
    let w = g.ui.status_bar.w_health;
    g.ui.status_bar.w_health = update_percent(g, w, refresh as i32);
    let w = g.ui.status_bar.w_armor;
    g.ui.status_bar.w_armor = update_percent(g, w, refresh as i32);
    upd!(update_bin_icon, w_armsbg);
    for i in 0..6usize {
        upd!(update_mult_icon, w_arms[i]);
    }
    upd!(update_mult_icon, w_faces);
    for i in 0..3usize {
        upd!(update_mult_icon, w_keyboxes[i]);
    }
    upd_num!(w_frags);
}
pub fn do_refresh(g: &mut Overlay) {
    g.ui.status_bar.st_firsttime = false;
    refresh_background(g);
    draw_widgets(g, true);
}
pub fn diff_draw(g: &mut Overlay) {
    draw_widgets(g, false);
}
pub fn st_drawer(g: &mut Overlay, fullscreen: bool, refresh: bool) {
    g.ui.status_bar.st_statusbaron = !fullscreen || g.ui.automap.automapactive;
    g.ui.status_bar.st_firsttime = g.ui.status_bar.st_firsttime || refresh;
    do_palette_stuff(g);
    if g.ui.status_bar.st_firsttime {
        do_refresh(g);
    } else {
        diff_draw(g);
    };
}
fn load_unload_graphics(g: &mut Overlay) {
    for i in 0..10 {
        let namebuf_s: String = ::alloc::format!("STTNUM{}", i);
        g.ui.status_bar.tallnum[i as usize] = w_patch(g.w_wad, &namebuf_s);
        let namebuf_s: String = ::alloc::format!("STYSNUM{}", i);
        g.ui.status_bar.shortnum[i as usize] = w_patch(g.w_wad, &namebuf_s);
    }
    g.ui.status_bar.tallpercent = w_patch(g.w_wad, "STTPRCNT");
    for i in 0..CARD_COUNT {
        let namebuf_s: String = ::alloc::format!("STKEYS{}", i);
        g.ui.status_bar.keys[i] = w_patch(g.w_wad, &namebuf_s);
    }
    g.ui.status_bar.armsbg = w_patch(g.w_wad, "STARMS");
    for i in 0..6 {
        let namebuf_s: String = ::alloc::format!("STGNUM{}", i + 2);
        g.ui.status_bar.arms[i as usize][0] = w_patch(g.w_wad, &namebuf_s);
        g.ui.status_bar.arms[i as usize][1_usize] = g.ui.status_bar.shortnum[(i + 2) as usize];
    }
    let namebuf_s: String = ::alloc::format!("STFB{}", g.rules.consoleplayer);
    g.ui.status_bar.faceback = w_patch(g.w_wad, &namebuf_s);
    g.ui.status_bar.sbar = w_patch(g.w_wad, "STBAR");
    let mut facenum: i32 = 0;
    for i in 0..ST_NUMPAINFACES {
        for j in 0..ST_NUMSTRAIGHTFACES {
            let namebuf_s: String = ::alloc::format!("STFST{}{}", i, j);
            g.ui.status_bar.faces[facenum as usize] = w_patch(g.w_wad, &namebuf_s);
            facenum += 1;
        }
        let namebuf_s: String = ::alloc::format!("STFTR{}0", i);
        g.ui.status_bar.faces[facenum as usize] = w_patch(g.w_wad, &namebuf_s);
        facenum += 1;
        let namebuf_s: String = ::alloc::format!("STFTL{}0", i);
        g.ui.status_bar.faces[facenum as usize] = w_patch(g.w_wad, &namebuf_s);
        facenum += 1;
        let namebuf_s: String = ::alloc::format!("STFOUCH{}", i);
        g.ui.status_bar.faces[facenum as usize] = w_patch(g.w_wad, &namebuf_s);
        facenum += 1;
        let namebuf_s: String = ::alloc::format!("STFEVL{}", i);
        g.ui.status_bar.faces[facenum as usize] = w_patch(g.w_wad, &namebuf_s);
        facenum += 1;
        let namebuf_s: String = ::alloc::format!("STFKILL{}", i);
        g.ui.status_bar.faces[facenum as usize] = w_patch(g.w_wad, &namebuf_s);
        facenum += 1;
    }
    g.ui.status_bar.faces[facenum as usize] = w_patch(g.w_wad, "STFGOD0");
    facenum += 1;
    g.ui.status_bar.faces[facenum as usize] = w_patch(g.w_wad, "STFDEAD0");
}
pub fn load_graphics(g: &mut Overlay) {
    load_unload_graphics(g);
}
pub fn st_load_data(g: &mut Overlay) {
    g.ui.status_bar.lu_palette = get_num_for_name(g.w_wad, "PLAYPAL");
    load_graphics(g);
}
pub fn st_init_data(g: &mut Overlay) {
    g.ui.status_bar.st_firsttime = true;
    g.ui.status_bar.plyr = g.rules.consoleplayer;
    g.ui.status_bar.st_clock = 0_u32;
    g.ui.status_bar.st_chatstate = StChatstateenum::State;
    g.ui.status_bar.st_gamestate = StStateenum::FirstPersonState;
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
    stlib_init(g);
}
pub fn create_widgets(g: &mut Overlay) {
    let plr = g.world.roster.players[g.ui.status_bar.plyr];
    let ready_ammo = crate::d_items::WEAPONINFO[plr.readyweapon].ammo as usize;
    init_num(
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
    init_percent(
        &mut g.ui.status_bar.w_health,
        ST_HEALTHX,
        ST_HEALTHY,
        StFont::Tall,
        StVal::Health,
        StOn::StatusBar,
        tallpercent,
    );
    let armsbg = g.ui.status_bar.armsbg;
    init_bin_icon(
        &mut g.ui.status_bar.w_armsbg,
        ST_ARMSBGX,
        ST_ARMSBGY,
        armsbg,
        StVal::NotDeathmatch,
        StOn::StatusBar,
    );
    for (i, w) in g.ui.status_bar.w_arms.iter_mut().enumerate().take(6) {
        let ii = i as i32;
        init_mult_icon(
            w,
            ST_ARMSX + ii % 3 * ST_ARMSXSPACE,
            ST_ARMSY + ii / 3 * ST_ARMSYSPACE,
            StFont::Arms(i),
            StVal::WeaponOwned(i + 1),
            StOn::ArmsOn,
        );
    }
    init_num(
        &mut g.ui.status_bar.w_frags,
        ST_FRAGSX,
        ST_FRAGSY,
        StFont::Tall,
        StVal::FragsCount,
        StOn::FragsOn,
        ST_FRAGSWIDTH,
    );
    init_mult_icon(
        &mut g.ui.status_bar.w_faces,
        ST_FACESX,
        ST_FACESY,
        StFont::Faces,
        StVal::FaceIndex,
        StOn::StatusBar,
    );
    init_percent(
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
        init_mult_icon(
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
        init_num(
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
        init_num(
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
pub fn st_start(g: &mut Overlay) {
    if !g.ui.status_bar.st_stopped {
        st_stop(g);
    }
    st_init_data(g);
    create_widgets(g);
    g.ui.status_bar.st_stopped = false;
}
pub fn st_stop(g: &mut Overlay) {
    if g.ui.status_bar.st_stopped {
        return;
    }
    {
        let lump = g.ui.status_bar.lu_palette;
        let palette = lump_vec(g.w_wad, lump);
        set_palette_bytes(g.i_video, &palette);
    };
    g.ui.status_bar.st_stopped = true;
}
pub fn st_init(g: &mut Overlay) {
    st_load_data(g);
    g.v_video.status_bar_backing = vec![0u8; (ST_WIDTH * ST_HEIGHT) as usize];
}
pub fn st_stuff_static_init(g: &mut Overlay) {
    g.ui.status_bar.cheat_clev = Cheatseq {
        sequence: *b"idclev\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: ::core::mem::size_of::<[i8; 7]>().wrapping_sub(1_usize),
        parameter_chars: 2,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
    g.ui.status_bar.cheat_mypos = Cheatseq {
        sequence: *b"idmypos\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: ::core::mem::size_of::<[i8; 8]>().wrapping_sub(1_usize),
        parameter_chars: 0,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
    g.ui.status_bar.cheat_choppers = Cheatseq {
        sequence: *b"idchoppers\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: ::core::mem::size_of::<[i8; 11]>().wrapping_sub(1_usize),
        parameter_chars: 0,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
    g.ui.status_bar.cheat_powerup = [
        Cheatseq {
            sequence: *b"idbeholdv\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            sequence_len: ::core::mem::size_of::<[i8; 10]>().wrapping_sub(1_usize),
            parameter_chars: 0,
            chars_read: 0_usize,
            param_chars_read: 0,
            parameter_buf: *b"\0\0\0\0\0",
        },
        Cheatseq {
            sequence: *b"idbeholds\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            sequence_len: ::core::mem::size_of::<[i8; 10]>().wrapping_sub(1_usize),
            parameter_chars: 0,
            chars_read: 0_usize,
            param_chars_read: 0,
            parameter_buf: *b"\0\0\0\0\0",
        },
        Cheatseq {
            sequence: *b"idbeholdi\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            sequence_len: ::core::mem::size_of::<[i8; 10]>().wrapping_sub(1_usize),
            parameter_chars: 0,
            chars_read: 0_usize,
            param_chars_read: 0,
            parameter_buf: *b"\0\0\0\0\0",
        },
        Cheatseq {
            sequence: *b"idbeholdr\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            sequence_len: ::core::mem::size_of::<[i8; 10]>().wrapping_sub(1_usize),
            parameter_chars: 0,
            chars_read: 0_usize,
            param_chars_read: 0,
            parameter_buf: *b"\0\0\0\0\0",
        },
        Cheatseq {
            sequence: *b"idbeholda\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            sequence_len: ::core::mem::size_of::<[i8; 10]>().wrapping_sub(1_usize),
            parameter_chars: 0,
            chars_read: 0_usize,
            param_chars_read: 0,
            parameter_buf: *b"\0\0\0\0\0",
        },
        Cheatseq {
            sequence: *b"idbeholdl\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            sequence_len: ::core::mem::size_of::<[i8; 10]>().wrapping_sub(1_usize),
            parameter_chars: 0,
            chars_read: 0_usize,
            param_chars_read: 0,
            parameter_buf: *b"\0\0\0\0\0",
        },
        Cheatseq {
            sequence: *b"idbehold\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            sequence_len: ::core::mem::size_of::<[i8; 9]>().wrapping_sub(1_usize),
            parameter_chars: 0,
            chars_read: 0_usize,
            param_chars_read: 0,
            parameter_buf: *b"\0\0\0\0\0",
        },
    ];
    g.ui.status_bar.cheat_commercial_noclip = Cheatseq {
        sequence: *b"idclip\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: ::core::mem::size_of::<[i8; 7]>().wrapping_sub(1_usize),
        parameter_chars: 0,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
    g.ui.status_bar.cheat_noclip = Cheatseq {
        sequence: *b"idspispopd\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: ::core::mem::size_of::<[i8; 11]>().wrapping_sub(1_usize),
        parameter_chars: 0,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
    g.ui.status_bar.cheat_mus = Cheatseq {
        sequence: *b"idmus\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: ::core::mem::size_of::<[i8; 6]>().wrapping_sub(1_usize),
        parameter_chars: 2,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
    g.ui.status_bar.cheat_ammo = Cheatseq {
        sequence: *b"idkfa\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: ::core::mem::size_of::<[i8; 6]>().wrapping_sub(1_usize),
        parameter_chars: 0,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
    g.ui.status_bar.cheat_ammonokey = Cheatseq {
        sequence: *b"idfa\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: ::core::mem::size_of::<[i8; 5]>().wrapping_sub(1_usize),
        parameter_chars: 0,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
    g.ui.status_bar.cheat_god = Cheatseq {
        sequence: *b"iddqd\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: ::core::mem::size_of::<[i8; 6]>().wrapping_sub(1_usize),
        parameter_chars: 0,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
}

pub struct StatusBarState {
    priority: i32,
    lastattackdown: i32,
    oldhealth: i32,
    lastcalc: i32,
    pub plyr: usize,
    st_firsttime: bool,
    lu_palette: i32,
    st_clock: u32,
    st_msgcounter: i32,
    st_chatstate: StChatstateenum,
    st_gamestate: StStateenum,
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
    w_ready: StNumber,
    w_frags: StNumber,
    w_health: StPercent,
    w_armsbg: StBinicon,
    w_arms: [StMulticon; 6],
    w_faces: StMulticon,
    w_keyboxes: [StMulticon; 3],
    w_armor: StPercent,
    w_ammo: [StNumber; 4],
    w_maxammo: [StNumber; 4],
    pub st_fragscount: i32,
    st_oldhealth: i32,
    oldweaponsowned: [bool; 9],
    st_facecount: i32,
    pub st_faceindex: i32,
    pub keyboxes: [i32; 3],
    st_randomnumber: i32,
    cheat_mus: Cheatseq,
    cheat_god: Cheatseq,
    cheat_ammo: Cheatseq,
    cheat_ammonokey: Cheatseq,
    cheat_noclip: Cheatseq,
    cheat_commercial_noclip: Cheatseq,
    cheat_powerup: [Cheatseq; 7],
    cheat_choppers: Cheatseq,
    cheat_clev: Cheatseq,
    cheat_mypos: Cheatseq,
    st_palette: i32,
    st_stopped: bool,
}
const ST_EMPTY_MULTI: StMulticon = StMulticon::new();
const ST_EMPTY_NUM: StNumber = StNumber::new();
impl StatusBarState {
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
            st_chatstate: StChatstateenum::State,
            st_gamestate: StStateenum::AutomapState,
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
            w_ready: StNumber::new(),
            w_frags: StNumber::new(),
            w_health: StPercent::new(),
            w_armsbg: StBinicon::new(),
            w_arms: [ST_EMPTY_MULTI; 6],
            w_faces: StMulticon::new(),
            w_keyboxes: [ST_EMPTY_MULTI; 3],
            w_armor: StPercent::new(),
            w_ammo: [ST_EMPTY_NUM; 4],
            w_maxammo: [ST_EMPTY_NUM; 4],
            st_fragscount: 0,
            st_oldhealth: -1,
            oldweaponsowned: [false; 9],
            st_facecount: 0,
            st_faceindex: 0,
            keyboxes: [0; 3],
            st_randomnumber: 0,
            cheat_mus: Cheatseq {
                sequence: [0; 25],
                sequence_len: 0,
                parameter_chars: 0,
                chars_read: 0,
                param_chars_read: 0,
                parameter_buf: [0; 5],
            },
            cheat_god: Cheatseq {
                sequence: [0; 25],
                sequence_len: 0,
                parameter_chars: 0,
                chars_read: 0,
                param_chars_read: 0,
                parameter_buf: [0; 5],
            },
            cheat_ammo: Cheatseq {
                sequence: [0; 25],
                sequence_len: 0,
                parameter_chars: 0,
                chars_read: 0,
                param_chars_read: 0,
                parameter_buf: [0; 5],
            },
            cheat_ammonokey: Cheatseq {
                sequence: [0; 25],
                sequence_len: 0,
                parameter_chars: 0,
                chars_read: 0,
                param_chars_read: 0,
                parameter_buf: [0; 5],
            },
            cheat_noclip: Cheatseq {
                sequence: [0; 25],
                sequence_len: 0,
                parameter_chars: 0,
                chars_read: 0,
                param_chars_read: 0,
                parameter_buf: [0; 5],
            },
            cheat_commercial_noclip: Cheatseq {
                sequence: [0; 25],
                sequence_len: 0,
                parameter_chars: 0,
                chars_read: 0,
                param_chars_read: 0,
                parameter_buf: [0; 5],
            },
            cheat_powerup: [Cheatseq {
                sequence: [0; 25],
                sequence_len: 0,
                parameter_chars: 0,
                chars_read: 0,
                param_chars_read: 0,
                parameter_buf: [0; 5],
            }; 7],
            cheat_choppers: Cheatseq {
                sequence: [0; 25],
                sequence_len: 0,
                parameter_chars: 0,
                chars_read: 0,
                param_chars_read: 0,
                parameter_buf: [0; 5],
            },
            cheat_clev: Cheatseq {
                sequence: [0; 25],
                sequence_len: 0,
                parameter_chars: 0,
                chars_read: 0,
                param_chars_read: 0,
                parameter_buf: [0; 5],
            },
            cheat_mypos: Cheatseq {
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

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum StStateenum {
    AutomapState = 0,
    FirstPersonState = 1,
}
impl StStateenum {}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum StChatstateenum {
    State = 0,
}
impl StChatstateenum {}
pub const DEH_DEFAULT_GOD_MODE_HEALTH: i32 = 100;
pub const DEH_DEFAULT_IDFA_ARMOR: i32 = 200;
pub const DEH_DEFAULT_IDFA_ARMOR_CLASS: i32 = 2;
pub const DEH_DEFAULT_IDKFA_ARMOR: i32 = 200;
pub const DEH_DEFAULT_IDKFA_ARMOR_CLASS: i32 = 2;
pub const DEH_GOD_MODE_HEALTH: i32 = DEH_DEFAULT_GOD_MODE_HEALTH;
pub const DEH_IDFA_ARMOR: i32 = DEH_DEFAULT_IDFA_ARMOR;
pub const DEH_IDFA_ARMOR_CLASS: i32 = DEH_DEFAULT_IDFA_ARMOR_CLASS;
pub const DEH_IDKFA_ARMOR: i32 = DEH_DEFAULT_IDKFA_ARMOR;
pub const DEH_IDKFA_ARMOR_CLASS: i32 = DEH_DEFAULT_IDKFA_ARMOR_CLASS;
pub const ST_WIDTH: i32 = SCREENWIDTH;
pub const STARTREDPALS: i32 = 1;
pub const STARTBONUSPALS: i32 = 9;
pub const NUMREDPALS: i32 = 8;
pub const NUMBONUSPALS: i32 = 4;
pub const RADIATIONPAL: i32 = 13;
pub const ST_X: i32 = 0;
pub const ST_FX: i32 = 143;
pub const ST_NUMPAINFACES: i32 = 5;
pub const ST_NUMSTRAIGHTFACES: i32 = 3;
pub const ST_NUMTURNFACES: i32 = 2;
pub const ST_NUMSPECIALFACES: i32 = 3;
pub const ST_FACESTRIDE: i32 = ST_NUMSTRAIGHTFACES + ST_NUMTURNFACES + ST_NUMSPECIALFACES;
pub const ST_TURNOFFSET: i32 = 3;
pub const ST_OUCHOFFSET: i32 = ST_TURNOFFSET + ST_NUMTURNFACES;
pub const ST_EVILGRINOFFSET: i32 = ST_OUCHOFFSET + 1;
pub const ST_RAMPAGEOFFSET: i32 = ST_EVILGRINOFFSET + 1;
pub const ST_GODFACE: i32 = ST_NUMPAINFACES * ST_FACESTRIDE;
pub const ST_DEADFACE: i32 = ST_GODFACE + 1;
pub const ST_FACESX: i32 = 143;
pub const ST_FACESY: i32 = 168;
pub const ST_EVILGRINCOUNT: i32 = 2 * TICRATE;
pub const ST_STRAIGHTFACECOUNT: i32 = TICRATE / 2;
pub const ST_TURNCOUNT: i32 = TICRATE;
pub const ST_RAMPAGEDELAY: i32 = 2 * TICRATE;
pub const ST_MUCHPAIN: i32 = 20;
pub const ST_AMMOWIDTH: i32 = 3;
pub const ST_AMMOX: i32 = 44;
pub const ST_AMMOY: i32 = 171;
pub const ST_HEALTHX: i32 = 90;
pub const ST_HEALTHY: i32 = 171;
pub const ST_ARMSX: i32 = 111;
pub const ST_ARMSY: i32 = 172;
pub const ST_ARMSBGX: i32 = 104;
pub const ST_ARMSBGY: i32 = 168;
pub const ST_ARMSXSPACE: i32 = 12;
pub const ST_ARMSYSPACE: i32 = 10;
pub const ST_FRAGSX: i32 = 138;
pub const ST_FRAGSY: i32 = 171;
pub const ST_FRAGSWIDTH: i32 = 2;
pub const ST_ARMORX: i32 = 221;
pub const ST_ARMORY: i32 = 171;
pub const ST_KEY0X: i32 = 239;
pub const ST_KEY0Y: i32 = 171;
pub const ST_KEY1X: i32 = 239;
pub const ST_KEY1Y: i32 = 181;
pub const ST_KEY2X: i32 = 239;
pub const ST_KEY2Y: i32 = 191;
pub const ST_AMMO0WIDTH: i32 = 3;
pub const ST_AMMO0X: i32 = 288;
pub const ST_AMMO0Y: i32 = 173;
pub const ST_AMMO1WIDTH: i32 = ST_AMMO0WIDTH;
pub const ST_AMMO1X: i32 = 288;
pub const ST_AMMO1Y: i32 = 179;
pub const ST_AMMO2WIDTH: i32 = ST_AMMO0WIDTH;
pub const ST_AMMO2X: i32 = 288;
pub const ST_AMMO2Y: i32 = 191;
pub const ST_AMMO3WIDTH: i32 = ST_AMMO0WIDTH;
pub const ST_AMMO3X: i32 = 288;
pub const ST_AMMO3Y: i32 = 185;
pub const ST_MAXAMMO0WIDTH: i32 = 3;
pub const ST_MAXAMMO0X: i32 = 314;
pub const ST_MAXAMMO0Y: i32 = 173;
pub const ST_MAXAMMO1WIDTH: i32 = ST_MAXAMMO0WIDTH;
pub const ST_MAXAMMO1X: i32 = 314;
pub const ST_MAXAMMO1Y: i32 = 179;
pub const ST_MAXAMMO2WIDTH: i32 = ST_MAXAMMO0WIDTH;
pub const ST_MAXAMMO2X: i32 = 314;
pub const ST_MAXAMMO2Y: i32 = 191;
pub const ST_MAXAMMO3WIDTH: i32 = ST_MAXAMMO0WIDTH;
pub const ST_MAXAMMO3X: i32 = 314;
pub const ST_MAXAMMO3Y: i32 = 185;
