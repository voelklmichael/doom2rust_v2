//! Player weapon sprites and weapon actions (C: p_pspr.c).
use crate::g_game::PlayerRef;
use crate::m_random::p_random;
use crate::p_enemy::noise_alert;
use crate::p_inter::damage_mobj;
use crate::p_map::{aim_line_attack, line_attack};
use crate::p_mobj::{set_mobj_state, spawn_mobj, spawn_player_missile};
use crate::r_main::point_to_angle2;
use crate::s_sound::{s_start_sound, SoundOrigin};
use crate::sim::Sim;
use crate::types::MobjRef;
use crate::types::*;
pub fn set_psprite(g: &mut Sim, player: PlayerRef, position: usize, mut stnum: StateId) {
    let psp = position;
    loop {
        if stnum == S_NULL {
            g.world.roster[player].psprites[psp].state = StateRef::NONE;
            break;
        } else {
            let state: State = g.info.states[stnum];
            g.world.roster[player].psprites[psp].state = StateRef::from_index(stnum);
            g.world.roster[player].psprites[psp].tics = state.tics;
            if state.misc1 != 0 {
                g.world.roster[player].psprites[psp].sx = Fixed(state.misc1 << FRACBITS);
                g.world.roster[player].psprites[psp].sy = Fixed(state.misc2 << FRACBITS);
            }
            if state.action != crate::action::Action::None {
                state.action.call_weapon(g, player, psp);
                if g.world.roster[player].psprites[psp].state.is_none() {
                    break;
                }
            }
            stnum = g.info[g.world.roster[player].psprites[psp].state].nextstate;
            if g.world.roster[player].psprites[psp].tics != 0 {
                break;
            }
        }
    }
}
pub fn bring_up_weapon(g: &mut Sim, player: PlayerRef) {
    if g.world.roster[player].pendingweapon == WeaponType::Nochange {
        g.world.roster[player].pendingweapon = g.world.roster[player].readyweapon;
    }
    if g.world.roster[player].pendingweapon == WeaponType::Chainsaw {
        s_start_sound(g, SoundOrigin::mobj(g.world.roster[player].mo), SFX_SAWUP);
    }
    let newstate: StateId =
        crate::d_items::WEAPONINFO[g.world.roster[player].pendingweapon].upstate;
    g.world.roster[player].pendingweapon = WeaponType::Nochange;
    g.world.roster[player].psprites[PS_WEAPON].sy = 128 * FRACUNIT;
    set_psprite(g, player, PS_WEAPON, newstate);
}
pub fn check_ammo(g: &mut Sim, player: PlayerRef) -> bool {
    let ammo: AmmoType = crate::d_items::WEAPONINFO[g.world.roster[player].readyweapon].ammo;
    let count: i32 = if g.world.roster[player].readyweapon == WeaponType::Bfg {
        DEH_BFG_CELLS_PER_SHOT
    } else if g.world.roster[player].readyweapon == WeaponType::Supershotgun {
        2
    } else {
        1
    };
    if ammo == AmmoType::Noammo || g.world.roster[player].ammo[ammo] >= count {
        return true;
    }
    loop {
        if g.world.roster[player].weaponowned[WeaponType::Plasma]
            && g.world.roster[player].ammo[AmmoType::Cell] != 0
            && g.doomstat.gamemode != GameMode::Shareware
        {
            g.world.roster[player].pendingweapon = WeaponType::Plasma;
        } else if g.world.roster[player].weaponowned[WeaponType::Supershotgun]
            && g.world.roster[player].ammo[AmmoType::Shell] > 2
            && g.doomstat.gamemode == GameMode::Commercial
        {
            g.world.roster[player].pendingweapon = WeaponType::Supershotgun;
        } else if g.world.roster[player].weaponowned[WeaponType::Chaingun]
            && g.world.roster[player].ammo[AmmoType::Clip] != 0
        {
            g.world.roster[player].pendingweapon = WeaponType::Chaingun;
        } else if g.world.roster[player].weaponowned[WeaponType::Shotgun]
            && g.world.roster[player].ammo[AmmoType::Shell] != 0
        {
            g.world.roster[player].pendingweapon = WeaponType::Shotgun;
        } else if g.world.roster[player].ammo[AmmoType::Clip] != 0 {
            g.world.roster[player].pendingweapon = WeaponType::Pistol;
        } else if g.world.roster[player].weaponowned[WeaponType::Chainsaw] {
            g.world.roster[player].pendingweapon = WeaponType::Chainsaw;
        } else if g.world.roster[player].weaponowned[WeaponType::Missile]
            && g.world.roster[player].ammo[AmmoType::Misl] != 0
        {
            g.world.roster[player].pendingweapon = WeaponType::Missile;
        } else if g.world.roster[player].weaponowned[WeaponType::Bfg]
            && g.world.roster[player].ammo[AmmoType::Cell] > 40
            && g.doomstat.gamemode != GameMode::Shareware
        {
            g.world.roster[player].pendingweapon = WeaponType::Bfg;
        } else {
            g.world.roster[player].pendingweapon = WeaponType::Fist;
        }
        if g.world.roster[player].pendingweapon != WeaponType::Nochange {
            break;
        }
    }
    set_psprite(
        g,
        player,
        PS_WEAPON,
        crate::d_items::WEAPONINFO[g.world.roster[player].readyweapon].downstate,
    );
    false
}
pub fn fire_weapon(g: &mut Sim, player: PlayerRef) {
    if !check_ammo(g, player) {
        return;
    }
    set_mobj_state(g, g.world.roster[player].mo, S_PLAY_ATK1);
    let newstate: StateId = crate::d_items::WEAPONINFO[g.world.roster[player].readyweapon].atkstate;
    set_psprite(g, player, PS_WEAPON, newstate);
    noise_alert(g, g.world.roster[player].mo, g.world.roster[player].mo);
}
pub fn drop_weapon(g: &mut Sim, player: PlayerRef) {
    set_psprite(
        g,
        player,
        PS_WEAPON,
        crate::d_items::WEAPONINFO[g.world.roster[player].readyweapon].downstate,
    );
}
pub fn action_weapon_ready(g: &mut Sim, player: PlayerRef, psp: usize) {
    if g.world.thinkers[g.world.roster[player].mo].state == StateRef::from_index(S_PLAY_ATK1)
        || g.world.thinkers[g.world.roster[player].mo].state == StateRef::from_index(S_PLAY_ATK2)
    {
        set_mobj_state(g, g.world.roster[player].mo, S_PLAY);
    }
    if g.world.roster[player].readyweapon == WeaponType::Chainsaw
        && g.world.roster[player].psprites[psp].state == StateRef::from_index(S_SAW)
    {
        s_start_sound(g, SoundOrigin::mobj(g.world.roster[player].mo), SFX_SAWIDL);
    }
    if g.world.roster[player].pendingweapon != WeaponType::Nochange
        || g.world.roster[player].health == 0
    {
        let newstate: StateId =
            crate::d_items::WEAPONINFO[g.world.roster[player].readyweapon].downstate;
        set_psprite(g, player, PS_WEAPON, newstate);
        return;
    }
    if g.world.roster[player].cmd.buttons & BT_ATTACK != 0 {
        if !g.world.roster[player].attackdown
            || g.world.roster[player].readyweapon != WeaponType::Missile
                && g.world.roster[player].readyweapon != WeaponType::Bfg
        {
            g.world.roster[player].attackdown = true;
            fire_weapon(g, player);
            return;
        }
    } else {
        g.world.roster[player].attackdown = false;
    }
    let mut angle: i32 = (128 * g.world.thinkers.leveltime) & FINEMASK;
    g.world.roster[player].psprites[psp].sx =
        FRACUNIT + (g.world.roster[player].bob * crate::tables::FINESINE[2048 + (angle) as usize]);
    angle &= FINEANGLES / 2 - 1;
    g.world.roster[player].psprites[psp].sy = Fixed(32) * FRACUNIT.0
        + (g.world.roster[player].bob * crate::tables::FINESINE[angle as usize]);
}
pub fn action_re_fire(g: &mut Sim, player: PlayerRef, _psp: usize) {
    if g.world.roster[player].cmd.buttons & BT_ATTACK != 0
        && g.world.roster[player].pendingweapon == WeaponType::Nochange
        && g.world.roster[player].health != 0
    {
        g.world.roster[player].refire += 1;
        fire_weapon(g, player);
    } else {
        g.world.roster[player].refire = 0;
        check_ammo(g, player);
    };
}
pub fn action_check_reload(g: &mut Sim, player: PlayerRef, _psp: usize) {
    check_ammo(g, player);
}
pub fn action_lower(g: &mut Sim, player: PlayerRef, psp: usize) {
    g.world.roster[player].psprites[psp].sy += FRACUNIT * 6;
    if g.world.roster[player].psprites[psp].sy < 128 * FRACUNIT {
        return;
    }
    if g.world.roster[player].playerstate == PlayerState::Dead {
        g.world.roster[player].psprites[psp].sy = 128 * FRACUNIT;
        return;
    }
    if g.world.roster[player].health == 0 {
        set_psprite(g, player, PS_WEAPON, S_NULL);
        return;
    }
    g.world.roster[player].readyweapon = g.world.roster[player].pendingweapon;
    bring_up_weapon(g, player);
}
pub fn action_raise(g: &mut Sim, player: PlayerRef, psp: usize) {
    g.world.roster[player].psprites[psp].sy -= FRACUNIT * 6;
    if g.world.roster[player].psprites[psp].sy > 32 * FRACUNIT {
        return;
    }
    g.world.roster[player].psprites[psp].sy = 32 * FRACUNIT;
    let newstate: StateId =
        crate::d_items::WEAPONINFO[g.world.roster[player].readyweapon].readystate;
    set_psprite(g, player, PS_WEAPON, newstate);
}
pub fn action_gun_flash(g: &mut Sim, player: PlayerRef, _psp: usize) {
    set_mobj_state(g, g.world.roster[player].mo, S_PLAY_ATK2);
    set_psprite(
        g,
        player,
        PS_FLASH,
        crate::d_items::WEAPONINFO[g.world.roster[player].readyweapon].flashstate,
    );
}
pub fn action_punch(g: &mut Sim, player: PlayerRef, _psp: usize) {
    let mut damage: i32 = (p_random(g) % 10 + 1) << 1;
    if g.world.roster[player].powers[PowerType::Strength] != 0 {
        damage *= 10;
    }
    let mut angle: Angle = g.world.thinkers[g.world.roster[player].mo].angle;
    angle = angle.wrapping_add(Angle(((p_random(g) - p_random(g)) << 18) as u32));
    let aim = aim_line_attack(g, g.world.roster[player].mo, angle, MELEERANGE);
    line_attack(
        g,
        g.world.roster[player].mo,
        angle,
        MELEERANGE,
        aim.slope,
        damage,
    );
    if !!g.world.thinkers.alive(aim.target) {
        s_start_sound(g, SoundOrigin::mobj(g.world.roster[player].mo), SFX_PUNCH);
        let (x1, y1, x2, y2) = (
            g.world.thinkers[g.world.roster[player].mo].x,
            g.world.thinkers[g.world.roster[player].mo].y,
            g.world.thinkers[aim.target].x,
            g.world.thinkers[aim.target].y,
        );
        let angle_to_target = point_to_angle2(x1, y1, x2, y2);
        g.world.thinkers[g.world.roster[player].mo].angle = angle_to_target;
    }
}
pub fn action_saw(g: &mut Sim, player: PlayerRef, _psp: usize) {
    let damage: i32 = 2 * (p_random(g) % 10 + 1);
    let mut angle: Angle = g.world.thinkers[g.world.roster[player].mo].angle;
    angle = angle.wrapping_add(Angle(((p_random(g) - p_random(g)) << 18) as u32));
    let aim = aim_line_attack(g, g.world.roster[player].mo, angle, MELEERANGE + Fixed(1));
    line_attack(
        g,
        g.world.roster[player].mo,
        angle,
        Fixed((MELEERANGE + Fixed(1)).0),
        aim.slope,
        damage,
    );
    if !g.world.thinkers.alive(aim.target) {
        s_start_sound(g, SoundOrigin::mobj(g.world.roster[player].mo), SFX_SAWFUL);
        return;
    }
    s_start_sound(g, SoundOrigin::mobj(g.world.roster[player].mo), SFX_SAWHIT);
    angle = point_to_angle2(
        g.world.thinkers[g.world.roster[player].mo].x,
        g.world.thinkers[g.world.roster[player].mo].y,
        g.world.thinkers[aim.target].x,
        g.world.thinkers[aim.target].y,
    );
    if angle.wrapping_sub(g.world.thinkers[g.world.roster[player].mo].angle) > ANG180 {
        if angle
            .wrapping_sub(g.world.thinkers[g.world.roster[player].mo].angle)
            .signed()
            < -ANG90.signed() / 20
        {
            g.world.thinkers[g.world.roster[player].mo].angle = angle.wrapping_add(ANG90 / 21);
        } else {
            g.world.thinkers[g.world.roster[player].mo].angle = g.world.thinkers
                [g.world.roster[player].mo]
                .angle
                .wrapping_sub(ANG90 / 20);
        }
    } else if angle.wrapping_sub(g.world.thinkers[g.world.roster[player].mo].angle) > (ANG90 / 20) {
        g.world.thinkers[g.world.roster[player].mo].angle = angle.wrapping_sub(ANG90 / 21);
    } else {
        g.world.thinkers[g.world.roster[player].mo].angle = g.world.thinkers
            [g.world.roster[player].mo]
            .angle
            .wrapping_add(ANG90 / 20);
    }
    g.world.thinkers[g.world.roster[player].mo].flags |= MobjFlags::JUSTATTACKED;
}
fn decrease_ammo(g: &mut Sim, player: PlayerRef, ammonum: AmmoType, amount: i32) {
    if ammonum != AmmoType::Noammo {
        g.world.roster[player].ammo[ammonum] -= amount;
    } else {
        // C indexes maxammo[am_noammo - NUMAMMO], which is the shell slot.
        g.world.roster[player].maxammo[AmmoType::Shell] -= amount;
    };
}
pub fn action_fire_missile(g: &mut Sim, player: PlayerRef, _psp: usize) {
    decrease_ammo(
        g,
        player,
        crate::d_items::WEAPONINFO[g.world.roster[player].readyweapon].ammo,
        1,
    );
    spawn_player_missile(g, g.world.roster[player].mo, MobjKind::Rocket);
}
pub fn action_fire_bfg(g: &mut Sim, player: PlayerRef, _psp: usize) {
    decrease_ammo(
        g,
        player,
        crate::d_items::WEAPONINFO[g.world.roster[player].readyweapon].ammo,
        DEH_BFG_CELLS_PER_SHOT,
    );
    spawn_player_missile(g, g.world.roster[player].mo, MobjKind::Bfg);
}
pub fn action_fire_plasma(g: &mut Sim, player: PlayerRef, _psp: usize) {
    decrease_ammo(
        g,
        player,
        crate::d_items::WEAPONINFO[g.world.roster[player].readyweapon].ammo,
        1,
    );
    {
        let stnum = crate::d_items::WEAPONINFO[g.world.roster[player].readyweapon].flashstate
            + (p_random(g) & 1) as StateId;
        set_psprite(g, player, PS_FLASH, stnum);
    }
    spawn_player_missile(g, g.world.roster[player].mo, MobjKind::Plasma);
}
pub fn bullet_slope(g: &mut Sim, mo: MobjRef) {
    let mut an: Angle = g.world.thinkers[mo].angle;
    let mut aim = aim_line_attack(g, mo, an, Fixed(16) * Fixed(64).0 * FRACUNIT.0);
    g.world.weapons.bulletslope = aim.slope;
    if !g.world.thinkers.alive(aim.target) {
        an = an.wrapping_add(Angle((1 << 26) as u32));
        aim = aim_line_attack(g, mo, an, Fixed(16) * Fixed(64).0 * FRACUNIT.0);
        g.world.weapons.bulletslope = aim.slope;
        if !g.world.thinkers.alive(aim.target) {
            an = an.wrapping_sub(Angle((2 << 26) as u32));
            aim = aim_line_attack(g, mo, an, Fixed(16) * Fixed(64).0 * FRACUNIT.0);
            g.world.weapons.bulletslope = aim.slope;
        }
    }
}
pub fn gun_shot(g: &mut Sim, mo: MobjRef, accurate: bool) {
    let damage: i32 = 5 * (p_random(g) % 3 + 1);
    let mut angle: Angle = g.world.thinkers[mo].angle;
    if !accurate {
        angle = angle.wrapping_add(Angle(((p_random(g) - p_random(g)) << 18) as u32));
    }
    line_attack(
        g,
        mo,
        angle,
        MISSILERANGE,
        g.world.weapons.bulletslope,
        damage,
    );
}
pub fn action_fire_pistol(g: &mut Sim, player: PlayerRef, _psp: usize) {
    s_start_sound(g, SoundOrigin::mobj(g.world.roster[player].mo), SFX_PISTOL);
    set_mobj_state(g, g.world.roster[player].mo, S_PLAY_ATK2);
    decrease_ammo(
        g,
        player,
        crate::d_items::WEAPONINFO[g.world.roster[player].readyweapon].ammo,
        1,
    );
    set_psprite(
        g,
        player,
        PS_FLASH,
        crate::d_items::WEAPONINFO[g.world.roster[player].readyweapon].flashstate,
    );
    bullet_slope(g, g.world.roster[player].mo);
    gun_shot(
        g,
        g.world.roster[player].mo,
        g.world.roster[player].refire == 0,
    );
}
pub fn action_fire_shotgun(g: &mut Sim, player: PlayerRef, _psp: usize) {
    s_start_sound(g, SoundOrigin::mobj(g.world.roster[player].mo), SFX_SHOTGN);
    set_mobj_state(g, g.world.roster[player].mo, S_PLAY_ATK2);
    decrease_ammo(
        g,
        player,
        crate::d_items::WEAPONINFO[g.world.roster[player].readyweapon].ammo,
        1,
    );
    set_psprite(
        g,
        player,
        PS_FLASH,
        crate::d_items::WEAPONINFO[g.world.roster[player].readyweapon].flashstate,
    );
    bullet_slope(g, g.world.roster[player].mo);
    for _ in 0..7 {
        gun_shot(g, g.world.roster[player].mo, false);
    }
}
pub fn action_fire_shotgun2(g: &mut Sim, player: PlayerRef, _psp: usize) {
    s_start_sound(g, SoundOrigin::mobj(g.world.roster[player].mo), SFX_DSHTGN);
    set_mobj_state(g, g.world.roster[player].mo, S_PLAY_ATK2);
    decrease_ammo(
        g,
        player,
        crate::d_items::WEAPONINFO[g.world.roster[player].readyweapon].ammo,
        2,
    );
    set_psprite(
        g,
        player,
        PS_FLASH,
        crate::d_items::WEAPONINFO[g.world.roster[player].readyweapon].flashstate,
    );
    bullet_slope(g, g.world.roster[player].mo);
    for _ in 0..20 {
        let damage: i32 = 5 * (p_random(g) % 3 + 1);
        let mut angle: Angle = g.world.thinkers[g.world.roster[player].mo].angle;
        angle = angle.wrapping_add(Angle(((p_random(g) - p_random(g)) << 19) as u32));
        {
            let t1 = g.world.roster[player].mo;
            let slope = g.world.weapons.bulletslope + Fixed((p_random(g) - p_random(g)) << 5);
            line_attack(g, t1, angle, MISSILERANGE, slope, damage);
        }
    }
}
pub fn action_fire_c_gun(g: &mut Sim, player: PlayerRef, psp: usize) {
    s_start_sound(g, SoundOrigin::mobj(g.world.roster[player].mo), SFX_PISTOL);
    if g.world.roster[player].ammo
        [crate::d_items::WEAPONINFO[g.world.roster[player].readyweapon].ammo as usize]
        == 0
    {
        return;
    }
    set_mobj_state(g, g.world.roster[player].mo, S_PLAY_ATK2);
    decrease_ammo(
        g,
        player,
        crate::d_items::WEAPONINFO[g.world.roster[player].readyweapon].ammo,
        1,
    );
    set_psprite(
        g,
        player,
        PS_FLASH,
        g.world.roster[player].psprites[psp].state.index()
            + crate::d_items::WEAPONINFO[g.world.roster[player].readyweapon].flashstate
            - S_CHAIN1,
    );
    bullet_slope(g, g.world.roster[player].mo);
    gun_shot(
        g,
        g.world.roster[player].mo,
        g.world.roster[player].refire == 0,
    );
}
pub fn action_light0(g: &mut Sim, player: PlayerRef, _psp: usize) {
    g.world.roster[player].extralight = 0;
}
pub fn action_light1(g: &mut Sim, player: PlayerRef, _psp: usize) {
    g.world.roster[player].extralight = 1;
}
pub fn action_light2(g: &mut Sim, player: PlayerRef, _psp: usize) {
    g.world.roster[player].extralight = 2;
}
pub fn action_bfg_spray(g: &mut Sim, mo: MobjRef) {
    for i in 0..40 {
        let an: Angle = g.world.thinkers[mo]
            .angle
            .wrapping_sub(ANG90 / 2)
            .wrapping_add(ANG90 / 40 * (i as u32));
        let aim = aim_line_attack(g, g.world.thinkers[mo].target, an, 16 * 64 * FRACUNIT);
        if !!g.world.thinkers.alive(aim.target) {
            spawn_mobj(
                g,
                g.world.thinkers[aim.target].x,
                g.world.thinkers[aim.target].y,
                g.world.thinkers[aim.target].z + Fixed(g.world.thinkers[aim.target].height >> 2),
                MobjKind::Extrabfg,
            );
            let mut damage: i32 = 0;
            for _ in 0..15 {
                damage += (p_random(g) & 7) + 1;
            }
            damage_mobj(
                g,
                aim.target,
                g.world.thinkers[mo].target,
                g.world.thinkers[mo].target,
                damage,
            );
        }
    }
}
pub fn action_bf_gsound(g: &mut Sim, player: PlayerRef, _psp: usize) {
    s_start_sound(g, SoundOrigin::mobj(g.world.roster[player].mo), SFX_BFG);
}
pub fn setup_psprites(g: &mut Sim, player: PlayerRef) {
    for psp in &mut g.world.roster[player].psprites {
        psp.state = StateRef::NONE;
    }
    g.world.roster[player].pendingweapon = g.world.roster[player].readyweapon;
    bring_up_weapon(g, player);
}
pub fn move_psprites(g: &mut Sim, player: PlayerRef) {
    for psp in 0..NUMPSPRITES {
        if !g.world.roster[player].psprites[psp].state.is_none()
            && g.world.roster[player].psprites[psp].tics != -1
        {
            g.world.roster[player].psprites[psp].tics -= 1;
            if g.world.roster[player].psprites[psp].tics == 0 {
                set_psprite(
                    g,
                    player,
                    psp,
                    g.info[g.world.roster[player].psprites[psp].state].nextstate,
                );
            }
        }
    }
    g.world.roster[player].psprites[PS_FLASH].sx = g.world.roster[player].psprites[PS_WEAPON].sx;
    g.world.roster[player].psprites[PS_FLASH].sy = g.world.roster[player].psprites[PS_WEAPON].sy;
}

pub struct Weapons {
    pub bulletslope: Fixed,
}
impl Weapons {
    pub const fn new() -> Self {
        Self {
            bulletslope: Fixed(0),
        }
    }
}

pub const S_PLAY_ATK2: StateId = 155;
pub const SFX_PUNCH: SfxId = 83;
pub const SFX_SAWHIT: SfxId = 13;
pub const SFX_SAWFUL: SfxId = 12;
pub const SFX_SAWIDL: SfxId = 11;
pub const SFX_SAWUP: SfxId = 10;
pub const SFX_BFG: SfxId = 9;
pub const PS_FLASH: usize = 1;
pub const PS_WEAPON: usize = 0;
pub const DEH_DEFAULT_BFG_CELLS_PER_SHOT: i32 = 40;
pub const DEH_BFG_CELLS_PER_SHOT: i32 = DEH_DEFAULT_BFG_CELLS_PER_SHOT;
