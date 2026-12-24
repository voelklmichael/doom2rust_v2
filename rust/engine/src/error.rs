//! What can go wrong with the game's data files.
use crate::prelude::String;
use core::fmt;

pub enum DoomError {
    MissingLump(String),
    /// The WAD file ends before the lump does.
    TruncatedLump {
        lump: usize,
        size: i32,
        read: usize,
    },
    MissingFlat(String),
    MissingTexture(String),
    /// Something in a map refers to an element that the map does not have.
    BadMapReference {
        what: &'static str,
        index: usize,
    },
    /// A line of a map has nothing on its front.
    OneSidedLine(usize),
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
            Self::MissingLump(name) => write!(f, "W_GetNumForName: {name} not found!"),
            Self::TruncatedLump { lump, size, read } => {
                write!(f, "W_ReadLump: only read {read} of {size} on lump {lump}")
            }
            Self::MissingFlat(name) => write!(f, "R_FlatNumForName: {name} not found"),
            Self::MissingTexture(name) => write!(f, "R_TextureNumForName: {name} not found"),
            Self::BadMapReference { what, index } => {
                write!(f, "P_SetupLevel: the map refers to {what} {index}")
            }
            Self::OneSidedLine(line) => {
                write!(f, "P_LoadLineDefs: line {line} has no front side")
            }
            Self::UnknownThing { number, x, y } => {
                write!(f, "P_SpawnMapThing: Unknown type {number} at ({x}, {y})")
            }
            Self::BadAnimation { first, last } => {
                write!(f, "P_InitPicAnims: bad cycle from {first} to {last}")
            }
        }
    }
}
