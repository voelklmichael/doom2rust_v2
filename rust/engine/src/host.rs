//! The boundary between the engine and the outside world.
//!
//! The engine is `no_std` and does no I/O of its own: everything it needs from the platform
//! (files, console, clock, input, video, sound) goes through the [`Host`] trait. Front ends
//! (headless oracle runner, windowed player) implement it.
use crate::config::View;
use crate::prelude::Pixel;
use alloc::vec::Vec;
use doom_pictures::scene::Art;

/// A finished frame handed to the host.
pub struct Frame<'a> {
    /// Game tic at which the frame was drawn.
    pub tic: i32,
    /// 640 by 400 pixels, or more with [`Config::scale`](crate::Config::scale) above 2.
    pub width: usize,
    pub height: usize,
    /// Row by row, `0x00RRGGBB`. In an overlay the highest byte is 0xff for each pixel to be shown, and pixels
    /// that are 0 are not there.
    pub pixels: &'a [Pixel],
    /// The frame only has what is drawn over the level, such as messages and the menu: the host shows the
    /// level itself in this view, from [`Engine::level`](crate::Engine::level). There it also gets what is drawn over it,
    /// if `art` is not the original one; these pixels are then empty.
    pub overlaid: Option<View>,
    /// How the host should show the pictures in it.
    pub art: Art,
    /// Hash of the game state; only computed if [`Host::wants_state_hash`] is true, else 0.
    pub state_hash: u64,
}

/// Sound and music commands from the engine to the host's audio backend.
pub enum SoundCmd<'a> {
    /// The `GENMIDI` lump (OPL instrument bank), sent once at start-up if the WAD has one.
    InitMusic {
        genmidi: &'a [u8],
    },
    /// Start a sound effect on `channel`. `data` is the `DS*` lump (DMX format), `lump` its lump
    /// number (stable cache key). `vol` is 0..=127, `sep` 0..=254 (128 = centre).
    StartSfx {
        channel: usize,
        lump: usize,
        data: &'a [u8],
        vol: i32,
        sep: i32,
    },
    UpdateSfx {
        channel: usize,
        vol: i32,
        sep: i32,
    },
    StopSfx {
        channel: usize,
    },
    /// Play a `D_*` music lump (MUS format).
    PlaySong {
        data: &'a [u8],
        looping: bool,
    },
    StopSong,
    PauseSong,
    ResumeSong,
    /// 0..=127
    SetMusicVolume(i32),
}

pub trait Host {
    // ---- storage ----
    /// Whole contents of a file (WADs, savegames, ...), or `None` if it cannot be read.
    fn read_file(&mut self, path: &str) -> Option<Vec<u8>>;
    fn write_file(&mut self, path: &str, data: &[u8]) -> bool;
    fn remove_file(&mut self, path: &str);
    fn rename_file(&mut self, from: &str, to: &str);
    /// True for files and directories.
    fn file_exists(&mut self, path: &str) -> bool;
    fn create_dir(&mut self, path: &str);

    // ---- console / process ----
    /// Console output (stdout).
    fn print(&mut self, text: &str);
    /// Diagnostics (stderr).
    fn eprint(&mut self, text: &str);
    /// Unrecoverable engine error (`fail`): show `msg` and terminate.
    fn fatal(&mut self, msg: &str) -> !;
    /// The player quit the game (`quit`): terminate.
    fn quit(&mut self) -> !;

    // ---- time ----
    fn ticks_ms(&mut self) -> u32;
    fn sleep_ms(&mut self, ms: u32);

    // ---- input ----
    /// Next pending key event `(pressed, doom key code)`. `make_tic` is the engine's current
    /// input tic (scripted input is keyed on it).
    fn poll_key(&mut self, make_tic: i32) -> Option<(bool, u8)>;

    // ---- sound ----
    /// Sound and music command; a silent host ignores it.
    fn sound(&mut self, cmd: SoundCmd);
    /// Is the sound effect started on `channel` still audible? (The engine frees channels
    /// whose sound has ended.)
    fn sfx_playing(&mut self, channel: usize) -> bool;

    // ---- video ----
    fn set_title(&mut self, title: &str);
    fn present(&mut self, frame: &Frame);
    /// Should frames carry [`Frame::state_hash`]?
    fn wants_state_hash(&self) -> bool;
}

/// `print!` through the host (needs a `g: &mut GameState` in scope, passed first).
#[macro_export]
macro_rules! host_print {
    ($g:expr, $($t:tt)*) => {{
        let s = ::alloc::format!($($t)*);
        $g.host.print(&s)
    }};
}
#[macro_export]
macro_rules! host_println {
    ($g:expr) => { $g.host.print("\n") };
    ($g:expr, $($t:tt)*) => {{
        let mut s = ::alloc::format!($($t)*);
        s.push('\n');
        $g.host.print(&s)
    }};
}
#[macro_export]
macro_rules! host_eprintln {
    ($g:expr, $($t:tt)*) => {{
        let mut s = ::alloc::format!($($t)*);
        s.push('\n');
        $g.host.eprint(&s)
    }};
}
#[macro_export]
macro_rules! host_eprint {
    ($g:expr, $($t:tt)*) => {{
        let s = ::alloc::format!($($t)*);
        $g.host.eprint(&s)
    }};
}
