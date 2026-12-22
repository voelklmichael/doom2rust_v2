//! Player weapon sprites and weapon actions (C: p_pspr.c).
use crate::g_game::PlayerRef;
use crate::m_random::P_Random;
use crate::p_enemy::P_NoiseAlert;
use crate::p_inter::P_DamageMobj;
use crate::p_map::{P_AimLineAttack, P_LineAttack};
use crate::p_mobj::{P_SetMobjState, P_SpawnMobj, P_SpawnPlayerMissile};
use crate::r_main::R_PointToAngle2;
use crate::s_sound::{S_StartSound, SoundOrigin};
use crate::sim::Sim;
use crate::types::MobjRef;
use crate::types::*;
pub fn P_SetPsprite(g: &mut Sim, player: PlayerRef, position: usize, mut stnum: statenum_t) {
    let mut state: state_t;
    let psp = position;
    loop {
        if stnum == S_NULL {
            player.get_mut(&mut g.world.roster).psprites[psp].state = StateRef::NONE;
            break;
        } else {
            state = g.info.states[(stnum) as usize];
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
                .get(&g.info)
                .nextstate;
            if player.get(&g.world.roster).psprites[psp].tics != 0 {
                break;
            }
        }
    }
}
pub fn P_BringUpWeapon(g: &mut Sim, player: PlayerRef) {
    if player.get(&g.world.roster).pendingweapon == wp_nochange {
        player.get_mut(&mut g.world.roster).pendingweapon = player.get(&g.world.roster).readyweapon;
    }
    if player.get(&g.world.roster).pendingweapon == wp_chainsaw {
        S_StartSound(
            g,
            SoundOrigin::mobj(player.get(&g.world.roster).mo),
            sfx_sawup,
        );
    }
    let newstate: statenum_t =
        crate::d_items::WEAPONINFO[player.get(&g.world.roster).pendingweapon].upstate;
    player.get_mut(&mut g.world.roster).pendingweapon = wp_nochange;
    player.get_mut(&mut g.world.roster).psprites[ps_weapon].sy = 128 * FRACUNIT;
    P_SetPsprite(g, player, ps_weapon, newstate);
}
pub fn P_CheckAmmo(g: &mut Sim, player: PlayerRef) -> bool {
    let ammo: ammotype_t = crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].ammo;
    let count: i32 = if player.get(&g.world.roster).readyweapon == wp_bfg {
        deh_bfg_cells_per_shot
    } else if player.get(&g.world.roster).readyweapon == wp_supershotgun {
        2
    } else {
        1
    };
    if ammo == am_noammo || player.get(&g.world.roster).ammo[ammo] >= count {
        return true;
    }
    loop {
        if player.get(&g.world.roster).weaponowned[wp_plasma]
            && player.get(&g.world.roster).ammo[am_cell] != 0
            && g.doomstat.gamemode != shareware
        {
            player.get_mut(&mut g.world.roster).pendingweapon = wp_plasma;
        } else if player.get(&g.world.roster).weaponowned[wp_supershotgun]
            && player.get(&g.world.roster).ammo[am_shell] > 2
            && g.doomstat.gamemode == commercial
        {
            player.get_mut(&mut g.world.roster).pendingweapon = wp_supershotgun;
        } else if player.get(&g.world.roster).weaponowned[wp_chaingun]
            && player.get(&g.world.roster).ammo[am_clip] != 0
        {
            player.get_mut(&mut g.world.roster).pendingweapon = wp_chaingun;
        } else if player.get(&g.world.roster).weaponowned[wp_shotgun]
            && player.get(&g.world.roster).ammo[am_shell] != 0
        {
            player.get_mut(&mut g.world.roster).pendingweapon = wp_shotgun;
        } else if player.get(&g.world.roster).ammo[am_clip] != 0 {
            player.get_mut(&mut g.world.roster).pendingweapon = wp_pistol;
        } else if player.get(&g.world.roster).weaponowned[wp_chainsaw] {
            player.get_mut(&mut g.world.roster).pendingweapon = wp_chainsaw;
        } else if player.get(&g.world.roster).weaponowned[wp_missile]
            && player.get(&g.world.roster).ammo[am_misl] != 0
        {
            player.get_mut(&mut g.world.roster).pendingweapon = wp_missile;
        } else if player.get(&g.world.roster).weaponowned[wp_bfg]
            && player.get(&g.world.roster).ammo[am_cell] > 40
            && g.doomstat.gamemode != shareware
        {
            player.get_mut(&mut g.world.roster).pendingweapon = wp_bfg;
        } else {
            player.get_mut(&mut g.world.roster).pendingweapon = wp_fist;
        }
        if player.get(&g.world.roster).pendingweapon != wp_nochange {
            break;
        }
    }
    {
        let __a2 = crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].downstate;
        P_SetPsprite(g, player, ps_weapon, __a2);
    };
    false
}
pub fn P_FireWeapon(g: &mut Sim, player: PlayerRef) {
    if !P_CheckAmmo(g, player) {
        return;
    }
    P_SetMobjState(g, player.get(&g.world.roster).mo, S_PLAY_ATK1);
    let newstate: statenum_t =
        crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].atkstate;
    P_SetPsprite(g, player, ps_weapon, newstate);
    P_NoiseAlert(
        g,
        player.get(&g.world.roster).mo,
        player.get(&g.world.roster).mo,
    );
}
pub fn P_DropWeapon(g: &mut Sim, player: PlayerRef) {
    {
        let __a2 = crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].downstate;
        P_SetPsprite(g, player, ps_weapon, __a2);
    };
}
pub fn A_WeaponReady(g: &mut Sim, player: PlayerRef, psp: usize) {
    let newstate: statenum_t;
    let mut angle: i32;
    if g.world.thinkers.mobj(player.get(&g.world.roster).mo).state
        == StateRef::from_index(S_PLAY_ATK1)
        || g.world.thinkers.mobj(player.get(&g.world.roster).mo).state
            == StateRef::from_index(S_PLAY_ATK2)
    {
        P_SetMobjState(g, player.get(&g.world.roster).mo, S_PLAY);
    }
    if player.get(&g.world.roster).readyweapon == wp_chainsaw
        && player.get(&g.world.roster).psprites[psp].state == StateRef::from_index(S_SAW)
    {
        S_StartSound(
            g,
            SoundOrigin::mobj(player.get(&g.world.roster).mo),
            sfx_sawidl,
        );
    }
    if player.get(&g.world.roster).pendingweapon != wp_nochange
        || player.get(&g.world.roster).health == 0
    {
        newstate = crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].downstate;
        P_SetPsprite(g, player, ps_weapon, newstate);
        return;
    }
    if player.get(&g.world.roster).cmd.buttons as i32 & BT_ATTACK != 0 {
        if !player.get(&g.world.roster).attackdown
            || player.get(&g.world.roster).readyweapon != wp_missile
                && player.get(&g.world.roster).readyweapon != wp_bfg
        {
            player.get_mut(&mut g.world.roster).attackdown = true;
            P_FireWeapon(g, player);
            return;
        }
    } else {
        player.get_mut(&mut g.world.roster).attackdown = false;
    }
    angle = (128 * g.world.thinkers.leveltime) & FINEMASK;
    player.get_mut(&mut g.world.roster).psprites[psp].sx = FRACUNIT
        + (player.get(&g.world.roster).bob * crate::tables::FINESINE[2048 + (angle) as usize]);
    angle &= FINEANGLES / 2 - 1;
    player.get_mut(&mut g.world.roster).psprites[psp].sy = Fixed(32) * FRACUNIT.0
        + (player.get(&g.world.roster).bob * crate::tables::FINESINE[angle as usize]);
}
pub fn A_ReFire(g: &mut Sim, player: PlayerRef, _psp: usize) {
    if player.get(&g.world.roster).cmd.buttons as i32 & BT_ATTACK != 0
        && player.get(&g.world.roster).pendingweapon == wp_nochange
        && player.get(&g.world.roster).health != 0
    {
        player.get_mut(&mut g.world.roster).refire += 1;
        P_FireWeapon(g, player);
    } else {
        player.get_mut(&mut g.world.roster).refire = 0;
        P_CheckAmmo(g, player);
    };
}
pub fn A_CheckReload(g: &mut Sim, player: PlayerRef, _psp: usize) {
    P_CheckAmmo(g, player);
}
pub fn A_Lower(g: &mut Sim, player: PlayerRef, psp: usize) {
    player.get_mut(&mut g.world.roster).psprites[psp].sy += FRACUNIT * 6;
    if player.get(&g.world.roster).psprites[psp].sy < 128 * FRACUNIT {
        return;
    }
    if player.get(&g.world.roster).playerstate == PST_DEAD {
        player.get_mut(&mut g.world.roster).psprites[psp].sy = 128 * FRACUNIT;
        return;
    }
    if player.get(&g.world.roster).health == 0 {
        P_SetPsprite(g, player, ps_weapon, S_NULL);
        return;
    }
    player.get_mut(&mut g.world.roster).readyweapon = player.get(&g.world.roster).pendingweapon;
    P_BringUpWeapon(g, player);
}
pub fn A_Raise(g: &mut Sim, player: PlayerRef, psp: usize) {
    player.get_mut(&mut g.world.roster).psprites[psp].sy -= FRACUNIT * 6;
    if player.get(&g.world.roster).psprites[psp].sy > 32 * FRACUNIT {
        return;
    }
    player.get_mut(&mut g.world.roster).psprites[psp].sy = 32 * FRACUNIT;
    let newstate: statenum_t =
        crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].readystate;
    P_SetPsprite(g, player, ps_weapon, newstate);
}
pub fn A_GunFlash(g: &mut Sim, player: PlayerRef, _psp: usize) {
    P_SetMobjState(g, player.get(&g.world.roster).mo, S_PLAY_ATK2);
    {
        let __a2 = crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].flashstate;
        P_SetPsprite(g, player, ps_flash, __a2);
    };
}
pub fn A_Punch(g: &mut Sim, player: PlayerRef, _psp: usize) {
    let mut angle: Angle;
    let mut damage: i32;

    damage = (P_Random(g) % 10 + 1) << 1;
    if player.get(&g.world.roster).powers[pw_strength] != 0 {
        damage *= 10;
    }
    angle = g.world.thinkers.mobj(player.get(&g.world.roster).mo).angle;
    angle = angle.wrapping_add(Angle(((P_Random(g) - P_Random(g)) << 18) as u32));
    let aim = P_AimLineAttack(g, player.get(&g.world.roster).mo, angle, MELEERANGE);
    P_LineAttack(
        g,
        player.get(&g.world.roster).mo,
        angle,
        MELEERANGE,
        aim.slope,
        damage,
    );
    if !!g.world.thinkers.alive(aim.target) {
        S_StartSound(
            g,
            SoundOrigin::mobj(player.get(&g.world.roster).mo),
            sfx_punch,
        );
        let (__x1, __y1, __x2, __y2) = (
            g.world.thinkers.mobj(player.get(&g.world.roster).mo).x,
            g.world.thinkers.mobj(player.get(&g.world.roster).mo).y,
            g.world.thinkers.mobj(aim.target).x,
            g.world.thinkers.mobj(aim.target).y,
        );
        let __ang = R_PointToAngle2(__x1, __y1, __x2, __y2);
        g.world
            .thinkers
            .mobj_mut(player.get(&g.world.roster).mo)
            .angle = __ang;
    }
}
pub fn A_Saw(g: &mut Sim, player: PlayerRef, _psp: usize) {
    let mut angle: Angle;

    let damage: i32 = 2 * (P_Random(g) % 10 + 1);
    angle = g.world.thinkers.mobj(player.get(&g.world.roster).mo).angle;
    angle = angle.wrapping_add(Angle(((P_Random(g) - P_Random(g)) << 18) as u32));
    let aim = P_AimLineAttack(
        g,
        player.get(&g.world.roster).mo,
        angle,
        MELEERANGE + Fixed(1),
    );
    P_LineAttack(
        g,
        player.get(&g.world.roster).mo,
        angle,
        Fixed((MELEERANGE + Fixed(1)).0),
        aim.slope,
        damage,
    );
    if !g.world.thinkers.alive(aim.target) {
        S_StartSound(
            g,
            SoundOrigin::mobj(player.get(&g.world.roster).mo),
            sfx_sawful,
        );
        return;
    }
    S_StartSound(
        g,
        SoundOrigin::mobj(player.get(&g.world.roster).mo),
        sfx_sawhit,
    );
    angle = {
        let __a0 = g.world.thinkers.mobj(player.get(&g.world.roster).mo).x;
        let __a1 = g.world.thinkers.mobj(player.get(&g.world.roster).mo).y;
        let __a2 = g.world.thinkers.mobj(aim.target).x;
        let __a3 = g.world.thinkers.mobj(aim.target).y;
        R_PointToAngle2(__a0, __a1, __a2, __a3)
    };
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
        .flags |= MF_JUSTATTACKED;
}
fn DecreaseAmmo(g: &mut Sim, player: PlayerRef, ammonum: ammotype_t, amount: i32) {
    if ammonum != am_noammo {
        player.get_mut(&mut g.world.roster).ammo[ammonum] -= amount;
    } else {
        // C indexes maxammo[am_noammo - NUMAMMO], which is the shell slot.
        player.get_mut(&mut g.world.roster).maxammo[am_shell] -= amount;
    };
}
pub fn A_FireMissile(g: &mut Sim, player: PlayerRef, _psp: usize) {
    DecreaseAmmo(
        g,
        player,
        crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].ammo,
        1,
    );
    P_SpawnPlayerMissile(g, player.get(&g.world.roster).mo, MT_ROCKET);
}
pub fn A_FireBFG(g: &mut Sim, player: PlayerRef, _psp: usize) {
    DecreaseAmmo(
        g,
        player,
        crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].ammo,
        deh_bfg_cells_per_shot,
    );
    P_SpawnPlayerMissile(g, player.get(&g.world.roster).mo, MT_BFG);
}
pub fn A_FirePlasma(g: &mut Sim, player: PlayerRef, _psp: usize) {
    DecreaseAmmo(
        g,
        player,
        crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].ammo,
        1,
    );
    {
        let __a2 = crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].flashstate
            + (P_Random(g) & 1) as statenum_t;
        P_SetPsprite(g, player, ps_flash, __a2);
    };
    P_SpawnPlayerMissile(g, player.get(&g.world.roster).mo, MT_PLASMA);
}
pub fn P_BulletSlope(g: &mut Sim, mo: MobjRef) {
    let mut an: Angle;
    an = g.world.thinkers.mobj(mo).angle;
    let mut aim = P_AimLineAttack(g, mo, an, Fixed(16) * Fixed(64).0 * FRACUNIT.0);
    g.world.weapons.bulletslope = aim.slope;
    if !g.world.thinkers.alive(aim.target) {
        an = an.wrapping_add(Angle((1 << 26) as u32));
        aim = P_AimLineAttack(g, mo, an, Fixed(16) * Fixed(64).0 * FRACUNIT.0);
        g.world.weapons.bulletslope = aim.slope;
        if !g.world.thinkers.alive(aim.target) {
            an = an.wrapping_sub(Angle((2 << 26) as u32));
            aim = P_AimLineAttack(g, mo, an, Fixed(16) * Fixed(64).0 * FRACUNIT.0);
            g.world.weapons.bulletslope = aim.slope;
        }
    }
}
pub fn P_GunShot(g: &mut Sim, mo: MobjRef, accurate: bool) {
    let mut angle: Angle;

    let damage: i32 = 5 * (P_Random(g) % 3 + 1);
    angle = g.world.thinkers.mobj(mo).angle;
    if !accurate {
        angle = angle.wrapping_add(Angle(((P_Random(g) - P_Random(g)) << 18) as u32));
    }
    P_LineAttack(
        g,
        mo,
        angle,
        MISSILERANGE,
        g.world.weapons.bulletslope,
        damage,
    );
}
pub fn A_FirePistol(g: &mut Sim, player: PlayerRef, _psp: usize) {
    S_StartSound(
        g,
        SoundOrigin::mobj(player.get(&g.world.roster).mo),
        sfx_pistol,
    );
    P_SetMobjState(g, player.get(&g.world.roster).mo, S_PLAY_ATK2);
    DecreaseAmmo(
        g,
        player,
        crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].ammo,
        1,
    );
    {
        let __a2 = crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].flashstate;
        P_SetPsprite(g, player, ps_flash, __a2);
    };
    P_BulletSlope(g, player.get(&g.world.roster).mo);
    P_GunShot(
        g,
        player.get(&g.world.roster).mo,
        player.get(&g.world.roster).refire == 0,
    );
}
pub fn A_FireShotgun(g: &mut Sim, player: PlayerRef, _psp: usize) {
    S_StartSound(
        g,
        SoundOrigin::mobj(player.get(&g.world.roster).mo),
        sfx_shotgn,
    );
    P_SetMobjState(g, player.get(&g.world.roster).mo, S_PLAY_ATK2);
    DecreaseAmmo(
        g,
        player,
        crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].ammo,
        1,
    );
    {
        let __a2 = crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].flashstate;
        P_SetPsprite(g, player, ps_flash, __a2);
    };
    P_BulletSlope(g, player.get(&g.world.roster).mo);
    for _ in 0..7 {
        P_GunShot(g, player.get(&g.world.roster).mo, false);
    }
}
pub fn A_FireShotgun2(g: &mut Sim, player: PlayerRef, _psp: usize) {
    let mut angle: Angle;
    let mut damage: i32;
    S_StartSound(
        g,
        SoundOrigin::mobj(player.get(&g.world.roster).mo),
        sfx_dshtgn,
    );
    P_SetMobjState(g, player.get(&g.world.roster).mo, S_PLAY_ATK2);
    DecreaseAmmo(
        g,
        player,
        crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].ammo,
        2,
    );
    {
        let __a2 = crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].flashstate;
        P_SetPsprite(g, player, ps_flash, __a2);
    };
    P_BulletSlope(g, player.get(&g.world.roster).mo);
    for _ in 0..20 {
        damage = 5 * (P_Random(g) % 3 + 1);
        angle = g.world.thinkers.mobj(player.get(&g.world.roster).mo).angle;
        angle = angle.wrapping_add(Angle(((P_Random(g) - P_Random(g)) << 19) as u32));
        {
            let __a0 = player.get(&g.world.roster).mo;
            let __a3 = g.world.weapons.bulletslope + Fixed((P_Random(g) - P_Random(g)) << 5);
            P_LineAttack(g, __a0, angle, MISSILERANGE, __a3, damage);
        };
    }
}
pub fn A_FireCGun(g: &mut Sim, player: PlayerRef, psp: usize) {
    S_StartSound(
        g,
        SoundOrigin::mobj(player.get(&g.world.roster).mo),
        sfx_pistol,
    );
    if player.get(&g.world.roster).ammo
        [crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].ammo as usize]
        == 0
    {
        return;
    }
    P_SetMobjState(g, player.get(&g.world.roster).mo, S_PLAY_ATK2);
    DecreaseAmmo(
        g,
        player,
        crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].ammo,
        1,
    );
    {
        let __a2 = player.get(&g.world.roster).psprites[psp].state.index()
            + crate::d_items::WEAPONINFO[player.get(&g.world.roster).readyweapon].flashstate
            - S_CHAIN1;
        P_SetPsprite(g, player, ps_flash, __a2);
    };
    P_BulletSlope(g, player.get(&g.world.roster).mo);
    P_GunShot(
        g,
        player.get(&g.world.roster).mo,
        player.get(&g.world.roster).refire == 0,
    );
}
pub fn A_Light0(g: &mut Sim, player: PlayerRef, _psp: usize) {
    player.get_mut(&mut g.world.roster).extralight = 0;
}
pub fn A_Light1(g: &mut Sim, player: PlayerRef, _psp: usize) {
    player.get_mut(&mut g.world.roster).extralight = 1;
}
pub fn A_Light2(g: &mut Sim, player: PlayerRef, _psp: usize) {
    player.get_mut(&mut g.world.roster).extralight = 2;
}
pub fn A_BFGSpray(g: &mut Sim, mo: MobjRef) {
    let mut damage: i32;
    let mut an: Angle;
    for i in 0..40 {
        an = g
            .world
            .thinkers
            .mobj(mo)
            .angle
            .wrapping_sub(ANG90 / 2)
            .wrapping_add(ANG90 / 40 * (i as u32));
        let aim = P_AimLineAttack(g, g.world.thinkers.mobj(mo).target, an, 16 * 64 * FRACUNIT);
        if !!g.world.thinkers.alive(aim.target) {
            {
                let __a0 = g.world.thinkers.mobj(aim.target).x;
                let __a1 = g.world.thinkers.mobj(aim.target).y;
                let __a2 = g.world.thinkers.mobj(aim.target).z
                    + Fixed(g.world.thinkers.mobj(aim.target).height >> 2);
                P_SpawnMobj(g, __a0, __a1, __a2, MT_EXTRABFG);
            };
            damage = 0;
            for _ in 0..15 {
                damage += (P_Random(g) & 7) + 1;
            }
            {
                let __a0 = aim.target;
                let __a1 = g.world.thinkers.mobj(mo).target;
                let __a2 = g.world.thinkers.mobj(mo).target;
                P_DamageMobj(g, __a0, __a1, __a2, damage);
            };
        }
    }
}
pub fn A_BFGsound(g: &mut Sim, player: PlayerRef, _psp: usize) {
    S_StartSound(
        g,
        SoundOrigin::mobj(player.get(&g.world.roster).mo),
        sfx_bfg,
    );
}
pub fn P_SetupPsprites(g: &mut Sim, player: PlayerRef) {
    for i in 0..NUMPSPRITES {
        player.get_mut(&mut g.world.roster).psprites[i].state = StateRef::NONE;
    }
    player.get_mut(&mut g.world.roster).pendingweapon = player.get(&g.world.roster).readyweapon;
    P_BringUpWeapon(g, player);
}
pub fn P_MovePsprites(g: &mut Sim, player: PlayerRef) {
    for psp in 0..NUMPSPRITES {
        if !player.get(&g.world.roster).psprites[psp].state.is_none()
            && player.get(&g.world.roster).psprites[psp].tics != -1
        {
            player.get_mut(&mut g.world.roster).psprites[psp].tics -= 1;
            if player.get(&g.world.roster).psprites[psp].tics == 0 {
                P_SetPsprite(
                    g,
                    player,
                    psp,
                    player.get(&g.world.roster).psprites[psp]
                        .state
                        .get(&g.info)
                        .nextstate,
                );
            }
        }
    }
    player.get_mut(&mut g.world.roster).psprites[ps_flash].sx =
        player.get(&g.world.roster).psprites[ps_weapon].sx;
    player.get_mut(&mut g.world.roster).psprites[ps_flash].sy =
        player.get(&g.world.roster).psprites[ps_weapon].sy;
}

pub struct PPsprState {
    pub bulletslope: Fixed,
}
impl PPsprState {
    pub const fn new() -> Self {
        Self {
            bulletslope: Fixed(0),
        }
    }
}
