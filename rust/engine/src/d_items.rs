//! Weapon info table: ammo type and state indices per weapon (C: d_items.c).
use crate::types::*;

static WEAPONINFO: [Weaponinfo; 9] = [
    Weaponinfo {
        ammo: None,
        upstate: StateId::Punchup,
        downstate: StateId::Punchdown,
        readystate: StateId::Punch,
        atkstate: StateId::Punch1,
        flashstate: None,
    },
    Weaponinfo {
        ammo: Some(AmmoType::Clip),
        upstate: StateId::Pistolup,
        downstate: StateId::Pistoldown,
        readystate: StateId::Pistol,
        atkstate: StateId::Pistol1,
        flashstate: Some(StateId::Pistolflash),
    },
    Weaponinfo {
        ammo: Some(AmmoType::Shell),
        upstate: StateId::Sgunup,
        downstate: StateId::Sgundown,
        readystate: StateId::Sgun,
        atkstate: StateId::Sgun1,
        flashstate: Some(StateId::Sgunflash1),
    },
    Weaponinfo {
        ammo: Some(AmmoType::Clip),
        upstate: StateId::Chainup,
        downstate: StateId::Chaindown,
        readystate: StateId::Chain,
        atkstate: StateId::Chain1,
        flashstate: Some(StateId::Chainflash1),
    },
    Weaponinfo {
        ammo: Some(AmmoType::Misl),
        upstate: StateId::Missileup,
        downstate: StateId::Missiledown,
        readystate: StateId::Missile,
        atkstate: StateId::Missile1,
        flashstate: Some(StateId::Missileflash1),
    },
    Weaponinfo {
        ammo: Some(AmmoType::Cell),
        upstate: StateId::Plasmaup,
        downstate: StateId::Plasmadown,
        readystate: StateId::Plasma,
        atkstate: StateId::Plasma1,
        flashstate: Some(StateId::Plasmaflash1),
    },
    Weaponinfo {
        ammo: Some(AmmoType::Cell),
        upstate: StateId::Bfgup,
        downstate: StateId::Bfgdown,
        readystate: StateId::Bfg,
        atkstate: StateId::Bfg1,
        flashstate: Some(StateId::Bfgflash1),
    },
    Weaponinfo {
        ammo: None,
        upstate: StateId::Sawup,
        downstate: StateId::Sawdown,
        readystate: StateId::Saw,
        atkstate: StateId::Saw1,
        flashstate: None,
    },
    Weaponinfo {
        ammo: Some(AmmoType::Shell),
        upstate: StateId::Dsgunup,
        downstate: StateId::Dsgundown,
        readystate: StateId::Dsgun,
        atkstate: StateId::Dsgun1,
        flashstate: Some(StateId::Dsgunflash1),
    },
];

#[derive(Copy, Clone)]
pub struct Weaponinfo {
    /// None for the fist and the chainsaw.
    pub ammo: Option<AmmoType>,
    pub upstate: StateId,
    pub downstate: StateId,
    pub readystate: StateId,
    pub atkstate: StateId,
    pub flashstate: Option<StateId>,
}
impl WeaponType {
    pub fn info(self) -> &'static Weaponinfo {
        &WEAPONINFO[self]
    }
}
