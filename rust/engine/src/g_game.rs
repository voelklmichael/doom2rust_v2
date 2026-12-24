//! Game flow: new game, level transitions, demos, save/load and player input (C: g_game.c).
use crate::am_map::{am_responder, am_stop, am_ticker};
use crate::d_main::{advance_demo, page_ticker};
use crate::f_finale::{f_responder, f_ticker, start_finale};
use crate::game::GameState;
use crate::hu_stuff::{dequeue_chat_char, hu_responder, hu_ticker};
use crate::i_system::{i_error, i_quit};
use crate::i_timer::get_time;
use crate::m_controls::KEY_WEAPONS;
use crate::m_menu::start_control_panel;
use crate::m_misc::{m_write_file, temp_file};
use crate::m_random::{clear_random, p_random};
use crate::p_map::check_position;
use crate::p_mobj::{remove_mobj, spawn_mobj, spawn_player};
use crate::p_setup::setup_level;
use crate::p_tick::p_ticker;
use crate::prelude::*;
use crate::r_data::{flat_num_for_name, texture_num_for_name};
use crate::r_draw::fill_back_screen;
use crate::r_main::execute_set_view_size;
use crate::roster::RosterState;
use crate::s_sound::{pause_sound, resume_sound, s_start_sound, SoundOrigin};
use crate::savegame::{self, save_game_file, temp_save_game_file};
use crate::sim::AsSim;
use crate::st_stuff::{st_responder, st_ticker};
use crate::types::MobjRef;
use crate::types::SubsectorRef;
use crate::types::*;
use crate::v_video::v_screen_shot;
use crate::wi_stuff::{wi_end, wi_start, wi_ticker};
fn weapon_selectable(
    doomstat: &crate::doomstat::DoomstatState,
    roster: &crate::roster::RosterState,
    rules: &crate::rules::GameRules,
    weapon: WeaponType,
) -> bool {
    if weapon == WeaponType::Supershotgun
        && (if doomstat.gamemission == GameMission::PackChex {
            GameMission::Doom
        } else if doomstat.gamemission == GameMission::PackHacx {
            GameMission::Doom2
        } else {
            doomstat.gamemission
        }) == GameMission::Doom
    {
        return false;
    }
    if (weapon == WeaponType::Plasma || weapon == WeaponType::Bfg)
        && doomstat.gamemission == GameMission::Doom
        && doomstat.gamemode == GameMode::Shareware
    {
        return false;
    }
    if !roster.players[rules.consoleplayer].weaponowned[weapon] {
        return false;
    }
    if weapon == WeaponType::Fist
        && roster.players[rules.consoleplayer].weaponowned[WeaponType::Chainsaw]
        && roster.players[rules.consoleplayer].powers[PowerType::Strength] == 0
    {
        return false;
    }
    true
}
/// The number key weapon that comes after (`direction` 1) or before (-1) the current one.
fn g_next_weapon(
    roster: &crate::roster::RosterState,
    rules: &crate::rules::GameRules,
    doomstat: &crate::doomstat::DoomstatState,
    direction: i32,
) -> WeaponType {
    let player = &roster.players[rules.consoleplayer];
    let weapon = if player.pendingweapon == WeaponType::Nochange {
        player.readyweapon
    } else {
        player.pendingweapon
    };
    let n = WEAPON_ORDER_TABLE.len();
    let start = WEAPON_ORDER_TABLE
        .iter()
        .position(|w| w.weapon == weapon)
        .unwrap_or(n);
    let step = if direction < 0 { n - 1 } else { 1 };
    let mut i = start;
    loop {
        i = (i + step) % n;
        if i == start || weapon_selectable(doomstat, roster, rules, WEAPON_ORDER_TABLE[i].weapon) {
            return WEAPON_ORDER_TABLE[i].weapon_num;
        }
    }
}
/// Adds turning, or sideways movement while strafing, and walking from keys and joystick.
/// Returns the forward and side movement.
fn key_movement(
    input: &mut crate::input::InputState,
    d_loop: &mut crate::d_loop::LoopState,
    cmd: &mut Ticcmd,
    strafe: bool,
    speed: usize,
) -> (i32, i32) {
    let mut side: i32 = 0;
    let mut forward: i32 = 0;
    if input.joyxmove != 0
        || input.gamekeydown[crate::m_controls::KEY_RIGHT]
        || input.gamekeydown[crate::m_controls::KEY_LEFT]
    {
        input.turnheld += d_loop.ticdup;
    } else {
        input.turnheld = 0;
    }
    let tspeed: usize = if input.turnheld < SLOWTURNTICS {
        2
    } else {
        speed
    };
    if strafe {
        if input.gamekeydown[crate::m_controls::KEY_RIGHT] {
            side += input.sidemove[speed];
        }
        if input.gamekeydown[crate::m_controls::KEY_LEFT] {
            side -= input.sidemove[speed];
        }
        if input.joyxmove > 0 {
            side += input.sidemove[speed];
        }
        if input.joyxmove < 0 {
            side -= input.sidemove[speed];
        }
    } else {
        if input.gamekeydown[crate::m_controls::KEY_RIGHT] {
            cmd.angleturn = cmd.angleturn.wrapping_sub(ANGLETURN[tspeed]);
        }
        if input.gamekeydown[crate::m_controls::KEY_LEFT] {
            cmd.angleturn = cmd.angleturn.wrapping_add(ANGLETURN[tspeed]);
        }
        if input.joyxmove > 0 {
            cmd.angleturn = cmd.angleturn.wrapping_sub(ANGLETURN[tspeed]);
        }
        if input.joyxmove < 0 {
            cmd.angleturn = cmd.angleturn.wrapping_add(ANGLETURN[tspeed]);
        }
    }
    if input.gamekeydown[crate::m_controls::KEY_UP] {
        forward += input.forwardmove[speed];
    }
    if input.gamekeydown[crate::m_controls::KEY_DOWN] {
        forward -= input.forwardmove[speed];
    }
    if input.joyymove < 0 {
        forward += input.forwardmove[speed];
    }
    if input.joyymove > 0 {
        forward -= input.forwardmove[speed];
    }
    if input.gamekeydown[crate::m_controls::KEY_STRAFELEFT]
        || input.joy_down(crate::m_controls::JOYBSTRAFELEFT)
        || input.mouse_down(crate::m_controls::MOUSEBSTRAFELEFT)
        || input.joystrafemove < 0
    {
        side -= input.sidemove[speed];
    }
    if input.gamekeydown[crate::m_controls::KEY_STRAFERIGHT]
        || input.joy_down(crate::m_controls::JOYBSTRAFERIGHT)
        || input.mouse_down(crate::m_controls::MOUSEBSTRAFERIGHT)
        || input.joystrafemove > 0
    {
        side += input.sidemove[speed];
    }
    (forward, side)
}

/// Fire, use and weapon change.
fn action_buttons(g: &mut GameState, cmd: &mut Ticcmd) {
    if g.input.gamekeydown[crate::types::KEY_FIRE]
        || g.input.mouse_down(crate::m_controls::MOUSEBFIRE)
        || g.input.joy_down(crate::m_controls::JOYBFIRE)
    {
        cmd.buttons |= BT_ATTACK;
    }
    if g.input.gamekeydown[crate::types::KEY_USE]
        || g.input.joy_down(crate::m_controls::JOYBUSE)
        || g.input.mouse_down(crate::m_controls::MOUSEBUSE)
    {
        cmd.buttons |= BT_USE;
        g.input.dclicks = 0;
    }
    if g.g_game.gamestate == GameStateKind::Level && g.input.next_weapon != 0 {
        let weapon = g_next_weapon(&g.world.roster, &g.rules, &g.doomstat, g.input.next_weapon);
        cmd.buttons |= BT_CHANGE;
        cmd.buttons |= (weapon as u8) << BT_WEAPONSHIFT;
    } else {
        for (number, &key) in (0u8..).zip(KEY_WEAPONS.iter()) {
            if g.input.gamekeydown[key] {
                cmd.buttons |= BT_CHANGE;
                cmd.buttons |= number << BT_WEAPONSHIFT;
                break;
            }
        }
    }
    g.input.next_weapon = 0;
}

/// Counts presses of a button; true on the second one of a double click.
fn double_click(
    pressed: bool,
    state: &mut bool,
    time: &mut i32,
    clicks: &mut i32,
    ticdup: i32,
) -> bool {
    if pressed != *state && *time > 1 {
        *state = pressed;
        if pressed {
            *clicks += 1;
        }
        if *clicks == 2 {
            *clicks = 0;
            return true;
        }
        *time = 0;
    } else {
        *time += ticdup;
        if *time > 20 {
            *clicks = 0;
            *state = false;
        }
    }
    false
}

/// Double clicking the forward or the strafe button uses.
fn double_click_use(
    input_state: &mut crate::input::InputState,
    d_loop: &mut crate::d_loop::LoopState,
    cmd: &mut Ticcmd,
) {
    let forward = input_state.mouse_down(crate::m_controls::MOUSEBFORWARD);
    let strafe = input_state.mouse_down(crate::m_controls::MOUSEBSTRAFE)
        || input_state.joy_down(crate::m_controls::JOYBSTRAFE);
    let ticdup = d_loop.ticdup;
    let input = input_state;
    if double_click(
        forward,
        &mut input.dclickstate,
        &mut input.dclicktime,
        &mut input.dclicks,
        ticdup,
    ) {
        cmd.buttons |= BT_USE;
    }
    if double_click(
        strafe,
        &mut input.dclickstate2,
        &mut input.dclicktime2,
        &mut input.dclicks2,
        ticdup,
    ) {
        cmd.buttons |= BT_USE;
    }
}

pub fn build_ticcmd(g: &mut GameState, cmd: &mut Ticcmd, maketic: i32) {
    *cmd = Ticcmd::zeroed();
    cmd.consistancy = g.g_game.consistancy[g.rules.consoleplayer][(maketic % BACKUPTICS) as usize];
    let strafe: bool = g.input.gamekeydown[crate::m_controls::KEY_STRAFE]
        || g.input.mouse_down(crate::m_controls::MOUSEBSTRAFE)
        || g.input.joy_down(crate::m_controls::JOYBSTRAFE);
    let fast = crate::m_controls::JOYBSPEED.is_some_and(|b| b >= MAX_JOY_BUTTONS)
        || g.input.gamekeydown[crate::m_controls::KEY_SPEED]
        || g.input.joy_down(crate::m_controls::JOYBSPEED);
    let speed: usize = if fast { 1 } else { 0 };
    let (mut forward, mut side) = key_movement(&mut g.input, &mut g.d_loop, cmd, strafe, speed);
    cmd.chatchar = dequeue_chat_char(&mut g.overlay().ui.hud);
    action_buttons(g, cmd);
    if g.input.mouse_down(crate::m_controls::MOUSEBFORWARD) {
        forward += g.input.forwardmove[speed];
    }
    if g.input.mouse_down(crate::m_controls::MOUSEBBACKWARD) {
        forward -= g.input.forwardmove[speed];
    }
    if crate::m_controls::DCLICK_USE != 0 {
        double_click_use(&mut g.input, &mut g.d_loop, cmd);
    }
    forward += g.input.mousey;
    if strafe {
        side += g.input.mousex * 2;
    } else {
        cmd.angleturn = cmd.angleturn.wrapping_sub((g.input.mousex * 0x8) as i16);
    }
    if g.input.mousex == 0 {
        g.g_game.testcontrols_mousespeed = 0;
    }
    g.input.mousey = 0;
    g.input.mousex = g.input.mousey;
    let limit = g.input.forwardmove[1];
    forward = forward.min(limit).max(-limit);
    side = side.min(limit).max(-limit);
    cmd.forwardmove = cmd.forwardmove.wrapping_add(forward as i8);
    cmd.sidemove = cmd.sidemove.wrapping_add(side as i8);
    if g.g_game.sendpause {
        g.g_game.sendpause = false;
        cmd.buttons = BT_SPECIAL | BTS_PAUSE;
    }
    if g.g_game.sendsave {
        g.g_game.sendsave = false;
        cmd.buttons = BT_SPECIAL | BTS_SAVEGAME | (g.g_game.savegameslot as u8) << BTS_SAVESHIFT;
    }
    if g.demo.lowres_turn {
        let desired_angleturn = cmd.angleturn.wrapping_add(g.g_game.carry);
        cmd.angleturn = desired_angleturn.wrapping_add(128) & !0xff;
        g.g_game.carry = desired_angleturn.wrapping_sub(cmd.angleturn);
    }
}
pub fn do_load_level(g: &mut GameState) {
    g.renderer.sky.skyflatnum = flat_num_for_name(&mut g.sim(), "F_SKY1");
    if g.doomstat.gamemode == GameMode::Commercial
        && (g.doomstat.gameversion == GameVersion::Final2
            || g.doomstat.gameversion == GameVersion::Chex)
    {
        let skytexturename: &str = if g.rules.gamemap < 12 {
            "SKY1"
        } else if g.rules.gamemap < 21 {
            "SKY2"
        } else {
            "SKY3"
        };
        g.renderer.sky.skytexture = texture_num_for_name(g.sim().assets, skytexturename);
    }
    g.g_game.levelstarttic = g.d_loop.gametic;
    if g.d_main.wipegamestate == GameStateKind::Level {
        g.d_main.wipegamestate = GameStateKind::ForceWipe;
    }
    g.g_game.gamestate = GameStateKind::Level;
    for i in 0..MAXPLAYERS {
        g.g_game.turbodetected[i] = false;
        if g.world.roster.playeringame[i]
            && g.world.roster.players[i].playerstate == PlayerState::Dead
        {
            g.world.roster.players[i].playerstate = PlayerState::Reborn;
        }
        g.world.roster.players[i].frags.fill(0);
    }
    setup_level(g, g.rules.gameepisode, g.rules.gamemap, 0);
    g.g_game.displayplayer = g.rules.consoleplayer;
    g.requests.gameaction = GameAction::Nothing;
    g.input.gamekeydown.release_all();
    g.input.joystrafemove = 0;
    g.input.joyymove = g.input.joystrafemove;
    g.input.joyxmove = g.input.joyymove;
    g.input.mousey = 0;
    g.input.mousex = g.input.mousey;
    g.g_game.paused = false;
    g.g_game.sendsave = g.g_game.paused;
    g.g_game.sendpause = g.g_game.sendsave;
    g.input.mousearray.fill(false);
    g.input.joyarray.fill(false);
    if g.g_game.testcontrols {
        g.world.roster.players[g.rules.consoleplayer].message = Some("Press escape to quit.");
    }
}
fn set_joy_buttons(input: &mut crate::input::InputState, buttons_mask: u32) {
    for i in 0..MAX_JOY_BUTTONS {
        let button_on = buttons_mask & (1 << i) != 0;
        if !input.joyarray[i] && button_on {
            if Some(i) == crate::m_controls::JOYBPREVWEAPON {
                input.next_weapon = -1;
            } else if Some(i) == crate::m_controls::JOYBNEXTWEAPON {
                input.next_weapon = 1;
            }
        }
        input.joyarray[i] = button_on;
    }
}
fn set_mouse_buttons(input: &mut crate::input::InputState, buttons_mask: u32) {
    for i in 0..MAX_MOUSE_BUTTONS {
        let button_on = buttons_mask & (1 << i) != 0;
        if !input.mousearray[i] && button_on {
            if Some(i) == crate::m_controls::MOUSEBPREVWEAPON {
                input.next_weapon = -1;
            } else if Some(i) == crate::m_controls::MOUSEBNEXTWEAPON {
                input.next_weapon = 1;
            }
        }
        input.mousearray[i] = button_on;
    }
}
pub fn g_responder(g: &mut GameState, ev: &Event) -> bool {
    if g.g_game.gamestate == GameStateKind::Level
        && matches!(
            *ev,
            Event::KeyDown {
                key: crate::m_controls::KEY_SPY,
                ..
            }
        )
        && (g.demo.singledemo || g.rules.deathmatch == 0)
    {
        loop {
            g.g_game.displayplayer += 1;
            if g.g_game.displayplayer == MAXPLAYERS {
                g.g_game.displayplayer = 0;
            }
            if !(!g.world.roster.playeringame[g.g_game.displayplayer]
                && g.g_game.displayplayer != g.rules.consoleplayer)
            {
                break;
            }
        }
        return true;
    }
    if g.requests.gameaction == GameAction::Nothing
        && !g.demo.singledemo
        && (g.demo.demoplayback || g.g_game.gamestate == GameStateKind::Demoscreen)
    {
        let pressed = matches!(*ev, Event::KeyDown { .. })
            || matches!(*ev, Event::Mouse { buttons, .. } | Event::Joystick { buttons, .. } if buttons != 0);
        if pressed {
            start_control_panel(&mut g.ui.menu);
            return true;
        }
        return false;
    }
    if g.g_game.gamestate == GameStateKind::Level {
        if hu_responder(g, ev) {
            return true;
        }
        if st_responder(g, ev) {
            return true;
        }
        if am_responder(g, ev) {
            return true;
        }
    }
    if g.g_game.gamestate == GameStateKind::Finale && f_responder(&mut g.overlay(), ev) {
        return true;
    }
    if let Event::Mouse { dx, .. } = *ev {
        if g.g_game.testcontrols {
            g.g_game.testcontrols_mousespeed = dx.wrapping_abs();
        }
    }
    match *ev {
        Event::KeyDown { key, .. } if key == crate::m_controls::KEY_PREVWEAPON => {
            g.input.next_weapon = -1
        }
        Event::KeyDown { key, .. } if key == crate::m_controls::KEY_NEXTWEAPON => {
            g.input.next_weapon = 1
        }
        _ => {}
    }
    match *ev {
        Event::KeyDown { key, .. } => {
            if key == crate::types::KEY_PAUSE {
                g.g_game.sendpause = true;
            } else {
                g.input.gamekeydown[key] = true;
            }
            true
        }
        Event::KeyUp { key } => {
            g.input.gamekeydown[key] = false;
            false
        }
        Event::Mouse { buttons, dx, dy } => {
            set_mouse_buttons(&mut g.input, buttons);
            g.input.mousex = dx * (g.ui.menu.mouse_sensitivity + 5) / 10;
            g.input.mousey = dy * (g.ui.menu.mouse_sensitivity + 5) / 10;
            true
        }
        Event::Joystick {
            buttons,
            x,
            y,
            strafe,
        } => {
            set_joy_buttons(&mut g.input, buttons);
            g.input.joyxmove = x;
            g.input.joyymove = y;
            g.input.joystrafemove = strafe;
            true
        }
        _ => false,
    }
}
pub fn g_ticker(g: &mut GameState) {
    for i in 0..MAXPLAYERS {
        if g.world.roster.playeringame[i]
            && g.world.roster.players[i].playerstate == PlayerState::Reborn
        {
            do_reborn(g, i);
        }
    }
    while g.requests.gameaction != GameAction::Nothing {
        match g.requests.gameaction {
            GameAction::Loadlevel => {
                do_load_level(g);
            }
            GameAction::Newgame => {
                do_new_game(g);
            }
            GameAction::Loadgame => {
                do_load_game(g);
            }
            GameAction::Savegame => {
                do_save_game(g);
            }
            GameAction::Playdemo => {
                do_play_demo(g);
            }
            GameAction::Completed => {
                do_completed(g);
            }
            GameAction::Victory => {
                start_finale(g);
            }
            GameAction::Worlddone => {
                do_world_done(g);
            }
            GameAction::Screenshot => {
                v_screen_shot(g);
                g.world.roster.players[g.rules.consoleplayer].message = Some("screen shot");
                g.requests.gameaction = GameAction::Nothing;
            }
            _ => {}
        }
    }
    let buf = (g.d_loop.gametic / g.d_loop.ticdup % BACKUPTICS) as usize;
    for i in 0..MAXPLAYERS {
        if g.world.roster.playeringame[i] {
            g.world.roster.players[i].cmd = g.d_net.netcmds[i];
            if g.demo.demoplayback {
                read_demo_ticcmd(g, i);
            }
            if g.demo.demorecording {
                write_demo_ticcmd(g, i);
            }
            if g.world.roster.players[i].cmd.forwardmove > TURBOTHRESHOLD {
                g.g_game.turbodetected[i] = true;
            }
            if g.d_loop.gametic & 31 == 0
                && (g.d_loop.gametic >> 5) as usize % MAXPLAYERS == i
                && g.g_game.turbodetected[i]
            {
                let turbomessage =
                    ::alloc::format!("{} is turbo!", crate::hu_stuff::PLAYER_NAMES[i]);
                g.world.roster.players[g.rules.consoleplayer].message =
                    Some(crate::cstr::intern(g, &turbomessage));
                g.g_game.turbodetected[i] = false;
            }
            if g.rules.netgame && !g.demo.netdemo && g.d_loop.gametic % g.d_loop.ticdup == 0 {
                if g.d_loop.gametic > BACKUPTICS
                    && g.g_game.consistancy[i][buf] != g.world.roster.players[i].cmd.consistancy
                {
                    i_error(
                        g,
                        &::alloc::format!(
                            "consistency failure ({} should be {})",
                            g.world.roster.players[i].cmd.consistancy,
                            g.g_game.consistancy[i][buf]
                        ),
                    );
                }
                if !!g.world.thinkers.alive(g.world.roster.players[i].mo) {
                    g.g_game.consistancy[i][buf] =
                        g.world.thinkers[g.world.roster.players[i].mo].x.0 as Byte;
                } else {
                    g.g_game.consistancy[i][buf] = g.m_random.rndindex as Byte;
                }
            }
        }
    }
    for i in 0..MAXPLAYERS {
        if g.world.roster.playeringame[i] && g.world.roster.players[i].cmd.buttons & BT_SPECIAL != 0
        {
            match g.world.roster.players[i].cmd.buttons & BT_SPECIALMASK {
                1 => {
                    g.g_game.paused ^= true;
                    if g.g_game.paused {
                        pause_sound(&mut g.s_sound, &mut *g.host);
                    } else {
                        resume_sound(&mut g.sim());
                    }
                }
                2 => {
                    if g.g_game.savedescription.is_empty() {
                        g.g_game.savedescription = String::from("NET g");
                    }
                    g.g_game.savegameslot = ((g.world.roster.players[i].cmd.buttons & BTS_SAVEMASK)
                        >> BTS_SAVESHIFT) as usize;
                    g.requests.gameaction = GameAction::Savegame;
                }
                _ => {}
            }
        }
    }
    if g.g_game.oldgamestate == GameStateKind::Intermission
        && g.g_game.gamestate != GameStateKind::Intermission
    {
        wi_end(&mut g.overlay());
    }
    g.g_game.oldgamestate = g.g_game.gamestate;
    match g.g_game.gamestate {
        GameStateKind::Level => {
            p_ticker(g);
            if core::mem::take(&mut g.requests.stop_automap) && g.ui.automap.automapactive {
                am_stop(g);
            }
            st_ticker(&mut g.overlay());
            am_ticker(&mut g.overlay());
            hu_ticker(&mut g.overlay());
        }
        GameStateKind::Intermission => {
            wi_ticker(g);
        }
        GameStateKind::Finale => {
            f_ticker(&mut g.overlay());
        }
        GameStateKind::Demoscreen => {
            page_ticker(&mut g.sim());
        }
        _ => {}
    };
}
pub fn player_finish_level(
    roster: &mut crate::roster::RosterState,
    thinkers: &mut crate::p_tick::Thinkers,
    player: usize,
) {
    let p = &mut roster.players[player];
    p.powers.fill(0);
    p.cards.fill(false);
    thinkers[p.mo].flags.remove(MobjFlags::SHADOW);
    p.extralight = 0;
    p.fixedcolormap = 0;
    p.damagecount = 0;
    p.bonuscount = 0;
}
pub fn player_reborn(roster: &mut crate::roster::RosterState, player: usize) {
    let old = roster.players[player];
    let mut maxammo = [0; 4];
    maxammo.copy_from_slice(&crate::p_inter::MAXAMMO[..AMMO_COUNT]);
    let p = &mut roster.players[player];
    *p = Player::zeroed();
    p.frags = old.frags;
    p.killcount = old.killcount;
    p.itemcount = old.itemcount;
    p.secretcount = old.secretcount;
    p.attackdown = true;
    p.usedown = p.attackdown;
    p.playerstate = PlayerState::Live;
    p.health = DEH_INITIAL_HEALTH;
    p.pendingweapon = WeaponType::Pistol;
    p.readyweapon = p.pendingweapon;
    p.weaponowned[WeaponType::Fist] = true;
    p.weaponowned[WeaponType::Pistol] = true;
    p.ammo[AmmoType::Clip] = DEH_INITIAL_BULLETS;
    p.maxammo = maxammo;
}
pub fn check_spot(g: &mut GameState, playernum: usize, mthing: Mapthing) -> bool {
    if !g.world.thinkers.alive(g.world.roster.players[playernum].mo) {
        for i in 0..playernum {
            if g.world.thinkers[g.world.roster.players[i].mo].x == Fixed::from_map(mthing.x)
                && g.world.thinkers[g.world.roster.players[i].mo].y == Fixed::from_map(mthing.y)
            {
                return false;
            }
        }
        return true;
    }
    let x: Fixed = Fixed::from_map(mthing.x);
    let y: Fixed = Fixed::from_map(mthing.y);
    let mo = g.world.roster.players[playernum].mo;
    if !check_position(&mut g.sim(), mo, x, y).0 {
        return false;
    }
    if g.world.roster.bodyqueslot >= BODYQUESIZE {
        {
            let mobj = g.world.roster.bodyque[g.world.roster.bodyqueslot % BODYQUESIZE];
            remove_mobj(&mut g.sim(), mobj);
        }
    }
    g.world.roster.bodyque[g.world.roster.bodyqueslot % BODYQUESIZE] =
        g.world.roster.players[playernum].mo;
    g.world.roster.bodyqueslot += 1;
    let ss: SubsectorRef = g.world.level.point_in_subsector(x, y);
    let xa: Fixed;
    let ya: Fixed;

    let an: i32 = (ANG45.0 >> ANGLETOFINESHIFT) as i32 * (mthing.angle / 45);
    match an {
        4096 => {
            xa = crate::tables::FINETANGENT[2048_usize];
            ya = crate::tables::FINETANGENT[0_usize];
        }
        5120 => {
            xa = crate::tables::FINETANGENT[3072_usize];
            ya = crate::tables::FINETANGENT[1024_usize];
        }
        6144 => {
            xa = crate::tables::FINESINE[0_usize];
            ya = crate::tables::FINETANGENT[2048_usize];
        }
        7168 => {
            xa = crate::tables::FINESINE[1024_usize];
            ya = crate::tables::FINETANGENT[3072_usize];
        }
        0 | 1024 | 2048 | 3072 => {
            xa = crate::tables::FINESINE[2048 + an as usize];
            ya = crate::tables::FINESINE[an as usize];
        }
        _ => {
            i_error(
                g,
                &::alloc::format!("G_CheckSpot: unexpected angle {}\n", an),
            );
        }
    }
    let floorheight = g.world.level[g.world.level[ss].sector].floorheight;
    let mo: MobjRef = spawn_mobj(
        &mut g.sim(),
        x + 20 * xa,
        y + 20 * ya,
        floorheight,
        MobjKind::Tfog,
    );
    if g.world.roster.players[g.rules.consoleplayer].viewz != Fixed(1) {
        s_start_sound(&mut g.sim(), SoundOrigin::Mobj(mo), SFX_TELEPT);
    }
    true
}
pub fn death_match_spawn_player(g: &mut GameState, playernum: usize) {
    let selections = g.world.level.deathmatch_n;
    if selections < 4 {
        i_error(
            g,
            &::alloc::format!("Only {} deathmatch spots, 4 required", selections),
        );
    }
    for _ in 0..20 {
        let i = p_random(&mut g.sim()) as usize % selections;
        let start = g.world.level.deathmatchstarts[i];
        if check_spot(g, playernum, start) {
            g.world.level.deathmatchstarts[i].type_0 = (playernum + 1) as i32;
            spawn_player(g, g.world.level.deathmatchstarts[i]);
            return;
        }
    }
    spawn_player(g, g.world.level.playerstarts[playernum]);
}
pub fn do_reborn(g: &mut GameState, playernum: usize) {
    if !g.rules.netgame {
        g.requests.gameaction = GameAction::Loadlevel;
    } else {
        g.world.thinkers[g.world.roster.players[playernum].mo].player = PlayerRef::NONE;
        if g.rules.deathmatch != 0 {
            death_match_spawn_player(g, playernum);
            return;
        }
        if check_spot(g, playernum, g.world.level.playerstarts[playernum]) {
            spawn_player(g, g.world.level.playerstarts[playernum]);
            return;
        }
        for i in 0..MAXPLAYERS {
            if check_spot(g, playernum, g.world.level.playerstarts[i]) {
                g.world.level.playerstarts[i].type_0 = (playernum + 1) as i32;
                spawn_player(g, g.world.level.playerstarts[i]);
                g.world.level.playerstarts[i].type_0 = (i + 1) as i32;
                return;
            }
        }
        spawn_player(g, g.world.level.playerstarts[playernum]);
    };
}
pub fn g_screen_shot(requests: &mut crate::requests::Requests) {
    requests.gameaction = GameAction::Screenshot;
}
pub fn exit_level(requests: &mut crate::requests::Requests) {
    requests.secretexit = false;
    requests.gameaction = GameAction::Completed;
}
pub fn secret_exit_level(
    requests: &mut crate::requests::Requests,
    doomstat: &mut crate::doomstat::DoomstatState,
    w_wad: &mut crate::w_wad::Wad,
) {
    requests.secretexit =
        !(doomstat.gamemode == GameMode::Commercial && w_wad.check_num_for_name("map31").is_none());
    requests.gameaction = GameAction::Completed;
}
pub fn do_completed(g: &mut GameState) {
    g.requests.gameaction = GameAction::Nothing;
    for i in 0..MAXPLAYERS {
        if g.world.roster.playeringame[i] {
            player_finish_level(&mut g.world.roster, &mut g.world.thinkers, i);
        }
    }
    if g.ui.automap.automapactive {
        am_stop(g);
    }
    if g.doomstat.gamemode != GameMode::Commercial {
        if g.doomstat.gameversion == GameVersion::Chex {
            if g.rules.gamemap == 5 {
                g.requests.gameaction = GameAction::Victory;
                return;
            }
        } else {
            match g.rules.gamemap {
                8 => {
                    g.requests.gameaction = GameAction::Victory;
                    return;
                }
                9 => {
                    for player in &mut g.world.roster.players {
                        player.didsecret = true;
                    }
                }
                _ => {}
            }
        }
    }
    if g.rules.gamemap == 8 && g.doomstat.gamemode != GameMode::Commercial {
        g.requests.gameaction = GameAction::Victory;
        return;
    }
    if g.rules.gamemap == 9 && g.doomstat.gamemode != GameMode::Commercial {
        for player in &mut g.world.roster.players {
            player.didsecret = true;
        }
    }
    g.world.roster.wminfo.didsecret = g.world.roster.players[g.rules.consoleplayer].didsecret;
    g.world.roster.wminfo.epsd = g.rules.gameepisode - 1;
    g.world.roster.wminfo.last = g.rules.gamemap - 1;
    if g.doomstat.gamemode == GameMode::Commercial {
        if g.requests.secretexit {
            match g.rules.gamemap {
                15 => {
                    g.world.roster.wminfo.next = 30;
                }
                31 => {
                    g.world.roster.wminfo.next = 31;
                }
                _ => {}
            }
        } else {
            match g.rules.gamemap {
                31 | 32 => {
                    g.world.roster.wminfo.next = 15;
                }
                _ => {
                    g.world.roster.wminfo.next = g.rules.gamemap;
                }
            }
        }
    } else if g.requests.secretexit {
        g.world.roster.wminfo.next = 8;
    } else if g.rules.gamemap == 9 {
        match g.rules.gameepisode {
            1 => {
                g.world.roster.wminfo.next = 3;
            }
            2 => {
                g.world.roster.wminfo.next = 5;
            }
            3 => {
                g.world.roster.wminfo.next = 6;
            }
            4 => {
                g.world.roster.wminfo.next = 2;
            }
            _ => {}
        }
    } else {
        g.world.roster.wminfo.next = g.rules.gamemap;
    }
    g.world.roster.wminfo.maxkills = g.world.roster.totalkills;
    g.world.roster.wminfo.maxitems = g.world.roster.totalitems;
    g.world.roster.wminfo.maxsecret = g.world.roster.totalsecret;
    g.world.roster.wminfo.maxfrags = 0;
    if g.doomstat.gamemode == GameMode::Commercial {
        g.world.roster.wminfo.partime = TICRATE * CPARS[g.rules.gamemap - 1];
    } else if g.rules.gameepisode < 4 {
        g.world.roster.wminfo.partime = TICRATE * PARS[g.rules.gameepisode][g.rules.gamemap];
    } else {
        g.world.roster.wminfo.partime = TICRATE * CPARS[g.rules.gamemap];
    }
    g.world.roster.wminfo.pnum = g.rules.consoleplayer;
    for i in 0..MAXPLAYERS {
        g.world.roster.wminfo.plyr[i].in_0 = g.world.roster.playeringame[i];
        g.world.roster.wminfo.plyr[i].skills = g.world.roster.players[i].killcount;
        g.world.roster.wminfo.plyr[i].sitems = g.world.roster.players[i].itemcount;
        g.world.roster.wminfo.plyr[i].ssecret = g.world.roster.players[i].secretcount;
        g.world.roster.wminfo.plyr[i].stime = g.world.thinkers.leveltime;
        g.world.roster.wminfo.plyr[i].frags = g.world.roster.players[i].frags;
    }
    g.g_game.gamestate = GameStateKind::Intermission;
    g.g_game.viewactive = false;
    g.ui.automap.automapactive = false;
    wi_start(&mut g.overlay());
}
pub fn world_done(g: &mut GameState) {
    g.requests.gameaction = GameAction::Worlddone;
    if g.requests.secretexit {
        g.world.roster.players[g.rules.consoleplayer].didsecret = true;
    }
    if g.doomstat.gamemode == GameMode::Commercial {
        let finale = match g.rules.gamemap {
            15 | 31 => g.requests.secretexit,
            6 | 11 | 20 | 30 => true,
            _ => false,
        };
        if finale {
            start_finale(g);
        }
    }
}
pub fn do_world_done(g: &mut GameState) {
    g.g_game.gamestate = GameStateKind::Level;
    g.rules.gamemap = g.world.roster.wminfo.next + 1;
    do_load_level(g);
    g.requests.gameaction = GameAction::Nothing;
    g.g_game.viewactive = true;
}
pub fn g_load_game(
    g_game: &mut crate::g_game::FlowState,
    requests: &mut crate::requests::Requests,
    name: &str,
) {
    g_game.savename = name.to_string();
    requests.gameaction = GameAction::Loadgame;
}
pub fn do_load_game(g: &mut GameState) {
    g.requests.gameaction = GameAction::Nothing;
    let Some(data) = g.host.read_file(&g.g_game.savename) else {
        return;
    };
    let (header, save) = match savegame::parse(&data) {
        Ok(Some(savegame)) => savegame,
        // another format or version
        Ok(None) => return,
        Err(e) => i_error(g, &::alloc::format!("Bad savegame: {e}")),
    };
    // Set before init_new, as in vanilla: it then sees no change of skill.
    g.rules.gameskill = header.skill;
    g.rules.gameepisode = header.episode;
    g.rules.gamemap = header.map;
    g.world.roster.playeringame = header.playeringame;
    init_new(g, header.skill, header.episode, header.map);
    g.world.thinkers.leveltime = header.leveltime;
    savegame::restore(g, save);
    if g.renderer.main.setsizeneeded {
        execute_set_view_size(g);
    }
    fill_back_screen(g);
}
pub fn g_save_game(g_game: &mut crate::g_game::FlowState, slot: usize, description: &str) {
    g_game.savegameslot = slot;
    // vanilla copied into a 32 byte buffer
    g_game.savedescription =
        String::from_utf8_lossy(&description.as_bytes()[..description.len().min(31)]).into_owned();
    g_game.sendsave = true;
}
pub fn do_save_game(g: &mut GameState) {
    let temp_savegame_file = temp_save_game_file(g.sim().d_main);
    let slot = g.g_game.savegameslot;
    let savegame_file = save_game_file(g.sim().d_main, slot);
    let description = g.g_game.savedescription.clone();
    let data = savegame::write(g, &description);
    if !g.host.write_file(&temp_savegame_file, &data) {
        let recovery = temp_file("recovery.dsg");
        if !g.host.write_file(&recovery, &data) {
            i_error(
                g,
                &::alloc::format!(
                    "Failed to open either '{}' or '{}' to write savegame.",
                    temp_savegame_file,
                    recovery
                ),
            );
        }
        i_error(g, &::alloc::format!("Failed to open savegame file '{}' for writing.\nBut your game has been saved to '{}' for recovery.", temp_savegame_file, recovery));
    }
    g.host.remove_file(&savegame_file);
    g.host.rename_file(&temp_savegame_file, &savegame_file);
    g.requests.gameaction = GameAction::Nothing;
    g.g_game.savedescription.clear();
    g.world.roster.players[g.rules.consoleplayer].message = Some("game saved.");
    fill_back_screen(g);
}
pub fn defered_init_new(
    g_game: &mut crate::g_game::FlowState,
    requests: &mut crate::requests::Requests,
    skill: Skill,
    episode: usize,
    map: usize,
) {
    g_game.d_skill = skill;
    g_game.d_episode = episode;
    g_game.d_map = map;
    requests.gameaction = GameAction::Newgame;
}
pub fn do_new_game(g: &mut GameState) {
    g.demo.demoplayback = false;
    g.demo.netdemo = false;
    g.rules.netgame = false;
    g.rules.deathmatch = 0;
    g.world.roster.playeringame[3_usize] = false;
    g.world.roster.playeringame[2_usize] = g.world.roster.playeringame[3_usize];
    g.world.roster.playeringame[1_usize] = g.world.roster.playeringame[2_usize];
    g.d_main.respawnparm = false;
    g.d_main.fastparm = false;
    g.d_main.nomonsters = false;
    g.rules.consoleplayer = 0;
    init_new(g, g.g_game.d_skill, g.g_game.d_episode, g.g_game.d_map);
    g.requests.gameaction = GameAction::Nothing;
}
pub fn init_new(g: &mut GameState, mut skill: Skill, mut episode: usize, mut map: usize) {
    let skytexturename: &str;
    if g.g_game.paused {
        g.g_game.paused = false;
        resume_sound(&mut g.sim());
    }
    if skill > Skill::Nightmare {
        skill = Skill::Nightmare;
    }
    if g.doomstat.gameversion >= GameVersion::Ultimate {
        if episode == 0 {
            episode = 4;
        }
    } else {
        episode = episode.clamp(1, 3);
    }
    if episode > 1 && g.doomstat.gamemode == GameMode::Shareware {
        episode = 1;
    }
    if map < 1 {
        map = 1;
    }
    if map > 9 && g.doomstat.gamemode != GameMode::Commercial {
        map = 9;
    }
    clear_random(&mut g.m_random);
    g.rules.respawnmonsters = skill == Skill::Nightmare || g.d_main.respawnparm;
    if g.d_main.fastparm || skill == Skill::Nightmare && g.rules.gameskill != Skill::Nightmare {
        for state in &mut g.info.states[S_SARG_RUN1..=S_SARG_PAIN2] {
            state.tics >>= 1;
        }
        g.info.mobjinfo[MobjKind::Bruisershot].speed = (20 * FRACUNIT).0;
        g.info.mobjinfo[MobjKind::Headshot].speed = (20 * FRACUNIT).0;
        g.info.mobjinfo[MobjKind::Troopshot].speed = (20 * FRACUNIT).0;
    } else if skill != Skill::Nightmare && g.rules.gameskill == Skill::Nightmare {
        for state in &mut g.info.states[S_SARG_RUN1..=S_SARG_PAIN2] {
            state.tics <<= 1;
        }
        g.info.mobjinfo[MobjKind::Bruisershot].speed = (15 * FRACUNIT).0;
        g.info.mobjinfo[MobjKind::Headshot].speed = (10 * FRACUNIT).0;
        g.info.mobjinfo[MobjKind::Troopshot].speed = (10 * FRACUNIT).0;
    }
    for player in &mut g.world.roster.players {
        player.playerstate = PlayerState::Reborn;
    }
    g.g_game.usergame = true;
    g.g_game.paused = false;
    g.demo.demoplayback = false;
    g.ui.automap.automapactive = false;
    g.g_game.viewactive = true;
    g.rules.gameepisode = episode;
    g.rules.gamemap = map;
    g.rules.gameskill = skill;
    g.g_game.viewactive = true;
    if g.doomstat.gamemode == GameMode::Commercial {
        if g.rules.gamemap < 12 {
            skytexturename = "SKY1";
        } else if g.rules.gamemap < 21 {
            skytexturename = "SKY2";
        } else {
            skytexturename = "SKY3";
        }
    } else {
        match g.rules.gameepisode {
            2 => {
                skytexturename = "SKY2";
            }
            3 => {
                skytexturename = "SKY3";
            }
            4 => {
                skytexturename = "SKY4";
            }
            _ => {
                skytexturename = "SKY1";
            }
        }
    }
    g.renderer.sky.skytexture = texture_num_for_name(g.sim().assets, skytexturename);
    do_load_level(g);
}
fn demo_read(demo: &mut crate::demo::DemoState) -> Byte {
    let b = demo.demobuffer[demo.demo_p];
    demo.demo_p += 1;
    b
}
fn demo_write(demo: &mut crate::demo::DemoState, b: Byte) {
    demo.demobuffer[demo.demo_p] = b;
    demo.demo_p += 1;
}
pub fn read_demo_ticcmd(g: &mut GameState, pnum: usize) {
    let mut cmd = g.world.roster.players[pnum].cmd;
    let cmd = &mut cmd;
    if g.demo.demobuffer[g.demo.demo_p] == DEMOMARKER {
        check_demo_status(g);
        return;
    }
    cmd.forwardmove = i8::from_le_bytes([demo_read(&mut g.demo)]);
    cmd.sidemove = i8::from_le_bytes([demo_read(&mut g.demo)]);
    if g.demo.longtics {
        cmd.angleturn = i16::from_le_bytes([demo_read(&mut g.demo), demo_read(&mut g.demo)]);
    } else {
        cmd.angleturn = i16::from_le_bytes([0, demo_read(&mut g.demo)]);
    }
    cmd.buttons = demo_read(&mut g.demo);
    g.world.roster.players[pnum].cmd = *cmd;
}
fn increase_demo_buffer(demo: &mut crate::demo::DemoState) {
    let new_length = demo.demoend * 2;
    demo.demobuffer.resize(new_length, 0);
    demo.demoend = new_length;
}
pub fn write_demo_ticcmd(g: &mut GameState, pnum: usize) {
    let cmd = g.world.roster.players[pnum].cmd;

    if g.input.gamekeydown[crate::m_controls::KEY_DEMO_QUIT] {
        check_demo_status(g);
    }
    let demo_start: usize = g.demo.demo_p;
    demo_write(&mut g.demo, cmd.forwardmove.to_le_bytes()[0]);
    demo_write(&mut g.demo, cmd.sidemove.to_le_bytes()[0]);
    if g.demo.longtics {
        let [low, high] = cmd.angleturn.to_le_bytes();
        demo_write(&mut g.demo, low);
        demo_write(&mut g.demo, high);
    } else {
        demo_write(&mut g.demo, cmd.angleturn.to_le_bytes()[1]);
    }
    demo_write(&mut g.demo, cmd.buttons);
    g.demo.demo_p = demo_start;
    if g.demo.demo_p + 16 > g.demo.demoend {
        if VANILLA_DEMO_LIMIT != 0 {
            check_demo_status(g);
            return;
        } else {
            increase_demo_buffer(&mut g.demo);
        }
    }
    read_demo_ticcmd(g, pnum);
}
pub fn record_demo(
    g_game: &mut crate::g_game::FlowState,
    demo: &mut crate::demo::DemoState,
    name: &str,
) {
    g_game.usergame = false;
    demo.demoname = ::alloc::format!("{}.lmp", name);
    let maxsize = 0x20000;
    demo.demobuffer = vec![0u8; maxsize];
    demo.demoend = maxsize;
    demo.demorecording = true;
}
pub fn vanilla_version_code(g: &mut GameState) -> i32 {
    match g.doomstat.gameversion {
        GameVersion::Doom1_2 => {
            i_error(g, "Doom 1.2 does not have a version code!");
        }
        GameVersion::Doom1_666 => {}
        GameVersion::Doom1_7 => return 107,
        GameVersion::Doom1_8 => return 108,
        _ => return 109,
    }
    106
}
pub fn begin_recording(g: &mut GameState) {
    g.demo.longtics = g.config.longtics;
    g.demo.lowres_turn = !g.demo.longtics;
    g.demo.demo_p = 0;
    if g.demo.longtics {
        demo_write(&mut g.demo, DOOM_191_VERSION as Byte);
    } else {
        let v = vanilla_version_code(g) as Byte;
        demo_write(&mut g.demo, v);
    }
    demo_write(&mut g.demo, g.rules.gameskill as Byte);
    demo_write(&mut g.demo, g.rules.gameepisode as Byte);
    demo_write(&mut g.demo, g.rules.gamemap as Byte);
    demo_write(&mut g.demo, g.rules.deathmatch);
    demo_write(&mut g.demo, g.d_main.respawnparm as Byte);
    demo_write(&mut g.demo, g.d_main.fastparm as Byte);
    demo_write(&mut g.demo, g.d_main.nomonsters as Byte);
    demo_write(&mut g.demo, g.rules.consoleplayer as Byte);
    for i in 0..MAXPLAYERS {
        demo_write(&mut g.demo, g.world.roster.playeringame[i] as Byte);
    }
}
pub fn defered_play_demo(
    demo: &mut crate::demo::DemoState,
    requests: &mut crate::requests::Requests,
    name: &str,
) {
    demo.defdemoname = name.to_string();
    requests.gameaction = GameAction::Playdemo;
}
fn demo_version_description(version: i32) -> String {
    match version {
        104 => String::from("v1.4"),
        105 => String::from("v1.5"),
        106 => String::from("v1.6/v1.666"),
        107 => String::from("v1.7/v1.7a"),
        108 => String::from("v1.8"),
        109 => String::from("v1.9"),
        _ => {
            if (0..=4).contains(&version) {
                String::from("v1.0/v1.1/v1.2")
            } else {
                ::alloc::format!("{}.{} (unknown)", version / 100, version % 100)
            }
        }
    }
}
pub fn do_play_demo(g: &mut GameState) {
    g.requests.gameaction = GameAction::Nothing;
    let defdemo = g.demo.defdemoname.clone();
    let mut lump = g.w_wad.lump_vec_name(&defdemo);
    // a demo without end marker would read past the lump in vanilla; stop at an appended marker instead
    lump.push(DEMOMARKER);
    g.demo.demobuffer = lump;
    g.demo.demo_p = 0;
    let demoversion: i32 = demo_read(&mut g.demo) as i32;
    if demoversion == vanilla_version_code(g) {
        g.demo.longtics = false;
    } else if demoversion == DOOM_191_VERSION {
        g.demo.longtics = true;
    } else {
        host_print!(g,
            "Demo is from a different game version!\n(read {}, should be {})\n\n*** You may need to upgrade your version of Doom to v1.9. ***\n    See: https://www.doomworld.com/classicdoom/info/patches.php\n    This appears to be {}.",
            demoversion,
            vanilla_version_code(g),
            demo_version_description(demoversion)
        );
    }
    let skill: Skill = Skill::from_i32(demo_read(&mut g.demo) as i32);
    let episode = demo_read(&mut g.demo) as usize;
    let map = demo_read(&mut g.demo) as usize;
    g.rules.deathmatch = demo_read(&mut g.demo) as u8;
    g.d_main.respawnparm = (demo_read(&mut g.demo)) != 0;
    g.d_main.fastparm = (demo_read(&mut g.demo)) != 0;
    g.d_main.nomonsters = (demo_read(&mut g.demo)) != 0;
    g.rules.consoleplayer = demo_read(&mut g.demo) as usize;
    for i in 0..MAXPLAYERS {
        g.world.roster.playeringame[i] = (demo_read(&mut g.demo)) != 0;
    }
    if g.world.roster.playeringame[1_usize] {
        g.rules.netgame = true;
        g.demo.netdemo = true;
    }
    g.g_game.precache = false;
    init_new(g, skill, episode, map);
    g.g_game.precache = true;
    g.demo.starttime = get_time(&mut *g.host, &mut g.i_timer);
    g.g_game.usergame = false;
    g.demo.demoplayback = true;
}
pub fn time_demo(
    demo: &mut crate::demo::DemoState,
    config: &mut crate::config::Config,
    d_loop: &mut crate::d_loop::LoopState,
    requests: &mut crate::requests::Requests,
    name: &str,
) {
    demo.nodrawers = config.nodraw;
    demo.timingdemo = true;
    d_loop.singletics = true;
    demo.defdemoname = name.to_string();
    requests.gameaction = GameAction::Playdemo;
}
pub fn check_demo_status(g: &mut GameState) -> bool {
    if g.demo.timingdemo {
        let endtime: i32 = get_time(&mut *g.host, &mut g.i_timer);
        let realtics: i32 = endtime - g.demo.starttime;
        let fps: f32 = g.d_loop.gametic as f32 * TICRATE as f32 / realtics as f32;
        g.demo.timingdemo = false;
        g.demo.demoplayback = false;
        i_error(
            g,
            &::alloc::format!(
                "timed {} gametics in {} realtics ({:.6} fps)",
                g.d_loop.gametic,
                realtics,
                fps as f64
            ),
        );
    }
    if g.demo.demoplayback {
        g.demo.demoplayback = false;
        g.demo.netdemo = false;
        g.rules.netgame = false;
        g.rules.deathmatch = 0;
        g.world.roster.playeringame[3_usize] = false;
        g.world.roster.playeringame[2_usize] = g.world.roster.playeringame[3_usize];
        g.world.roster.playeringame[1_usize] = g.world.roster.playeringame[2_usize];
        g.d_main.respawnparm = false;
        g.d_main.fastparm = false;
        g.d_main.nomonsters = false;
        g.rules.consoleplayer = 0;
        if g.demo.singledemo {
            i_quit(g);
        } else {
            advance_demo(&mut g.d_main);
        }
        return true;
    }
    if g.demo.demorecording {
        demo_write(&mut g.demo, DEMOMARKER);
        let demo = core::mem::take(&mut g.demo.demobuffer);
        let name = g.demo.demoname.clone();
        m_write_file(&mut *g.host, &name, &demo[..g.demo.demo_p]);
        g.demo.demorecording = false;
        i_error(g, &::alloc::format!("Demo {} recorded", g.demo.demoname));
    }
    false
}

pub struct FlowState {
    pub carry: i16,
    pub oldgamestate: GameStateKind,
    pub gamestate: GameStateKind,
    pub paused: bool,
    pub sendpause: bool,
    pub sendsave: bool,
    pub usergame: bool,
    pub viewactive: bool,
    pub turbodetected: [bool; 4],
    pub displayplayer: usize,
    pub levelstarttic: i32,
    pub precache: bool,
    pub testcontrols: bool,
    pub testcontrols_mousespeed: i32,
    pub savegameslot: usize,
    pub savedescription: String,
    pub savename: String,
    pub d_skill: Skill,
    pub d_episode: usize,
    pub d_map: usize,
    pub consistancy: [[Byte; 128]; 4],
}
impl FlowState {
    pub const fn new() -> Self {
        Self {
            carry: 0_i16,
            oldgamestate: GameStateKind::Level,
            gamestate: GameStateKind::Level,
            paused: false,
            sendpause: false,
            sendsave: false,
            usergame: false,
            viewactive: false,
            turbodetected: [false; 4],
            displayplayer: 0,
            levelstarttic: 0,
            precache: true,
            testcontrols: false,
            testcontrols_mousespeed: 0,
            savegameslot: 0,
            savedescription: String::new(),
            savename: String::new(),
            d_skill: Skill::Baby,
            d_episode: 0,
            d_map: 0,
            consistancy: [[0; 128]; 4],
        }
    }
}

crate::arr_ref!(PlayerRef, Player, RosterState, players, usize);
impl core::ops::Index<PlayerRef> for RosterState {
    type Output = Player;
    fn index(&self, r: PlayerRef) -> &Player {
        &self.players[r.index()]
    }
}
impl core::ops::IndexMut<PlayerRef> for RosterState {
    fn index_mut(&mut self, r: PlayerRef) -> &mut Player {
        &mut self.players[r.index()]
    }
}

pub static WEAPON_ORDER_TABLE: [WeaponOrder; 9] = [
    WeaponOrder {
        weapon: WeaponType::Fist,
        weapon_num: WeaponType::Fist,
    },
    WeaponOrder {
        weapon: WeaponType::Chainsaw,
        weapon_num: WeaponType::Fist,
    },
    WeaponOrder {
        weapon: WeaponType::Pistol,
        weapon_num: WeaponType::Pistol,
    },
    WeaponOrder {
        weapon: WeaponType::Shotgun,
        weapon_num: WeaponType::Shotgun,
    },
    WeaponOrder {
        weapon: WeaponType::Supershotgun,
        weapon_num: WeaponType::Shotgun,
    },
    WeaponOrder {
        weapon: WeaponType::Chaingun,
        weapon_num: WeaponType::Chaingun,
    },
    WeaponOrder {
        weapon: WeaponType::Missile,
        weapon_num: WeaponType::Missile,
    },
    WeaponOrder {
        weapon: WeaponType::Plasma,
        weapon_num: WeaponType::Plasma,
    },
    WeaponOrder {
        weapon: WeaponType::Bfg,
        weapon_num: WeaponType::Bfg,
    },
];
pub const VANILLA_DEMO_LIMIT: i32 = 1;
pub static PARS: [[i32; 10]; 4] = [
    [0; 10],
    [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
    [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
    [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
];
pub static CPARS: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150,
    240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30,
];
pub static ANGLETURN: [i16; 3] = [640, 1280, 320];

pub const BTS_SAVESHIFT: u8 = 2;
pub const BTS_SAVEMASK: u8 = 28;
pub const BTS_SAVEGAME: u8 = 2;
pub const BTS_PAUSE: u8 = 1;
pub const BT_SPECIALMASK: u8 = 3;
#[derive(Copy, Clone)]
pub struct WeaponOrder {
    pub weapon: WeaponType,
    pub weapon_num: WeaponType,
}
pub const DEH_DEFAULT_INITIAL_HEALTH: i32 = 100;
pub const DEH_DEFAULT_INITIAL_BULLETS: i32 = 50;
pub const DEH_INITIAL_HEALTH: i32 = DEH_DEFAULT_INITIAL_HEALTH;
pub const DEH_INITIAL_BULLETS: i32 = DEH_DEFAULT_INITIAL_BULLETS;
pub const DOOM_191_VERSION: i32 = 111;
pub const TURBOTHRESHOLD: i8 = 0x32;
pub const SLOWTURNTICS: i32 = 6;
pub const MAX_JOY_BUTTONS: usize = 20;
pub const BODYQUESIZE: usize = 32;
pub const DEMOMARKER: Byte = 0x80;
pub const MAX_MOUSE_BUTTONS: usize = 8;
