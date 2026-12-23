//! Everything the 3D view keeps between calls.
use crate::game::GameState;
use crate::info::InfoState;
use crate::p_setup::PSetupState;
use crate::p_tick::PTickState;
use crate::r_bsp::RBspState;
use crate::r_data::RDataState;
use crate::r_draw::RDrawState;
use crate::r_main::RMainState;
use crate::r_plane::RPlaneState;
use crate::r_sky::RSkyState;
use crate::r_things::RThingsState;
use crate::roster::RosterState;
use crate::w_wad::Lump;

/// What drawing the 3D view works on. Things, players and game data can only be read.
pub struct Scene<'a> {
    pub view: &'a mut Renderer,
    /// Mutable only for the "seen on the automap" line flag and the visit marks.
    pub level: &'a mut PSetupState,
    /// Mutable for the composite texture cache.
    pub assets: &'a mut RDataState,
    pub lumps: &'a [Lump],
    pub video: &'a mut [u8],
    pub thinkers: &'a PTickState,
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
    pub bsp: RBspState,
    pub main: RMainState,
    pub plane: RPlaneState,
    pub things: RThingsState,
    pub draw: RDrawState,
    pub sky: RSkyState,
}
impl Renderer {
    pub const fn new() -> Self {
        Self {
            bsp: RBspState::new(),
            main: RMainState::new(),
            plane: RPlaneState::new(),
            things: RThingsState::new(),
            draw: RDrawState::new(),
            sky: RSkyState::new(),
        }
    }
}
