use crate::types::*;
use crate::src::d_main::{D_DoomMain};
use crate::src::doomgeneric_headless::{DG_Init};
use crate::src::m_argv::{M_FindResponseFile};
use crate::src::game::{GameState};
extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn doomgeneric_Create(g: &mut GameState, 
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) {
    g.m_argv.myargc = argc;
    g.m_argv.myargv = argv;
    M_FindResponseFile(g);
    g.doomgeneric.DG_ScreenBuffer =
        malloc((DOOMGENERIC_RESX * DOOMGENERIC_RESY * 4 as ::core::ffi::c_int) as size_t)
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
