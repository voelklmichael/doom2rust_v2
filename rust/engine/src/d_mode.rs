//! Game mode/mission/language helpers (C: d_mode.c).
#[allow(unused_imports)]
use crate::prelude::*;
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

pub struct DModeState {
    pub valid_modes: [C2RustUnnamed_37c25b23; 13],
    pub valid_versions: [C2RustUnnamed_e0fa9b9a; 10],
}
impl DModeState {
    pub const fn new() -> Self {
        Self {
            valid_modes: [
                C2RustUnnamed_37c25b23 {
                    mission: pack_chex,
                    mode: shareware,
                    episode: 1,
                    map: 5,
                },
                C2RustUnnamed_37c25b23 {
                    mission: doom,
                    mode: shareware,
                    episode: 1,
                    map: 9,
                },
                C2RustUnnamed_37c25b23 {
                    mission: doom,
                    mode: registered,
                    episode: 3,
                    map: 9,
                },
                C2RustUnnamed_37c25b23 {
                    mission: doom,
                    mode: retail,
                    episode: 4,
                    map: 9,
                },
                C2RustUnnamed_37c25b23 {
                    mission: doom2,
                    mode: commercial,
                    episode: 1,
                    map: 32,
                },
                C2RustUnnamed_37c25b23 {
                    mission: pack_tnt,
                    mode: commercial,
                    episode: 1,
                    map: 32,
                },
                C2RustUnnamed_37c25b23 {
                    mission: pack_plut,
                    mode: commercial,
                    episode: 1,
                    map: 32,
                },
                C2RustUnnamed_37c25b23 {
                    mission: pack_hacx,
                    mode: commercial,
                    episode: 1,
                    map: 32,
                },
                C2RustUnnamed_37c25b23 {
                    mission: heretic,
                    mode: shareware,
                    episode: 1,
                    map: 9,
                },
                C2RustUnnamed_37c25b23 {
                    mission: heretic,
                    mode: registered,
                    episode: 3,
                    map: 9,
                },
                C2RustUnnamed_37c25b23 {
                    mission: heretic,
                    mode: retail,
                    episode: 5,
                    map: 9,
                },
                C2RustUnnamed_37c25b23 {
                    mission: hexen,
                    mode: commercial,
                    episode: 1,
                    map: 60,
                },
                C2RustUnnamed_37c25b23 {
                    mission: strife,
                    mode: commercial,
                    episode: 1,
                    map: 34,
                },
            ],
            valid_versions: [
                C2RustUnnamed_e0fa9b9a {
                    mission: doom,
                    version: exe_doom_1_9,
                },
                C2RustUnnamed_e0fa9b9a {
                    mission: doom,
                    version: exe_hacx,
                },
                C2RustUnnamed_e0fa9b9a {
                    mission: doom,
                    version: exe_ultimate,
                },
                C2RustUnnamed_e0fa9b9a {
                    mission: doom,
                    version: exe_final,
                },
                C2RustUnnamed_e0fa9b9a {
                    mission: doom,
                    version: exe_final2,
                },
                C2RustUnnamed_e0fa9b9a {
                    mission: doom,
                    version: exe_chex,
                },
                C2RustUnnamed_e0fa9b9a {
                    mission: heretic,
                    version: exe_heretic_1_3,
                },
                C2RustUnnamed_e0fa9b9a {
                    mission: hexen,
                    version: exe_hexen_1_1,
                },
                C2RustUnnamed_e0fa9b9a {
                    mission: strife,
                    version: exe_strife_1_2,
                },
                C2RustUnnamed_e0fa9b9a {
                    mission: strife,
                    version: exe_strife_1_31,
                },
            ],
        }
    }
}

impl Default for DModeState {
    fn default() -> Self {
        Self::new()
    }
}
