#![forbid(unsafe_code)]
use crate::types::*;
use crate::src::i_system::{I_AtExit, I_Error};
use crate::src::i_timer::{I_GetTime, I_GetTimeMS, I_Sleep};
use crate::src::i_video::{I_StartTic};
use crate::src::game::{GameState};
pub fn D_GetMakeTic(g: &mut GameState) -> i32 {
    return g.d_loop.maketic;
}
fn GetAdjustedTime(g: &mut GameState) -> i32 {
    let mut time_ms: i32 = 0;
    time_ms = I_GetTimeMS(g);
    if g.d_loop.new_sync != 0 {
        time_ms += g.d_loop.offsetms / FRACUNIT;
    }
    return time_ms * TICRATE / 1000;
}
fn BuildNewTic(g: &mut GameState) -> boolean {
    let mut gameticdiv: i32 = 0;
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
    gameticdiv = g.d_loop.gametic / g.d_loop.ticdup;
    I_StartTic(g);
    let li = g.d_loop.loop_interface.expect("loop interface not registered");
    (li.ProcessEvents)(g);
    (li.RunMenu)(g);
    if g.dummy.drone != 0 {
        return false_0 as boolean;
    }
    if g.d_loop.new_sync != 0 {
        if g.dummy.net_client_connected == 0 && g.d_loop.maketic - gameticdiv > 2 {
            return false_0 as boolean;
        }
        if g.d_loop.maketic - gameticdiv > 8 {
            return false_0 as boolean;
        }
    } else if g.d_loop.maketic - gameticdiv >= 5 {
        return false_0 as boolean;
    }
    let maketic = g.d_loop.maketic;
    (li.BuildTiccmd)(g, &mut cmd, maketic);
    g.d_loop.ticdata[(g.d_loop.maketic % BACKUPTICS) as usize].cmds[g.d_loop.localplayer as usize] = cmd;
    g.d_loop.ticdata[(g.d_loop.maketic % BACKUPTICS) as usize].ingame[g.d_loop.localplayer as usize] = true_0 as boolean;
    g.d_loop.maketic += 1;
    return true_0 as boolean;
}
pub fn NetUpdate(g: &mut GameState) {
    let mut nowtime: i32 = 0;
    let mut newtics: i32 = 0;
    let mut i: i32 = 0;
    if g.d_loop.singletics != 0 {
        return;
    }
    nowtime = GetAdjustedTime(g) / g.d_loop.ticdup;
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
        if BuildNewTic(g) == 0 {
            break;
        }
        i += 1;
    }
}
pub fn D_StartGameLoop(g: &mut GameState) {
    g.d_loop.lasttime = GetAdjustedTime(g) / g.d_loop.ticdup;
}
pub fn D_StartNetGame(g: &mut GameState, 
    settings: &mut net_gamesettings_t,
    _callback: netgame_startup_callback_t,
) {
    settings.consoleplayer = 0;
    settings.num_players = 1;
    settings.player_classes[0 as usize] = g.d_loop.player_class;
    settings.new_sync = 0;
    settings.extratics = 1;
    settings.ticdup = 1;
    g.d_loop.ticdup = settings.ticdup;
    g.d_loop.new_sync = settings.new_sync as boolean;
}
pub fn D_InitNetGame(g: &mut GameState, connect_data: &mut net_connect_data_t) -> boolean {
    let result: boolean = false_0 as boolean;
    I_AtExit(g, 
        D_QuitNetGame,
        true_0 as boolean,
    );
    g.d_loop.player_class = connect_data.player_class;
    return result;
}
pub fn D_QuitNetGame(_g: &mut GameState) {}
fn GetLowTic(g: &mut GameState) -> i32 {
    let mut lowtic: i32 = 0;
    lowtic = g.d_loop.maketic;
    return lowtic;
}
fn OldNetSync(g: &mut GameState) {
    let mut i: u32 = 0;
    let mut keyplayer: i32 = -1;
    g.d_loop.frameon += 1;
    i = 0_u32;
    while i < NET_MAXPLAYERS as u32 {
        if g.d_loop.local_playeringame[i as usize] != 0 {
            keyplayer = i as i32;
            break;
        } else {
            i = i.wrapping_add(1);
        }
    }
    if keyplayer < 0 {
        return;
    }
    if !(g.d_loop.localplayer == keyplayer) {
        if g.d_loop.maketic <= g.d_loop.recvtic {
            g.d_loop.lasttime -= 1;
        }
        g.d_loop.frameskip[(g.d_loop.frameon & 3) as usize] =
            (g.d_loop.oldnettics > g.d_loop.recvtic) as i32;
        g.d_loop.oldnettics = g.d_loop.maketic;
        if g.d_loop.frameskip[0 as usize] != 0
            && g.d_loop.frameskip[1 as usize] != 0
            && g.d_loop.frameskip[2 as usize] != 0
            && g.d_loop.frameskip[3 as usize] != 0
        {
            g.d_loop.skiptics = 1;
        }
    }
}
fn PlayersInGame(g: &mut GameState) -> boolean {
    let mut result: boolean = false_0 as boolean;
    let mut i: u32 = 0;
    if g.dummy.net_client_connected != 0 {
        i = 0_u32;
        while i < NET_MAXPLAYERS as u32 {
            result = (result != 0 || g.d_loop.local_playeringame[i as usize] != 0) as i32
                as boolean;
            i = i.wrapping_add(1);
        }
    }
    if g.dummy.drone == 0 {
        result = true_0 as boolean;
    }
    return result;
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
    for i in 0..NET_MAXPLAYERS as usize {
        if i != localplayer as u32 as usize {
            set.ingame[i] = false_0 as boolean;
        }
    }
}
pub fn TryRunTics(g: &mut GameState) {
    let mut i: i32 = 0;
    let mut lowtic: i32 = 0;
    let mut entertic: i32 = 0;
    let mut realtics: i32 = 0;
    let mut availabletics: i32 = 0;
    let mut counts: i32 = 0;
    entertic = I_GetTime(g) / g.d_loop.ticdup;
    realtics = entertic - g.d_loop.oldentertics;
    g.d_loop.oldentertics = entertic;
    if g.d_loop.singletics != 0 {
        BuildNewTic(g);
    } else {
        NetUpdate(g);
    }
    lowtic = GetLowTic(g);
    availabletics = lowtic - g.d_loop.gametic / g.d_loop.ticdup;
    if g.d_loop.new_sync != 0 {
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
        if g.dummy.net_client_connected != 0 {
            OldNetSync(g);
        }
    }
    if counts < 1 {
        counts = 1;
    }
    while PlayersInGame(g) == 0 || lowtic < g.d_loop.gametic / g.d_loop.ticdup + counts {
        NetUpdate(g);
        lowtic = GetLowTic(g);
        if lowtic < g.d_loop.gametic / g.d_loop.ticdup {
            I_Error(g, &::std::format!("TryRunTics: lowtic < gametic"));
        }
        if I_GetTime(g) / g.d_loop.ticdup - entertic > 0 {
            return;
        }
        I_Sleep(g, 1);
    }
    loop {
        let fresh0 = counts;
        counts = counts - 1;
        if !(fresh0 != 0) {
            break;
        }
        if PlayersInGame(g) == 0 {
            return;
        }
        let set_idx = (g.d_loop.gametic / g.d_loop.ticdup % BACKUPTICS) as usize;
        if g.dummy.net_client_connected == 0 {
            let lp = g.d_loop.localplayer;
            SinglePlayerClear(lp, &mut g.d_loop.ticdata[set_idx]);
        }
        i = 0;
        while i < g.d_loop.ticdup {
            if g.d_loop.gametic / g.d_loop.ticdup > lowtic {
                I_Error(g, &::std::format!("gametic>lowtic"));
            }
            let set = g.d_loop.ticdata[set_idx];
            g.d_loop.local_playeringame = set.ingame;
            let li = g.d_loop.loop_interface.expect("loop interface not registered");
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
    pub singletics: boolean,
    pub localplayer: i32,
    pub skiptics: i32,
    pub ticdup: i32,
    pub offsetms: fixed_t,
    pub new_sync: boolean,
    pub loop_interface: Option<loop_interface_t>,
    pub local_playeringame: [boolean; 8],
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
    ingame: [0; 8],
}; 128],
            maketic: 0,
            recvtic: 0,
            gametic: 0,
            singletics: false_0 as boolean,
            localplayer: 0,
            skiptics: 0,
            ticdup: 0,
            offsetms: 0,
            new_sync: true_0 as boolean,
            loop_interface: None,
            local_playeringame: [0; 8],
            player_class: 0,
            lasttime: 0,
            frameon: 0,
            frameskip: [0; 4],
            oldnettics: 0,
        }
    }
}
