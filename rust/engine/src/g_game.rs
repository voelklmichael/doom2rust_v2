//! Game flow: new game, level transitions, demos, save/load and player input (C: g_game.c).
use crate::am_map::{self, automap_responder};
use crate::d_main::{advance_demo, page_ticker};
use crate::error::DoomError;
use crate::f_finale::{self, start_finale};
use crate::game::GameState;
use crate::i_system::{i_error, i_quit};
use crate::i_timer::get_time;
use crate::m_cheat::type_cheat;
use crate::m_controls::KEY_WEAPONS;
use crate::m_misc::{m_write_file, temp_file};
use crate::m_random::{clear_random, p_random};
use crate::p_map::check_position;
use crate::p_mobj::{remove_mobj, spawn_mobj, spawn_player};
use crate::p_setup::setup_level;
use crate::p_tick::p_ticker;
use crate::prelude::*;
use crate::r_draw::fill_back_screen;
use crate::r_main::execute_set_view_size;
use crate::requests::{GameAction, Requests};
use crate::roster::RosterState;
use crate::rules::GameRules;
use crate::s_sound::{SoundOrigin, s_start_sound};
use crate::savegame::{self, save_game_file, temp_save_game_file};
use crate::sim::AsSim;
use crate::types::MobjRef;
use crate::types::SubsectorRef;
use crate::types::*;
use crate::v_video::save_screen_shot;
use crate::wi_stuff::start_intermission;
fn weapon_selectable(
    doomstat: &crate::doomstat::DoomstatState,
    roster: &RosterState,
    rules: &GameRules,
    weapon: WeaponType,
) -> bool {
    if weapon == WeaponType::Supershotgun && doomstat.gamemission.base() == GameMission::Doom {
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
    roster: &RosterState,
    rules: &GameRules,
    doomstat: &crate::doomstat::DoomstatState,
    direction: i32,
) -> WeaponType {
    let player = &roster.players[rules.consoleplayer];
    let weapon = player.pendingweapon.unwrap_or(player.readyweapon);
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
    if g.input.gamekeydown[KEY_FIRE]
        || g.input.mouse_down(crate::m_controls::MOUSEBFIRE)
        || g.input.joy_down(crate::m_controls::JOYBFIRE)
    {
        cmd.buttons |= BT_ATTACK;
    }
    if g.input.gamekeydown[KEY_USE]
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
    cmd.chatchar = g.ui.hud.next_chat_character();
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
    if let Some(slot) = g.g_game.send_save.take() {
        cmd.buttons = BT_SPECIAL | BTS_SAVEGAME | (slot as u8) << BTS_SAVESHIFT;
    }
    if g.demo.lowres_turn {
        let desired_angleturn = cmd.angleturn.wrapping_add(g.g_game.carry);
        cmd.angleturn = desired_angleturn.wrapping_add(128) & !0xff;
        g.g_game.carry = desired_angleturn.wrapping_sub(cmd.angleturn);
    }
}
/// The name of the texture that is the sky of the current level.
fn sky_name(rules: &GameRules, gamemode: GameMode) -> &'static str {
    if gamemode == GameMode::Commercial {
        return match rules.gamemap {
            ..12 => "SKY1",
            12..21 => "SKY2",
            _ => "SKY3",
        };
    }
    match rules.gameepisode {
        2 => "SKY2",
        3 => "SKY3",
        4 => "SKY4",
        _ => "SKY1",
    }
}
/// Vanilla picks the sky when a game starts and keeps it for all levels; only the last version of
/// Final Doom also does this for each level.
fn set_sky(g: &mut GameState) -> Result<(), DoomError> {
    let name = sky_name(&g.rules, g.doomstat.gamemode);
    g.renderer.sky.skytexture = g.assets.texture(name)?;
    Ok(())
}
/// Starts the level that the rules name.
fn load_level(g: &mut GameState) -> Result<(), DoomError> {
    if g.doomstat.gamemode == GameMode::Commercial
        && matches!(
            g.doomstat.gameversion,
            GameVersion::Final2 | GameVersion::Chex
        )
    {
        set_sky(g)?;
    }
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
    setup_level(g)?;
    g.g_game.displayplayer = g.rules.consoleplayer;
    g.requests.action = None;
    g.input.gamekeydown.release_all();
    g.input.joystrafemove = 0;
    g.input.joyymove = 0;
    g.input.joyxmove = 0;
    g.input.mousey = 0;
    g.input.mousex = 0;
    g.g_game.paused = false;
    g.g_game.send_save = None;
    g.g_game.sendpause = false;
    g.input.mousearray.fill(false);
    g.input.joyarray.fill(false);
    if g.g_game.testcontrols {
        g.world.roster.players[g.rules.consoleplayer].message =
            Some("Press escape to quit.".into());
    }
    Ok(())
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
    if g.requests.action.is_none()
        && !g.demo.singledemo
        && (g.demo.demoplayback || g.g_game.gamestate == GameStateKind::Demoscreen)
    {
        let pressed = matches!(*ev, Event::KeyDown { .. })
            || matches!(*ev, Event::Mouse { buttons, .. } | Event::Joystick { buttons, .. } if buttons != 0);
        if pressed {
            g.ui.menu.open();
            return true;
        }
        return false;
    }
    if g.g_game.gamestate == GameStateKind::Level {
        if g.ui.hud.respond(ev, &mut g.world.roster, &g.rules) {
            return true;
        }
        if let Event::KeyDown { typed, .. } = *ev {
            type_cheat(g, typed);
        }
        if automap_responder(g, ev) {
            return true;
        }
    }
    if g.g_game.gamestate == GameStateKind::Finale
        && let Some(finale) = &mut g.ui.finale
        && finale.respond(ev, g.rules.fast_monsters, &mut g.cues)
    {
        return true;
    }
    if let Event::Mouse { dx, .. } = *ev
        && g.g_game.testcontrols
    {
        g.g_game.testcontrols_mousespeed = dx.wrapping_abs();
    }
    match *ev {
        Event::KeyDown { key, .. } if key == crate::m_controls::KEY_PREVWEAPON => {
            g.input.next_weapon = -1;
        }
        Event::KeyDown { key, .. } if key == crate::m_controls::KEY_NEXTWEAPON => {
            g.input.next_weapon = 1;
        }
        _ => {}
    }
    match *ev {
        Event::KeyDown { key, .. } => {
            if key == KEY_PAUSE {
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
            g.input.mousex = g.ui.menu.scale_mouse(dx);
            g.input.mousey = g.ui.menu.scale_mouse(dy);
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
fn perform(g: &mut GameState, action: GameAction) -> Result<(), DoomError> {
    match action {
        GameAction::LoadLevel => load_level(g)?,
        GameAction::NewGame {
            skill,
            episode,
            map,
        } => {
            back_to_one_player(g);
            init_new(g, skill, episode, map)?;
        }
        GameAction::LoadGame(file) => {
            if let Some(data) = g.host.read_file(&file) {
                load_game(g, &data)?;
            }
        }
        GameAction::SaveGame { slot } => save_game(g, slot)?,
        GameAction::PlayDemo(lump) => do_play_demo(g, &lump)?,
        GameAction::Completed { secret } => complete_level(g, secret),
        GameAction::Victory => start_finale(g),
        GameAction::NextLevel => {
            g.rules.gamemap = g.g_game.finished.next_map;
            load_level(g)?;
            g.g_game.viewactive = true;
        }
        GameAction::Screenshot => {
            save_screen_shot(g);
            g.world.roster.players[g.rules.consoleplayer].message = Some("screen shot".into());
        }
    }
    Ok(())
}
pub fn g_ticker(g: &mut GameState, commands: &[Ticcmd; MAXPLAYERS]) {
    for i in 0..MAXPLAYERS {
        if g.world.roster.playeringame[i]
            && g.world.roster.players[i].playerstate == PlayerState::Reborn
        {
            do_reborn(g, i);
        }
    }
    while let Some(action) = g.requests.action.take() {
        if let Err(e) = perform(g, action) {
            i_error(g, &e.to_string());
        }
    }
    let buf = (g.world.gametic / g.d_loop.ticdup % BACKUPTICS) as usize;
    for i in 0..MAXPLAYERS {
        if g.world.roster.playeringame[i] {
            g.world.roster.players[i].cmd = commands[i];
            if g.demo.demoplayback {
                read_demo_ticcmd(g, i);
            }
            if g.demo.demorecording {
                write_demo_ticcmd(g, i);
            }
            if g.world.roster.players[i].cmd.forwardmove > TURBOTHRESHOLD {
                g.g_game.turbodetected[i] = true;
            }
            if g.world.gametic & 31 == 0
                && (g.world.gametic >> 5) as usize % MAXPLAYERS == i
                && g.g_game.turbodetected[i]
            {
                let turbomessage =
                    ::alloc::format!("{} is turbo!", crate::hu_stuff::PLAYER_NAMES[i]);
                g.world.roster.players[g.rules.consoleplayer].message = Some(turbomessage.into());
                g.g_game.turbodetected[i] = false;
            }
            if g.rules.netgame && !g.demo.netdemo && g.world.gametic % g.d_loop.ticdup == 0 {
                if g.world.gametic > BACKUPTICS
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
                let mo = g.world.thinkers.get(g.world.roster.players[i].mo);
                g.g_game.consistancy[i][buf] =
                    mo.map_or(g.m_random.rndindex as Byte, |mo| mo.x.0 as Byte);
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
                        g.cues.pause();
                    } else {
                        g.cues.resume();
                    }
                }
                2 => {
                    if g.g_game.savedescription.is_empty() {
                        g.g_game.savedescription = String::from("NET g");
                    }
                    let slot =
                        (g.world.roster.players[i].cmd.buttons & BTS_SAVEMASK) >> BTS_SAVESHIFT;
                    g.requests.action = Some(GameAction::SaveGame {
                        slot: slot as usize,
                    });
                }
                _ => {}
            }
        }
    }
    match g.g_game.gamestate {
        GameStateKind::Level => {
            p_ticker(g);
            for warning in core::mem::take(&mut g.requests.warnings) {
                host_eprintln!(g, "{}", warning);
            }
            if core::mem::take(&mut g.requests.stop_automap) && g.ui.automap.is_active() {
                am_map::close(g);
            }
            let random = g.m_random.random_2();
            g.ui.status_bar.tick(&g.world, &g.rules, random);
            g.ui.automap.tick(&g.world);
            g.ui.hud.tick(
                &mut g.world.roster,
                &g.rules,
                g.doomstat.gamemode,
                g.ui.menu.show_messages(),
                &mut g.cues,
            );
        }
        GameStateKind::Intermission => {
            if let Some(intermission) = &mut g.ui.intermission
                && intermission.tick(&mut g.world.roster, &mut g.cues, &mut g.m_random)
            {
                leave_intermission(g);
            }
        }
        GameStateKind::Finale => {
            let request = g.ui.finale.as_mut().and_then(|finale| {
                finale.tick(&g.world.roster, g.rules.fast_monsters, &mut g.cues)
            });
            match request {
                Some(f_finale::Request::Wipe) => {
                    g.d_main.wipegamestate = GameStateKind::ForceWipe;
                }
                Some(f_finale::Request::NextLevel) => {
                    g.requests.action = Some(GameAction::NextLevel);
                }
                None => {}
            }
        }
        GameStateKind::Demoscreen => {
            page_ticker(g);
        }
        _ => {}
    };
}
pub fn player_finish_level(
    roster: &mut RosterState,
    thinkers: &mut crate::p_tick::Thinkers,
    player: usize,
) {
    let p = &mut roster.players[player];
    p.powers.fill(0);
    p.cards.fill(false);
    thinkers[p.mobj()].flags.remove(MobjFlags::SHADOW);
    p.extralight = 0;
    p.fixedcolormap = 0;
    p.damagecount = 0;
    p.bonuscount = 0;
}
pub fn player_reborn(roster: &mut RosterState, player: usize) {
    let old = roster.players[player].clone();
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
    p.readyweapon = WeaponType::Pistol;
    p.pendingweapon = Some(WeaponType::Pistol);
    p.weaponowned[WeaponType::Fist] = true;
    p.weaponowned[WeaponType::Pistol] = true;
    p.ammo[AmmoType::Clip] = DEH_INITIAL_BULLETS;
    p.maxammo = crate::p_inter::MAXAMMO;
}
pub fn check_spot(g: &mut GameState, playernum: usize, mthing: Mapthing) -> bool {
    let body = g.world.roster.players[playernum].mo;
    let Some(mo) = g.world.thinkers.current(body) else {
        for i in 0..playernum {
            let other = g.world.player_mobj(PlayerRef(i));
            if other.x == Fixed::from_map(mthing.x) && other.y == Fixed::from_map(mthing.y) {
                return false;
            }
        }
        return true;
    };
    let x: Fixed = Fixed::from_map(mthing.x);
    let y: Fixed = Fixed::from_map(mthing.y);
    if !check_position(&mut g.sim(), mo, x, y).0 {
        return false;
    }
    if g.world.roster.bodyque.len() >= BODYQUESIZE
        && let Some(oldest) = g.world.roster.bodyque.pop_front()
    {
        remove_mobj(&mut g.sim(), oldest);
    }
    g.world.roster.bodyque.push_back(mo);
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
        s_start_sound(&mut g.sim(), SoundOrigin::Mobj(mo), Sfx::Telept);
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
            g.world.level.deathmatchstarts[i].kind = (playernum + 1) as i32;
            spawn_player(g, g.world.level.deathmatchstarts[i]);
            return;
        }
    }
    spawn_player(g, g.world.level.playerstarts[playernum]);
}
pub fn do_reborn(g: &mut GameState, playernum: usize) {
    if !g.rules.netgame {
        g.requests.action = Some(GameAction::LoadLevel);
    } else {
        g.world.player_mobj_mut(PlayerRef(playernum)).player = None;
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
                g.world.level.playerstarts[i].kind = (playernum + 1) as i32;
                spawn_player(g, g.world.level.playerstarts[i]);
                g.world.level.playerstarts[i].kind = (i + 1) as i32;
                return;
            }
        }
        spawn_player(g, g.world.level.playerstarts[playernum]);
    };
}
/// What follows on a level.
enum After {
    /// The end of the episode.
    Victory,
    Level(usize),
}
/// The level after the one that is finished. Vanilla has no answer for a secret exit where there
/// should be none; the level then follows that followed on the last finished level.
fn level_after(g: &GameState, secret: bool) -> After {
    let GameRules {
        gameepisode,
        gamemap,
        ..
    } = g.rules;
    let next = if g.doomstat.gamemode == GameMode::Commercial {
        match (gamemap, secret) {
            (15, true) => Some(31),
            (31, true) => Some(32),
            (_, true) => None,
            (31 | 32, false) => Some(16),
            (_, false) => Some(gamemap + 1),
        }
    } else if gamemap == 8 || gamemap == 5 && g.doomstat.gameversion == GameVersion::Chex {
        return After::Victory;
    } else if secret {
        Some(9)
    } else if gamemap == 9 {
        match gameepisode {
            1 => Some(4),
            2 => Some(6),
            3 => Some(7),
            4 => Some(3),
            _ => None,
        }
    } else {
        Some(gamemap + 1)
    };
    After::Level(next.unwrap_or(g.g_game.finished.next_map))
}
/// The time in seconds in which one should finish the level.
fn par_time(rules: &GameRules, gamemode: GameMode) -> i32 {
    match rules.gameepisode {
        _ if gamemode == GameMode::Commercial => CPARS[rules.gamemap - 1],
        episode @ ..4 => PARS[episode][rules.gamemap],
        // Vanilla has no times for the fourth episode and shows some of Doom II.
        _ => CPARS[rules.gamemap],
    }
}
/// Leaves the level for the intermission, or for the finale of the episode.
fn complete_level(g: &mut GameState, secret: bool) {
    let commercial = g.doomstat.gamemode == GameMode::Commercial;
    // some releases of Doom II lack the secret levels
    let secret = secret && !(commercial && g.w_wad.check_num_for_name("map31").is_none());
    for i in 0..MAXPLAYERS {
        if g.world.roster.playeringame[i] {
            player_finish_level(&mut g.world.roster, &mut g.world.thinkers, i);
        }
    }
    if g.ui.automap.is_active() {
        am_map::close(g);
    }
    let next_map = match level_after(g, secret) {
        After::Victory => {
            g.requests.action = Some(GameAction::Victory);
            return;
        }
        After::Level(map) => map,
    };
    let roster = &mut g.world.roster;
    if !commercial && g.rules.gamemap == 9 {
        for player in &mut roster.players {
            player.didsecret = true;
        }
    }
    let leveltime = g.world.thinkers.leveltime;
    g.g_game.finished = FinishedLevel {
        episode: g.rules.gameepisode,
        map: g.rules.gamemap,
        next_map,
        secret_exit: secret,
        did_secret: roster.players[g.rules.consoleplayer].didsecret,
        kills: roster.totalkills,
        items: roster.totalitems,
        secrets: roster.totalsecret,
        par_time: TICRATE * par_time(&g.rules, g.doomstat.gamemode),
        time: leveltime,
        player: g.rules.consoleplayer,
        players: core::array::from_fn(|i| {
            let player = &roster.players[i];
            PlayerResult {
                in_game: roster.playeringame[i],
                kills: player.killcount,
                items: player.itemcount,
                secrets: player.secretcount,
                frags: player.frags,
            }
        }),
    };
    g.g_game.gamestate = GameStateKind::Intermission;
    g.g_game.viewactive = false;
    g.ui.automap.hide();
    start_intermission(g);
}
/// After the intermission comes the next level, or in Doom II sometimes a text before it.
fn leave_intermission(g: &mut GameState) {
    let secret = g.g_game.finished.secret_exit;
    if secret {
        g.world.roster.players[g.rules.consoleplayer].didsecret = true;
    }
    let has_text = g.doomstat.gamemode == GameMode::Commercial
        && match g.rules.gamemap {
            15 | 31 => secret,
            6 | 11 | 20 | 30 => true,
            _ => false,
        };
    if has_text {
        start_finale(g);
    } else {
        g.requests.action = Some(GameAction::NextLevel);
    }
}
fn load_game(g: &mut GameState, data: &[u8]) -> Result<(), DoomError> {
    let Some((header, save)) = savegame::parse(data)? else {
        // another format or version
        return Ok(());
    };
    // Set before init_new, as in vanilla: it then sees no change of skill.
    g.rules.gameskill = header.skill;
    g.rules.gameepisode = header.episode;
    g.rules.gamemap = header.map;
    g.world.roster.playeringame = header.playeringame;
    init_new(g, header.skill, header.episode, header.map)?;
    g.world.thinkers.leveltime = header.leveltime;
    savegame::restore(g, save)?;
    if g.renderer.main.setsizeneeded {
        execute_set_view_size(g);
    }
    fill_back_screen(g);
    Ok(())
}
/// Writes the file under another name first, so that the old one survives a failure.
fn save_game(g: &mut GameState, slot: usize) -> Result<(), DoomError> {
    let temporary = temp_save_game_file(&g.d_main);
    let description = g.g_game.savedescription.clone();
    let data = savegame::write(g, &description)?;
    if !g.host.write_file(&temporary, &data) {
        let recovery = temp_file("recovery.dsg");
        let recovered = g.host.write_file(&recovery, &data);
        return Err(DoomError::SavegameNotWritten {
            file: temporary,
            recovery,
            recovered,
        });
    }
    let file = save_game_file(&g.d_main, slot);
    g.host.remove_file(&file);
    g.host.rename_file(&temporary, &file);
    g.g_game.savedescription.clear();
    g.world.roster.players[g.rules.consoleplayer].message = Some("game saved.".into());
    fill_back_screen(g);
    Ok(())
}
/// Ends what a net game or a demo has set.
fn back_to_one_player(g: &mut GameState) {
    g.demo.demoplayback = false;
    g.demo.netdemo = false;
    g.rules.netgame = false;
    g.rules.deathmatch = 0;
    g.world.roster.playeringame[1..].fill(false);
    g.rules.respawn_option = false;
    g.rules.fast_option = false;
    g.rules.no_monsters = false;
    g.rules.consoleplayer = 0;
}
/// Starts a game with the players and options of the rules.
pub fn init_new(
    g: &mut GameState,
    skill: Skill,
    mut episode: usize,
    map: usize,
) -> Result<(), DoomError> {
    if g.g_game.paused {
        g.g_game.paused = false;
        g.cues.resume();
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
    let map = if g.doomstat.gamemode == GameMode::Commercial {
        map.max(1)
    } else {
        map.clamp(1, 9)
    };
    clear_random(&mut g.m_random);
    g.rules.respawnmonsters = skill == Skill::Nightmare || g.rules.respawn_option;
    g.rules.fast_monsters = skill == Skill::Nightmare || g.rules.fast_option;
    for player in &mut g.world.roster.players {
        player.playerstate = PlayerState::Reborn;
    }
    g.g_game.usergame = true;
    g.g_game.paused = false;
    g.demo.demoplayback = false;
    g.ui.automap.hide();
    g.rules.gameepisode = episode;
    g.rules.gamemap = map;
    g.rules.gameskill = skill;
    g.g_game.viewactive = true;
    set_sky(g)?;
    load_level(g)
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
        }
        increase_demo_buffer(&mut g.demo);
    }
    read_demo_ticcmd(g, pnum);
}
pub fn record_demo(g_game: &mut FlowState, demo: &mut crate::demo::DemoState, name: &str) {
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
    demo_write(&mut g.demo, g.rules.respawn_option as Byte);
    demo_write(&mut g.demo, g.rules.fast_option as Byte);
    demo_write(&mut g.demo, g.rules.no_monsters as Byte);
    demo_write(&mut g.demo, g.rules.consoleplayer as Byte);
    for i in 0..MAXPLAYERS {
        demo_write(&mut g.demo, g.world.roster.playeringame[i] as Byte);
    }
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
fn do_play_demo(g: &mut GameState, lump: &str) -> Result<(), DoomError> {
    let mut lump = g.w_wad.lump_vec_name(lump);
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
        host_print!(
            g,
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
    g.rules.respawn_option = (demo_read(&mut g.demo)) != 0;
    g.rules.fast_option = (demo_read(&mut g.demo)) != 0;
    g.rules.no_monsters = (demo_read(&mut g.demo)) != 0;
    g.rules.consoleplayer = demo_read(&mut g.demo) as usize;
    for i in 0..MAXPLAYERS {
        g.world.roster.playeringame[i] = (demo_read(&mut g.demo)) != 0;
    }
    if g.world.roster.playeringame[1_usize] {
        g.rules.netgame = true;
        g.demo.netdemo = true;
    }
    init_new(g, skill, episode, map)?;
    g.demo.starttime = get_time(&mut *g.host, &mut g.i_timer);
    g.g_game.usergame = false;
    g.demo.demoplayback = true;
    Ok(())
}
pub fn time_demo(
    demo: &mut crate::demo::DemoState,
    config: &mut crate::config::Config,
    d_loop: &mut crate::d_loop::LoopState,
    requests: &mut Requests,
    lump: &str,
) {
    demo.nodrawers = config.nodraw;
    demo.timingdemo = true;
    d_loop.singletics = true;
    requests.play_demo(lump);
}
pub fn check_demo_status(g: &mut GameState) -> bool {
    if g.demo.timingdemo {
        let endtime: i32 = get_time(&mut *g.host, &mut g.i_timer);
        let realtics: i32 = endtime - g.demo.starttime;
        let fps: f32 = g.world.gametic as f32 * TICRATE as f32 / realtics as f32;
        g.demo.timingdemo = false;
        g.demo.demoplayback = false;
        i_error(
            g,
            &::alloc::format!(
                "timed {} gametics in {} realtics ({:.6} fps)",
                g.world.gametic,
                realtics,
                fps as f64
            ),
        );
    }
    if g.demo.demoplayback {
        back_to_one_player(g);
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
    pub gamestate: GameStateKind,
    pub paused: bool,
    pub sendpause: bool,
    /// The slot to save to, until the next command carries it.
    send_save: Option<usize>,
    pub usergame: bool,
    pub viewactive: bool,
    pub turbodetected: [bool; 4],
    pub displayplayer: usize,
    pub testcontrols: bool,
    pub testcontrols_mousespeed: i32,
    savedescription: String,
    /// The level before this one, or the one whose intermission is shown.
    pub finished: FinishedLevel,
    pub consistancy: [[Byte; 128]; 4],
}
impl FlowState {
    pub const fn new() -> Self {
        Self {
            carry: 0_i16,
            gamestate: GameStateKind::Level,
            paused: false,
            sendpause: false,
            send_save: None,
            usergame: false,
            viewactive: false,
            turbodetected: [false; 4],
            displayplayer: 0,
            testcontrols: false,
            testcontrols_mousespeed: 0,
            savedescription: String::new(),
            finished: FinishedLevel::new(),
            consistancy: [[0; 128]; 4],
        }
    }
}
impl FlowState {
    /// Saves the game with the next command.
    pub fn save_game(&mut self, slot: usize, description: &str) {
        self.send_save = Some(slot);
        // vanilla copied into a 32 byte buffer
        let length = description.len().min(31);
        self.savedescription =
            String::from_utf8_lossy(&description.as_bytes()[..length]).into_owned();
    }
}

/// How a level ended, for the intermission.
#[derive(Copy, Clone)]
pub struct FinishedLevel {
    pub episode: usize,
    pub map: usize,
    pub next_map: usize,
    pub secret_exit: bool,
    /// The player has been on the secret level of this episode.
    pub did_secret: bool,
    /// How much there was in the level.
    pub kills: i32,
    pub items: i32,
    pub secrets: i32,
    /// In tics, as `time`.
    pub par_time: i32,
    pub time: i32,
    pub player: usize,
    pub players: [PlayerResult; MAXPLAYERS],
}
#[derive(Copy, Clone)]
pub struct PlayerResult {
    pub in_game: bool,
    pub kills: i32,
    pub items: i32,
    pub secrets: i32,
    pub frags: [i32; MAXPLAYERS],
}
impl FinishedLevel {
    const fn new() -> Self {
        Self {
            episode: 1,
            map: 1,
            next_map: 1,
            secret_exit: false,
            did_secret: false,
            kills: 0,
            items: 0,
            secrets: 0,
            par_time: 0,
            time: 0,
            player: 0,
            players: [PlayerResult {
                in_game: false,
                kills: 0,
                items: 0,
                secrets: 0,
                frags: [0; MAXPLAYERS],
            }; MAXPLAYERS],
        }
    }
}

crate::index_ref!(PlayerRef, Player, RosterState, players);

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
