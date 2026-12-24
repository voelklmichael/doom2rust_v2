//! What is shown while no game is played: pictures and demos in turn (C: d_main.c).
use crate::game::GameState;
use crate::types::*;

pub struct Title {
    /// The next part starts before the next tic.
    is_over: bool,
    /// The number of the part that is shown, if there was one yet.
    part: Option<usize>,
    picture: &'static str,
    /// How long the picture stays.
    tics: i32,
}

enum Part {
    Picture(&'static str, i32),
    Demo(&'static str),
}

/// The parts that are shown in turn.
fn part(number: usize, gamemode: GameMode) -> Part {
    let is_doom2 = gamemode == GameMode::Commercial;
    match number {
        0 | 4 if is_doom2 => Part::Picture("TITLEPIC", 11 * TICRATE),
        0 => Part::Picture("TITLEPIC", 170),
        1 => Part::Demo("demo1"),
        2 => Part::Picture("CREDIT", 200),
        3 => Part::Demo("demo2"),
        4 if gamemode == GameMode::Retail => Part::Picture("CREDIT", 200),
        4 => Part::Picture("HELP2", 200),
        5 => Part::Demo("demo3"),
        _ => Part::Demo("demo4"),
    }
}

impl Title {
    pub const fn new() -> Self {
        Self {
            is_over: false,
            part: None,
            picture: "",
            tics: 0,
        }
    }
    /// Lets the next part start.
    pub fn go_on(&mut self) {
        self.is_over = true;
    }
    /// One tic of a picture.
    pub fn tick(&mut self) {
        self.tics -= 1;
        if self.tics < 0 {
            self.go_on();
        }
    }
}

/// Goes back to the title.
pub fn start_title(g: &mut GameState) {
    g.requests.action = None;
    g.title.part = None;
    g.title.go_on();
}

/// Starts the next part if the last one is over.
pub fn change_part(g: &mut GameState) {
    if !core::mem::take(&mut g.title.is_over) {
        return;
    }
    g.world.roster.players[g.rules.consoleplayer].playerstate = PlayerState::Live;
    g.g_game.usergame = false;
    g.g_game.paused = false;
    g.requests.action = None;

    let has_fourth_demo = matches!(
        g.doomstat.gameversion,
        GameVersion::Ultimate | GameVersion::Final
    );
    let count = if has_fourth_demo { 7 } else { 6 };
    let number = g.title.part.map_or(0, |last| (last + 1) % count);
    g.title.part = Some(number);
    let (picture, tics) = match part(number, g.doomstat.gamemode) {
        Part::Demo(lump) => return g.requests.play_demo(lump),
        Part::Picture(picture, tics) => (picture, tics),
    };
    if picture == "TITLEPIC" {
        let is_doom2 = g.doomstat.gamemode == GameMode::Commercial;
        let music = if is_doom2 {
            Music::Dm2ttl
        } else {
            Music::Intro
        };
        g.cues.music(music, false);
    }
    g.title.tics = tics;
    g.g_game.gamestate = GameStateKind::Demoscreen;
    let is_missing = g.d_main.bfgedition && g.w_wad.check_num_for_name(picture).is_none();
    g.title.picture = if is_missing { "INTERPIC" } else { picture };
}

pub fn draw_title(g: &mut GameState) {
    let picture = g.title.picture;
    g.canvas().draw_named(0, 0, picture);
}
