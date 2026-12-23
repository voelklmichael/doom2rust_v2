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
        mission: GameMission::Doom2,
        mode: GameMode::Commercial,
        description: "Doom II",
    },
    IwadInfo {
        name: "plutonia.wad",
        mission: GameMission::PackPlut,
        mode: GameMode::Commercial,
        description: "Final Doom: Plutonia Experiment",
    },
    IwadInfo {
        name: "tnt.wad",
        mission: GameMission::PackTnt,
        mode: GameMode::Commercial,
        description: "Final Doom: TNT: Evilution",
    },
    IwadInfo {
        name: "doom.wad",
        mission: GameMission::Doom,
        mode: GameMode::Retail,
        description: "Doom",
    },
    IwadInfo {
        name: "doom1.wad",
        mission: GameMission::Doom,
        mode: GameMode::Shareware,
        description: "Doom Shareware",
    },
    IwadInfo {
        name: "chex.wad",
        mission: GameMission::PackChex,
        mode: GameMode::Shareware,
        description: "Chex Quest",
    },
    IwadInfo {
        name: "hacx.wad",
        mission: GameMission::PackHacx,
        mode: GameMode::Commercial,
        description: "Hacx",
    },
    IwadInfo {
        name: "freedm.wad",
        mission: GameMission::Doom2,
        mode: GameMode::Commercial,
        description: "FreeDM",
    },
    IwadInfo {
        name: "freedoom2.wad",
        mission: GameMission::Doom2,
        mode: GameMode::Commercial,
        description: "Freedoom: Phase 2",
    },
    IwadInfo {
        name: "freedoom1.wad",
        mission: GameMission::Doom,
        mode: GameMode::Retail,
        description: "Freedoom: Phase 1",
    },
    IwadInfo {
        name: "heretic.wad",
        mission: GameMission::Heretic,
        mode: GameMode::Retail,
        description: "Heretic",
    },
    IwadInfo {
        name: "heretic1.wad",
        mission: GameMission::Heretic,
        mode: GameMode::Shareware,
        description: "Heretic Shareware",
    },
    IwadInfo {
        name: "hexen.wad",
        mission: GameMission::Hexen,
        mode: GameMode::Commercial,
        description: "Hexen",
    },
    IwadInfo {
        name: "strife1.wad",
        mission: GameMission::Strife,
        mode: GameMode::Commercial,
        description: "Strife",
    },
];
/// The mission a known IWAD file name stands for (`none` if the name is not recognised).
pub fn identify_iwad_by_name(name: &str) -> GameMission {
    let name = name.rsplit('/').next().unwrap_or(name);
    let mask = 1 << GameMission::Doom as i32
        | 1 << GameMission::Doom2 as i32
        | 1 << GameMission::PackTnt as i32
        | 1 << GameMission::PackPlut as i32
        | 1 << GameMission::PackChex as i32
        | 1 << GameMission::PackHacx as i32;
    for w in IWADS.iter() {
        if 1 << w.mission as i32 & mask != 0 && name.eq_ignore_ascii_case(w.name) {
            return w.mission;
        }
    }
    GameMission::None_
}
pub fn suggest_game_name(mission: GameMission, mode: GameMode) -> &'static str {
    IWADS
        .iter()
        .find(|w| w.mission == mission && (mode == GameMode::Indetermined || w.mode == mode))
        .map_or("Unknown game?", |w| w.description)
}
