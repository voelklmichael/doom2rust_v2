//! Game mode/mission/language helpers (C: d_mode.c).
use crate::types::*;
pub fn game_mission_string(mission: GameMission) -> &'static str {
    match mission {
        Doom => "doom",
        Doom2 => "doom2",
        PackTnt => "tnt",
        PackPlut => "plutonia",
        PackHacx => "hacx",
        PackChex => "chex",
        Heretic => "heretic",
        Hexen => "hexen",
        Strife => "strife",
        _ => "none",
    }
}
