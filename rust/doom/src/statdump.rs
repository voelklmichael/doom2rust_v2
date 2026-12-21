#![forbid(unsafe_code)]
use crate::types::*;
use crate::src::m_argv::{M_ParmExists};
use crate::src::game::{GameState};
pub fn StatCopy(g: &mut GameState) {
    if M_ParmExists(g, "-statdump") != 0 && g.statdump.num_captured_stats < MAX_CAPTURES {
        g.statdump.captured_stats[g.statdump.num_captured_stats as usize] = g.g_game.wminfo;
        g.statdump.num_captured_stats += 1;
    }
}
pub fn StatDump(_g: &mut GameState) {}

pub struct StatdumpState {
    pub captured_stats: [wbstartstruct_t; 32],
    pub num_captured_stats: ::core::ffi::c_int,
}
impl StatdumpState {
    pub const fn new() -> Self {
        Self {
            captured_stats: [wbstartstruct_t {
    epsd: 0,
    didsecret: 0,
    last: 0,
    next: 0,
    maxkills: 0,
    maxitems: 0,
    maxsecret: 0,
    maxfrags: 0,
    partime: 0,
    pnum: 0,
    plyr: [wbplayerstruct_t {
        in_0: 0,
        skills: 0,
        sitems: 0,
        ssecret: 0,
        stime: 0,
        frags: [0; 4],
        score: 0,
    }; 4],
}; 32],
            num_captured_stats: 0 as ::core::ffi::c_int,
        }
    }
}
