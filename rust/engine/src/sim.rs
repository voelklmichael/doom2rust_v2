//! What the game simulation works on: a view of the game state without the renderer, menus,
//! HUD, status bar, automap or screen.
use crate::doomstat::DoomstatState;
use crate::game::GameState;
use crate::m_random::RandomState;
use crate::r_data::Assets;
use crate::requests::Requests;
use crate::rules::GameRules;
use crate::s_sound::Cues;

pub struct Sim<'a> {
    pub world: &'a mut crate::world::World,
    pub rules: &'a GameRules,
    pub requests: &'a mut Requests,
    pub m_random: &'a mut RandomState,
    pub doomstat: &'a DoomstatState,
    pub assets: &'a mut Assets,
    pub cues: &'a mut Cues,
}

impl AsSim for GameState {
    fn sim(&mut self) -> Sim<'_> {
        Sim {
            world: &mut self.world,
            rules: &self.rules,
            requests: &mut self.requests,
            m_random: &mut self.m_random,
            doomstat: &self.doomstat,
            assets: &mut self.assets,
            cues: &mut self.cues,
        }
    }
}

/// Anything that can lend the simulation's view, for calls shared with the UI.
pub trait AsSim {
    fn sim(&mut self) -> Sim<'_>;
}
impl AsSim for Sim<'_> {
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
