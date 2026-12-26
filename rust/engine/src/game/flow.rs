//! The flow of the game: levels, what follows on them, saving, and the tics (C: flow.c).
use crate::error::DoomError;
use crate::game::controls::{KEY_SPY, KEY_VIEW};
use crate::game::exit::fail;
use crate::game::main_loop::BACKUP_TICS;
use crate::game::savegame::{self, save_game_file, temp_save_game_file};
use crate::game::{GameState, demo};
use crate::prelude::*;
use crate::render::draw::fill_back_screen;
use crate::ui::automap::{self, respond_automap};
use crate::ui::cheats::type_cheat;
use crate::ui::finale::{self, start_finale};
use crate::ui::intermission::start_intermission;
use crate::ui::screenshot::save_screen_shot;
use crate::ui::start_level;
use doom_sim::level_loading::{Map, set_up_level};
use doom_sim::player_start::revive_player;
use doom_sim::random::RandomState;
use doom_sim::requests::LevelEnd;
use doom_sim::rules::GameRules;
use doom_sim::saving::restore;
use doom_sim::thinkers::tick_play;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
/// What the game is showing. The oracle hashes the numbers.
pub enum Showing {
    Level = 0,
    Intermission = 1,
    Finale = 2,
    Demoscreen = 3,
}

/// Something that happens before the next tic.
pub enum GameAction {
    /// Starts the current level again.
    LoadLevel,
    NewGame {
        skill: Skill,
        episode: usize,
        map: usize,
    },
    /// Loads the savegame file of this name.
    LoadGame(String),
    SaveGame {
        slot: usize,
    },
    /// Plays the demo in the lump of this name.
    PlayDemo(String),
    /// The level is finished, perhaps through its secret exit.
    Completed {
        secret: bool,
    },
    /// The episode is finished.
    Victory,
    /// The intermission is over.
    NextLevel,
    Screenshot,
}

/// The name of the texture that is the sky of the current level.
fn sky_name(rules: &GameRules, mode: GameMode) -> &'static str {
    if mode == GameMode::Commercial {
        return match rules.map {
            ..12 => "SKY1",
            12..21 => "SKY2",
            _ => "SKY3",
        };
    }
    match rules.episode {
        2 => "SKY2",
        3 => "SKY3",
        4 => "SKY4",
        _ => "SKY1",
    }
}

/// Vanilla picks the sky when a game starts and keeps it for all levels; only the last version of
/// Final Doom also does this for each level.
fn set_sky(g: &mut GameState) -> Result<(), DoomError> {
    let name = sky_name(&g.rules, g.edition.mode);
    g.renderer.sky_texture = g.assets.surfaces.texture(name)?;
    Ok(())
}

/// Starts the level that the rules name.
fn load_level(g: &mut GameState) -> Result<(), DoomError> {
    if g.edition.mode == GameMode::Commercial
        && matches!(g.edition.version, GameVersion::Final2 | GameVersion::Chex)
    {
        set_sky(g)?;
    }
    g.display.melt_into_level();
    g.flow.state = Showing::Level;
    g.flow.is_turbo.fill(false);
    let roster = &mut g.world.roster;
    for (player, in_game) in roster.players.iter_mut().zip(roster.in_game) {
        if in_game && player.player_state == PlayerState::Dead {
            player.player_state = PlayerState::Reborn;
        }
        player.frags.fill(0);
    }
    let map = Map::load(&g.wad, &g.assets.surfaces, &g.rules, g.edition.mode)?;
    set_up_level(&mut g.sim(), map)?;
    print_warnings(g);
    greet_player(g);
    g.flow.shown_player = g.rules.console_player;
    g.requests.level_end = None;
    g.flow.action = None;
    g.input.release_all();
    g.flow.paused = false;
    g.flow.send_save = None;
    g.flow.send_pause = false;
    if g.config.test_controls {
        g.world.roster.players[g.rules.console_player].message =
            Some("Press escape to quit.".into());
    }
    Ok(())
}

/// Shows the view of the next player.
fn spy_on_next_player(g: &mut GameState) {
    let mut player = g.flow.shown_player;
    loop {
        player = (player + 1) % MAX_PLAYERS;
        if g.world.roster.in_game[player] || player == g.rules.console_player {
            break;
        }
    }
    g.flow.shown_player = player;
}

/// Whether a key or button is down in this event.
fn is_press(ev: &Event) -> bool {
    match *ev {
        Event::KeyDown { .. } => true,
        Event::Mouse { buttons, .. } | Event::Joystick { buttons, .. } => buttons != 0,
        _ => false,
    }
}

/// Handles an event that the menu has no use for; returns whether it was used.
pub fn respond(g: &mut GameState, ev: &Event) -> bool {
    let state = g.flow.state;
    if state == Showing::Level
        && matches!(*ev, Event::KeyDown { key: KEY_SPY, .. })
        && (g.demo.is_single || g.rules.deathmatch == 0)
    {
        spy_on_next_player(g);
        return true;
    }
    if g.flow.action.is_none()
        && !g.demo.is_single
        && (g.demo.is_playing() || state == Showing::Demoscreen)
    {
        let pressed = is_press(ev);
        if pressed {
            g.ui.menu.open();
        }
        return pressed;
    }
    if state == Showing::Level {
        if g.ui.hud.respond(ev, &mut g.world.roster, &g.rules) {
            return true;
        }
        if let Event::KeyDown { typed, .. } = *ev {
            if type_cheat(g, typed) {
                // the key ended a cheat, and that is all it does here
            } else if typed == KEY_VIEW && g.config.has_third_person {
                g.display.switch_view();
                return true;
            }
        }
        if respond_automap(g, ev) {
            return true;
        }
    }
    if state == Showing::Finale
        && let Some(finale) = &mut g.ui.finale
        && finale.respond(ev, g.rules.fast_monsters, &mut g.cues)
    {
        return true;
    }
    take_input(g, ev)
}

/// Keeps what an event says about the controls for the next command of the player.
fn take_input(g: &mut GameState, ev: &Event) -> bool {
    match *ev {
        Event::KeyDown { key: KEY_PAUSE, .. } => g.flow.send_pause = true,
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
            g.rules.map = g.flow.finished.next_map;
            load_level(g)?;
            g.flow.is_view_active = true;
        }
        GameAction::Screenshot => {
            save_screen_shot(g);
            g.world.roster.players[g.rules.console_player].message = Some("screen shot".into());
        }
    }
    Ok(())
}

/// One tic of the game, with the commands of all players.
pub fn tick_game(g: &mut GameState, commands: &[TicCommand; MAX_PLAYERS]) {
    if let Err(e) = prepare_tic(g) {
        fail(g, &e.to_string());
    }
    for (player, &command) in commands.iter().enumerate() {
        if g.world.roster.in_game[player] {
            g.world.roster.players[player].cmd = command;
            demo::read_command(g, player);
            demo::record_command(g, player);
            announce_turbo(g, player);
            check_consistency(g, player);
        }
    }
    for player in 0..MAX_PLAYERS {
        if g.world.roster.in_game[player] {
            obey_special_buttons(g, player);
        }
    }
    match g.flow.state {
        Showing::Level => tick_level(g),
        Showing::Intermission => {
            if let Some(intermission) = &mut g.ui.intermission
                && intermission.tick(&mut g.world.roster, &mut g.cues, &mut g.random)
            {
                leave_intermission(g);
            }
        }
        Showing::Finale => {
            let request = g.ui.finale.as_mut().and_then(|finale| {
                finale.tick(&g.world.roster, g.rules.fast_monsters, &mut g.cues)
            });
            match request {
                Some(finale::Request::Wipe) => g.display.melt(),
                Some(finale::Request::NextLevel) => {
                    g.flow.action = Some(GameAction::NextLevel);
                }
                None => {}
            }
        }
        Showing::Demoscreen => g.title.tick(),
    }
}

/// Revives players and does what was asked for in the last tic.
fn prepare_tic(g: &mut GameState) -> Result<(), DoomError> {
    for player in 0..MAX_PLAYERS {
        let roster = &g.world.roster;
        if roster.in_game[player] && roster.players[player].player_state == PlayerState::Reborn {
            revive_player(&mut g.sim(), player)?;
            greet_player(g);
        }
    }
    follow_level_end(g);
    while let Some(action) = g.flow.action.take() {
        perform(g, action)?;
    }
    Ok(())
}

/// Plans what follows if the simulation ended the level.
fn follow_level_end(g: &mut GameState) {
    match g.requests.level_end.take() {
        Some(LevelEnd::Restart) => g.flow.action = Some(GameAction::LoadLevel),
        Some(LevelEnd::Finished { secret }) => {
            g.flow.action = Some(GameAction::Completed { secret });
        }
        None => {}
    }
}

/// Tells on players who are faster than normal, one player at a time.
fn announce_turbo(g: &mut GameState, player: usize) {
    if g.world.roster.players[player].cmd.forward_move > TURBO_THRESHOLD {
        g.flow.is_turbo[player] = true;
    }
    let is_turn =
        g.world.gametic % 32 == 0 && (g.world.gametic / 32) as usize % MAX_PLAYERS == player;
    if is_turn && core::mem::take(&mut g.flow.is_turbo[player]) {
        let message = format!("{} is turbo!", crate::ui::hud::PLAYER_NAMES[player]);
        g.world.roster.players[g.rules.console_player].message = Some(message.into());
    }
}

/// In a net game all players must be at the same place on all computers.
fn check_consistency(g: &mut GameState, player: usize) {
    let (tic, ticdup) = (g.world.gametic, g.main_loop.ticdup);
    if !g.rules.netgame || g.demo.is_net_game || tic % ticdup != 0 {
        return;
    }
    let Player { mo, cmd, .. } = &g.world.roster.players[player];
    let expected = &mut g.flow.consistency[player][(tic / ticdup % BACKUP_TICS) as usize];
    if tic > BACKUP_TICS && *expected != cmd.consistency {
        let message = format!(
            "consistency failure ({} should be {expected})",
            cmd.consistency
        );
        fail(g, &message);
    }
    let body = g.world.thinkers.get(*mo);
    *expected = body.map_or(g.random.show, |body| body.x.0 as u8);
}

/// Pauses or saves if the command of the player says so.
fn obey_special_buttons(g: &mut GameState, player: usize) {
    let buttons = g.world.roster.players[player].cmd.buttons;
    if buttons & BT_SPECIAL == 0 {
        return;
    }
    match buttons & BT_SPECIAL_MASK {
        BTS_PAUSE => {
            g.flow.paused = !g.flow.paused;
            if g.flow.paused {
                g.cues.pause();
            } else {
                g.cues.resume();
            }
        }
        BTS_SAVE_GAME => {
            if g.flow.save_description.is_empty() {
                // another player saves
                g.flow.save_description = String::from("NET g");
            }
            let slot = ((buttons & BTS_SAVE_MASK) >> BTS_SAVE_SHIFT) as usize;
            g.flow.action = Some(GameAction::SaveGame { slot });
        }
        _ => {}
    }
}

/// Whether the level stands still: while the game is paused or, without a net game, in the menu.
pub fn is_halted(g: &GameState) -> bool {
    // the first tic of a level always runs
    let has_begun = g.world.roster.players[g.rules.console_player].view_z != Fixed(1);
    let is_in_menu = !g.rules.netgame && g.ui.menu.is_open() && !g.demo.is_playing();
    g.flow.paused || is_in_menu && has_begun
}

/// Shows what the simulation found to be odd.
fn print_warnings(g: &mut GameState) {
    for warning in core::mem::take(&mut g.requests.warnings) {
        host_eprintln!(g, "{warning}");
    }
}

/// Starts the status bar and the HUD anew if the player at the screen has a new body.
fn greet_player(g: &mut GameState) {
    if core::mem::take(&mut g.requests.player_entered) {
        start_level(g);
    }
}

fn tick_level(g: &mut GameState) {
    if !is_halted(g) {
        let level_time = g.world.thinkers.level_time;
        tick_play(&mut g.sim());
        g.animations.show(level_time, &mut g.assets);
        follow_level_end(g);
    }
    print_warnings(g);
    if core::mem::take(&mut g.requests.stop_automap) && g.ui.automap.is_active() {
        automap::close(g);
    }
    let random = g.random.show_random();
    g.ui.status_bar.tick(&g.world, &g.rules, random);
    g.ui.automap.tick(&g.world);
    g.ui.hud.tick(
        &mut g.world.roster,
        &g.rules,
        g.edition.mode,
        g.ui.menu.show_messages(),
        &mut g.cues,
    );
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
    let GameRules { episode, map, .. } = g.rules;
    let next = if g.edition.mode == GameMode::Commercial {
        match (map, secret) {
            (15, true) => Some(31),
            (31, true) => Some(32),
            (_, true) => None,
            (31 | 32, false) => Some(16),
            (_, false) => Some(map + 1),
        }
    } else if map == 8 || map == 5 && g.edition.version == GameVersion::Chex {
        return After::Victory;
    } else if secret {
        Some(9)
    } else if map == 9 {
        match episode {
            1 => Some(4),
            2 => Some(6),
            3 => Some(7),
            4 => Some(3),
            _ => None,
        }
    } else {
        Some(map + 1)
    };
    After::Level(next.unwrap_or(g.flow.finished.next_map))
}

/// The time in seconds in which one should finish the level.
fn par_time(rules: &GameRules, mode: GameMode) -> i32 {
    match rules.episode {
        _ if mode == GameMode::Commercial => PARS_COMMERCIAL[rules.map - 1],
        episode @ ..4 => PARS[episode][rules.map],
        // Vanilla has no times for the fourth episode and shows some of Doom II.
        _ => PARS_COMMERCIAL[rules.map],
    }
}

/// Leaves the level for the intermission, or for the finale of the episode.
fn complete_level(g: &mut GameState, secret: bool) {
    let commercial = g.edition.mode == GameMode::Commercial;
    // some releases of Doom II lack the secret levels
    let secret = secret && !(commercial && !g.wad.has("map31"));
    let roster = &mut g.world.roster;
    for (player, in_game) in roster.players.iter_mut().zip(roster.in_game) {
        if in_game {
            player.finish_level(&mut g.world.thinkers);
        }
    }
    if g.ui.automap.is_active() {
        automap::close(g);
    }
    let next_map = match level_after(g, secret) {
        After::Victory => {
            g.flow.action = Some(GameAction::Victory);
            return;
        }
        After::Level(map) => map,
    };
    let roster = &mut g.world.roster;
    if !commercial && g.rules.map == 9 {
        for player in &mut roster.players {
            player.did_secret = true;
        }
    }
    let level_time = g.world.thinkers.level_time;
    g.flow.finished = FinishedLevel {
        episode: g.rules.episode,
        map: g.rules.map,
        next_map,
        secret_exit: secret,
        did_secret: roster.players[g.rules.console_player].did_secret,
        kills: roster.total_kills,
        items: roster.total_items,
        secrets: roster.total_secrets,
        par_time: TICRATE * par_time(&g.rules, g.edition.mode),
        time: level_time,
        player: g.rules.console_player,
        players: core::array::from_fn(|i| {
            let player = &roster.players[i];
            PlayerResult {
                in_game: roster.in_game[i],
                kills: player.kill_count,
                items: player.item_count,
                secrets: player.secret_count,
                frags: player.frags,
            }
        }),
    };
    g.flow.state = Showing::Intermission;
    g.flow.is_view_active = false;
    g.ui.automap.hide();
    start_intermission(g);
}

/// After the intermission comes the next level, or in Doom II sometimes a text before it.
fn leave_intermission(g: &mut GameState) {
    let secret = g.flow.finished.secret_exit;
    if secret {
        g.world.roster.players[g.rules.console_player].did_secret = true;
    }
    let has_text = g.edition.mode == GameMode::Commercial
        && match g.rules.map {
            15 | 31 => secret,
            6 | 11 | 20 | 30 => true,
            _ => false,
        };
    if has_text {
        start_finale(g);
    } else {
        g.flow.action = Some(GameAction::NextLevel);
    }
}

fn load_game(g: &mut GameState, data: &[u8]) -> Result<(), DoomError> {
    let Some((header, save)) = savegame::parse(data)? else {
        // another format or version
        return Ok(());
    };
    g.world.roster.in_game = header.in_game;
    init_new(g, header.skill, header.episode, header.map)?;
    g.world.thinkers.level_time = header.level_time;
    restore(&mut g.sim(), save)?;
    g.renderer.apply_new_size();
    fill_back_screen(g);
    Ok(())
}

/// Writes the file under another name first, so that the old one survives a failure.
fn save_game(g: &mut GameState, slot: usize) -> Result<(), DoomError> {
    let temporary = temp_save_game_file();
    let description = g.flow.save_description.clone();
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
    let file = save_game_file(slot);
    g.host.remove_file(&file);
    g.host.rename_file(&temporary, &file);
    g.flow.save_description.clear();
    g.world.roster.players[g.rules.console_player].message = Some("game saved.".into());
    fill_back_screen(g);
    Ok(())
}

/// Ends what a net game or a demo has set.
pub fn back_to_one_player(g: &mut GameState) {
    g.demo.stop_playing();
    g.demo.is_net_game = false;
    g.rules.netgame = false;
    g.rules.deathmatch = 0;
    g.world.roster.in_game[1..].fill(false);
    g.rules.respawn_option = false;
    g.rules.fast_option = false;
    g.rules.no_monsters = false;
    g.rules.console_player = 0;
}

/// Starts a game with the players and options of the rules.
pub fn init_new(
    g: &mut GameState,
    skill: Skill,
    mut episode: usize,
    map: usize,
) -> Result<(), DoomError> {
    if g.flow.paused {
        g.flow.paused = false;
        g.cues.resume();
    }
    if g.edition.version >= GameVersion::Ultimate {
        if episode == 0 {
            episode = 4;
        }
    } else {
        episode = episode.clamp(1, 3);
    }
    if episode > 1 && g.edition.mode == GameMode::Shareware {
        episode = 1;
    }
    let map = if g.edition.mode == GameMode::Commercial {
        map.max(1)
    } else {
        map.clamp(1, 9)
    };
    g.random = RandomState::new();
    g.rules.respawn_monsters = skill == Skill::Nightmare || g.rules.respawn_option;
    g.rules.fast_monsters = skill == Skill::Nightmare || g.rules.fast_option;
    for player in &mut g.world.roster.players {
        player.player_state = PlayerState::Reborn;
    }
    g.flow.is_user_game = true;
    g.flow.paused = false;
    g.demo.stop_playing();
    g.ui.automap.hide();
    g.rules.episode = episode;
    g.rules.map = map;
    g.rules.skill = skill;
    g.flow.is_view_active = true;
    set_sky(g)?;
    load_level(g)
}

pub struct FlowState {
    /// A later action replaces an earlier one.
    pub action: Option<GameAction>,
    pub state: Showing,
    pub paused: bool,
    /// The next command pauses the game or goes on with it.
    send_pause: bool,
    /// The slot to save to, until the next command carries it.
    send_save: Option<usize>,
    pub is_user_game: bool,
    pub is_view_active: bool,
    /// Who was seen to be faster than normal.
    is_turbo: [bool; MAX_PLAYERS],
    pub shown_player: usize,
    save_description: String,
    /// The level before this one, or the one whose intermission is shown.
    pub finished: FinishedLevel,
    /// For each player and tic, a part of the place where the player was.
    pub consistency: [[u8; BACKUP_TICS as usize]; MAX_PLAYERS],
}

impl FlowState {
    pub const fn new() -> Self {
        Self {
            action: None,
            state: Showing::Level,
            paused: false,
            send_pause: false,
            send_save: None,
            is_user_game: false,
            is_view_active: false,
            is_turbo: [false; MAX_PLAYERS],
            shown_player: 0,
            save_description: String::new(),
            finished: FinishedLevel::new(),
            consistency: [[0; BACKUP_TICS as usize]; MAX_PLAYERS],
        }
    }
}

impl FlowState {
    pub fn new_game(&mut self, skill: Skill, episode: usize, map: usize) {
        self.action = Some(GameAction::NewGame {
            skill,
            episode,
            map,
        });
    }
    pub fn play_demo(&mut self, lump: &str) {
        self.action = Some(GameAction::PlayDemo(lump.to_string()));
    }
    /// What the next command says instead of fire and use, if there is something: pause or save.
    pub fn take_special_buttons(&mut self) -> Option<u8> {
        let pause = core::mem::take(&mut self.send_pause);
        let save = self.send_save.take();
        save.map(|slot| BT_SPECIAL | BTS_SAVE_GAME | (slot as u8) << BTS_SAVE_SHIFT)
            .or(pause.then_some(BT_SPECIAL | BTS_PAUSE))
    }
    /// Saves the game with the next command.
    pub fn save_game(&mut self, slot: usize, description: &str) {
        self.send_save = Some(slot);
        // vanilla copied into a 32 byte buffer
        let length = description.len().min(31);
        self.save_description =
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
    secret_exit: bool,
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
    pub players: [PlayerResult; MAX_PLAYERS],
}

#[derive(Copy, Clone)]
pub struct PlayerResult {
    pub in_game: bool,
    pub kills: i32,
    pub items: i32,
    pub secrets: i32,
    pub frags: [i32; MAX_PLAYERS],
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
                frags: [0; MAX_PLAYERS],
            }; MAX_PLAYERS],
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
static PARS_COMMERCIAL: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150,
    240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30,
];

const BTS_SAVE_SHIFT: u8 = 2;
const BTS_SAVE_MASK: u8 = 28;
const BTS_SAVE_GAME: u8 = 2;
const BTS_PAUSE: u8 = 1;
const BT_SPECIAL_MASK: u8 = 3;
