//! The state of the game simulation: the level, everything in it and what moves it.
use crate::p_ceilng::PCeilngState;
use crate::p_enemy::PEnemyState;
use crate::p_map::PMapState;
use crate::p_maputl::PMaputlState;
use crate::p_mobj::PMobjState;
use crate::p_plats::PPlatsState;
use crate::p_pspr::PPsprState;
use crate::p_setup::PSetupState;
use crate::p_spec::PSpecState;
use crate::p_switch::PSwitchState;
use crate::p_tick::PTickState;
use crate::p_user::PUserState;

pub struct World {
    pub roster: crate::roster::RosterState,
    pub level: PSetupState,
    pub thinkers: PTickState,
    pub movement: PMapState,
    pub traversal: PMaputlState,
    pub respawn: PMobjState,
    pub specials: PSpecState,
    pub ceilings: PCeilngState,
    pub plats: PPlatsState,
    pub switches: PSwitchState,
    pub monsters: PEnemyState,
    pub weapons: PPsprState,
    pub user: PUserState,
}
impl World {
    pub const fn new() -> Self {
        Self {
            roster: crate::roster::RosterState::new(),
            level: PSetupState::new(),
            thinkers: PTickState::new(),
            movement: PMapState::new(),
            traversal: PMaputlState::new(),
            respawn: PMobjState::new(),
            specials: PSpecState::new(),
            ceilings: PCeilngState::new(),
            plats: PPlatsState::new(),
            switches: PSwitchState::new(),
            monsters: PEnemyState::new(),
            weapons: PPsprState::new(),
            user: PUserState::new(),
        }
    }
}
