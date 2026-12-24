//! The main loop: builds the commands of the coming tics from the input and runs the tics that are
//! due (C: d_loop.c).
use crate::game::GameState;
use crate::game::events::poll_events;
use crate::game::flow::g_responder;
use crate::game::input::build_ticcmd;
use crate::game::net::{NetGameSettings, run_tic};
use crate::sound::channels::play_cues;
use crate::types::*;
use crate::ui::menu::menu_responder;

/// What all players do in one tic.
#[derive(Copy, Clone)]
pub struct TicCommands {
    pub commands: [Ticcmd; MAXPLAYERS],
    pub in_game: [bool; MAXPLAYERS],
}

/// How far the building and the running of tics have come. Tics here are counted in steps of
/// `ticdup` tics of the game.
pub struct LoopState {
    /// Tics whose commands are built, by number modulo `BACKUPTICS`.
    tics: [TicCommands; BACKUPTICS as usize],
    /// The next tic to build commands for.
    maketic: i32,
    /// Runs one tic for each frame, however long it takes; to measure the speed.
    pub singletics: bool,
    localplayer: usize,
    /// How many tics of the game each command is used for.
    pub ticdup: i32,
    new_sync: bool,
    /// When commands were last built.
    lasttime: i32,
    /// When tics were last run.
    oldentertics: i32,
}
impl LoopState {
    pub const fn new() -> Self {
        Self {
            tics: [TicCommands {
                commands: [Ticcmd::zeroed(); MAXPLAYERS],
                in_game: [false; MAXPLAYERS],
            }; BACKUPTICS as usize],
            maketic: 0,
            singletics: false,
            localplayer: 0,
            ticdup: 1,
            new_sync: true,
            lasttime: 0,
            oldentertics: 0,
        }
    }
    pub fn maketic(&self) -> i32 {
        self.maketic
    }
}

/// The settings that all players agreed on: without a network, those of this player.
pub fn start_net_game(d_loop: &mut LoopState, settings: NetGameSettings) -> NetGameSettings {
    d_loop.ticdup = settings.ticdup;
    d_loop.new_sync = settings.new_sync;
    settings
}

/// The number of tics that ran.
fn tics_run(g: &GameState) -> i32 {
    g.world.gametic / g.d_loop.ticdup
}
fn loop_time(g: &mut GameState) -> i32 {
    g.time() / g.d_loop.ticdup
}
fn command_time(g: &mut GameState) -> i32 {
    g.time_ms() * TICRATE / 1000 / g.d_loop.ticdup
}

pub fn start_game_loop(g: &mut GameState) {
    g.d_loop.lasttime = command_time(g);
}

/// Hands the input to the menu and, if it has no use for it, to the game.
fn process_events(g: &mut GameState) {
    let events = poll_events(g);
    if g.edition.is_store_demo {
        return;
    }
    for event in events {
        if !menu_responder(g, &event) {
            g_responder(g, &event);
        }
    }
}

/// Handles the input and builds the command of the next tic; false if enough are waiting already.
fn build_new_tic(g: &mut GameState) -> bool {
    process_events(g);
    g.ui.menu.tick();
    play_cues(g);
    // with the new sync, build at most two tics ahead
    let limit = if g.d_loop.new_sync { 3 } else { 5 };
    let maketic = g.d_loop.maketic;
    if maketic - tics_run(g) >= limit {
        return false;
    }
    let command = build_ticcmd(g, maketic);
    let player = g.d_loop.localplayer;
    let tic = &mut g.d_loop.tics[(maketic % BACKUPTICS) as usize];
    tic.commands[player] = command;
    tic.in_game[player] = true;
    g.d_loop.maketic += 1;
    true
}

/// Builds the commands of the tics since the last call.
pub fn net_update(g: &mut GameState) {
    if g.d_loop.singletics {
        return;
    }
    let now = command_time(g);
    let new_tics = now - g.d_loop.lasttime;
    g.d_loop.lasttime = now;
    for _ in 0..new_tics {
        if !build_new_tic(g) {
            break;
        }
    }
}

/// Runs the tics that are due, at least one; waits for it if there is none yet.
pub fn try_run_tics(g: &mut GameState) {
    let entered = loop_time(g);
    let elapsed = entered - g.d_loop.oldentertics;
    g.d_loop.oldentertics = entered;
    if g.d_loop.singletics {
        build_new_tic(g);
    } else {
        net_update(g);
    }
    let available = g.d_loop.maketic - tics_run(g);
    let due = if g.d_loop.new_sync {
        available
    } else if elapsed < available - 1 {
        // catches up slowly
        elapsed + 1
    } else {
        elapsed.min(available)
    };
    let due = due.max(1);
    while g.d_loop.maketic < tics_run(g) + due {
        net_update(g);
        if loop_time(g) > entered {
            // lets the screen and the menu go on
            return;
        }
        g.host.sleep_ms(1);
    }
    for _ in 0..due {
        let number = (tics_run(g) % BACKUPTICS) as usize;
        let mut tic = g.d_loop.tics[number];
        for (player, in_game) in tic.in_game.iter_mut().enumerate() {
            // without a network, nobody else is there
            *in_game &= player == g.d_loop.localplayer;
        }
        for _ in 0..g.d_loop.ticdup {
            run_tic(g, &tic);
            play_cues(g);
            g.world.gametic += 1;
            // chat and buttons like pause must not be repeated
            for command in &mut tic.commands {
                command.chatchar = 0;
                if command.buttons & BT_SPECIAL != 0 {
                    command.buttons = 0;
                }
            }
        }
        net_update(g);
    }
}
