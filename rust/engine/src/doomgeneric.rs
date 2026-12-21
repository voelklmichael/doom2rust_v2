//! doomgeneric entry points: create/tick and the framebuffer (C: doomgeneric.c).
use crate::d_main::D_DoomMain;
use crate::game::GameState;
#[allow(unused_imports)]
use crate::prelude::*;
use crate::types::*;
pub fn doomgeneric_Create(g: &mut GameState, config: crate::config::Config) {
    g.config = config;
    g.doomgeneric.DG_ScreenBuffer =
        vec![0 as pixel_t; (DOOMGENERIC_RESX * DOOMGENERIC_RESY) as usize];
    D_DoomMain(g);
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

impl Default for DoomgenericState {
    fn default() -> Self {
        Self::new()
    }
}
