//! The players, who is in the game, and the level's totals.
use crate::types::{MobjRef, Player, Wbplayerstruct, Wbstartstruct};

pub struct RosterState {
    pub playeringame: [bool; 4],
    pub players: [Player; 4],
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub bodyque: [MobjRef; 32],
    pub bodyqueslot: i32,
    /// Statistics of the finished level, for the intermission screen.
    pub wminfo: Wbstartstruct,
}
impl RosterState {
    pub const fn new() -> Self {
        Self {
            playeringame: [false; 4],
            players: [Player::zeroed(); 4],
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            bodyque: [MobjRef::NONE; 32],
            bodyqueslot: 0,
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
