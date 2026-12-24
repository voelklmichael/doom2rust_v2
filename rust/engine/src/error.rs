//! What can go wrong with the game's data files.
use crate::prelude::String;
use core::fmt;

pub enum DoomError {
    NotAWad(String),
    /// None of the maps of Doom or Doom II are in the IWAD.
    UnknownIwad,
    /// The IWAD is one of another game with this engine.
    OtherGame(&'static str),
    /// Files may only be added to the full game.
    SharewareWithFiles,
    /// The IWAD lacks something that the registered game has.
    NotRegistered,
    MissingLump(String),
    /// The WAD file ends before the lump does.
    TruncatedLump {
        lump: usize,
        size: i32,
        read: usize,
    },
    MissingFlat(String),
    MissingTexture(String),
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
    /// The savegame does not fit the map it says it is from.
    SavegameOfOtherMap,
    /// There are no demos of Doom 1.2.
    NoDemoVersion,
    /// The demo starts with something that cannot be played.
    BadDemo(String),
    /// The savegame could not be written; `recovery` is another place that was tried.
    SavegameNotWritten {
        file: String,
        recovery: String,
        recovered: bool,
    },
    /// Something in a map refers to an element that the map does not have.
    BadMapReference {
        what: &'static str,
        index: usize,
    },
    /// A line of a map has nothing on its front.
    OneSidedLine(usize),
    /// A deathmatch needs more starts than there are in the map.
    FewDeathmatchStarts(usize),
    /// A player cannot start looking in this direction.
    BadStartAngle(i32),
    UnknownThing {
        number: i32,
        x: i16,
        y: i16,
    },
    /// The last picture of an animation comes before the first.
    BadAnimation {
        first: &'static str,
        last: &'static str,
    },
}

impl fmt::Display for DoomError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::NotAWad(name) => write!(f, "Wad file {name} doesn't have IWAD or PWAD id"),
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
            Self::MissingLump(name) => write!(f, "W_GetNumForName: {name} not found!"),
            Self::TruncatedLump { lump, size, read } => {
                write!(f, "W_ReadLump: only read {read} of {size} on lump {lump}")
            }
            Self::MissingFlat(name) => write!(f, "R_FlatNumForName: {name} not found"),
            Self::MissingTexture(name) => write!(f, "R_TextureNumForName: {name} not found"),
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
            Self::SavegameOfOtherMap => {
                write!(f, "Bad savegame: it was made on a different map")
            }
            Self::NoDemoVersion => write!(f, "Doom 1.2 does not have a version code!"),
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
            Self::BadMapReference { what, index } => {
                write!(f, "P_SetupLevel: the map refers to {what} {index}")
            }
            Self::OneSidedLine(line) => {
                write!(f, "P_LoadLineDefs: line {line} has no front side")
            }
            Self::FewDeathmatchStarts(count) => {
                write!(f, "Only {count} deathmatch spots, 4 required")
            }
            Self::BadStartAngle(angle) => write!(f, "G_CheckSpot: unexpected angle {angle}"),
            Self::UnknownThing { number, x, y } => {
                write!(f, "P_SpawnMapThing: Unknown type {number} at ({x}, {y})")
            }
            Self::BadAnimation { first, last } => {
                write!(f, "P_InitPicAnims: bad cycle from {first} to {last}")
            }
        }
    }
}
