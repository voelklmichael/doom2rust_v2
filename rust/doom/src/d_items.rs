#![forbid(unsafe_code)]
use crate::types::*;

pub struct DItemsState {
    pub weaponinfo: [weaponinfo_t; 9],
}
impl DItemsState {
    pub const fn new() -> Self {
        Self {
            weaponinfo: [
    weaponinfo_t {
        ammo: am_noammo,
        upstate: S_PUNCHUP as ::core::ffi::c_int,
        downstate: S_PUNCHDOWN as ::core::ffi::c_int,
        readystate: S_PUNCH as ::core::ffi::c_int,
        atkstate: S_PUNCH1 as ::core::ffi::c_int,
        flashstate: S_NULL as ::core::ffi::c_int,
    },
    weaponinfo_t {
        ammo: am_clip,
        upstate: S_PISTOLUP as ::core::ffi::c_int,
        downstate: S_PISTOLDOWN as ::core::ffi::c_int,
        readystate: S_PISTOL as ::core::ffi::c_int,
        atkstate: S_PISTOL1 as ::core::ffi::c_int,
        flashstate: S_PISTOLFLASH as ::core::ffi::c_int,
    },
    weaponinfo_t {
        ammo: am_shell,
        upstate: S_SGUNUP as ::core::ffi::c_int,
        downstate: S_SGUNDOWN as ::core::ffi::c_int,
        readystate: S_SGUN as ::core::ffi::c_int,
        atkstate: S_SGUN1 as ::core::ffi::c_int,
        flashstate: S_SGUNFLASH1 as ::core::ffi::c_int,
    },
    weaponinfo_t {
        ammo: am_clip,
        upstate: S_CHAINUP as ::core::ffi::c_int,
        downstate: S_CHAINDOWN as ::core::ffi::c_int,
        readystate: S_CHAIN as ::core::ffi::c_int,
        atkstate: S_CHAIN1 as ::core::ffi::c_int,
        flashstate: S_CHAINFLASH1 as ::core::ffi::c_int,
    },
    weaponinfo_t {
        ammo: am_misl,
        upstate: S_MISSILEUP as ::core::ffi::c_int,
        downstate: S_MISSILEDOWN as ::core::ffi::c_int,
        readystate: S_MISSILE as ::core::ffi::c_int,
        atkstate: S_MISSILE1 as ::core::ffi::c_int,
        flashstate: S_MISSILEFLASH1 as ::core::ffi::c_int,
    },
    weaponinfo_t {
        ammo: am_cell,
        upstate: S_PLASMAUP as ::core::ffi::c_int,
        downstate: S_PLASMADOWN as ::core::ffi::c_int,
        readystate: S_PLASMA as ::core::ffi::c_int,
        atkstate: S_PLASMA1 as ::core::ffi::c_int,
        flashstate: S_PLASMAFLASH1 as ::core::ffi::c_int,
    },
    weaponinfo_t {
        ammo: am_cell,
        upstate: S_BFGUP as ::core::ffi::c_int,
        downstate: S_BFGDOWN as ::core::ffi::c_int,
        readystate: S_BFG as ::core::ffi::c_int,
        atkstate: S_BFG1 as ::core::ffi::c_int,
        flashstate: S_BFGFLASH1 as ::core::ffi::c_int,
    },
    weaponinfo_t {
        ammo: am_noammo,
        upstate: S_SAWUP as ::core::ffi::c_int,
        downstate: S_SAWDOWN as ::core::ffi::c_int,
        readystate: S_SAW as ::core::ffi::c_int,
        atkstate: S_SAW1 as ::core::ffi::c_int,
        flashstate: S_NULL as ::core::ffi::c_int,
    },
    weaponinfo_t {
        ammo: am_shell,
        upstate: S_DSGUNUP as ::core::ffi::c_int,
        downstate: S_DSGUNDOWN as ::core::ffi::c_int,
        readystate: S_DSGUN as ::core::ffi::c_int,
        atkstate: S_DSGUN1 as ::core::ffi::c_int,
        flashstate: S_DSGUNFLASH1 as ::core::ffi::c_int,
    },
],
        }
    }
}
