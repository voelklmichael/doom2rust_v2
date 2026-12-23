//! Shared type definitions and Doom domain aliases (Fixed, Angle, byte, ...).
pub use crate::fixed::Angle;
pub use crate::fixed::{Fixed, FRACBITS, FRACUNIT};
use crate::game::GameState;
use serde::{Deserialize, Serialize};
pub type Byte = u8;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub enum Weapontype {
    WpFist = 0,
    WpPistol = 1,
    WpShotgun = 2,
    WpChaingun = 3,
    WpMissile = 4,
    WpPlasma = 5,
    WpBfg = 6,
    WpChainsaw = 7,
    WpSupershotgun = 8,
    NUMWEAPONS = 9,
    WpNochange = 10,
}
impl Weapontype {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => WpFist,
            1 => WpPistol,
            2 => WpShotgun,
            3 => WpChaingun,
            4 => WpMissile,
            5 => WpPlasma,
            6 => WpBfg,
            7 => WpChainsaw,
            8 => WpSupershotgun,
            9 => NUMWEAPONS,
            10 => WpNochange,
            _ => panic!("invalid weapontype_t: {}", v),
        }
    }
}
pub use Weapontype::*;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Powertype {
    PwInvulnerability = 0,
    PwStrength = 1,
    PwInvisibility = 2,
    PwIronfeet = 3,
    PwAllmap = 4,
    PwInfrared = 5,
    NUMPOWERS = 6,
}
impl Powertype {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => PwInvulnerability,
            1 => PwStrength,
            2 => PwInvisibility,
            3 => PwIronfeet,
            4 => PwAllmap,
            5 => PwInfrared,
            6 => NUMPOWERS,
            _ => panic!("invalid powertype_t: {}", v),
        }
    }
}
pub use Powertype::*;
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

#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct ThinkerState {
    /// `degenmobj_t`/`mobj_t` prefix layout stay identical.
    /// Set by `remove_mobj`: the mobj is freed when `run_thinkers` reaches it (C: function == -1).
    pub removed: u32,
    /// Index of this mobj in the arena `g.world.thinkers.mobjs` (see `MobjRef`).
    pub id: u32,
}
pub use crate::g_game::PlayerRef;
pub use crate::info::{InfoRef, StateRef};
pub use crate::p_setup::{LineRef, SectorRef, SegRef, SideRef, SubsectorRef, VertexRef};
pub use crate::p_tick::{MobjRef, SpecialRef};
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct Mapthing {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub type_0: i16,
    pub options: i16,
}
pub type Spritenum = usize;
pub const SPR_TROO: Spritenum = 0;
pub type Statenum = usize;
pub const S_GIBS: Statenum = 895;
pub const S_SARG_PAIN2: Statenum = 489;
pub const S_SARG_RUN1: Statenum = 477;
pub const S_PLAY_ATK1: Statenum = 154;
pub const S_PLAY_RUN1: Statenum = 150;
pub const S_PLAY: Statenum = 149;
pub const S_PUFF3: Statenum = 95;
pub const S_BLOOD3: Statenum = 92;
pub const S_BLOOD2: Statenum = 91;
pub const S_BFGUP: Statenum = 83;
pub const S_BFGDOWN: Statenum = 82;
pub const S_BFG: Statenum = 81;
pub const S_PLASMAUP: Statenum = 76;
pub const S_PLASMADOWN: Statenum = 75;
pub const S_PLASMA: Statenum = 74;
pub const S_SAWUP: Statenum = 70;
pub const S_SAWDOWN: Statenum = 69;
pub const S_SAW: Statenum = 67;
pub const S_MISSILEUP: Statenum = 59;
pub const S_MISSILEDOWN: Statenum = 58;
pub const S_MISSILE: Statenum = 57;
pub const S_CHAIN1: Statenum = 52;
pub const S_CHAINUP: Statenum = 51;
pub const S_CHAINDOWN: Statenum = 50;
pub const S_CHAIN: Statenum = 49;
pub const S_DSGUNUP: Statenum = 34;
pub const S_DSGUNDOWN: Statenum = 33;
pub const S_DSGUN: Statenum = 32;
pub const S_SGUNUP: Statenum = 20;
pub const S_SGUNDOWN: Statenum = 19;
pub const S_SGUN: Statenum = 18;
pub const S_PISTOLUP: Statenum = 12;
pub const S_PISTOLDOWN: Statenum = 11;
pub const S_PISTOL: Statenum = 10;
pub const S_PUNCHUP: Statenum = 4;
pub const S_PUNCHDOWN: Statenum = 3;
pub const S_PUNCH: Statenum = 2;
pub const S_NULL: Statenum = 0;
#[derive(Copy, Clone)]
pub struct State {
    pub sprite: Spritenum,
    pub frame: i32,
    pub tics: i32,
    pub action: crate::action::Action,
    pub nextstate: Statenum,
    pub misc1: i32,
    pub misc2: i32,
}
/// Kinds of things.
#[allow(dead_code)] // many kinds only appear in the info table
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub enum Mobjtype {
    #[default]
    MtPlayer,
    MtPossessed,
    MtShotguy,
    MtVile,
    MtFire,
    MtUndead,
    MtTracer,
    MtSmoke,
    MtFatso,
    MtFatshot,
    MtChainguy,
    MtTroop,
    MtSergeant,
    MtShadows,
    MtHead,
    MtBruiser,
    MtBruisershot,
    MtKnight,
    MtSkull,
    MtSpider,
    MtBaby,
    MtCyborg,
    MtPain,
    MtWolfss,
    MtKeen,
    MtBossbrain,
    MtBossspit,
    MtBosstarget,
    MtSpawnshot,
    MtSpawnfire,
    MtBarrel,
    MtTroopshot,
    MtHeadshot,
    MtRocket,
    MtPlasma,
    MtBfg,
    MtArachplaz,
    MtPuff,
    MtBlood,
    MtTfog,
    MtIfog,
    MtTeleportman,
    MtExtrabfg,
    MtMisc0,
    MtMisc1,
    MtMisc2,
    MtMisc3,
    MtMisc4,
    MtMisc5,
    MtMisc6,
    MtMisc7,
    MtMisc8,
    MtMisc9,
    MtMisc10,
    MtMisc11,
    MtMisc12,
    MtInv,
    MtMisc13,
    MtIns,
    MtMisc14,
    MtMisc15,
    MtMisc16,
    MtMega,
    MtClip,
    MtMisc17,
    MtMisc18,
    MtMisc19,
    MtMisc20,
    MtMisc21,
    MtMisc22,
    MtMisc23,
    MtMisc24,
    MtMisc25,
    MtChaingun,
    MtMisc26,
    MtMisc27,
    MtMisc28,
    MtShotgun,
    MtSupershotgun,
    MtMisc29,
    MtMisc30,
    MtMisc31,
    MtMisc32,
    MtMisc33,
    MtMisc34,
    MtMisc35,
    MtMisc36,
    MtMisc37,
    MtMisc38,
    MtMisc39,
    MtMisc40,
    MtMisc41,
    MtMisc42,
    MtMisc43,
    MtMisc44,
    MtMisc45,
    MtMisc46,
    MtMisc47,
    MtMisc48,
    MtMisc49,
    MtMisc50,
    MtMisc51,
    MtMisc52,
    MtMisc53,
    MtMisc54,
    MtMisc55,
    MtMisc56,
    MtMisc57,
    MtMisc58,
    MtMisc59,
    MtMisc60,
    MtMisc61,
    MtMisc62,
    MtMisc63,
    MtMisc64,
    MtMisc65,
    MtMisc66,
    MtMisc67,
    MtMisc68,
    MtMisc69,
    MtMisc70,
    MtMisc71,
    MtMisc72,
    MtMisc73,
    MtMisc74,
    MtMisc75,
    MtMisc76,
    MtMisc77,
    MtMisc78,
    MtMisc79,
    MtMisc80,
    MtMisc81,
    MtMisc82,
    MtMisc83,
    MtMisc84,
    MtMisc85,
    MtMisc86,
}
impl Mobjtype {
    /// All kinds in table order.
    pub const ALL: [Mobjtype; NUMMOBJTYPES] = [
        MtPlayer,
        MtPossessed,
        MtShotguy,
        MtVile,
        MtFire,
        MtUndead,
        MtTracer,
        MtSmoke,
        MtFatso,
        MtFatshot,
        MtChainguy,
        MtTroop,
        MtSergeant,
        MtShadows,
        MtHead,
        MtBruiser,
        MtBruisershot,
        MtKnight,
        MtSkull,
        MtSpider,
        MtBaby,
        MtCyborg,
        MtPain,
        MtWolfss,
        MtKeen,
        MtBossbrain,
        MtBossspit,
        MtBosstarget,
        MtSpawnshot,
        MtSpawnfire,
        MtBarrel,
        MtTroopshot,
        MtHeadshot,
        MtRocket,
        MtPlasma,
        MtBfg,
        MtArachplaz,
        MtPuff,
        MtBlood,
        MtTfog,
        MtIfog,
        MtTeleportman,
        MtExtrabfg,
        MtMisc0,
        MtMisc1,
        MtMisc2,
        MtMisc3,
        MtMisc4,
        MtMisc5,
        MtMisc6,
        MtMisc7,
        MtMisc8,
        MtMisc9,
        MtMisc10,
        MtMisc11,
        MtMisc12,
        MtInv,
        MtMisc13,
        MtIns,
        MtMisc14,
        MtMisc15,
        MtMisc16,
        MtMega,
        MtClip,
        MtMisc17,
        MtMisc18,
        MtMisc19,
        MtMisc20,
        MtMisc21,
        MtMisc22,
        MtMisc23,
        MtMisc24,
        MtMisc25,
        MtChaingun,
        MtMisc26,
        MtMisc27,
        MtMisc28,
        MtShotgun,
        MtSupershotgun,
        MtMisc29,
        MtMisc30,
        MtMisc31,
        MtMisc32,
        MtMisc33,
        MtMisc34,
        MtMisc35,
        MtMisc36,
        MtMisc37,
        MtMisc38,
        MtMisc39,
        MtMisc40,
        MtMisc41,
        MtMisc42,
        MtMisc43,
        MtMisc44,
        MtMisc45,
        MtMisc46,
        MtMisc47,
        MtMisc48,
        MtMisc49,
        MtMisc50,
        MtMisc51,
        MtMisc52,
        MtMisc53,
        MtMisc54,
        MtMisc55,
        MtMisc56,
        MtMisc57,
        MtMisc58,
        MtMisc59,
        MtMisc60,
        MtMisc61,
        MtMisc62,
        MtMisc63,
        MtMisc64,
        MtMisc65,
        MtMisc66,
        MtMisc67,
        MtMisc68,
        MtMisc69,
        MtMisc70,
        MtMisc71,
        MtMisc72,
        MtMisc73,
        MtMisc74,
        MtMisc75,
        MtMisc76,
        MtMisc77,
        MtMisc78,
        MtMisc79,
        MtMisc80,
        MtMisc81,
        MtMisc82,
        MtMisc83,
        MtMisc84,
        MtMisc85,
        MtMisc86,
    ];
}
pub use Mobjtype::*;
pub const NUMMOBJTYPES: usize = 137;
#[derive(Copy, Clone)]
pub struct Mobjinfo {
    pub doomednum: i16,
    pub spawnstate: Statenum,
    pub spawnhealth: i32,
    pub seestate: Statenum,
    pub seesound: Sfxenum,
    pub reactiontime: i32,
    pub attacksound: Sfxenum,
    pub painstate: Statenum,
    pub painchance: i32,
    pub painsound: Sfxenum,
    pub meleestate: Statenum,
    pub missilestate: Statenum,
    pub deathstate: Statenum,
    pub xdeathstate: Statenum,
    pub deathsound: Sfxenum,
    pub speed: i32,
    pub radius: Fixed,
    pub height: Fixed,
    pub mass: i32,
    pub damage: i32,
    pub activesound: Sfxenum,
    pub flags: i32,
    pub raisestate: Statenum,
}
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct MobjState {
    #[serde(skip)]
    pub thinker: ThinkerState,
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    #[serde(skip)]
    pub snext: MobjRef,
    #[serde(skip)]
    pub sprev: MobjRef,
    pub angle: Angle,
    pub sprite: Spritenum,
    pub frame: i32,
    #[serde(skip)]
    pub bnext: MobjRef,
    #[serde(skip)]
    pub bprev: MobjRef,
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
    pub type_0: Mobjtype,
    #[serde(skip)]
    pub info: InfoRef,
    pub tics: i32,
    pub state: StateRef,
    pub flags: i32,
    pub health: i32,
    pub movedir: i32,
    pub movecount: i32,
    #[serde(skip)]
    pub target: MobjRef,
    pub reactiontime: i32,
    pub threshold: i32,
    pub player: PlayerRef,
    pub lastlook: usize,
    pub spawnpoint: Mapthing,
    #[serde(skip)]
    pub tracer: MobjRef,
}
#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct Player {
    #[serde(skip)]
    pub mo: MobjRef,
    pub playerstate: Playerstate,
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
    pub readyweapon: Weapontype,
    pub pendingweapon: Weapontype,
    pub weaponowned: [bool; 9],
    pub ammo: [i32; 4],
    pub maxammo: [i32; 4],
    pub attackdown: bool,
    pub usedown: bool,
    pub cheats: i32,
    pub refire: i32,
    pub killcount: i32,
    pub itemcount: i32,
    pub secretcount: i32,
    #[serde(skip)]
    pub message: Option<&'static str>,
    pub damagecount: i32,
    pub bonuscount: i32,
    #[serde(skip)]
    pub attacker: MobjRef,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub colormap: i32,
    pub psprites: [Pspdef; 2],
    pub didsecret: bool,
}
impl Player {
    pub const fn zeroed() -> Self {
        Player {
            mo: MobjRef::NONE,
            playerstate: PstLive,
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
            readyweapon: WpFist,
            pendingweapon: WpFist,
            weaponowned: [false; 9],
            ammo: [0; 4],
            maxammo: [0; 4],
            attackdown: false,
            usedown: false,
            cheats: 0,
            refire: 0,
            killcount: 0,
            itemcount: 0,
            secretcount: 0,
            message: None,
            damagecount: 0,
            bonuscount: 0,
            attacker: MobjRef::NONE,
            extralight: 0,
            fixedcolormap: 0,
            colormap: 0,
            psprites: [Pspdef {
                state: StateRef::NONE,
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
    pub state: StateRef,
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
pub enum Playerstate {
    PstLive = 0,
    PstDead = 1,
    PstReborn = 2,
}
impl Playerstate {}
pub use Playerstate::*;
#[derive(Copy, Clone, Default)]
pub struct Line {
    pub v1: VertexRef,
    pub v2: VertexRef,
    pub dx: Fixed,
    pub dy: Fixed,
    pub flags: i32,
    pub special: i32,
    pub tag: i32,
    /// Front and back side.
    pub sidenum: [Option<usize>; 2],
    pub bbox: [Fixed; 4],
    pub slopetype: Slopetype,
    pub frontsector: crate::p_setup::SectorRef,
    pub backsector: crate::p_setup::SectorRef,
    pub validcount: i32,
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub enum Slopetype {
    #[default]
    StHorizontal = 0,
    StVertical = 1,
    StPositive = 2,
    StNegative = 3,
}
impl Slopetype {}
pub use Slopetype::*;
impl Line {
    /// Index of the front (0) or back (1) side, which must exist.
    pub fn side(&self, i: usize) -> usize {
        self.sidenum[i].expect("line has no such side")
    }
}
pub const INT_MAX: i32 = __INT_MAX__;
pub const MAXPLAYERS: usize = 4;
pub const ANGLETOFINESHIFT: i32 = 19;
pub const ML_SECRET: i32 = 32;
pub const ML_MAPPED: i32 = 256;
pub const SCREENWIDTH: i32 = 320;
pub const SCREENHEIGHT: i32 = 200;
pub const MAPBLOCKUNITS: i32 = 128;
pub const __INT_MAX__: i32 = 2147483647;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Ammotype {
    AmClip = 0,
    AmShell = 1,
    AmCell = 2,
    AmMisl = 3,
    NUMAMMO = 4,
    AmNoammo = 5,
}
impl Ammotype {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => AmClip,
            1 => AmShell,
            2 => AmCell,
            3 => AmMisl,
            4 => NUMAMMO,
            5 => AmNoammo,
            _ => panic!("invalid ammotype_t: {}", v),
        }
    }
}
pub use Ammotype::*;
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
            0 => Doom,
            1 => Doom2,
            2 => PackTnt,
            3 => PackPlut,
            4 => PackChex,
            5 => PackHacx,
            6 => Heretic,
            7 => Hexen,
            8 => Strife,
            9 => None_,
            _ => panic!("invalid GameMission_t: {}", v),
        }
    }
}
pub use GameMission::*;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum GameMode {
    Shareware = 0,
    Registered = 1,
    Commercial = 2,
    Retail = 3,
    Indetermined = 4,
}
impl GameMode {}
pub use GameMode::*;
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
    pub lowres_turn: i32,
    pub drone: bool,
    pub max_players: i32,
    pub is_freedoom: i32,
    pub wad_sha1sum: Sha1Digest,
    pub player_class: i32,
}
#[derive(Copy, Clone)]
pub struct NetGamesettings {
    pub ticdup: i32,
    pub extratics: i32,
    pub deathmatch: i32,
    pub episode: usize,
    pub nomonsters: i32,
    pub fast_monsters: i32,
    pub respawn_monsters: i32,
    pub map: usize,
    pub skill: i32,
    pub gameversion: i32,
    pub lowres_turn: i32,
    pub new_sync: i32,
    pub timelimit: i32,
    pub loadgame: i32,
    pub num_players: i32,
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
    ExeDoom1_2 = 0,
    ExeDoom1_666 = 1,
    ExeDoom1_7 = 2,
    ExeDoom1_8 = 3,
    ExeDoom1_9 = 4,
    ExeHacx = 5,
    ExeUltimate = 6,
    ExeFinal = 7,
    ExeFinal2 = 8,
    ExeChex = 9,
    ExeHeretic1_3 = 10,
    ExeHexen1_1 = 11,
    ExeStrife1_2 = 12,
    ExeStrife1_31 = 13,
}
impl GameVersion {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => ExeDoom1_2,
            1 => ExeDoom1_666,
            2 => ExeDoom1_7,
            3 => ExeDoom1_8,
            4 => ExeDoom1_9,
            5 => ExeHacx,
            6 => ExeUltimate,
            7 => ExeFinal,
            8 => ExeFinal2,
            9 => ExeChex,
            10 => ExeHeretic1_3,
            11 => ExeHexen1_1,
            12 => ExeStrife1_2,
            13 => ExeStrife1_31,
            _ => panic!("invalid GameVersion_t: {}", v),
        }
    }
}
pub use GameVersion::*;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub enum Skill {
    SkBaby = 0,
    SkEasy = 1,
    SkMedium = 2,
    SkHard = 3,
    SkNightmare = 4,
}
impl Skill {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => SkBaby,
            1 => SkEasy,
            2 => SkMedium,
            3 => SkHard,
            4 => SkNightmare,
            _ => panic!("invalid skill_t: {}", v),
        }
    }
}
pub use Skill::*;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Gamestate {
    GsForceWipe = -1,
    GsLevel = 0,
    GsIntermission = 1,
    GsFinale = 2,
    GsDemoscreen = 3,
}
impl Gamestate {}
pub use Gamestate::*;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Gameaction {
    GaNothing = 0,
    GaLoadlevel = 1,
    GaNewgame = 2,
    GaLoadgame = 3,
    GaSavegame = 4,
    GaPlaydemo = 5,
    GaCompleted = 6,
    GaVictory = 7,
    GaWorlddone = 8,
    GaScreenshot = 9,
}
impl Gameaction {}
pub use Gameaction::*;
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
pub type Sfxenum = usize;
pub const SFX_SKEATK: Sfxenum = 107;
pub const SFX_BOSDTH: Sfxenum = 98;
pub const SFX_BOSPN: Sfxenum = 97;
pub const SFX_BOSCUB: Sfxenum = 95;
pub const SFX_BOSPIT: Sfxenum = 94;
pub const SFX_GETPOW: Sfxenum = 93;
pub const SFX_BAREXP: Sfxenum = 82;
pub const SFX_VILACT: Sfxenum = 80;
pub const SFX_BSPACT: Sfxenum = 78;
pub const SFX_KNTDTH: Sfxenum = 72;
pub const SFX_BGDTH1: Sfxenum = 62;
pub const SFX_PODTH2: Sfxenum = 60;
pub const SFX_PODTH1: Sfxenum = 59;
pub const SFX_PLDETH: Sfxenum = 57;
pub const SFX_SKESWG: Sfxenum = 56;
pub const SFX_CLAW: Sfxenum = 55;
pub const SFX_VILATK: Sfxenum = 54;
pub const SFX_SKEPCH: Sfxenum = 53;
pub const SFX_SGTATK: Sfxenum = 52;
pub const SFX_SKLATK: Sfxenum = 51;
pub const SFX_BGSIT1: Sfxenum = 39;
pub const SFX_POSIT3: Sfxenum = 38;
pub const SFX_POSIT2: Sfxenum = 37;
pub const SFX_POSIT1: Sfxenum = 36;
pub const SFX_TELEPT: Sfxenum = 35;
pub const SFX_OOF: Sfxenum = 34;
pub const SFX_SLOP: Sfxenum = 31;
pub const SFX_POPAIN: Sfxenum = 27;
pub const SFX_DMPAIN: Sfxenum = 26;
pub const SFX_SWTCHX: Sfxenum = 24;
pub const SFX_SWTCHN: Sfxenum = 23;
pub const SFX_STNMOV: Sfxenum = 22;
pub const SFX_PSTOP: Sfxenum = 19;
pub const SFX_FIRSHT: Sfxenum = 16;
pub const SFX_RLAUNC: Sfxenum = 14;
pub const SFX_PLASMA: Sfxenum = 8;
pub const SFX_DSHTGN: Sfxenum = 4;
pub const SFX_SHOTGN: Sfxenum = 2;
pub const SFX_PISTOL: Sfxenum = 1;
pub const FF_FRAMEMASK: i32 = 0x7fff_i32;
pub const HU_FONTSTART: i32 = '!' as i32;
pub const HU_FONTEND: i32 = '_' as i32;
pub const HU_FONTSIZE: i32 = HU_FONTEND - HU_FONTSTART + 1;
pub const MF_TRANSSHIFT: i32 = 26;
pub const MF_NOTDMATCH: i32 = 33554432;
pub const MF_SKULLFLY: i32 = 16777216;
pub const MF_COUNTITEM: i32 = 8388608;
pub const MF_COUNTKILL: i32 = 4194304;
pub const MF_INFLOAT: i32 = 2097152;
pub const MF_CORPSE: i32 = 1048576;
pub const MF_NOBLOOD: i32 = 524288;
pub const MF_SHADOW: i32 = 262144;
pub const MF_DROPPED: i32 = 131072;
pub const MF_MISSILE: i32 = 65536;
pub const MF_FLOAT: i32 = 16384;
pub const MF_NOCLIP: i32 = 4096;
pub const MF_PICKUP: i32 = 2048;
pub const MF_DROPOFF: i32 = 1024;
pub const MF_NOGRAVITY: i32 = 512;
pub const MF_SPAWNCEILING: i32 = 256;
pub const MF_JUSTATTACKED: i32 = 128;
pub const MF_JUSTHIT: i32 = 64;
pub const MF_AMBUSH: i32 = 32;
pub const MF_NOBLOCKMAP: i32 = 16;
pub const MF_NOSECTOR: i32 = 8;
pub const MF_SHOOTABLE: i32 = 4;
pub const MF_SOLID: i32 = 2;
pub const MF_SPECIAL: i32 = 1;
pub const ANG45: Angle = Angle(0x20000000);
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Snddevice {
    SnddeviceAdlib = 2,
    SnddeviceSb = 3,
}
impl Snddevice {}
pub use Snddevice::*;
pub const BOXRIGHT: usize = 3;
pub const BOXLEFT: usize = 2;
pub const BOXBOTTOM: usize = 1;
pub const BOXTOP: usize = 0;
pub const INT_MIN: i32 = -__INT_MAX__ - 1;
pub const KEY_PAUSE: u8 = 0xff;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Card {
    ItBluecard = 0,
    ItYellowcard = 1,
    ItRedcard = 2,
    ItBlueskull = 3,
    ItYellowskull = 4,
    ItRedskull = 5,
    NUMCARDS = 6,
}
impl Card {
    pub fn from_i32(v: i32) -> Self {
        match v {
            0 => ItBluecard,
            1 => ItYellowcard,
            2 => ItRedcard,
            3 => ItBlueskull,
            4 => ItYellowskull,
            5 => ItRedskull,
            6 => NUMCARDS,
            _ => panic!("invalid card_t: {}", v),
        }
    }
}
pub use Card::*;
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
pub use CeilingKind::*;
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct CeilingType {
    pub type_0: CeilingKind,
    pub sector: SectorRef,
    pub bottomheight: Fixed,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub crush: bool,
    pub direction: i32,
    pub tag: i32,
    pub olddirection: i32,
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum ResultKind {
    Moved = 0,
    Crushed = 1,
    Pastdest = 2,
}
impl ResultKind {}
pub use ResultKind::*;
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
            0 => Up,
            1 => Down,
            2 => Waiting,
            3 => InStasis,
            _ => panic!("invalid plat_e: {}", v),
        }
    }
}
pub use PlatKind::*;
#[derive(
    Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Serialize, Deserialize,
)]
pub enum Plattype {
    #[default]
    PerpetualRaise = 0,
    DownWaitUpStay = 1,
    RaiseAndChange = 2,
    RaiseToNearestAndChange = 3,
    BlazeDwus = 4,
}
impl Plattype {}
pub use Plattype::*;
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct PlatType {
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
    pub type_0: Plattype,
}
#[derive(
    Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Serialize, Deserialize,
)]
pub enum Vldoor {
    #[default]
    VldNormal = 0,
    VldClose30thenOpen = 1,
    VldClose = 2,
    VldOpen = 3,
    VldRaiseIn5mins = 4,
    VldBlazeRaise = 5,
    VldBlazeOpen = 6,
    VldBlazeClose = 7,
}
impl Vldoor {}
pub use Vldoor::*;
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct VldoorType {
    pub type_0: Vldoor,
    pub sector: SectorRef,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub direction: i32,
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
pub use FloorKind::*;
pub const ANG180: Angle = Angle(0x80000000);
pub const ML_TWOSIDED: i32 = 4;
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
pub use Stair::*;
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct Floormove {
    pub type_0: FloorKind,
    pub crush: bool,
    pub sector: SectorRef,
    pub direction: i32,
    pub newspecial: i32,
    pub texture: i32,
    pub floordestheight: Fixed,
    pub speed: Fixed,
}
pub const FLOORSPEED: i32 = FRACUNIT.0;
pub const CF_NOMOMENTUM: i32 = 4;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOCLIP: i32 = 1;
pub const ONFLOORZ: i32 = INT_MIN;
#[derive(Copy, Clone, Default)]
pub struct Fireflicker {
    pub sector: SectorRef,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
}
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct Lightflash {
    pub sector: SectorRef,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
    pub maxtime: i32,
    pub mintime: i32,
}
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct StrobeType {
    pub sector: SectorRef,
    pub count: i32,
    pub minlight: i32,
    pub maxlight: i32,
    pub darktime: i32,
    pub brighttime: i32,
}
#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct GlowType {
    pub sector: SectorRef,
    pub minlight: i32,
    pub maxlight: i32,
    pub direction: i32,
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
    pub isaline: bool,
    pub d: InterceptTarget,
}
#[derive(Copy, Clone)]
pub struct InterceptTarget {
    pub thing: MobjRef,
    pub line: LineRef,
}
pub const PT_ADDLINES: i32 = 1;
pub const PT_ADDTHINGS: i32 = 2;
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
    pub children: [u16; 2],
}
pub const NF_SUBSECTOR: i32 = 0x8000_i32;
#[derive(Copy, Clone)]
pub struct Button {
    pub line: LineRef,
    pub where_0: Bwhere,
    pub btexture: i32,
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
pub use Bwhere::*;
pub const MAXBUTTONS: usize = 16;
pub const LIGHTLEVELS: i32 = 16;
pub const MAXLIGHTSCALE: i32 = 48;
pub const LIGHTSCALESHIFT: i32 = 12;
pub const MAXLIGHTZ: i32 = 128;
pub const LIGHTZSHIFT: i32 = 20;
pub const MAXDRAWSEGS: i32 = 256;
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
index_by_enum!(Weapontype, 9);
index_by_enum!(Powertype, 6);
index_by_enum!(Card, 6);
index_by_enum!(Ammotype, 4);
pub const AMMO_COUNT: usize = 4;
pub const WEAPON_COUNT: usize = 9;
pub const CARD_COUNT: usize = 6;
