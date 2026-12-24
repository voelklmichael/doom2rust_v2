//! Everything the 3D view keeps between calls.
use crate::game::GameState;
use crate::p_setup::Level;
use crate::p_tick::Thinkers;
use crate::r_bsp::{BspState, SolidColumns};
use crate::r_data::Assets;
use crate::r_draw::Light;
use crate::r_main::{ViewSize, ViewWindow, Viewpoint};
use crate::r_plane::{PlaneState, Planes};
use crate::r_things::SpriteState;
use crate::roster::RosterState;
use crate::types::Fixed;
use crate::w_wad::Lump;

/// What drawing the 3D view works on. Things, players and game data can only be read.
pub struct Scene<'a> {
    pub view: &'a mut Renderer,
    /// Mutable only for the "seen on the automap" line flag and the visit marks.
    pub level: &'a mut Level,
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
        level: &mut g.world.level,
        assets: &mut g.assets,
        lumps: &g.w_wad.lumps,
        video: &mut g.i_video.video,
        thinkers: &g.world.thinkers,
        roster: &g.world.roster,
    }
}

pub struct Renderer {
    /// The size chosen in the menu, until it is applied to the window.
    pub new_size: Option<ViewSize>,
    pub window: ViewWindow,
    pub sky_texture: usize,
    pub pov: Viewpoint,
    /// The next row of the pattern of the fuzz. It goes on from column to column and frame to frame.
    pub fuzz: usize,
    pub solid: SolidColumns,
    pub bsp: BspState,
    pub planes: Planes,
    pub plane: PlaneState,
    pub things: SpriteState,
}
impl Renderer {
    pub fn new() -> Self {
        Self {
            new_size: None,
            window: ViewWindow::default(),
            sky_texture: 0,
            pov: Viewpoint::default(),
            fuzz: 0,
            solid: SolidColumns::default(),
            bsp: BspState::new(),
            planes: Planes::default(),
            plane: PlaneState::new(),
            things: SpriteState::new(),
        }
    }

    /// The light of something drawn in this size, in a sector of this light level.
    pub fn light(&self, level: i32, scale: Fixed) -> Light {
        self.pov
            .fixed_light
            .unwrap_or_else(|| self.window.light_at_scale(level, scale))
    }
}
