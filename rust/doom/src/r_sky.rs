use crate::types::*;
use crate::src::game::{GameState};
#[no_mangle]
pub unsafe extern "C" fn R_InitSkyMap(g: &mut GameState) {
    g.r_sky.skytexturemid = 100 as ::core::ffi::c_int * FRACUNIT;
}

pub struct RSkyState {
    pub skyflatnum: ::core::ffi::c_int,
    pub skytexture: ::core::ffi::c_int,
    pub skytexturemid: ::core::ffi::c_int,
}
impl RSkyState {
    pub const fn new() -> Self {
        Self {
            skyflatnum: 0,
            skytexture: 0,
            skytexturemid: 0,
        }
    }
}
