//! What a player is, has and carries.
use crate::play::thinkers::Thinkers;
use crate::prelude::*;
use alloc::borrow::Cow;
use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum WeaponType {
    Fist,
    Pistol,
    Shotgun,
    Chaingun,
    Missile,
    Plasma,
    Bfg,
    Chainsaw,
    Supershotgun,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum PowerType {
    Invulnerability,
    Strength,
    Invisibility,
    Ironfeet,
    Allmap,
    Infrared,
}

/// How one sees everything while a power lasts, whatever the light is.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Vision {
    /// In inverted colors, while invulnerable.
    Inverted,
    /// Almost fully lit, with light amplification.
    Bright,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Player {
    /// The player's body, none until it is spawned. See `mobj`.
    #[serde(skip)]
    pub mo: Option<MobjRef>,
    pub player_state: PlayerState,
    pub cmd: TicCommand,
    pub view_z: Fixed,
    pub view_height: Fixed,
    pub view_height_change: Fixed,
    pub bob: Fixed,
    pub health: i32,
    pub armor_points: i32,
    /// None without armor.
    pub armor: Option<Armor>,
    pub powers: [i32; 6],
    pub cards: [bool; 6],
    pub backpack: bool,
    pub frags: [i32; 4],
    pub ready_weapon: WeaponType,
    /// The weapon the player changes to.
    pub pending_weapon: Option<WeaponType>,
    pub owned_weapons: [bool; 9],
    pub ammo: [i32; 4],
    pub max_ammo: [i32; 4],
    pub attack_down: bool,
    pub use_down: bool,
    pub cheats: CheatFlags,
    pub refire: i32,
    pub kill_count: i32,
    pub item_count: i32,
    pub secret_count: i32,
    #[serde(skip)]
    pub message: Option<Cow<'static, str>>,
    pub damage_count: i32,
    pub bonus_count: i32,
    /// Who did the last damage. It may be of an earlier level.
    #[serde(skip)]
    pub attacker: Option<MobjRef>,
    pub extra_light: i32,
    /// How a power lets the player see.
    pub vision: Option<Vision>,
    pub sprites: [PlayerSprite; 2],
    pub did_secret: bool,
}

impl Player {
    /// The player's body. Only for a player in the level.
    pub fn mobj(&self) -> MobjRef {
        self.mo.expect("the player is not in the level")
    }
    /// Has the player the card or the skull of this colour?
    pub fn has_key(&self, key: KeyColor) -> bool {
        let (card, skull) = match key {
            KeyColor::Blue => (Card::Bluecard, Card::Blueskull),
            KeyColor::Yellow => (Card::Yellowcard, Card::Yellowskull),
            KeyColor::Red => (Card::Redcard, Card::Redskull),
        };
        self.cards[card] || self.cards[skull]
    }
    /// Takes away what lasts only for one level.
    pub fn finish_level(&mut self, thinkers: &mut Thinkers) {
        self.powers.fill(0);
        self.cards.fill(false);
        thinkers[self.mobj()].flags.remove(MobjFlags::SHADOW);
        self.extra_light = 0;
        self.vision = None;
        self.damage_count = 0;
        self.bonus_count = 0;
    }
    pub const fn zeroed() -> Self {
        Player {
            mo: None,
            player_state: PlayerState::Live,
            cmd: TicCommand {
                forward_move: 0,
                side_move: 0,
                angle_turn: 0,
                chat_char: 0,
                buttons: 0,
                consistency: 0,
            },
            view_z: Fixed(0),
            view_height: Fixed(0),
            view_height_change: Fixed(0),
            bob: Fixed(0),
            health: 0,
            armor_points: 0,
            armor: None,
            powers: [0; 6],
            cards: [false; 6],
            backpack: false,
            frags: [0; 4],
            ready_weapon: WeaponType::Fist,
            pending_weapon: Some(WeaponType::Fist),
            owned_weapons: [false; 9],
            ammo: [0; 4],
            max_ammo: [0; 4],
            attack_down: false,
            use_down: false,
            cheats: CheatFlags::empty(),
            refire: 0,
            kill_count: 0,
            item_count: 0,
            secret_count: 0,
            message: None,
            damage_count: 0,
            bonus_count: 0,
            attacker: None,
            extra_light: 0,
            vision: None,
            sprites: [PlayerSprite {
                state: None,
                tics: 0,
                sx: Fixed(0),
                sy: Fixed(0),
            }; 2],
            did_secret: false,
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Armor {
    Green = 1,
    Blue = 2,
}

impl Armor {
    /// How much there is of it when it is new.
    pub fn points(self) -> i32 {
        match self {
            Armor::Green => 100,
            Armor::Blue => 200,
        }
    }
}

/// What is drawn in front of the view: the weapon, and the flash when it fires.
#[derive(Copy, Clone)]
pub enum PlayerSpriteSlot {
    Weapon,
    Flash,
}

#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct PlayerSprite {
    /// None while nothing is shown.
    pub state: Option<StateId>,
    pub tics: i32,
    pub sx: Fixed,
    pub sy: Fixed,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum PlayerState {
    Live,
    Dead,
    Reborn,
}

bitflags::bitflags! {
    /// A player's cheats.
    #[derive(Copy, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
    pub struct CheatFlags: i32 {
        const NO_CLIP = 1;
        const GOD_MODE = 2;
        const NO_MOMENTUM = 4;
    }
}

pub const MAX_PLAYERS: usize = 4;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum AmmoType {
    Clip,
    Shell,
    Cell,
    Misl,
}

impl AmmoType {
    pub const ALL: [AmmoType; 4] = [
        AmmoType::Clip,
        AmmoType::Shell,
        AmmoType::Cell,
        AmmoType::Misl,
    ];
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Card {
    Bluecard,
    Yellowcard,
    Redcard,
    Blueskull,
    Yellowskull,
    Redskull,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum KeyColor {
    Blue,
    Yellow,
    Red,
}

pub const VIEW_HEIGHT: Fixed = Fixed::from_int(41);

/// Lets the arrays with one slot per variant be indexed by the enum itself.
macro_rules! index_by_enum {
    ($e:ident, $len:literal) => {
        impl<T> core::ops::Index<$e> for [T; $len] {
            type Output = T;
            fn index(&self, i: $e) -> &T {
                &self[i as usize]
            }
        }
        impl<T> core::ops::IndexMut<$e> for [T; $len] {
            fn index_mut(&mut self, i: $e) -> &mut T {
                &mut self[i as usize]
            }
        }
    };
}

index_by_enum!(WeaponType, 9);

index_by_enum!(PowerType, 6);

index_by_enum!(Card, 6);

index_by_enum!(AmmoType, 4);

index_by_enum!(PlayerSpriteSlot, 2);

pub const AMMO_COUNT: usize = 4;
pub const WEAPON_COUNT: usize = 9;
pub const CARD_COUNT: usize = 6;
