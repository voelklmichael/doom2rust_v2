//! What can be wrong with a map or a saved level.
use crate::prelude::String;
use core::fmt;
use doom_wad::WadError;

pub enum MapError {
    Wad(WadError),
    MissingFlat(String),
    MissingTexture(String),
    /// The savegame does not fit the map it says it is from.
    SavegameOfOtherMap,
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
}

impl From<WadError> for MapError {
    fn from(error: WadError) -> Self {
        Self::Wad(error)
    }
}

impl fmt::Display for MapError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Wad(error) => error.fmt(f),
            Self::MissingFlat(name) => write!(f, "R_FlatNumForName: {name} not found"),
            Self::MissingTexture(name) => write!(f, "R_TextureNumForName: {name} not found"),
            Self::SavegameOfOtherMap => {
                write!(f, "Bad savegame: it was made on a different map")
            }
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
        }
    }
}
