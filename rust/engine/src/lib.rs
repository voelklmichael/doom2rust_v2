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
mod ui;
mod wad;

pub use config::{Config, DemoFile, WadFile};
pub use engine::Engine;
pub use game::edition::{GameMission, GameVersion};
pub use game::keys::*;
pub use host::{Frame, Host};
pub use play::rules::Skill;
pub use ui::video::{DOOMGENERIC_RESX, DOOMGENERIC_RESY};
