//! `GameState`: everything the engine knows, one field per part.
use crate::d_loop::LoopState;
use crate::d_main::StartState;
use crate::doomstat::DoomstatState;
use crate::g_game::FlowState;
use crate::i_video::VideoState;
use crate::m_random::RandomState;
use crate::prelude::*;
use crate::r_data::Assets;
use crate::s_sound::{Audio, Cues};
use crate::title::Title;
use crate::v_video::ScreenState;
use crate::w_wad::Wad;

pub struct GameState {
    pub requests: crate::requests::Requests,
    pub rules: crate::rules::GameRules,
    pub demo: crate::demo::DemoState,
    pub input: crate::input::InputState,
    pub host: Box<dyn crate::host::Host>,
    pub world: crate::world::World,
    pub renderer: crate::renderer::Renderer,
    pub ui: crate::ui::Ui,
    pub m_random: RandomState,
    pub is_shift_down: bool,
    /// What the host's clock said at first.
    pub clock_start: Option<u32>,
    pub d_loop: LoopState,
    pub d_main: StartState,
    pub title: Title,
    pub i_video: VideoState,
    pub assets: Assets,
    pub v_video: ScreenState,
    pub config: crate::config::Config,
    pub doomstat: DoomstatState,
    pub g_game: FlowState,
    pub cues: Cues,
    pub audio: Audio,
    pub w_wad: Wad,
    /// The program ends because of an error.
    pub is_failing: bool,
}
impl GameState {
    pub fn new(host: Box<dyn crate::host::Host>) -> Self {
        Self {
            requests: crate::requests::Requests::new(),
            rules: crate::rules::GameRules::new(),
            demo: crate::demo::DemoState::new(),
            input: crate::input::InputState::new(),
            host,
            world: crate::world::World::new(),
            renderer: crate::renderer::Renderer::default(),
            ui: crate::ui::Ui::new(),
            m_random: RandomState::new(),
            is_shift_down: false,
            clock_start: None,
            d_loop: LoopState::new(),
            d_main: StartState::new(),
            title: Title::new(),
            i_video: VideoState::new(),
            assets: Assets::default(),
            v_video: ScreenState::new(),
            config: crate::config::Config::new(crate::config::WadFile::default()),
            doomstat: DoomstatState::new(),
            g_game: FlowState::new(),
            cues: Cues::new(),
            audio: Audio::new(),
            w_wad: Wad::default(),
            is_failing: false,
        }
    }
}
