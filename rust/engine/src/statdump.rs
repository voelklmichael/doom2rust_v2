//! Statistics dump on exit (C: statdump.c).
use crate::game::GameState;
use crate::m_argv::M_ParmExists;
#[allow(unused_imports)]
use crate::prelude::*;
use crate::types::*;
pub fn StatCopy(g: &mut GameState) {
    if M_ParmExists(g, "-statdump") && g.statdump.num_captured_stats < MAX_CAPTURES {
        g.statdump.captured_stats[g.statdump.num_captured_stats as usize] = g.g_game.wminfo;
        g.statdump.num_captured_stats += 1;
    }
}
pub fn StatDump(_g: &mut GameState) {}

pub struct StatdumpState {
    pub captured_stats: [wbstartstruct_t; 32],
    pub num_captured_stats: i32,
}
impl StatdumpState {
    pub const fn new() -> Self {
        Self {
            captured_stats: [wbstartstruct_t {
                epsd: 0,
                didsecret: false,
                last: 0,
                next: 0,
                maxkills: 0,
                maxitems: 0,
                maxsecret: 0,
                maxfrags: 0,
                partime: 0,
                pnum: 0,
                plyr: [wbplayerstruct_t {
                    in_0: false,
                    skills: 0,
                    sitems: 0,
                    ssecret: 0,
                    stime: 0,
                    frags: [0; 4],
                    score: 0,
                }; 4],
            }; 32],
            num_captured_stats: 0,
        }
    }
}

impl Default for StatdumpState {
    fn default() -> Self {
        Self::new()
    }
}
