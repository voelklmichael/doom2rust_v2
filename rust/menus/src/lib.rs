//! Everything that is shown over the level or between levels: the menu, the messages, the title, the intermission and
//! the finale. What they want from the rest of the game they return as requests.
#![no_std]
extern crate alloc;

pub mod finale;
pub mod hud;
pub mod intermission;
pub mod melt;
pub mod menu;
pub mod menu_items;
mod prelude;
pub mod quit_messages;
pub mod text;
pub mod title;
