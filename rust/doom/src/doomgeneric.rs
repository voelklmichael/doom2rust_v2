use crate::types::*;
use crate::src::d_main::{D_DoomMain};
use crate::src::doomgeneric_headless::{DG_Init};
use crate::src::m_argv::{M_FindResponseFile, myargc, myargv};
extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
}
#[no_mangle]
pub static mut DG_ScreenBuffer: *mut pixel_t = ::core::ptr::null::<pixel_t>() as *mut pixel_t;
#[no_mangle]
pub unsafe extern "C" fn doomgeneric_Create(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) {
    myargc = argc;
    myargv = argv;
    M_FindResponseFile();
    DG_ScreenBuffer =
        malloc((DOOMGENERIC_RESX * DOOMGENERIC_RESY * 4 as ::core::ffi::c_int) as size_t)
            as *mut pixel_t;
    DG_Init();
    D_DoomMain();
}
