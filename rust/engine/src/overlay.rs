//! What the UI layers (status bar, HUD, automap, intermission, finale, wipe) work on: no
//! renderer, demo, input or game flow state.
use crate::d_main::StartState;
use crate::doomstat::DoomstatState;
use crate::game::GameState;
use crate::i_video::VideoState;
use crate::m_random::RandomState;
use crate::prelude::Box;
use crate::r_data::Assets;
use crate::s_sound::Cues;
use crate::sim::{AsSim, Sim};
use crate::v_video::{AsCanvas, Canvas, ScreenState};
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
    pub cues: &'a mut Cues,
    pub host: &'a mut Box<dyn crate::host::Host>,
    pub m_random: &'a mut RandomState,
    pub assets: &'a mut Assets,
    pub d_main: &'a mut StartState,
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
            cues: &mut self.cues,
            host: &mut self.host,
            m_random: &mut self.m_random,
            assets: &mut self.assets,
            d_main: &mut self.d_main,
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
            doomstat: self.doomstat,
            assets: self.assets,
            cues: self.cues,
        }
    }
}

impl AsCanvas for Overlay<'_> {
    fn canvas(&mut self) -> Canvas<'_> {
        Canvas {
            pixels: &mut self.i_video.video,
            wad: self.w_wad,
        }
    }
}
