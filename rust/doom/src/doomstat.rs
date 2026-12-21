#![forbid(unsafe_code)]
use crate::types::*;

pub struct DoomstatState {
    pub gamedescription: &'static str,
    pub modifiedgame: boolean,
    pub gamemode: GameMode_t,
    pub gamemission: GameMission_t,
    pub gameversion: GameVersion_t,
}
impl DoomstatState {
    pub const fn new() -> Self {
        Self {
            gamedescription: "",
            modifiedgame: 0,
            gamemode: indetermined,
            gamemission: doom,
            gameversion: exe_final2,
        }
    }
}
