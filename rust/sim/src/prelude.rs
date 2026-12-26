//! The names that most modules need: what `std`'s prelude would give us, and the main types of the game.
pub use alloc::boxed::Box;
pub use alloc::collections::VecDeque;
pub use alloc::string::{String, ToString};
pub use alloc::vec::Vec;
pub use alloc::{format, vec};

pub use crate::ceilings::Ceiling;
pub use crate::command::{BT_ATTACK, BT_SPECIAL, BT_USE, TicCommand};
pub use crate::doors::{Door, DoorKind};
pub use crate::edition::{GameMission, GameMode, GameVersion};
pub use crate::floors::{Direction, FloorKind, FloorMover};
pub use crate::info::{MobjKind, SpriteNum, StateId};
pub use crate::level::{Line, LineFlags, LineRef, NF_SUBSECTOR, SectorRef, SegRef, SubsectorRef};
pub use crate::lights::Strobe;
pub use crate::math::fixed::{ANG45, ANG90, ANG180, ANG270, Angle, FRACBITS, FRACUNIT, Fixed};
pub use crate::math::geometry::{Bounds, Divline};
pub use crate::mobj::{Mobj, MobjFlags};
pub use crate::platforms::Platform;
pub use crate::player::{
    AmmoType, CheatFlags, MAX_PLAYERS, Player, PlayerState, PowerType, WeaponType,
};
pub use crate::roster::PlayerRef;
pub use crate::rules::{Skill, TICRATE};
pub use crate::shooting::MELEE_RANGE;
pub use crate::sounds::{Music, Sfx};
pub use crate::special_kinds::{LineSpecial, SectorSpecial};
pub use crate::thinkers::{MobjRef, SpecialRef};
