use crate::types::*;
use crate::src::d_main::{D_DoomMain};
use crate::src::doomgeneric_headless::{DG_Init};
use crate::src::m_argv::{M_FindResponseFile};
use crate::src::game::{GameState};
pub unsafe fn doomgeneric_Create(g: &mut GameState, args: Vec<String>) {
    g.m_argv.set(args);
    M_FindResponseFile(g);
    g.doomgeneric.DG_ScreenBuffer =
        crate::src::cstr::malloc((DOOMGENERIC_RESX * DOOMGENERIC_RESY * 4 as ::core::ffi::c_int) as size_t)
            as *mut pixel_t;
    DG_Init();
    D_DoomMain(g);
}

pub struct DoomgenericState {
    pub DG_ScreenBuffer: *mut pixel_t,
}
impl DoomgenericState {
    pub const fn new() -> Self {
        Self {
            DG_ScreenBuffer: ::core::ptr::null::<pixel_t>() as *mut pixel_t,
        }
    }
}
