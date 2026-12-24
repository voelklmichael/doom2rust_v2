//! The names that most modules need: what `std`'s prelude would give us, and the main types of the game.
pub use alloc::boxed::Box;
pub use alloc::collections::VecDeque;
pub use alloc::string::{String, ToString};
pub use alloc::vec::Vec;
pub use alloc::{format, vec};

pub use crate::game::clock::TICRATE;
pub use crate::game::command::{BT_ATTACK, BT_SPECIAL, BT_USE, Ticcmd};
pub use crate::game::edition::{GameMission, GameMode, GameVersion};
pub use crate::game::events::Event;
pub use crate::game::flow::GameStateKind;
pub use crate::game::keys::*;
pub use crate::math::fixed::{ANG45, ANG90, ANG180, ANG270, Angle, FRACBITS, FRACUNIT, Fixed};
pub use crate::math::geometry::{Bounds, Divline};
pub use crate::play::ceilings::Ceiling;
pub use crate::play::doors::{Door, DoorKind};
pub use crate::play::floors::{Direction, FloorKind, FloorMover, Plane, ResultKind};
pub use crate::play::info::{MobjKind, SpriteNum, StateId};
pub use crate::play::level::{
    Line, LineFlags, LineRef, NF_SUBSECTOR, SectorRef, SegRef, SubsectorRef,
};
pub use crate::play::lights::Strobe;
pub use crate::play::mobj::{Mobj, MobjFlags};
pub use crate::play::platforms::Plat;
pub use crate::play::player::{
    AmmoType, CheatFlags, MAXPLAYERS, Player, PlayerState, PowerType, WeaponType,
};
pub use crate::play::roster::PlayerRef;
pub use crate::play::rules::Skill;
pub use crate::play::shooting::MELEERANGE;
pub use crate::play::special_kinds::{LineSpecial, SectorSpecial};
pub use crate::play::thinkers::{MobjRef, SpecialRef};
pub use crate::sound::list::{Music, Sfx};
pub use crate::ui::canvas::{SCREENHEIGHT, SCREENWIDTH};
pub use crate::ui::video::{DOOMGENERIC_RESX, Pixel};
