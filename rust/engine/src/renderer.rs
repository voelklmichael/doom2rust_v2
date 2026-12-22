//! Everything the 3D view keeps between calls.
use crate::r_bsp::RBspState;
use crate::r_draw::RDrawState;
use crate::r_main::RMainState;
use crate::r_plane::RPlaneState;
use crate::r_sky::RSkyState;
use crate::r_things::RThingsState;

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
