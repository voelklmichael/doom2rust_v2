//! Public entry point: create the engine on a [`Host`] and tick it.
use crate::game::GameState;
use crate::game::flow::is_halted;
use crate::game::startup::{run_frame, start};
use crate::host::{Frame, Host};
use crate::prelude::*;
use crate::ui::display::is_view_fullscreen;
use crate::ui::video::VideoState;
use doom_pictures::scene::LevelScene;
use doom_sim::steering::Steer;

pub struct Engine {
    g: Box<GameState>,
}

impl Engine {
    /// Boots the game with the given WAD data and options.
    pub fn new(host: Box<dyn Host>, config: crate::config::Config) -> Engine {
        let mut g = Box::new(GameState::new(host));
        g.video = VideoState::new(config.scale);
        g.display.view = config.view;
        g.display.art = config.art;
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
    /// Gives the player at the screen this health, e.g. for a start on a later map with little of it.
    /// Returns `false` when no level is running yet.
    pub fn set_health(&mut self, health: i32) -> bool {
        let player = PlayerRef(self.g.rules.console_player);
        let world = &mut self.g.world;
        let Some(mobj) = world.thinkers.get_mut(world.roster[player].mo) else {
            return false;
        };
        mobj.health = health;
        world.roster[player].health = health;
        true
    }
    /// Whether the menu or one of its questions takes the keys.
    pub fn is_menu_open(&self) -> bool {
        self.g.ui.menu.is_open()
    }
    /// The level that is being played, for a view that the host draws.
    pub fn level(&self) -> Option<LevelScene<'_>> {
        let g = &self.g;
        let is_playing = g.flow.state == Showing::Level && !g.world.level.subsectors.is_empty();
        is_playing.then(|| LevelScene {
            world: &g.world,
            rules: &g.rules,
            assets: &g.assets,
            wad: &g.wad,
            seen: &g.renderer.seen_subsectors,
            sky_texture: g.renderer.sky_texture,
            art: g.display.art,
            overlay: &g.video.pictures,
            has_status_bar: !is_view_fullscreen(g),
            is_map_open: g.ui.automap.is_active(),
            is_running: !is_halted(g) && !g.ui.menu.is_open(),
        })
    }
    /// Sets what a pointing device asks the player to do, on top of the keys. It lasts until the next call.
    pub fn steer(&mut self, steer: Option<Steer>) {
        self.g.input.steer = steer;
    }
    /// The last frame, without the hash of the state.
    pub fn screen(&self) -> Frame<'_> {
        let display = &self.g.display;
        self.g
            .video
            .shown(self.g.world.gametic, (display.view, display.art), 0)
    }
}
