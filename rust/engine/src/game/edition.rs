//! Which game is played, and which release of it (C: d_iwad.c, doomstat.c, d_main.c).
use crate::config::Config;
use crate::error::DoomError;
use crate::prelude::*;
use doom_sim::edition::Edition;
use doom_wad::{Wad, name_key};

/// What kind of data files the game was started with.
pub struct Release {
    /// The title of the window.
    pub title: &'static str,
    /// There are more WADs than the IWAD.
    pub is_modified: bool,
    /// The IWAD comes from the Doom 3: BFG Edition, which lacks some pictures.
    pub is_bfg: bool,
    /// Doom II without its first level: a demo for stores, which ignores the keys.
    pub is_store_demo: bool,
}

const IWADS: [(&str, GameMission); 10] = [
    ("doom2.wad", GameMission::Doom2),
    ("plutonia.wad", GameMission::PackPlut),
    ("tnt.wad", GameMission::PackTnt),
    ("doom.wad", GameMission::Doom),
    ("doom1.wad", GameMission::Doom),
    ("chex.wad", GameMission::PackChex),
    ("hacx.wad", GameMission::PackHacx),
    ("freedm.wad", GameMission::Doom2),
    ("freedoom2.wad", GameMission::Doom2),
    ("freedoom1.wad", GameMission::Doom),
];

/// Lumps that only the other games made with this engine have.
const OTHER_GAMES: [(&str, &str); 3] = [
    ("IMPXA1", "Heretic"),
    ("ETTNA1", "Hexen"),
    ("AGRDA1", "Strife"),
];

/// Lumps that the shareware game lacks.
const REGISTERED_LUMPS: [&str; 22] = [
    "e2m1", "e2m2", "e2m3", "e2m4", "e2m5", "e2m6", "e2m7", "e2m8", "e2m9", "e3m1", "e3m3", "e3m4",
    "e3m5", "e3m6", "e3m7", "e3m8", "e3m9", "dphoof", "bfgga0", "heada1", "cybra1", "spida1d1",
];

/// The game a known IWAD file name stands for.
fn mission_of_file(path: &str) -> Option<GameMission> {
    let name = path.rsplit('/').next().unwrap_or(path);
    IWADS
        .iter()
        .find(|(iwad, _)| name.eq_ignore_ascii_case(iwad))
        .map(|&(_, mission)| mission)
}

/// The game an IWAD with an unknown name is for, going by the first map in it.
fn mission_of_maps(iwad: &Wad) -> Option<GameMission> {
    iwad.lumps
        .iter()
        .find_map(|lump| match &name_key(&lump.name) {
            b"MAP01\0\0\0" => Some(GameMission::Doom2),
            b"E1M1\0\0\0\0" => Some(GameMission::Doom),
            _ => None,
        })
}

/// The release that is usual for a game.
fn usual_version(mission: GameMission, mode: GameMode) -> GameVersion {
    match (mission, mode) {
        (GameMission::PackChex, _) => GameVersion::Chex,
        (GameMission::PackHacx, _) => GameVersion::Hacx,
        (_, GameMode::Shareware | GameMode::Registered) => GameVersion::Doom1_9,
        (_, GameMode::Retail) => GameVersion::Ultimate,
        (GameMission::Doom2, GameMode::Commercial) => GameVersion::Doom1_9,
        (_, GameMode::Commercial) => GameVersion::Final,
    }
}

impl Release {
    /// Before the IWAD is known.
    pub const fn new() -> Self {
        Self {
            title: "",
            is_modified: false,
            is_bfg: false,
            is_store_demo: false,
        }
    }

    /// Takes in what depends on all WADs.
    pub fn look_at_wads(&mut self, edition: &Edition, wad: &Wad) {
        let has = |lump| wad.has(lump);
        self.is_store_demo = edition.mode == GameMode::Commercial && !has("map01");
        self.title = match (edition.mission.base(), edition.mode) {
            (GameMission::Doom, _) if has("FREEDOOM") => "Freedoom: Phase 1",
            (GameMission::Doom, GameMode::Retail) => "The Ultimate DOOM",
            (GameMission::Doom, GameMode::Registered) => "DOOM Registered",
            (GameMission::Doom, _) => "DOOM Shareware",
            _ if has("FREEDOOM") && has("FREEDM") => "FreeDM",
            _ if has("FREEDOOM") => "Freedoom: Phase 2",
            (GameMission::PackPlut, _) => "DOOM 2: Plutonia Experiment",
            (GameMission::PackTnt, _) => "DOOM 2: TNT - Evilution",
            _ => "DOOM 2: Hell on Earth",
        };
    }

    /// Checks that this IWAD may be used with other WADs.
    pub fn check_modified(&self, mode: GameMode, wad: &Wad) -> Result<(), DoomError> {
        let is_missing = |lump: &&str| !wad.has(lump);
        match mode {
            _ if !self.is_modified => Ok(()),
            GameMode::Shareware => Err(DoomError::SharewareWithFiles),
            GameMode::Registered if REGISTERED_LUMPS.iter().any(is_missing) => {
                Err(DoomError::NotRegistered)
            }
            _ => Ok(()),
        }
    }
}

/// Works out the edition from the IWAD, as long as no other WAD is added to it, and from what the
/// configuration asks for.
pub fn identify_edition(iwad: &Wad, config: &Config) -> Result<Edition, DoomError> {
    let has = |lump| iwad.has(lump);
    if let Some((_, game)) = OTHER_GAMES.into_iter().find(|&(lump, _)| has(lump)) {
        return Err(DoomError::OtherGame(game));
    }
    let mut mission = mission_of_file(&config.iwad.name)
        .or_else(|| mission_of_maps(iwad))
        .ok_or(DoomError::UnknownIwad)?;
    let mut mode = if mission.base() != GameMission::Doom {
        mission = config.pack.unwrap_or(mission);
        GameMode::Commercial
    } else if has("E4M1") {
        GameMode::Retail
    } else if has("E3M1") {
        GameMode::Registered
    } else {
        GameMode::Shareware
    };
    let version = config
        .version
        .unwrap_or_else(|| usual_version(mission, mode));
    // Older releases do not know the fourth episode and the mission packs.
    if version < GameVersion::Ultimate && mode == GameMode::Retail {
        mode = GameMode::Registered;
    }
    if version < GameVersion::Final
        && matches!(mission, GameMission::PackTnt | GameMission::PackPlut)
    {
        mission = GameMission::Doom2;
    }
    Ok(Edition {
        mission,
        mode,
        version,
    })
}

/// The name of the program whose behavior is followed.
pub fn program_name(version: GameVersion) -> &'static str {
    match version {
        GameVersion::Doom1_666 => "Doom 1.666",
        GameVersion::Doom1_7 => "Doom 1.7/1.7a",
        GameVersion::Doom1_8 => "Doom 1.8",
        GameVersion::Doom1_9 => "Doom 1.9",
        GameVersion::Hacx => "Hacx",
        GameVersion::Ultimate => "Ultimate Doom",
        GameVersion::Final => "Final Doom",
        GameVersion::Final2 => "Final Doom (alt)",
        GameVersion::Chex => "Chex Quest",
    }
}
