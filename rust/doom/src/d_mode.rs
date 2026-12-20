use crate::types::*;
use crate::src::game::{GameState};
#[no_mangle]
pub unsafe extern "C" fn D_ValidGameMode(g: &mut GameState, 
    mut mission: GameMission_t,
    mut mode: GameMode_t,
) -> boolean {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while (i as usize)
        < (::core::mem::size_of::<[C2RustUnnamed_37c25b23; 13]>() as usize)
            .wrapping_div(::core::mem::size_of::<C2RustUnnamed_37c25b23>() as usize)
    {
        if g.d_mode.valid_modes[i as usize].mode as ::core::ffi::c_uint == mode as ::core::ffi::c_uint
            && g.d_mode.valid_modes[i as usize].mission as ::core::ffi::c_uint
                == mission as ::core::ffi::c_uint
        {
            return true_0 as boolean;
        }
        i += 1;
    }
    return false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn D_ValidEpisodeMap(g: &mut GameState, 
    mut mission: GameMission_t,
    mut mode: GameMode_t,
    mut episode: ::core::ffi::c_int,
    mut map: ::core::ffi::c_int,
) -> boolean {
    let mut i: ::core::ffi::c_int = 0;
    if mission as ::core::ffi::c_uint == heretic as ::core::ffi::c_int as ::core::ffi::c_uint {
        if mode as ::core::ffi::c_uint == retail as ::core::ffi::c_int as ::core::ffi::c_uint
            && episode == 6 as ::core::ffi::c_int
        {
            return (map >= 1 as ::core::ffi::c_int && map <= 3 as ::core::ffi::c_int)
                as ::core::ffi::c_int as boolean;
        } else if mode as ::core::ffi::c_uint
            == registered as ::core::ffi::c_int as ::core::ffi::c_uint
            && episode == 4 as ::core::ffi::c_int
        {
            return (map == 1 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean;
        }
    }
    i = 0 as ::core::ffi::c_int;
    while (i as usize)
        < (::core::mem::size_of::<[C2RustUnnamed_37c25b23; 13]>() as usize)
            .wrapping_div(::core::mem::size_of::<C2RustUnnamed_37c25b23>() as usize)
    {
        if mission as ::core::ffi::c_uint == g.d_mode.valid_modes[i as usize].mission as ::core::ffi::c_uint
            && mode as ::core::ffi::c_uint == g.d_mode.valid_modes[i as usize].mode as ::core::ffi::c_uint
        {
            return (episode >= 1 as ::core::ffi::c_int
                && episode <= g.d_mode.valid_modes[i as usize].episode
                && map >= 1 as ::core::ffi::c_int
                && map <= g.d_mode.valid_modes[i as usize].map) as ::core::ffi::c_int
                as boolean;
        }
        i += 1;
    }
    return false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn D_GetNumEpisodes(g: &mut GameState, 
    mut mission: GameMission_t,
    mut mode: GameMode_t,
) -> ::core::ffi::c_int {
    let mut episode: ::core::ffi::c_int = 0;
    episode = 1 as ::core::ffi::c_int;
    while D_ValidEpisodeMap(g, mission, mode, episode, 1 as ::core::ffi::c_int) != 0 {
        episode += 1;
    }
    return episode - 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn D_ValidGameVersion(g: &mut GameState, 
    mut mission: GameMission_t,
    mut version: GameVersion_t,
) -> boolean {
    let mut i: ::core::ffi::c_int = 0;
    if mission as ::core::ffi::c_uint == doom2 as ::core::ffi::c_int as ::core::ffi::c_uint
        || mission as ::core::ffi::c_uint == pack_plut as ::core::ffi::c_int as ::core::ffi::c_uint
        || mission as ::core::ffi::c_uint == pack_tnt as ::core::ffi::c_int as ::core::ffi::c_uint
        || mission as ::core::ffi::c_uint == pack_hacx as ::core::ffi::c_int as ::core::ffi::c_uint
        || mission as ::core::ffi::c_uint == pack_chex as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        mission = doom;
    }
    i = 0 as ::core::ffi::c_int;
    while (i as usize)
        < (::core::mem::size_of::<[C2RustUnnamed_e0fa9b9a; 10]>() as usize)
            .wrapping_div(::core::mem::size_of::<C2RustUnnamed_e0fa9b9a>() as usize)
    {
        if g.d_mode.valid_versions[i as usize].mission as ::core::ffi::c_uint
            == mission as ::core::ffi::c_uint
            && g.d_mode.valid_versions[i as usize].version as ::core::ffi::c_uint
                == version as ::core::ffi::c_uint
        {
            return true_0 as boolean;
        }
        i += 1;
    }
    return false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn D_IsEpisodeMap(mut mission: GameMission_t) -> boolean {
    match mission as ::core::ffi::c_uint {
        0 | 6 | 4 => return true_0 as boolean,
        9 | 7 | 1 | 5 | 2 | 3 | 8 | _ => return false_0 as boolean,
    };
}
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
