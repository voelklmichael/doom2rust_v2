//! What the game simulation works on: a view of the game state without the renderer, menus,
//! HUD, status bar, automap or screen.
use crate::d_loop::DLoopState;
use crate::d_main::DMainState;
use crate::doomstat::DoomstatState;
use crate::game::GameState;
use crate::info::InfoState;
use crate::m_random::MRandomState;
use crate::prelude::Box;
use crate::r_data::RDataState;
use crate::r_sky::RSkyState;
use crate::requests::Requests;
use crate::rules::GameRules;
use crate::s_sound::SSoundState;
use crate::sounds::SoundsState;
use crate::w_wad::WWadState;

pub struct Sim<'a> {
    pub world: &'a mut crate::world::World,
    pub rules: &'a GameRules,
    pub requests: &'a mut Requests,
    pub m_random: &'a mut MRandomState,
    pub info: &'a mut InfoState,
    pub doomstat: &'a mut DoomstatState,
    pub assets: &'a mut RDataState,
    pub s_sound: &'a mut SSoundState,
    pub sounds: &'a mut SoundsState,
    pub host: &'a mut Box<dyn crate::host::Host>,
    pub w_wad: &'a mut WWadState,
    pub d_main: &'a mut DMainState,
    pub d_loop: &'a mut DLoopState,
    pub sky: &'a RSkyState,
}

impl GameState {
    pub fn sim(&mut self) -> Sim<'_> {
        Sim {
            world: &mut self.world,
            rules: &self.rules,
            requests: &mut self.requests,
            m_random: &mut self.m_random,
            info: &mut self.info,
            doomstat: &mut self.doomstat,
            assets: &mut self.assets,
            s_sound: &mut self.s_sound,
            sounds: &mut self.sounds,
            host: &mut self.host,
            w_wad: &mut self.w_wad,
            d_main: &mut self.d_main,
            d_loop: &mut self.d_loop,
            sky: &self.renderer.sky,
        }
    }
}
