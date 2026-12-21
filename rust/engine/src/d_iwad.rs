//! IWAD discovery and game mission/mode detection (C: d_iwad.c).
use crate::game::GameState;
use crate::i_system::I_Error;
use crate::m_argv::M_CheckParmWithArgs;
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
/// Directories searched for IWADs.
const IWAD_DIRS: [&str; 1] = ["."];

fn file_exists(g: &mut GameState, p: &str) -> bool {
    g.host.file_exists(p)
}
/// Does `path` end in `/filename` (case-insensitively)?
fn dir_is_file(path: &str, filename: &str) -> bool {
    let (p, f) = (path.as_bytes(), filename.as_bytes());
    p.len() > f.len()
        && p[p.len() - f.len() - 1] == b'/'
        && p[p.len() - f.len()..].eq_ignore_ascii_case(f)
}
fn check_directory_has_iwad(g: &mut GameState, dir: &str, iwadname: &str) -> Option<String> {
    if dir_is_file(dir, iwadname) && file_exists(g, dir) {
        return Some(dir.to_string());
    }
    let filename = if dir == "." {
        iwadname.to_string()
    } else {
        ::alloc::format!("{}/{}", dir, iwadname)
    };
    host_println!(g, "Trying IWAD file:{}", filename);
    if file_exists(g, &filename) {
        Some(filename)
    } else {
        None
    }
}
fn search_directory_for_iwad(
    g: &mut GameState,
    dir: &str,
    mask: i32,
    mission: &mut GameMission_t,
) -> Option<String> {
    for w in IWADS.iter() {
        if 1 << w.mission as i32 & mask != 0 {
            if let Some(f) = check_directory_has_iwad(g, dir, w.name) {
                *mission = w.mission;
                return Some(f);
            }
        }
    }
    None
}
fn identify_iwad_by_name(name: &str, mask: i32) -> GameMission_t {
    let name = name.rsplit('/').next().unwrap_or(name);
    for w in IWADS.iter() {
        if 1 << w.mission as i32 & mask != 0 && name.eq_ignore_ascii_case(w.name) {
            return w.mission;
        }
    }
    none
}
fn find_wad_by_name(g: &mut GameState, name: &str) -> Option<String> {
    if file_exists(g, name) {
        return Some(name.to_string());
    }
    for dir in IWAD_DIRS {
        if dir_is_file(dir, name) && file_exists(g, dir) {
            return Some(dir.to_string());
        }
        let path = ::alloc::format!("{}/{}", dir, name);
        if file_exists(g, &path) {
            return Some(path);
        }
    }
    None
}
/// Find a WAD by name (as given, or in the IWAD directories); falls back to `filename`.
pub fn D_TryFindWADByName(g: &mut GameState, filename: &str) -> String {
    find_wad_by_name(g, filename).unwrap_or_else(|| filename.to_string())
}
/// Locate the IWAD (via `-iwad` or by probing known names); sets `*mission`.
pub fn D_FindIWAD(g: &mut GameState, mask: i32, mission: &mut GameMission_t) -> Option<String> {
    let iwadparm = M_CheckParmWithArgs(g, "-iwad", 1);
    if iwadparm != 0 {
        let iwadfile = g.m_argv.args[(iwadparm + 1) as usize].clone();
        let result = match find_wad_by_name(g, &iwadfile) {
            Some(r) => r,
            None => I_Error(g, &::alloc::format!("IWAD file '{}' not found!", iwadfile)),
        };
        *mission = identify_iwad_by_name(&result, mask);
        Some(result)
    } else {
        host_println!(g, "-iwad not specified, trying a few iwad names");
        for dir in IWAD_DIRS {
            if let Some(r) = search_directory_for_iwad(g, dir, mask, mission) {
                return Some(r);
            }
        }
        None
    }
}
pub fn D_SaveGameIWADName(gamemission: GameMission_t) -> &'static str {
    IWADS
        .iter()
        .find(|w| w.mission == gamemission)
        .map_or("unknown.wad", |w| w.name)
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
