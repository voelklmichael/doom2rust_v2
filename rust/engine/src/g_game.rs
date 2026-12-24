//! The flow of the game: levels, what follows on them, saving, and the tics (C: g_game.c).
use crate::am_map::{self, automap_responder};
use crate::d_main::page_ticker;
use crate::demo;
use crate::error::DoomError;
use crate::f_finale::{self, start_finale};
use crate::game::GameState;
use crate::i_system::i_error;
use crate::m_cheat::type_cheat;
use crate::m_controls::KEY_SPY;
use crate::m_random::clear_random;
use crate::p_setup::setup_level;
use crate::p_tick::{Thinkers, p_ticker};
use crate::player_start::revive_player;
use crate::prelude::*;
use crate::r_draw::fill_back_screen;
use crate::r_main::execute_set_view_size;
use crate::requests::GameAction;
use crate::rules::GameRules;
use crate::savegame::{self, save_game_file, temp_save_game_file};
use crate::types::*;
use crate::v_video::save_screen_shot;
use crate::wi_stuff::start_intermission;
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
    g.g_game.is_turbo.fill(false);
    let roster = &mut g.world.roster;
    for (player, in_game) in roster.players.iter_mut().zip(roster.playeringame) {
        if in_game && player.playerstate == PlayerState::Dead {
            player.playerstate = PlayerState::Reborn;
        }
        player.frags.fill(0);
    }
    setup_level(g)?;
    g.g_game.displayplayer = g.rules.consoleplayer;
    g.requests.action = None;
    g.input.release_all();
    g.g_game.paused = false;
    g.g_game.send_save = None;
    g.g_game.send_pause = false;
    if g.g_game.testcontrols {
        g.world.roster.players[g.rules.consoleplayer].message =
            Some("Press escape to quit.".into());
    }
    Ok(())
}

/// Shows the view of the next player.
fn spy_on_next_player(g: &mut GameState) {
    let mut player = g.g_game.displayplayer;
    loop {
        player = (player + 1) % MAXPLAYERS;
        if g.world.roster.playeringame[player] || player == g.rules.consoleplayer {
            break;
        }
    }
    g.g_game.displayplayer = player;
}

/// Handles an event that the menu has no use for; returns whether it was used.
pub fn g_responder(g: &mut GameState, ev: &Event) -> bool {
    let gamestate = g.g_game.gamestate;
    if gamestate == GameStateKind::Level
        && matches!(*ev, Event::KeyDown { key: KEY_SPY, .. })
        && (g.demo.is_single || g.rules.deathmatch == 0)
    {
        spy_on_next_player(g);
        return true;
    }
    if g.requests.action.is_none()
        && !g.demo.is_single
        && (g.demo.is_playing() || gamestate == GameStateKind::Demoscreen)
    {
        let pressed = match *ev {
            Event::KeyDown { .. } => true,
            Event::Mouse { buttons, .. } | Event::Joystick { buttons, .. } => buttons != 0,
            _ => false,
        };
        if pressed {
            g.ui.menu.open();
            return true;
        }
        return false;
    }
    if gamestate == GameStateKind::Level {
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
    if gamestate == GameStateKind::Finale
        && let Some(finale) = &mut g.ui.finale
        && finale.respond(ev, g.rules.fast_monsters, &mut g.cues)
    {
        return true;
    }
    match *ev {
        Event::KeyDown { key: KEY_PAUSE, .. } => g.g_game.send_pause = true,
        Event::KeyDown { key, .. } => g.input.press_key(key),
        Event::KeyUp { key } => {
            g.input.release_key(key);
            return false;
        }
        Event::Mouse { buttons, dx, dy } => {
            let menu = &g.ui.menu;
            g.input
                .move_mouse(buttons, menu.scale_mouse(dx), menu.scale_mouse(dy));
        }
        Event::Joystick {
            buttons,
            x,
            y,
            strafe,
        } => g.input.move_joystick(buttons, x, y, strafe),
        Event::Quit => return false,
    }
    true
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
        GameAction::PlayDemo(lump) => demo::play_demo(g, &lump)?,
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

/// One tic of the game, with the commands of all players.
pub fn g_ticker(g: &mut GameState, commands: &[Ticcmd; MAXPLAYERS]) {
    if let Err(e) = prepare_tic(g) {
        i_error(g, &e.to_string());
    }
    for (player, &command) in commands.iter().enumerate() {
        if g.world.roster.playeringame[player] {
            g.world.roster.players[player].cmd = command;
            demo::read_command(g, player);
            demo::record_command(g, player);
            announce_turbo(g, player);
            check_consistency(g, player);
        }
    }
    for player in 0..MAXPLAYERS {
        if g.world.roster.playeringame[player] {
            obey_special_buttons(g, player);
        }
    }
    match g.g_game.gamestate {
        GameStateKind::Level => tick_level(g),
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
        GameStateKind::Demoscreen => page_ticker(g),
        GameStateKind::ForceWipe => {}
    }
}

/// Revives players and does what was asked for in the last tic.
fn prepare_tic(g: &mut GameState) -> Result<(), DoomError> {
    for player in 0..MAXPLAYERS {
        let roster = &g.world.roster;
        if roster.playeringame[player] && roster.players[player].playerstate == PlayerState::Reborn
        {
            revive_player(g, player)?;
        }
    }
    while let Some(action) = g.requests.action.take() {
        perform(g, action)?;
    }
    Ok(())
}

/// Tells on players who are faster than normal, one player at a time.
fn announce_turbo(g: &mut GameState, player: usize) {
    if g.world.roster.players[player].cmd.forwardmove > TURBO_THRESHOLD {
        g.g_game.is_turbo[player] = true;
    }
    let is_turn =
        g.world.gametic % 32 == 0 && (g.world.gametic / 32) as usize % MAXPLAYERS == player;
    if is_turn && core::mem::take(&mut g.g_game.is_turbo[player]) {
        let message = format!("{} is turbo!", crate::hu_stuff::PLAYER_NAMES[player]);
        g.world.roster.players[g.rules.consoleplayer].message = Some(message.into());
    }
}

/// In a net game all players must be at the same place on all computers.
fn check_consistency(g: &mut GameState, player: usize) {
    let (tic, ticdup) = (g.world.gametic, g.d_loop.ticdup);
    if !g.rules.netgame || g.demo.is_net_game || tic % ticdup != 0 {
        return;
    }
    let Player { mo, cmd, .. } = &g.world.roster.players[player];
    let expected = &mut g.g_game.consistency[player][(tic / ticdup % BACKUPTICS) as usize];
    if tic > BACKUPTICS && *expected != cmd.consistency {
        let message = format!(
            "consistency failure ({} should be {expected})",
            cmd.consistency
        );
        i_error(g, &message);
    }
    let body = g.world.thinkers.get(*mo);
    *expected = body.map_or(g.m_random.rndindex as Byte, |body| body.x.0 as Byte);
}

/// Pauses or saves if the command of the player says so.
fn obey_special_buttons(g: &mut GameState, player: usize) {
    let buttons = g.world.roster.players[player].cmd.buttons;
    if buttons & BT_SPECIAL == 0 {
        return;
    }
    match buttons & BT_SPECIALMASK {
        BTS_PAUSE => {
            g.g_game.paused = !g.g_game.paused;
            if g.g_game.paused {
                g.cues.pause();
            } else {
                g.cues.resume();
            }
        }
        BTS_SAVEGAME => {
            if g.g_game.savedescription.is_empty() {
                // another player saves
                g.g_game.savedescription = String::from("NET g");
            }
            let slot = ((buttons & BTS_SAVEMASK) >> BTS_SAVESHIFT) as usize;
            g.requests.action = Some(GameAction::SaveGame { slot });
        }
        _ => {}
    }
}

fn tick_level(g: &mut GameState) {
    p_ticker(g);
    for warning in core::mem::take(&mut g.requests.warnings) {
        host_eprintln!(g, "{warning}");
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

impl Player {
    /// Takes away what lasts only for one level.
    fn finish_level(&mut self, thinkers: &mut Thinkers) {
        self.powers.fill(0);
        self.cards.fill(false);
        thinkers[self.mobj()].flags.remove(MobjFlags::SHADOW);
        self.extralight = 0;
        self.fixedcolormap = 0;
        self.damagecount = 0;
        self.bonuscount = 0;
    }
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
    let roster = &mut g.world.roster;
    for (player, in_game) in roster.players.iter_mut().zip(roster.playeringame) {
        if in_game {
            player.finish_level(&mut g.world.thinkers);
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
        let recovery = String::from("/tmp/recovery.dsg");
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
pub fn back_to_one_player(g: &mut GameState) {
    g.demo.stop_playing();
    g.demo.is_net_game = false;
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
    g.demo.stop_playing();
    g.ui.automap.hide();
    g.rules.gameepisode = episode;
    g.rules.gamemap = map;
    g.rules.gameskill = skill;
    g.g_game.viewactive = true;
    set_sky(g)?;
    load_level(g)
}

pub struct FlowState {
    pub gamestate: GameStateKind,
    pub paused: bool,
    /// The next command pauses the game or goes on with it.
    send_pause: bool,
    /// The slot to save to, until the next command carries it.
    send_save: Option<usize>,
    pub usergame: bool,
    pub viewactive: bool,
    /// Who was seen to be faster than normal.
    is_turbo: [bool; MAXPLAYERS],
    pub displayplayer: usize,
    pub testcontrols: bool,
    savedescription: String,
    /// The level before this one, or the one whose intermission is shown.
    pub finished: FinishedLevel,
    /// For each player and tic, a part of the place where the player was.
    pub consistency: [[Byte; BACKUPTICS as usize]; MAXPLAYERS],
}

impl FlowState {
    pub const fn new() -> Self {
        Self {
            gamestate: GameStateKind::Level,
            paused: false,
            send_pause: false,
            send_save: None,
            usergame: false,
            viewactive: false,
            is_turbo: [false; MAXPLAYERS],
            displayplayer: 0,
            testcontrols: false,
            savedescription: String::new(),
            finished: FinishedLevel::new(),
            consistency: [[0; BACKUPTICS as usize]; MAXPLAYERS],
        }
    }
}

impl FlowState {
    /// What the next command says instead of fire and use, if there is something: pause or save.
    pub fn take_special_buttons(&mut self) -> Option<u8> {
        let pause = core::mem::take(&mut self.send_pause);
        let save = self.send_save.take();
        save.map(|slot| BT_SPECIAL | BTS_SAVEGAME | (slot as u8) << BTS_SAVESHIFT)
            .or(pause.then_some(BT_SPECIAL | BTS_PAUSE))
    }
    /// Saves the game with the next command.
    pub fn save_game(&mut self, slot: usize, description: &str) {
        self.send_save = Some(slot);
        // vanilla copied into a 32 byte buffer
        let length = description.len().min(31);
        self.savedescription =
            String::from_utf8_lossy(&description.as_bytes()[..length]).into_owned();
    }
}

/// Whoever walks faster than this has used -turbo.
const TURBO_THRESHOLD: i8 = 0x32;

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

/// The par times of the levels of an episode, in seconds.
static PARS: [[i32; 10]; 4] = [
    [0; 10],
    [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
    [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
    [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
];
/// Those of the levels of Doom II.
static CPARS: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150,
    240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30,
];

const BTS_SAVESHIFT: u8 = 2;
const BTS_SAVEMASK: u8 = 28;
const BTS_SAVEGAME: u8 = 2;
const BTS_PAUSE: u8 = 1;
const BT_SPECIALMASK: u8 = 3;
