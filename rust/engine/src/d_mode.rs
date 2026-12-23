//! Game mode/mission/language helpers (C: d_mode.c).
use crate::types::*;
pub fn game_mission_string(mission: GameMission) -> &'static str {
    match mission {
        GameMission::Doom => "doom",
        GameMission::Doom2 => "doom2",
        GameMission::PackTnt => "tnt",
        GameMission::PackPlut => "plutonia",
        GameMission::PackHacx => "hacx",
        GameMission::PackChex => "chex",
        GameMission::Heretic => "heretic",
        GameMission::Hexen => "hexen",
        GameMission::Strife => "strife",
        _ => "none",
    }
}
