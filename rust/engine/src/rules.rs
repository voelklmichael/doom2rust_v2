//! What kind of game is being played: map, skill and multiplayer settings.
use crate::types::*;

pub struct GameRules {
    pub gameskill: Skill,
    pub respawnmonsters: bool,
    pub gameepisode: usize,
    pub gamemap: usize,
    pub netgame: bool,
    pub deathmatch: Byte,
    pub timelimit: i32,
    pub consoleplayer: usize,
}
impl GameRules {
    pub const fn new() -> Self {
        Self {
            gameskill: Skill::Baby,
            respawnmonsters: false,
            gameepisode: 0,
            gamemap: 0,
            netgame: false,
            deathmatch: 0,
            timelimit: 0,
            consoleplayer: 0,
        }
    }
}
