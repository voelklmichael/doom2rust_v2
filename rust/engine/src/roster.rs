//! The players, who is in the game, and the level's totals.
use crate::types::{MobjRef, Player};
use alloc::collections::VecDeque;

pub struct RosterState {
    pub playeringame: [bool; 4],
    pub players: [Player; 4],
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    /// The bodies left by players who were reborn, oldest first.
    pub bodyque: VecDeque<MobjRef>,
    /// Statistics of the finished level, for the intermission screen.
    pub wminfo: Wbstartstruct,
}
impl RosterState {
    pub const fn new() -> Self {
        Self {
            playeringame: [false; 4],
            players: [const { Player::zeroed() }; 4],
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            bodyque: VecDeque::new(),
            wminfo: Wbstartstruct {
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
                plyr: [Wbplayerstruct {
                    in_0: false,
                    skills: 0,
                    sitems: 0,
                    ssecret: 0,
                    stime: 0,
                    frags: [0; 4],
                }; 4],
            },
        }
    }
}

#[derive(Copy, Clone)]
pub struct Wbplayerstruct {
    pub in_0: bool,
    pub skills: i32,
    pub sitems: i32,
    pub ssecret: i32,
    pub stime: i32,
    pub frags: [i32; 4],
}
#[derive(Copy, Clone)]
pub struct Wbstartstruct {
    pub epsd: usize,
    pub didsecret: bool,
    /// Map numbers counted from 0 of the finished and the next level.
    pub last: usize,
    pub next: usize,
    pub maxkills: i32,
    pub maxitems: i32,
    pub maxsecret: i32,
    pub maxfrags: i32,
    pub partime: i32,
    pub pnum: usize,
    pub plyr: [Wbplayerstruct; 4],
}
