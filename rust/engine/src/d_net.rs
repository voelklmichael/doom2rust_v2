//! Single-player stub of the netgame layer: game settings and tic commands (C: d_net.c).
use crate::d_loop::{D_InitNetGame, D_RegisterLoopCallbacks, D_StartNetGame};
use crate::d_main::{D_DoAdvanceDemo, D_ProcessEvents};
use crate::g_game::{G_BuildTiccmd, G_CheckDemoStatus, G_Ticker};
use crate::m_argv::M_CheckParm;
use crate::m_menu::M_Ticker;
#[allow(unused_imports)]
use crate::prelude::*;
use crate::types::*;

use crate::game::GameState;
use crate::w_checksum::W_Checksum;
use crate::w_wad::W_CheckNumForName;
fn PlayerQuitGame(g: &mut GameState, player_num: usize) {
    let exitmsg = ::alloc::format!(
        "Player {} left the game",
        ((b'1' as u32).wrapping_add(player_num as u32) as u8) as char
    );
    g.g_game.playeringame[player_num] = false;
    g.g_game.players[g.g_game.consoleplayer as usize].message =
        Some(crate::cstr::intern(g, &exitmsg));
    if g.g_game.demorecording {
        G_CheckDemoStatus(g);
    }
}
fn RunTic(g: &mut GameState, set: &ticcmd_set_t) {
    for i in 0..MAXPLAYERS as usize {
        if !g.g_game.demoplayback && g.g_game.playeringame[i] && !set.ingame[i] {
            PlayerQuitGame(g, i);
        }
    }
    g.d_net
        .netcmds
        .copy_from_slice(&set.cmds[..MAXPLAYERS as usize]);
    if g.d_main.advancedemo {
        D_DoAdvanceDemo(g);
    }
    G_Ticker(g);
}
fn LoadGameSettings(g: &mut GameState, settings: &mut net_gamesettings_t) {
    let mut i: u32;
    g.g_game.deathmatch = settings.deathmatch;
    g.d_main.startepisode = settings.episode;
    g.d_main.startmap = settings.map;
    g.d_main.startskill = skill_t::from_i32(settings.skill);
    g.d_main.startloadgame = settings.loadgame;
    g.g_game.lowres_turn = (settings.lowres_turn) != 0;
    g.d_main.nomonsters = (settings.nomonsters) != 0;
    g.d_main.fastparm = (settings.fast_monsters) != 0;
    g.d_main.respawnparm = (settings.respawn_monsters) != 0;
    g.g_game.timelimit = settings.timelimit;
    g.g_game.consoleplayer = settings.consoleplayer;
    if g.g_game.lowres_turn {
        host_println!(g, "NOTE: Turning resolution is reduced; this is probably because there is a client recording a Vanilla demo.");
    }
    i = 0_u32;
    while i < MAXPLAYERS as u32 {
        g.g_game.playeringame[i as usize] = i < settings.num_players as u32;
        i = i.wrapping_add(1);
    }
}
fn SaveGameSettings(g: &mut GameState, settings: &mut net_gamesettings_t) {
    settings.deathmatch = g.g_game.deathmatch;
    settings.episode = g.d_main.startepisode;
    settings.map = g.d_main.startmap;
    settings.skill = g.d_main.startskill as i32;
    settings.loadgame = g.d_main.startloadgame;
    settings.gameversion = g.doomstat.gameversion as i32;
    settings.nomonsters = g.d_main.nomonsters as i32;
    settings.fast_monsters = g.d_main.fastparm as i32;
    settings.respawn_monsters = g.d_main.respawnparm as i32;
    settings.timelimit = g.g_game.timelimit;
    settings.lowres_turn =
        (M_CheckParm(g, "-record") > 0 && M_CheckParm(g, "-longtics") == 0) as i32;
}
fn InitConnectData(g: &mut GameState, connect_data: &mut net_connect_data_t) {
    connect_data.max_players = MAXPLAYERS;
    connect_data.drone = false_0;
    if M_CheckParm(g, "-left") > 0 {
        g.r_main.viewangleoffset = ANG90;
        connect_data.drone = true_0;
    }
    if M_CheckParm(g, "-right") > 0 {
        g.r_main.viewangleoffset = ANG270 as i32;
        connect_data.drone = true_0;
    }
    connect_data.gamemode = g.doomstat.gamemode as i32;
    connect_data.gamemission = g.doomstat.gamemission as i32;
    connect_data.lowres_turn =
        (M_CheckParm(g, "-record") > 0 && M_CheckParm(g, "-longtics") == 0) as i32;
    connect_data.wad_sha1sum = W_Checksum(g);
    connect_data.is_freedoom = (W_CheckNumForName(g, "FREEDOOM") >= 0) as i32;
}
pub fn D_ConnectNetGame(g: &mut GameState) {
    let mut connect_data: net_connect_data_t = net_connect_data_t {
        gamemode: 0,
        gamemission: 0,
        lowres_turn: 0,
        drone: 0,
        max_players: 0,
        is_freedoom: 0,
        wad_sha1sum: [0; 20],
        deh_sha1sum: [0; 20],
        player_class: 0,
    };
    InitConnectData(g, &mut connect_data);
    g.g_game.netgame = D_InitNetGame(g, &mut connect_data);
    if M_CheckParm(g, "-solo-net") > 0 {
        g.g_game.netgame = true;
    }
}
pub fn D_CheckNetGame(g: &mut GameState) {
    let mut settings: net_gamesettings_t = net_gamesettings_t {
        ticdup: 0,
        extratics: 0,
        deathmatch: 0,
        episode: 0,
        nomonsters: 0,
        fast_monsters: 0,
        respawn_monsters: 0,
        map: 0,
        skill: 0,
        gameversion: 0,
        lowres_turn: 0,
        new_sync: 0,
        timelimit: 0,
        loadgame: 0,
        random: 0,
        num_players: 0,
        consoleplayer: 0,
        player_classes: [0; 8],
    };
    if g.g_game.netgame {
        g.d_main.autostart = true;
    }
    {
        let li = g.d_net.doom_loop_interface;
        D_RegisterLoopCallbacks(g, li);
    };
    SaveGameSettings(g, &mut settings);
    D_StartNetGame(g, &mut settings, None);
    LoadGameSettings(g, &mut settings);
    host_println!(
        g,
        "startskill {} deathmatch: {} startmap: {} startepisode: {}",
        { g.d_main.startskill as i32 },
        g.g_game.deathmatch,
        g.d_main.startmap,
        g.d_main.startepisode
    );
    host_println!(
        g,
        "player {} of {} ({} nodes)",
        g.g_game.consoleplayer + 1,
        settings.num_players,
        settings.num_players
    );
    if g.g_game.timelimit > 0 && g.g_game.deathmatch != 0 {
        if g.g_game.timelimit == 20 && M_CheckParm(g, "-avg") != 0 {
            host_println!(g, "Austin Virtual Gaming: Levels will end after 20 minutes");
        } else {
            host_print!(g, "Levels will end after {} minute", g.g_game.timelimit);
            if g.g_game.timelimit > 1 {
                host_print!(g, "s");
            }
            host_println!(g, ".");
        }
    }
}

pub struct DNetState {
    pub netcmds: [ticcmd_t; MAXPLAYERS as usize],
    pub doom_loop_interface: loop_interface_t,
}
impl DNetState {
    pub const fn new() -> Self {
        Self {
            netcmds: [ticcmd_t::zeroed(); MAXPLAYERS as usize],
            doom_loop_interface: {
                loop_interface_t {
                    ProcessEvents: D_ProcessEvents,
                    BuildTiccmd: G_BuildTiccmd,
                    RunTic,
                    RunMenu: M_Ticker,
                }
            },
        }
    }
}

impl Default for DNetState {
    fn default() -> Self {
        Self::new()
    }
}
