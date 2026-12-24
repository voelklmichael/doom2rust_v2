//! Which game is played, and which release of it (C: d_iwad.c, doomstat.c, d_main.c).
use crate::config::Config;
use crate::error::DoomError;
use crate::wad::{Wad, name_key};

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum GameMission {
    Doom,
    Doom2,
    PackTnt,
    PackPlut,
    PackChex,
    PackHacx,
}

impl GameMission {
    /// Chex Quest plays as Doom, Hacx as Doom II.
    pub fn base(self) -> Self {
        match self {
            Self::PackChex => Self::Doom,
            Self::PackHacx => Self::Doom2,
            other => other,
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum GameMode {
    Shareware,
    Registered,
    Commercial,
    Retail,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum GameVersion {
    Doom1_666,
    Doom1_7,
    Doom1_8,
    Doom1_9,
    Hacx,
    Ultimate,
    Final,
    Final2,
    Chex,
}

pub struct Edition {
    /// The title of the window.
    pub title: &'static str,
    pub mission: GameMission,
    pub mode: GameMode,
    /// The release of the program whose behavior is followed.
    pub version: GameVersion,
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

impl Edition {
    /// Before the IWAD is known.
    pub const fn new() -> Self {
        Self {
            title: "",
            mission: GameMission::Doom,
            mode: GameMode::Shareware,
            version: GameVersion::Doom1_9,
            is_modified: false,
            is_bfg: false,
            is_store_demo: false,
        }
    }

    /// Works out the edition from the IWAD, as long as no other WAD is added to it, and from what the
    /// configuration asks for.
    pub fn identify(iwad: &Wad, config: &Config) -> Result<Self, DoomError> {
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
        Ok(Self {
            title: "",
            mission,
            mode,
            version,
            is_modified: !config.pwads.is_empty(),
            is_bfg: has("dmenupic"),
            is_store_demo: false,
        })
    }

    /// Takes in what depends on all WADs.
    pub fn look_at_wads(&mut self, wad: &Wad) {
        let has = |lump| wad.has(lump);
        self.is_store_demo = self.mode == GameMode::Commercial && !has("map01");
        self.title = match (self.mission.base(), self.mode) {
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
    pub fn check_modified(&self, wad: &Wad) -> Result<(), DoomError> {
        let is_missing = |lump: &&str| !wad.has(lump);
        match self.mode {
            _ if !self.is_modified => Ok(()),
            GameMode::Shareware => Err(DoomError::SharewareWithFiles),
            GameMode::Registered if REGISTERED_LUMPS.iter().any(is_missing) => {
                Err(DoomError::NotRegistered)
            }
            _ => Ok(()),
        }
    }

    /// The name of the program whose behavior is followed.
    pub fn program(&self) -> &'static str {
        match self.version {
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
}
