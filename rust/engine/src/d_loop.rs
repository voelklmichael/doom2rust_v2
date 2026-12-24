//! Main game loop: tic accumulation, ticcmd building and network-style tic sync (C: d_loop.c).
use crate::game::GameState;
use crate::i_system::{at_exit, i_error};
use crate::i_timer::{get_time, get_time_ms, i_sleep};
use crate::i_video::start_tic;
use crate::s_sound::play_cues;
use crate::types::*;
pub fn get_make_tic(d_loop: &crate::d_loop::LoopState) -> i32 {
    d_loop.maketic
}
fn get_adjusted_time(g: &mut GameState) -> i32 {
    let mut time_ms: i32 = get_time_ms(&mut *g.host, &mut g.i_timer);
    if g.d_loop.new_sync {
        time_ms += g.d_loop.offsetms.0 / FRACUNIT.0;
    }
    time_ms * TICRATE / 1000
}
#[allow(deprecated)]
fn build_new_tic(g: &mut GameState) -> bool {
    let mut cmd: Ticcmd = Ticcmd {
        forwardmove: 0,
        sidemove: 0,
        angleturn: 0,
        chatchar: 0,
        buttons: 0,
        consistancy: 0,
    };
    let gameticdiv: i32 = g.d_loop.gametic / g.d_loop.ticdup;
    start_tic(g);
    let li = g
        .d_loop
        .loop_interface
        .expect("loop interface not registered");
    (li.process_events_hook)(g);
    (li.run_menu)(g);
    play_cues(g);
    if g.dummy.drone {
        return false;
    }
    if g.d_loop.new_sync {
        if !g.dummy.net_client_connected && g.d_loop.maketic - gameticdiv > 2 {
            return false;
        }
        if g.d_loop.maketic - gameticdiv > 8 {
            return false;
        }
    } else if g.d_loop.maketic - gameticdiv >= 5 {
        return false;
    }
    let maketic = g.d_loop.maketic;
    (li.build_ticcmd_hook)(g, &mut cmd, maketic);
    g.d_loop.ticdata[(g.d_loop.maketic % BACKUPTICS) as usize].cmds
        [g.d_loop.localplayer as usize] = cmd;
    g.d_loop.ticdata[(g.d_loop.maketic % BACKUPTICS) as usize].ingame
        [g.d_loop.localplayer as usize] = true;
    g.d_loop.maketic += 1;
    true
}
pub fn net_update(g: &mut GameState) {
    if g.d_loop.singletics {
        return;
    }
    let nowtime: i32 = get_adjusted_time(g) / g.d_loop.ticdup;
    let mut newtics: i32 = nowtime - g.d_loop.lasttime;
    g.d_loop.lasttime = nowtime;
    if g.d_loop.skiptics <= newtics {
        newtics -= g.d_loop.skiptics;
        g.d_loop.skiptics = 0;
    } else {
        g.d_loop.skiptics -= newtics;
        newtics = 0;
    }
    for _ in 0..newtics {
        if !build_new_tic(g) {
            break;
        }
    }
}
pub fn start_game_loop(g: &mut GameState) {
    g.d_loop.lasttime = get_adjusted_time(g) / g.d_loop.ticdup;
}
pub fn start_net_game(
    d_loop: &mut crate::d_loop::LoopState,
    settings: &mut NetGamesettings,
    _callback: NetgameStartupCallback,
) {
    settings.consoleplayer = 0;
    settings.num_players = 1;
    settings.player_classes[0_usize] = d_loop.player_class;
    settings.new_sync = false;
    settings.extratics = 1;
    settings.ticdup = 1;
    d_loop.ticdup = settings.ticdup;
    d_loop.new_sync = settings.new_sync;
}
pub fn init_net_game(g: &mut GameState, connect_data: &mut NetConnectData) -> bool {
    let result: bool = false;
    at_exit(&mut g.i_system, quit_net_game, true);
    g.d_loop.player_class = connect_data.player_class;
    result
}
pub fn quit_net_game(_g: &mut GameState) {}
fn get_low_tic(d_loop: &crate::d_loop::LoopState) -> i32 {
    let lowtic: i32 = d_loop.maketic;
    lowtic
}
fn old_net_sync(d_loop: &mut crate::d_loop::LoopState) {
    d_loop.frameon += 1;
    let Some(keyplayer) = d_loop
        .local_playeringame
        .iter()
        .take(NET_MAXPLAYERS as usize)
        .position(|&in_game| in_game)
    else {
        return;
    };
    let keyplayer = keyplayer as i32;
    if d_loop.localplayer != keyplayer {
        if d_loop.maketic <= d_loop.recvtic {
            d_loop.lasttime -= 1;
        }
        d_loop.frameskip[(d_loop.frameon & 3) as usize] =
            (d_loop.oldnettics > d_loop.recvtic) as i32;
        d_loop.oldnettics = d_loop.maketic;
        if d_loop.frameskip[0_usize] != 0
            && d_loop.frameskip[1_usize] != 0
            && d_loop.frameskip[2_usize] != 0
            && d_loop.frameskip[3_usize] != 0
        {
            d_loop.skiptics = 1;
        }
    }
}
#[allow(deprecated)]
fn players_in_game(dummy: &crate::dummy::DummyState, d_loop: &crate::d_loop::LoopState) -> bool {
    let mut result: bool = false;
    if dummy.net_client_connected {
        for i in 0_u32..NET_MAXPLAYERS as u32 {
            result = result || d_loop.local_playeringame[i as usize];
        }
    }
    if !dummy.drone {
        result = true;
    }
    result
}
fn single_player_clear(localplayer: i32, set: &mut TiccmdSet) {
    for (i, ingame) in set
        .ingame
        .iter_mut()
        .enumerate()
        .take(NET_MAXPLAYERS as usize)
    {
        if i != localplayer as u32 as usize {
            *ingame = false;
        }
    }
}
#[allow(deprecated)]
pub fn try_run_tics(g: &mut GameState) {
    let mut counts: i32;
    let entertic: i32 = get_time(&mut *g.host, &mut g.i_timer) / g.d_loop.ticdup;
    let realtics: i32 = entertic - g.d_loop.oldentertics;
    g.d_loop.oldentertics = entertic;
    if g.d_loop.singletics {
        build_new_tic(g);
    } else {
        net_update(g);
    }
    let mut lowtic: i32 = get_low_tic(&g.d_loop);
    let availabletics: i32 = lowtic - g.d_loop.gametic / g.d_loop.ticdup;
    if g.d_loop.new_sync {
        counts = availabletics;
    } else {
        if realtics < availabletics - 1 {
            counts = realtics + 1;
        } else if realtics < availabletics {
            counts = realtics;
        } else {
            counts = availabletics;
        }
        if counts < 1 {
            counts = 1;
        }
        if g.dummy.net_client_connected {
            old_net_sync(&mut g.d_loop);
        }
    }
    if counts < 1 {
        counts = 1;
    }
    while !players_in_game(&g.dummy, &g.d_loop)
        || lowtic < g.d_loop.gametic / g.d_loop.ticdup + counts
    {
        net_update(g);
        lowtic = get_low_tic(&g.d_loop);
        if lowtic < g.d_loop.gametic / g.d_loop.ticdup {
            i_error(g, "TryRunTics: lowtic < gametic");
        }
        if get_time(&mut *g.host, &mut g.i_timer) / g.d_loop.ticdup - entertic > 0 {
            return;
        }
        i_sleep(&mut *g.host, 1);
    }
    while counts != 0 {
        counts -= 1;
        if !players_in_game(&g.dummy, &g.d_loop) {
            return;
        }
        let set_idx = (g.d_loop.gametic / g.d_loop.ticdup % BACKUPTICS) as usize;
        if !g.dummy.net_client_connected {
            let lp = g.d_loop.localplayer;
            single_player_clear(lp, &mut g.d_loop.ticdata[set_idx]);
        }
        for _ in 0..g.d_loop.ticdup {
            if g.d_loop.gametic / g.d_loop.ticdup > lowtic {
                i_error(g, "gametic>lowtic");
            }
            let set = g.d_loop.ticdata[set_idx];
            g.d_loop.local_playeringame = set.ingame;
            let li = g
                .d_loop
                .loop_interface
                .expect("loop interface not registered");
            (li.run_tic)(g, &set);
            play_cues(g);
            g.d_loop.gametic += 1;
            g.d_loop.ticdata[set_idx].ticdup_squash();
        }
        net_update(g);
    }
}
pub fn register_loop_callbacks(d_loop: &mut crate::d_loop::LoopState, i: LoopInterface) {
    d_loop.loop_interface = Some(i);
}

pub struct LoopState {
    pub oldentertics: i32,
    pub ticdata: [TiccmdSet; 128],
    pub maketic: i32,
    pub recvtic: i32,
    pub gametic: i32,
    pub singletics: bool,
    pub localplayer: i32,
    pub skiptics: i32,
    pub ticdup: i32,
    pub offsetms: Fixed,
    pub new_sync: bool,
    pub loop_interface: Option<LoopInterface>,
    pub local_playeringame: [bool; 8],
    pub player_class: i32,
    pub lasttime: i32,
    pub frameon: i32,
    pub frameskip: [i32; 4],
    pub oldnettics: i32,
}
impl LoopState {
    pub const fn new() -> Self {
        Self {
            oldentertics: 0,
            ticdata: [TiccmdSet {
                cmds: [Ticcmd {
                    forwardmove: 0,
                    sidemove: 0,
                    angleturn: 0,
                    chatchar: 0,
                    buttons: 0,
                    consistancy: 0,
                }; 8],
                ingame: [false; 8],
            }; 128],
            maketic: 0,
            recvtic: 0,
            gametic: 0,
            singletics: false,
            localplayer: 0,
            skiptics: 0,
            ticdup: 0,
            offsetms: Fixed(0),
            new_sync: true,
            loop_interface: None,
            local_playeringame: [false; 8],
            player_class: 0,
            lasttime: 0,
            frameon: 0,
            frameskip: [0; 4],
            oldnettics: 0,
        }
    }
}

pub type NetgameStartupCallback = Option<fn(&mut GameState, i32, i32) -> bool>;
pub const NET_MAXPLAYERS: i32 = 8;

impl TiccmdSet {
    fn ticdup_squash(&mut self) {
        for cmd in self.cmds.iter_mut().take(NET_MAXPLAYERS as usize) {
            cmd.chatchar = 0;
            if cmd.buttons & BT_SPECIAL != 0 {
                cmd.buttons = 0;
            }
        }
    }
}
