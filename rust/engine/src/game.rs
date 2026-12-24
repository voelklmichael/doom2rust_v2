//! `GameState`: everything the engine knows, one field per part.
use crate::d_event::EventQueue;
use crate::d_loop::LoopState;
use crate::d_main::StartState;
use crate::d_net::NetState;
use crate::doomgeneric::DoomgenericState;
use crate::doomstat::DoomstatState;
use crate::g_game::FlowState;
use crate::i_input::ShiftState;
use crate::i_system::ExitState;
use crate::i_timer::TimerState;
use crate::i_video::VideoState;
use crate::m_controls::ControlsState;
use crate::m_random::RandomState;
use crate::prelude::*;
use crate::r_data::Assets;
use crate::s_sound::{Audio, Cues};
use crate::v_video::ScreenState;
use crate::w_wad::Wad;

pub struct GameState {
    pub requests: crate::requests::Requests,
    pub rules: crate::rules::GameRules,
    pub demo: crate::demo::DemoState,
    pub input: crate::input::InputState,
    pub host: Box<dyn crate::host::Host>,
    pub interned: ::alloc::collections::BTreeSet<&'static str>,
    pub world: crate::world::World,
    pub renderer: crate::renderer::Renderer,
    pub ui: crate::ui::Ui,
    pub m_random: RandomState,
    pub d_event: EventQueue,
    pub d_net: NetState,
    pub doomgeneric: DoomgenericState,
    pub i_input: ShiftState,
    pub i_timer: TimerState,
    pub m_controls: ControlsState,
    pub d_loop: LoopState,
    pub d_main: StartState,
    pub i_video: VideoState,
    pub assets: Assets,
    pub v_video: ScreenState,
    pub config: crate::config::Config,
    pub doomstat: DoomstatState,
    pub g_game: FlowState,
    pub cues: Cues,
    pub audio: Audio,
    pub w_wad: Wad,
    pub i_system: ExitState,
}
impl GameState {
    /// The one game state, created at program start. It is leaked (never moved or freed):
    /// some fields hold pointers into other fields, set up by the `*_static_init` functions.
    pub fn new_leaked(host: Box<dyn crate::host::Host>) -> &'static mut GameState {
        let g: &'static mut GameState = Box::leak(Box::new(GameState::new(host)));
        crate::am_map::am_map_static_init(&mut g.overlay().ui.automap);
        crate::st_stuff::st_stuff_static_init(&mut g.overlay().ui.status_bar);
        crate::wi_stuff::wi_stuff_static_init(&mut g.overlay().ui.intermission);
        crate::m_menu::m_menu_static_init(&mut g.ui.menu);
        g
    }
    pub fn new(host: Box<dyn crate::host::Host>) -> Self {
        Self {
            requests: crate::requests::Requests::new(),
            rules: crate::rules::GameRules::new(),
            demo: crate::demo::DemoState::new(),
            input: crate::input::InputState::new(),
            host,
            interned: ::alloc::collections::BTreeSet::new(),
            world: crate::world::World::new(),
            renderer: crate::renderer::Renderer::new(),
            ui: crate::ui::Ui::new(),
            m_random: RandomState::new(),
            d_event: EventQueue::new(),
            d_net: NetState::new(),
            doomgeneric: DoomgenericState::new(),
            i_input: ShiftState::new(),
            i_timer: TimerState::new(),
            m_controls: ControlsState::new(),
            d_loop: LoopState::new(),
            d_main: StartState::new(),
            i_video: VideoState::new(),
            assets: Assets::new(),
            v_video: ScreenState::new(),
            config: crate::config::Config::new(crate::config::WadFile::default()),
            doomstat: DoomstatState::new(),
            g_game: FlowState::new(),
            cues: Cues::new(),
            audio: Audio::new(),
            w_wad: Wad::new(),
            i_system: ExitState::new(),
        }
    }
}
