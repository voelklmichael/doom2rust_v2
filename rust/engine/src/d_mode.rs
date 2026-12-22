//! Game mode/mission/language helpers (C: d_mode.c).
use crate::types::*;
pub fn D_GameMissionString(mission: GameMission_t) -> &'static str {
    match mission {
        doom => "doom",
        doom2 => "doom2",
        pack_tnt => "tnt",
        pack_plut => "plutonia",
        pack_hacx => "hacx",
        pack_chex => "chex",
        heretic => "heretic",
        hexen => "hexen",
        strife => "strife",
        _ => "none",
    }
}
