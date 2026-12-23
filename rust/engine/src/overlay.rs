//! What the UI layers (status bar, HUD, automap, intermission, finale, wipe) work on: no
//! renderer, demo, input or game flow state.
use crate::d_loop::LoopState;
use crate::d_main::StartState;
use crate::doomstat::DoomstatState;
use crate::game::GameState;
use crate::i_sound::SongState;
use crate::i_video::VideoState;
use crate::info::InfoState;
use crate::m_random::RandomState;
use crate::prelude::Box;
use crate::r_data::Assets;
use crate::r_sky::SkyState;
use crate::s_sound::ChannelState;
use crate::sim::{AsSim, Sim};
use crate::sounds::SoundsState;
use crate::v_video::{Canvas, ScreenState};
use crate::w_wad::Wad;

pub struct Overlay<'a> {
    pub ui: &'a mut crate::ui::Ui,
    pub world: &'a mut crate::world::World,
    pub rules: &'a mut crate::rules::GameRules,
    pub doomstat: &'a mut DoomstatState,
    pub requests: &'a mut crate::requests::Requests,
    pub i_video: &'a mut VideoState,
    pub v_video: &'a mut ScreenState,
    pub w_wad: &'a mut Wad,
    pub s_sound: &'a mut ChannelState,
    pub i_sound: &'a mut SongState,
    pub sounds: &'a mut SoundsState,
    pub host: &'a mut Box<dyn crate::host::Host>,
    pub m_random: &'a mut RandomState,
    pub info: &'a mut InfoState,
    pub assets: &'a mut Assets,
    pub d_main: &'a mut StartState,
    pub d_loop: &'a mut LoopState,
    /// Only lent on to the simulation's view.
    sky: &'a SkyState,
}

impl GameState {
    pub fn overlay(&mut self) -> Overlay<'_> {
        Overlay {
            ui: &mut self.ui,
            world: &mut self.world,
            rules: &mut self.rules,
            doomstat: &mut self.doomstat,
            requests: &mut self.requests,
            i_video: &mut self.i_video,
            v_video: &mut self.v_video,
            w_wad: &mut self.w_wad,
            s_sound: &mut self.s_sound,
            i_sound: &mut self.i_sound,
            sounds: &mut self.sounds,
            host: &mut self.host,
            m_random: &mut self.m_random,
            info: &mut self.info,
            assets: &mut self.assets,
            d_main: &mut self.d_main,
            d_loop: &mut self.d_loop,
            sky: &self.renderer.sky,
        }
    }
}

impl AsSim for Overlay<'_> {
    fn sim(&mut self) -> Sim<'_> {
        Sim {
            world: self.world,
            rules: self.rules,
            requests: self.requests,
            m_random: self.m_random,
            info: self.info,
            doomstat: self.doomstat,
            assets: self.assets,
            s_sound: self.s_sound,
            i_sound: self.i_sound,
            sounds: self.sounds,
            host: self.host,
            w_wad: self.w_wad,
            d_main: self.d_main,
            d_loop: self.d_loop,
            sky: self.sky,
        }
    }
}

impl Canvas for Overlay<'_> {
    fn parts(&mut self) -> (&mut [u8], &mut ScreenState, &Wad) {
        (&mut self.i_video.video, self.v_video, self.w_wad)
    }
}
