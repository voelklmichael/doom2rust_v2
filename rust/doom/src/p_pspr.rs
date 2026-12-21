use crate::types::MobjRef;
use crate::src::g_game::PlayerRef;
use crate::types::*;
use crate::src::m_fixed::{FixedMul};
use crate::src::m_random::{P_Random};
use crate::src::p_enemy::{P_NoiseAlert};
use crate::src::p_inter::{P_DamageMobj};
use crate::src::p_map::{P_AimLineAttack, P_LineAttack};
use crate::src::p_mobj::{P_SetMobjState, P_SpawnMobj, P_SpawnPlayerMissile};
use crate::src::r_main::{R_PointToAngle2};
use crate::src::s_sound::{SoundOrigin, S_StartSound};
use crate::src::game::{GameState};
#[no_mangle]
pub unsafe extern "C" fn P_SetPsprite(g: &mut GameState, 
    player: PlayerRef,
    mut position: ::core::ffi::c_int,
    mut stnum: statenum_t,
) {
    let mut psp: usize = 0;
    let mut state: *mut state_t = ::core::ptr::null_mut::<state_t>();
    psp = position as usize;
    loop {
        if stnum as u64 == 0 {
            player.get_mut(&mut g.g_game).psprites[psp].state = StateRef::of(&g.info, ::core::ptr::null_mut::<state_t>());
            break;
        } else {
            state = (&raw mut g.info.states as *mut state_t).offset(stnum as isize) as *mut state_t;
            player.get_mut(&mut g.g_game).psprites[psp].state = StateRef::of(&g.info, state);
            player.get_mut(&mut g.g_game).psprites[psp].tics = (*state).tics;
            if (*state).misc1 != 0 {
                player.get_mut(&mut g.g_game).psprites[psp].sx = ((*state).misc1 << FRACBITS) as fixed_t;
                player.get_mut(&mut g.g_game).psprites[psp].sy = ((*state).misc2 << FRACBITS) as fixed_t;
            }
            if (*state).action != crate::src::action::Action::None {
                (*state).action.call_weapon(g, player, psp);
                if player.get(&g.g_game).psprites[psp].state.is_none() {
                    break;
                }
            }
            stnum = (*player.get(&g.g_game).psprites[psp].state.ptr(&g.info)).nextstate;
            if !(player.get(&g.g_game).psprites[psp].tics == 0) {
                break;
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_CalcSwing(g: &mut GameState, player: PlayerRef) {
    let mut swing: fixed_t = 0;
    let mut angle: ::core::ffi::c_int = 0;
    swing = player.get(&g.g_game).bob;
    angle = FINEANGLES / 70 as ::core::ffi::c_int * g.p_tick.leveltime & FINEMASK;
    g.p_pspr.swingx = FixedMul(swing, g.tables.finesine[angle as usize]);
    angle = FINEANGLES / 70 as ::core::ffi::c_int * g.p_tick.leveltime
        + FINEANGLES / 2 as ::core::ffi::c_int
        & FINEMASK;
    g.p_pspr.swingy = -FixedMul(g.p_pspr.swingx, g.tables.finesine[angle as usize]);
}
#[no_mangle]
pub unsafe extern "C" fn P_BringUpWeapon(g: &mut GameState, player: PlayerRef) {
    let mut newstate: statenum_t = S_NULL;
    if player.get(&g.g_game).pendingweapon as ::core::ffi::c_uint
        == wp_nochange as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        player.get_mut(&mut g.g_game).pendingweapon = player.get(&g.g_game).readyweapon;
    }
    if player.get(&g.g_game).pendingweapon as ::core::ffi::c_uint
        == wp_chainsaw as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        S_StartSound(g, SoundOrigin::mobj(player.get(&g.g_game).mo.ptr(&g.p_tick)),
            sfx_sawup as ::core::ffi::c_int,
        );
    }
    newstate = g.d_items.weaponinfo[player.get(&g.g_game).pendingweapon as usize].upstate as statenum_t;
    player.get_mut(&mut g.g_game).pendingweapon = wp_nochange;
    player.get_mut(&mut g.g_game).psprites[ps_weapon as ::core::ffi::c_int as usize].sy =
        (128 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    P_SetPsprite(g, player, ps_weapon as ::core::ffi::c_int, newstate);
}
#[no_mangle]
pub unsafe extern "C" fn P_CheckAmmo(g: &mut GameState, player: PlayerRef) -> boolean {
    let mut ammo: ammotype_t = am_clip;
    let mut count: ::core::ffi::c_int = 0;
    ammo = g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].ammo;
    if player.get(&g.g_game).readyweapon as ::core::ffi::c_uint
        == wp_bfg as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        count = deh_bfg_cells_per_shot;
    } else if player.get(&g.g_game).readyweapon as ::core::ffi::c_uint
        == wp_supershotgun as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        count = 2 as ::core::ffi::c_int;
    } else {
        count = 1 as ::core::ffi::c_int;
    }
    if ammo as ::core::ffi::c_uint == am_noammo as ::core::ffi::c_int as ::core::ffi::c_uint
        || player.get(&g.g_game).ammo[ammo as usize] >= count
    {
        return true_0 as boolean;
    }
    loop {
        if player.get(&g.g_game).weaponowned[wp_plasma as ::core::ffi::c_int as usize] != 0
            && player.get(&g.g_game).ammo[am_cell as ::core::ffi::c_int as usize] != 0
            && g.doomstat.gamemode as ::core::ffi::c_uint
                != shareware as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            player.get_mut(&mut g.g_game).pendingweapon = wp_plasma;
        } else if player.get(&g.g_game).weaponowned[wp_supershotgun as ::core::ffi::c_int as usize] != 0
            && player.get(&g.g_game).ammo[am_shell as ::core::ffi::c_int as usize] > 2 as ::core::ffi::c_int
            && g.doomstat.gamemode as ::core::ffi::c_uint
                == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            player.get_mut(&mut g.g_game).pendingweapon = wp_supershotgun;
        } else if player.get(&g.g_game).weaponowned[wp_chaingun as ::core::ffi::c_int as usize] != 0
            && player.get(&g.g_game).ammo[am_clip as ::core::ffi::c_int as usize] != 0
        {
            player.get_mut(&mut g.g_game).pendingweapon = wp_chaingun;
        } else if player.get(&g.g_game).weaponowned[wp_shotgun as ::core::ffi::c_int as usize] != 0
            && player.get(&g.g_game).ammo[am_shell as ::core::ffi::c_int as usize] != 0
        {
            player.get_mut(&mut g.g_game).pendingweapon = wp_shotgun;
        } else if player.get(&g.g_game).ammo[am_clip as ::core::ffi::c_int as usize] != 0 {
            player.get_mut(&mut g.g_game).pendingweapon = wp_pistol;
        } else if player.get(&g.g_game).weaponowned[wp_chainsaw as ::core::ffi::c_int as usize] != 0 {
            player.get_mut(&mut g.g_game).pendingweapon = wp_chainsaw;
        } else if player.get(&g.g_game).weaponowned[wp_missile as ::core::ffi::c_int as usize] != 0
            && player.get(&g.g_game).ammo[am_misl as ::core::ffi::c_int as usize] != 0
        {
            player.get_mut(&mut g.g_game).pendingweapon = wp_missile;
        } else if player.get(&g.g_game).weaponowned[wp_bfg as ::core::ffi::c_int as usize] != 0
            && player.get(&g.g_game).ammo[am_cell as ::core::ffi::c_int as usize] > 40 as ::core::ffi::c_int
            && g.doomstat.gamemode as ::core::ffi::c_uint
                != shareware as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            player.get_mut(&mut g.g_game).pendingweapon = wp_bfg;
        } else {
            player.get_mut(&mut g.g_game).pendingweapon = wp_fist;
        }
        if !(player.get(&g.g_game).pendingweapon as ::core::ffi::c_uint
            == wp_nochange as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            break;
        }
    }
    { let __a2 = g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].downstate as statenum_t; P_SetPsprite(g, player, ps_weapon as ::core::ffi::c_int, __a2); };
    return false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_FireWeapon(g: &mut GameState, player: PlayerRef) {
    let mut newstate: statenum_t = S_NULL;
    if P_CheckAmmo(g, player) == 0 {
        return;
    }
    P_SetMobjState(g, player.get(&g.g_game).mo, S_PLAY_ATK1);
    newstate = g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].atkstate as statenum_t;
    P_SetPsprite(g, player, ps_weapon as ::core::ffi::c_int, newstate);
    P_NoiseAlert(g, player.get(&g.g_game).mo, player.get(&g.g_game).mo);
}
#[no_mangle]
pub unsafe extern "C" fn P_DropWeapon(g: &mut GameState, player: PlayerRef) {
    { let __a2 = g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].downstate as statenum_t; P_SetPsprite(g, player, ps_weapon as ::core::ffi::c_int, __a2); };
}
#[no_mangle]
pub unsafe extern "C" fn A_WeaponReady(g: &mut GameState, player: PlayerRef, psp: usize) {
    let mut newstate: statenum_t = S_NULL;
    let mut angle: ::core::ffi::c_int = 0;
    if g.p_tick.mobj(player.get(&g.g_game).mo).state.ptr(&g.info)
        == (&raw mut g.info.states as *mut state_t).offset(S_PLAY_ATK1 as ::core::ffi::c_int as isize)
            as *mut state_t
        || g.p_tick.mobj(player.get(&g.g_game).mo).state.ptr(&g.info)
            == (&raw mut g.info.states as *mut state_t).offset(S_PLAY_ATK2 as ::core::ffi::c_int as isize)
                as *mut state_t
    {
        P_SetMobjState(g, player.get(&g.g_game).mo, S_PLAY);
    }
    if player.get(&g.g_game).readyweapon as ::core::ffi::c_uint
        == wp_chainsaw as ::core::ffi::c_int as ::core::ffi::c_uint
        && player.get(&g.g_game).psprites[psp].state.ptr(&g.info)
            == (&raw mut g.info.states as *mut state_t).offset(S_SAW as ::core::ffi::c_int as isize)
                as *mut state_t
    {
        S_StartSound(g, SoundOrigin::mobj(player.get(&g.g_game).mo.ptr(&g.p_tick)),
            sfx_sawidl as ::core::ffi::c_int,
        );
    }
    if player.get(&g.g_game).pendingweapon as ::core::ffi::c_uint
        != wp_nochange as ::core::ffi::c_int as ::core::ffi::c_uint
        || player.get(&g.g_game).health == 0
    {
        newstate = g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].downstate as statenum_t;
        P_SetPsprite(g, player, ps_weapon as ::core::ffi::c_int, newstate);
        return;
    }
    if player.get(&g.g_game).cmd.buttons as ::core::ffi::c_int & BT_ATTACK as ::core::ffi::c_int != 0 {
        if player.get(&g.g_game).attackdown == 0
            || player.get(&g.g_game).readyweapon as ::core::ffi::c_uint
                != wp_missile as ::core::ffi::c_int as ::core::ffi::c_uint
                && player.get(&g.g_game).readyweapon as ::core::ffi::c_uint
                    != wp_bfg as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            player.get_mut(&mut g.g_game).attackdown = true_0;
            P_FireWeapon(g, player);
            return;
        }
    } else {
        player.get_mut(&mut g.g_game).attackdown = false_0;
    }
    angle = 128 as ::core::ffi::c_int * g.p_tick.leveltime & FINEMASK;
    player.get_mut(&mut g.g_game).psprites[psp].sx = FRACUNIT + FixedMul(player.get(&g.g_game).bob, g.tables.finesine[2048 + (angle) as usize]);
    angle &= FINEANGLES / 2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    player.get_mut(&mut g.g_game).psprites[psp].sy = 32 as fixed_t * FRACUNIT + FixedMul(player.get(&g.g_game).bob, g.tables.finesine[angle as usize]);
}
#[no_mangle]
pub unsafe extern "C" fn A_ReFire(g: &mut GameState, player: PlayerRef, psp: usize) {
    if player.get(&g.g_game).cmd.buttons as ::core::ffi::c_int & BT_ATTACK as ::core::ffi::c_int != 0
        && player.get(&g.g_game).pendingweapon as ::core::ffi::c_uint
            == wp_nochange as ::core::ffi::c_int as ::core::ffi::c_uint
        && player.get(&g.g_game).health != 0
    {
        player.get_mut(&mut g.g_game).refire += 1;
        P_FireWeapon(g, player);
    } else {
        player.get_mut(&mut g.g_game).refire = 0 as ::core::ffi::c_int;
        P_CheckAmmo(g, player);
    };
}
#[no_mangle]
pub unsafe extern "C" fn A_CheckReload(g: &mut GameState, player: PlayerRef, psp: usize) {
    P_CheckAmmo(g, player);
}
#[no_mangle]
pub unsafe extern "C" fn A_Lower(g: &mut GameState, player: PlayerRef, psp: usize) {
    player.get_mut(&mut g.g_game).psprites[psp].sy += FRACUNIT * 6 as ::core::ffi::c_int;
    if player.get(&g.g_game).psprites[psp].sy < 128 as ::core::ffi::c_int * FRACUNIT {
        return;
    }
    if player.get(&g.g_game).playerstate as ::core::ffi::c_uint
        == PST_DEAD as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        player.get_mut(&mut g.g_game).psprites[psp].sy = (128 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
        return;
    }
    if player.get(&g.g_game).health == 0 {
        P_SetPsprite(g, player, ps_weapon as ::core::ffi::c_int, S_NULL);
        return;
    }
    player.get_mut(&mut g.g_game).readyweapon = player.get(&g.g_game).pendingweapon;
    P_BringUpWeapon(g, player);
}
#[no_mangle]
pub unsafe extern "C" fn A_Raise(g: &mut GameState, player: PlayerRef, psp: usize) {
    let mut newstate: statenum_t = S_NULL;
    player.get_mut(&mut g.g_game).psprites[psp].sy -= FRACUNIT * 6 as ::core::ffi::c_int;
    if player.get(&g.g_game).psprites[psp].sy > 32 as ::core::ffi::c_int * FRACUNIT {
        return;
    }
    player.get_mut(&mut g.g_game).psprites[psp].sy = (32 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    newstate = g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].readystate as statenum_t;
    P_SetPsprite(g, player, ps_weapon as ::core::ffi::c_int, newstate);
}
#[no_mangle]
pub unsafe extern "C" fn A_GunFlash(g: &mut GameState, player: PlayerRef, psp: usize) {
    P_SetMobjState(g, player.get(&g.g_game).mo, S_PLAY_ATK2);
    { let __a2 = g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].flashstate as statenum_t; P_SetPsprite(g, player, ps_flash as ::core::ffi::c_int, __a2); };
}
#[no_mangle]
pub unsafe extern "C" fn A_Punch(g: &mut GameState, player: PlayerRef, psp: usize) {
    let mut angle: angle_t = 0;
    let mut damage: ::core::ffi::c_int = 0;
    let mut slope: ::core::ffi::c_int = 0;
    damage = (P_Random(g) % 10 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
        << 1 as ::core::ffi::c_int;
    if player.get(&g.g_game).powers[pw_strength as ::core::ffi::c_int as usize] != 0 {
        damage *= 10 as ::core::ffi::c_int;
    }
    angle = g.p_tick.mobj(player.get(&g.g_game).mo).angle;
    angle = angle.wrapping_add((P_Random(g) - P_Random(g) << 18 as ::core::ffi::c_int) as angle_t);
    slope = P_AimLineAttack(g, player.get(&g.g_game).mo, angle, MELEERANGE) as ::core::ffi::c_int;
    P_LineAttack(g, player.get(&g.g_game).mo, angle, MELEERANGE, slope as fixed_t, damage);
    if !!g.p_tick.alive(g.p_map.linetarget) {
        S_StartSound(g, SoundOrigin::mobj(player.get(&g.g_game).mo.ptr(&g.p_tick)),
            sfx_punch as ::core::ffi::c_int,
        );
        let (__x1, __y1, __x2, __y2) = (g.p_tick.mobj(player.get(&g.g_game).mo).x, g.p_tick.mobj(player.get(&g.g_game).mo).y, g.p_tick.mobj(g.p_map.linetarget).x, g.p_tick.mobj(g.p_map.linetarget).y);
        let __ang = R_PointToAngle2(g, __x1, __y1, __x2, __y2);
        g.p_tick.mobj_mut(player.get(&g.g_game).mo).angle = __ang;
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_Saw(g: &mut GameState, player: PlayerRef, psp: usize) {
    let mut angle: angle_t = 0;
    let mut damage: ::core::ffi::c_int = 0;
    let mut slope: ::core::ffi::c_int = 0;
    damage =
        2 as ::core::ffi::c_int * (P_Random(g) % 10 as ::core::ffi::c_int + 1 as ::core::ffi::c_int);
    angle = g.p_tick.mobj(player.get(&g.g_game).mo).angle;
    angle = angle.wrapping_add((P_Random(g) - P_Random(g) << 18 as ::core::ffi::c_int) as angle_t);
    slope = P_AimLineAttack(g, player.get(&g.g_game).mo, angle, MELEERANGE + 1 as fixed_t) as ::core::ffi::c_int;
    P_LineAttack(g, 
        player.get(&g.g_game).mo,
        angle,
        MELEERANGE + 1 as fixed_t,
        slope as fixed_t,
        damage,
    );
    if !g.p_tick.alive(g.p_map.linetarget) {
        S_StartSound(g, SoundOrigin::mobj(player.get(&g.g_game).mo.ptr(&g.p_tick)),
            sfx_sawful as ::core::ffi::c_int,
        );
        return;
    }
    S_StartSound(g, SoundOrigin::mobj(player.get(&g.g_game).mo.ptr(&g.p_tick)),
        sfx_sawhit as ::core::ffi::c_int,
    );
    angle = { let __a0 = g.p_tick.mobj(player.get(&g.g_game).mo).x; let __a1 = g.p_tick.mobj(player.get(&g.g_game).mo).y; let __a2 = g.p_tick.mobj(g.p_map.linetarget).x; let __a3 = g.p_tick.mobj(g.p_map.linetarget).y; R_PointToAngle2(g, __a0, __a1, __a2, __a3) };
    if angle.wrapping_sub(g.p_tick.mobj(player.get(&g.g_game).mo).angle) > ANG180 {
        if (angle.wrapping_sub(g.p_tick.mobj(player.get(&g.g_game).mo).angle) as ::core::ffi::c_int)
            < -ANG90 / 20 as ::core::ffi::c_int
        {
            g.p_tick.mobj_mut(player.get(&g.g_game).mo).angle =
                angle.wrapping_add((ANG90 / 21 as ::core::ffi::c_int) as angle_t);
        } else {
            g.p_tick.mobj_mut(player.get(&g.g_game).mo).angle = g.p_tick.mobj(player.get(&g.g_game).mo)
                .angle
                .wrapping_sub((ANG90 / 20 as ::core::ffi::c_int) as angle_t);
        }
    } else if angle.wrapping_sub(g.p_tick.mobj(player.get(&g.g_game).mo).angle)
        > (ANG90 / 20 as ::core::ffi::c_int) as angle_t
    {
        g.p_tick.mobj_mut(player.get(&g.g_game).mo).angle = angle.wrapping_sub((ANG90 / 21 as ::core::ffi::c_int) as angle_t);
    } else {
        g.p_tick.mobj_mut(player.get(&g.g_game).mo).angle = g.p_tick.mobj(player.get(&g.g_game).mo)
            .angle
            .wrapping_add((ANG90 / 20 as ::core::ffi::c_int) as angle_t);
    }
    g.p_tick.mobj_mut(player.get(&g.g_game).mo).flags |= MF_JUSTATTACKED as ::core::ffi::c_int;
}
unsafe extern "C" fn DecreaseAmmo(g: &mut GameState,
    player: PlayerRef,
    mut ammonum: ::core::ffi::c_int,
    mut amount: ::core::ffi::c_int,
) {
    if ammonum < NUMAMMO as ::core::ffi::c_int {
        player.get_mut(&mut g.g_game).ammo[ammonum as usize] -= amount;
    } else {
        player.get_mut(&mut g.g_game).maxammo[(ammonum - NUMAMMO as ::core::ffi::c_int) as usize] -= amount;
    };
}
#[no_mangle]
pub unsafe extern "C" fn A_FireMissile(g: &mut GameState, player: PlayerRef, psp: usize) {
    DecreaseAmmo(g, 
        player,
        g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].ammo as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    P_SpawnPlayerMissile(g, player.get(&g.g_game).mo, MT_ROCKET);
}
#[no_mangle]
pub unsafe extern "C" fn A_FireBFG(g: &mut GameState, player: PlayerRef, psp: usize) {
    DecreaseAmmo(g, 
        player,
        g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].ammo as ::core::ffi::c_int,
        deh_bfg_cells_per_shot,
    );
    P_SpawnPlayerMissile(g, player.get(&g.g_game).mo, MT_BFG);
}
#[no_mangle]
pub unsafe extern "C" fn A_FirePlasma(g: &mut GameState, player: PlayerRef, psp: usize) {
    DecreaseAmmo(g, 
        player,
        g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].ammo as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    { let __a2 = (g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].flashstate
            + (P_Random(g) & 1 as ::core::ffi::c_int)) as statenum_t; P_SetPsprite(g, player, ps_flash as ::core::ffi::c_int, __a2); };
    P_SpawnPlayerMissile(g, player.get(&g.g_game).mo, MT_PLASMA);
}
#[no_mangle]
pub unsafe extern "C" fn P_BulletSlope(g: &mut GameState, mo: MobjRef) {
    let mut an: angle_t = 0;
    an = g.p_tick.mobj(mo).angle;
    g.p_pspr.bulletslope = P_AimLineAttack(g, mo, an, 16 as fixed_t * 64 as fixed_t * FRACUNIT);
    if !g.p_tick.alive(g.p_map.linetarget) {
        an = an.wrapping_add(((1 as ::core::ffi::c_int) << 26 as ::core::ffi::c_int) as angle_t);
        g.p_pspr.bulletslope = P_AimLineAttack(g, mo, an, 16 as fixed_t * 64 as fixed_t * FRACUNIT);
        if !g.p_tick.alive(g.p_map.linetarget) {
            an =
                an.wrapping_sub(((2 as ::core::ffi::c_int) << 26 as ::core::ffi::c_int) as angle_t);
            g.p_pspr.bulletslope = P_AimLineAttack(g, mo, an, 16 as fixed_t * 64 as fixed_t * FRACUNIT);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_GunShot(g: &mut GameState, mo: MobjRef, mut accurate: boolean) {
    let mut angle: angle_t = 0;
    let mut damage: ::core::ffi::c_int = 0;
    damage =
        5 as ::core::ffi::c_int * (P_Random(g) % 3 as ::core::ffi::c_int + 1 as ::core::ffi::c_int);
    angle = g.p_tick.mobj(mo).angle;
    if accurate == 0 {
        angle =
            angle.wrapping_add((P_Random(g) - P_Random(g) << 18 as ::core::ffi::c_int) as angle_t);
    }
    P_LineAttack(g, mo, angle, MISSILERANGE, g.p_pspr.bulletslope, damage);
}
#[no_mangle]
pub unsafe extern "C" fn A_FirePistol(g: &mut GameState, player: PlayerRef, psp: usize) {
    S_StartSound(g, SoundOrigin::mobj(player.get(&g.g_game).mo.ptr(&g.p_tick)),
        sfx_pistol as ::core::ffi::c_int,
    );
    P_SetMobjState(g, player.get(&g.g_game).mo, S_PLAY_ATK2);
    DecreaseAmmo(g, 
        player,
        g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].ammo as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    { let __a2 = g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].flashstate as statenum_t; P_SetPsprite(g, player, ps_flash as ::core::ffi::c_int, __a2); };
    P_BulletSlope(g, player.get(&g.g_game).mo);
    P_GunShot(g, 
        player.get(&g.g_game).mo,
        (player.get(&g.g_game).refire == 0) as ::core::ffi::c_int as boolean,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_FireShotgun(g: &mut GameState, player: PlayerRef, psp: usize) {
    let mut i: ::core::ffi::c_int = 0;
    S_StartSound(g, SoundOrigin::mobj(player.get(&g.g_game).mo.ptr(&g.p_tick)),
        sfx_shotgn as ::core::ffi::c_int,
    );
    P_SetMobjState(g, player.get(&g.g_game).mo, S_PLAY_ATK2);
    DecreaseAmmo(g, 
        player,
        g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].ammo as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    { let __a2 = g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].flashstate as statenum_t; P_SetPsprite(g, player, ps_flash as ::core::ffi::c_int, __a2); };
    P_BulletSlope(g, player.get(&g.g_game).mo);
    i = 0 as ::core::ffi::c_int;
    while i < 7 as ::core::ffi::c_int {
        P_GunShot(g, player.get(&g.g_game).mo, false_0 as boolean);
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_FireShotgun2(g: &mut GameState, player: PlayerRef, psp: usize) {
    let mut i: ::core::ffi::c_int = 0;
    let mut angle: angle_t = 0;
    let mut damage: ::core::ffi::c_int = 0;
    S_StartSound(g, SoundOrigin::mobj(player.get(&g.g_game).mo.ptr(&g.p_tick)),
        sfx_dshtgn as ::core::ffi::c_int,
    );
    P_SetMobjState(g, player.get(&g.g_game).mo, S_PLAY_ATK2);
    DecreaseAmmo(g, 
        player,
        g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].ammo as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
    );
    { let __a2 = g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].flashstate as statenum_t; P_SetPsprite(g, player, ps_flash as ::core::ffi::c_int, __a2); };
    P_BulletSlope(g, player.get(&g.g_game).mo);
    i = 0 as ::core::ffi::c_int;
    while i < 20 as ::core::ffi::c_int {
        damage = 5 as ::core::ffi::c_int
            * (P_Random(g) % 3 as ::core::ffi::c_int + 1 as ::core::ffi::c_int);
        angle = g.p_tick.mobj(player.get(&g.g_game).mo).angle;
        angle =
            angle.wrapping_add((P_Random(g) - P_Random(g) << 19 as ::core::ffi::c_int) as angle_t);
        { let __a0 = player.get(&g.g_game).mo; let __a3 = g.p_pspr.bulletslope
                + ((P_Random(g) as fixed_t - P_Random(g) as fixed_t) << 5 as ::core::ffi::c_int); P_LineAttack(g, __a0, angle, MISSILERANGE, __a3, damage); };
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_FireCGun(g: &mut GameState, player: PlayerRef, psp: usize) {
    S_StartSound(g, SoundOrigin::mobj(player.get(&g.g_game).mo.ptr(&g.p_tick)),
        sfx_pistol as ::core::ffi::c_int,
    );
    if player.get(&g.g_game).ammo[g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].ammo as usize] == 0 {
        return;
    }
    P_SetMobjState(g, player.get(&g.g_game).mo, S_PLAY_ATK2);
    DecreaseAmmo(g, 
        player,
        g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].ammo as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    { let __a2 = (player.get(&g.g_game).psprites[psp].state.index()
            + g.d_items.weaponinfo[player.get(&g.g_game).readyweapon as usize].flashstate as i64
            - S_CHAIN1 as ::core::ffi::c_int as i64) as ::core::ffi::c_long as statenum_t; P_SetPsprite(g, player, ps_flash as ::core::ffi::c_int, __a2); };
    P_BulletSlope(g, player.get(&g.g_game).mo);
    P_GunShot(g, 
        player.get(&g.g_game).mo,
        (player.get(&g.g_game).refire == 0) as ::core::ffi::c_int as boolean,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_Light0(g: &mut GameState, player: PlayerRef, psp: usize) {
    player.get_mut(&mut g.g_game).extralight = 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn A_Light1(g: &mut GameState, player: PlayerRef, psp: usize) {
    player.get_mut(&mut g.g_game).extralight = 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn A_Light2(g: &mut GameState, player: PlayerRef, psp: usize) {
    player.get_mut(&mut g.g_game).extralight = 2 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn A_BFGSpray(g: &mut GameState, mo: MobjRef) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut damage: ::core::ffi::c_int = 0;
    let mut an: angle_t = 0;
    i = 0 as ::core::ffi::c_int;
    while i < 40 as ::core::ffi::c_int {
        an = g.p_tick.mobj(mo)
            .angle
            .wrapping_sub((ANG90 / 2 as ::core::ffi::c_int) as angle_t)
            .wrapping_add((ANG90 / 40 as ::core::ffi::c_int * i) as angle_t);
        P_AimLineAttack(g, 
            g.p_tick.mobj(mo).target,
            an,
            16 as fixed_t * 64 as fixed_t * FRACUNIT,
        );
        if !!g.p_tick.alive(g.p_map.linetarget) {
            { let __a0 = g.p_tick.mobj(g.p_map.linetarget).x; let __a1 = g.p_tick.mobj(g.p_map.linetarget).y; let __a2 = g.p_tick.mobj(g.p_map.linetarget).z + (g.p_tick.mobj(g.p_map.linetarget).height >> 2 as ::core::ffi::c_int); P_SpawnMobj(g, __a0, __a1, __a2, MT_EXTRABFG); };
            damage = 0 as ::core::ffi::c_int;
            j = 0 as ::core::ffi::c_int;
            while j < 15 as ::core::ffi::c_int {
                damage += (P_Random(g) & 7 as ::core::ffi::c_int) + 1 as ::core::ffi::c_int;
                j += 1;
            }
            { let __a0 = g.p_map.linetarget; let __a1 = g.p_tick.mobj(mo).target; let __a2 = g.p_tick.mobj(mo).target; P_DamageMobj(g, __a0, __a1, __a2, damage); };
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_BFGsound(g: &mut GameState, player: PlayerRef, psp: usize) {
    S_StartSound(g, SoundOrigin::mobj(player.get(&g.g_game).mo.ptr(&g.p_tick)),
        sfx_bfg as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn P_SetupPsprites(g: &mut GameState, player: PlayerRef) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < NUMPSPRITES as ::core::ffi::c_int {
        player.get_mut(&mut g.g_game).psprites[i as usize].state = StateRef::of(&g.info, ::core::ptr::null_mut::<state_t>());
        i += 1;
    }
    player.get_mut(&mut g.g_game).pendingweapon = player.get(&g.g_game).readyweapon;
    P_BringUpWeapon(g, player);
}
#[no_mangle]
pub unsafe extern "C" fn P_MovePsprites(g: &mut GameState, player: PlayerRef) {
    let mut i: ::core::ffi::c_int = 0;
    let mut psp: usize = 0;
    let mut state: *mut state_t = ::core::ptr::null_mut::<state_t>();
    psp = 0;
    i = 0 as ::core::ffi::c_int;
    while i < NUMPSPRITES as ::core::ffi::c_int {
        state = player.get(&g.g_game).psprites[psp].state.ptr(&g.info);
        if !state.is_null() {
            if player.get(&g.g_game).psprites[psp].tics != -(1 as ::core::ffi::c_int) {
                player.get_mut(&mut g.g_game).psprites[psp].tics -= 1;
                if player.get(&g.g_game).psprites[psp].tics == 0 {
                    P_SetPsprite(g, player, i, (*player.get(&g.g_game).psprites[psp].state.ptr(&g.info)).nextstate);
                }
            }
        }
        i += 1;
        psp += 1;
    }
    player.get_mut(&mut g.g_game).psprites[ps_flash as ::core::ffi::c_int as usize].sx =
        player.get(&g.g_game).psprites[ps_weapon as ::core::ffi::c_int as usize].sx;
    player.get_mut(&mut g.g_game).psprites[ps_flash as ::core::ffi::c_int as usize].sy =
        player.get(&g.g_game).psprites[ps_weapon as ::core::ffi::c_int as usize].sy;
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
