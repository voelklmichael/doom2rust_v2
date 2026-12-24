//! Shared types and constants.
pub use crate::math::fixed::Angle;
pub use crate::math::fixed::{FRACBITS, FRACUNIT, Fixed};
pub use crate::math::geometry::{Bounds, Divline};
use crate::play::monsters::Heading;
use crate::render::draw::Light;
use alloc::borrow::Cow;
use serde::{Deserialize, Serialize};
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub enum WeaponType {
    Fist = 0,
    Pistol = 1,
    Shotgun = 2,
    Chaingun = 3,
    Missile = 4,
    Plasma = 5,
    Bfg = 6,
    Chainsaw = 7,
    Supershotgun = 8,
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum PowerType {
    Invulnerability = 0,
    Strength = 1,
    Invisibility = 2,
    Ironfeet = 3,
    Allmap = 4,
    Infrared = 5,
}
/// An input event. Keys are Doom key codes (`KEY_*`, or the ASCII code of a letter or digit).
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Event {
    /// `typed` is the character the key produces, with shift applied.
    KeyDown {
        key: u8,
        typed: u8,
    },
    KeyUp {
        key: u8,
    },
    #[allow(dead_code)] // no front end reports it yet
    Mouse {
        buttons: u32,
        dx: i32,
        dy: i32,
    },
    #[allow(dead_code)] // no front end reports it yet
    Joystick {
        buttons: u32,
        x: i32,
        y: i32,
        strafe: i32,
    },
    #[allow(dead_code)] // no front end reports it yet
    /// The window was closed.
    Quit,
}
pub use crate::play::info::{MobjInfo, MobjKind, SpriteNum, StateId};
pub use crate::play::level::{LineRef, SectorRef, SegRef, SideRef, SubsectorRef, VertexRef};
pub use crate::play::roster::PlayerRef;
pub use crate::play::thinkers::{MobjRef, SpecialRef};
pub use crate::sound::list::{Music, Sfx};
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct MapThing {
    pub x: i16,
    pub y: i16,
    pub angle: i32,
    pub kind: i32,
    pub options: i32,
}
impl MapThing {
    pub const NONE: MapThing = MapThing {
        x: 0,
        y: 0,
        angle: 0,
        kind: 0,
        options: 0,
    };
}
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct Mobj {
    /// Set by `remove_mobj`; `run_thinkers` takes it out of the thinker list.
    #[serde(skip)]
    pub removed: bool,
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    #[serde(skip)]
    pub snext: Option<MobjRef>,
    #[serde(skip)]
    pub sprev: Option<MobjRef>,
    pub angle: Angle,
    pub sprite: SpriteNum,
    pub frame: i32,
    #[serde(skip)]
    pub bnext: Option<MobjRef>,
    #[serde(skip)]
    pub bprev: Option<MobjRef>,
    #[serde(skip)]
    pub subsector: SubsectorRef,
    pub floor_z: Fixed,
    pub ceiling_z: Fixed,
    pub radius: Fixed,
    pub height: Fixed,
    pub mom_x: Fixed,
    pub mom_y: Fixed,
    pub mom_z: Fixed,
    pub kind: MobjKind,
    pub tics: i32,
    /// None once the mobj is removed.
    pub state: Option<StateId>,
    pub flags: MobjFlags,
    pub health: i32,
    /// Where a monster walks, if it does.
    pub move_dir: Option<Heading>,
    pub move_count: i32,
    #[serde(skip)]
    pub target: Option<MobjRef>,
    pub reaction_time: i32,
    pub threshold: i32,
    /// Whose body this is.
    pub player: Option<PlayerRef>,
    pub last_look: usize,
    pub spawn_point: MapThing,
    #[serde(skip)]
    pub tracer: Option<MobjRef>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Player {
    /// The player's body, none until it is spawned. See `mobj`.
    #[serde(skip)]
    pub mo: Option<MobjRef>,
    pub player_state: PlayerState,
    pub cmd: Ticcmd,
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
    /// The light in which the player sees everything, because of a power.
    pub fixed_light: Option<Light>,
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
    pub const fn zeroed() -> Self {
        Player {
            mo: None,
            player_state: PlayerState::Live,
            cmd: Ticcmd {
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
            fixed_light: None,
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
#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct Ticcmd {
    pub forward_move: i8,
    pub side_move: i8,
    pub angle_turn: i16,
    pub chat_char: u8,
    pub buttons: u8,
    pub consistency: u8,
}
impl Ticcmd {
    pub const fn zeroed() -> Self {
        Self {
            forward_move: 0,
            side_move: 0,
            angle_turn: 0,
            chat_char: 0,
            buttons: 0,
            consistency: 0,
        }
    }
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub enum PlayerState {
    Live = 0,
    Dead = 1,
    Reborn = 2,
}
#[derive(Copy, Clone, Default)]
pub struct Line {
    pub v1: VertexRef,
    pub v2: VertexRef,
    pub dx: Fixed,
    pub dy: Fixed,
    pub flags: LineFlags,
    pub special: LineSpecial,
    pub tag: i32,
    /// Front and back side.
    pub sides: [Option<usize>; 2],
    pub bounds: Bounds,
    pub slope: Slope,
    pub front_sector: SectorRef,
    /// None for a one-sided line.
    pub back_sector: Option<SectorRef>,
    pub valid_count: i32,
}
bitflags::bitflags! {
    /// What a thing is and does.
    #[derive(Copy, Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
    pub struct MobjFlags: i32 {
        const SPECIAL = 1;
        const SOLID = 2;
        const SHOOTABLE = 4;
        const NOSECTOR = 8;
        const NOBLOCKMAP = 16;
        const AMBUSH = 32;
        const JUSTHIT = 64;
        const JUSTATTACKED = 128;
        const SPAWNCEILING = 256;
        const NOGRAVITY = 512;
        const DROPOFF = 1024;
        const PICKUP = 2048;
        const NOCLIP = 4096;
        const FLOAT = 16384;
        const TELEPORT = 32768;
        const MISSILE = 65536;
        const DROPPED = 131072;
        const SHADOW = 262144;
        const NOBLOOD = 524288;
        const CORPSE = 1048576;
        const INFLOAT = 2097152;
        const COUNTKILL = 4194304;
        const COUNTITEM = 8388608;
        const SKULLFLY = 16777216;
        const NOTDMATCH = 33554432;
        const TRANSLATION = 201326592;
    }
}
bitflags::bitflags! {
    /// Attributes of a map line.
    #[derive(Copy, Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
    pub struct LineFlags: i32 {
        const BLOCKING = 1;
        const BLOCKMONSTERS = 2;
        const TWOSIDED = 4;
        const DONTPEGTOP = 8;
        const DONTPEGBOTTOM = 16;
        const SECRET = 32;
        const SOUNDBLOCK = 64;
        const DONTDRAW = 128;
        const MAPPED = 256;
    }
}
bitflags::bitflags! {
    /// A player's cheats.
    #[derive(Copy, Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
    pub struct CheatFlags: i32 {
        const NOCLIP = 1;
        const GODMODE = 2;
        const NOMOMENTUM = 4;
    }
}
/// What a line does: W walk over, S switch, G shoot, D door; 1 once, R repeatable. Maps may hold other numbers, which do nothing or are rejected where used.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct LineSpecial(pub i32);
impl LineSpecial {
    pub const NONE: Self = Self(0);
    pub const DR_DOOR: Self = Self(1);
    pub const W1_DOOR_OPEN: Self = Self(2);
    pub const W1_DOOR_CLOSE: Self = Self(3);
    pub const W1_DOOR_NORMAL: Self = Self(4);
    pub const W1_FLOOR_RAISE: Self = Self(5);
    pub const W1_CEILING_FAST_CRUSH_AND_RAISE: Self = Self(6);
    pub const S1_STAIRS_BUILD_8: Self = Self(7);
    pub const W1_STAIRS_BUILD_8: Self = Self(8);
    pub const S1_DONUT: Self = Self(9);
    pub const W1_PLAT_DOWN_WAIT_UP_STAY: Self = Self(10);
    pub const S1_EXIT: Self = Self(11);
    pub const W1_LIGHTS_ON: Self = Self(12);
    pub const W1_LIGHTS_TO_255: Self = Self(13);
    pub const S1_PLAT_RAISE_AND_CHANGE_32: Self = Self(14);
    pub const S1_PLAT_RAISE_AND_CHANGE_24: Self = Self(15);
    pub const W1_DOOR_CLOSE_30_THEN_OPEN: Self = Self(16);
    pub const W1_LIGHTS_STROBE: Self = Self(17);
    pub const S1_FLOOR_RAISE_TO_NEAREST: Self = Self(18);
    pub const W1_FLOOR_LOWER: Self = Self(19);
    pub const S1_PLAT_RAISE_TO_NEAREST_AND_CHANGE: Self = Self(20);
    pub const S1_PLAT_DOWN_WAIT_UP_STAY: Self = Self(21);
    pub const W1_PLAT_RAISE_TO_NEAREST_AND_CHANGE: Self = Self(22);
    pub const S1_FLOOR_LOWER_TO_LOWEST: Self = Self(23);
    pub const G1_FLOOR_RAISE: Self = Self(24);
    pub const W1_CEILING_CRUSH_AND_RAISE: Self = Self(25);
    pub const DR_DOOR_BLUE_KEY: Self = Self(26);
    pub const DR_DOOR_YELLOW_KEY: Self = Self(27);
    pub const DR_DOOR_RED_KEY: Self = Self(28);
    pub const S1_DOOR_NORMAL: Self = Self(29);
    pub const W1_FLOOR_RAISE_TO_TEXTURE: Self = Self(30);
    pub const D1_DOOR_OPEN: Self = Self(31);
    pub const D1_DOOR_OPEN_BLUE_KEY: Self = Self(32);
    pub const D1_DOOR_OPEN_RED_KEY: Self = Self(33);
    pub const D1_DOOR_OPEN_YELLOW_KEY: Self = Self(34);
    pub const W1_LIGHTS_TO_35: Self = Self(35);
    pub const W1_FLOOR_TURBO_LOWER: Self = Self(36);
    pub const W1_FLOOR_LOWER_AND_CHANGE: Self = Self(37);
    pub const W1_FLOOR_LOWER_TO_LOWEST: Self = Self(38);
    pub const W1_TELEPORT: Self = Self(39);
    pub const W1_CEILING_RAISE_FLOOR_LOWER: Self = Self(40);
    pub const S1_CEILING_LOWER_TO_FLOOR: Self = Self(41);
    pub const SR_DOOR_CLOSE: Self = Self(42);
    pub const SR_CEILING_LOWER_TO_FLOOR: Self = Self(43);
    pub const W1_CEILING_LOWER_AND_CRUSH: Self = Self(44);
    pub const SR_FLOOR_LOWER: Self = Self(45);
    pub const GR_DOOR_OPEN: Self = Self(46);
    pub const G1_PLAT_RAISE_TO_NEAREST_AND_CHANGE: Self = Self(47);
    pub const SCROLL_LEFT: Self = Self(48);
    pub const S1_CEILING_CRUSH_AND_RAISE: Self = Self(49);
    pub const S1_DOOR_CLOSE: Self = Self(50);
    pub const S1_SECRET_EXIT: Self = Self(51);
    pub const W1_EXIT: Self = Self(52);
    pub const W1_PLAT_PERPETUAL_RAISE: Self = Self(53);
    pub const W1_PLAT_STOP: Self = Self(54);
    pub const S1_FLOOR_RAISE_CRUSH: Self = Self(55);
    pub const W1_FLOOR_RAISE_CRUSH: Self = Self(56);
    pub const W1_CRUSHER_STOP: Self = Self(57);
    pub const W1_FLOOR_RAISE_24: Self = Self(58);
    pub const W1_FLOOR_RAISE_24_AND_CHANGE: Self = Self(59);
    pub const SR_FLOOR_LOWER_TO_LOWEST: Self = Self(60);
    pub const SR_DOOR_OPEN: Self = Self(61);
    pub const SR_PLAT_DOWN_WAIT_UP_STAY: Self = Self(62);
    pub const SR_DOOR_NORMAL: Self = Self(63);
    pub const SR_FLOOR_RAISE: Self = Self(64);
    pub const SR_FLOOR_RAISE_CRUSH: Self = Self(65);
    pub const SR_PLAT_RAISE_AND_CHANGE_24: Self = Self(66);
    pub const SR_PLAT_RAISE_AND_CHANGE_32: Self = Self(67);
    pub const SR_PLAT_RAISE_TO_NEAREST_AND_CHANGE: Self = Self(68);
    pub const SR_FLOOR_RAISE_TO_NEAREST: Self = Self(69);
    pub const SR_FLOOR_TURBO_LOWER: Self = Self(70);
    pub const S1_FLOOR_TURBO_LOWER: Self = Self(71);
    pub const WR_CEILING_LOWER_AND_CRUSH: Self = Self(72);
    pub const WR_CEILING_CRUSH_AND_RAISE: Self = Self(73);
    pub const WR_CRUSHER_STOP: Self = Self(74);
    pub const WR_DOOR_CLOSE: Self = Self(75);
    pub const WR_DOOR_CLOSE_30_THEN_OPEN: Self = Self(76);
    pub const WR_CEILING_FAST_CRUSH_AND_RAISE: Self = Self(77);
    pub const WR_LIGHTS_TO_35: Self = Self(79);
    pub const WR_LIGHTS_ON: Self = Self(80);
    pub const WR_LIGHTS_TO_255: Self = Self(81);
    pub const WR_FLOOR_LOWER_TO_LOWEST: Self = Self(82);
    pub const WR_FLOOR_LOWER: Self = Self(83);
    pub const WR_FLOOR_LOWER_AND_CHANGE: Self = Self(84);
    pub const WR_DOOR_OPEN: Self = Self(86);
    pub const WR_PLAT_PERPETUAL_RAISE: Self = Self(87);
    pub const WR_PLAT_DOWN_WAIT_UP_STAY: Self = Self(88);
    pub const WR_PLAT_STOP: Self = Self(89);
    pub const WR_DOOR_NORMAL: Self = Self(90);
    pub const WR_FLOOR_RAISE: Self = Self(91);
    pub const WR_FLOOR_RAISE_24: Self = Self(92);
    pub const WR_FLOOR_RAISE_24_AND_CHANGE: Self = Self(93);
    pub const WR_FLOOR_RAISE_CRUSH: Self = Self(94);
    pub const WR_PLAT_RAISE_TO_NEAREST_AND_CHANGE: Self = Self(95);
    pub const WR_FLOOR_RAISE_TO_TEXTURE: Self = Self(96);
    pub const WR_TELEPORT: Self = Self(97);
    pub const WR_FLOOR_TURBO_LOWER: Self = Self(98);
    pub const SR_BLAZE_OPEN_BLUE_KEY: Self = Self(99);
    pub const W1_STAIRS_TURBO_16: Self = Self(100);
    pub const S1_FLOOR_RAISE: Self = Self(101);
    pub const S1_FLOOR_LOWER: Self = Self(102);
    pub const S1_DOOR_OPEN: Self = Self(103);
    pub const W1_LIGHTS_OFF: Self = Self(104);
    pub const WR_DOOR_BLAZE_RAISE: Self = Self(105);
    pub const WR_DOOR_BLAZE_OPEN: Self = Self(106);
    pub const WR_DOOR_BLAZE_CLOSE: Self = Self(107);
    pub const W1_DOOR_BLAZE_RAISE: Self = Self(108);
    pub const W1_DOOR_BLAZE_OPEN: Self = Self(109);
    pub const W1_DOOR_BLAZE_CLOSE: Self = Self(110);
    pub const S1_DOOR_BLAZE_RAISE: Self = Self(111);
    pub const S1_DOOR_BLAZE_OPEN: Self = Self(112);
    pub const S1_DOOR_BLAZE_CLOSE: Self = Self(113);
    pub const SR_DOOR_BLAZE_RAISE: Self = Self(114);
    pub const SR_DOOR_BLAZE_OPEN: Self = Self(115);
    pub const SR_DOOR_BLAZE_CLOSE: Self = Self(116);
    pub const DR_BLAZE_DOOR: Self = Self(117);
    pub const D1_BLAZE_DOOR_OPEN: Self = Self(118);
    pub const W1_FLOOR_RAISE_TO_NEAREST: Self = Self(119);
    pub const WR_PLAT_BLAZE_DWUS: Self = Self(120);
    pub const W1_PLAT_BLAZE_DWUS: Self = Self(121);
    pub const S1_PLAT_BLAZE_DWUS: Self = Self(122);
    pub const SR_PLAT_BLAZE_DWUS: Self = Self(123);
    pub const W1_SECRET_EXIT: Self = Self(124);
    pub const W1_MONSTER_TELEPORT: Self = Self(125);
    pub const WR_MONSTER_TELEPORT: Self = Self(126);
    pub const S1_STAIRS_TURBO_16: Self = Self(127);
    pub const WR_FLOOR_RAISE_TO_NEAREST: Self = Self(128);
    pub const WR_FLOOR_RAISE_TURBO: Self = Self(129);
    pub const W1_FLOOR_RAISE_TURBO: Self = Self(130);
    pub const S1_FLOOR_RAISE_TURBO: Self = Self(131);
    pub const SR_FLOOR_RAISE_TURBO: Self = Self(132);
    pub const S1_BLAZE_OPEN_BLUE_KEY: Self = Self(133);
    pub const SR_BLAZE_OPEN_RED_KEY: Self = Self(134);
    pub const S1_BLAZE_OPEN_RED_KEY: Self = Self(135);
    pub const SR_BLAZE_OPEN_YELLOW_KEY: Self = Self(136);
    pub const S1_BLAZE_OPEN_YELLOW_KEY: Self = Self(137);
    pub const SR_LIGHTS_TO_255: Self = Self(138);
    pub const SR_LIGHTS_TO_35: Self = Self(139);
    pub const S1_FLOOR_RAISE_512: Self = Self(140);
    pub const W1_CEILING_SILENT_CRUSH_AND_RAISE: Self = Self(141);
}
/// What a sector does. Maps may hold other numbers, which do nothing or are rejected where used.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct SectorSpecial(pub i32);
impl SectorSpecial {
    pub const NONE: Self = Self(0);
    pub const LIGHT_BLINK_RANDOM: Self = Self(1);
    pub const STROBE_FAST: Self = Self(2);
    pub const STROBE_SLOW: Self = Self(3);
    pub const STROBE_FAST_DAMAGE_20: Self = Self(4);
    pub const DAMAGE_10: Self = Self(5);
    pub const DAMAGE_5: Self = Self(7);
    pub const GLOW: Self = Self(8);
    pub const SECRET: Self = Self(9);
    pub const DOOR_CLOSE_IN_30S: Self = Self(10);
    pub const DAMAGE_20_AND_EXIT: Self = Self(11);
    pub const STROBE_SLOW_SYNC: Self = Self(12);
    pub const STROBE_FAST_SYNC: Self = Self(13);
    pub const DOOR_RAISE_IN_5MIN: Self = Self(14);
    pub const DAMAGE_20: Self = Self(16);
    pub const FIRE_FLICKER: Self = Self(17);
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub enum Slope {
    #[default]
    Horizontal = 0,
    Vertical = 1,
    Positive = 2,
    Negative = 3,
}
impl Line {
    /// Index of the front (0) or back (1) side, which must exist.
    pub fn side(&self, i: usize) -> usize {
        self.sides[i].expect("line has no such side")
    }
}
pub const MAXPLAYERS: usize = 4;
pub const ANGLETOFINESHIFT: i32 = 19;
pub const SCREENWIDTH: i32 = 320;
pub const SCREENHEIGHT: i32 = 200;
pub const MAPBLOCKUNITS: i32 = 128;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum AmmoType {
    Clip = 0,
    Shell = 1,
    Cell = 2,
    Misl = 3,
}
impl AmmoType {
    pub const ALL: [AmmoType; 4] = [
        AmmoType::Clip,
        AmmoType::Shell,
        AmmoType::Cell,
        AmmoType::Misl,
    ];
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum GameMission {
    Doom = 0,
    Doom2 = 1,
    PackTnt = 2,
    PackPlut = 3,
    PackChex = 4,
    PackHacx = 5,
}
impl GameMission {
    /// Chex Quest plays as Doom, Hacx as Doom II.
    pub fn base(self) -> Self {
        match self {
            Self::PackChex => Self::Doom,
            Self::PackHacx => Self::Doom2,
            other => other,
        }
    }
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum GameMode {
    Shareware = 0,
    Registered = 1,
    Commercial = 2,
    Retail = 3,
}
pub const BT_WEAPONSHIFT: u8 = 3;
pub const BT_CHANGE: u8 = 4;
pub const BT_SPECIAL: u8 = 128;
pub const BT_USE: u8 = 2;
pub const BT_ATTACK: u8 = 1;
pub const BACKUPTICS: i32 = 128;
pub const TICRATE: i32 = 35;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum GameVersion {
    Doom1_666 = 1,
    Doom1_7 = 2,
    Doom1_8 = 3,
    Doom1_9 = 4,
    Hacx = 5,
    Ultimate = 6,
    Final = 7,
    Final2 = 8,
    Chex = 9,
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub enum Skill {
    Baby = 0,
    Easy = 1,
    Medium = 2,
    Hard = 3,
    Nightmare = 4,
}
impl Skill {
    pub const ALL: [Skill; 5] = [
        Skill::Baby,
        Skill::Easy,
        Skill::Medium,
        Skill::Hard,
        Skill::Nightmare,
    ];
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
/// What the game is showing. The oracle hashes the numbers.
pub enum GameStateKind {
    Level = 0,
    Intermission = 1,
    Finale = 2,
    Demoscreen = 3,
}
pub const ANG90: Angle = Angle(0x40000000);
pub const ANG270: Angle = Angle(0xc0000000);
pub type Pixel = u32;
pub const DOOMGENERIC_RESX: i32 = 640;
pub const DOOMGENERIC_RESY: i32 = 400;
pub const KEY_ENTER: u8 = 13;
pub const KEY_BACKSPACE: u8 = 0x7f;
pub const KEY_RIGHTARROW: u8 = 0xae;
pub const KEY_LEFTARROW: u8 = 0xac;
pub const KEY_UPARROW: u8 = 0xad;
pub const KEY_DOWNARROW: u8 = 0xaf;
pub const KEY_STRAFE_L: u8 = 0xa0;
pub const KEY_STRAFE_R: u8 = 0xa1;
pub const KEY_USE: u8 = 0xa2;
pub const KEY_FIRE: u8 = 0xa3;
pub const KEY_ESCAPE: u8 = 27;
pub const KEY_TAB: u8 = 9;
pub const KEY_F1: u8 = 0x80 + 0x3b;
pub const KEY_F2: u8 = 0x80 + 0x3c;
pub const KEY_F3: u8 = 0x80 + 0x3d;
pub const KEY_F4: u8 = 0x80 + 0x3e;
pub const KEY_F5: u8 = 0x80 + 0x3f;
pub const KEY_F6: u8 = 0x80 + 0x40;
pub const KEY_F7: u8 = 0x80 + 0x41;
pub const KEY_F8: u8 = 0x80 + 0x42;
pub const KEY_F9: u8 = 0x80 + 0x43;
pub const KEY_F10: u8 = 0x80 + 0x44;
pub const KEY_F11: u8 = 0x80 + 0x57;
pub const KEY_F12: u8 = 0x80 + 0x58;
pub const KEY_RSHIFT: u8 = 0x80 + 0x36;
pub const KEY_RCTRL: u8 = 0x80 + 0x1d;
pub const KEY_RALT: u8 = 0x80 + 0x38;
pub const MF_TRANSSHIFT: i32 = 26;
pub const ANG45: Angle = Angle(0x20000000);
pub const KEY_PAUSE: u8 = 0xff;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Card {
    Bluecard = 0,
    Yellowcard = 1,
    Redcard = 2,
    Blueskull = 3,
    Yellowskull = 4,
    Redskull = 5,
}
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum KeyColor {
    Blue,
    Yellow,
    Red,
}
#[derive(
    Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Serialize, Deserialize,
)]
pub enum CeilingKind {
    #[default]
    LowerToFloor = 0,
    RaiseToHighest = 1,
    LowerAndCrush = 2,
    CrushAndRaise = 3,
    FastCrushAndRaise = 4,
    SilentCrushAndRaise = 5,
}
/// Which way a moving floor, ceiling, door or glowing light is going.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Direction {
    Down,
    /// A ceiling in stasis, or a door waiting at the top.
    #[default]
    Still,
    Up,
    /// Only doors: waiting for the first time before opening.
    InitialWait,
}
/// The surface of a sector that a mover moves.
#[derive(Copy, Clone)]
pub enum Plane {
    Floor,
    Ceiling,
}
#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct Ceiling {
    pub kind: CeilingKind,
    pub sector: SectorRef,
    pub bottom_height: Fixed,
    pub top_height: Fixed,
    pub speed: Fixed,
    pub crush: bool,
    pub direction: Direction,
    pub tag: i32,
    pub old_direction: Direction,
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum ResultKind {
    Moved = 0,
    Crushed = 1,
    Pastdest = 2,
}
#[derive(
    Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Serialize, Deserialize,
)]
pub enum PlatKind {
    #[default]
    Up = 0,
    Down = 1,
    Waiting = 2,
    InStasis = 3,
}
#[derive(
    Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Serialize, Deserialize,
)]
pub enum PlatAction {
    #[default]
    PerpetualRaise = 0,
    DownWaitUpStay = 1,
    RaiseAndChange = 2,
    RaiseToNearestAndChange = 3,
    BlazeDwus = 4,
}
#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct Plat {
    pub sector: SectorRef,
    pub speed: Fixed,
    pub low: Fixed,
    pub high: Fixed,
    pub wait: i32,
    pub count: i32,
    pub status: PlatKind,
    pub old_status: PlatKind,
    pub crush: bool,
    pub tag: i32,
    pub kind: PlatAction,
}
#[derive(
    Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Serialize, Deserialize,
)]
pub enum DoorKind {
    #[default]
    Normal = 0,
    Close30thenOpen = 1,
    Close = 2,
    Open = 3,
    RaiseIn5mins = 4,
    BlazeRaise = 5,
    BlazeOpen = 6,
    BlazeClose = 7,
}
#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct Door {
    pub kind: DoorKind,
    pub sector: SectorRef,
    pub top_height: Fixed,
    pub speed: Fixed,
    pub direction: Direction,
    pub top_wait: i32,
    pub countdown: i32,
}
#[derive(
    Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Serialize, Deserialize,
)]
pub enum FloorKind {
    #[default]
    LowerFloor = 0,
    LowerFloorToLowest = 1,
    TurboLower = 2,
    RaiseFloor = 3,
    RaiseFloorToNearest = 4,
    RaiseToTexture = 5,
    LowerAndChange = 6,
    RaiseFloor24 = 7,
    RaiseFloor24andChange = 8,
    RaiseFloorCrush = 9,
    RaiseFloorTurbo = 10,
    DonutRaise = 11,
    RaiseFloor512 = 12,
}
pub const ANG180: Angle = Angle(0x80000000);
pub const MAPBLOCKSHIFT: i32 = FRACBITS + 7;
pub const MELEERANGE: Fixed = Fixed::from_int(64);
pub const MISSILERANGE: Fixed = Fixed::from_int(32 * 64);
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Stair {
    Build8 = 0,
    Turbo16 = 1,
}
#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct FloorMover {
    pub kind: FloorKind,
    pub crush: bool,
    pub sector: SectorRef,
    pub direction: Direction,
    pub new_special: SectorSpecial,
    pub texture: usize,
    pub target_height: Fixed,
    pub speed: Fixed,
}
#[derive(Copy, Clone)]
pub struct Fireflicker {
    pub sector: SectorRef,
    pub count: i32,
    pub max_light: i32,
    pub min_light: i32,
}
#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct LightFlash {
    pub sector: SectorRef,
    pub count: i32,
    pub max_light: i32,
    pub min_light: i32,
    pub max_time: i32,
    pub min_time: i32,
}
#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct Strobe {
    pub sector: SectorRef,
    pub count: i32,
    pub min_light: i32,
    pub max_light: i32,
    pub dark_time: i32,
    pub bright_time: i32,
}
#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct Glow {
    pub sector: SectorRef,
    pub min_light: i32,
    pub max_light: i32,
    pub direction: Direction,
}
#[derive(Copy, Clone)]
pub struct Intercept {
    pub frac: Fixed,
    pub target: InterceptTarget,
}
/// What a trace crosses.
#[derive(Copy, Clone)]
pub enum InterceptTarget {
    Line(LineRef),
    Thing(MobjRef),
}
pub const VIEWHEIGHT: Fixed = Fixed::from_int(41);
pub const FINEANGLES: i32 = 8192;
pub const FINEMASK: i32 = FINEANGLES - 1;
#[derive(Copy, Clone, Default)]
pub struct Node {
    /// The line that parts the map.
    pub line: Divline,
    /// Around what is in front of the line and behind it.
    pub bounds: [Bounds; 2],
    pub children: [usize; 2],
}
pub const NF_SUBSECTOR: usize = 0x8000;
pub const ST_HEIGHT: i32 = 32;
pub const ST_Y: i32 = SCREENHEIGHT - ST_HEIGHT;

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
