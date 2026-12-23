//! Weapon info table: ammo type and state indices per weapon (C: d_items.c).
use crate::types::*;

pub static WEAPONINFO: [Weaponinfo; 9] = [
    Weaponinfo {
        ammo: AmmoType::Noammo,
        upstate: S_PUNCHUP,
        downstate: S_PUNCHDOWN,
        readystate: S_PUNCH,
        atkstate: S_PUNCH1,
        flashstate: S_NULL,
    },
    Weaponinfo {
        ammo: AmmoType::Clip,
        upstate: S_PISTOLUP,
        downstate: S_PISTOLDOWN,
        readystate: S_PISTOL,
        atkstate: S_PISTOL1,
        flashstate: S_PISTOLFLASH,
    },
    Weaponinfo {
        ammo: AmmoType::Shell,
        upstate: S_SGUNUP,
        downstate: S_SGUNDOWN,
        readystate: S_SGUN,
        atkstate: S_SGUN1,
        flashstate: S_SGUNFLASH1,
    },
    Weaponinfo {
        ammo: AmmoType::Clip,
        upstate: S_CHAINUP,
        downstate: S_CHAINDOWN,
        readystate: S_CHAIN,
        atkstate: S_CHAIN1,
        flashstate: S_CHAINFLASH1,
    },
    Weaponinfo {
        ammo: AmmoType::Misl,
        upstate: S_MISSILEUP,
        downstate: S_MISSILEDOWN,
        readystate: S_MISSILE,
        atkstate: S_MISSILE1,
        flashstate: S_MISSILEFLASH1,
    },
    Weaponinfo {
        ammo: AmmoType::Cell,
        upstate: S_PLASMAUP,
        downstate: S_PLASMADOWN,
        readystate: S_PLASMA,
        atkstate: S_PLASMA1,
        flashstate: S_PLASMAFLASH1,
    },
    Weaponinfo {
        ammo: AmmoType::Cell,
        upstate: S_BFGUP,
        downstate: S_BFGDOWN,
        readystate: S_BFG,
        atkstate: S_BFG1,
        flashstate: S_BFGFLASH1,
    },
    Weaponinfo {
        ammo: AmmoType::Noammo,
        upstate: S_SAWUP,
        downstate: S_SAWDOWN,
        readystate: S_SAW,
        atkstate: S_SAW1,
        flashstate: S_NULL,
    },
    Weaponinfo {
        ammo: AmmoType::Shell,
        upstate: S_DSGUNUP,
        downstate: S_DSGUNDOWN,
        readystate: S_DSGUN,
        atkstate: S_DSGUN1,
        flashstate: S_DSGUNFLASH1,
    },
];

pub const S_BFGFLASH1: StateId = 88;
pub const S_BFG1: StateId = 84;
pub const S_PLASMAFLASH1: StateId = 79;
pub const S_PLASMA1: StateId = 77;
pub const S_SAW1: StateId = 71;
pub const S_MISSILEFLASH1: StateId = 63;
pub const S_MISSILE1: StateId = 60;
pub const S_CHAINFLASH1: StateId = 55;
pub const S_DSGUNFLASH1: StateId = 47;
pub const S_DSGUN1: StateId = 35;
pub const S_SGUNFLASH1: StateId = 30;
pub const S_SGUN1: StateId = 21;
pub const S_PISTOLFLASH: StateId = 17;
pub const S_PISTOL1: StateId = 13;
pub const S_PUNCH1: StateId = 5;
#[derive(Copy, Clone)]
pub struct Weaponinfo {
    pub ammo: AmmoType,
    pub upstate: StateId,
    pub downstate: StateId,
    pub readystate: StateId,
    pub atkstate: StateId,
    pub flashstate: StateId,
}
