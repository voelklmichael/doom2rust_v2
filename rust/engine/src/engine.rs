//! Public entry point: create the engine on a [`Host`] and tick it.
use crate::doomgeneric::doomgeneric_Create;
use crate::game::GameState;
use crate::host::Host;
use crate::prelude::*;
use crate::types::pixel_t;

pub struct Engine {
    g: &'static mut GameState,
}

impl Engine {
    /// Boots the game (`args` like the C command line, `args[0]` is the program name).
    pub fn new(host: Box<dyn Host>, args: Vec<String>) -> Engine {
        let g = GameState::new_leaked(host);
        doomgeneric_Create(g, args);
        Engine { g }
    }
    /// Runs one frame: input, game tics, drawing; calls `Host::present` when a frame is shown.
    pub fn tick(&mut self) {
        crate::d_main::doomgeneric_Tick(self.g);
    }
    /// Game tics run so far.
    pub fn gametic(&self) -> i32 {
        self.g.d_loop.gametic
    }
    /// The last frame, `DOOMGENERIC_RESX * DOOMGENERIC_RESY` pixels as `0x00RRGGBB`.
    pub fn screen(&self) -> &[pixel_t] {
        &self.g.doomgeneric.DG_ScreenBuffer
    }
}
