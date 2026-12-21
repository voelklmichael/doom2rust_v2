#![forbid(unsafe_code)]
//! doomgeneric entry points: create/tick and the framebuffer (C: doomgeneric.c).
use crate::types::*;
use crate::src::d_main::{D_DoomMain};
use crate::src::doomgeneric_headless::{DG_Init};
use crate::src::m_argv::{M_FindResponseFile};
use crate::src::game::{GameState};
pub fn doomgeneric_Create(g: &mut GameState, args: Vec<String>) {
    g.m_argv.set(args);
    M_FindResponseFile(g);
    g.doomgeneric.DG_ScreenBuffer = vec![0 as pixel_t; (DOOMGENERIC_RESX * DOOMGENERIC_RESY) as usize];
    DG_Init();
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
