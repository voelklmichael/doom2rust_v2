//! What the game simulation works on: a view of the game state without the renderer, menus,
//! HUD, status bar, automap or screen.
use crate::game::edition::Edition;
use crate::play::cues::Cues;
use crate::play::random::RandomState;
use crate::play::requests::Requests;
use crate::play::rules::GameRules;
use crate::play::surfaces::Surfaces;

pub struct Sim<'a> {
    pub world: &'a mut crate::play::world::World,
    pub rules: &'a GameRules,
    pub requests: &'a mut Requests,
    pub random: &'a mut RandomState,
    pub edition: &'a Edition,
    pub surfaces: &'a Surfaces,
    pub cues: &'a mut Cues,
}
