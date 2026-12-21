//! IWAD discovery and game mission/mode detection (C: d_iwad.c).
#[allow(unused_imports)]
use crate::prelude::*;
use crate::types::*;

struct IwadInfo {
    name: &'static str,
    mission: GameMission_t,
    mode: GameMode_t,
    description: &'static str,
}
static IWADS: [IwadInfo; 14] = [
    IwadInfo {
        name: "doom2.wad",
        mission: doom2,
        mode: commercial,
        description: "Doom II",
    },
    IwadInfo {
        name: "plutonia.wad",
        mission: pack_plut,
        mode: commercial,
        description: "Final Doom: Plutonia Experiment",
    },
    IwadInfo {
        name: "tnt.wad",
        mission: pack_tnt,
        mode: commercial,
        description: "Final Doom: TNT: Evilution",
    },
    IwadInfo {
        name: "doom.wad",
        mission: doom,
        mode: retail,
        description: "Doom",
    },
    IwadInfo {
        name: "doom1.wad",
        mission: doom,
        mode: shareware,
        description: "Doom Shareware",
    },
    IwadInfo {
        name: "chex.wad",
        mission: pack_chex,
        mode: shareware,
        description: "Chex Quest",
    },
    IwadInfo {
        name: "hacx.wad",
        mission: pack_hacx,
        mode: commercial,
        description: "Hacx",
    },
    IwadInfo {
        name: "freedm.wad",
        mission: doom2,
        mode: commercial,
        description: "FreeDM",
    },
    IwadInfo {
        name: "freedoom2.wad",
        mission: doom2,
        mode: commercial,
        description: "Freedoom: Phase 2",
    },
    IwadInfo {
        name: "freedoom1.wad",
        mission: doom,
        mode: retail,
        description: "Freedoom: Phase 1",
    },
    IwadInfo {
        name: "heretic.wad",
        mission: heretic,
        mode: retail,
        description: "Heretic",
    },
    IwadInfo {
        name: "heretic1.wad",
        mission: heretic,
        mode: shareware,
        description: "Heretic Shareware",
    },
    IwadInfo {
        name: "hexen.wad",
        mission: hexen,
        mode: commercial,
        description: "Hexen",
    },
    IwadInfo {
        name: "strife1.wad",
        mission: strife,
        mode: commercial,
        description: "Strife",
    },
];
/// The mission a known IWAD file name stands for (`none` if the name is not recognised).
pub fn D_IdentifyIWADByName(name: &str) -> GameMission_t {
    let name = name.rsplit('/').next().unwrap_or(name);
    let mask = 1 << doom as i32
        | 1 << doom2 as i32
        | 1 << pack_tnt as i32
        | 1 << pack_plut as i32
        | 1 << pack_chex as i32
        | 1 << pack_hacx as i32;
    for w in IWADS.iter() {
        if 1 << w.mission as i32 & mask != 0 && name.eq_ignore_ascii_case(w.name) {
            return w.mission;
        }
    }
    none
}
pub fn D_SuggestGameName(mission: GameMission_t, mode: GameMode_t) -> &'static str {
    IWADS
        .iter()
        .find(|w| w.mission == mission && (mode == indetermined || w.mode == mode))
        .map_or("Unknown game?", |w| w.description)
}

pub struct DIwadState {}
impl DIwadState {
    pub const fn new() -> Self {
        Self {}
    }
}

impl Default for DIwadState {
    fn default() -> Self {
        Self::new()
    }
}
