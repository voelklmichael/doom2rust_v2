//! Doom, ported to Rust. A module with `(C: x.c)` in its header covers that file of the original sources.
#![no_std]
extern crate alloc;

#[macro_use]
pub mod host;
mod config;
mod engine;
mod error;
mod game;
mod math;
mod play;
mod prelude;
mod render;
mod sha1;
mod sound;
mod types;
mod ui;
mod wad;

pub use config::{Config, DemoFile, WadFile};
pub use engine::Engine;
pub use host::{Frame, Host};
/// Constants the front ends need to fill in a [`Config`] and to feed input.
pub use types::{
    DOOMGENERIC_RESX, DOOMGENERIC_RESY, KEY_BACKSPACE, KEY_DOWNARROW, KEY_ENTER, KEY_ESCAPE,
    KEY_F1, KEY_F2, KEY_F3, KEY_F4, KEY_F5, KEY_F6, KEY_F7, KEY_F8, KEY_F9, KEY_F10, KEY_F11,
    KEY_F12, KEY_FIRE, KEY_LEFTARROW, KEY_RALT, KEY_RCTRL, KEY_RIGHTARROW, KEY_RSHIFT,
    KEY_STRAFE_L, KEY_STRAFE_R, KEY_TAB, KEY_UPARROW, KEY_USE, Skill,
};
pub use types::{GameMission, GameVersion};
