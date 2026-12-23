//! doomgeneric entry points: create/tick and the framebuffer (C: doomgeneric.c).
use crate::d_main::doom_main;
use crate::game::GameState;
use crate::prelude::*;
use crate::types::*;
pub fn doomgeneric_create(g: &mut GameState, config: crate::config::Config) {
    g.config = config;
    g.doomgeneric.dg_screen_buffer = vec![0; (DOOMGENERIC_RESX * DOOMGENERIC_RESY) as usize];
    doom_main(g);
}

pub struct DoomgenericState {
    pub dg_screen_buffer: Vec<Pixel>,
}
impl DoomgenericState {
    pub const fn new() -> Self {
        Self {
            dg_screen_buffer: Vec::new(),
        }
    }
}
