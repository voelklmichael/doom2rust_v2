//! The players, who is in the game, and the level's totals.
use crate::types::{player_s, player_t, MobjRef};

pub struct RosterState {
    pub playeringame: [bool; 4],
    pub players: [player_t; 4],
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub bodyque: [MobjRef; 32],
    pub bodyqueslot: i32,
}
impl RosterState {
    pub const fn new() -> Self {
        Self {
            playeringame: [false; 4],
            players: [player_s::zeroed(); 4],
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            bodyque: [MobjRef::NONE; 32],
            bodyqueslot: 0,
        }
    }
}
