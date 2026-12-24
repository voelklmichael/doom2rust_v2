//! The players, who is in the game, and the level's totals.
use crate::prelude::VecDeque;
use crate::types::{MobjRef, Player};

pub struct RosterState {
    pub playeringame: [bool; 4],
    pub players: [Player; 4],
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    /// The bodies left by players who were reborn, oldest first.
    pub bodyque: VecDeque<MobjRef>,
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
        }
    }
}

crate::index_ref!(PlayerRef, Player, RosterState, players);
