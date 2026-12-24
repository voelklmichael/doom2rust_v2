//! Single-player stub of the netgame layer: game settings and tic commands (C: d_net.c).
use crate::d_loop::{init_net_game, register_loop_callbacks, start_net_game};
use crate::d_main::{do_advance_demo, process_events};
use crate::g_game::{build_ticcmd, check_demo_status, g_ticker};
use crate::m_menu::m_ticker;
use crate::types::*;

use crate::game::GameState;
use crate::w_checksum::checksum_2;
fn player_quit_game(g: &mut GameState, player_num: usize) {
    let exitmsg = ::alloc::format!(
        "Player {} left the game",
        ((b'1' as u32).wrapping_add(player_num as u32) as u8) as char
    );
    g.world.roster.playeringame[player_num] = false;
    g.world.roster.players[g.rules.consoleplayer].message = Some(exitmsg.into());
    if g.demo.demorecording {
        check_demo_status(g);
    }
}
fn run_tic(g: &mut GameState, set: &TiccmdSet) {
    for i in 0..MAXPLAYERS {
        if !g.demo.demoplayback && g.world.roster.playeringame[i] && !set.ingame[i] {
            player_quit_game(g, i);
        }
    }
    g.d_net.netcmds.copy_from_slice(&set.cmds[..MAXPLAYERS]);
    if g.d_main.advancedemo {
        do_advance_demo(g);
    }
    g_ticker(g);
}
fn load_game_settings(g: &mut GameState, settings: &mut NetGamesettings) {
    g.rules.deathmatch = settings.deathmatch;
    g.d_main.startepisode = settings.episode;
    g.d_main.startmap = settings.map;
    g.d_main.startskill = Skill::from_i32(settings.skill);
    g.d_main.startloadgame = settings.loadgame;
    g.demo.lowres_turn = settings.lowres_turn;
    g.rules.no_monsters = settings.nomonsters;
    g.rules.fast_option = settings.fast_monsters;
    g.rules.respawn_option = settings.respawn_monsters;
    g.rules.timelimit = settings.timelimit;
    g.rules.consoleplayer = settings.consoleplayer;
    if g.demo.lowres_turn {
        host_println!(
            g,
            "NOTE: Turning resolution is reduced; this is probably because there is a client recording a Vanilla demo."
        );
    }
    for i in 0_u32..MAXPLAYERS as u32 {
        g.world.roster.playeringame[i as usize] = i < settings.num_players;
    }
}
fn save_game_settings(
    rules: &crate::rules::GameRules,
    d_main: &crate::d_main::StartState,
    doomstat: &crate::doomstat::DoomstatState,
    config: &crate::config::Config,
    settings: &mut NetGamesettings,
) {
    settings.deathmatch = rules.deathmatch;
    settings.episode = d_main.startepisode;
    settings.map = d_main.startmap;
    settings.skill = d_main.startskill as i32;
    settings.loadgame = d_main.startloadgame;
    settings.gameversion = doomstat.gameversion as i32;
    settings.nomonsters = rules.no_monsters;
    settings.fast_monsters = rules.fast_option;
    settings.respawn_monsters = rules.respawn_option;
    settings.timelimit = rules.timelimit;
    settings.lowres_turn = config.record.is_some() && !config.longtics;
}
fn init_connect_data(
    doomstat: &crate::doomstat::DoomstatState,
    config: &crate::config::Config,
    w_wad: &crate::w_wad::Wad,
    connect_data: &mut NetConnectData,
) {
    connect_data.max_players = MAXPLAYERS as i32;
    connect_data.drone = false;
    connect_data.gamemode = doomstat.gamemode as i32;
    connect_data.gamemission = doomstat.gamemission as i32;
    connect_data.lowres_turn = config.record.is_some() && !config.longtics;
    connect_data.wad_sha1sum = checksum_2(w_wad);
    connect_data.is_freedoom = w_wad.check_num_for_name("FREEDOOM").is_some();
}
pub fn connect_net_game(g: &mut GameState) {
    let mut connect_data: NetConnectData = NetConnectData {
        gamemode: 0,
        gamemission: 0,
        lowres_turn: false,
        drone: false,
        max_players: 0,
        is_freedoom: false,
        wad_sha1sum: [0; 20],
        player_class: 0,
    };
    init_connect_data(&g.doomstat, &g.config, &g.w_wad, &mut connect_data);
    g.rules.netgame = init_net_game(g, &mut connect_data);
}
pub fn check_net_game(g: &mut GameState) {
    let mut settings: NetGamesettings = NetGamesettings {
        ticdup: 0,
        extratics: 0,
        deathmatch: 0,
        episode: 0,
        nomonsters: false,
        fast_monsters: false,
        respawn_monsters: false,
        map: 0,
        skill: 0,
        gameversion: 0,
        lowres_turn: false,
        new_sync: false,
        timelimit: 0,
        loadgame: None,
        num_players: 0,
        consoleplayer: 0,
        player_classes: [0; 8],
    };
    if g.rules.netgame {
        g.d_main.autostart = true;
    }
    {
        let li = g.d_net.doom_loop_interface;
        register_loop_callbacks(&mut g.d_loop, li);
    };
    save_game_settings(&g.rules, &g.d_main, &g.doomstat, &g.config, &mut settings);
    start_net_game(&mut g.d_loop, &mut settings, None);
    load_game_settings(g, &mut settings);
    host_println!(
        g,
        "startskill {} deathmatch: {} startmap: {} startepisode: {}",
        { g.d_main.startskill as i32 },
        g.rules.deathmatch,
        g.d_main.startmap,
        g.d_main.startepisode
    );
    host_println!(
        g,
        "player {} of {} ({} nodes)",
        g.rules.consoleplayer + 1,
        settings.num_players,
        settings.num_players
    );
    if g.rules.timelimit > 0 && g.rules.deathmatch != 0 {
        host_print!(g, "Levels will end after {} minute", g.rules.timelimit);
        if g.rules.timelimit > 1 {
            host_print!(g, "s");
        }
        host_println!(g, ".");
    }
}

pub struct NetState {
    pub netcmds: [Ticcmd; MAXPLAYERS],
    pub doom_loop_interface: LoopInterface,
}
impl NetState {
    pub const fn new() -> Self {
        Self {
            netcmds: [Ticcmd::zeroed(); MAXPLAYERS],
            doom_loop_interface: {
                LoopInterface {
                    process_events_hook: process_events,
                    build_ticcmd_hook: build_ticcmd,
                    run_tic,
                    run_menu: m_ticker,
                }
            },
        }
    }
}
