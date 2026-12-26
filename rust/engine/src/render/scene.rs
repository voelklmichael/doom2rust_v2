//! Everything the 3D view keeps between calls.
use crate::game::GameState;
use crate::prelude::Fixed;
use crate::prelude::*;
use crate::render::bsp::SolidColumns;
use crate::render::draw::{Border, Light};
use crate::render::planes::Planes;
use crate::render::things::VisibleSprite;
use crate::render::view::{ViewSize, ViewWindow, Viewpoint};
use crate::render::walls::Walls;
use doom_pictures::assets::Assets;
use doom_sim::level::Level;
use doom_sim::roster::RosterState;
use doom_sim::thinkers::Thinkers;
use doom_wad::Lump;

/// What drawing the 3D view works on. Things, players and game data can only be read.
pub struct Scene<'a> {
    pub view: &'a mut Renderer,
    pub level: &'a Level,
    /// Mutable for the composite texture cache.
    pub assets: &'a mut Assets,
    pub lumps: &'a [Lump],
    pub video: &'a mut [u8],
    pub thinkers: &'a Thinkers,
    pub roster: &'a RosterState,
}

/// The parts of the game state the 3D view works on.
pub fn scene(g: &mut GameState) -> Scene<'_> {
    Scene {
        view: &mut g.renderer,
        level: &g.world.level,
        assets: &mut g.assets,
        lumps: &g.wad.lumps,
        video: &mut g.video.pixels,
        thinkers: &g.world.thinkers,
        roster: &g.world.roster,
    }
}

/// Everything that is kept for drawing the 3D view.
#[derive(Default)]
pub struct Renderer {
    /// The size chosen in the menu, until it is applied to the window.
    pub new_size: Option<ViewSize>,
    pub window: ViewWindow,
    /// How many pixels are drawn for each one of the original screen, in both directions.
    pub scale: i32,
    pub border: Border,
    pub sky_texture: usize,
    /// The next row of the pattern of the fuzz. It goes on from column to column and frame to frame.
    pub fuzz: usize,

    // What belongs to a single frame, collected while its walls are drawn.
    pub pov: Viewpoint,
    pub solid: SolidColumns,
    pub planes: Planes,
    pub walls: Walls,
    pub sprites: Vec<VisibleSprite>,
    /// Which sectors gave their things to `sprites`.
    pub drawn_sectors: Vec<bool>,
    /// The lines that are on the automap from this frame on.
    pub seen_lines: Vec<LineRef>,
    /// The subsectors that were looked into.
    pub seen_subsectors: Vec<usize>,
}
impl Renderer {
    /// How many of something a frame may have. `vanilla` limits only the original picture, as a finer one
    /// shows more.
    pub fn limit(&self, vanilla: usize) -> usize {
        if self.scale == 1 { vanilla } else { usize::MAX }
    }

    /// The light of something drawn in this size, in a sector of this light level.
    pub fn light(&self, level: i32, scale: Fixed) -> Light {
        self.pov
            .fixed_light
            .unwrap_or_else(|| self.window.light_at_scale(level, scale))
    }
}
