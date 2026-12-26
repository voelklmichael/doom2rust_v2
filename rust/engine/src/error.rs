//! What can go wrong with the game's data files.
use crate::prelude::String;
use core::fmt;
use doom_pictures::error::PictureError;
use doom_sim::error::MapError;
use doom_wad::WadError;

pub enum DoomError {
    Wad(WadError),
    Map(MapError),
    Picture(PictureError),
    /// None of the maps of Doom or Doom II are in the IWAD.
    UnknownIwad,
    /// The IWAD is one of another game with this engine.
    OtherGame(&'static str),
    /// Files may only be added to the full game.
    SharewareWithFiles,
    /// The IWAD lacks something that the registered game has.
    NotRegistered,
    /// The savegame cannot be decoded.
    BadSavegame(postcard::Error),
    /// The demo starts with something that cannot be played.
    BadDemo(String),
    /// The savegame could not be written; `recovery` is another place that was tried.
    SavegameNotWritten {
        file: String,
        recovery: String,
        recovered: bool,
    },
}

impl From<WadError> for DoomError {
    fn from(error: WadError) -> Self {
        Self::Wad(error)
    }
}

impl From<MapError> for DoomError {
    fn from(error: MapError) -> Self {
        Self::Map(error)
    }
}

impl From<PictureError> for DoomError {
    fn from(error: PictureError) -> Self {
        Self::Picture(error)
    }
}

impl fmt::Display for DoomError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Wad(error) => error.fmt(f),
            Self::Map(error) => error.fmt(f),
            Self::Picture(error) => error.fmt(f),
            Self::UnknownIwad => write!(f, "Unknown or invalid IWAD file."),
            Self::OtherGame(game) => write!(
                f,
                "\nYou are trying to use a {game} IWAD file with the doomgenericdoom binary.\n\
                 This isn't going to work.\n\
                 You probably want to use the doomgeneric{} binary.",
                game.to_ascii_lowercase()
            ),
            Self::SharewareWithFiles => {
                write!(
                    f,
                    "\nYou cannot -file with the shareware version. Register!"
                )
            }
            Self::NotRegistered => write!(f, "\nThis is not the registered version."),
            Self::BadSavegame(e) => write!(f, "Bad savegame: {e}"),
            Self::BadDemo(lump) => write!(f, "Bad demo {lump}"),
            Self::SavegameNotWritten {
                file,
                recovery,
                recovered: false,
            } => write!(
                f,
                "Failed to open either '{file}' or '{recovery}' to write savegame."
            ),
            Self::SavegameNotWritten { file, recovery, .. } => write!(
                f,
                "Failed to open savegame file '{file}' for writing.\n\
                 But your game has been saved to '{recovery}' for recovery."
            ),
        }
    }
}
