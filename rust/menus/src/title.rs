//! What is shown while no game is played: pictures and demos in turn (C: d_main.c).
use crate::prelude::*;
use doom_pictures::canvas::Canvas;
use doom_sim::edition::Edition;

pub struct Title {
    /// The next part starts before the next tic.
    is_over: bool,
    /// The number of the part that is shown, if there was one yet.
    part: Option<usize>,
    picture: &'static str,
    /// How long the picture stays.
    tics: i32,
}

/// One of the things that are shown in turn.
pub enum Part {
    /// A picture, and for how many tics.
    Picture(&'static str, i32),
    Demo(&'static str),
}

/// The parts that are shown in turn.
fn part(number: usize, mode: GameMode) -> Part {
    let is_doom2 = mode == GameMode::Commercial;
    match number {
        0 | 4 if is_doom2 => Part::Picture("TITLEPIC", 11 * TICRATE),
        0 => Part::Picture("TITLEPIC", 170),
        1 => Part::Demo("demo1"),
        2 => Part::Picture("CREDIT", 200),
        3 => Part::Demo("demo2"),
        4 if mode == GameMode::Retail => Part::Picture("CREDIT", 200),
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
    /// Lets the first part start.
    pub fn restart(&mut self) {
        self.part = None;
        self.go_on();
    }
    /// The next part, if the last one is over.
    pub fn next_part(&mut self, edition: &Edition) -> Option<Part> {
        if !core::mem::take(&mut self.is_over) {
            return None;
        }
        let has_fourth_demo = matches!(edition.version, GameVersion::Ultimate | GameVersion::Final);
        let count = if has_fourth_demo { 7 } else { 6 };
        let number = self.part.map_or(0, |last| (last + 1) % count);
        self.part = Some(number);
        Some(part(number, edition.mode))
    }
    pub fn show(&mut self, picture: &'static str, tics: i32) {
        self.picture = picture;
        self.tics = tics;
    }
    pub fn draw(&self, canvas: &mut Canvas) {
        canvas.draw_named(0, 0, self.picture);
    }
    /// One tic of a picture.
    pub fn tick(&mut self) {
        self.tics -= 1;
        if self.tics < 0 {
            self.go_on();
        }
    }
}
