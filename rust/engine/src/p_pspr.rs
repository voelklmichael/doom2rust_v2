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
            player.get_mut(&mut g.world.roster).psprites[psp].state = StateRef::NONE;
            break;
        } else {
            let state: State = g.info.states[stnum];
            player.get_mut(&mut g.world.roster).psprites[psp].state = StateRef::from_index(stnum);
            player.get_mut(&mut g.world.roster).psprites[psp].tics = state.tics;
            if state.misc1 != 0 {
                player.get_mut(&mut g.world.roster).psprites[psp].sx =
                    Fixed(state.misc1 << FRACBITS);
                player.get_mut(&mut g.world.roster).psprites[psp].sy =
                    Fixed(state.misc2 << FRACBITS);
            }
            if state.action != crate::action::Action::None {
                state.action.call_weapon(g, player, psp);
                if player.get(&g.world.roster).psprites[psp].state.is_none() {
                    break;
                }
            }
            stnum = player.get(&g.world.roster).psprites[psp]
                .state
                .get(g.info)
                .nextstate;
            if player.get(&g.world.roster).psprites[psp].tics != 0 {
                break;
            }
        }
    }
}
pub fn bring_up_weapon(g: &mut Sim, player: PlayerRef) {
    if player.get(&g.world.roster).pendingweapon == WeaponType::Nochange {
        player.get_mut(&mut g.world.roster).pendingweapon = player.get(&g.world.roster).readyweapon;
    }
    if player.get(&g.world.roster).pendingweapon == WeaponType::Chainsaw {
        s_start_sound(
            g,
            SoundOrigin::mobj(player.get(&g.world.roster).mo),
            SFX_SAWUP,
        );
    }
    let newstate: StateId =
        crate::d_items::WEAPONINFO[player.get(&g.world.roster).pendingweapon].upstate;
    player.get_mut(&mut g.world.roster).pendingweapon = WeaponType::Nochange;
    player.get_mut(&mut g.world.roster).psprites[PS_WEAPON].sy = 128 * FRACUNIT;
    set_psprite(g, player, PS_WEAPON, newstate);
}
pub fn check_ammo(g: &mut Sim, player: PlayerRef) -> bool {
    let ammo: AmmoType = crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].ammo;
    let count: i32 = if player.get(&g.world.roster).readyweapon == WeaponType::Bfg {
        DEH_BFG_CELLS_PER_SHOT
    } else if player.get(&g.world.roster).readyweapon == WeaponType::Supershotgun {
        2
    } else {
        1
    };
    if ammo == AmmoType::Noammo || player.get(&g.world.roster).ammo[ammo] >= count {
        return true;
    }
    loop {
        if player.get(&g.world.roster).weaponowned[WeaponType::Plasma]
            && player.get(&g.world.roster).ammo[AmmoType::Cell] != 0
            && g.doomstat.gamemode != GameMode::Shareware
        {
            player.get_mut(&mut g.world.roster).pendingweapon = WeaponType::Plasma;
        } else if player.get(&g.world.roster).weaponowned[WeaponType::Supershotgun]
            && player.get(&g.world.roster).ammo[AmmoType::Shell] > 2
            && g.doomstat.gamemode == GameMode::Commercial
        {
            player.get_mut(&mut g.world.roster).pendingweapon = WeaponType::Supershotgun;
        } else if player.get(&g.world.roster).weaponowned[WeaponType::Chaingun]
            && player.get(&g.world.roster).ammo[AmmoType::Clip] != 0
        {
            player.get_mut(&mut g.world.roster).pendingweapon = WeaponType::Chaingun;
        } else if player.get(&g.world.roster).weaponowned[WeaponType::Shotgun]
            && player.get(&g.world.roster).ammo[AmmoType::Shell] != 0
        {
            player.get_mut(&mut g.world.roster).pendingweapon = WeaponType::Shotgun;
        } else if player.get(&g.world.roster).ammo[AmmoType::Clip] != 0 {
            player.get_mut(&mut g.world.roster).pendingweapon = WeaponType::Pistol;
        } else if player.get(&g.world.roster).weaponowned[WeaponType::Chainsaw] {
            player.get_mut(&mut g.world.roster).pendingweapon = WeaponType::Chainsaw;
        } else if player.get(&g.world.roster).weaponowned[WeaponType::Missile]
            && player.get(&g.world.roster).ammo[AmmoType::Misl] != 0
        {
            player.get_mut(&mut g.world.roster).pendingweapon = WeaponType::Missile;
        } else if player.get(&g.world.roster).weaponowned[WeaponType::Bfg]
            && player.get(&g.world.roster).ammo[AmmoType::Cell] > 40
            && g.doomstat.gamemode != GameMode::Shareware
        {
            player.get_mut(&mut g.world.roster).pendingweapon = WeaponType::Bfg;
        } else {
            player.get_mut(&mut g.world.roster).pendingweapon = WeaponType::Fist;
        }
        if player.get(&g.world.roster).pendingweapon != WeaponType::Nochange {
            break;
        }
    }
    set_psprite(
        g,
        player,
        PS_WEAPON,
        crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].downstate,
    );
    false
}
pub fn fire_weapon(g: &mut Sim, player: PlayerRef) {
    if !check_ammo(g, player) {
        return;
    }
    set_mobj_state(g, player.get(&g.world.roster).mo, S_PLAY_ATK1);
    let newstate: StateId =
        crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].atkstate;
    set_psprite(g, player, PS_WEAPON, newstate);
    noise_alert(
        g,
        player.get(&g.world.roster).mo,
        player.get(&g.world.roster).mo,
    );
}
pub fn drop_weapon(g: &mut Sim, player: PlayerRef) {
    set_psprite(
        g,
        player,
        PS_WEAPON,
        crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].downstate,
    );
}
pub fn action_weapon_ready(g: &mut Sim, player: PlayerRef, psp: usize) {
    if g.world.thinkers.mobj(player.get(&g.world.roster).mo).state
        == StateRef::from_index(S_PLAY_ATK1)
        || g.world.thinkers.mobj(player.get(&g.world.roster).mo).state
            == StateRef::from_index(S_PLAY_ATK2)
    {
        set_mobj_state(g, player.get(&g.world.roster).mo, S_PLAY);
    }
    if player.get(&g.world.roster).readyweapon == WeaponType::Chainsaw
        && player.get(&g.world.roster).psprites[psp].state == StateRef::from_index(S_SAW)
    {
        s_start_sound(
            g,
            SoundOrigin::mobj(player.get(&g.world.roster).mo),
            SFX_SAWIDL,
        );
    }
    if player.get(&g.world.roster).pendingweapon != WeaponType::Nochange
        || player.get(&g.world.roster).health == 0
    {
        let newstate: StateId =
            crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].downstate;
        set_psprite(g, player, PS_WEAPON, newstate);
        return;
    }
    if player.get(&g.world.roster).cmd.buttons & BT_ATTACK != 0 {
        if !player.get(&g.world.roster).attackdown
            || player.get(&g.world.roster).readyweapon != WeaponType::Missile
                && player.get(&g.world.roster).readyweapon != WeaponType::Bfg
        {
            player.get_mut(&mut g.world.roster).attackdown = true;
            fire_weapon(g, player);
            return;
        }
    } else {
        player.get_mut(&mut g.world.roster).attackdown = false;
    }
    let mut angle: i32 = (128 * g.world.thinkers.leveltime) & FINEMASK;
    player.get_mut(&mut g.world.roster).psprites[psp].sx = FRACUNIT
        + (player.get(&g.world.roster).bob * crate::tables::FINESINE[2048 + (angle) as usize]);
    angle &= FINEANGLES / 2 - 1;
    player.get_mut(&mut g.world.roster).psprites[psp].sy = Fixed(32) * FRACUNIT.0
        + (player.get(&g.world.roster).bob * crate::tables::FINESINE[angle as usize]);
}
pub fn action_re_fire(g: &mut Sim, player: PlayerRef, _psp: usize) {
    if player.get(&g.world.roster).cmd.buttons & BT_ATTACK != 0
        && player.get(&g.world.roster).pendingweapon == WeaponType::Nochange
        && player.get(&g.world.roster).health != 0
    {
        player.get_mut(&mut g.world.roster).refire += 1;
        fire_weapon(g, player);
    } else {
        player.get_mut(&mut g.world.roster).refire = 0;
        check_ammo(g, player);
    };
}
pub fn action_check_reload(g: &mut Sim, player: PlayerRef, _psp: usize) {
    check_ammo(g, player);
}
pub fn action_lower(g: &mut Sim, player: PlayerRef, psp: usize) {
    player.get_mut(&mut g.world.roster).psprites[psp].sy += FRACUNIT * 6;
    if player.get(&g.world.roster).psprites[psp].sy < 128 * FRACUNIT {
        return;
    }
    if player.get(&g.world.roster).playerstate == PlayerState::Dead {
        player.get_mut(&mut g.world.roster).psprites[psp].sy = 128 * FRACUNIT;
        return;
    }
    if player.get(&g.world.roster).health == 0 {
        set_psprite(g, player, PS_WEAPON, S_NULL);
        return;
    }
    player.get_mut(&mut g.world.roster).readyweapon = player.get(&g.world.roster).pendingweapon;
    bring_up_weapon(g, player);
}
pub fn action_raise(g: &mut Sim, player: PlayerRef, psp: usize) {
    player.get_mut(&mut g.world.roster).psprites[psp].sy -= FRACUNIT * 6;
    if player.get(&g.world.roster).psprites[psp].sy > 32 * FRACUNIT {
        return;
    }
    player.get_mut(&mut g.world.roster).psprites[psp].sy = 32 * FRACUNIT;
    let newstate: StateId =
        crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].readystate;
    set_psprite(g, player, PS_WEAPON, newstate);
}
pub fn action_gun_flash(g: &mut Sim, player: PlayerRef, _psp: usize) {
    set_mobj_state(g, player.get(&g.world.roster).mo, S_PLAY_ATK2);
    set_psprite(
        g,
        player,
        PS_FLASH,
        crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].flashstate,
    );
}
pub fn action_punch(g: &mut Sim, player: PlayerRef, _psp: usize) {
    let mut damage: i32 = (p_random(g) % 10 + 1) << 1;
    if player.get(&g.world.roster).powers[PowerType::Strength] != 0 {
        damage *= 10;
    }
    let mut angle: Angle = g.world.thinkers.mobj(player.get(&g.world.roster).mo).angle;
    angle = angle.wrapping_add(Angle(((p_random(g) - p_random(g)) << 18) as u32));
    let aim = aim_line_attack(g, player.get(&g.world.roster).mo, angle, MELEERANGE);
    line_attack(
        g,
        player.get(&g.world.roster).mo,
        angle,
        MELEERANGE,
        aim.slope,
        damage,
    );
    if !!g.world.thinkers.alive(aim.target) {
        s_start_sound(
            g,
            SoundOrigin::mobj(player.get(&g.world.roster).mo),
            SFX_PUNCH,
        );
        let (x1, y1, x2, y2) = (
            g.world.thinkers.mobj(player.get(&g.world.roster).mo).x,
            g.world.thinkers.mobj(player.get(&g.world.roster).mo).y,
            g.world.thinkers.mobj(aim.target).x,
            g.world.thinkers.mobj(aim.target).y,
        );
        let angle_to_target = point_to_angle2(x1, y1, x2, y2);
        g.world
            .thinkers
            .mobj_mut(player.get(&g.world.roster).mo)
            .angle = angle_to_target;
    }
}
pub fn action_saw(g: &mut Sim, player: PlayerRef, _psp: usize) {
    let damage: i32 = 2 * (p_random(g) % 10 + 1);
    let mut angle: Angle = g.world.thinkers.mobj(player.get(&g.world.roster).mo).angle;
    angle = angle.wrapping_add(Angle(((p_random(g) - p_random(g)) << 18) as u32));
    let aim = aim_line_attack(
        g,
        player.get(&g.world.roster).mo,
        angle,
        MELEERANGE + Fixed(1),
    );
    line_attack(
        g,
        player.get(&g.world.roster).mo,
        angle,
        Fixed((MELEERANGE + Fixed(1)).0),
        aim.slope,
        damage,
    );
    if !g.world.thinkers.alive(aim.target) {
        s_start_sound(
            g,
            SoundOrigin::mobj(player.get(&g.world.roster).mo),
            SFX_SAWFUL,
        );
        return;
    }
    s_start_sound(
        g,
        SoundOrigin::mobj(player.get(&g.world.roster).mo),
        SFX_SAWHIT,
    );
    angle = point_to_angle2(
        g.world.thinkers.mobj(player.get(&g.world.roster).mo).x,
        g.world.thinkers.mobj(player.get(&g.world.roster).mo).y,
        g.world.thinkers.mobj(aim.target).x,
        g.world.thinkers.mobj(aim.target).y,
    );
    if angle.wrapping_sub(g.world.thinkers.mobj(player.get(&g.world.roster).mo).angle) > ANG180 {
        if angle
            .wrapping_sub(g.world.thinkers.mobj(player.get(&g.world.roster).mo).angle)
            .signed()
            < -ANG90.signed() / 20
        {
            g.world
                .thinkers
                .mobj_mut(player.get(&g.world.roster).mo)
                .angle = angle.wrapping_add(ANG90 / 21);
        } else {
            g.world
                .thinkers
                .mobj_mut(player.get(&g.world.roster).mo)
                .angle = g
                .world
                .thinkers
                .mobj(player.get(&g.world.roster).mo)
                .angle
                .wrapping_sub(ANG90 / 20);
        }
    } else if angle.wrapping_sub(g.world.thinkers.mobj(player.get(&g.world.roster).mo).angle)
        > (ANG90 / 20)
    {
        g.world
            .thinkers
            .mobj_mut(player.get(&g.world.roster).mo)
            .angle = angle.wrapping_sub(ANG90 / 21);
    } else {
        g.world
            .thinkers
            .mobj_mut(player.get(&g.world.roster).mo)
            .angle = g
            .world
            .thinkers
            .mobj(player.get(&g.world.roster).mo)
            .angle
            .wrapping_add(ANG90 / 20);
    }
    g.world
        .thinkers
        .mobj_mut(player.get(&g.world.roster).mo)
        .flags |= MobjFlags::JUSTATTACKED;
}
fn decrease_ammo(g: &mut Sim, player: PlayerRef, ammonum: AmmoType, amount: i32) {
    if ammonum != AmmoType::Noammo {
        player.get_mut(&mut g.world.roster).ammo[ammonum] -= amount;
    } else {
        // C indexes maxammo[am_noammo - NUMAMMO], which is the shell slot.
        player.get_mut(&mut g.world.roster).maxammo[AmmoType::Shell] -= amount;
    };
}
pub fn action_fire_missile(g: &mut Sim, player: PlayerRef, _psp: usize) {
    decrease_ammo(
        g,
        player,
        crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].ammo,
        1,
    );
    spawn_player_missile(g, player.get(&g.world.roster).mo, MobjKind::Rocket);
}
pub fn action_fire_bfg(g: &mut Sim, player: PlayerRef, _psp: usize) {
    decrease_ammo(
        g,
        player,
        crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].ammo,
        DEH_BFG_CELLS_PER_SHOT,
    );
    spawn_player_missile(g, player.get(&g.world.roster).mo, MobjKind::Bfg);
}
pub fn action_fire_plasma(g: &mut Sim, player: PlayerRef, _psp: usize) {
    decrease_ammo(
        g,
        player,
        crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].ammo,
        1,
    );
    {
        let stnum = crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].flashstate
            + (p_random(g) & 1) as StateId;
        set_psprite(g, player, PS_FLASH, stnum);
    }
    spawn_player_missile(g, player.get(&g.world.roster).mo, MobjKind::Plasma);
}
pub fn bullet_slope(g: &mut Sim, mo: MobjRef) {
    let mut an: Angle = g.world.thinkers.mobj(mo).angle;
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
    let mut angle: Angle = g.world.thinkers.mobj(mo).angle;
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
    s_start_sound(
        g,
        SoundOrigin::mobj(player.get(&g.world.roster).mo),
        SFX_PISTOL,
    );
    set_mobj_state(g, player.get(&g.world.roster).mo, S_PLAY_ATK2);
    decrease_ammo(
        g,
        player,
        crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].ammo,
        1,
    );
    set_psprite(
        g,
        player,
        PS_FLASH,
        crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].flashstate,
    );
    bullet_slope(g, player.get(&g.world.roster).mo);
    gun_shot(
        g,
        player.get(&g.world.roster).mo,
        player.get(&g.world.roster).refire == 0,
    );
}
pub fn action_fire_shotgun(g: &mut Sim, player: PlayerRef, _psp: usize) {
    s_start_sound(
        g,
        SoundOrigin::mobj(player.get(&g.world.roster).mo),
        SFX_SHOTGN,
    );
    set_mobj_state(g, player.get(&g.world.roster).mo, S_PLAY_ATK2);
    decrease_ammo(
        g,
        player,
        crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].ammo,
        1,
    );
    set_psprite(
        g,
        player,
        PS_FLASH,
        crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].flashstate,
    );
    bullet_slope(g, player.get(&g.world.roster).mo);
    for _ in 0..7 {
        gun_shot(g, player.get(&g.world.roster).mo, false);
    }
}
pub fn action_fire_shotgun2(g: &mut Sim, player: PlayerRef, _psp: usize) {
    s_start_sound(
        g,
        SoundOrigin::mobj(player.get(&g.world.roster).mo),
        SFX_DSHTGN,
    );
    set_mobj_state(g, player.get(&g.world.roster).mo, S_PLAY_ATK2);
    decrease_ammo(
        g,
        player,
        crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].ammo,
        2,
    );
    set_psprite(
        g,
        player,
        PS_FLASH,
        crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].flashstate,
    );
    bullet_slope(g, player.get(&g.world.roster).mo);
    for _ in 0..20 {
        let damage: i32 = 5 * (p_random(g) % 3 + 1);
        let mut angle: Angle = g.world.thinkers.mobj(player.get(&g.world.roster).mo).angle;
        angle = angle.wrapping_add(Angle(((p_random(g) - p_random(g)) << 19) as u32));
        {
            let t1 = player.get(&g.world.roster).mo;
            let slope = g.world.weapons.bulletslope + Fixed((p_random(g) - p_random(g)) << 5);
            line_attack(g, t1, angle, MISSILERANGE, slope, damage);
        }
    }
}
pub fn action_fire_c_gun(g: &mut Sim, player: PlayerRef, psp: usize) {
    s_start_sound(
        g,
        SoundOrigin::mobj(player.get(&g.world.roster).mo),
        SFX_PISTOL,
    );
    if player.get(&g.world.roster).ammo
        [crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].ammo as usize]
        == 0
    {
        return;
    }
    set_mobj_state(g, player.get(&g.world.roster).mo, S_PLAY_ATK2);
    decrease_ammo(
        g,
        player,
        crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].ammo,
        1,
    );
    set_psprite(
        g,
        player,
        PS_FLASH,
        player.get(&g.world.roster).psprites[psp].state.index()
            + crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].flashstate
            - S_CHAIN1,
    );
    bullet_slope(g, player.get(&g.world.roster).mo);
    gun_shot(
        g,
        player.get(&g.world.roster).mo,
        player.get(&g.world.roster).refire == 0,
    );
}
pub fn action_light0(g: &mut Sim, player: PlayerRef, _psp: usize) {
    player.get_mut(&mut g.world.roster).extralight = 0;
}
pub fn action_light1(g: &mut Sim, player: PlayerRef, _psp: usize) {
    player.get_mut(&mut g.world.roster).extralight = 1;
}
pub fn action_light2(g: &mut Sim, player: PlayerRef, _psp: usize) {
    player.get_mut(&mut g.world.roster).extralight = 2;
}
pub fn action_bfg_spray(g: &mut Sim, mo: MobjRef) {
    for i in 0..40 {
        let an: Angle = g
            .world
            .thinkers
            .mobj(mo)
            .angle
            .wrapping_sub(ANG90 / 2)
            .wrapping_add(ANG90 / 40 * (i as u32));
        let aim = aim_line_attack(g, g.world.thinkers.mobj(mo).target, an, 16 * 64 * FRACUNIT);
        if !!g.world.thinkers.alive(aim.target) {
            spawn_mobj(
                g,
                g.world.thinkers.mobj(aim.target).x,
                g.world.thinkers.mobj(aim.target).y,
                g.world.thinkers.mobj(aim.target).z
                    + Fixed(g.world.thinkers.mobj(aim.target).height >> 2),
                MobjKind::Extrabfg,
            );
            let mut damage: i32 = 0;
            for _ in 0..15 {
                damage += (p_random(g) & 7) + 1;
            }
            damage_mobj(
                g,
                aim.target,
                g.world.thinkers.mobj(mo).target,
                g.world.thinkers.mobj(mo).target,
                damage,
            );
        }
    }
}
pub fn action_bf_gsound(g: &mut Sim, player: PlayerRef, _psp: usize) {
    s_start_sound(
        g,
        SoundOrigin::mobj(player.get(&g.world.roster).mo),
        SFX_BFG,
    );
}
pub fn setup_psprites(g: &mut Sim, player: PlayerRef) {
    for i in 0..NUMPSPRITES {
        player.get_mut(&mut g.world.roster).psprites[i].state = StateRef::NONE;
    }
    player.get_mut(&mut g.world.roster).pendingweapon = player.get(&g.world.roster).readyweapon;
    bring_up_weapon(g, player);
}
pub fn move_psprites(g: &mut Sim, player: PlayerRef) {
    for psp in 0..NUMPSPRITES {
        if !player.get(&g.world.roster).psprites[psp].state.is_none()
            && player.get(&g.world.roster).psprites[psp].tics != -1
        {
            player.get_mut(&mut g.world.roster).psprites[psp].tics -= 1;
            if player.get(&g.world.roster).psprites[psp].tics == 0 {
                set_psprite(
                    g,
                    player,
                    psp,
                    player.get(&g.world.roster).psprites[psp]
                        .state
                        .get(g.info)
                        .nextstate,
                );
            }
        }
    }
    player.get_mut(&mut g.world.roster).psprites[PS_FLASH].sx =
        player.get(&g.world.roster).psprites[PS_WEAPON].sx;
    player.get_mut(&mut g.world.roster).psprites[PS_FLASH].sy =
        player.get(&g.world.roster).psprites[PS_WEAPON].sy;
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
