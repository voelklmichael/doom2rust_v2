//! doomgeneric entry points: create/tick and the framebuffer (C: doomgeneric.c).
use crate::d_main::doom_main;
use crate::game::GameState;
use crate::prelude::*;
use crate::types::*;
pub fn doomgeneric_create(g: &mut GameState, config: crate::config::Config) {
    g.config = config;
    g.doomgeneric.DG_ScreenBuffer = vec![0; (DOOMGENERIC_RESX * DOOMGENERIC_RESY) as usize];
    doom_main(g);
}

pub struct DoomgenericState {
    pub DG_ScreenBuffer: Vec<pixel_t>,
}
impl DoomgenericState {
    pub const fn new() -> Self {
        Self {
            DG_ScreenBuffer: Vec::new(),
        }
    }
}
