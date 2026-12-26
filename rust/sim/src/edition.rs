//! Which game is played, and which release of it: some rules depend on it.

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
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

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum GameMode {
    Shareware,
    Registered,
    Commercial,
    Retail,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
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
    pub mission: GameMission,
    pub mode: GameMode,
    /// The release of the program whose behavior is followed.
    pub version: GameVersion,
}

impl Edition {
    /// Before the IWAD is known.
    pub const fn new() -> Self {
        Self {
            mission: GameMission::Doom,
            mode: GameMode::Shareware,
            version: GameVersion::Doom1_9,
        }
    }
}
