//! What can be wrong with the pictures in a WAD.
use alloc::string::String;
use core::fmt;
use doom_sim::error::MapError;
use doom_wad::WadError;

pub enum PictureError {
    Wad(WadError),
    /// A name of a texture or flat that is not there.
    Name(MapError),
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
    /// The last picture of an animation comes before the first.
    BadAnimation {
        first: &'static str,
        last: &'static str,
    },
}

impl From<WadError> for PictureError {
    fn from(error: WadError) -> Self {
        Self::Wad(error)
    }
}

impl From<MapError> for PictureError {
    fn from(error: MapError) -> Self {
        Self::Name(error)
    }
}

impl fmt::Display for PictureError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Wad(error) => error.fmt(f),
            Self::Name(error) => error.fmt(f),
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
            Self::BadAnimation { first, last } => {
                write!(f, "P_InitPicAnims: bad cycle from {first} to {last}")
            }
        }
    }
}
