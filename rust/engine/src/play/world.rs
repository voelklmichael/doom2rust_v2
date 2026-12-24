//! The state of the game simulation: the level, everything in it and what moves it.
use crate::play::blockmap::Traversal;
use crate::play::bosses::Monsters;
use crate::play::ceilings::ActiveCeilings;
use crate::play::level::{Level, Sector, Seg, Side, Subsector, Vertex};
use crate::play::mobj::Respawn;
use crate::play::movement::Movement;
use crate::play::platforms::ActivePlats;
use crate::play::player::UserMovement;
use crate::play::roster::{PlayerRef, RosterState};
use crate::play::specials::Specials;
use crate::play::switches::Switches;
use crate::play::thinkers::Thinkers;
use crate::play::weapons::Weapons;
use crate::types::{
    Line, LineRef, Mobj, MobjRef, Player, SectorRef, SegRef, SideRef, SubsectorRef, VertexRef,
};
use core::ops::{Index, IndexMut};

pub struct World {
    /// Tics since the start of the program.
    pub gametic: i32,
    pub roster: RosterState,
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
            gametic: 0,
            roster: RosterState::new(),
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

impl World {
    /// The thing the player is in the world as.
    pub fn player_mobj(&self, player: PlayerRef) -> &Mobj {
        &self.thinkers[self.roster[player].mobj()]
    }
    pub fn player_mobj_mut(&mut self, player: PlayerRef) -> &mut Mobj {
        &mut self.thinkers[self.roster[player].mobj()]
    }
}

/// Whatever a handle refers to can be reached through the world.
macro_rules! index_world {
    ($($handle:ty => $target:ty, $part:ident;)*) => {$(
        impl Index<$handle> for World {
            type Output = $target;
            fn index(&self, r: $handle) -> &$target {
                &self.$part[r]
            }
        }
        impl IndexMut<$handle> for World {
            fn index_mut(&mut self, r: $handle) -> &mut $target {
                &mut self.$part[r]
            }
        }
    )*};
}
index_world! {
    MobjRef => Mobj, thinkers;
    PlayerRef => Player, roster;
    SectorRef => Sector, level;
    SubsectorRef => Subsector, level;
    LineRef => Line, level;
    SideRef => Side, level;
    SegRef => Seg, level;
    VertexRef => Vertex, level;
}
