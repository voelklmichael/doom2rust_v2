//! What kind of game is being played: map, skill and multiplayer settings.
use crate::types::*;

pub struct GameRules {
    pub gameskill: Skill,
    pub respawnmonsters: bool,
    /// Demons, some missiles and the decision to attack are faster (nightmare, or `-fast`).
    pub fast_monsters: bool,
    /// `-fast` and `-respawn`: as in nightmare, whatever the skill.
    pub fast_option: bool,
    pub respawn_option: bool,
    pub no_monsters: bool,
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
            fast_monsters: false,
            fast_option: false,
            respawn_option: false,
            no_monsters: false,
            gameepisode: 0,
            gamemap: 0,
            netgame: false,
            deathmatch: 0,
            timelimit: 0,
            consoleplayer: 0,
        }
    }
}
