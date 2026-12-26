//! What the game simulation works on: a view of the game state without the renderer, menus,
//! HUD, status bar, automap or screen.
use crate::cues::Cues;
use crate::edition::Edition;
use crate::random::RandomState;
use crate::requests::Requests;
use crate::rules::GameRules;
use crate::surfaces::Surfaces;

pub struct Sim<'a> {
    pub world: &'a mut crate::world::World,
    pub rules: &'a GameRules,
    pub requests: &'a mut Requests,
    pub random: &'a mut RandomState,
    pub edition: &'a Edition,
    pub surfaces: &'a Surfaces,
    pub cues: &'a mut Cues,
}
