//! What can go wrong with the game's data files.
use crate::prelude::String;
use core::fmt;
use doom_sim::error::MapError;
use doom_wad::WadError;

pub enum DoomError {
    Wad(WadError),
    Map(MapError),
    /// None of the maps of Doom or Doom II are in the IWAD.
    UnknownIwad,
    /// The IWAD is one of another game with this engine.
    OtherGame(&'static str),
    /// Files may only be added to the full game.
    SharewareWithFiles,
    /// The IWAD lacks something that the registered game has.
    NotRegistered,
    /// A texture definition starts after the end of its lump.
    BadTextureDirectory,
    /// A texture uses a patch that does not exist.
    MissingPatch(String),
    TextureTooLarge(String),
    /// The name of a sprite lump does not say which frame it shows.
    BadSpriteLump(usize),
    BadSprite {
        sprite: &'static str,
        frame: char,
        problem: &'static str,
    },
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
    /// The last picture of an animation comes before the first.
    BadAnimation {
        first: &'static str,
        last: &'static str,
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

impl fmt::Display for DoomError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Wad(error) => error.fmt(f),
            Self::Map(error) => error.fmt(f),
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
            Self::BadTextureDirectory => write!(f, "R_InitTextures: bad texture directory"),
            Self::MissingPatch(texture) => {
                write!(f, "R_InitTextures: Missing patch in texture {texture}")
            }
            Self::TextureTooLarge(texture) => {
                write!(f, "R_GenerateLookup: texture {texture} is >64k")
            }
            Self::BadSpriteLump(lump) => {
                write!(
                    f,
                    "R_InstallSpriteLump: Bad frame characters in lump {lump}"
                )
            }
            Self::BadSprite {
                sprite,
                frame,
                problem,
            } => write!(f, "R_InitSprites: Sprite {sprite} frame {frame} {problem}"),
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
            Self::BadAnimation { first, last } => {
                write!(f, "P_InitPicAnims: bad cycle from {first} to {last}")
            }
        }
    }
}
