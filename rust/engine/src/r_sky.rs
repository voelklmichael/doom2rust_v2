//! Sky texture setup (C: r_sky.c).
use crate::types::*;
pub fn init_sky_map(sky: &mut SkyState) {
    sky.skytexturemid = (100 * FRACUNIT).0;
}

pub struct SkyState {
    pub skytexture: usize,
    pub skytexturemid: i32,
}
impl SkyState {
    pub const fn new() -> Self {
        Self {
            skytexture: 0,
            skytexturemid: 0,
        }
    }
}
