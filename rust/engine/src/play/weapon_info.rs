//! Weapon info table: ammo type and state indices per weapon (C: d_items.c).
use crate::prelude::*;

static WEAPONINFO: [WeaponInfo; 9] = [
    WeaponInfo {
        ammo: None,
        up_state: StateId::Punchup,
        down_state: StateId::Punchdown,
        ready_state: StateId::Punch,
        attack_state: StateId::Punch1,
        flash_state: None,
    },
    WeaponInfo {
        ammo: Some(AmmoType::Clip),
        up_state: StateId::Pistolup,
        down_state: StateId::Pistoldown,
        ready_state: StateId::Pistol,
        attack_state: StateId::Pistol1,
        flash_state: Some(StateId::Pistolflash),
    },
    WeaponInfo {
        ammo: Some(AmmoType::Shell),
        up_state: StateId::Sgunup,
        down_state: StateId::Sgundown,
        ready_state: StateId::Sgun,
        attack_state: StateId::Sgun1,
        flash_state: Some(StateId::Sgunflash1),
    },
    WeaponInfo {
        ammo: Some(AmmoType::Clip),
        up_state: StateId::Chainup,
        down_state: StateId::Chaindown,
        ready_state: StateId::Chain,
        attack_state: StateId::Chain1,
        flash_state: Some(StateId::Chainflash1),
    },
    WeaponInfo {
        ammo: Some(AmmoType::Misl),
        up_state: StateId::Missileup,
        down_state: StateId::Missiledown,
        ready_state: StateId::Missile,
        attack_state: StateId::Missile1,
        flash_state: Some(StateId::Missileflash1),
    },
    WeaponInfo {
        ammo: Some(AmmoType::Cell),
        up_state: StateId::Plasmaup,
        down_state: StateId::Plasmadown,
        ready_state: StateId::Plasma,
        attack_state: StateId::Plasma1,
        flash_state: Some(StateId::Plasmaflash1),
    },
    WeaponInfo {
        ammo: Some(AmmoType::Cell),
        up_state: StateId::Bfgup,
        down_state: StateId::Bfgdown,
        ready_state: StateId::Bfg,
        attack_state: StateId::Bfg1,
        flash_state: Some(StateId::Bfgflash1),
    },
    WeaponInfo {
        ammo: None,
        up_state: StateId::Sawup,
        down_state: StateId::Sawdown,
        ready_state: StateId::Saw,
        attack_state: StateId::Saw1,
        flash_state: None,
    },
    WeaponInfo {
        ammo: Some(AmmoType::Shell),
        up_state: StateId::Dsgunup,
        down_state: StateId::Dsgundown,
        ready_state: StateId::Dsgun,
        attack_state: StateId::Dsgun1,
        flash_state: Some(StateId::Dsgunflash1),
    },
];

#[derive(Copy, Clone)]
pub struct WeaponInfo {
    /// None for the fist and the chainsaw.
    pub ammo: Option<AmmoType>,
    pub up_state: StateId,
    pub down_state: StateId,
    pub ready_state: StateId,
    pub attack_state: StateId,
    pub flash_state: Option<StateId>,
}
impl WeaponType {
    pub fn info(self) -> &'static WeaponInfo {
        &WEAPONINFO[self]
    }
}
