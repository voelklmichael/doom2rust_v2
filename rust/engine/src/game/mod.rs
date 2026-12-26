//! The program around the levels: start, main loop, input, demos and savegames.
pub mod clock;
pub mod controls;
pub mod demo;
pub mod edition;
pub mod events;
pub mod exit;
pub mod flow;
pub mod input;
pub mod keys;
pub mod main_loop;
pub mod net;
pub mod oracle;
pub mod savegame;
pub mod startup;

use crate::config::Config;
use crate::config::WadFile;
use crate::game::demo::DemoState;
use crate::game::edition::Release;
use crate::game::flow::FlowState;
use crate::game::input::InputState;
use crate::game::main_loop::LoopState;
use crate::host::Host;
use crate::prelude::*;
use crate::render::scene::Renderer;
use crate::sound::channels::Audio;
use crate::ui::Ui;
use crate::ui::display::Display;
use crate::ui::title::Title;
use crate::ui::video::VideoState;
use doom_pictures::animations::Animations;
use doom_pictures::assets::Assets;
use doom_sim::cues::Cues;
use doom_sim::edition::Edition;
use doom_sim::random::RandomState;
use doom_sim::requests::Requests;
use doom_sim::rules::GameRules;
use doom_sim::sim::Sim;
use doom_sim::world::World;
use doom_wad::Wad;

pub struct GameState {
    pub requests: Requests,
    pub rules: GameRules,
    pub demo: DemoState,
    pub input: InputState,
    pub host: Box<dyn Host>,
    pub world: World,
    pub renderer: Renderer,
    pub ui: Ui,
    pub random: RandomState,
    pub is_shift_down: bool,
    /// What the host's clock said at first.
    pub clock_start: Option<u32>,
    pub main_loop: LoopState,
    pub title: Title,
    pub display: Display,
    pub video: VideoState,
    pub assets: Assets,
    pub animations: Animations,
    pub config: Config,
    pub edition: Edition,
    pub release: Release,
    pub flow: FlowState,
    pub cues: Cues,
    pub audio: Audio,
    pub wad: Wad,
    /// The program ends because of an error.
    pub is_failing: bool,
}
impl GameState {
    pub fn new(host: Box<dyn Host>) -> Self {
        Self {
            requests: Requests::new(),
            rules: GameRules::new(),
            demo: DemoState::new(),
            input: InputState::new(),
            host,
            world: World::new(),
            renderer: Renderer::default(),
            ui: Ui::new(),
            random: RandomState::new(),
            is_shift_down: false,
            clock_start: None,
            main_loop: LoopState::new(),
            title: Title::new(),
            display: Display::new(),
            video: VideoState::new(1),
            assets: Assets::default(),
            animations: Animations::default(),
            config: Config::new(WadFile::default()),
            edition: Edition::new(),
            release: Release::new(),
            flow: FlowState::new(),
            cues: Cues::new(),
            audio: Audio::new(),
            wad: Wad::default(),
            is_failing: false,
        }
    }
}

impl GameState {
    /// The part of the state that the simulation works on.
    pub fn sim(&mut self) -> Sim<'_> {
        Sim {
            world: &mut self.world,
            rules: &self.rules,
            requests: &mut self.requests,
            random: &mut self.random,
            edition: &self.edition,
            surfaces: &self.assets.surfaces,
            cues: &mut self.cues,
        }
    }
}
