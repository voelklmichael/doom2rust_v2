//! Global game state variables (game mode, skill, flags) (C: doomstat.c).
use crate::types::*;

pub struct DoomstatState {
    pub gamedescription: &'static str,
    pub modifiedgame: bool,
    pub gamemode: GameMode,
    pub gamemission: GameMission,
    pub gameversion: GameVersion,
}
impl DoomstatState {
    pub const fn new() -> Self {
        Self {
            gamedescription: "",
            modifiedgame: false,
            gamemode: indetermined,
            gamemission: doom,
            gameversion: exe_final2,
        }
    }
}
