//! The state of the game simulation: the level, everything in it and what moves it.
use crate::p_ceilng::ActiveCeilings;
use crate::p_enemy::Monsters;
use crate::p_map::Movement;
use crate::p_maputl::Traversal;
use crate::p_mobj::Respawn;
use crate::p_plats::ActivePlats;
use crate::p_pspr::Weapons;
use crate::p_setup::Level;
use crate::p_spec::Specials;
use crate::p_switch::Switches;
use crate::p_tick::Thinkers;
use crate::p_user::UserMovement;

pub struct World {
    pub roster: crate::roster::RosterState,
    pub level: Level,
    pub thinkers: Thinkers,
    pub movement: Movement,
    pub traversal: Traversal,
    pub respawn: Respawn,
    pub specials: Specials,
    pub ceilings: ActiveCeilings,
    pub plats: ActivePlats,
    pub switches: Switches,
    pub monsters: Monsters,
    pub weapons: Weapons,
    pub user: UserMovement,
}
impl World {
    pub const fn new() -> Self {
        Self {
            roster: crate::roster::RosterState::new(),
            level: Level::new(),
            thinkers: Thinkers::new(),
            movement: Movement::new(),
            traversal: Traversal::new(),
            respawn: Respawn::new(),
            specials: Specials::new(),
            ceilings: ActiveCeilings::new(),
            plats: ActivePlats::new(),
            switches: Switches::new(),
            monsters: Monsters::new(),
            weapons: Weapons::new(),
            user: UserMovement::new(),
        }
    }
}
