use crate::types::MobjRef;
use crate::types::*;
use crate::src::m_fixed::{FixedMul};
use crate::src::m_random::{P_Random};
use crate::src::p_enemy::{P_NoiseAlert};
use crate::src::p_inter::{P_DamageMobj};
use crate::src::p_map::{P_AimLineAttack, P_LineAttack};
use crate::src::p_mobj::{P_SetMobjState, P_SpawnMobj, P_SpawnPlayerMissile};
use crate::src::r_main::{R_PointToAngle2};
use crate::src::s_sound::{S_StartSound};
use crate::src::game::{GameState};
#[no_mangle]
pub unsafe extern "C" fn P_SetPsprite(g: &mut GameState, 
    mut player: *mut player_t,
    mut position: ::core::ffi::c_int,
    mut stnum: statenum_t,
) {
    let mut psp: *mut pspdef_t = ::core::ptr::null_mut::<pspdef_t>();
    let mut state: *mut state_t = ::core::ptr::null_mut::<state_t>();
    psp = (&raw mut (*player).psprites as *mut pspdef_t).offset(position as isize) as *mut pspdef_t;
    loop {
        if stnum as u64 == 0 {
            (*psp).state = ::core::ptr::null_mut::<state_t>();
            break;
        } else {
            state = (&raw mut g.info.states as *mut state_t).offset(stnum as isize) as *mut state_t;
            (*psp).state = state;
            (*psp).tics = (*state).tics;
            if (*state).misc1 != 0 {
                (*psp).sx = ((*state).misc1 << FRACBITS) as fixed_t;
                (*psp).sy = ((*state).misc2 << FRACBITS) as fixed_t;
            }
            if (*state).action != crate::src::action::Action::None {
                (*state).action.call_weapon(g, player, psp);
                if (*psp).state.is_null() {
                    break;
                }
            }
            stnum = (*(*psp).state).nextstate;
            if !((*psp).tics == 0) {
                break;
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_CalcSwing(g: &mut GameState, mut player: *mut player_t) {
    let mut swing: fixed_t = 0;
    let mut angle: ::core::ffi::c_int = 0;
    swing = (*player).bob;
    angle = FINEANGLES / 70 as ::core::ffi::c_int * g.p_tick.leveltime & FINEMASK;
    g.p_pspr.swingx = FixedMul(swing, g.tables.finesine[angle as usize]);
    angle = FINEANGLES / 70 as ::core::ffi::c_int * g.p_tick.leveltime
        + FINEANGLES / 2 as ::core::ffi::c_int
        & FINEMASK;
    g.p_pspr.swingy = -FixedMul(g.p_pspr.swingx, g.tables.finesine[angle as usize]);
}
#[no_mangle]
pub unsafe extern "C" fn P_BringUpWeapon(g: &mut GameState, mut player: *mut player_t) {
    let mut newstate: statenum_t = S_NULL;
    if (*player).pendingweapon as ::core::ffi::c_uint
        == wp_nochange as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*player).pendingweapon = (*player).readyweapon;
    }
    if (*player).pendingweapon as ::core::ffi::c_uint
        == wp_chainsaw as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        S_StartSound(g, 
            (*player).mo.ptr(&g.p_tick) as *mut ::core::ffi::c_void,
            sfx_sawup as ::core::ffi::c_int,
        );
    }
    newstate = g.d_items.weaponinfo[(*player).pendingweapon as usize].upstate as statenum_t;
    (*player).pendingweapon = wp_nochange;
    (*player).psprites[ps_weapon as ::core::ffi::c_int as usize].sy =
        (128 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    P_SetPsprite(g, player, ps_weapon as ::core::ffi::c_int, newstate);
}
#[no_mangle]
pub unsafe extern "C" fn P_CheckAmmo(g: &mut GameState, mut player: *mut player_t) -> boolean {
    let mut ammo: ammotype_t = am_clip;
    let mut count: ::core::ffi::c_int = 0;
    ammo = g.d_items.weaponinfo[(*player).readyweapon as usize].ammo;
    if (*player).readyweapon as ::core::ffi::c_uint
        == wp_bfg as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        count = deh_bfg_cells_per_shot;
    } else if (*player).readyweapon as ::core::ffi::c_uint
        == wp_supershotgun as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        count = 2 as ::core::ffi::c_int;
    } else {
        count = 1 as ::core::ffi::c_int;
    }
    if ammo as ::core::ffi::c_uint == am_noammo as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*player).ammo[ammo as usize] >= count
    {
        return true_0 as boolean;
    }
    loop {
        if (*player).weaponowned[wp_plasma as ::core::ffi::c_int as usize] != 0
            && (*player).ammo[am_cell as ::core::ffi::c_int as usize] != 0
            && g.doomstat.gamemode as ::core::ffi::c_uint
                != shareware as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*player).pendingweapon = wp_plasma;
        } else if (*player).weaponowned[wp_supershotgun as ::core::ffi::c_int as usize] != 0
            && (*player).ammo[am_shell as ::core::ffi::c_int as usize] > 2 as ::core::ffi::c_int
            && g.doomstat.gamemode as ::core::ffi::c_uint
                == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*player).pendingweapon = wp_supershotgun;
        } else if (*player).weaponowned[wp_chaingun as ::core::ffi::c_int as usize] != 0
            && (*player).ammo[am_clip as ::core::ffi::c_int as usize] != 0
        {
            (*player).pendingweapon = wp_chaingun;
        } else if (*player).weaponowned[wp_shotgun as ::core::ffi::c_int as usize] != 0
            && (*player).ammo[am_shell as ::core::ffi::c_int as usize] != 0
        {
            (*player).pendingweapon = wp_shotgun;
        } else if (*player).ammo[am_clip as ::core::ffi::c_int as usize] != 0 {
            (*player).pendingweapon = wp_pistol;
        } else if (*player).weaponowned[wp_chainsaw as ::core::ffi::c_int as usize] != 0 {
            (*player).pendingweapon = wp_chainsaw;
        } else if (*player).weaponowned[wp_missile as ::core::ffi::c_int as usize] != 0
            && (*player).ammo[am_misl as ::core::ffi::c_int as usize] != 0
        {
            (*player).pendingweapon = wp_missile;
        } else if (*player).weaponowned[wp_bfg as ::core::ffi::c_int as usize] != 0
            && (*player).ammo[am_cell as ::core::ffi::c_int as usize] > 40 as ::core::ffi::c_int
            && g.doomstat.gamemode as ::core::ffi::c_uint
                != shareware as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*player).pendingweapon = wp_bfg;
        } else {
            (*player).pendingweapon = wp_fist;
        }
        if !((*player).pendingweapon as ::core::ffi::c_uint
            == wp_nochange as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            break;
        }
    }
    P_SetPsprite(g.alias(), 
        player,
        ps_weapon as ::core::ffi::c_int,
        g.d_items.weaponinfo[(*player).readyweapon as usize].downstate as statenum_t,
    );
    return false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_FireWeapon(g: &mut GameState, mut player: *mut player_t) {
    let mut newstate: statenum_t = S_NULL;
    if P_CheckAmmo(g, player) == 0 {
        return;
    }
    P_SetMobjState(g, MobjRef::of((*player).mo.ptr(&g.p_tick)), S_PLAY_ATK1);
    newstate = g.d_items.weaponinfo[(*player).readyweapon as usize].atkstate as statenum_t;
    P_SetPsprite(g, player, ps_weapon as ::core::ffi::c_int, newstate);
    P_NoiseAlert(g, MobjRef::of((*player).mo.ptr(&g.p_tick)), MobjRef::of((*player).mo.ptr(&g.p_tick)));
}
#[no_mangle]
pub unsafe extern "C" fn P_DropWeapon(g: &mut GameState, mut player: *mut player_t) {
    P_SetPsprite(g.alias(), 
        player,
        ps_weapon as ::core::ffi::c_int,
        g.d_items.weaponinfo[(*player).readyweapon as usize].downstate as statenum_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_WeaponReady(g: &mut GameState, mut player: *mut player_t, mut psp: *mut pspdef_t) {
    let mut newstate: statenum_t = S_NULL;
    let mut angle: ::core::ffi::c_int = 0;
    if (*(*player).mo.ptr(&g.p_tick)).state
        == (&raw mut g.info.states as *mut state_t).offset(S_PLAY_ATK1 as ::core::ffi::c_int as isize)
            as *mut state_t
        || (*(*player).mo.ptr(&g.p_tick)).state
            == (&raw mut g.info.states as *mut state_t).offset(S_PLAY_ATK2 as ::core::ffi::c_int as isize)
                as *mut state_t
    {
        P_SetMobjState(g, MobjRef::of((*player).mo.ptr(&g.p_tick)), S_PLAY);
    }
    if (*player).readyweapon as ::core::ffi::c_uint
        == wp_chainsaw as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*psp).state
            == (&raw mut g.info.states as *mut state_t).offset(S_SAW as ::core::ffi::c_int as isize)
                as *mut state_t
    {
        S_StartSound(g, 
            (*player).mo.ptr(&g.p_tick) as *mut ::core::ffi::c_void,
            sfx_sawidl as ::core::ffi::c_int,
        );
    }
    if (*player).pendingweapon as ::core::ffi::c_uint
        != wp_nochange as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*player).health == 0
    {
        newstate = g.d_items.weaponinfo[(*player).readyweapon as usize].downstate as statenum_t;
        P_SetPsprite(g, player, ps_weapon as ::core::ffi::c_int, newstate);
        return;
    }
    if (*player).cmd.buttons as ::core::ffi::c_int & BT_ATTACK as ::core::ffi::c_int != 0 {
        if (*player).attackdown == 0
            || (*player).readyweapon as ::core::ffi::c_uint
                != wp_missile as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*player).readyweapon as ::core::ffi::c_uint
                    != wp_bfg as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*player).attackdown = true_0;
            P_FireWeapon(g, player);
            return;
        }
    } else {
        (*player).attackdown = false_0;
    }
    angle = 128 as ::core::ffi::c_int * g.p_tick.leveltime & FINEMASK;
    (*psp).sx = FRACUNIT + FixedMul((*player).bob, *g.tables.finecosine.offset(angle as isize));
    angle &= FINEANGLES / 2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    (*psp).sy = 32 as fixed_t * FRACUNIT + FixedMul((*player).bob, g.tables.finesine[angle as usize]);
}
#[no_mangle]
pub unsafe extern "C" fn A_ReFire(g: &mut GameState, mut player: *mut player_t, mut psp: *mut pspdef_t) {
    if (*player).cmd.buttons as ::core::ffi::c_int & BT_ATTACK as ::core::ffi::c_int != 0
        && (*player).pendingweapon as ::core::ffi::c_uint
            == wp_nochange as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*player).health != 0
    {
        (*player).refire += 1;
        P_FireWeapon(g, player);
    } else {
        (*player).refire = 0 as ::core::ffi::c_int;
        P_CheckAmmo(g, player);
    };
}
#[no_mangle]
pub unsafe extern "C" fn A_CheckReload(g: &mut GameState, mut player: *mut player_t, mut psp: *mut pspdef_t) {
    P_CheckAmmo(g, player);
}
#[no_mangle]
pub unsafe extern "C" fn A_Lower(g: &mut GameState, mut player: *mut player_t, mut psp: *mut pspdef_t) {
    (*psp).sy += FRACUNIT * 6 as ::core::ffi::c_int;
    if (*psp).sy < 128 as ::core::ffi::c_int * FRACUNIT {
        return;
    }
    if (*player).playerstate as ::core::ffi::c_uint
        == PST_DEAD as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*psp).sy = (128 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
        return;
    }
    if (*player).health == 0 {
        P_SetPsprite(g, player, ps_weapon as ::core::ffi::c_int, S_NULL);
        return;
    }
    (*player).readyweapon = (*player).pendingweapon;
    P_BringUpWeapon(g, player);
}
#[no_mangle]
pub unsafe extern "C" fn A_Raise(g: &mut GameState, mut player: *mut player_t, mut psp: *mut pspdef_t) {
    let mut newstate: statenum_t = S_NULL;
    (*psp).sy -= FRACUNIT * 6 as ::core::ffi::c_int;
    if (*psp).sy > 32 as ::core::ffi::c_int * FRACUNIT {
        return;
    }
    (*psp).sy = (32 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    newstate = g.d_items.weaponinfo[(*player).readyweapon as usize].readystate as statenum_t;
    P_SetPsprite(g, player, ps_weapon as ::core::ffi::c_int, newstate);
}
#[no_mangle]
pub unsafe extern "C" fn A_GunFlash(g: &mut GameState, mut player: *mut player_t, mut psp: *mut pspdef_t) {
    P_SetMobjState(g, MobjRef::of((*player).mo.ptr(&g.p_tick)), S_PLAY_ATK2);
    P_SetPsprite(g.alias(), 
        player,
        ps_flash as ::core::ffi::c_int,
        g.d_items.weaponinfo[(*player).readyweapon as usize].flashstate as statenum_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_Punch(g: &mut GameState, mut player: *mut player_t, mut psp: *mut pspdef_t) {
    let mut angle: angle_t = 0;
    let mut damage: ::core::ffi::c_int = 0;
    let mut slope: ::core::ffi::c_int = 0;
    damage = (P_Random(g) % 10 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
        << 1 as ::core::ffi::c_int;
    if (*player).powers[pw_strength as ::core::ffi::c_int as usize] != 0 {
        damage *= 10 as ::core::ffi::c_int;
    }
    angle = (*(*player).mo.ptr(&g.p_tick)).angle;
    angle = angle.wrapping_add((P_Random(g) - P_Random(g) << 18 as ::core::ffi::c_int) as angle_t);
    slope = P_AimLineAttack(g, MobjRef::of((*player).mo.ptr(&g.p_tick)), angle, MELEERANGE) as ::core::ffi::c_int;
    P_LineAttack(g, MobjRef::of((*player).mo.ptr(&g.p_tick)), angle, MELEERANGE, slope as fixed_t, damage);
    if !g.p_map.linetarget.ptr(&g.p_tick).is_null() {
        S_StartSound(g, 
            (*player).mo.ptr(&g.p_tick) as *mut ::core::ffi::c_void,
            sfx_punch as ::core::ffi::c_int,
        );
        (*(*player).mo.ptr(&g.p_tick)).angle = R_PointToAngle2(g.alias(), 
            (*(*player).mo.ptr(&g.p_tick)).x,
            (*(*player).mo.ptr(&g.p_tick)).y,
            (*g.p_map.linetarget.ptr(&g.p_tick)).x,
            (*g.p_map.linetarget.ptr(&g.p_tick)).y,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_Saw(g: &mut GameState, mut player: *mut player_t, mut psp: *mut pspdef_t) {
    let mut angle: angle_t = 0;
    let mut damage: ::core::ffi::c_int = 0;
    let mut slope: ::core::ffi::c_int = 0;
    damage =
        2 as ::core::ffi::c_int * (P_Random(g) % 10 as ::core::ffi::c_int + 1 as ::core::ffi::c_int);
    angle = (*(*player).mo.ptr(&g.p_tick)).angle;
    angle = angle.wrapping_add((P_Random(g) - P_Random(g) << 18 as ::core::ffi::c_int) as angle_t);
    slope = P_AimLineAttack(g, MobjRef::of((*player).mo.ptr(&g.p_tick)), angle, MELEERANGE + 1 as fixed_t) as ::core::ffi::c_int;
    P_LineAttack(g, 
        MobjRef::of((*player).mo.ptr(&g.p_tick)),
        angle,
        MELEERANGE + 1 as fixed_t,
        slope as fixed_t,
        damage,
    );
    if g.p_map.linetarget.ptr(&g.p_tick).is_null() {
        S_StartSound(g, 
            (*player).mo.ptr(&g.p_tick) as *mut ::core::ffi::c_void,
            sfx_sawful as ::core::ffi::c_int,
        );
        return;
    }
    S_StartSound(g, 
        (*player).mo.ptr(&g.p_tick) as *mut ::core::ffi::c_void,
        sfx_sawhit as ::core::ffi::c_int,
    );
    angle = R_PointToAngle2(g.alias(), 
        (*(*player).mo.ptr(&g.p_tick)).x,
        (*(*player).mo.ptr(&g.p_tick)).y,
        (*g.p_map.linetarget.ptr(&g.p_tick)).x,
        (*g.p_map.linetarget.ptr(&g.p_tick)).y,
    );
    if angle.wrapping_sub((*(*player).mo.ptr(&g.p_tick)).angle) > ANG180 {
        if (angle.wrapping_sub((*(*player).mo.ptr(&g.p_tick)).angle) as ::core::ffi::c_int)
            < -ANG90 / 20 as ::core::ffi::c_int
        {
            (*(*player).mo.ptr(&g.p_tick)).angle =
                angle.wrapping_add((ANG90 / 21 as ::core::ffi::c_int) as angle_t);
        } else {
            (*(*player).mo.ptr(&g.p_tick)).angle = (*(*player).mo.ptr(&g.p_tick))
                .angle
                .wrapping_sub((ANG90 / 20 as ::core::ffi::c_int) as angle_t);
        }
    } else if angle.wrapping_sub((*(*player).mo.ptr(&g.p_tick)).angle)
        > (ANG90 / 20 as ::core::ffi::c_int) as angle_t
    {
        (*(*player).mo.ptr(&g.p_tick)).angle = angle.wrapping_sub((ANG90 / 21 as ::core::ffi::c_int) as angle_t);
    } else {
        (*(*player).mo.ptr(&g.p_tick)).angle = (*(*player).mo.ptr(&g.p_tick))
            .angle
            .wrapping_add((ANG90 / 20 as ::core::ffi::c_int) as angle_t);
    }
    (*(*player).mo.ptr(&g.p_tick)).flags |= MF_JUSTATTACKED as ::core::ffi::c_int;
}
unsafe extern "C" fn DecreaseAmmo(
    mut player: *mut player_t,
    mut ammonum: ::core::ffi::c_int,
    mut amount: ::core::ffi::c_int,
) {
    if ammonum < NUMAMMO as ::core::ffi::c_int {
        (*player).ammo[ammonum as usize] -= amount;
    } else {
        (*player).maxammo[(ammonum - NUMAMMO as ::core::ffi::c_int) as usize] -= amount;
    };
}
#[no_mangle]
pub unsafe extern "C" fn A_FireMissile(g: &mut GameState, mut player: *mut player_t, mut psp: *mut pspdef_t) {
    DecreaseAmmo(
        player,
        g.d_items.weaponinfo[(*player).readyweapon as usize].ammo as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    P_SpawnPlayerMissile(g, MobjRef::of((*player).mo.ptr(&g.p_tick)), MT_ROCKET);
}
#[no_mangle]
pub unsafe extern "C" fn A_FireBFG(g: &mut GameState, mut player: *mut player_t, mut psp: *mut pspdef_t) {
    DecreaseAmmo(
        player,
        g.d_items.weaponinfo[(*player).readyweapon as usize].ammo as ::core::ffi::c_int,
        deh_bfg_cells_per_shot,
    );
    P_SpawnPlayerMissile(g, MobjRef::of((*player).mo.ptr(&g.p_tick)), MT_BFG);
}
#[no_mangle]
pub unsafe extern "C" fn A_FirePlasma(g: &mut GameState, mut player: *mut player_t, mut psp: *mut pspdef_t) {
    DecreaseAmmo(
        player,
        g.d_items.weaponinfo[(*player).readyweapon as usize].ammo as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    P_SetPsprite(g.alias(), 
        player,
        ps_flash as ::core::ffi::c_int,
        (g.d_items.weaponinfo[(*player).readyweapon as usize].flashstate
            + (P_Random(g) & 1 as ::core::ffi::c_int)) as statenum_t,
    );
    P_SpawnPlayerMissile(g, MobjRef::of((*player).mo.ptr(&g.p_tick)), MT_PLASMA);
}
#[no_mangle]
pub static mut bulletslope: fixed_t = 0;
#[no_mangle]
pub unsafe extern "C" fn P_BulletSlope(g: &mut GameState, mo: MobjRef) {
    let mut mo = mo.ptr(&g.p_tick);
    let mut an: angle_t = 0;
    an = (*mo).angle;
    bulletslope = P_AimLineAttack(g, MobjRef::of(mo), an, 16 as fixed_t * 64 as fixed_t * FRACUNIT);
    if g.p_map.linetarget.ptr(&g.p_tick).is_null() {
        an = an.wrapping_add(((1 as ::core::ffi::c_int) << 26 as ::core::ffi::c_int) as angle_t);
        bulletslope = P_AimLineAttack(g, MobjRef::of(mo), an, 16 as fixed_t * 64 as fixed_t * FRACUNIT);
        if g.p_map.linetarget.ptr(&g.p_tick).is_null() {
            an =
                an.wrapping_sub(((2 as ::core::ffi::c_int) << 26 as ::core::ffi::c_int) as angle_t);
            bulletslope = P_AimLineAttack(g, MobjRef::of(mo), an, 16 as fixed_t * 64 as fixed_t * FRACUNIT);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_GunShot(g: &mut GameState, mo: MobjRef, mut accurate: boolean) {
    let mut mo = mo.ptr(&g.p_tick);
    let mut angle: angle_t = 0;
    let mut damage: ::core::ffi::c_int = 0;
    damage =
        5 as ::core::ffi::c_int * (P_Random(g) % 3 as ::core::ffi::c_int + 1 as ::core::ffi::c_int);
    angle = (*mo).angle;
    if accurate == 0 {
        angle =
            angle.wrapping_add((P_Random(g) - P_Random(g) << 18 as ::core::ffi::c_int) as angle_t);
    }
    P_LineAttack(g, MobjRef::of(mo), angle, MISSILERANGE, bulletslope, damage);
}
#[no_mangle]
pub unsafe extern "C" fn A_FirePistol(g: &mut GameState, mut player: *mut player_t, mut psp: *mut pspdef_t) {
    S_StartSound(g, 
        (*player).mo.ptr(&g.p_tick) as *mut ::core::ffi::c_void,
        sfx_pistol as ::core::ffi::c_int,
    );
    P_SetMobjState(g, MobjRef::of((*player).mo.ptr(&g.p_tick)), S_PLAY_ATK2);
    DecreaseAmmo(
        player,
        g.d_items.weaponinfo[(*player).readyweapon as usize].ammo as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    P_SetPsprite(g.alias(), 
        player,
        ps_flash as ::core::ffi::c_int,
        g.d_items.weaponinfo[(*player).readyweapon as usize].flashstate as statenum_t,
    );
    P_BulletSlope(g, MobjRef::of((*player).mo.ptr(&g.p_tick)));
    P_GunShot(g, 
        MobjRef::of((*player).mo.ptr(&g.p_tick)),
        ((*player).refire == 0) as ::core::ffi::c_int as boolean,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_FireShotgun(g: &mut GameState, mut player: *mut player_t, mut psp: *mut pspdef_t) {
    let mut i: ::core::ffi::c_int = 0;
    S_StartSound(g, 
        (*player).mo.ptr(&g.p_tick) as *mut ::core::ffi::c_void,
        sfx_shotgn as ::core::ffi::c_int,
    );
    P_SetMobjState(g, MobjRef::of((*player).mo.ptr(&g.p_tick)), S_PLAY_ATK2);
    DecreaseAmmo(
        player,
        g.d_items.weaponinfo[(*player).readyweapon as usize].ammo as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    P_SetPsprite(g.alias(), 
        player,
        ps_flash as ::core::ffi::c_int,
        g.d_items.weaponinfo[(*player).readyweapon as usize].flashstate as statenum_t,
    );
    P_BulletSlope(g, MobjRef::of((*player).mo.ptr(&g.p_tick)));
    i = 0 as ::core::ffi::c_int;
    while i < 7 as ::core::ffi::c_int {
        P_GunShot(g, MobjRef::of((*player).mo.ptr(&g.p_tick)), false_0 as boolean);
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_FireShotgun2(g: &mut GameState, mut player: *mut player_t, mut psp: *mut pspdef_t) {
    let mut i: ::core::ffi::c_int = 0;
    let mut angle: angle_t = 0;
    let mut damage: ::core::ffi::c_int = 0;
    S_StartSound(g, 
        (*player).mo.ptr(&g.p_tick) as *mut ::core::ffi::c_void,
        sfx_dshtgn as ::core::ffi::c_int,
    );
    P_SetMobjState(g, MobjRef::of((*player).mo.ptr(&g.p_tick)), S_PLAY_ATK2);
    DecreaseAmmo(
        player,
        g.d_items.weaponinfo[(*player).readyweapon as usize].ammo as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
    );
    P_SetPsprite(g.alias(), 
        player,
        ps_flash as ::core::ffi::c_int,
        g.d_items.weaponinfo[(*player).readyweapon as usize].flashstate as statenum_t,
    );
    P_BulletSlope(g, MobjRef::of((*player).mo.ptr(&g.p_tick)));
    i = 0 as ::core::ffi::c_int;
    while i < 20 as ::core::ffi::c_int {
        damage = 5 as ::core::ffi::c_int
            * (P_Random(g) % 3 as ::core::ffi::c_int + 1 as ::core::ffi::c_int);
        angle = (*(*player).mo.ptr(&g.p_tick)).angle;
        angle =
            angle.wrapping_add((P_Random(g) - P_Random(g) << 19 as ::core::ffi::c_int) as angle_t);
        P_LineAttack(g.alias(), 
            MobjRef::of((*player).mo.ptr(&g.p_tick)),
            angle,
            MISSILERANGE,
            bulletslope
                + ((P_Random(g) as fixed_t - P_Random(g) as fixed_t) << 5 as ::core::ffi::c_int),
            damage,
        );
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_FireCGun(g: &mut GameState, mut player: *mut player_t, mut psp: *mut pspdef_t) {
    S_StartSound(g, 
        (*player).mo.ptr(&g.p_tick) as *mut ::core::ffi::c_void,
        sfx_pistol as ::core::ffi::c_int,
    );
    if (*player).ammo[g.d_items.weaponinfo[(*player).readyweapon as usize].ammo as usize] == 0 {
        return;
    }
    P_SetMobjState(g, MobjRef::of((*player).mo.ptr(&g.p_tick)), S_PLAY_ATK2);
    DecreaseAmmo(
        player,
        g.d_items.weaponinfo[(*player).readyweapon as usize].ammo as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    P_SetPsprite(g.alias(), 
        player,
        ps_flash as ::core::ffi::c_int,
        (*psp)
            .state
            .offset(g.d_items.weaponinfo[(*player).readyweapon as usize].flashstate as isize)
            .offset_from(
                (&raw mut g.info.states as *mut state_t).offset(S_CHAIN1 as ::core::ffi::c_int as isize)
                    as *mut state_t,
            ) as ::core::ffi::c_long as statenum_t,
    );
    P_BulletSlope(g, MobjRef::of((*player).mo.ptr(&g.p_tick)));
    P_GunShot(g, 
        MobjRef::of((*player).mo.ptr(&g.p_tick)),
        ((*player).refire == 0) as ::core::ffi::c_int as boolean,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_Light0(g: &mut GameState, mut player: *mut player_t, mut psp: *mut pspdef_t) {
    (*player).extralight = 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn A_Light1(g: &mut GameState, mut player: *mut player_t, mut psp: *mut pspdef_t) {
    (*player).extralight = 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn A_Light2(g: &mut GameState, mut player: *mut player_t, mut psp: *mut pspdef_t) {
    (*player).extralight = 2 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn A_BFGSpray(g: &mut GameState, mo: MobjRef) {
    let mut mo = mo.ptr(&g.p_tick);
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut damage: ::core::ffi::c_int = 0;
    let mut an: angle_t = 0;
    i = 0 as ::core::ffi::c_int;
    while i < 40 as ::core::ffi::c_int {
        an = (*mo)
            .angle
            .wrapping_sub((ANG90 / 2 as ::core::ffi::c_int) as angle_t)
            .wrapping_add((ANG90 / 40 as ::core::ffi::c_int * i) as angle_t);
        P_AimLineAttack(g, 
            MobjRef::of(g.p_tick.mobj_ptr((*mo).target) as *mut mobj_t),
            an,
            16 as fixed_t * 64 as fixed_t * FRACUNIT,
        );
        if !g.p_map.linetarget.ptr(&g.p_tick).is_null() {
            P_SpawnMobj(g.alias(), 
                (*g.p_map.linetarget.ptr(&g.p_tick)).x,
                (*g.p_map.linetarget.ptr(&g.p_tick)).y,
                (*g.p_map.linetarget.ptr(&g.p_tick)).z + ((*g.p_map.linetarget.ptr(&g.p_tick)).height >> 2 as ::core::ffi::c_int),
                MT_EXTRABFG,
            );
            damage = 0 as ::core::ffi::c_int;
            j = 0 as ::core::ffi::c_int;
            while j < 15 as ::core::ffi::c_int {
                damage += (P_Random(g) & 7 as ::core::ffi::c_int) + 1 as ::core::ffi::c_int;
                j += 1;
            }
            P_DamageMobj(g.alias(), 
                MobjRef::of(g.p_map.linetarget.ptr(&g.p_tick)),
                MobjRef::of(g.p_tick.mobj_ptr((*mo).target) as *mut mobj_t),
                MobjRef::of(g.p_tick.mobj_ptr((*mo).target) as *mut mobj_t),
                damage,
            );
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_BFGsound(g: &mut GameState, mut player: *mut player_t, mut psp: *mut pspdef_t) {
    S_StartSound(g, 
        (*player).mo.ptr(&g.p_tick) as *mut ::core::ffi::c_void,
        sfx_bfg as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn P_SetupPsprites(g: &mut GameState, mut player: *mut player_t) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < NUMPSPRITES as ::core::ffi::c_int {
        (*player).psprites[i as usize].state = ::core::ptr::null_mut::<state_t>();
        i += 1;
    }
    (*player).pendingweapon = (*player).readyweapon;
    P_BringUpWeapon(g, player);
}
#[no_mangle]
pub unsafe extern "C" fn P_MovePsprites(g: &mut GameState, mut player: *mut player_t) {
    let mut i: ::core::ffi::c_int = 0;
    let mut psp: *mut pspdef_t = ::core::ptr::null_mut::<pspdef_t>();
    let mut state: *mut state_t = ::core::ptr::null_mut::<state_t>();
    psp = (&raw mut (*player).psprites as *mut pspdef_t).offset(0 as ::core::ffi::c_int as isize)
        as *mut pspdef_t;
    i = 0 as ::core::ffi::c_int;
    while i < NUMPSPRITES as ::core::ffi::c_int {
        state = (*psp).state;
        if !state.is_null() {
            if (*psp).tics != -(1 as ::core::ffi::c_int) {
                (*psp).tics -= 1;
                if (*psp).tics == 0 {
                    P_SetPsprite(g, player, i, (*(*psp).state).nextstate);
                }
            }
        }
        i += 1;
        psp = psp.offset(1);
    }
    (*player).psprites[ps_flash as ::core::ffi::c_int as usize].sx =
        (*player).psprites[ps_weapon as ::core::ffi::c_int as usize].sx;
    (*player).psprites[ps_flash as ::core::ffi::c_int as usize].sy =
        (*player).psprites[ps_weapon as ::core::ffi::c_int as usize].sy;
}

pub struct PPsprState {
    pub swingx: fixed_t,
    pub swingy: fixed_t,
}
impl PPsprState {
    pub const fn new() -> Self {
        Self {
            swingx: 0,
            swingy: 0,
        }
    }
}
