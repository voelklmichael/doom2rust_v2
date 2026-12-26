//! The names that most modules need: those of the simulation, and the main ones of the program around it.
pub use doom_sim::prelude::*;

pub use crate::game::flow::Showing;
pub use crate::ui::video::Pixel;
pub use doom_input::event::Event;
pub use doom_input::keys::*;
pub use doom_pictures::canvas::{SCREEN_HEIGHT, SCREEN_WIDTH};
