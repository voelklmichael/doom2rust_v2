use crate::types::*;
use crate::src::game::{GameState};
#[no_mangle]
pub unsafe extern "C" fn D_GameMissionString(
    mut mission: GameMission_t,
) -> *mut ::core::ffi::c_char {
    match mission as ::core::ffi::c_uint {
        0 => {
            return b"doom\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        1 => {
            return b"doom2\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        2 => {
            return b"tnt\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
        3 => {
            return b"plutonia\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        5 => {
            return b"hacx\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        4 => {
            return b"chex\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        6 => {
            return b"heretic\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        7 => {
            return b"hexen\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        8 => {
            return b"strife\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        9 | _ => {
            return b"none\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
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
