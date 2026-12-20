use ::libc;
use crate::types::*;
extern "C" {
    fn I_Error(error: *mut ::core::ffi::c_char, ...);
    fn Z_Malloc(
        size: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
        ptr: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn P_Random() -> ::core::ffi::c_int;
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn FixedMul(a: fixed_t, b: fixed_t) -> fixed_t;
    static finesine: [fixed_t; 10240];
    static mut finecosine: *const fixed_t;
    static mut states: [state_t; 967];
    static mut mobjinfo: [mobjinfo_t; 137];
    fn R_PointToAngle2(x1: fixed_t, y1: fixed_t, x2: fixed_t, y2: fixed_t) -> angle_t;
    fn R_PointInSubsector(x: fixed_t, y: fixed_t) -> *mut subsector_t;
    fn P_AddThinker(thinker: *mut thinker_t);
    fn P_RemoveThinker(thinker: *mut thinker_t);
    fn P_SetupPsprites(curplayer: *mut player_t);
    fn P_AproxDistance(dx: fixed_t, dy: fixed_t) -> fixed_t;
    fn P_UnsetThingPosition(thing: *mut mobj_t);
    fn P_SetThingPosition(thing: *mut mobj_t);
    static mut ceilingline: *mut line_t;
    fn P_CheckPosition(thing: *mut mobj_t, x: fixed_t, y: fixed_t) -> boolean;
    fn P_TryMove(thing: *mut mobj_t, x: fixed_t, y: fixed_t) -> boolean;
    fn P_SlideMove(mo: *mut mobj_t);
    static mut linetarget: *mut mobj_t;
    fn P_AimLineAttack(t1: *mut mobj_t, angle: angle_t, distance: fixed_t) -> fixed_t;
    fn ST_Start();
    fn HU_Start();
    fn S_StartSound(origin: *mut ::core::ffi::c_void, sound_id: ::core::ffi::c_int);
    fn S_StopSound(origin: *mut mobj_t);
    static mut nomonsters: boolean;
    static mut gameversion: GameVersion_t;
    static mut gameskill: skill_t;
    static mut respawnmonsters: boolean;
    static mut netgame: boolean;
    static mut deathmatch: ::core::ffi::c_int;
    static mut consoleplayer: ::core::ffi::c_int;
    static mut totalkills: ::core::ffi::c_int;
    static mut totalitems: ::core::ffi::c_int;
    static mut leveltime: ::core::ffi::c_int;
    static mut players: [player_t; 4];
    static mut playeringame: [boolean; 4];
    static mut deathmatchstarts: [mapthing_t; 10];
    static mut deathmatch_p: *mut mapthing_t;
    static mut playerstarts: [mapthing_t; 4];
    static mut skyflatnum: ::core::ffi::c_int;
    fn G_PlayerReborn(player: ::core::ffi::c_int);
    static mut attackrange: fixed_t;
}
#[no_mangle]
pub static mut test: ::core::ffi::c_int = 0;
#[no_mangle]
pub unsafe extern "C" fn P_SetMobjState(mut mobj: *mut mobj_t, mut state: statenum_t) -> boolean {
    let mut st: *mut state_t = ::core::ptr::null_mut::<state_t>();
    loop {
        if state as ::core::ffi::c_uint == S_NULL as ::core::ffi::c_int as ::core::ffi::c_uint {
            (*mobj).state = ::core::ptr::null_mut::<state_t>();
            P_RemoveMobj(mobj);
            return false_0 as boolean;
        }
        st = (&raw mut states as *mut state_t).offset(state as isize) as *mut state_t;
        (*mobj).state = st;
        (*mobj).tics = (*st).tics;
        (*mobj).sprite = (*st).sprite;
        (*mobj).frame = (*st).frame;
        if (*st).action.acp1.is_some() {
            (*st).action.acp1.expect("non-null function pointer")(mobj as *mut ::core::ffi::c_void);
        }
        state = (*st).nextstate;
        if !((*mobj).tics == 0) {
            break;
        }
    }
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_ExplodeMissile(mut mo: *mut mobj_t) {
    (*mo).momz = 0 as ::core::ffi::c_int as fixed_t;
    (*mo).momy = (*mo).momz;
    (*mo).momx = (*mo).momy;
    P_SetMobjState(mo, mobjinfo[(*mo).type_0 as usize].deathstate as statenum_t);
    (*mo).tics -= P_Random() & 3 as ::core::ffi::c_int;
    if (*mo).tics < 1 as ::core::ffi::c_int {
        (*mo).tics = 1 as ::core::ffi::c_int;
    }
    (*mo).flags &= !(MF_MISSILE as ::core::ffi::c_int);
    if (*(*mo).info).deathsound != 0 {
        S_StartSound(mo as *mut ::core::ffi::c_void, (*(*mo).info).deathsound);
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_XYMovement(mut mo: *mut mobj_t) {
    let mut ptryx: fixed_t = 0;
    let mut ptryy: fixed_t = 0;
    let mut player: *mut player_t = ::core::ptr::null_mut::<player_t>();
    let mut xmove: fixed_t = 0;
    let mut ymove: fixed_t = 0;
    if (*mo).momx == 0 && (*mo).momy == 0 {
        if (*mo).flags & MF_SKULLFLY as ::core::ffi::c_int != 0 {
            (*mo).flags &= !(MF_SKULLFLY as ::core::ffi::c_int);
            (*mo).momz = 0 as ::core::ffi::c_int as fixed_t;
            (*mo).momy = (*mo).momz;
            (*mo).momx = (*mo).momy;
            P_SetMobjState(mo, (*(*mo).info).spawnstate as statenum_t);
        }
        return;
    }
    player = (*mo).player as *mut player_t;
    if (*mo).momx > MAXMOVE {
        (*mo).momx = MAXMOVE as fixed_t;
    } else if (*mo).momx < -MAXMOVE {
        (*mo).momx = -MAXMOVE as fixed_t;
    }
    if (*mo).momy > MAXMOVE {
        (*mo).momy = MAXMOVE as fixed_t;
    } else if (*mo).momy < -MAXMOVE {
        (*mo).momy = -MAXMOVE as fixed_t;
    }
    xmove = (*mo).momx;
    ymove = (*mo).momy;
    loop {
        if xmove > MAXMOVE / 2 as ::core::ffi::c_int || ymove > MAXMOVE / 2 as ::core::ffi::c_int {
            ptryx = ((*mo).x as ::core::ffi::c_int
                + xmove as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
                as fixed_t;
            ptryy = ((*mo).y as ::core::ffi::c_int
                + ymove as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
                as fixed_t;
            xmove >>= 1 as ::core::ffi::c_int;
            ymove >>= 1 as ::core::ffi::c_int;
        } else {
            ptryx = (*mo).x + xmove;
            ptryy = (*mo).y + ymove;
            ymove = 0 as ::core::ffi::c_int as fixed_t;
            xmove = ymove;
        }
        if P_TryMove(mo, ptryx, ptryy) == 0 {
            if !(*mo).player.is_null() {
                P_SlideMove(mo);
            } else if (*mo).flags & MF_MISSILE as ::core::ffi::c_int != 0 {
                if !ceilingline.is_null()
                    && !(*ceilingline).backsector.is_null()
                    && (*(*ceilingline).backsector).ceilingpic as ::core::ffi::c_int == skyflatnum
                {
                    P_RemoveMobj(mo);
                    return;
                }
                P_ExplodeMissile(mo);
            } else {
                (*mo).momy = 0 as ::core::ffi::c_int as fixed_t;
                (*mo).momx = (*mo).momy;
            }
        }
        if !(xmove != 0 || ymove != 0) {
            break;
        }
    }
    if !player.is_null() && (*player).cheats & CF_NOMOMENTUM as ::core::ffi::c_int != 0 {
        (*mo).momy = 0 as ::core::ffi::c_int as fixed_t;
        (*mo).momx = (*mo).momy;
        return;
    }
    if (*mo).flags & (MF_MISSILE as ::core::ffi::c_int | MF_SKULLFLY as ::core::ffi::c_int) != 0 {
        return;
    }
    if (*mo).z > (*mo).floorz {
        return;
    }
    if (*mo).flags & MF_CORPSE as ::core::ffi::c_int != 0 {
        if (*mo).momx > FRACUNIT / 4 as ::core::ffi::c_int
            || (*mo).momx < -FRACUNIT / 4 as ::core::ffi::c_int
            || (*mo).momy > FRACUNIT / 4 as ::core::ffi::c_int
            || (*mo).momy < -FRACUNIT / 4 as ::core::ffi::c_int
        {
            if (*mo).floorz != (*(*(*mo).subsector).sector).floorheight {
                return;
            }
        }
    }
    if (*mo).momx > -STOPSPEED
        && (*mo).momx < STOPSPEED
        && (*mo).momy > -STOPSPEED
        && (*mo).momy < STOPSPEED
        && (player.is_null()
            || (*player).cmd.forwardmove as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                && (*player).cmd.sidemove as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
    {
        if !player.is_null()
            && (((*(*player).mo)
                .state
                .offset_from(&raw mut states as *mut state_t)
                as ::core::ffi::c_long
                - S_PLAY_RUN1 as ::core::ffi::c_int as ::core::ffi::c_long)
                as ::core::ffi::c_uint)
                < 4 as ::core::ffi::c_uint
        {
            P_SetMobjState((*player).mo, S_PLAY);
        }
        (*mo).momx = 0 as ::core::ffi::c_int as fixed_t;
        (*mo).momy = 0 as ::core::ffi::c_int as fixed_t;
    } else {
        (*mo).momx = FixedMul((*mo).momx, FRICTION);
        (*mo).momy = FixedMul((*mo).momy, FRICTION);
    };
}
#[no_mangle]
pub unsafe extern "C" fn P_ZMovement(mut mo: *mut mobj_t) {
    let mut dist: fixed_t = 0;
    let mut delta: fixed_t = 0;
    if !(*mo).player.is_null() && (*mo).z < (*mo).floorz {
        (*(*mo).player).viewheight -= (*mo).floorz - (*mo).z;
        (*(*mo).player).deltaviewheight =
            VIEWHEIGHT - (*(*mo).player).viewheight >> 3 as ::core::ffi::c_int;
    }
    (*mo).z += (*mo).momz;
    if (*mo).flags & MF_FLOAT as ::core::ffi::c_int != 0 && !(*mo).target.is_null() {
        if (*mo).flags & MF_SKULLFLY as ::core::ffi::c_int == 0
            && (*mo).flags & MF_INFLOAT as ::core::ffi::c_int == 0
        {
            dist = P_AproxDistance((*mo).x - (*(*mo).target).x, (*mo).y - (*(*mo).target).y);
            delta = (*(*mo).target).z + ((*mo).height >> 1 as ::core::ffi::c_int) - (*mo).z;
            if delta < 0 as ::core::ffi::c_int
                && dist < -(delta as ::core::ffi::c_int * 3 as ::core::ffi::c_int)
            {
                (*mo).z -= FLOATSPEED;
            } else if delta > 0 as ::core::ffi::c_int
                && dist < delta as ::core::ffi::c_int * 3 as ::core::ffi::c_int
            {
                (*mo).z += FLOATSPEED;
            }
        }
    }
    if (*mo).z <= (*mo).floorz {
        let mut correct_lost_soul_bounce: ::core::ffi::c_int = (gameversion as ::core::ffi::c_uint
            >= exe_ultimate as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int;
        if correct_lost_soul_bounce != 0 && (*mo).flags & MF_SKULLFLY as ::core::ffi::c_int != 0 {
            (*mo).momz = -(*mo).momz;
        }
        if (*mo).momz < 0 as ::core::ffi::c_int {
            if !(*mo).player.is_null() && (*mo).momz < -GRAVITY * 8 as ::core::ffi::c_int {
                (*(*mo).player).deltaviewheight = (*mo).momz >> 3 as ::core::ffi::c_int;
                S_StartSound(
                    mo as *mut ::core::ffi::c_void,
                    sfx_oof as ::core::ffi::c_int,
                );
            }
            (*mo).momz = 0 as ::core::ffi::c_int as fixed_t;
        }
        (*mo).z = (*mo).floorz;
        if correct_lost_soul_bounce == 0 && (*mo).flags & MF_SKULLFLY as ::core::ffi::c_int != 0 {
            (*mo).momz = -(*mo).momz;
        }
        if (*mo).flags & MF_MISSILE as ::core::ffi::c_int != 0
            && (*mo).flags & MF_NOCLIP as ::core::ffi::c_int == 0
        {
            P_ExplodeMissile(mo);
            return;
        }
    } else if (*mo).flags & MF_NOGRAVITY as ::core::ffi::c_int == 0 {
        if (*mo).momz == 0 as ::core::ffi::c_int {
            (*mo).momz = (-GRAVITY * 2 as ::core::ffi::c_int) as fixed_t;
        } else {
            (*mo).momz -= GRAVITY;
        }
    }
    if (*mo).z + (*mo).height > (*mo).ceilingz {
        if (*mo).momz > 0 as ::core::ffi::c_int {
            (*mo).momz = 0 as ::core::ffi::c_int as fixed_t;
        }
        (*mo).z = (*mo).ceilingz - (*mo).height;
        if (*mo).flags & MF_SKULLFLY as ::core::ffi::c_int != 0 {
            (*mo).momz = -(*mo).momz;
        }
        if (*mo).flags & MF_MISSILE as ::core::ffi::c_int != 0
            && (*mo).flags & MF_NOCLIP as ::core::ffi::c_int == 0
        {
            P_ExplodeMissile(mo);
            return;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_NightmareRespawn(mut mobj: *mut mobj_t) {
    let mut x: fixed_t = 0;
    let mut y: fixed_t = 0;
    let mut z: fixed_t = 0;
    let mut ss: *mut subsector_t = ::core::ptr::null_mut::<subsector_t>();
    let mut mo: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut mthing: *mut mapthing_t = ::core::ptr::null_mut::<mapthing_t>();
    x = (((*mobj).spawnpoint.x as ::core::ffi::c_int) << FRACBITS) as fixed_t;
    y = (((*mobj).spawnpoint.y as ::core::ffi::c_int) << FRACBITS) as fixed_t;
    if P_CheckPosition(mobj, x, y) == 0 {
        return;
    }
    mo = P_SpawnMobj(
        (*mobj).x,
        (*mobj).y,
        (*(*(*mobj).subsector).sector).floorheight,
        MT_TFOG,
    );
    S_StartSound(
        mo as *mut ::core::ffi::c_void,
        sfx_telept as ::core::ffi::c_int,
    );
    ss = R_PointInSubsector(x, y);
    mo = P_SpawnMobj(x, y, (*(*ss).sector).floorheight, MT_TFOG);
    S_StartSound(
        mo as *mut ::core::ffi::c_void,
        sfx_telept as ::core::ffi::c_int,
    );
    mthing = &raw mut (*mobj).spawnpoint;
    if (*(*mobj).info).flags & MF_SPAWNCEILING as ::core::ffi::c_int != 0 {
        z = ONCEILINGZ as fixed_t;
    } else {
        z = ONFLOORZ as fixed_t;
    }
    mo = P_SpawnMobj(x, y, z, (*mobj).type_0);
    (*mo).spawnpoint = (*mobj).spawnpoint;
    (*mo).angle =
        (ANG45 * ((*mthing).angle as ::core::ffi::c_int / 45 as ::core::ffi::c_int)) as angle_t;
    if (*mthing).options as ::core::ffi::c_int & MTF_AMBUSH != 0 {
        (*mo).flags |= MF_AMBUSH as ::core::ffi::c_int;
    }
    (*mo).reactiontime = 18 as ::core::ffi::c_int;
    P_RemoveMobj(mobj);
}
#[no_mangle]
pub unsafe extern "C" fn P_MobjThinker(mut mobj: *mut mobj_t) {
    if (*mobj).momx != 0
        || (*mobj).momy != 0
        || (*mobj).flags & MF_SKULLFLY as ::core::ffi::c_int != 0
    {
        P_XYMovement(mobj);
        if (*mobj).thinker.function.acv
            == ::core::mem::transmute::<::libc::intptr_t, actionf_v>(
                -(1 as ::core::ffi::c_int) as ::libc::intptr_t,
            )
        {
            return;
        }
    }
    if (*mobj).z != (*mobj).floorz || (*mobj).momz != 0 {
        P_ZMovement(mobj);
        if (*mobj).thinker.function.acv
            == ::core::mem::transmute::<::libc::intptr_t, actionf_v>(
                -(1 as ::core::ffi::c_int) as ::libc::intptr_t,
            )
        {
            return;
        }
    }
    if (*mobj).tics != -(1 as ::core::ffi::c_int) {
        (*mobj).tics -= 1;
        if (*mobj).tics == 0 {
            if P_SetMobjState(mobj, (*(*mobj).state).nextstate) == 0 {
                return;
            }
        }
    } else {
        if (*mobj).flags & MF_COUNTKILL as ::core::ffi::c_int == 0 {
            return;
        }
        if respawnmonsters == 0 {
            return;
        }
        (*mobj).movecount += 1;
        if (*mobj).movecount < 12 as ::core::ffi::c_int * TICRATE {
            return;
        }
        if leveltime & 31 as ::core::ffi::c_int != 0 {
            return;
        }
        if P_Random() > 4 as ::core::ffi::c_int {
            return;
        }
        P_NightmareRespawn(mobj);
    };
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnMobj(
    mut x: fixed_t,
    mut y: fixed_t,
    mut z: fixed_t,
    mut type_0: mobjtype_t,
) -> *mut mobj_t {
    let mut mobj: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut st: *mut state_t = ::core::ptr::null_mut::<state_t>();
    let mut info: *mut mobjinfo_t = ::core::ptr::null_mut::<mobjinfo_t>();
    mobj = Z_Malloc(
        ::core::mem::size_of::<mobj_t>() as ::core::ffi::c_int,
        PU_LEVEL as ::core::ffi::c_int,
        NULL,
    ) as *mut mobj_t;
    memset(
        mobj as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<mobj_t>() as size_t,
    );
    info = (&raw mut mobjinfo as *mut mobjinfo_t).offset(type_0 as isize) as *mut mobjinfo_t;
    (*mobj).type_0 = type_0;
    (*mobj).info = info;
    (*mobj).x = x;
    (*mobj).y = y;
    (*mobj).radius = (*info).radius as fixed_t;
    (*mobj).height = (*info).height as fixed_t;
    (*mobj).flags = (*info).flags;
    (*mobj).health = (*info).spawnhealth;
    if gameskill as ::core::ffi::c_int != sk_nightmare as ::core::ffi::c_int {
        (*mobj).reactiontime = (*info).reactiontime;
    }
    (*mobj).lastlook = P_Random() % MAXPLAYERS;
    st = (&raw mut states as *mut state_t).offset((*info).spawnstate as isize) as *mut state_t;
    (*mobj).state = st;
    (*mobj).tics = (*st).tics;
    (*mobj).sprite = (*st).sprite;
    (*mobj).frame = (*st).frame;
    P_SetThingPosition(mobj);
    (*mobj).floorz = (*(*(*mobj).subsector).sector).floorheight;
    (*mobj).ceilingz = (*(*(*mobj).subsector).sector).ceilingheight;
    if z == ONFLOORZ {
        (*mobj).z = (*mobj).floorz;
    } else if z == ONCEILINGZ {
        (*mobj).z = ((*mobj).ceilingz as ::core::ffi::c_int - (*(*mobj).info).height) as fixed_t;
    } else {
        (*mobj).z = z;
    }
    (*mobj).thinker.function.acp1 =
        ::core::mem::transmute::<Option<unsafe extern "C" fn(*mut mobj_t) -> ()>, actionf_p1>(
            Some(P_MobjThinker as unsafe extern "C" fn(*mut mobj_t) -> ()),
        );
    P_AddThinker(&raw mut (*mobj).thinker);
    return mobj;
}
#[no_mangle]
pub static mut itemrespawnque: [mapthing_t; 128] = [mapthing_t {
    x: 0,
    y: 0,
    angle: 0,
    type_0: 0,
    options: 0,
}; 128];
#[no_mangle]
pub static mut itemrespawntime: [::core::ffi::c_int; 128] = [0; 128];
#[no_mangle]
pub static mut iquehead: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut iquetail: ::core::ffi::c_int = 0;
#[no_mangle]
pub unsafe extern "C" fn P_RemoveMobj(mut mobj: *mut mobj_t) {
    if (*mobj).flags & MF_SPECIAL as ::core::ffi::c_int != 0
        && (*mobj).flags & MF_DROPPED as ::core::ffi::c_int == 0
        && (*mobj).type_0 as ::core::ffi::c_uint
            != MT_INV as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*mobj).type_0 as ::core::ffi::c_uint
            != MT_INS as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        itemrespawnque[iquehead as usize] = (*mobj).spawnpoint;
        itemrespawntime[iquehead as usize] = leveltime;
        iquehead = iquehead + 1 as ::core::ffi::c_int & ITEMQUESIZE - 1 as ::core::ffi::c_int;
        if iquehead == iquetail {
            iquetail = iquetail + 1 as ::core::ffi::c_int & ITEMQUESIZE - 1 as ::core::ffi::c_int;
        }
    }
    P_UnsetThingPosition(mobj);
    S_StopSound(mobj);
    P_RemoveThinker(mobj as *mut thinker_t);
}
#[no_mangle]
pub unsafe extern "C" fn P_RespawnSpecials() {
    let mut x: fixed_t = 0;
    let mut y: fixed_t = 0;
    let mut z: fixed_t = 0;
    let mut ss: *mut subsector_t = ::core::ptr::null_mut::<subsector_t>();
    let mut mo: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut mthing: *mut mapthing_t = ::core::ptr::null_mut::<mapthing_t>();
    let mut i: ::core::ffi::c_int = 0;
    if deathmatch != 2 as ::core::ffi::c_int {
        return;
    }
    if iquehead == iquetail {
        return;
    }
    if leveltime - itemrespawntime[iquetail as usize] < 30 as ::core::ffi::c_int * TICRATE {
        return;
    }
    mthing =
        (&raw mut itemrespawnque as *mut mapthing_t).offset(iquetail as isize) as *mut mapthing_t;
    x = (((*mthing).x as ::core::ffi::c_int) << FRACBITS) as fixed_t;
    y = (((*mthing).y as ::core::ffi::c_int) << FRACBITS) as fixed_t;
    ss = R_PointInSubsector(x, y);
    mo = P_SpawnMobj(x, y, (*(*ss).sector).floorheight, MT_IFOG);
    S_StartSound(
        mo as *mut ::core::ffi::c_void,
        sfx_itmbk as ::core::ffi::c_int,
    );
    i = 0 as ::core::ffi::c_int;
    while i < NUMMOBJTYPES as ::core::ffi::c_int {
        if (*mthing).type_0 as ::core::ffi::c_int == mobjinfo[i as usize].doomednum {
            break;
        }
        i += 1;
    }
    if mobjinfo[i as usize].flags & MF_SPAWNCEILING as ::core::ffi::c_int != 0 {
        z = ONCEILINGZ as fixed_t;
    } else {
        z = ONFLOORZ as fixed_t;
    }
    mo = P_SpawnMobj(x, y, z, i as mobjtype_t);
    (*mo).spawnpoint = *mthing;
    (*mo).angle =
        (ANG45 * ((*mthing).angle as ::core::ffi::c_int / 45 as ::core::ffi::c_int)) as angle_t;
    iquetail = iquetail + 1 as ::core::ffi::c_int & ITEMQUESIZE - 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnPlayer(mut mthing: *mut mapthing_t) {
    let mut p: *mut player_t = ::core::ptr::null_mut::<player_t>();
    let mut x: fixed_t = 0;
    let mut y: fixed_t = 0;
    let mut z: fixed_t = 0;
    let mut mobj: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut i: ::core::ffi::c_int = 0;
    if (*mthing).type_0 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        return;
    }
    if playeringame[((*mthing).type_0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize]
        == 0
    {
        return;
    }
    p = (&raw mut players as *mut player_t)
        .offset(((*mthing).type_0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as isize)
        as *mut player_t;
    if (*p).playerstate as ::core::ffi::c_uint
        == PST_REBORN as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        G_PlayerReborn((*mthing).type_0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    }
    x = (((*mthing).x as ::core::ffi::c_int) << FRACBITS) as fixed_t;
    y = (((*mthing).y as ::core::ffi::c_int) << FRACBITS) as fixed_t;
    z = ONFLOORZ as fixed_t;
    mobj = P_SpawnMobj(x, y, z, MT_PLAYER);
    if (*mthing).type_0 as ::core::ffi::c_int > 1 as ::core::ffi::c_int {
        (*mobj).flags |= ((*mthing).type_0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
            << MF_TRANSSHIFT as ::core::ffi::c_int;
    }
    (*mobj).angle =
        (ANG45 * ((*mthing).angle as ::core::ffi::c_int / 45 as ::core::ffi::c_int)) as angle_t;
    (*mobj).player = p as *mut player_s;
    (*mobj).health = (*p).health;
    (*p).mo = mobj;
    (*p).playerstate = PST_LIVE;
    (*p).refire = 0 as ::core::ffi::c_int;
    (*p).message = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*p).damagecount = 0 as ::core::ffi::c_int;
    (*p).bonuscount = 0 as ::core::ffi::c_int;
    (*p).extralight = 0 as ::core::ffi::c_int;
    (*p).fixedcolormap = 0 as ::core::ffi::c_int;
    (*p).viewheight = VIEWHEIGHT as fixed_t;
    P_SetupPsprites(p);
    if deathmatch != 0 {
        i = 0 as ::core::ffi::c_int;
        while i < NUMCARDS as ::core::ffi::c_int {
            (*p).cards[i as usize] = true_0 as boolean;
            i += 1;
        }
    }
    if (*mthing).type_0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int == consoleplayer {
        ST_Start();
        HU_Start();
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnMapThing(mut mthing: *mut mapthing_t) {
    let mut i: ::core::ffi::c_int = 0;
    let mut bit: ::core::ffi::c_int = 0;
    let mut mobj: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut x: fixed_t = 0;
    let mut y: fixed_t = 0;
    let mut z: fixed_t = 0;
    if (*mthing).type_0 as ::core::ffi::c_int == 11 as ::core::ffi::c_int {
        if deathmatch_p
            < (&raw mut deathmatchstarts as *mut mapthing_t)
                .offset(10 as ::core::ffi::c_int as isize) as *mut mapthing_t
        {
            memcpy(
                deathmatch_p as *mut ::core::ffi::c_void,
                mthing as *const ::core::ffi::c_void,
                ::core::mem::size_of::<mapthing_t>() as size_t,
            );
            deathmatch_p = deathmatch_p.offset(1);
        }
        return;
    }
    if (*mthing).type_0 as ::core::ffi::c_int <= 0 as ::core::ffi::c_int {
        return;
    }
    if (*mthing).type_0 as ::core::ffi::c_int <= 4 as ::core::ffi::c_int {
        playerstarts[((*mthing).type_0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize] =
            *mthing;
        if deathmatch == 0 {
            P_SpawnPlayer(mthing);
        }
        return;
    }
    if netgame == 0 && (*mthing).options as ::core::ffi::c_int & 16 as ::core::ffi::c_int != 0 {
        return;
    }
    if gameskill as ::core::ffi::c_int == sk_baby as ::core::ffi::c_int {
        bit = 1 as ::core::ffi::c_int;
    } else if gameskill as ::core::ffi::c_int == sk_nightmare as ::core::ffi::c_int {
        bit = 4 as ::core::ffi::c_int;
    } else {
        bit =
            (1 as ::core::ffi::c_int) << gameskill as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    }
    if (*mthing).options as ::core::ffi::c_int & bit == 0 {
        return;
    }
    i = 0 as ::core::ffi::c_int;
    while i < NUMMOBJTYPES as ::core::ffi::c_int {
        if (*mthing).type_0 as ::core::ffi::c_int == mobjinfo[i as usize].doomednum {
            break;
        }
        i += 1;
    }
    if i == NUMMOBJTYPES as ::core::ffi::c_int {
        I_Error(
            b"P_SpawnMapThing: Unknown type %i at (%i, %i)\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            (*mthing).type_0 as ::core::ffi::c_int,
            (*mthing).x as ::core::ffi::c_int,
            (*mthing).y as ::core::ffi::c_int,
        );
    }
    if deathmatch != 0 && mobjinfo[i as usize].flags & MF_NOTDMATCH as ::core::ffi::c_int != 0 {
        return;
    }
    if nomonsters != 0
        && (i == MT_SKULL as ::core::ffi::c_int
            || mobjinfo[i as usize].flags & MF_COUNTKILL as ::core::ffi::c_int != 0)
    {
        return;
    }
    x = (((*mthing).x as ::core::ffi::c_int) << FRACBITS) as fixed_t;
    y = (((*mthing).y as ::core::ffi::c_int) << FRACBITS) as fixed_t;
    if mobjinfo[i as usize].flags & MF_SPAWNCEILING as ::core::ffi::c_int != 0 {
        z = ONCEILINGZ as fixed_t;
    } else {
        z = ONFLOORZ as fixed_t;
    }
    mobj = P_SpawnMobj(x, y, z, i as mobjtype_t);
    (*mobj).spawnpoint = *mthing;
    if (*mobj).tics > 0 as ::core::ffi::c_int {
        (*mobj).tics = 1 as ::core::ffi::c_int + P_Random() % (*mobj).tics;
    }
    if (*mobj).flags & MF_COUNTKILL as ::core::ffi::c_int != 0 {
        totalkills += 1;
    }
    if (*mobj).flags & MF_COUNTITEM as ::core::ffi::c_int != 0 {
        totalitems += 1;
    }
    (*mobj).angle =
        (ANG45 * ((*mthing).angle as ::core::ffi::c_int / 45 as ::core::ffi::c_int)) as angle_t;
    if (*mthing).options as ::core::ffi::c_int & MTF_AMBUSH != 0 {
        (*mobj).flags |= MF_AMBUSH as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnPuff(mut x: fixed_t, mut y: fixed_t, mut z: fixed_t) {
    let mut th: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    z += P_Random() - P_Random() << 10 as ::core::ffi::c_int;
    th = P_SpawnMobj(x, y, z, MT_PUFF);
    (*th).momz = FRACUNIT as fixed_t;
    (*th).tics -= P_Random() & 3 as ::core::ffi::c_int;
    if (*th).tics < 1 as ::core::ffi::c_int {
        (*th).tics = 1 as ::core::ffi::c_int;
    }
    if attackrange == MELEERANGE {
        P_SetMobjState(th, S_PUFF3);
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnBlood(
    mut x: fixed_t,
    mut y: fixed_t,
    mut z: fixed_t,
    mut damage: ::core::ffi::c_int,
) {
    let mut th: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    z += P_Random() - P_Random() << 10 as ::core::ffi::c_int;
    th = P_SpawnMobj(x, y, z, MT_BLOOD);
    (*th).momz = (FRACUNIT * 2 as ::core::ffi::c_int) as fixed_t;
    (*th).tics -= P_Random() & 3 as ::core::ffi::c_int;
    if (*th).tics < 1 as ::core::ffi::c_int {
        (*th).tics = 1 as ::core::ffi::c_int;
    }
    if damage <= 12 as ::core::ffi::c_int && damage >= 9 as ::core::ffi::c_int {
        P_SetMobjState(th, S_BLOOD2);
    } else if damage < 9 as ::core::ffi::c_int {
        P_SetMobjState(th, S_BLOOD3);
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_CheckMissileSpawn(mut th: *mut mobj_t) {
    (*th).tics -= P_Random() & 3 as ::core::ffi::c_int;
    if (*th).tics < 1 as ::core::ffi::c_int {
        (*th).tics = 1 as ::core::ffi::c_int;
    }
    (*th).x += (*th).momx >> 1 as ::core::ffi::c_int;
    (*th).y += (*th).momy >> 1 as ::core::ffi::c_int;
    (*th).z += (*th).momz >> 1 as ::core::ffi::c_int;
    if P_TryMove(th, (*th).x, (*th).y) == 0 {
        P_ExplodeMissile(th);
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_SubstNullMobj(mut mobj: *mut mobj_t) -> *mut mobj_t {
    if mobj.is_null() {
        static mut dummy_mobj: mobj_t = mobj_s {
            thinker: thinker_s {
                prev: ::core::ptr::null::<thinker_s>() as *mut thinker_s,
                next: ::core::ptr::null::<thinker_s>() as *mut thinker_s,
                function: actionf_t { acv: None },
            },
            x: 0,
            y: 0,
            z: 0,
            snext: ::core::ptr::null::<mobj_s>() as *mut mobj_s,
            sprev: ::core::ptr::null::<mobj_s>() as *mut mobj_s,
            angle: 0,
            sprite: SPR_TROO,
            frame: 0,
            bnext: ::core::ptr::null::<mobj_s>() as *mut mobj_s,
            bprev: ::core::ptr::null::<mobj_s>() as *mut mobj_s,
            subsector: ::core::ptr::null::<subsector_s>() as *mut subsector_s,
            floorz: 0,
            ceilingz: 0,
            radius: 0,
            height: 0,
            momx: 0,
            momy: 0,
            momz: 0,
            validcount: 0,
            type_0: MT_PLAYER,
            info: ::core::ptr::null::<mobjinfo_t>() as *mut mobjinfo_t,
            tics: 0,
            state: ::core::ptr::null::<state_t>() as *mut state_t,
            flags: 0,
            health: 0,
            movedir: 0,
            movecount: 0,
            target: ::core::ptr::null::<mobj_s>() as *mut mobj_s,
            reactiontime: 0,
            threshold: 0,
            player: ::core::ptr::null::<player_s>() as *mut player_s,
            lastlook: 0,
            spawnpoint: mapthing_t {
                x: 0,
                y: 0,
                angle: 0,
                type_0: 0,
                options: 0,
            },
            tracer: ::core::ptr::null::<mobj_s>() as *mut mobj_s,
        };
        dummy_mobj.x = 0 as ::core::ffi::c_int as fixed_t;
        dummy_mobj.y = 0 as ::core::ffi::c_int as fixed_t;
        dummy_mobj.z = 0 as ::core::ffi::c_int as fixed_t;
        dummy_mobj.flags = 0 as ::core::ffi::c_int;
        mobj = &raw mut dummy_mobj;
    }
    return mobj;
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnMissile(
    mut source: *mut mobj_t,
    mut dest: *mut mobj_t,
    mut type_0: mobjtype_t,
) -> *mut mobj_t {
    let mut th: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut an: angle_t = 0;
    let mut dist: ::core::ffi::c_int = 0;
    th = P_SpawnMobj(
        (*source).x,
        (*source).y,
        (*source).z + 4 as fixed_t * 8 as fixed_t * FRACUNIT,
        type_0,
    );
    if (*(*th).info).seesound != 0 {
        S_StartSound(th as *mut ::core::ffi::c_void, (*(*th).info).seesound);
    }
    (*th).target = source as *mut mobj_s;
    an = R_PointToAngle2((*source).x, (*source).y, (*dest).x, (*dest).y);
    if (*dest).flags & MF_SHADOW as ::core::ffi::c_int != 0 {
        an = an.wrapping_add((P_Random() - P_Random() << 20 as ::core::ffi::c_int) as angle_t);
    }
    (*th).angle = an;
    an >>= ANGLETOFINESHIFT;
    (*th).momx = FixedMul(
        (*(*th).info).speed as fixed_t,
        *finecosine.offset(an as isize),
    );
    (*th).momy = FixedMul((*(*th).info).speed as fixed_t, finesine[an as usize]);
    dist = P_AproxDistance((*dest).x - (*source).x, (*dest).y - (*source).y) as ::core::ffi::c_int;
    dist = dist / (*(*th).info).speed;
    if dist < 1 as ::core::ffi::c_int {
        dist = 1 as ::core::ffi::c_int;
    }
    (*th).momz =
        (((*dest).z as ::core::ffi::c_int - (*source).z as ::core::ffi::c_int) / dist) as fixed_t;
    P_CheckMissileSpawn(th);
    return th;
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnPlayerMissile(mut source: *mut mobj_t, mut type_0: mobjtype_t) {
    let mut th: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut an: angle_t = 0;
    let mut x: fixed_t = 0;
    let mut y: fixed_t = 0;
    let mut z: fixed_t = 0;
    let mut slope: fixed_t = 0;
    an = (*source).angle;
    slope = P_AimLineAttack(source, an, 16 as fixed_t * 64 as fixed_t * FRACUNIT);
    if linetarget.is_null() {
        an = an.wrapping_add(((1 as ::core::ffi::c_int) << 26 as ::core::ffi::c_int) as angle_t);
        slope = P_AimLineAttack(source, an, 16 as fixed_t * 64 as fixed_t * FRACUNIT);
        if linetarget.is_null() {
            an =
                an.wrapping_sub(((2 as ::core::ffi::c_int) << 26 as ::core::ffi::c_int) as angle_t);
            slope = P_AimLineAttack(source, an, 16 as fixed_t * 64 as fixed_t * FRACUNIT);
        }
        if linetarget.is_null() {
            an = (*source).angle;
            slope = 0 as ::core::ffi::c_int as fixed_t;
        }
    }
    x = (*source).x;
    y = (*source).y;
    z = ((*source).z as ::core::ffi::c_int
        + 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    th = P_SpawnMobj(x, y, z, type_0);
    if (*(*th).info).seesound != 0 {
        S_StartSound(th as *mut ::core::ffi::c_void, (*(*th).info).seesound);
    }
    (*th).target = source as *mut mobj_s;
    (*th).angle = an;
    (*th).momx = FixedMul(
        (*(*th).info).speed as fixed_t,
        *finecosine.offset((an >> ANGLETOFINESHIFT) as isize),
    );
    (*th).momy = FixedMul(
        (*(*th).info).speed as fixed_t,
        finesine[(an >> ANGLETOFINESHIFT) as usize],
    );
    (*th).momz = FixedMul((*(*th).info).speed as fixed_t, slope);
    P_CheckMissileSpawn(th);
}
