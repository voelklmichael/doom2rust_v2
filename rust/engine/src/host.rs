//! The boundary between the engine and the outside world.
//!
//! The engine is `no_std` and does no I/O of its own: everything it needs from the platform
//! (files, console, clock, input, video, sound) goes through the [`Host`] trait. Front ends
//! (headless oracle runner, windowed player) implement it.
#[allow(unused_imports)]
use crate::prelude::*;
use crate::types::pixel_t;
use alloc::vec::Vec;

/// A finished frame handed to the host.
pub struct Frame<'a> {
    /// Game tic at which the frame was drawn.
    pub tic: i32,
    /// `DOOMGENERIC_RESX * DOOMGENERIC_RESY` pixels, `0x00RRGGBB`.
    pub pixels: &'a [pixel_t],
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
        channel: i32,
        lump: i32,
        data: &'a [u8],
        vol: i32,
        sep: i32,
    },
    UpdateSfx {
        channel: i32,
        vol: i32,
        sep: i32,
    },
    StopSfx {
        channel: i32,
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
    /// Unrecoverable engine error (`I_Error`): show `msg` and terminate.
    fn fatal(&mut self, msg: &str) -> !;
    /// The player quit the game (`I_Quit`): terminate.
    fn quit(&mut self) -> !;

    // ---- time ----
    fn ticks_ms(&mut self) -> u32;
    fn sleep_ms(&mut self, ms: u32);

    // ---- input ----
    /// Next pending key event `(pressed, doom key code)`. `make_tic` is the engine's current
    /// input tic (scripted input is keyed on it).
    fn poll_key(&mut self, make_tic: i32) -> Option<(bool, u8)>;

    // ---- sound ----
    /// Sound and music command; the default host is silent.
    fn sound(&mut self, _cmd: SoundCmd) {}
    /// Is the sound effect started on `channel` still audible? (The engine frees channels
    /// whose sound has ended.)
    fn sfx_playing(&mut self, _channel: i32) -> bool {
        false
    }

    // ---- video ----
    fn set_title(&mut self, _title: &str) {}
    fn present(&mut self, frame: &Frame);
    fn wants_state_hash(&self) -> bool {
        false
    }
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

/// A host that does nothing; only used to build a `GameState` for `Default`.
pub struct NullHost;
impl Host for NullHost {
    fn read_file(&mut self, _: &str) -> Option<Vec<u8>> {
        None
    }
    fn write_file(&mut self, _: &str, _: &[u8]) -> bool {
        false
    }
    fn remove_file(&mut self, _: &str) {}
    fn rename_file(&mut self, _: &str, _: &str) {}
    fn file_exists(&mut self, _: &str) -> bool {
        false
    }
    fn create_dir(&mut self, _: &str) {}
    fn print(&mut self, _: &str) {}
    fn eprint(&mut self, _: &str) {}
    fn fatal(&mut self, msg: &str) -> ! {
        panic!("{}", msg)
    }
    fn quit(&mut self) -> ! {
        panic!("quit")
    }
    fn ticks_ms(&mut self) -> u32 {
        0
    }
    fn sleep_ms(&mut self, _: u32) {}
    fn poll_key(&mut self, _: i32) -> Option<(bool, u8)> {
        None
    }
    fn present(&mut self, _: &Frame) {}
}
