//! What the players of a net game agree on before it starts (C: d_net.c). There is no network yet: the
//! settings are always this player's own.
use crate::game::GameState;
use crate::game::demo::stop_demo;
use crate::game::flow::g_ticker;
use crate::game::main_loop::{TicCommands, start_net_game};
use crate::game::startup::StartOptions;
use crate::prelude::*;
use crate::sha1::Sha1Digest;
use crate::types::*;
use crate::ui::title::change_part;

/// What a player tells a server when joining.
#[expect(dead_code, reason = "there is no network yet")]
pub struct ConnectData {
    pub gamemode: GameMode,
    pub gamemission: GameMission,
    pub lowres_turn: bool,
    pub max_players: usize,
    pub is_freedoom: bool,
    pub wad_checksum: Sha1Digest,
}

/// The rules of a net game, the same for all players.
#[derive(Copy, Clone)]
pub struct NetGameSettings {
    pub ticdup: i32,
    pub new_sync: bool,
    pub deathmatch: u8,
    pub skill: Skill,
    pub episode: usize,
    pub map: usize,
    pub savegame: Option<usize>,
    #[expect(dead_code, reason = "there is no network yet")]
    pub gameversion: GameVersion,
    pub no_monsters: bool,
    pub fast_monsters: bool,
    pub respawn_monsters: bool,
    pub lowres_turn: bool,
    pub timelimit: i32,
    pub num_players: usize,
    pub consoleplayer: usize,
}

/// Vanilla demos store the angle in one byte, so recording one makes everybody turn in steps.
fn turns_in_steps(g: &GameState) -> bool {
    g.config.record.is_some() && !g.config.longtics
}

/// Joins a net game, if there is one.
pub fn connect_net_game(g: &mut GameState) {
    let data = ConnectData {
        gamemode: g.edition.mode,
        gamemission: g.edition.mission,
        lowres_turn: turns_in_steps(g),
        max_players: MAXPLAYERS,
        is_freedoom: g.w_wad.has("FREEDOOM"),
        wad_checksum: g.w_wad.checksum(),
    };
    g.rules.netgame = join_server(&data);
}
fn join_server(_data: &ConnectData) -> bool {
    false
}

/// Agrees on the settings of the game with the other players and takes them over.
pub fn check_net_game(g: &mut GameState, own: StartOptions) -> StartOptions {
    let own_settings = NetGameSettings {
        ticdup: 1,
        new_sync: false,
        deathmatch: g.rules.deathmatch,
        skill: own.skill,
        episode: own.episode,
        map: own.map,
        savegame: own.savegame,
        gameversion: g.edition.version,
        no_monsters: g.rules.no_monsters,
        fast_monsters: g.rules.fast_option,
        respawn_monsters: g.rules.respawn_option,
        lowres_turn: turns_in_steps(g),
        timelimit: g.rules.timelimit,
        num_players: 1,
        consoleplayer: 0,
    };
    let settings = start_net_game(&mut g.d_loop, own_settings);
    load_game_settings(g, &settings);
    host_println!(
        g,
        "startskill {} deathmatch: {} startmap: {} startepisode: {}",
        settings.skill as i32,
        settings.deathmatch,
        settings.map,
        settings.episode
    );
    host_println!(
        g,
        "player {} of {} ({} nodes)",
        settings.consoleplayer + 1,
        settings.num_players,
        settings.num_players
    );
    if settings.timelimit > 0 && settings.deathmatch != 0 {
        let plural = if settings.timelimit > 1 { "s" } else { "" };
        host_println!(
            g,
            "Levels will end after {} minute{plural}.",
            settings.timelimit
        );
    }
    StartOptions {
        skill: settings.skill,
        episode: settings.episode,
        map: settings.map,
        savegame: settings.savegame,
        ..own
    }
}
fn load_game_settings(g: &mut GameState, settings: &NetGameSettings) {
    g.rules.deathmatch = settings.deathmatch;
    g.rules.no_monsters = settings.no_monsters;
    g.rules.fast_option = settings.fast_monsters;
    g.rules.respawn_option = settings.respawn_monsters;
    g.rules.timelimit = settings.timelimit;
    g.rules.consoleplayer = settings.consoleplayer;
    g.demo.turns_in_steps = settings.lowres_turn;
    if settings.lowres_turn {
        host_println!(
            g,
            "NOTE: Turning resolution is reduced; this is probably because there is a client recording a Vanilla demo."
        );
    }
    for (i, in_game) in g.world.roster.playeringame.iter_mut().enumerate() {
        *in_game = i < settings.num_players;
    }
}

/// Runs one tic of the game with the commands of all players.
pub fn run_tic(g: &mut GameState, tic: &TicCommands) {
    for player in 0..MAXPLAYERS {
        if !g.demo.is_playing() && g.world.roster.playeringame[player] && !tic.in_game[player] {
            player_quit_game(g, player);
        }
    }
    change_part(g);
    g_ticker(g, &tic.commands);
}
fn player_quit_game(g: &mut GameState, player: usize) {
    let message = format!("Player {} left the game", player + 1);
    g.world.roster.playeringame[player] = false;
    g.world.roster.players[g.rules.consoleplayer].message = Some(message.into());
    if g.demo.is_recording() {
        stop_demo(g);
    }
}
