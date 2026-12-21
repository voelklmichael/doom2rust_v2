use crate::types::*;
use crate::src::game::{GameState};
use crate::src::w_file_stdc::{W_StdC_OpenFile, W_StdC_Read};
pub unsafe fn W_OpenFile(g: &mut GameState, path: &str) -> *mut wad_file_t {
    W_StdC_OpenFile(g, path)
}
pub unsafe fn W_Read(g: &mut GameState, 
    wad: *mut wad_file_t,
    offset: ::core::ffi::c_uint,
    buffer: *mut ::core::ffi::c_void,
    buffer_len: size_t,
) -> size_t {
    W_StdC_Read(g, wad, offset, buffer, buffer_len)
}
