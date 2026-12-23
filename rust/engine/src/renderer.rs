//! Everything the 3D view keeps between calls.
use crate::game::GameState;
use crate::info::InfoState;
use crate::p_setup::Level;
use crate::p_tick::Thinkers;
use crate::r_bsp::BspState;
use crate::r_data::Assets;
use crate::r_draw::DrawState;
use crate::r_main::ViewState;
use crate::r_plane::PlaneState;
use crate::r_sky::SkyState;
use crate::r_things::SpriteState;
use crate::roster::RosterState;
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
    pub info: &'a InfoState,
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
        info: &g.info,
    }
}

pub struct Renderer {
    pub bsp: BspState,
    pub main: ViewState,
    pub plane: PlaneState,
    pub things: SpriteState,
    pub draw: DrawState,
    pub sky: SkyState,
}
impl Renderer {
    pub const fn new() -> Self {
        Self {
            bsp: BspState::new(),
            main: ViewState::new(),
            plane: PlaneState::new(),
            things: SpriteState::new(),
            draw: DrawState::new(),
            sky: SkyState::new(),
        }
    }
}
