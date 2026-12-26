//! The main loop: builds the commands of the coming tics from the input and runs the tics that are
//! due (C: main_loop.c).
use crate::game::GameState;
use crate::game::events::poll_events;
use crate::game::flow::respond;
use crate::game::input::build_command;
use crate::game::net::{NetGameSettings, run_tic};
use crate::prelude::*;
use crate::sound::channels::play_cues;
use crate::ui::menu::respond_menu;

pub const BACKUP_TICS: i32 = 128;

/// What all players do in one tic.
#[derive(Copy, Clone)]
pub struct TicCommands {
    pub commands: [TicCommand; MAX_PLAYERS],
    pub in_game: [bool; MAX_PLAYERS],
}

/// How far the building and the running of tics have come. Tics here are counted in steps of
/// `ticdup` tics of the game.
pub struct LoopState {
    /// Tics whose commands are built, by number modulo `BACKUP_TICS`.
    tics: [TicCommands; BACKUP_TICS as usize],
    /// The next tic to build commands for.
    make_tic: i32,
    /// Runs one tic for each frame, however long it takes; to measure the speed.
    pub single_tics: bool,
    local_player: usize,
    /// How many tics of the game each command is used for.
    pub ticdup: i32,
    new_sync: bool,
    /// When commands were last built.
    last_time: i32,
    /// When tics were last run.
    last_entered: i32,
}
impl LoopState {
    pub const fn new() -> Self {
        Self {
            tics: [TicCommands {
                commands: [TicCommand::zeroed(); MAX_PLAYERS],
                in_game: [false; MAX_PLAYERS],
            }; BACKUP_TICS as usize],
            make_tic: 0,
            single_tics: false,
            local_player: 0,
            ticdup: 1,
            new_sync: true,
            last_time: 0,
            last_entered: 0,
        }
    }
    pub fn make_tic(&self) -> i32 {
        self.make_tic
    }
}

/// The settings that all players agreed on: without a network, those of this player.
pub fn start_net_game(main_loop: &mut LoopState, settings: NetGameSettings) -> NetGameSettings {
    main_loop.ticdup = settings.ticdup;
    main_loop.new_sync = settings.new_sync;
    settings
}

/// The number of tics that ran.
fn tics_run(g: &GameState) -> i32 {
    g.world.gametic / g.main_loop.ticdup
}
fn loop_time(g: &mut GameState) -> i32 {
    g.time() / g.main_loop.ticdup
}
fn command_time(g: &mut GameState) -> i32 {
    g.time_ms() * TICRATE / 1000 / g.main_loop.ticdup
}

pub fn start_game_loop(g: &mut GameState) {
    g.main_loop.last_time = command_time(g);
}

/// Hands the input to the menu and, if it has no use for it, to the game.
fn process_events(g: &mut GameState) {
    let events = poll_events(g);
    if g.release.is_store_demo {
        return;
    }
    for event in events {
        if !respond_menu(g, &event) {
            respond(g, &event);
        }
    }
}

/// Handles the input and builds the command of the next tic; false if enough are waiting already.
fn build_new_tic(g: &mut GameState) -> bool {
    process_events(g);
    g.ui.menu.tick();
    play_cues(g);
    // with the new sync, build at most two tics ahead
    let limit = if g.main_loop.new_sync { 3 } else { 5 };
    let make_tic = g.main_loop.make_tic;
    if make_tic - tics_run(g) >= limit {
        return false;
    }
    let command = build_command(g, make_tic);
    let player = g.main_loop.local_player;
    let tic = &mut g.main_loop.tics[(make_tic % BACKUP_TICS) as usize];
    tic.commands[player] = command;
    tic.in_game[player] = true;
    g.main_loop.make_tic += 1;
    true
}

/// Builds the commands of the tics since the last call.
pub fn net_update(g: &mut GameState) {
    if g.main_loop.single_tics {
        return;
    }
    let now = command_time(g);
    let new_tics = now - g.main_loop.last_time;
    g.main_loop.last_time = now;
    for _ in 0..new_tics {
        if !build_new_tic(g) {
            break;
        }
    }
}

/// Runs the tics that are due, at least one; waits for it if there is none yet.
pub fn try_run_tics(g: &mut GameState) {
    let entered = loop_time(g);
    let elapsed = entered - g.main_loop.last_entered;
    g.main_loop.last_entered = entered;
    if g.main_loop.single_tics {
        build_new_tic(g);
    } else {
        net_update(g);
    }
    let available = g.main_loop.make_tic - tics_run(g);
    let due = if g.main_loop.new_sync {
        available
    } else if elapsed < available - 1 {
        // catches up slowly
        elapsed + 1
    } else {
        elapsed.min(available)
    };
    let due = due.max(1);
    while g.main_loop.make_tic < tics_run(g) + due {
        net_update(g);
        if loop_time(g) > entered {
            // lets the screen and the menu go on
            return;
        }
        g.host.sleep_ms(1);
    }
    for _ in 0..due {
        let number = (tics_run(g) % BACKUP_TICS) as usize;
        let mut tic = g.main_loop.tics[number];
        for (player, in_game) in tic.in_game.iter_mut().enumerate() {
            // without a network, nobody else is there
            *in_game &= player == g.main_loop.local_player;
        }
        for _ in 0..g.main_loop.ticdup {
            run_tic(g, &tic);
            play_cues(g);
            g.world.gametic += 1;
            // chat and buttons like pause must not be repeated
            for command in &mut tic.commands {
                command.chat_char = 0;
                if command.buttons & BT_SPECIAL != 0 {
                    command.buttons = 0;
                }
            }
        }
        net_update(g);
    }
}
