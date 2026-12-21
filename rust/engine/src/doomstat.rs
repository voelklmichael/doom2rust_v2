//! Global game state variables (game mode, skill, flags) (C: doomstat.c).
#[allow(unused_imports)]
use crate::prelude::*;
use crate::types::*;

pub struct DoomstatState {
    pub gamedescription: &'static str,
    pub modifiedgame: bool,
    pub gamemode: GameMode_t,
    pub gamemission: GameMission_t,
    pub gameversion: GameVersion_t,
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

impl Default for DoomstatState {
    fn default() -> Self {
        Self::new()
    }
}
