//! The players, who is in the game, and the level's totals.
use crate::prelude::VecDeque;
use crate::prelude::{MobjRef, Player};

pub struct RosterState {
    pub in_game: [bool; 4],
    pub players: [Player; 4],
    pub total_kills: i32,
    pub total_items: i32,
    pub total_secrets: i32,
    /// The bodies left by players who were reborn, oldest first.
    pub bodies: VecDeque<MobjRef>,
}
impl RosterState {
    pub const fn new() -> Self {
        Self {
            in_game: [false; 4],
            players: [const { Player::zeroed() }; 4],
            total_kills: 0,
            total_items: 0,
            total_secrets: 0,
            bodies: VecDeque::new(),
        }
    }
}

crate::index_ref!(PlayerRef, Player, RosterState, players);
