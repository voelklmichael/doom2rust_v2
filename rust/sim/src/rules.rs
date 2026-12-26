//! What kind of game is being played: map, skill and multiplayer settings.
use serde::{Deserialize, Serialize};

/// Tics per second.
pub const TICRATE: i32 = 35;

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum Skill {
    Baby,
    Easy,
    Medium,
    Hard,
    Nightmare,
}

impl Skill {
    pub const ALL: [Skill; 5] = [
        Skill::Baby,
        Skill::Easy,
        Skill::Medium,
        Skill::Hard,
        Skill::Nightmare,
    ];
}

pub struct GameRules {
    pub skill: Skill,
    pub respawn_monsters: bool,
    /// Demons, some missiles and the decision to attack are faster (nightmare, or `-fast`).
    pub fast_monsters: bool,
    /// `-fast` and `-respawn`: as in nightmare, whatever the skill.
    pub fast_option: bool,
    pub respawn_option: bool,
    pub no_monsters: bool,
    pub episode: usize,
    pub map: usize,
    pub netgame: bool,
    pub deathmatch: u8,
    pub time_limit: i32,
    pub console_player: usize,
}
impl GameRules {
    pub const fn new() -> Self {
        Self {
            skill: Skill::Baby,
            respawn_monsters: false,
            fast_monsters: false,
            fast_option: false,
            respawn_option: false,
            no_monsters: false,
            episode: 0,
            map: 0,
            netgame: false,
            deathmatch: 0,
            time_limit: 0,
            console_player: 0,
        }
    }
}
