#![forbid(unsafe_code)]
use crate::types::*;
use crate::src::game::{GameState};
pub fn D_GameMissionString(mission: GameMission_t) -> &'static str {
    match mission as ::core::ffi::c_uint {
        0 => {
            return "doom";
        }
        1 => {
            return "doom2";
        }
        2 => {
            return "tnt";
        }
        3 => {
            return "plutonia";
        }
        5 => {
            return "hacx";
        }
        4 => {
            return "chex";
        }
        6 => {
            return "heretic";
        }
        7 => {
            return "hexen";
        }
        8 => {
            return "strife";
        }
        9 | _ => {
            return "none";
        }
    };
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
        episode: 1 as ::core::ffi::c_int,
        map: 5 as ::core::ffi::c_int,
    },
    C2RustUnnamed_37c25b23 {
        mission: doom,
        mode: shareware,
        episode: 1 as ::core::ffi::c_int,
        map: 9 as ::core::ffi::c_int,
    },
    C2RustUnnamed_37c25b23 {
        mission: doom,
        mode: registered,
        episode: 3 as ::core::ffi::c_int,
        map: 9 as ::core::ffi::c_int,
    },
    C2RustUnnamed_37c25b23 {
        mission: doom,
        mode: retail,
        episode: 4 as ::core::ffi::c_int,
        map: 9 as ::core::ffi::c_int,
    },
    C2RustUnnamed_37c25b23 {
        mission: doom2,
        mode: commercial,
        episode: 1 as ::core::ffi::c_int,
        map: 32 as ::core::ffi::c_int,
    },
    C2RustUnnamed_37c25b23 {
        mission: pack_tnt,
        mode: commercial,
        episode: 1 as ::core::ffi::c_int,
        map: 32 as ::core::ffi::c_int,
    },
    C2RustUnnamed_37c25b23 {
        mission: pack_plut,
        mode: commercial,
        episode: 1 as ::core::ffi::c_int,
        map: 32 as ::core::ffi::c_int,
    },
    C2RustUnnamed_37c25b23 {
        mission: pack_hacx,
        mode: commercial,
        episode: 1 as ::core::ffi::c_int,
        map: 32 as ::core::ffi::c_int,
    },
    C2RustUnnamed_37c25b23 {
        mission: heretic,
        mode: shareware,
        episode: 1 as ::core::ffi::c_int,
        map: 9 as ::core::ffi::c_int,
    },
    C2RustUnnamed_37c25b23 {
        mission: heretic,
        mode: registered,
        episode: 3 as ::core::ffi::c_int,
        map: 9 as ::core::ffi::c_int,
    },
    C2RustUnnamed_37c25b23 {
        mission: heretic,
        mode: retail,
        episode: 5 as ::core::ffi::c_int,
        map: 9 as ::core::ffi::c_int,
    },
    C2RustUnnamed_37c25b23 {
        mission: hexen,
        mode: commercial,
        episode: 1 as ::core::ffi::c_int,
        map: 60 as ::core::ffi::c_int,
    },
    C2RustUnnamed_37c25b23 {
        mission: strife,
        mode: commercial,
        episode: 1 as ::core::ffi::c_int,
        map: 34 as ::core::ffi::c_int,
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
