//! Public entry point: create the engine on a [`Host`] and tick it.
use crate::doomgeneric::doomgeneric_create;
use crate::game::GameState;
use crate::host::Host;
use crate::prelude::*;
use crate::types::Pixel;

pub struct Engine {
    g: Box<GameState>,
}

impl Engine {
    /// Boots the game with the given WAD data and options.
    pub fn new(host: Box<dyn Host>, config: crate::config::Config) -> Engine {
        let mut g = Box::new(GameState::new(host));
        doomgeneric_create(&mut g, config);
        Engine { g }
    }
    /// Runs one frame: input, game tics, drawing; calls `Host::present` when a frame is shown.
    pub fn tick(&mut self) {
        crate::d_main::doomgeneric_tick(&mut self.g);
    }
    /// Game tics run so far.
    pub fn gametic(&self) -> i32 {
        self.g.d_loop.gametic
    }
    /// The last frame, `DOOMGENERIC_RESX * DOOMGENERIC_RESY` pixels as `0x00RRGGBB`.
    pub fn screen(&self) -> &[Pixel] {
        &self.g.doomgeneric.dg_screen_buffer
    }
}
