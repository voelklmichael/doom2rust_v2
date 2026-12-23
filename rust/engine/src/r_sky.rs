//! Sky texture setup (C: r_sky.c).
use crate::game::GameState;
use crate::types::*;
pub fn init_sky_map(g: &mut GameState) {
    g.renderer.sky.skytexturemid = (100 * FRACUNIT).0;
}

pub struct SkyState {
    pub skyflatnum: usize,
    pub skytexture: usize,
    pub skytexturemid: i32,
}
impl SkyState {
    pub const fn new() -> Self {
        Self {
            skyflatnum: 0,
            skytexture: 0,
            skytexturemid: 0,
        }
    }
}
