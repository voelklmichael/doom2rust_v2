//! Shared type definitions and Doom domain aliases (Fixed, Angle, byte, ...).
pub use crate::fixed::Angle;
pub use crate::fixed::{Fixed, FRACBITS, FRACUNIT};
use crate::game::GameState;
use serde::{Deserialize, Serialize};
pub type Byte = u8;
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
    Count = 9,
    Nochange = 10,
}
impl WeaponType {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => WeaponType::Fist,
            1 => WeaponType::Pistol,
            2 => WeaponType::Shotgun,
            3 => WeaponType::Chaingun,
            4 => WeaponType::Missile,
            5 => WeaponType::Plasma,
            6 => WeaponType::Bfg,
            7 => WeaponType::Chainsaw,
            8 => WeaponType::Supershotgun,
            9 => WeaponType::Count,
            10 => WeaponType::Nochange,
            _ => panic!("invalid weapontype_t: {}", v),
        }
    }
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum PowerType {
    Invulnerability = 0,
    Strength = 1,
    Invisibility = 2,
    Ironfeet = 3,
    Allmap = 4,
    Infrared = 5,
    Count = 6,
}
impl PowerType {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => PowerType::Invulnerability,
            1 => PowerType::Strength,
            2 => PowerType::Invisibility,
            3 => PowerType::Ironfeet,
            4 => PowerType::Allmap,
            5 => PowerType::Infrared,
            6 => PowerType::Count,
            _ => panic!("invalid powertype_t: {}", v),
        }
    }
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
    /// The window was closed.
    Quit,
    /// The automap opened (tells the status bar).
    AutomapEntered,
}
#[derive(Copy, Clone)]
pub struct Cheatseq {
    pub sequence: [u8; 25],
    pub sequence_len: usize,
    pub parameter_chars: i32,
    pub chars_read: usize,
    pub param_chars_read: i32,
    pub parameter_buf: [u8; 5],
}

pub use crate::g_game::PlayerRef;
pub use crate::info::{InfoRef, StateRef};
pub use crate::p_setup::{LineRef, SectorRef, SegRef, SideRef, SubsectorRef, VertexRef};
pub use crate::p_tick::{MobjRef, SpecialRef};
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct Mapthing {
    pub x: i16,
    pub y: i16,
    pub angle: i32,
    pub type_0: i32,
    pub options: i32,
}
/// Sprite names, in the order of `SPRNAMES`.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum SpriteNum {
    #[default]
    Troo,
    Shtg,
    Pung,
    Pisg,
    Pisf,
    Shtf,
    Sht2,
    Chgg,
    Chgf,
    Misg,
    Misf,
    Sawg,
    Plsg,
    Plsf,
    Bfgg,
    Bfgf,
    Blud,
    Puff,
    Bal1,
    Bal2,
    Plss,
    Plse,
    Misl,
    Bfs1,
    Bfe1,
    Bfe2,
    Tfog,
    Ifog,
    Play,
    Poss,
    Spos,
    Vile,
    Fire,
    Fatb,
    Fbxp,
    Skel,
    Manf,
    Fatt,
    Cpos,
    Sarg,
    Head,
    Bal7,
    Boss,
    Bos2,
    Skul,
    Spid,
    Bspi,
    Apls,
    Apbx,
    Cybr,
    Pain,
    Sswv,
    Keen,
    Bbrn,
    Bosf,
    Arm1,
    Arm2,
    Bar1,
    Bexp,
    Fcan,
    Bon1,
    Bon2,
    Bkey,
    Rkey,
    Ykey,
    Bsku,
    Rsku,
    Ysku,
    Stim,
    Medi,
    Soul,
    Pinv,
    Pstr,
    Pins,
    Mega,
    Suit,
    Pmap,
    Pvis,
    Clip,
    Ammo,
    Rock,
    Brok,
    Cell,
    Celp,
    Shel,
    Sbox,
    Bpak,
    Bfug,
    Mgun,
    Csaw,
    Laun,
    Plas,
    Shot,
    Sgn2,
    Colu,
    Smt2,
    Gor1,
    Pol2,
    Pol5,
    Pol4,
    Pol3,
    Pol1,
    Pol6,
    Gor2,
    Gor3,
    Gor4,
    Gor5,
    Smit,
    Col1,
    Col2,
    Col3,
    Col4,
    Cand,
    Cbra,
    Col6,
    Tre1,
    Tre2,
    Elec,
    Ceye,
    Fsku,
    Col5,
    Tblu,
    Tgrn,
    Tred,
    Smbt,
    Smgt,
    Smrt,
    Hdb1,
    Hdb2,
    Hdb3,
    Hdb4,
    Hdb5,
    Hdb6,
    Pob1,
    Pob2,
    Brs1,
    Tlmp,
    Tlp2,
}
pub type StateId = usize;
pub const S_GIBS: StateId = 895;
pub const S_SARG_PAIN2: StateId = 489;
pub const S_SARG_RUN1: StateId = 477;
pub const S_PLAY_ATK1: StateId = 154;
pub const S_PLAY_RUN1: StateId = 150;
pub const S_PLAY: StateId = 149;
pub const S_PUFF3: StateId = 95;
pub const S_BLOOD3: StateId = 92;
pub const S_BLOOD2: StateId = 91;
pub const S_BFGUP: StateId = 83;
pub const S_BFGDOWN: StateId = 82;
pub const S_BFG: StateId = 81;
pub const S_PLASMAUP: StateId = 76;
pub const S_PLASMADOWN: StateId = 75;
pub const S_PLASMA: StateId = 74;
pub const S_SAWUP: StateId = 70;
pub const S_SAWDOWN: StateId = 69;
pub const S_SAW: StateId = 67;
pub const S_MISSILEUP: StateId = 59;
pub const S_MISSILEDOWN: StateId = 58;
pub const S_MISSILE: StateId = 57;
pub const S_CHAIN1: StateId = 52;
pub const S_CHAINUP: StateId = 51;
pub const S_CHAINDOWN: StateId = 50;
pub const S_CHAIN: StateId = 49;
pub const S_DSGUNUP: StateId = 34;
pub const S_DSGUNDOWN: StateId = 33;
pub const S_DSGUN: StateId = 32;
pub const S_SGUNUP: StateId = 20;
pub const S_SGUNDOWN: StateId = 19;
pub const S_SGUN: StateId = 18;
pub const S_PISTOLUP: StateId = 12;
pub const S_PISTOLDOWN: StateId = 11;
pub const S_PISTOL: StateId = 10;
pub const S_PUNCHUP: StateId = 4;
pub const S_PUNCHDOWN: StateId = 3;
pub const S_PUNCH: StateId = 2;
pub const S_NULL: StateId = 0;
#[derive(Copy, Clone)]
pub struct State {
    pub sprite: SpriteNum,
    pub frame: i32,
    pub tics: i32,
    pub action: crate::action::Action,
    pub nextstate: StateId,
    pub misc1: i32,
    pub misc2: i32,
}
/// Kinds of things.
#[allow(dead_code)] // many kinds only appear in the info table
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub enum MobjKind {
    #[default]
    Player,
    Possessed,
    Shotguy,
    Vile,
    Fire,
    Undead,
    Tracer,
    Smoke,
    Fatso,
    Fatshot,
    Chainguy,
    Troop,
    Sergeant,
    Shadows,
    Head,
    Bruiser,
    Bruisershot,
    Knight,
    Skull,
    Spider,
    Baby,
    Cyborg,
    Pain,
    Wolfss,
    Keen,
    Bossbrain,
    Bossspit,
    Bosstarget,
    Spawnshot,
    Spawnfire,
    Barrel,
    Troopshot,
    Headshot,
    Rocket,
    Plasma,
    Bfg,
    Arachplaz,
    Puff,
    Blood,
    Tfog,
    Ifog,
    Teleportman,
    Extrabfg,
    Misc0,
    Misc1,
    Misc2,
    Misc3,
    Misc4,
    Misc5,
    Misc6,
    Misc7,
    Misc8,
    Misc9,
    Misc10,
    Misc11,
    Misc12,
    Inv,
    Misc13,
    Ins,
    Misc14,
    Misc15,
    Misc16,
    Mega,
    Clip,
    Misc17,
    Misc18,
    Misc19,
    Misc20,
    Misc21,
    Misc22,
    Misc23,
    Misc24,
    Misc25,
    Chaingun,
    Misc26,
    Misc27,
    Misc28,
    Shotgun,
    Supershotgun,
    Misc29,
    Misc30,
    Misc31,
    Misc32,
    Misc33,
    Misc34,
    Misc35,
    Misc36,
    Misc37,
    Misc38,
    Misc39,
    Misc40,
    Misc41,
    Misc42,
    Misc43,
    Misc44,
    Misc45,
    Misc46,
    Misc47,
    Misc48,
    Misc49,
    Misc50,
    Misc51,
    Misc52,
    Misc53,
    Misc54,
    Misc55,
    Misc56,
    Misc57,
    Misc58,
    Misc59,
    Misc60,
    Misc61,
    Misc62,
    Misc63,
    Misc64,
    Misc65,
    Misc66,
    Misc67,
    Misc68,
    Misc69,
    Misc70,
    Misc71,
    Misc72,
    Misc73,
    Misc74,
    Misc75,
    Misc76,
    Misc77,
    Misc78,
    Misc79,
    Misc80,
    Misc81,
    Misc82,
    Misc83,
    Misc84,
    Misc85,
    Misc86,
}
impl MobjKind {
    /// All kinds in table order.
    pub const ALL: [MobjKind; NUMMOBJTYPES] = [
        MobjKind::Player,
        MobjKind::Possessed,
        MobjKind::Shotguy,
        MobjKind::Vile,
        MobjKind::Fire,
        MobjKind::Undead,
        MobjKind::Tracer,
        MobjKind::Smoke,
        MobjKind::Fatso,
        MobjKind::Fatshot,
        MobjKind::Chainguy,
        MobjKind::Troop,
        MobjKind::Sergeant,
        MobjKind::Shadows,
        MobjKind::Head,
        MobjKind::Bruiser,
        MobjKind::Bruisershot,
        MobjKind::Knight,
        MobjKind::Skull,
        MobjKind::Spider,
        MobjKind::Baby,
        MobjKind::Cyborg,
        MobjKind::Pain,
        MobjKind::Wolfss,
        MobjKind::Keen,
        MobjKind::Bossbrain,
        MobjKind::Bossspit,
        MobjKind::Bosstarget,
        MobjKind::Spawnshot,
        MobjKind::Spawnfire,
        MobjKind::Barrel,
        MobjKind::Troopshot,
        MobjKind::Headshot,
        MobjKind::Rocket,
        MobjKind::Plasma,
        MobjKind::Bfg,
        MobjKind::Arachplaz,
        MobjKind::Puff,
        MobjKind::Blood,
        MobjKind::Tfog,
        MobjKind::Ifog,
        MobjKind::Teleportman,
        MobjKind::Extrabfg,
        MobjKind::Misc0,
        MobjKind::Misc1,
        MobjKind::Misc2,
        MobjKind::Misc3,
        MobjKind::Misc4,
        MobjKind::Misc5,
        MobjKind::Misc6,
        MobjKind::Misc7,
        MobjKind::Misc8,
        MobjKind::Misc9,
        MobjKind::Misc10,
        MobjKind::Misc11,
        MobjKind::Misc12,
        MobjKind::Inv,
        MobjKind::Misc13,
        MobjKind::Ins,
        MobjKind::Misc14,
        MobjKind::Misc15,
        MobjKind::Misc16,
        MobjKind::Mega,
        MobjKind::Clip,
        MobjKind::Misc17,
        MobjKind::Misc18,
        MobjKind::Misc19,
        MobjKind::Misc20,
        MobjKind::Misc21,
        MobjKind::Misc22,
        MobjKind::Misc23,
        MobjKind::Misc24,
        MobjKind::Misc25,
        MobjKind::Chaingun,
        MobjKind::Misc26,
        MobjKind::Misc27,
        MobjKind::Misc28,
        MobjKind::Shotgun,
        MobjKind::Supershotgun,
        MobjKind::Misc29,
        MobjKind::Misc30,
        MobjKind::Misc31,
        MobjKind::Misc32,
        MobjKind::Misc33,
        MobjKind::Misc34,
        MobjKind::Misc35,
        MobjKind::Misc36,
        MobjKind::Misc37,
        MobjKind::Misc38,
        MobjKind::Misc39,
        MobjKind::Misc40,
        MobjKind::Misc41,
        MobjKind::Misc42,
        MobjKind::Misc43,
        MobjKind::Misc44,
        MobjKind::Misc45,
        MobjKind::Misc46,
        MobjKind::Misc47,
        MobjKind::Misc48,
        MobjKind::Misc49,
        MobjKind::Misc50,
        MobjKind::Misc51,
        MobjKind::Misc52,
        MobjKind::Misc53,
        MobjKind::Misc54,
        MobjKind::Misc55,
        MobjKind::Misc56,
        MobjKind::Misc57,
        MobjKind::Misc58,
        MobjKind::Misc59,
        MobjKind::Misc60,
        MobjKind::Misc61,
        MobjKind::Misc62,
        MobjKind::Misc63,
        MobjKind::Misc64,
        MobjKind::Misc65,
        MobjKind::Misc66,
        MobjKind::Misc67,
        MobjKind::Misc68,
        MobjKind::Misc69,
        MobjKind::Misc70,
        MobjKind::Misc71,
        MobjKind::Misc72,
        MobjKind::Misc73,
        MobjKind::Misc74,
        MobjKind::Misc75,
        MobjKind::Misc76,
        MobjKind::Misc77,
        MobjKind::Misc78,
        MobjKind::Misc79,
        MobjKind::Misc80,
        MobjKind::Misc81,
        MobjKind::Misc82,
        MobjKind::Misc83,
        MobjKind::Misc84,
        MobjKind::Misc85,
        MobjKind::Misc86,
    ];
}
pub const NUMMOBJTYPES: usize = 137;
#[derive(Copy, Clone)]
pub struct MobjInfo {
    pub doomednum: i32,
    pub spawnstate: StateId,
    pub spawnhealth: i32,
    pub seestate: StateId,
    pub seesound: SfxId,
    pub reactiontime: i32,
    pub attacksound: SfxId,
    pub painstate: StateId,
    pub painchance: i32,
    pub painsound: SfxId,
    pub meleestate: StateId,
    pub missilestate: StateId,
    pub deathstate: StateId,
    pub xdeathstate: StateId,
    pub deathsound: SfxId,
    pub speed: i32,
    pub radius: Fixed,
    pub height: Fixed,
    pub mass: i32,
    pub damage: i32,
    pub activesound: SfxId,
    pub flags: MobjFlags,
    pub raisestate: StateId,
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
    pub floorz: Fixed,
    pub ceilingz: Fixed,
    pub radius: Fixed,
    pub height: Fixed,
    pub momx: Fixed,
    pub momy: Fixed,
    pub momz: Fixed,
    pub validcount: i32,
    pub type_0: MobjKind,
    #[serde(skip)]
    pub info: InfoRef,
    pub tics: i32,
    /// None once the mobj is removed.
    pub state: Option<StateRef>,
    pub flags: MobjFlags,
    pub health: i32,
    pub movedir: crate::p_enemy::Dirtype,
    pub movecount: i32,
    #[serde(skip)]
    pub target: Option<MobjRef>,
    pub reactiontime: i32,
    pub threshold: i32,
    /// Whose body this is.
    pub player: Option<PlayerRef>,
    pub lastlook: usize,
    pub spawnpoint: Mapthing,
    #[serde(skip)]
    pub tracer: Option<MobjRef>,
}
#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct Player {
    /// The player's body, none until it is spawned. See `mobj`.
    #[serde(skip)]
    pub mo: Option<MobjRef>,
    pub playerstate: PlayerState,
    pub cmd: Ticcmd,
    pub viewz: Fixed,
    pub viewheight: Fixed,
    pub deltaviewheight: Fixed,
    pub bob: Fixed,
    pub health: i32,
    pub armorpoints: i32,
    pub armortype: i32,
    pub powers: [i32; 6],
    pub cards: [bool; 6],
    pub backpack: bool,
    pub frags: [i32; 4],
    pub readyweapon: WeaponType,
    pub pendingweapon: WeaponType,
    pub weaponowned: [bool; 9],
    pub ammo: [i32; 4],
    pub maxammo: [i32; 4],
    pub attackdown: bool,
    pub usedown: bool,
    pub cheats: CheatFlags,
    pub refire: i32,
    pub killcount: i32,
    pub itemcount: i32,
    pub secretcount: i32,
    #[serde(skip)]
    pub message: Option<&'static str>,
    pub damagecount: i32,
    pub bonuscount: i32,
    /// Who did the last damage. It may be of an earlier level.
    #[serde(skip)]
    pub attacker: Option<MobjRef>,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub colormap: i32,
    pub psprites: [Pspdef; 2],
    pub didsecret: bool,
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
            playerstate: PlayerState::Live,
            cmd: Ticcmd {
                forwardmove: 0,
                sidemove: 0,
                angleturn: 0,
                chatchar: 0,
                buttons: 0,
                consistancy: 0,
            },
            viewz: Fixed(0),
            viewheight: Fixed(0),
            deltaviewheight: Fixed(0),
            bob: Fixed(0),
            health: 0,
            armorpoints: 0,
            armortype: 0,
            powers: [0; 6],
            cards: [false; 6],
            backpack: false,
            frags: [0; 4],
            readyweapon: WeaponType::Fist,
            pendingweapon: WeaponType::Fist,
            weaponowned: [false; 9],
            ammo: [0; 4],
            maxammo: [0; 4],
            attackdown: false,
            usedown: false,
            cheats: CheatFlags::empty(),
            refire: 0,
            killcount: 0,
            itemcount: 0,
            secretcount: 0,
            message: None,
            damagecount: 0,
            bonuscount: 0,
            attacker: None,
            extralight: 0,
            fixedcolormap: 0,
            colormap: 0,
            psprites: [Pspdef {
                state: None,
                tics: 0,
                sx: Fixed(0),
                sy: Fixed(0),
            }; 2],
            didsecret: false,
        }
    }
}
#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct Pspdef {
    /// None while nothing is shown.
    pub state: Option<StateRef>,
    pub tics: i32,
    pub sx: Fixed,
    pub sy: Fixed,
}
#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct Ticcmd {
    pub forwardmove: i8,
    pub sidemove: i8,
    pub angleturn: i16,
    pub chatchar: Byte,
    pub buttons: Byte,
    pub consistancy: Byte,
}
impl Ticcmd {
    pub const fn zeroed() -> Self {
        Self {
            forwardmove: 0,
            sidemove: 0,
            angleturn: 0,
            chatchar: 0,
            buttons: 0,
            consistancy: 0,
        }
    }
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub enum PlayerState {
    Live = 0,
    Dead = 1,
    Reborn = 2,
}
impl PlayerState {}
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
    pub sidenum: [Option<usize>; 2],
    pub bbox: [Fixed; 4],
    pub slopetype: Slopetype,
    pub frontsector: SectorRef,
    /// None for a one-sided line.
    pub backsector: Option<SectorRef>,
    pub validcount: i32,
}
bitflags::bitflags! {
    /// What a thing is and does (C: mobjflag_t).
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
bitflags::bitflags! {
    /// What a path traversal looks for.
    #[derive(Copy, Clone, PartialEq, Eq, Debug)]
    pub struct PathFlags: i32 {
        const ADDLINES = 1;
        const ADDTHINGS = 2;
        const EARLYOUT = 4;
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
pub enum Slopetype {
    #[default]
    Horizontal = 0,
    Vertical = 1,
    Positive = 2,
    Negative = 3,
}
impl Slopetype {}
impl Line {
    /// Index of the front (0) or back (1) side, which must exist.
    pub fn side(&self, i: usize) -> usize {
        self.sidenum[i].expect("line has no such side")
    }
}
pub const INT_MAX: i32 = __INT_MAX__;
pub const MAXPLAYERS: usize = 4;
pub const ANGLETOFINESHIFT: i32 = 19;
pub const SCREENWIDTH: i32 = 320;
pub const SCREENHEIGHT: i32 = 200;
pub const MAPBLOCKUNITS: i32 = 128;
pub const __INT_MAX__: i32 = 2147483647;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum AmmoType {
    Clip = 0,
    Shell = 1,
    Cell = 2,
    Misl = 3,
    Count = 4,
    Noammo = 5,
}
impl AmmoType {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => AmmoType::Clip,
            1 => AmmoType::Shell,
            2 => AmmoType::Cell,
            3 => AmmoType::Misl,
            4 => AmmoType::Count,
            5 => AmmoType::Noammo,
            _ => panic!("invalid ammotype_t: {}", v),
        }
    }
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum GameMission {
    Doom = 0,
    Doom2 = 1,
    PackTnt = 2,
    PackPlut = 3,
    PackChex = 4,
    PackHacx = 5,
    Heretic = 6,
    Hexen = 7,
    Strife = 8,
    None_ = 9,
}
impl GameMission {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => GameMission::Doom,
            1 => GameMission::Doom2,
            2 => GameMission::PackTnt,
            3 => GameMission::PackPlut,
            4 => GameMission::PackChex,
            5 => GameMission::PackHacx,
            6 => GameMission::Heretic,
            7 => GameMission::Hexen,
            8 => GameMission::Strife,
            9 => GameMission::None_,
            _ => panic!("invalid GameMission_t: {}", v),
        }
    }
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum GameMode {
    Shareware = 0,
    Registered = 1,
    Commercial = 2,
    Retail = 3,
    Indetermined = 4,
}
impl GameMode {}
pub const BT_WEAPONSHIFT: u8 = 3;
pub const BT_CHANGE: u8 = 4;
pub const BT_SPECIAL: u8 = 128;
pub const BT_USE: u8 = 2;
pub const BT_ATTACK: u8 = 1;
pub type Sha1Digest = [Byte; 20];
#[derive(Copy, Clone)]
pub struct NetConnectData {
    pub gamemode: i32,
    pub gamemission: i32,
    pub lowres_turn: bool,
    pub drone: bool,
    pub max_players: i32,
    pub is_freedoom: bool,
    pub wad_sha1sum: Sha1Digest,
    pub player_class: i32,
}
#[derive(Copy, Clone)]
pub struct NetGamesettings {
    pub ticdup: i32,
    pub extratics: i32,
    pub deathmatch: Byte,
    pub episode: usize,
    pub nomonsters: bool,
    pub fast_monsters: bool,
    pub respawn_monsters: bool,
    pub map: usize,
    pub skill: i32,
    pub gameversion: i32,
    pub lowres_turn: bool,
    pub new_sync: bool,
    pub timelimit: i32,
    pub loadgame: Option<i32>,
    pub num_players: u32,
    pub consoleplayer: usize,
    pub player_classes: [i32; 8],
}
#[derive(Copy, Clone)]
pub struct LoopInterface {
    pub process_events_hook: fn(&mut GameState) -> (),
    pub build_ticcmd_hook: fn(&mut GameState, &mut Ticcmd, i32) -> (),
    pub run_tic: fn(&mut GameState, &TiccmdSet) -> (),
    pub run_menu: fn(&mut GameState) -> (),
}
#[derive(Copy, Clone)]
pub struct TiccmdSet {
    pub cmds: [Ticcmd; 8],
    pub ingame: [bool; 8],
}
pub const BACKUPTICS: i32 = 128;
pub const TICRATE: i32 = 35;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum GameVersion {
    Doom1_2 = 0,
    Doom1_666 = 1,
    Doom1_7 = 2,
    Doom1_8 = 3,
    Doom1_9 = 4,
    Hacx = 5,
    Ultimate = 6,
    Final = 7,
    Final2 = 8,
    Chex = 9,
    Heretic1_3 = 10,
    Hexen1_1 = 11,
    Strife1_2 = 12,
    Strife1_31 = 13,
}
impl GameVersion {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => GameVersion::Doom1_2,
            1 => GameVersion::Doom1_666,
            2 => GameVersion::Doom1_7,
            3 => GameVersion::Doom1_8,
            4 => GameVersion::Doom1_9,
            5 => GameVersion::Hacx,
            6 => GameVersion::Ultimate,
            7 => GameVersion::Final,
            8 => GameVersion::Final2,
            9 => GameVersion::Chex,
            10 => GameVersion::Heretic1_3,
            11 => GameVersion::Hexen1_1,
            12 => GameVersion::Strife1_2,
            13 => GameVersion::Strife1_31,
            _ => panic!("invalid GameVersion_t: {}", v),
        }
    }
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
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => Skill::Baby,
            1 => Skill::Easy,
            2 => Skill::Medium,
            3 => Skill::Hard,
            4 => Skill::Nightmare,
            _ => panic!("invalid skill_t: {}", v),
        }
    }
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum GameStateKind {
    ForceWipe = -1,
    Level = 0,
    Intermission = 1,
    Finale = 2,
    Demoscreen = 3,
}
impl GameStateKind {}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum GameAction {
    Nothing = 0,
    Loadlevel = 1,
    Newgame = 2,
    Loadgame = 3,
    Savegame = 4,
    Playdemo = 5,
    Completed = 6,
    Victory = 7,
    Worlddone = 8,
    Screenshot = 9,
}
impl GameAction {}
pub const MUS_RUNNIN: usize = 33;
pub const MUS_INTRO: usize = 29;
pub const MUS_E1M1: usize = 1;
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
pub type SfxId = usize;
pub const SFX_SKEATK: SfxId = 107;
pub const SFX_BOSDTH: SfxId = 98;
pub const SFX_BOSPN: SfxId = 97;
pub const SFX_BOSCUB: SfxId = 95;
pub const SFX_BOSPIT: SfxId = 94;
pub const SFX_GETPOW: SfxId = 93;
pub const SFX_BAREXP: SfxId = 82;
pub const SFX_VILACT: SfxId = 80;
pub const SFX_BSPACT: SfxId = 78;
pub const SFX_KNTDTH: SfxId = 72;
pub const SFX_BGDTH1: SfxId = 62;
pub const SFX_PODTH2: SfxId = 60;
pub const SFX_PODTH1: SfxId = 59;
pub const SFX_PLDETH: SfxId = 57;
pub const SFX_SKESWG: SfxId = 56;
pub const SFX_CLAW: SfxId = 55;
pub const SFX_VILATK: SfxId = 54;
pub const SFX_SKEPCH: SfxId = 53;
pub const SFX_SGTATK: SfxId = 52;
pub const SFX_SKLATK: SfxId = 51;
pub const SFX_BGSIT1: SfxId = 39;
pub const SFX_POSIT3: SfxId = 38;
pub const SFX_POSIT2: SfxId = 37;
pub const SFX_POSIT1: SfxId = 36;
pub const SFX_TELEPT: SfxId = 35;
pub const SFX_OOF: SfxId = 34;
pub const SFX_SLOP: SfxId = 31;
pub const SFX_POPAIN: SfxId = 27;
pub const SFX_DMPAIN: SfxId = 26;
pub const SFX_SWTCHX: SfxId = 24;
pub const SFX_SWTCHN: SfxId = 23;
pub const SFX_STNMOV: SfxId = 22;
pub const SFX_PSTOP: SfxId = 19;
pub const SFX_FIRSHT: SfxId = 16;
pub const SFX_RLAUNC: SfxId = 14;
pub const SFX_PLASMA: SfxId = 8;
pub const SFX_DSHTGN: SfxId = 4;
pub const SFX_SHOTGN: SfxId = 2;
pub const SFX_PISTOL: SfxId = 1;
pub const FF_FRAMEMASK: i32 = 0x7fff_i32;
pub const HU_FONTSTART: i32 = '!' as i32;
pub const HU_FONTEND: i32 = '_' as i32;
pub const HU_FONTSIZE: i32 = HU_FONTEND - HU_FONTSTART + 1;
pub const MF_TRANSSHIFT: i32 = 26;
pub const ANG45: Angle = Angle(0x20000000);
pub const BOXRIGHT: usize = 3;
pub const BOXLEFT: usize = 2;
pub const BOXBOTTOM: usize = 1;
pub const BOXTOP: usize = 0;
pub const INT_MIN: i32 = -__INT_MAX__ - 1;
pub const KEY_PAUSE: u8 = 0xff;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Card {
    Bluecard = 0,
    Yellowcard = 1,
    Redcard = 2,
    Blueskull = 3,
    Yellowskull = 4,
    Redskull = 5,
    Count = 6,
}
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum KeyColor {
    Blue,
    Yellow,
    Red,
}
impl Card {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => Card::Bluecard,
            1 => Card::Yellowcard,
            2 => Card::Redcard,
            3 => Card::Blueskull,
            4 => Card::Yellowskull,
            5 => Card::Redskull,
            6 => Card::Count,
            _ => panic!("invalid card_t: {}", v),
        }
    }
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
impl CeilingKind {}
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
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct Ceiling {
    pub type_0: CeilingKind,
    pub sector: SectorRef,
    pub bottomheight: Fixed,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub crush: bool,
    pub direction: Direction,
    pub tag: i32,
    pub olddirection: Direction,
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum ResultKind {
    Moved = 0,
    Crushed = 1,
    Pastdest = 2,
}
impl ResultKind {}
pub const MAXCEILINGS: usize = 30;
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
impl PlatKind {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => PlatKind::Up,
            1 => PlatKind::Down,
            2 => PlatKind::Waiting,
            3 => PlatKind::InStasis,
            _ => panic!("invalid plat_e: {}", v),
        }
    }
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
impl PlatAction {}
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct Plat {
    pub sector: SectorRef,
    pub speed: Fixed,
    pub low: Fixed,
    pub high: Fixed,
    pub wait: i32,
    pub count: i32,
    pub status: PlatKind,
    pub oldstatus: PlatKind,
    pub crush: bool,
    pub tag: i32,
    pub type_0: PlatAction,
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
impl DoorKind {}
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct Door {
    pub type_0: DoorKind,
    pub sector: SectorRef,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub direction: Direction,
    pub topwait: i32,
    pub topcountdown: i32,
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
impl FloorKind {}
pub const ANG180: Angle = Angle(0x80000000);
pub const FLOATSPEED: Fixed = Fixed::from_int(4);
pub const MAPBLOCKSHIFT: i32 = FRACBITS + 7;
pub const MELEERANGE: Fixed = Fixed::from_int(64);
pub const MISSILERANGE: Fixed = Fixed::from_int(32 * 64);
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Stair {
    Build8 = 0,
    Turbo16 = 1,
}
impl Stair {}
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct FloorMover {
    pub type_0: FloorKind,
    pub crush: bool,
    pub sector: SectorRef,
    pub direction: Direction,
    pub newspecial: SectorSpecial,
    pub texture: usize,
    pub floordestheight: Fixed,
    pub speed: Fixed,
}
pub const FLOORSPEED: i32 = FRACUNIT.0;
pub const ONFLOORZ: i32 = INT_MIN;
#[derive(Copy, Clone, Default)]
pub struct Fireflicker {
    pub sector: SectorRef,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
}
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct LightFlash {
    pub sector: SectorRef,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
    pub maxtime: i32,
    pub mintime: i32,
}
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct Strobe {
    pub sector: SectorRef,
    pub count: i32,
    pub minlight: i32,
    pub maxlight: i32,
    pub darktime: i32,
    pub brighttime: i32,
}
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct Glow {
    pub sector: SectorRef,
    pub minlight: i32,
    pub maxlight: i32,
    pub direction: Direction,
}
pub const SLOWDARK: i32 = 35;
#[derive(Copy, Clone)]
pub struct Divline {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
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
pub const MAXPLATS: usize = 30;
pub const NUMPSPRITES: usize = 2;
pub const FINEANGLES: i32 = 8192;
pub const FINEMASK: i32 = FINEANGLES - 1;
#[derive(Copy, Clone, Default)]
pub struct Node {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
    pub bbox: [[Fixed; 4]; 2],
    pub children: [usize; 2],
}
pub const NF_SUBSECTOR: usize = 0x8000;
#[derive(Copy, Clone)]
pub struct Button {
    pub line: LineRef,
    pub where_0: Bwhere,
    pub btexture: usize,
    pub btimer: i32,
    pub soundorg: crate::s_sound::SoundOrigin,
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Bwhere {
    Upper = 0,
    Middle = 1,
    Lower = 2,
}
impl Bwhere {}
pub const MAXBUTTONS: usize = 16;
pub const LIGHTLEVELS: i32 = 16;
pub const MAXLIGHTSCALE: i32 = 48;
pub const LIGHTSCALESHIFT: i32 = 12;
pub const MAXLIGHTZ: i32 = 128;
pub const LIGHTZSHIFT: i32 = 20;
pub const MAXDRAWSEGS: usize = 256;
pub const LIGHTSEGSHIFT: i32 = 4;
pub const SIL_BOTTOM: i32 = 1;
pub const SIL_TOP: i32 = 2;
#[derive(Copy, Clone)]
pub struct Sha1Context {
    pub h0: u32,
    pub h1: u32,
    pub h2: u32,
    pub h3: u32,
    pub h4: u32,
    pub nblocks: u32,
    pub buf: [Byte; 64],
    pub count: i32,
}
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
pub const AMMO_COUNT: usize = 4;
pub const WEAPON_COUNT: usize = 9;
pub const CARD_COUNT: usize = 6;
