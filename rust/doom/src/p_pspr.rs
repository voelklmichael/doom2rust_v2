use crate::types::*;
extern "C" {
    fn P_Random() -> ::core::ffi::c_int;
    fn FixedMul(a: fixed_t, b: fixed_t) -> fixed_t;
    static finesine: [fixed_t; 10240];
    static mut finecosine: *const fixed_t;
    static mut states: [state_t; 967];
    static mut weaponinfo: [weaponinfo_t; 9];
    fn R_PointToAngle2(x1: fixed_t, y1: fixed_t, x2: fixed_t, y2: fixed_t) -> angle_t;
    fn P_SpawnMobj(x: fixed_t, y: fixed_t, z: fixed_t, type_0: mobjtype_t) -> *mut mobj_t;
    fn P_SetMobjState(mobj: *mut mobj_t, state: statenum_t) -> boolean;
    fn P_SpawnPlayerMissile(source: *mut mobj_t, type_0: mobjtype_t);
    fn P_NoiseAlert(target: *mut mobj_t, emmiter: *mut mobj_t);
    static mut linetarget: *mut mobj_t;
    fn P_AimLineAttack(t1: *mut mobj_t, angle: angle_t, distance: fixed_t) -> fixed_t;
    fn P_LineAttack(
        t1: *mut mobj_t,
        angle: angle_t,
        distance: fixed_t,
        slope: fixed_t,
        damage: ::core::ffi::c_int,
    );
    fn P_DamageMobj(
        target: *mut mobj_t,
        inflictor: *mut mobj_t,
        source: *mut mobj_t,
        damage: ::core::ffi::c_int,
    );
    fn S_StartSound(origin: *mut ::core::ffi::c_void, sound_id: ::core::ffi::c_int);
    static mut gamemode: GameMode_t;
    static mut leveltime: ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn P_SetPsprite(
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
            state = (&raw mut states as *mut state_t).offset(stnum as isize) as *mut state_t;
            (*psp).state = state;
            (*psp).tics = (*state).tics;
            if (*state).misc1 != 0 {
                (*psp).sx = ((*state).misc1 << FRACBITS) as fixed_t;
                (*psp).sy = ((*state).misc2 << FRACBITS) as fixed_t;
            }
            if (*state).action.acp2.is_some() {
                (*state).action.acp2.expect("non-null function pointer")(
                    player as *mut ::core::ffi::c_void,
                    psp as *mut ::core::ffi::c_void,
                );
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
pub static mut swingx: fixed_t = 0;
#[no_mangle]
pub static mut swingy: fixed_t = 0;
#[no_mangle]
pub unsafe extern "C" fn P_CalcSwing(mut player: *mut player_t) {
    let mut swing: fixed_t = 0;
    let mut angle: ::core::ffi::c_int = 0;
    swing = (*player).bob;
    angle = FINEANGLES / 70 as ::core::ffi::c_int * leveltime & FINEMASK;
    swingx = FixedMul(swing, finesine[angle as usize]);
    angle = FINEANGLES / 70 as ::core::ffi::c_int * leveltime
        + FINEANGLES / 2 as ::core::ffi::c_int
        & FINEMASK;
    swingy = -FixedMul(swingx, finesine[angle as usize]);
}
#[no_mangle]
pub unsafe extern "C" fn P_BringUpWeapon(mut player: *mut player_t) {
    let mut newstate: statenum_t = S_NULL;
    if (*player).pendingweapon as ::core::ffi::c_uint
        == wp_nochange as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*player).pendingweapon = (*player).readyweapon;
    }
    if (*player).pendingweapon as ::core::ffi::c_uint
        == wp_chainsaw as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        S_StartSound(
            (*player).mo as *mut ::core::ffi::c_void,
            sfx_sawup as ::core::ffi::c_int,
        );
    }
    newstate = weaponinfo[(*player).pendingweapon as usize].upstate as statenum_t;
    (*player).pendingweapon = wp_nochange;
    (*player).psprites[ps_weapon as ::core::ffi::c_int as usize].sy =
        (128 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    P_SetPsprite(player, ps_weapon as ::core::ffi::c_int, newstate);
}
#[no_mangle]
pub unsafe extern "C" fn P_CheckAmmo(mut player: *mut player_t) -> boolean {
    let mut ammo: ammotype_t = am_clip;
    let mut count: ::core::ffi::c_int = 0;
    ammo = weaponinfo[(*player).readyweapon as usize].ammo;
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
            && gamemode as ::core::ffi::c_uint
                != shareware as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*player).pendingweapon = wp_plasma;
        } else if (*player).weaponowned[wp_supershotgun as ::core::ffi::c_int as usize] != 0
            && (*player).ammo[am_shell as ::core::ffi::c_int as usize] > 2 as ::core::ffi::c_int
            && gamemode as ::core::ffi::c_uint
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
            && gamemode as ::core::ffi::c_uint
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
    P_SetPsprite(
        player,
        ps_weapon as ::core::ffi::c_int,
        weaponinfo[(*player).readyweapon as usize].downstate as statenum_t,
    );
    return false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_FireWeapon(mut player: *mut player_t) {
    let mut newstate: statenum_t = S_NULL;
    if P_CheckAmmo(player) == 0 {
        return;
    }
    P_SetMobjState((*player).mo, S_PLAY_ATK1);
    newstate = weaponinfo[(*player).readyweapon as usize].atkstate as statenum_t;
    P_SetPsprite(player, ps_weapon as ::core::ffi::c_int, newstate);
    P_NoiseAlert((*player).mo, (*player).mo);
}
#[no_mangle]
pub unsafe extern "C" fn P_DropWeapon(mut player: *mut player_t) {
    P_SetPsprite(
        player,
        ps_weapon as ::core::ffi::c_int,
        weaponinfo[(*player).readyweapon as usize].downstate as statenum_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_WeaponReady(mut player: *mut player_t, mut psp: *mut pspdef_t) {
    let mut newstate: statenum_t = S_NULL;
    let mut angle: ::core::ffi::c_int = 0;
    if (*(*player).mo).state
        == (&raw mut states as *mut state_t).offset(S_PLAY_ATK1 as ::core::ffi::c_int as isize)
            as *mut state_t
        || (*(*player).mo).state
            == (&raw mut states as *mut state_t).offset(S_PLAY_ATK2 as ::core::ffi::c_int as isize)
                as *mut state_t
    {
        P_SetMobjState((*player).mo, S_PLAY);
    }
    if (*player).readyweapon as ::core::ffi::c_uint
        == wp_chainsaw as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*psp).state
            == (&raw mut states as *mut state_t).offset(S_SAW as ::core::ffi::c_int as isize)
                as *mut state_t
    {
        S_StartSound(
            (*player).mo as *mut ::core::ffi::c_void,
            sfx_sawidl as ::core::ffi::c_int,
        );
    }
    if (*player).pendingweapon as ::core::ffi::c_uint
        != wp_nochange as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*player).health == 0
    {
        newstate = weaponinfo[(*player).readyweapon as usize].downstate as statenum_t;
        P_SetPsprite(player, ps_weapon as ::core::ffi::c_int, newstate);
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
            P_FireWeapon(player);
            return;
        }
    } else {
        (*player).attackdown = false_0;
    }
    angle = 128 as ::core::ffi::c_int * leveltime & FINEMASK;
    (*psp).sx = FRACUNIT + FixedMul((*player).bob, *finecosine.offset(angle as isize));
    angle &= FINEANGLES / 2 as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    (*psp).sy = 32 as fixed_t * FRACUNIT + FixedMul((*player).bob, finesine[angle as usize]);
}
#[no_mangle]
pub unsafe extern "C" fn A_ReFire(mut player: *mut player_t, mut psp: *mut pspdef_t) {
    if (*player).cmd.buttons as ::core::ffi::c_int & BT_ATTACK as ::core::ffi::c_int != 0
        && (*player).pendingweapon as ::core::ffi::c_uint
            == wp_nochange as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*player).health != 0
    {
        (*player).refire += 1;
        P_FireWeapon(player);
    } else {
        (*player).refire = 0 as ::core::ffi::c_int;
        P_CheckAmmo(player);
    };
}
#[no_mangle]
pub unsafe extern "C" fn A_CheckReload(mut player: *mut player_t, mut psp: *mut pspdef_t) {
    P_CheckAmmo(player);
}
#[no_mangle]
pub unsafe extern "C" fn A_Lower(mut player: *mut player_t, mut psp: *mut pspdef_t) {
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
        P_SetPsprite(player, ps_weapon as ::core::ffi::c_int, S_NULL);
        return;
    }
    (*player).readyweapon = (*player).pendingweapon;
    P_BringUpWeapon(player);
}
#[no_mangle]
pub unsafe extern "C" fn A_Raise(mut player: *mut player_t, mut psp: *mut pspdef_t) {
    let mut newstate: statenum_t = S_NULL;
    (*psp).sy -= FRACUNIT * 6 as ::core::ffi::c_int;
    if (*psp).sy > 32 as ::core::ffi::c_int * FRACUNIT {
        return;
    }
    (*psp).sy = (32 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    newstate = weaponinfo[(*player).readyweapon as usize].readystate as statenum_t;
    P_SetPsprite(player, ps_weapon as ::core::ffi::c_int, newstate);
}
#[no_mangle]
pub unsafe extern "C" fn A_GunFlash(mut player: *mut player_t, mut psp: *mut pspdef_t) {
    P_SetMobjState((*player).mo, S_PLAY_ATK2);
    P_SetPsprite(
        player,
        ps_flash as ::core::ffi::c_int,
        weaponinfo[(*player).readyweapon as usize].flashstate as statenum_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_Punch(mut player: *mut player_t, mut psp: *mut pspdef_t) {
    let mut angle: angle_t = 0;
    let mut damage: ::core::ffi::c_int = 0;
    let mut slope: ::core::ffi::c_int = 0;
    damage = (P_Random() % 10 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
        << 1 as ::core::ffi::c_int;
    if (*player).powers[pw_strength as ::core::ffi::c_int as usize] != 0 {
        damage *= 10 as ::core::ffi::c_int;
    }
    angle = (*(*player).mo).angle;
    angle = angle.wrapping_add((P_Random() - P_Random() << 18 as ::core::ffi::c_int) as angle_t);
    slope = P_AimLineAttack((*player).mo, angle, MELEERANGE) as ::core::ffi::c_int;
    P_LineAttack((*player).mo, angle, MELEERANGE, slope as fixed_t, damage);
    if !linetarget.is_null() {
        S_StartSound(
            (*player).mo as *mut ::core::ffi::c_void,
            sfx_punch as ::core::ffi::c_int,
        );
        (*(*player).mo).angle = R_PointToAngle2(
            (*(*player).mo).x,
            (*(*player).mo).y,
            (*linetarget).x,
            (*linetarget).y,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_Saw(mut player: *mut player_t, mut psp: *mut pspdef_t) {
    let mut angle: angle_t = 0;
    let mut damage: ::core::ffi::c_int = 0;
    let mut slope: ::core::ffi::c_int = 0;
    damage =
        2 as ::core::ffi::c_int * (P_Random() % 10 as ::core::ffi::c_int + 1 as ::core::ffi::c_int);
    angle = (*(*player).mo).angle;
    angle = angle.wrapping_add((P_Random() - P_Random() << 18 as ::core::ffi::c_int) as angle_t);
    slope = P_AimLineAttack((*player).mo, angle, MELEERANGE + 1 as fixed_t) as ::core::ffi::c_int;
    P_LineAttack(
        (*player).mo,
        angle,
        MELEERANGE + 1 as fixed_t,
        slope as fixed_t,
        damage,
    );
    if linetarget.is_null() {
        S_StartSound(
            (*player).mo as *mut ::core::ffi::c_void,
            sfx_sawful as ::core::ffi::c_int,
        );
        return;
    }
    S_StartSound(
        (*player).mo as *mut ::core::ffi::c_void,
        sfx_sawhit as ::core::ffi::c_int,
    );
    angle = R_PointToAngle2(
        (*(*player).mo).x,
        (*(*player).mo).y,
        (*linetarget).x,
        (*linetarget).y,
    );
    if angle.wrapping_sub((*(*player).mo).angle) > ANG180 {
        if (angle.wrapping_sub((*(*player).mo).angle) as ::core::ffi::c_int)
            < -ANG90 / 20 as ::core::ffi::c_int
        {
            (*(*player).mo).angle =
                angle.wrapping_add((ANG90 / 21 as ::core::ffi::c_int) as angle_t);
        } else {
            (*(*player).mo).angle = (*(*player).mo)
                .angle
                .wrapping_sub((ANG90 / 20 as ::core::ffi::c_int) as angle_t);
        }
    } else if angle.wrapping_sub((*(*player).mo).angle)
        > (ANG90 / 20 as ::core::ffi::c_int) as angle_t
    {
        (*(*player).mo).angle = angle.wrapping_sub((ANG90 / 21 as ::core::ffi::c_int) as angle_t);
    } else {
        (*(*player).mo).angle = (*(*player).mo)
            .angle
            .wrapping_add((ANG90 / 20 as ::core::ffi::c_int) as angle_t);
    }
    (*(*player).mo).flags |= MF_JUSTATTACKED as ::core::ffi::c_int;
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
pub unsafe extern "C" fn A_FireMissile(mut player: *mut player_t, mut psp: *mut pspdef_t) {
    DecreaseAmmo(
        player,
        weaponinfo[(*player).readyweapon as usize].ammo as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    P_SpawnPlayerMissile((*player).mo, MT_ROCKET);
}
#[no_mangle]
pub unsafe extern "C" fn A_FireBFG(mut player: *mut player_t, mut psp: *mut pspdef_t) {
    DecreaseAmmo(
        player,
        weaponinfo[(*player).readyweapon as usize].ammo as ::core::ffi::c_int,
        deh_bfg_cells_per_shot,
    );
    P_SpawnPlayerMissile((*player).mo, MT_BFG);
}
#[no_mangle]
pub unsafe extern "C" fn A_FirePlasma(mut player: *mut player_t, mut psp: *mut pspdef_t) {
    DecreaseAmmo(
        player,
        weaponinfo[(*player).readyweapon as usize].ammo as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    P_SetPsprite(
        player,
        ps_flash as ::core::ffi::c_int,
        (weaponinfo[(*player).readyweapon as usize].flashstate
            + (P_Random() & 1 as ::core::ffi::c_int)) as statenum_t,
    );
    P_SpawnPlayerMissile((*player).mo, MT_PLASMA);
}
#[no_mangle]
pub static mut bulletslope: fixed_t = 0;
#[no_mangle]
pub unsafe extern "C" fn P_BulletSlope(mut mo: *mut mobj_t) {
    let mut an: angle_t = 0;
    an = (*mo).angle;
    bulletslope = P_AimLineAttack(mo, an, 16 as fixed_t * 64 as fixed_t * FRACUNIT);
    if linetarget.is_null() {
        an = an.wrapping_add(((1 as ::core::ffi::c_int) << 26 as ::core::ffi::c_int) as angle_t);
        bulletslope = P_AimLineAttack(mo, an, 16 as fixed_t * 64 as fixed_t * FRACUNIT);
        if linetarget.is_null() {
            an =
                an.wrapping_sub(((2 as ::core::ffi::c_int) << 26 as ::core::ffi::c_int) as angle_t);
            bulletslope = P_AimLineAttack(mo, an, 16 as fixed_t * 64 as fixed_t * FRACUNIT);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_GunShot(mut mo: *mut mobj_t, mut accurate: boolean) {
    let mut angle: angle_t = 0;
    let mut damage: ::core::ffi::c_int = 0;
    damage =
        5 as ::core::ffi::c_int * (P_Random() % 3 as ::core::ffi::c_int + 1 as ::core::ffi::c_int);
    angle = (*mo).angle;
    if accurate == 0 {
        angle =
            angle.wrapping_add((P_Random() - P_Random() << 18 as ::core::ffi::c_int) as angle_t);
    }
    P_LineAttack(mo, angle, MISSILERANGE, bulletslope, damage);
}
#[no_mangle]
pub unsafe extern "C" fn A_FirePistol(mut player: *mut player_t, mut psp: *mut pspdef_t) {
    S_StartSound(
        (*player).mo as *mut ::core::ffi::c_void,
        sfx_pistol as ::core::ffi::c_int,
    );
    P_SetMobjState((*player).mo, S_PLAY_ATK2);
    DecreaseAmmo(
        player,
        weaponinfo[(*player).readyweapon as usize].ammo as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    P_SetPsprite(
        player,
        ps_flash as ::core::ffi::c_int,
        weaponinfo[(*player).readyweapon as usize].flashstate as statenum_t,
    );
    P_BulletSlope((*player).mo);
    P_GunShot(
        (*player).mo,
        ((*player).refire == 0) as ::core::ffi::c_int as boolean,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_FireShotgun(mut player: *mut player_t, mut psp: *mut pspdef_t) {
    let mut i: ::core::ffi::c_int = 0;
    S_StartSound(
        (*player).mo as *mut ::core::ffi::c_void,
        sfx_shotgn as ::core::ffi::c_int,
    );
    P_SetMobjState((*player).mo, S_PLAY_ATK2);
    DecreaseAmmo(
        player,
        weaponinfo[(*player).readyweapon as usize].ammo as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    P_SetPsprite(
        player,
        ps_flash as ::core::ffi::c_int,
        weaponinfo[(*player).readyweapon as usize].flashstate as statenum_t,
    );
    P_BulletSlope((*player).mo);
    i = 0 as ::core::ffi::c_int;
    while i < 7 as ::core::ffi::c_int {
        P_GunShot((*player).mo, false_0 as boolean);
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_FireShotgun2(mut player: *mut player_t, mut psp: *mut pspdef_t) {
    let mut i: ::core::ffi::c_int = 0;
    let mut angle: angle_t = 0;
    let mut damage: ::core::ffi::c_int = 0;
    S_StartSound(
        (*player).mo as *mut ::core::ffi::c_void,
        sfx_dshtgn as ::core::ffi::c_int,
    );
    P_SetMobjState((*player).mo, S_PLAY_ATK2);
    DecreaseAmmo(
        player,
        weaponinfo[(*player).readyweapon as usize].ammo as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
    );
    P_SetPsprite(
        player,
        ps_flash as ::core::ffi::c_int,
        weaponinfo[(*player).readyweapon as usize].flashstate as statenum_t,
    );
    P_BulletSlope((*player).mo);
    i = 0 as ::core::ffi::c_int;
    while i < 20 as ::core::ffi::c_int {
        damage = 5 as ::core::ffi::c_int
            * (P_Random() % 3 as ::core::ffi::c_int + 1 as ::core::ffi::c_int);
        angle = (*(*player).mo).angle;
        angle =
            angle.wrapping_add((P_Random() - P_Random() << 19 as ::core::ffi::c_int) as angle_t);
        P_LineAttack(
            (*player).mo,
            angle,
            MISSILERANGE,
            bulletslope
                + ((P_Random() as fixed_t - P_Random() as fixed_t) << 5 as ::core::ffi::c_int),
            damage,
        );
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_FireCGun(mut player: *mut player_t, mut psp: *mut pspdef_t) {
    S_StartSound(
        (*player).mo as *mut ::core::ffi::c_void,
        sfx_pistol as ::core::ffi::c_int,
    );
    if (*player).ammo[weaponinfo[(*player).readyweapon as usize].ammo as usize] == 0 {
        return;
    }
    P_SetMobjState((*player).mo, S_PLAY_ATK2);
    DecreaseAmmo(
        player,
        weaponinfo[(*player).readyweapon as usize].ammo as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    P_SetPsprite(
        player,
        ps_flash as ::core::ffi::c_int,
        (*psp)
            .state
            .offset(weaponinfo[(*player).readyweapon as usize].flashstate as isize)
            .offset_from(
                (&raw mut states as *mut state_t).offset(S_CHAIN1 as ::core::ffi::c_int as isize)
                    as *mut state_t,
            ) as ::core::ffi::c_long as statenum_t,
    );
    P_BulletSlope((*player).mo);
    P_GunShot(
        (*player).mo,
        ((*player).refire == 0) as ::core::ffi::c_int as boolean,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_Light0(mut player: *mut player_t, mut psp: *mut pspdef_t) {
    (*player).extralight = 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn A_Light1(mut player: *mut player_t, mut psp: *mut pspdef_t) {
    (*player).extralight = 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn A_Light2(mut player: *mut player_t, mut psp: *mut pspdef_t) {
    (*player).extralight = 2 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn A_BFGSpray(mut mo: *mut mobj_t) {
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
        P_AimLineAttack(
            (*mo).target as *mut mobj_t,
            an,
            16 as fixed_t * 64 as fixed_t * FRACUNIT,
        );
        if !linetarget.is_null() {
            P_SpawnMobj(
                (*linetarget).x,
                (*linetarget).y,
                (*linetarget).z + ((*linetarget).height >> 2 as ::core::ffi::c_int),
                MT_EXTRABFG,
            );
            damage = 0 as ::core::ffi::c_int;
            j = 0 as ::core::ffi::c_int;
            while j < 15 as ::core::ffi::c_int {
                damage += (P_Random() & 7 as ::core::ffi::c_int) + 1 as ::core::ffi::c_int;
                j += 1;
            }
            P_DamageMobj(
                linetarget,
                (*mo).target as *mut mobj_t,
                (*mo).target as *mut mobj_t,
                damage,
            );
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_BFGsound(mut player: *mut player_t, mut psp: *mut pspdef_t) {
    S_StartSound(
        (*player).mo as *mut ::core::ffi::c_void,
        sfx_bfg as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn P_SetupPsprites(mut player: *mut player_t) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < NUMPSPRITES as ::core::ffi::c_int {
        (*player).psprites[i as usize].state = ::core::ptr::null_mut::<state_t>();
        i += 1;
    }
    (*player).pendingweapon = (*player).readyweapon;
    P_BringUpWeapon(player);
}
#[no_mangle]
pub unsafe extern "C" fn P_MovePsprites(mut player: *mut player_t) {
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
                    P_SetPsprite(player, i, (*(*psp).state).nextstate);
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
