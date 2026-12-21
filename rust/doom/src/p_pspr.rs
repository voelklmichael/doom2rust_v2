#![forbid(unsafe_code)]
//! Player weapon sprites and weapon actions (C: p_pspr.c).
use crate::src::g_game::PlayerRef;
use crate::src::game::GameState;
use crate::src::m_fixed::FixedMul;
use crate::src::m_random::P_Random;
use crate::src::p_enemy::P_NoiseAlert;
use crate::src::p_inter::P_DamageMobj;
use crate::src::p_map::{P_AimLineAttack, P_LineAttack};
use crate::src::p_mobj::{P_SetMobjState, P_SpawnMobj, P_SpawnPlayerMissile};
use crate::src::r_main::R_PointToAngle2;
use crate::src::s_sound::{S_StartSound, SoundOrigin};
use crate::types::MobjRef;
use crate::types::*;
pub fn P_SetPsprite(g: &mut GameState, player: PlayerRef, position: i32, mut stnum: statenum_t) {
    let mut psp: usize = 0;
    let mut state: state_t = g.info.states[0];
    psp = position as usize;
    loop {
        if stnum as u64 == 0 {
            player.get_mut(&mut g.g_game).psprites[psp].state = StateRef::NONE;
            break;
        } else {
            state = g.info.states[(stnum) as usize];
            player.get_mut(&mut g.g_game).psprites[psp].state = StateRef::from_index(stnum as i64);
            player.get_mut(&mut g.g_game).psprites[psp].tics = state.tics;
            if state.misc1 != 0 {
                player.get_mut(&mut g.g_game).psprites[psp].sx = state.misc1 << FRACBITS;
                player.get_mut(&mut g.g_game).psprites[psp].sy = state.misc2 << FRACBITS;
            }
            if state.action != crate::src::action::Action::None {
                state.action.call_weapon(g, player, psp);
                if player.get(&g.g_game).psprites[psp].state.is_none() {
                    break;
                }
            }
            stnum = player.get(&g.g_game).psprites[psp]
                .state
                .get(&g.info)
                .nextstate;
            if player.get(&g.g_game).psprites[psp].tics != 0 {
                break;
            }
        }
    }
}
pub fn P_CalcSwing(g: &mut GameState, player: PlayerRef) {
    let mut swing: fixed_t = 0;
    let mut angle: i32 = 0;
    swing = player.get(&g.g_game).bob;
    angle = (FINEANGLES / 70 * g.p_tick.leveltime) & FINEMASK;
    g.p_pspr.swingx = FixedMul(swing, g.tables.finesine[angle as usize]);
    angle = (FINEANGLES / 70 * g.p_tick.leveltime + FINEANGLES / 2) & FINEMASK;
    g.p_pspr.swingy = -FixedMul(g.p_pspr.swingx, g.tables.finesine[angle as usize]);
}
pub fn P_BringUpWeapon(g: &mut GameState, player: PlayerRef) {
    let mut newstate: statenum_t = S_NULL;
    if player.get(&g.g_game).pendingweapon == wp_nochange as i32 as u32 {
        player.get_mut(&mut g.g_game).pendingweapon = player.get(&g.g_game).readyweapon;
    }
    if player.get(&g.g_game).pendingweapon == wp_chainsaw as i32 as u32 {
        S_StartSound(
            g,
            SoundOrigin::mobj(player.get(&g.g_game).mo),
            sfx_sawup as i32,
        );
    }
    newstate =
        g.d_items.weaponinfo[player.get(&g.g_game).pendingweapon as usize].upstate as statenum_t;
    player.get_mut(&mut g.g_game).pendingweapon = wp_nochange;
    player.get_mut(&mut g.g_game).psprites[ps_weapon as i32 as usize].sy = 128 * FRACUNIT;
    P_SetPsprite(g, player, ps_weapon as i32, newstate);
}
pub fn P_CheckAmmo(g: &mut GameState, player: PlayerRef) -> bool {
    let mut ammo: ammotype_t = am_clip;
    let mut count: i32 = 0;
    ammo = g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].ammo;
    if player.get(&g.g_game).readyweapon == wp_bfg as i32 as u32 {
        count = deh_bfg_cells_per_shot;
    } else if player.get(&g.g_game).readyweapon == wp_supershotgun as i32 as u32 {
        count = 2;
    } else {
        count = 1;
    }
    if ammo == am_noammo as i32 as u32 || player.get(&g.g_game).ammo[ammo as usize] >= count {
        return true;
    }
    loop {
        if player.get(&g.g_game).weaponowned[wp_plasma as i32 as usize]
            && player.get(&g.g_game).ammo[am_cell as i32 as usize] != 0
            && g.doomstat.gamemode != shareware as i32 as u32
        {
            player.get_mut(&mut g.g_game).pendingweapon = wp_plasma;
        } else if player.get(&g.g_game).weaponowned[wp_supershotgun as i32 as usize]
            && player.get(&g.g_game).ammo[am_shell as i32 as usize] > 2
            && g.doomstat.gamemode == commercial as i32 as u32
        {
            player.get_mut(&mut g.g_game).pendingweapon = wp_supershotgun;
        } else if player.get(&g.g_game).weaponowned[wp_chaingun as i32 as usize]
            && player.get(&g.g_game).ammo[am_clip as i32 as usize] != 0
        {
            player.get_mut(&mut g.g_game).pendingweapon = wp_chaingun;
        } else if player.get(&g.g_game).weaponowned[wp_shotgun as i32 as usize]
            && player.get(&g.g_game).ammo[am_shell as i32 as usize] != 0
        {
            player.get_mut(&mut g.g_game).pendingweapon = wp_shotgun;
        } else if player.get(&g.g_game).ammo[am_clip as i32 as usize] != 0 {
            player.get_mut(&mut g.g_game).pendingweapon = wp_pistol;
        } else if player.get(&g.g_game).weaponowned[wp_chainsaw as i32 as usize] {
            player.get_mut(&mut g.g_game).pendingweapon = wp_chainsaw;
        } else if player.get(&g.g_game).weaponowned[wp_missile as i32 as usize]
            && player.get(&g.g_game).ammo[am_misl as i32 as usize] != 0
        {
            player.get_mut(&mut g.g_game).pendingweapon = wp_missile;
        } else if player.get(&g.g_game).weaponowned[wp_bfg as i32 as usize]
            && player.get(&g.g_game).ammo[am_cell as i32 as usize] > 40
            && g.doomstat.gamemode != shareware as i32 as u32
        {
            player.get_mut(&mut g.g_game).pendingweapon = wp_bfg;
        } else {
            player.get_mut(&mut g.g_game).pendingweapon = wp_fist;
        }
        if player.get(&g.g_game).pendingweapon != wp_nochange as i32 as u32 {
            break;
        }
    }
    {
        let __a2 = g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].downstate
            as statenum_t;
        P_SetPsprite(g, player, ps_weapon as i32, __a2);
    };
    false
}
pub fn P_FireWeapon(g: &mut GameState, player: PlayerRef) {
    let mut newstate: statenum_t = S_NULL;
    if !P_CheckAmmo(g, player) {
        return;
    }
    P_SetMobjState(g, player.get(&g.g_game).mo, S_PLAY_ATK1);
    newstate =
        g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].atkstate as statenum_t;
    P_SetPsprite(g, player, ps_weapon as i32, newstate);
    P_NoiseAlert(g, player.get(&g.g_game).mo, player.get(&g.g_game).mo);
}
pub fn P_DropWeapon(g: &mut GameState, player: PlayerRef) {
    {
        let __a2 = g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].downstate
            as statenum_t;
        P_SetPsprite(g, player, ps_weapon as i32, __a2);
    };
}
pub fn A_WeaponReady(g: &mut GameState, player: PlayerRef, psp: usize) {
    let mut newstate: statenum_t = S_NULL;
    let mut angle: i32 = 0;
    if g.p_tick.mobj(player.get(&g.g_game).mo).state
        == StateRef::from_index((S_PLAY_ATK1 as i32) as i64)
        || g.p_tick.mobj(player.get(&g.g_game).mo).state
            == StateRef::from_index((S_PLAY_ATK2 as i32) as i64)
    {
        P_SetMobjState(g, player.get(&g.g_game).mo, S_PLAY);
    }
    if player.get(&g.g_game).readyweapon == wp_chainsaw as i32 as u32
        && player.get(&g.g_game).psprites[psp].state == StateRef::from_index((S_SAW as i32) as i64)
    {
        S_StartSound(
            g,
            SoundOrigin::mobj(player.get(&g.g_game).mo),
            sfx_sawidl as i32,
        );
    }
    if player.get(&g.g_game).pendingweapon != wp_nochange as i32 as u32
        || player.get(&g.g_game).health == 0
    {
        newstate = g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].downstate
            as statenum_t;
        P_SetPsprite(g, player, ps_weapon as i32, newstate);
        return;
    }
    if player.get(&g.g_game).cmd.buttons as i32 & BT_ATTACK as i32 != 0 {
        if player.get(&g.g_game).attackdown == 0
            || player.get(&g.g_game).readyweapon != wp_missile as i32 as u32
                && player.get(&g.g_game).readyweapon != wp_bfg as i32 as u32
        {
            player.get_mut(&mut g.g_game).attackdown = true_0;
            P_FireWeapon(g, player);
            return;
        }
    } else {
        player.get_mut(&mut g.g_game).attackdown = false_0;
    }
    angle = (128 * g.p_tick.leveltime) & FINEMASK;
    player.get_mut(&mut g.g_game).psprites[psp].sx = FRACUNIT
        + FixedMul(
            player.get(&g.g_game).bob,
            g.tables.finesine[2048 + (angle) as usize],
        );
    angle &= FINEANGLES / 2 - 1;
    player.get_mut(&mut g.g_game).psprites[psp].sy = 32 as fixed_t * FRACUNIT
        + FixedMul(player.get(&g.g_game).bob, g.tables.finesine[angle as usize]);
}
pub fn A_ReFire(g: &mut GameState, player: PlayerRef, _psp: usize) {
    if player.get(&g.g_game).cmd.buttons as i32 & BT_ATTACK as i32 != 0
        && player.get(&g.g_game).pendingweapon == wp_nochange as i32 as u32
        && player.get(&g.g_game).health != 0
    {
        player.get_mut(&mut g.g_game).refire += 1;
        P_FireWeapon(g, player);
    } else {
        player.get_mut(&mut g.g_game).refire = 0;
        P_CheckAmmo(g, player);
    };
}
pub fn A_CheckReload(g: &mut GameState, player: PlayerRef, _psp: usize) {
    P_CheckAmmo(g, player);
}
pub fn A_Lower(g: &mut GameState, player: PlayerRef, psp: usize) {
    player.get_mut(&mut g.g_game).psprites[psp].sy += FRACUNIT * 6;
    if player.get(&g.g_game).psprites[psp].sy < 128 * FRACUNIT {
        return;
    }
    if player.get(&g.g_game).playerstate == PST_DEAD as i32 as u32 {
        player.get_mut(&mut g.g_game).psprites[psp].sy = 128 * FRACUNIT;
        return;
    }
    if player.get(&g.g_game).health == 0 {
        P_SetPsprite(g, player, ps_weapon as i32, S_NULL);
        return;
    }
    player.get_mut(&mut g.g_game).readyweapon = player.get(&g.g_game).pendingweapon;
    P_BringUpWeapon(g, player);
}
pub fn A_Raise(g: &mut GameState, player: PlayerRef, psp: usize) {
    let mut newstate: statenum_t = S_NULL;
    player.get_mut(&mut g.g_game).psprites[psp].sy -= FRACUNIT * 6;
    if player.get(&g.g_game).psprites[psp].sy > 32 * FRACUNIT {
        return;
    }
    player.get_mut(&mut g.g_game).psprites[psp].sy = 32 * FRACUNIT;
    newstate =
        g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].readystate as statenum_t;
    P_SetPsprite(g, player, ps_weapon as i32, newstate);
}
pub fn A_GunFlash(g: &mut GameState, player: PlayerRef, _psp: usize) {
    P_SetMobjState(g, player.get(&g.g_game).mo, S_PLAY_ATK2);
    {
        let __a2 = g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].flashstate
            as statenum_t;
        P_SetPsprite(g, player, ps_flash as i32, __a2);
    };
}
pub fn A_Punch(g: &mut GameState, player: PlayerRef, _psp: usize) {
    let mut angle: angle_t = 0;
    let mut damage: i32 = 0;
    let mut slope: i32 = 0;
    damage = (P_Random(g) % 10 + 1) << 1;
    if player.get(&g.g_game).powers[pw_strength as i32 as usize] != 0 {
        damage *= 10;
    }
    angle = g.p_tick.mobj(player.get(&g.g_game).mo).angle;
    angle = angle.wrapping_add(((P_Random(g) - P_Random(g)) << 18) as angle_t);
    slope = P_AimLineAttack(g, player.get(&g.g_game).mo, angle, MELEERANGE);
    P_LineAttack(
        g,
        player.get(&g.g_game).mo,
        angle,
        MELEERANGE,
        slope,
        damage,
    );
    if !!g.p_tick.alive(g.p_map.linetarget) {
        S_StartSound(
            g,
            SoundOrigin::mobj(player.get(&g.g_game).mo),
            sfx_punch as i32,
        );
        let (__x1, __y1, __x2, __y2) = (
            g.p_tick.mobj(player.get(&g.g_game).mo).x,
            g.p_tick.mobj(player.get(&g.g_game).mo).y,
            g.p_tick.mobj(g.p_map.linetarget).x,
            g.p_tick.mobj(g.p_map.linetarget).y,
        );
        let __ang = R_PointToAngle2(g, __x1, __y1, __x2, __y2);
        g.p_tick.mobj_mut(player.get(&g.g_game).mo).angle = __ang;
    }
}
pub fn A_Saw(g: &mut GameState, player: PlayerRef, _psp: usize) {
    let mut angle: angle_t = 0;
    let mut damage: i32 = 0;
    let mut slope: i32 = 0;
    damage = 2 * (P_Random(g) % 10 + 1);
    angle = g.p_tick.mobj(player.get(&g.g_game).mo).angle;
    angle = angle.wrapping_add(((P_Random(g) - P_Random(g)) << 18) as angle_t);
    slope = P_AimLineAttack(
        g,
        player.get(&g.g_game).mo,
        angle,
        MELEERANGE + 1 as fixed_t,
    );
    P_LineAttack(
        g,
        player.get(&g.g_game).mo,
        angle,
        MELEERANGE + 1,
        slope,
        damage,
    );
    if !g.p_tick.alive(g.p_map.linetarget) {
        S_StartSound(
            g,
            SoundOrigin::mobj(player.get(&g.g_game).mo),
            sfx_sawful as i32,
        );
        return;
    }
    S_StartSound(
        g,
        SoundOrigin::mobj(player.get(&g.g_game).mo),
        sfx_sawhit as i32,
    );
    angle = {
        let __a0 = g.p_tick.mobj(player.get(&g.g_game).mo).x;
        let __a1 = g.p_tick.mobj(player.get(&g.g_game).mo).y;
        let __a2 = g.p_tick.mobj(g.p_map.linetarget).x;
        let __a3 = g.p_tick.mobj(g.p_map.linetarget).y;
        R_PointToAngle2(g, __a0, __a1, __a2, __a3)
    };
    if angle.wrapping_sub(g.p_tick.mobj(player.get(&g.g_game).mo).angle) > ANG180 {
        if (angle.wrapping_sub(g.p_tick.mobj(player.get(&g.g_game).mo).angle) as i32) < -ANG90 / 20
        {
            g.p_tick.mobj_mut(player.get(&g.g_game).mo).angle =
                angle.wrapping_add((ANG90 / 21) as angle_t);
        } else {
            g.p_tick.mobj_mut(player.get(&g.g_game).mo).angle = g
                .p_tick
                .mobj(player.get(&g.g_game).mo)
                .angle
                .wrapping_sub((ANG90 / 20) as angle_t);
        }
    } else if angle.wrapping_sub(g.p_tick.mobj(player.get(&g.g_game).mo).angle)
        > (ANG90 / 20) as angle_t
    {
        g.p_tick.mobj_mut(player.get(&g.g_game).mo).angle =
            angle.wrapping_sub((ANG90 / 21) as angle_t);
    } else {
        g.p_tick.mobj_mut(player.get(&g.g_game).mo).angle = g
            .p_tick
            .mobj(player.get(&g.g_game).mo)
            .angle
            .wrapping_add((ANG90 / 20) as angle_t);
    }
    g.p_tick.mobj_mut(player.get(&g.g_game).mo).flags |= MF_JUSTATTACKED as i32;
}
fn DecreaseAmmo(g: &mut GameState, player: PlayerRef, ammonum: i32, amount: i32) {
    if ammonum < NUMAMMO as i32 {
        player.get_mut(&mut g.g_game).ammo[ammonum as usize] -= amount;
    } else {
        player.get_mut(&mut g.g_game).maxammo[(ammonum - NUMAMMO as i32) as usize] -= amount;
    };
}
pub fn A_FireMissile(g: &mut GameState, player: PlayerRef, _psp: usize) {
    DecreaseAmmo(
        g,
        player,
        g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].ammo as i32,
        1,
    );
    P_SpawnPlayerMissile(g, player.get(&g.g_game).mo, MT_ROCKET);
}
pub fn A_FireBFG(g: &mut GameState, player: PlayerRef, _psp: usize) {
    DecreaseAmmo(
        g,
        player,
        g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].ammo as i32,
        deh_bfg_cells_per_shot,
    );
    P_SpawnPlayerMissile(g, player.get(&g.g_game).mo, MT_BFG);
}
pub fn A_FirePlasma(g: &mut GameState, player: PlayerRef, _psp: usize) {
    DecreaseAmmo(
        g,
        player,
        g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].ammo as i32,
        1,
    );
    {
        let __a2 = (g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].flashstate
            + (P_Random(g) & 1)) as statenum_t;
        P_SetPsprite(g, player, ps_flash as i32, __a2);
    };
    P_SpawnPlayerMissile(g, player.get(&g.g_game).mo, MT_PLASMA);
}
pub fn P_BulletSlope(g: &mut GameState, mo: MobjRef) {
    let mut an: angle_t = 0;
    an = g.p_tick.mobj(mo).angle;
    g.p_pspr.bulletslope = P_AimLineAttack(g, mo, an, 16 as fixed_t * 64 as fixed_t * FRACUNIT);
    if !g.p_tick.alive(g.p_map.linetarget) {
        an = an.wrapping_add((1 << 26) as angle_t);
        g.p_pspr.bulletslope = P_AimLineAttack(g, mo, an, 16 as fixed_t * 64 as fixed_t * FRACUNIT);
        if !g.p_tick.alive(g.p_map.linetarget) {
            an = an.wrapping_sub((2 << 26) as angle_t);
            g.p_pspr.bulletslope =
                P_AimLineAttack(g, mo, an, 16 as fixed_t * 64 as fixed_t * FRACUNIT);
        }
    }
}
pub fn P_GunShot(g: &mut GameState, mo: MobjRef, accurate: bool) {
    let mut angle: angle_t = 0;
    let mut damage: i32 = 0;
    damage = 5 * (P_Random(g) % 3 + 1);
    angle = g.p_tick.mobj(mo).angle;
    if !accurate {
        angle = angle.wrapping_add(((P_Random(g) - P_Random(g)) << 18) as angle_t);
    }
    P_LineAttack(g, mo, angle, MISSILERANGE, g.p_pspr.bulletslope, damage);
}
pub fn A_FirePistol(g: &mut GameState, player: PlayerRef, _psp: usize) {
    S_StartSound(
        g,
        SoundOrigin::mobj(player.get(&g.g_game).mo),
        sfx_pistol as i32,
    );
    P_SetMobjState(g, player.get(&g.g_game).mo, S_PLAY_ATK2);
    DecreaseAmmo(
        g,
        player,
        g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].ammo as i32,
        1,
    );
    {
        let __a2 = g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].flashstate
            as statenum_t;
        P_SetPsprite(g, player, ps_flash as i32, __a2);
    };
    P_BulletSlope(g, player.get(&g.g_game).mo);
    P_GunShot(
        g,
        player.get(&g.g_game).mo,
        player.get(&g.g_game).refire == 0,
    );
}
pub fn A_FireShotgun(g: &mut GameState, player: PlayerRef, _psp: usize) {
    let mut i: i32 = 0;
    S_StartSound(
        g,
        SoundOrigin::mobj(player.get(&g.g_game).mo),
        sfx_shotgn as i32,
    );
    P_SetMobjState(g, player.get(&g.g_game).mo, S_PLAY_ATK2);
    DecreaseAmmo(
        g,
        player,
        g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].ammo as i32,
        1,
    );
    {
        let __a2 = g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].flashstate
            as statenum_t;
        P_SetPsprite(g, player, ps_flash as i32, __a2);
    };
    P_BulletSlope(g, player.get(&g.g_game).mo);
    i = 0;
    while i < 7 {
        P_GunShot(g, player.get(&g.g_game).mo, false);
        i += 1;
    }
}
pub fn A_FireShotgun2(g: &mut GameState, player: PlayerRef, _psp: usize) {
    let mut i: i32 = 0;
    let mut angle: angle_t = 0;
    let mut damage: i32 = 0;
    S_StartSound(
        g,
        SoundOrigin::mobj(player.get(&g.g_game).mo),
        sfx_dshtgn as i32,
    );
    P_SetMobjState(g, player.get(&g.g_game).mo, S_PLAY_ATK2);
    DecreaseAmmo(
        g,
        player,
        g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].ammo as i32,
        2,
    );
    {
        let __a2 = g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].flashstate
            as statenum_t;
        P_SetPsprite(g, player, ps_flash as i32, __a2);
    };
    P_BulletSlope(g, player.get(&g.g_game).mo);
    i = 0;
    while i < 20 {
        damage = 5 * (P_Random(g) % 3 + 1);
        angle = g.p_tick.mobj(player.get(&g.g_game).mo).angle;
        angle = angle.wrapping_add(((P_Random(g) - P_Random(g)) << 19) as angle_t);
        {
            let __a0 = player.get(&g.g_game).mo;
            let __a3 = g.p_pspr.bulletslope + ((P_Random(g) - P_Random(g)) << 5);
            P_LineAttack(g, __a0, angle, MISSILERANGE, __a3, damage);
        };
        i += 1;
    }
}
pub fn A_FireCGun(g: &mut GameState, player: PlayerRef, psp: usize) {
    S_StartSound(
        g,
        SoundOrigin::mobj(player.get(&g.g_game).mo),
        sfx_pistol as i32,
    );
    if player.get(&g.g_game).ammo
        [g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].ammo as usize]
        == 0
    {
        return;
    }
    P_SetMobjState(g, player.get(&g.g_game).mo, S_PLAY_ATK2);
    DecreaseAmmo(
        g,
        player,
        g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].ammo as i32,
        1,
    );
    {
        let __a2 = (player.get(&g.g_game).psprites[psp].state.index()
            + g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].flashstate as i64
            - S_CHAIN1 as i32 as i64) as statenum_t;
        P_SetPsprite(g, player, ps_flash as i32, __a2);
    };
    P_BulletSlope(g, player.get(&g.g_game).mo);
    P_GunShot(
        g,
        player.get(&g.g_game).mo,
        player.get(&g.g_game).refire == 0,
    );
}
pub fn A_Light0(g: &mut GameState, player: PlayerRef, _psp: usize) {
    player.get_mut(&mut g.g_game).extralight = 0;
}
pub fn A_Light1(g: &mut GameState, player: PlayerRef, _psp: usize) {
    player.get_mut(&mut g.g_game).extralight = 1;
}
pub fn A_Light2(g: &mut GameState, player: PlayerRef, _psp: usize) {
    player.get_mut(&mut g.g_game).extralight = 2;
}
pub fn A_BFGSpray(g: &mut GameState, mo: MobjRef) {
    let mut i: i32 = 0;
    let mut j: i32 = 0;
    let mut damage: i32 = 0;
    let mut an: angle_t = 0;
    i = 0;
    while i < 40 {
        an = g
            .p_tick
            .mobj(mo)
            .angle
            .wrapping_sub((ANG90 / 2) as angle_t)
            .wrapping_add((ANG90 / 40 * i) as angle_t);
        P_AimLineAttack(g, g.p_tick.mobj(mo).target, an, 16 * 64 * FRACUNIT);
        if !!g.p_tick.alive(g.p_map.linetarget) {
            {
                let __a0 = g.p_tick.mobj(g.p_map.linetarget).x;
                let __a1 = g.p_tick.mobj(g.p_map.linetarget).y;
                let __a2 = g.p_tick.mobj(g.p_map.linetarget).z
                    + (g.p_tick.mobj(g.p_map.linetarget).height >> 2);
                P_SpawnMobj(g, __a0, __a1, __a2, MT_EXTRABFG);
            };
            damage = 0;
            j = 0;
            while j < 15 {
                damage += (P_Random(g) & 7) + 1;
                j += 1;
            }
            {
                let __a0 = g.p_map.linetarget;
                let __a1 = g.p_tick.mobj(mo).target;
                let __a2 = g.p_tick.mobj(mo).target;
                P_DamageMobj(g, __a0, __a1, __a2, damage);
            };
        }
        i += 1;
    }
}
pub fn A_BFGsound(g: &mut GameState, player: PlayerRef, _psp: usize) {
    S_StartSound(
        g,
        SoundOrigin::mobj(player.get(&g.g_game).mo),
        sfx_bfg as i32,
    );
}
pub fn P_SetupPsprites(g: &mut GameState, player: PlayerRef) {
    let mut i: i32 = 0;
    i = 0;
    while i < NUMPSPRITES as i32 {
        player.get_mut(&mut g.g_game).psprites[i as usize].state = StateRef::NONE;
        i += 1;
    }
    player.get_mut(&mut g.g_game).pendingweapon = player.get(&g.g_game).readyweapon;
    P_BringUpWeapon(g, player);
}
pub fn P_MovePsprites(g: &mut GameState, player: PlayerRef) {
    let mut i: i32 = 0;
    let mut psp: usize = 0;
    psp = 0;
    i = 0;
    while i < NUMPSPRITES as i32 {
        if !player.get(&g.g_game).psprites[psp].state.is_none()
            && player.get(&g.g_game).psprites[psp].tics != -1
        {
            player.get_mut(&mut g.g_game).psprites[psp].tics -= 1;
            if player.get(&g.g_game).psprites[psp].tics == 0 {
                P_SetPsprite(
                    g,
                    player,
                    i,
                    player.get(&g.g_game).psprites[psp]
                        .state
                        .get(&g.info)
                        .nextstate,
                );
            }
        }
        i += 1;
        psp += 1;
    }
    player.get_mut(&mut g.g_game).psprites[ps_flash as i32 as usize].sx =
        player.get(&g.g_game).psprites[ps_weapon as i32 as usize].sx;
    player.get_mut(&mut g.g_game).psprites[ps_flash as i32 as usize].sy =
        player.get(&g.g_game).psprites[ps_weapon as i32 as usize].sy;
}

pub struct PPsprState {
    pub swingx: fixed_t,
    pub swingy: fixed_t,
    pub bulletslope: fixed_t,
}
impl PPsprState {
    pub const fn new() -> Self {
        Self {
            bulletslope: 0,
            swingx: 0,
            swingy: 0,
        }
    }
}
