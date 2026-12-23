//! IWAD discovery and game mission/mode detection (C: d_iwad.c).
use crate::types::*;

struct IwadInfo {
    name: &'static str,
    mission: GameMission,
    mode: GameMode,
    description: &'static str,
}
static IWADS: [IwadInfo; 14] = [
    IwadInfo {
        name: "doom2.wad",
        mission: Doom2,
        mode: Commercial,
        description: "Doom II",
    },
    IwadInfo {
        name: "plutonia.wad",
        mission: PackPlut,
        mode: Commercial,
        description: "Final Doom: Plutonia Experiment",
    },
    IwadInfo {
        name: "tnt.wad",
        mission: PackTnt,
        mode: Commercial,
        description: "Final Doom: TNT: Evilution",
    },
    IwadInfo {
        name: "doom.wad",
        mission: Doom,
        mode: Retail,
        description: "Doom",
    },
    IwadInfo {
        name: "doom1.wad",
        mission: Doom,
        mode: Shareware,
        description: "Doom Shareware",
    },
    IwadInfo {
        name: "chex.wad",
        mission: PackChex,
        mode: Shareware,
        description: "Chex Quest",
    },
    IwadInfo {
        name: "hacx.wad",
        mission: PackHacx,
        mode: Commercial,
        description: "Hacx",
    },
    IwadInfo {
        name: "freedm.wad",
        mission: Doom2,
        mode: Commercial,
        description: "FreeDM",
    },
    IwadInfo {
        name: "freedoom2.wad",
        mission: Doom2,
        mode: Commercial,
        description: "Freedoom: Phase 2",
    },
    IwadInfo {
        name: "freedoom1.wad",
        mission: Doom,
        mode: Retail,
        description: "Freedoom: Phase 1",
    },
    IwadInfo {
        name: "heretic.wad",
        mission: Heretic,
        mode: Retail,
        description: "Heretic",
    },
    IwadInfo {
        name: "heretic1.wad",
        mission: Heretic,
        mode: Shareware,
        description: "Heretic Shareware",
    },
    IwadInfo {
        name: "hexen.wad",
        mission: Hexen,
        mode: Commercial,
        description: "Hexen",
    },
    IwadInfo {
        name: "strife1.wad",
        mission: Strife,
        mode: Commercial,
        description: "Strife",
    },
];
/// The mission a known IWAD file name stands for (`none` if the name is not recognised).
pub fn identify_iwad_by_name(name: &str) -> GameMission {
    let name = name.rsplit('/').next().unwrap_or(name);
    let mask = 1 << Doom as i32
        | 1 << Doom2 as i32
        | 1 << PackTnt as i32
        | 1 << PackPlut as i32
        | 1 << PackChex as i32
        | 1 << PackHacx as i32;
    for w in IWADS.iter() {
        if 1 << w.mission as i32 & mask != 0 && name.eq_ignore_ascii_case(w.name) {
            return w.mission;
        }
    }
    None_
}
pub fn suggest_game_name(mission: GameMission, mode: GameMode) -> &'static str {
    IWADS
        .iter()
        .find(|w| w.mission == mission && (mode == Indetermined || w.mode == mode))
        .map_or("Unknown game?", |w| w.description)
}
