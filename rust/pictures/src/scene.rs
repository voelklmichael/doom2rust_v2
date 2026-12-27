//! What a view has to know to show a level.
use crate::assets::Assets;
use crate::canvas::Drawn;
use doom_sim::rules::GameRules;
use doom_sim::world::World;
use doom_wad::Wad;

/// In which style pictures are shown.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Art {
    /// With the pixels of the original.
    Original,
    /// The original pictures, made larger with smooth edges.
    Upscaled,
    /// With models and new pictures, as far as there are any; the rest is upscaled.
    Hd,
}

impl Art {
    /// The one that comes after this.
    pub fn next(self) -> Self {
        match self {
            Self::Original => Self::Upscaled,
            Self::Upscaled => Self::Hd,
            Self::Hd => Self::Original,
        }
    }
}

/// A level that is being played. Views can only read it.
#[derive(Clone, Copy)]
pub struct LevelScene<'a> {
    pub world: &'a World,
    pub rules: &'a GameRules,
    pub assets: &'a Assets,
    pub wad: &'a Wad,
    /// The subsectors that the eyes of the player looked into last.
    pub seen: &'a [usize],
    pub sky_texture: usize,
    pub art: Art,
    /// The pictures over the level, the lowest first: the status bar, messages and the menu. Empty if they are pixels in the
    /// frame, as in [`Art::Original`].
    pub overlay: &'a [Drawn],
    /// The status bar covers the lower part of the original view.
    pub has_status_bar: bool,
    /// The player wants to see the map.
    pub is_map_open: bool,
    /// The game goes on: it is not paused, and no menu is open.
    pub is_running: bool,
}
