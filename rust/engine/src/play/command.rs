//! What a player does in one tic (C: d_ticcmd.h, d_event.h).
use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct TicCommand {
    pub forward_move: i8,
    pub side_move: i8,
    pub angle_turn: i16,
    pub chat_char: u8,
    pub buttons: u8,
    pub consistency: u8,
}

impl TicCommand {
    pub const fn zeroed() -> Self {
        Self {
            forward_move: 0,
            side_move: 0,
            angle_turn: 0,
            chat_char: 0,
            buttons: 0,
            consistency: 0,
        }
    }
}

pub const BT_WEAPON_SHIFT: u8 = 3;
pub const BT_CHANGE: u8 = 4;
pub const BT_SPECIAL: u8 = 128;
pub const BT_USE: u8 = 2;
pub const BT_ATTACK: u8 = 1;
