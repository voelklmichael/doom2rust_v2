//! Sky texture setup (C: r_sky.c).
use crate::game::GameState;
use crate::types::*;
pub fn R_InitSkyMap(g: &mut GameState) {
    g.renderer.sky.skytexturemid = (100 * FRACUNIT).0;
}

pub struct RSkyState {
    pub skyflatnum: i32,
    pub skytexture: i32,
    pub skytexturemid: i32,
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
