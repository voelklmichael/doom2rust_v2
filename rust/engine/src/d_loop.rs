//! Main game loop: tic accumulation, ticcmd building and network-style tic sync (C: d_loop.c).
use crate::game::GameState;
use crate::i_system::{I_AtExit, I_Error};
use crate::i_timer::{I_GetTime, I_GetTimeMS, I_Sleep};
use crate::i_video::I_StartTic;
#[allow(unused_imports)]
use crate::prelude::*;
use crate::types::*;
pub fn D_GetMakeTic(g: &mut GameState) -> i32 {
    g.d_loop.maketic
}
fn GetAdjustedTime(g: &mut GameState) -> i32 {
    let mut time_ms: i32;
    time_ms = I_GetTimeMS(g);
    if g.d_loop.new_sync {
        time_ms += g.d_loop.offsetms / FRACUNIT;
    }
    time_ms * TICRATE / 1000
}
fn BuildNewTic(g: &mut GameState) -> bool {
    let mut cmd: ticcmd_t = ticcmd_t {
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
    };
    let gameticdiv: i32 = g.d_loop.gametic / g.d_loop.ticdup;
    I_StartTic(g);
    let li = g
        .d_loop
        .loop_interface
        .expect("loop interface not registered");
    (li.ProcessEvents)(g);
    (li.RunMenu)(g);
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
    (li.BuildTiccmd)(g, &mut cmd, maketic);
    g.d_loop.ticdata[(g.d_loop.maketic % BACKUPTICS) as usize].cmds
        [g.d_loop.localplayer as usize] = cmd;
    g.d_loop.ticdata[(g.d_loop.maketic % BACKUPTICS) as usize].ingame
        [g.d_loop.localplayer as usize] = true;
    g.d_loop.maketic += 1;
    true
}
pub fn NetUpdate(g: &mut GameState) {
    let mut newtics: i32;
    let mut i: i32;
    if g.d_loop.singletics {
        return;
    }
    let nowtime: i32 = GetAdjustedTime(g) / g.d_loop.ticdup;
    newtics = nowtime - g.d_loop.lasttime;
    g.d_loop.lasttime = nowtime;
    if g.d_loop.skiptics <= newtics {
        newtics -= g.d_loop.skiptics;
        g.d_loop.skiptics = 0;
    } else {
        g.d_loop.skiptics -= newtics;
        newtics = 0;
    }
    i = 0;
    while i < newtics {
        if !BuildNewTic(g) {
            break;
        }
        i += 1;
    }
}
pub fn D_StartGameLoop(g: &mut GameState) {
    g.d_loop.lasttime = GetAdjustedTime(g) / g.d_loop.ticdup;
}
pub fn D_StartNetGame(
    g: &mut GameState,
    settings: &mut net_gamesettings_t,
    _callback: netgame_startup_callback_t,
) {
    settings.consoleplayer = 0;
    settings.num_players = 1;
    settings.player_classes[0_usize] = g.d_loop.player_class;
    settings.new_sync = 0;
    settings.extratics = 1;
    settings.ticdup = 1;
    g.d_loop.ticdup = settings.ticdup;
    g.d_loop.new_sync = (settings.new_sync) != 0;
}
pub fn D_InitNetGame(g: &mut GameState, connect_data: &mut net_connect_data_t) -> bool {
    let result: bool = false;
    I_AtExit(g, D_QuitNetGame, true);
    g.d_loop.player_class = connect_data.player_class;
    result
}
pub fn D_QuitNetGame(_g: &mut GameState) {}
fn GetLowTic(g: &mut GameState) -> i32 {
    let lowtic: i32 = g.d_loop.maketic;
    lowtic
}
fn OldNetSync(g: &mut GameState) {
    let mut i: u32;
    let mut keyplayer: i32 = -1;
    g.d_loop.frameon += 1;
    i = 0_u32;
    while i < NET_MAXPLAYERS as u32 {
        if g.d_loop.local_playeringame[i as usize] {
            keyplayer = i as i32;
            break;
        } else {
            i = i.wrapping_add(1);
        }
    }
    if keyplayer < 0 {
        return;
    }
    if g.d_loop.localplayer != keyplayer {
        if g.d_loop.maketic <= g.d_loop.recvtic {
            g.d_loop.lasttime -= 1;
        }
        g.d_loop.frameskip[(g.d_loop.frameon & 3) as usize] =
            (g.d_loop.oldnettics > g.d_loop.recvtic) as i32;
        g.d_loop.oldnettics = g.d_loop.maketic;
        if g.d_loop.frameskip[0_usize] != 0
            && g.d_loop.frameskip[1_usize] != 0
            && g.d_loop.frameskip[2_usize] != 0
            && g.d_loop.frameskip[3_usize] != 0
        {
            g.d_loop.skiptics = 1;
        }
    }
}
fn PlayersInGame(g: &mut GameState) -> bool {
    let mut result: bool = false;
    let mut i: u32;
    if g.dummy.net_client_connected {
        i = 0_u32;
        while i < NET_MAXPLAYERS as u32 {
            result = result || g.d_loop.local_playeringame[i as usize];
            i = i.wrapping_add(1);
        }
    }
    if !g.dummy.drone {
        result = true;
    }
    result
}
fn TicdupSquash(set: &mut ticcmd_set_t) {
    for cmd in set.cmds.iter_mut().take(NET_MAXPLAYERS as usize) {
        cmd.chatchar = 0 as byte;
        if cmd.buttons as i32 & BT_SPECIAL as i32 != 0 {
            cmd.buttons = 0 as byte;
        }
    }
}
fn SinglePlayerClear(localplayer: i32, set: &mut ticcmd_set_t) {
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
pub fn TryRunTics(g: &mut GameState) {
    let mut i: i32;
    let mut lowtic: i32;

    let mut counts: i32;
    let entertic: i32 = I_GetTime(g) / g.d_loop.ticdup;
    let realtics: i32 = entertic - g.d_loop.oldentertics;
    g.d_loop.oldentertics = entertic;
    if g.d_loop.singletics {
        BuildNewTic(g);
    } else {
        NetUpdate(g);
    }
    lowtic = GetLowTic(g);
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
            OldNetSync(g);
        }
    }
    if counts < 1 {
        counts = 1;
    }
    while !PlayersInGame(g) || lowtic < g.d_loop.gametic / g.d_loop.ticdup + counts {
        NetUpdate(g);
        lowtic = GetLowTic(g);
        if lowtic < g.d_loop.gametic / g.d_loop.ticdup {
            I_Error(g, "TryRunTics: lowtic < gametic");
        }
        if I_GetTime(g) / g.d_loop.ticdup - entertic > 0 {
            return;
        }
        I_Sleep(g, 1);
    }
    loop {
        let fresh0 = counts;
        counts -= 1;
        if fresh0 == 0 {
            break;
        }
        if !PlayersInGame(g) {
            return;
        }
        let set_idx = (g.d_loop.gametic / g.d_loop.ticdup % BACKUPTICS) as usize;
        if !g.dummy.net_client_connected {
            let lp = g.d_loop.localplayer;
            SinglePlayerClear(lp, &mut g.d_loop.ticdata[set_idx]);
        }
        i = 0;
        while i < g.d_loop.ticdup {
            if g.d_loop.gametic / g.d_loop.ticdup > lowtic {
                I_Error(g, "gametic>lowtic");
            }
            let set = g.d_loop.ticdata[set_idx];
            g.d_loop.local_playeringame = set.ingame;
            let li = g
                .d_loop
                .loop_interface
                .expect("loop interface not registered");
            (li.RunTic)(g, &set);
            g.d_loop.gametic += 1;
            TicdupSquash(&mut g.d_loop.ticdata[set_idx]);
            i += 1;
        }
        NetUpdate(g);
    }
}
pub fn D_RegisterLoopCallbacks(g: &mut GameState, i: loop_interface_t) {
    g.d_loop.loop_interface = Some(i);
}

pub struct DLoopState {
    pub oldentertics: i32,
    pub ticdata: [ticcmd_set_t; 128],
    pub maketic: i32,
    pub recvtic: i32,
    pub gametic: i32,
    pub singletics: bool,
    pub localplayer: i32,
    pub skiptics: i32,
    pub ticdup: i32,
    pub offsetms: fixed_t,
    pub new_sync: bool,
    pub loop_interface: Option<loop_interface_t>,
    pub local_playeringame: [bool; 8],
    pub player_class: i32,
    pub lasttime: i32,
    pub frameon: i32,
    pub frameskip: [i32; 4],
    pub oldnettics: i32,
}
impl DLoopState {
    pub const fn new() -> Self {
        Self {
            oldentertics: 0,
            ticdata: [ticcmd_set_t {
                cmds: [ticcmd_t {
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
            offsetms: 0,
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

impl Default for DLoopState {
    fn default() -> Self {
        Self::new()
    }
}
