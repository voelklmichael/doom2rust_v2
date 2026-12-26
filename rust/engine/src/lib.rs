//! Doom, ported to Rust. A module with `(C: x.c)` in its header covers that file of the original sources.
#![no_std]
extern crate alloc;

#[macro_use]
pub mod host;
mod config;
mod engine;
mod error;
mod game;
mod prelude;
mod render;
mod sha1;
mod sound;
mod ui;

pub use config::{Config, DemoFile, View, WadFile};
pub use doom_pictures::scene::LevelScene;
pub use doom_sim::edition::{GameMission, GameVersion};
pub use doom_sim::rules::Skill;
pub use doom_sim::steering::{Steer, SteerPace};
pub use engine::Engine;
pub use game::keys::*;
pub use host::{Frame, Host};
