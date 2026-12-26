//! Public entry point: create the engine on a [`Host`] and tick it.
use crate::game::GameState;
use crate::game::startup::{run_frame, start};
use crate::host::Host;
use crate::prelude::Pixel;
use crate::prelude::*;
use crate::ui::video::VideoState;

pub struct Engine {
    g: Box<GameState>,
}

impl Engine {
    /// Boots the game with the given WAD data and options.
    pub fn new(host: Box<dyn Host>, config: crate::config::Config) -> Engine {
        let mut g = Box::new(GameState::new(host));
        g.video = VideoState::new(config.scale);
        g.config = config;
        start(&mut g);
        Engine { g }
    }
    /// Runs one frame: input, game tics, drawing; calls `Host::present` when a frame is shown.
    pub fn tick(&mut self) {
        run_frame(&mut self.g);
    }
    /// Game tics run so far.
    pub fn gametic(&self) -> i32 {
        self.g.world.gametic
    }
    /// The last frame, `DOOMGENERIC_RESX * DOOMGENERIC_RESY` pixels as `0x00RRGGBB`.
    pub fn screen(&self) -> &[Pixel] {
        &self.g.video.frame
    }
}
