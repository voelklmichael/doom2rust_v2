use crate::types::*;
extern "C" {
    static mut stderr: *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn FixedMul(a: fixed_t, b: fixed_t) -> fixed_t;
    fn FixedDiv(a: fixed_t, b: fixed_t) -> fixed_t;
    fn P_Random() -> ::core::ffi::c_int;
    fn I_Error(error: *mut ::core::ffi::c_char, ...);
    static mut myargv: *mut *mut ::core::ffi::c_char;
    fn M_CheckParmWithArgs(
        check: *mut ::core::ffi::c_char,
        num_args: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn M_StrToInt(str: *const ::core::ffi::c_char, result: *mut ::core::ffi::c_int) -> boolean;
    static finesine: [fixed_t; 10240];
    static mut finecosine: *const fixed_t;
    static mut lines: *mut line_t;
    static mut validcount: ::core::ffi::c_int;
    fn R_PointToAngle2(x1: fixed_t, y1: fixed_t, x2: fixed_t, y2: fixed_t) -> angle_t;
    fn R_PointInSubsector(x: fixed_t, y: fixed_t) -> *mut subsector_t;
    fn P_SpawnMobj(x: fixed_t, y: fixed_t, z: fixed_t, type_0: mobjtype_t) -> *mut mobj_t;
    fn P_RemoveMobj(th: *mut mobj_t);
    fn P_SubstNullMobj(th: *mut mobj_t) -> *mut mobj_t;
    fn P_SetMobjState(mobj: *mut mobj_t, state: statenum_t) -> boolean;
    fn P_SpawnPuff(x: fixed_t, y: fixed_t, z: fixed_t);
    fn P_SpawnBlood(x: fixed_t, y: fixed_t, z: fixed_t, damage: ::core::ffi::c_int);
    fn P_AproxDistance(dx: fixed_t, dy: fixed_t) -> fixed_t;
    fn P_PointOnLineSide(x: fixed_t, y: fixed_t, line: *mut line_t) -> ::core::ffi::c_int;
    fn P_BoxOnLineSide(tmbox: *mut fixed_t, ld: *mut line_t) -> ::core::ffi::c_int;
    static mut opentop: fixed_t;
    static mut openbottom: fixed_t;
    static mut openrange: fixed_t;
    static mut lowfloor: fixed_t;
    fn P_LineOpening(linedef: *mut line_t);
    fn P_BlockLinesIterator(
        x: ::core::ffi::c_int,
        y: ::core::ffi::c_int,
        func: Option<unsafe extern "C" fn(*mut line_t) -> boolean>,
    ) -> boolean;
    fn P_BlockThingsIterator(
        x: ::core::ffi::c_int,
        y: ::core::ffi::c_int,
        func: Option<unsafe extern "C" fn(*mut mobj_t) -> boolean>,
    ) -> boolean;
    static mut trace: divline_t;
    fn P_PathTraverse(
        x1: fixed_t,
        y1: fixed_t,
        x2: fixed_t,
        y2: fixed_t,
        flags: ::core::ffi::c_int,
        trav: Option<unsafe extern "C" fn(*mut intercept_t) -> boolean>,
    ) -> boolean;
    fn P_UnsetThingPosition(thing: *mut mobj_t);
    fn P_SetThingPosition(thing: *mut mobj_t);
    fn P_CheckSight(t1: *mut mobj_t, t2: *mut mobj_t) -> boolean;
    static mut bmaporgx: fixed_t;
    static mut bmaporgy: fixed_t;
    fn P_TouchSpecialThing(special: *mut mobj_t, toucher: *mut mobj_t);
    fn P_DamageMobj(
        target: *mut mobj_t,
        inflictor: *mut mobj_t,
        source: *mut mobj_t,
        damage: ::core::ffi::c_int,
    );
    fn P_UseSpecialLine(thing: *mut mobj_t, line: *mut line_t, side: ::core::ffi::c_int)
        -> boolean;
    fn P_ShootSpecialLine(thing: *mut mobj_t, line: *mut line_t);
    fn P_CrossSpecialLine(
        linenum: ::core::ffi::c_int,
        side: ::core::ffi::c_int,
        thing: *mut mobj_t,
    );
    fn S_StartSound(origin: *mut ::core::ffi::c_void, sound_id: ::core::ffi::c_int);
    static mut gamemap: ::core::ffi::c_int;
    static mut leveltime: ::core::ffi::c_int;
    static mut skyflatnum: ::core::ffi::c_int;
    static mut topslope: fixed_t;
    static mut bottomslope: fixed_t;
}
#[no_mangle]
pub static mut tmbbox: [fixed_t; 4] = [0; 4];
#[no_mangle]
pub static mut tmthing: *mut mobj_t = ::core::ptr::null::<mobj_t>() as *mut mobj_t;
#[no_mangle]
pub static mut tmflags: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut tmx: fixed_t = 0;
#[no_mangle]
pub static mut tmy: fixed_t = 0;
#[no_mangle]
pub static mut floatok: boolean = 0;
#[no_mangle]
pub static mut tmfloorz: fixed_t = 0;
#[no_mangle]
pub static mut tmceilingz: fixed_t = 0;
#[no_mangle]
pub static mut tmdropoffz: fixed_t = 0;
#[no_mangle]
pub static mut ceilingline: *mut line_t = ::core::ptr::null::<line_t>() as *mut line_t;
#[no_mangle]
pub static mut spechit: [*mut line_t; 20] = [::core::ptr::null::<line_t>() as *mut line_t; 20];
#[no_mangle]
pub static mut numspechit: ::core::ffi::c_int = 0;
#[no_mangle]
pub unsafe extern "C" fn PIT_StompThing(mut thing: *mut mobj_t) -> boolean {
    let mut blockdist: fixed_t = 0;
    if (*thing).flags & MF_SHOOTABLE as ::core::ffi::c_int == 0 {
        return true_0 as boolean;
    }
    blockdist = (*thing).radius + (*tmthing).radius;
    if abs((*thing).x as ::core::ffi::c_int - tmx as ::core::ffi::c_int) >= blockdist
        || abs((*thing).y as ::core::ffi::c_int - tmy as ::core::ffi::c_int) >= blockdist
    {
        return true_0 as boolean;
    }
    if thing == tmthing {
        return true_0 as boolean;
    }
    if (*tmthing).player.is_null() && gamemap != 30 as ::core::ffi::c_int {
        return false_0 as boolean;
    }
    P_DamageMobj(thing, tmthing, tmthing, 10000 as ::core::ffi::c_int);
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_TeleportMove(
    mut thing: *mut mobj_t,
    mut x: fixed_t,
    mut y: fixed_t,
) -> boolean {
    let mut xl: ::core::ffi::c_int = 0;
    let mut xh: ::core::ffi::c_int = 0;
    let mut yl: ::core::ffi::c_int = 0;
    let mut yh: ::core::ffi::c_int = 0;
    let mut bx: ::core::ffi::c_int = 0;
    let mut by: ::core::ffi::c_int = 0;
    let mut newsubsec: *mut subsector_t = ::core::ptr::null_mut::<subsector_t>();
    tmthing = thing;
    tmflags = (*thing).flags;
    tmx = x;
    tmy = y;
    tmbbox[BOXTOP as ::core::ffi::c_int as usize] = y + (*tmthing).radius;
    tmbbox[BOXBOTTOM as ::core::ffi::c_int as usize] = y - (*tmthing).radius;
    tmbbox[BOXRIGHT as ::core::ffi::c_int as usize] = x + (*tmthing).radius;
    tmbbox[BOXLEFT as ::core::ffi::c_int as usize] = x - (*tmthing).radius;
    newsubsec = R_PointInSubsector(x, y);
    ceilingline = ::core::ptr::null_mut::<line_t>();
    tmdropoffz = (*(*newsubsec).sector).floorheight;
    tmfloorz = tmdropoffz;
    tmceilingz = (*(*newsubsec).sector).ceilingheight;
    validcount += 1;
    numspechit = 0 as ::core::ffi::c_int;
    xl = tmbbox[BOXLEFT as ::core::ffi::c_int as usize]
        - bmaporgx as ::core::ffi::c_int
        - 32 as ::core::ffi::c_int * FRACUNIT
        >> MAPBLOCKSHIFT;
    xh = tmbbox[BOXRIGHT as ::core::ffi::c_int as usize] - bmaporgx as ::core::ffi::c_int
        + 32 as ::core::ffi::c_int * FRACUNIT
        >> MAPBLOCKSHIFT;
    yl = tmbbox[BOXBOTTOM as ::core::ffi::c_int as usize]
        - bmaporgy as ::core::ffi::c_int
        - 32 as ::core::ffi::c_int * FRACUNIT
        >> MAPBLOCKSHIFT;
    yh = tmbbox[BOXTOP as ::core::ffi::c_int as usize] - bmaporgy as ::core::ffi::c_int
        + 32 as ::core::ffi::c_int * FRACUNIT
        >> MAPBLOCKSHIFT;
    bx = xl;
    while bx <= xh {
        by = yl;
        while by <= yh {
            if P_BlockThingsIterator(
                bx,
                by,
                Some(PIT_StompThing as unsafe extern "C" fn(*mut mobj_t) -> boolean),
            ) == 0
            {
                return false_0 as boolean;
            }
            by += 1;
        }
        bx += 1;
    }
    P_UnsetThingPosition(thing);
    (*thing).floorz = tmfloorz;
    (*thing).ceilingz = tmceilingz;
    (*thing).x = x;
    (*thing).y = y;
    P_SetThingPosition(thing);
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn PIT_CheckLine(mut ld: *mut line_t) -> boolean {
    if tmbbox[BOXRIGHT as ::core::ffi::c_int as usize]
        <= (*ld).bbox[BOXLEFT as ::core::ffi::c_int as usize]
        || tmbbox[BOXLEFT as ::core::ffi::c_int as usize]
            >= (*ld).bbox[BOXRIGHT as ::core::ffi::c_int as usize]
        || tmbbox[BOXTOP as ::core::ffi::c_int as usize]
            <= (*ld).bbox[BOXBOTTOM as ::core::ffi::c_int as usize]
        || tmbbox[BOXBOTTOM as ::core::ffi::c_int as usize]
            >= (*ld).bbox[BOXTOP as ::core::ffi::c_int as usize]
    {
        return true_0 as boolean;
    }
    if P_BoxOnLineSide(&raw mut tmbbox as *mut fixed_t, ld) != -(1 as ::core::ffi::c_int) {
        return true_0 as boolean;
    }
    if (*ld).backsector.is_null() {
        return false_0 as boolean;
    }
    if (*tmthing).flags & MF_MISSILE as ::core::ffi::c_int == 0 {
        if (*ld).flags as ::core::ffi::c_int & ML_BLOCKING != 0 {
            return false_0 as boolean;
        }
        if (*tmthing).player.is_null() && (*ld).flags as ::core::ffi::c_int & ML_BLOCKMONSTERS != 0
        {
            return false_0 as boolean;
        }
    }
    P_LineOpening(ld);
    if opentop < tmceilingz {
        tmceilingz = opentop;
        ceilingline = ld;
    }
    if openbottom > tmfloorz {
        tmfloorz = openbottom;
    }
    if lowfloor < tmdropoffz {
        tmdropoffz = lowfloor;
    }
    if (*ld).special != 0 {
        spechit[numspechit as usize] = ld;
        numspechit += 1;
        if numspechit > MAXSPECIALCROSS_ORIGINAL {
            SpechitOverrun(ld);
        }
    }
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn PIT_CheckThing(mut thing: *mut mobj_t) -> boolean {
    let mut blockdist: fixed_t = 0;
    let mut solid: boolean = 0;
    let mut damage: ::core::ffi::c_int = 0;
    if (*thing).flags
        & (MF_SOLID as ::core::ffi::c_int
            | MF_SPECIAL as ::core::ffi::c_int
            | MF_SHOOTABLE as ::core::ffi::c_int)
        == 0
    {
        return true_0 as boolean;
    }
    blockdist = (*thing).radius + (*tmthing).radius;
    if abs((*thing).x as ::core::ffi::c_int - tmx as ::core::ffi::c_int) >= blockdist
        || abs((*thing).y as ::core::ffi::c_int - tmy as ::core::ffi::c_int) >= blockdist
    {
        return true_0 as boolean;
    }
    if thing == tmthing {
        return true_0 as boolean;
    }
    if (*tmthing).flags & MF_SKULLFLY as ::core::ffi::c_int != 0 {
        damage = (P_Random() % 8 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            * (*(*tmthing).info).damage;
        P_DamageMobj(thing, tmthing, tmthing, damage);
        (*tmthing).flags &= !(MF_SKULLFLY as ::core::ffi::c_int);
        (*tmthing).momz = 0 as ::core::ffi::c_int as fixed_t;
        (*tmthing).momy = (*tmthing).momz;
        (*tmthing).momx = (*tmthing).momy;
        P_SetMobjState(tmthing, (*(*tmthing).info).spawnstate as statenum_t);
        return false_0 as boolean;
    }
    if (*tmthing).flags & MF_MISSILE as ::core::ffi::c_int != 0 {
        if (*tmthing).z > (*thing).z + (*thing).height {
            return true_0 as boolean;
        }
        if (*tmthing).z + (*tmthing).height < (*thing).z {
            return true_0 as boolean;
        }
        if !(*tmthing).target.is_null()
            && ((*(*tmthing).target).type_0 as ::core::ffi::c_uint
                == (*thing).type_0 as ::core::ffi::c_uint
                || (*(*tmthing).target).type_0 as ::core::ffi::c_uint
                    == MT_KNIGHT as ::core::ffi::c_int as ::core::ffi::c_uint
                    && (*thing).type_0 as ::core::ffi::c_uint
                        == MT_BRUISER as ::core::ffi::c_int as ::core::ffi::c_uint
                || (*(*tmthing).target).type_0 as ::core::ffi::c_uint
                    == MT_BRUISER as ::core::ffi::c_int as ::core::ffi::c_uint
                    && (*thing).type_0 as ::core::ffi::c_uint
                        == MT_KNIGHT as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            if thing == (*tmthing).target {
                return true_0 as boolean;
            }
            if (*thing).type_0 as ::core::ffi::c_uint
                != MT_PLAYER as ::core::ffi::c_int as ::core::ffi::c_uint
                && deh_species_infighting == 0
            {
                return false_0 as boolean;
            }
        }
        if (*thing).flags & MF_SHOOTABLE as ::core::ffi::c_int == 0 {
            return ((*thing).flags & MF_SOLID as ::core::ffi::c_int == 0) as ::core::ffi::c_int
                as boolean;
        }
        damage = (P_Random() % 8 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            * (*(*tmthing).info).damage;
        P_DamageMobj(thing, tmthing, (*tmthing).target as *mut mobj_t, damage);
        return false_0 as boolean;
    }
    if (*thing).flags & MF_SPECIAL as ::core::ffi::c_int != 0 {
        solid = ((*thing).flags & MF_SOLID as ::core::ffi::c_int) as boolean;
        if tmflags & MF_PICKUP as ::core::ffi::c_int != 0 {
            P_TouchSpecialThing(thing, tmthing);
        }
        return (solid == 0) as ::core::ffi::c_int as boolean;
    }
    return ((*thing).flags & MF_SOLID as ::core::ffi::c_int == 0) as ::core::ffi::c_int as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_CheckPosition(
    mut thing: *mut mobj_t,
    mut x: fixed_t,
    mut y: fixed_t,
) -> boolean {
    let mut xl: ::core::ffi::c_int = 0;
    let mut xh: ::core::ffi::c_int = 0;
    let mut yl: ::core::ffi::c_int = 0;
    let mut yh: ::core::ffi::c_int = 0;
    let mut bx: ::core::ffi::c_int = 0;
    let mut by: ::core::ffi::c_int = 0;
    let mut newsubsec: *mut subsector_t = ::core::ptr::null_mut::<subsector_t>();
    tmthing = thing;
    tmflags = (*thing).flags;
    tmx = x;
    tmy = y;
    tmbbox[BOXTOP as ::core::ffi::c_int as usize] = y + (*tmthing).radius;
    tmbbox[BOXBOTTOM as ::core::ffi::c_int as usize] = y - (*tmthing).radius;
    tmbbox[BOXRIGHT as ::core::ffi::c_int as usize] = x + (*tmthing).radius;
    tmbbox[BOXLEFT as ::core::ffi::c_int as usize] = x - (*tmthing).radius;
    newsubsec = R_PointInSubsector(x, y);
    ceilingline = ::core::ptr::null_mut::<line_t>();
    tmdropoffz = (*(*newsubsec).sector).floorheight;
    tmfloorz = tmdropoffz;
    tmceilingz = (*(*newsubsec).sector).ceilingheight;
    validcount += 1;
    numspechit = 0 as ::core::ffi::c_int;
    if tmflags & MF_NOCLIP as ::core::ffi::c_int != 0 {
        return true_0 as boolean;
    }
    xl = tmbbox[BOXLEFT as ::core::ffi::c_int as usize]
        - bmaporgx as ::core::ffi::c_int
        - 32 as ::core::ffi::c_int * FRACUNIT
        >> MAPBLOCKSHIFT;
    xh = tmbbox[BOXRIGHT as ::core::ffi::c_int as usize] - bmaporgx as ::core::ffi::c_int
        + 32 as ::core::ffi::c_int * FRACUNIT
        >> MAPBLOCKSHIFT;
    yl = tmbbox[BOXBOTTOM as ::core::ffi::c_int as usize]
        - bmaporgy as ::core::ffi::c_int
        - 32 as ::core::ffi::c_int * FRACUNIT
        >> MAPBLOCKSHIFT;
    yh = tmbbox[BOXTOP as ::core::ffi::c_int as usize] - bmaporgy as ::core::ffi::c_int
        + 32 as ::core::ffi::c_int * FRACUNIT
        >> MAPBLOCKSHIFT;
    bx = xl;
    while bx <= xh {
        by = yl;
        while by <= yh {
            if P_BlockThingsIterator(
                bx,
                by,
                Some(PIT_CheckThing as unsafe extern "C" fn(*mut mobj_t) -> boolean),
            ) == 0
            {
                return false_0 as boolean;
            }
            by += 1;
        }
        bx += 1;
    }
    xl = (tmbbox[BOXLEFT as ::core::ffi::c_int as usize] - bmaporgx >> MAPBLOCKSHIFT)
        as ::core::ffi::c_int;
    xh = (tmbbox[BOXRIGHT as ::core::ffi::c_int as usize] - bmaporgx >> MAPBLOCKSHIFT)
        as ::core::ffi::c_int;
    yl = (tmbbox[BOXBOTTOM as ::core::ffi::c_int as usize] - bmaporgy >> MAPBLOCKSHIFT)
        as ::core::ffi::c_int;
    yh = (tmbbox[BOXTOP as ::core::ffi::c_int as usize] - bmaporgy >> MAPBLOCKSHIFT)
        as ::core::ffi::c_int;
    bx = xl;
    while bx <= xh {
        by = yl;
        while by <= yh {
            if P_BlockLinesIterator(
                bx,
                by,
                Some(PIT_CheckLine as unsafe extern "C" fn(*mut line_t) -> boolean),
            ) == 0
            {
                return false_0 as boolean;
            }
            by += 1;
        }
        bx += 1;
    }
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_TryMove(
    mut thing: *mut mobj_t,
    mut x: fixed_t,
    mut y: fixed_t,
) -> boolean {
    let mut oldx: fixed_t = 0;
    let mut oldy: fixed_t = 0;
    let mut side: ::core::ffi::c_int = 0;
    let mut oldside: ::core::ffi::c_int = 0;
    let mut ld: *mut line_t = ::core::ptr::null_mut::<line_t>();
    floatok = false_0 as boolean;
    if P_CheckPosition(thing, x, y) == 0 {
        return false_0 as boolean;
    }
    if (*thing).flags & MF_NOCLIP as ::core::ffi::c_int == 0 {
        if tmceilingz - tmfloorz < (*thing).height {
            return false_0 as boolean;
        }
        floatok = true_0 as boolean;
        if (*thing).flags & MF_TELEPORT as ::core::ffi::c_int == 0
            && tmceilingz - (*thing).z < (*thing).height
        {
            return false_0 as boolean;
        }
        if (*thing).flags & MF_TELEPORT as ::core::ffi::c_int == 0
            && tmfloorz - (*thing).z > 24 as ::core::ffi::c_int * FRACUNIT
        {
            return false_0 as boolean;
        }
        if (*thing).flags & (MF_DROPOFF as ::core::ffi::c_int | MF_FLOAT as ::core::ffi::c_int) == 0
            && tmfloorz - tmdropoffz > 24 as ::core::ffi::c_int * FRACUNIT
        {
            return false_0 as boolean;
        }
    }
    P_UnsetThingPosition(thing);
    oldx = (*thing).x;
    oldy = (*thing).y;
    (*thing).floorz = tmfloorz;
    (*thing).ceilingz = tmceilingz;
    (*thing).x = x;
    (*thing).y = y;
    P_SetThingPosition(thing);
    if (*thing).flags & (MF_TELEPORT as ::core::ffi::c_int | MF_NOCLIP as ::core::ffi::c_int) == 0 {
        loop {
            let fresh0 = numspechit;
            numspechit = numspechit - 1;
            if !(fresh0 != 0) {
                break;
            }
            ld = spechit[numspechit as usize];
            side = P_PointOnLineSide((*thing).x, (*thing).y, ld);
            oldside = P_PointOnLineSide(oldx, oldy, ld);
            if side != oldside {
                if (*ld).special != 0 {
                    P_CrossSpecialLine(
                        ld.offset_from(lines) as ::core::ffi::c_long as ::core::ffi::c_int,
                        oldside,
                        thing,
                    );
                }
            }
        }
    }
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_ThingHeightClip(mut thing: *mut mobj_t) -> boolean {
    let mut onfloor: boolean = 0;
    onfloor = ((*thing).z == (*thing).floorz) as ::core::ffi::c_int as boolean;
    P_CheckPosition(thing, (*thing).x, (*thing).y);
    (*thing).floorz = tmfloorz;
    (*thing).ceilingz = tmceilingz;
    if onfloor != 0 {
        (*thing).z = (*thing).floorz;
    } else if (*thing).z + (*thing).height > (*thing).ceilingz {
        (*thing).z = (*thing).ceilingz - (*thing).height;
    }
    if (*thing).ceilingz - (*thing).floorz < (*thing).height {
        return false_0 as boolean;
    }
    return true_0 as boolean;
}
#[no_mangle]
pub static mut bestslidefrac: fixed_t = 0;
#[no_mangle]
pub static mut secondslidefrac: fixed_t = 0;
#[no_mangle]
pub static mut bestslideline: *mut line_t = ::core::ptr::null::<line_t>() as *mut line_t;
#[no_mangle]
pub static mut secondslideline: *mut line_t = ::core::ptr::null::<line_t>() as *mut line_t;
#[no_mangle]
pub static mut slidemo: *mut mobj_t = ::core::ptr::null::<mobj_t>() as *mut mobj_t;
#[no_mangle]
pub static mut tmxmove: fixed_t = 0;
#[no_mangle]
pub static mut tmymove: fixed_t = 0;
#[no_mangle]
pub unsafe extern "C" fn P_HitSlideLine(mut ld: *mut line_t) {
    let mut side: ::core::ffi::c_int = 0;
    let mut lineangle: angle_t = 0;
    let mut moveangle: angle_t = 0;
    let mut deltaangle: angle_t = 0;
    let mut movelen: fixed_t = 0;
    let mut newlen: fixed_t = 0;
    if (*ld).slopetype as ::core::ffi::c_uint
        == ST_HORIZONTAL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        tmymove = 0 as ::core::ffi::c_int as fixed_t;
        return;
    }
    if (*ld).slopetype as ::core::ffi::c_uint
        == ST_VERTICAL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        tmxmove = 0 as ::core::ffi::c_int as fixed_t;
        return;
    }
    side = P_PointOnLineSide((*slidemo).x, (*slidemo).y, ld);
    lineangle = R_PointToAngle2(0 as fixed_t, 0 as fixed_t, (*ld).dx, (*ld).dy);
    if side == 1 as ::core::ffi::c_int {
        lineangle = (lineangle as ::core::ffi::c_uint).wrapping_add(ANG180) as angle_t as angle_t;
    }
    moveangle = R_PointToAngle2(0 as fixed_t, 0 as fixed_t, tmxmove, tmymove);
    deltaangle = moveangle.wrapping_sub(lineangle);
    if deltaangle > ANG180 {
        deltaangle = (deltaangle as ::core::ffi::c_uint).wrapping_add(ANG180) as angle_t as angle_t;
    }
    lineangle >>= ANGLETOFINESHIFT;
    deltaangle >>= ANGLETOFINESHIFT;
    movelen = P_AproxDistance(tmxmove, tmymove);
    newlen = FixedMul(movelen, *finecosine.offset(deltaangle as isize));
    tmxmove = FixedMul(newlen, *finecosine.offset(lineangle as isize));
    tmymove = FixedMul(newlen, finesine[lineangle as usize]);
}
#[no_mangle]
pub unsafe extern "C" fn PTR_SlideTraverse(mut in_0: *mut intercept_t) -> boolean {
    let mut li: *mut line_t = ::core::ptr::null_mut::<line_t>();
    if (*in_0).isaline == 0 {
        I_Error(
            b"PTR_SlideTraverse: not a line?\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    li = (*in_0).d.line;
    if (*li).flags as ::core::ffi::c_int & ML_TWOSIDED == 0 {
        if P_PointOnLineSide((*slidemo).x, (*slidemo).y, li) != 0 {
            return true_0 as boolean;
        }
    } else {
        P_LineOpening(li);
        if !(openrange < (*slidemo).height) {
            if !(opentop - (*slidemo).z < (*slidemo).height) {
                if !(openbottom - (*slidemo).z > 24 as ::core::ffi::c_int * FRACUNIT) {
                    return true_0 as boolean;
                }
            }
        }
    }
    if (*in_0).frac < bestslidefrac {
        secondslidefrac = bestslidefrac;
        secondslideline = bestslideline;
        bestslidefrac = (*in_0).frac;
        bestslideline = li;
    }
    return false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_SlideMove(mut mo: *mut mobj_t) {
    let mut leadx: fixed_t = 0;
    let mut leady: fixed_t = 0;
    let mut trailx: fixed_t = 0;
    let mut traily: fixed_t = 0;
    let mut newx: fixed_t = 0;
    let mut newy: fixed_t = 0;
    let mut hitcount: ::core::ffi::c_int = 0;
    slidemo = mo;
    hitcount = 0 as ::core::ffi::c_int;
    loop {
        hitcount += 1;
        if hitcount == 3 as ::core::ffi::c_int {
            break;
        }
        if (*mo).momx > 0 as ::core::ffi::c_int {
            leadx = (*mo).x + (*mo).radius;
            trailx = (*mo).x - (*mo).radius;
        } else {
            leadx = (*mo).x - (*mo).radius;
            trailx = (*mo).x + (*mo).radius;
        }
        if (*mo).momy > 0 as ::core::ffi::c_int {
            leady = (*mo).y + (*mo).radius;
            traily = (*mo).y - (*mo).radius;
        } else {
            leady = (*mo).y - (*mo).radius;
            traily = (*mo).y + (*mo).radius;
        }
        bestslidefrac = (FRACUNIT + 1 as ::core::ffi::c_int) as fixed_t;
        P_PathTraverse(
            leadx,
            leady,
            leadx + (*mo).momx,
            leady + (*mo).momy,
            PT_ADDLINES,
            Some(PTR_SlideTraverse as unsafe extern "C" fn(*mut intercept_t) -> boolean),
        );
        P_PathTraverse(
            trailx,
            leady,
            trailx + (*mo).momx,
            leady + (*mo).momy,
            PT_ADDLINES,
            Some(PTR_SlideTraverse as unsafe extern "C" fn(*mut intercept_t) -> boolean),
        );
        P_PathTraverse(
            leadx,
            traily,
            leadx + (*mo).momx,
            traily + (*mo).momy,
            PT_ADDLINES,
            Some(PTR_SlideTraverse as unsafe extern "C" fn(*mut intercept_t) -> boolean),
        );
        if bestslidefrac == FRACUNIT + 1 as ::core::ffi::c_int {
            break;
        }
        bestslidefrac -= 0x800 as ::core::ffi::c_int;
        if bestslidefrac > 0 as ::core::ffi::c_int {
            newx = FixedMul((*mo).momx, bestslidefrac);
            newy = FixedMul((*mo).momy, bestslidefrac);
            if P_TryMove(mo, (*mo).x + newx, (*mo).y + newy) == 0 {
                break;
            }
        }
        bestslidefrac = (FRACUNIT
            - (bestslidefrac as ::core::ffi::c_int + 0x800 as ::core::ffi::c_int))
            as fixed_t;
        if bestslidefrac > FRACUNIT {
            bestslidefrac = FRACUNIT as fixed_t;
        }
        if bestslidefrac <= 0 as ::core::ffi::c_int {
            return;
        }
        tmxmove = FixedMul((*mo).momx, bestslidefrac);
        tmymove = FixedMul((*mo).momy, bestslidefrac);
        P_HitSlideLine(bestslideline);
        (*mo).momx = tmxmove;
        (*mo).momy = tmymove;
        if P_TryMove(mo, (*mo).x + tmxmove, (*mo).y + tmymove) == 0 {
            continue;
        }
        return;
    }
    if P_TryMove(mo, (*mo).x, (*mo).y + (*mo).momy) == 0 {
        P_TryMove(mo, (*mo).x + (*mo).momx, (*mo).y);
    }
}
#[no_mangle]
pub static mut linetarget: *mut mobj_t = ::core::ptr::null::<mobj_t>() as *mut mobj_t;
#[no_mangle]
pub static mut shootthing: *mut mobj_t = ::core::ptr::null::<mobj_t>() as *mut mobj_t;
#[no_mangle]
pub static mut shootz: fixed_t = 0;
#[no_mangle]
pub static mut la_damage: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut attackrange: fixed_t = 0;
#[no_mangle]
pub static mut aimslope: fixed_t = 0;
#[no_mangle]
pub unsafe extern "C" fn PTR_AimTraverse(mut in_0: *mut intercept_t) -> boolean {
    let mut li: *mut line_t = ::core::ptr::null_mut::<line_t>();
    let mut th: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut slope: fixed_t = 0;
    let mut thingtopslope: fixed_t = 0;
    let mut thingbottomslope: fixed_t = 0;
    let mut dist: fixed_t = 0;
    if (*in_0).isaline != 0 {
        li = (*in_0).d.line;
        if (*li).flags as ::core::ffi::c_int & ML_TWOSIDED == 0 {
            return false_0 as boolean;
        }
        P_LineOpening(li);
        if openbottom >= opentop {
            return false_0 as boolean;
        }
        dist = FixedMul(attackrange, (*in_0).frac);
        if (*li).backsector.is_null()
            || (*(*li).frontsector).floorheight != (*(*li).backsector).floorheight
        {
            slope = FixedDiv(openbottom - shootz, dist);
            if slope > bottomslope {
                bottomslope = slope;
            }
        }
        if (*li).backsector.is_null()
            || (*(*li).frontsector).ceilingheight != (*(*li).backsector).ceilingheight
        {
            slope = FixedDiv(opentop - shootz, dist);
            if slope < topslope {
                topslope = slope;
            }
        }
        if topslope <= bottomslope {
            return false_0 as boolean;
        }
        return true_0 as boolean;
    }
    th = (*in_0).d.thing;
    if th == shootthing {
        return true_0 as boolean;
    }
    if (*th).flags & MF_SHOOTABLE as ::core::ffi::c_int == 0 {
        return true_0 as boolean;
    }
    dist = FixedMul(attackrange, (*in_0).frac);
    thingtopslope = FixedDiv((*th).z + (*th).height - shootz, dist);
    if thingtopslope < bottomslope {
        return true_0 as boolean;
    }
    thingbottomslope = FixedDiv((*th).z - shootz, dist);
    if thingbottomslope > topslope {
        return true_0 as boolean;
    }
    if thingtopslope > topslope {
        thingtopslope = topslope;
    }
    if thingbottomslope < bottomslope {
        thingbottomslope = bottomslope;
    }
    aimslope = ((thingtopslope as ::core::ffi::c_int + thingbottomslope as ::core::ffi::c_int)
        / 2 as ::core::ffi::c_int) as fixed_t;
    linetarget = th;
    return false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn PTR_ShootTraverse(mut in_0: *mut intercept_t) -> boolean {
    let mut current_block: u64;
    let mut x: fixed_t = 0;
    let mut y: fixed_t = 0;
    let mut z: fixed_t = 0;
    let mut frac: fixed_t = 0;
    let mut li: *mut line_t = ::core::ptr::null_mut::<line_t>();
    let mut th: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut slope: fixed_t = 0;
    let mut dist: fixed_t = 0;
    let mut thingtopslope: fixed_t = 0;
    let mut thingbottomslope: fixed_t = 0;
    if (*in_0).isaline != 0 {
        li = (*in_0).d.line;
        if (*li).special != 0 {
            P_ShootSpecialLine(shootthing, li);
        }
        if !((*li).flags as ::core::ffi::c_int & ML_TWOSIDED == 0) {
            P_LineOpening(li);
            dist = FixedMul(attackrange, (*in_0).frac);
            if (*li).backsector.is_null() {
                slope = FixedDiv(openbottom - shootz, dist);
                if slope > aimslope {
                    current_block = 12397509846962117245;
                } else {
                    slope = FixedDiv(opentop - shootz, dist);
                    if slope < aimslope {
                        current_block = 12397509846962117245;
                    } else {
                        current_block = 4808432441040389987;
                    }
                }
            } else {
                if (*(*li).frontsector).floorheight != (*(*li).backsector).floorheight {
                    slope = FixedDiv(openbottom - shootz, dist);
                    if slope > aimslope {
                        current_block = 12397509846962117245;
                    } else {
                        current_block = 12039483399334584727;
                    }
                } else {
                    current_block = 12039483399334584727;
                }
                match current_block {
                    12397509846962117245 => {}
                    _ => {
                        if (*(*li).frontsector).ceilingheight != (*(*li).backsector).ceilingheight {
                            slope = FixedDiv(opentop - shootz, dist);
                            if slope < aimslope {
                                current_block = 12397509846962117245;
                            } else {
                                current_block = 4808432441040389987;
                            }
                        } else {
                            current_block = 4808432441040389987;
                        }
                    }
                }
            }
            match current_block {
                12397509846962117245 => {}
                _ => return true_0 as boolean,
            }
        }
        frac = (*in_0).frac - FixedDiv(4 as fixed_t * FRACUNIT, attackrange);
        x = trace.x + FixedMul(trace.dx, frac);
        y = trace.y + FixedMul(trace.dy, frac);
        z = shootz + FixedMul(aimslope, FixedMul(frac, attackrange));
        if (*(*li).frontsector).ceilingpic as ::core::ffi::c_int == skyflatnum {
            if z > (*(*li).frontsector).ceilingheight {
                return false_0 as boolean;
            }
            if !(*li).backsector.is_null()
                && (*(*li).backsector).ceilingpic as ::core::ffi::c_int == skyflatnum
            {
                return false_0 as boolean;
            }
        }
        P_SpawnPuff(x, y, z);
        return false_0 as boolean;
    } else {
        th = (*in_0).d.thing;
        if th == shootthing {
            return true_0 as boolean;
        }
        if (*th).flags & MF_SHOOTABLE as ::core::ffi::c_int == 0 {
            return true_0 as boolean;
        }
        dist = FixedMul(attackrange, (*in_0).frac);
        thingtopslope = FixedDiv((*th).z + (*th).height - shootz, dist);
        if thingtopslope < aimslope {
            return true_0 as boolean;
        }
        thingbottomslope = FixedDiv((*th).z - shootz, dist);
        if thingbottomslope > aimslope {
            return true_0 as boolean;
        }
        frac = (*in_0).frac - FixedDiv(10 as fixed_t * FRACUNIT, attackrange);
        x = trace.x + FixedMul(trace.dx, frac);
        y = trace.y + FixedMul(trace.dy, frac);
        z = shootz + FixedMul(aimslope, FixedMul(frac, attackrange));
        if (*(*in_0).d.thing).flags & MF_NOBLOOD as ::core::ffi::c_int != 0 {
            P_SpawnPuff(x, y, z);
        } else {
            P_SpawnBlood(x, y, z, la_damage);
        }
        if la_damage != 0 {
            P_DamageMobj(th, shootthing, shootthing, la_damage);
        }
        return false_0 as boolean;
    };
}
#[no_mangle]
pub unsafe extern "C" fn P_AimLineAttack(
    mut t1: *mut mobj_t,
    mut angle: angle_t,
    mut distance: fixed_t,
) -> fixed_t {
    let mut x2: fixed_t = 0;
    let mut y2: fixed_t = 0;
    t1 = P_SubstNullMobj(t1);
    angle >>= ANGLETOFINESHIFT;
    shootthing = t1;
    x2 = (*t1).x + (distance >> FRACBITS) * *finecosine.offset(angle as isize);
    y2 = (*t1).y + (distance >> FRACBITS) * finesine[angle as usize];
    shootz = ((*t1).z as ::core::ffi::c_int
        + ((*t1).height as ::core::ffi::c_int >> 1 as ::core::ffi::c_int)
        + 8 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    topslope = (100 as ::core::ffi::c_int * FRACUNIT / 160 as ::core::ffi::c_int) as fixed_t;
    bottomslope = (-(100 as ::core::ffi::c_int) * FRACUNIT / 160 as ::core::ffi::c_int) as fixed_t;
    attackrange = distance;
    linetarget = ::core::ptr::null_mut::<mobj_t>();
    P_PathTraverse(
        (*t1).x,
        (*t1).y,
        x2,
        y2,
        PT_ADDLINES | PT_ADDTHINGS,
        Some(PTR_AimTraverse as unsafe extern "C" fn(*mut intercept_t) -> boolean),
    );
    if !linetarget.is_null() {
        return aimslope;
    }
    return 0 as fixed_t;
}
#[no_mangle]
pub unsafe extern "C" fn P_LineAttack(
    mut t1: *mut mobj_t,
    mut angle: angle_t,
    mut distance: fixed_t,
    mut slope: fixed_t,
    mut damage: ::core::ffi::c_int,
) {
    let mut x2: fixed_t = 0;
    let mut y2: fixed_t = 0;
    angle >>= ANGLETOFINESHIFT;
    shootthing = t1;
    la_damage = damage;
    x2 = (*t1).x + (distance >> FRACBITS) * *finecosine.offset(angle as isize);
    y2 = (*t1).y + (distance >> FRACBITS) * finesine[angle as usize];
    shootz = ((*t1).z as ::core::ffi::c_int
        + ((*t1).height as ::core::ffi::c_int >> 1 as ::core::ffi::c_int)
        + 8 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    attackrange = distance;
    aimslope = slope;
    P_PathTraverse(
        (*t1).x,
        (*t1).y,
        x2,
        y2,
        PT_ADDLINES | PT_ADDTHINGS,
        Some(PTR_ShootTraverse as unsafe extern "C" fn(*mut intercept_t) -> boolean),
    );
}
#[no_mangle]
pub static mut usething: *mut mobj_t = ::core::ptr::null::<mobj_t>() as *mut mobj_t;
#[no_mangle]
pub unsafe extern "C" fn PTR_UseTraverse(mut in_0: *mut intercept_t) -> boolean {
    let mut side: ::core::ffi::c_int = 0;
    if (*(*in_0).d.line).special == 0 {
        P_LineOpening((*in_0).d.line);
        if openrange <= 0 as ::core::ffi::c_int {
            S_StartSound(
                usething as *mut ::core::ffi::c_void,
                sfx_noway as ::core::ffi::c_int,
            );
            return false_0 as boolean;
        }
        return true_0 as boolean;
    }
    side = 0 as ::core::ffi::c_int;
    if P_PointOnLineSide((*usething).x, (*usething).y, (*in_0).d.line) == 1 as ::core::ffi::c_int {
        side = 1 as ::core::ffi::c_int;
    }
    P_UseSpecialLine(usething, (*in_0).d.line, side);
    return false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_UseLines(mut player: *mut player_t) {
    let mut angle: ::core::ffi::c_int = 0;
    let mut x1: fixed_t = 0;
    let mut y1: fixed_t = 0;
    let mut x2: fixed_t = 0;
    let mut y2: fixed_t = 0;
    usething = (*player).mo;
    angle = ((*(*player).mo).angle >> ANGLETOFINESHIFT) as ::core::ffi::c_int;
    x1 = (*(*player).mo).x;
    y1 = (*(*player).mo).y;
    x2 = x1 + (USERANGE >> FRACBITS) * *finecosine.offset(angle as isize);
    y2 = y1 + (USERANGE >> FRACBITS) * finesine[angle as usize];
    P_PathTraverse(
        x1,
        y1,
        x2,
        y2,
        PT_ADDLINES,
        Some(PTR_UseTraverse as unsafe extern "C" fn(*mut intercept_t) -> boolean),
    );
}
#[no_mangle]
pub static mut bombsource: *mut mobj_t = ::core::ptr::null::<mobj_t>() as *mut mobj_t;
#[no_mangle]
pub static mut bombspot: *mut mobj_t = ::core::ptr::null::<mobj_t>() as *mut mobj_t;
#[no_mangle]
pub static mut bombdamage: ::core::ffi::c_int = 0;
#[no_mangle]
pub unsafe extern "C" fn PIT_RadiusAttack(mut thing: *mut mobj_t) -> boolean {
    let mut dx: fixed_t = 0;
    let mut dy: fixed_t = 0;
    let mut dist: fixed_t = 0;
    if (*thing).flags & MF_SHOOTABLE as ::core::ffi::c_int == 0 {
        return true_0 as boolean;
    }
    if (*thing).type_0 as ::core::ffi::c_uint
        == MT_CYBORG as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*thing).type_0 as ::core::ffi::c_uint
            == MT_SPIDER as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return true_0 as boolean;
    }
    dx = abs((*thing).x as ::core::ffi::c_int - (*bombspot).x as ::core::ffi::c_int) as fixed_t;
    dy = abs((*thing).y as ::core::ffi::c_int - (*bombspot).y as ::core::ffi::c_int) as fixed_t;
    dist = if dx > dy { dx } else { dy };
    dist = dist - (*thing).radius >> FRACBITS;
    if dist < 0 as ::core::ffi::c_int {
        dist = 0 as ::core::ffi::c_int as fixed_t;
    }
    if dist >= bombdamage {
        return true_0 as boolean;
    }
    if P_CheckSight(thing, bombspot) != 0 {
        P_DamageMobj(
            thing,
            bombspot,
            bombsource,
            bombdamage - dist as ::core::ffi::c_int,
        );
    }
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_RadiusAttack(
    mut spot: *mut mobj_t,
    mut source: *mut mobj_t,
    mut damage: ::core::ffi::c_int,
) {
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut xl: ::core::ffi::c_int = 0;
    let mut xh: ::core::ffi::c_int = 0;
    let mut yl: ::core::ffi::c_int = 0;
    let mut yh: ::core::ffi::c_int = 0;
    let mut dist: fixed_t = 0;
    dist = (damage + 32 as ::core::ffi::c_int * FRACUNIT << FRACBITS) as fixed_t;
    yh = ((*spot).y + dist - bmaporgy >> MAPBLOCKSHIFT) as ::core::ffi::c_int;
    yl = ((*spot).y - dist - bmaporgy >> MAPBLOCKSHIFT) as ::core::ffi::c_int;
    xh = ((*spot).x + dist - bmaporgx >> MAPBLOCKSHIFT) as ::core::ffi::c_int;
    xl = ((*spot).x - dist - bmaporgx >> MAPBLOCKSHIFT) as ::core::ffi::c_int;
    bombspot = spot;
    bombsource = source;
    bombdamage = damage;
    y = yl;
    while y <= yh {
        x = xl;
        while x <= xh {
            P_BlockThingsIterator(
                x,
                y,
                Some(PIT_RadiusAttack as unsafe extern "C" fn(*mut mobj_t) -> boolean),
            );
            x += 1;
        }
        y += 1;
    }
}
#[no_mangle]
pub static mut crushchange: boolean = 0;
#[no_mangle]
pub static mut nofit: boolean = 0;
#[no_mangle]
pub unsafe extern "C" fn PIT_ChangeSector(mut thing: *mut mobj_t) -> boolean {
    let mut mo: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    if P_ThingHeightClip(thing) != 0 {
        return true_0 as boolean;
    }
    if (*thing).health <= 0 as ::core::ffi::c_int {
        P_SetMobjState(thing, S_GIBS);
        (*thing).flags &= !(MF_SOLID as ::core::ffi::c_int);
        (*thing).height = 0 as ::core::ffi::c_int as fixed_t;
        (*thing).radius = 0 as ::core::ffi::c_int as fixed_t;
        return true_0 as boolean;
    }
    if (*thing).flags & MF_DROPPED as ::core::ffi::c_int != 0 {
        P_RemoveMobj(thing);
        return true_0 as boolean;
    }
    if (*thing).flags & MF_SHOOTABLE as ::core::ffi::c_int == 0 {
        return true_0 as boolean;
    }
    nofit = true_0 as boolean;
    if crushchange != 0 && leveltime & 3 as ::core::ffi::c_int == 0 {
        P_DamageMobj(
            thing,
            ::core::ptr::null_mut::<mobj_t>(),
            ::core::ptr::null_mut::<mobj_t>(),
            10 as ::core::ffi::c_int,
        );
        mo = P_SpawnMobj(
            (*thing).x,
            (*thing).y,
            (*thing).z + (*thing).height / 2 as fixed_t,
            MT_BLOOD,
        );
        (*mo).momx = (P_Random() - P_Random() << 12 as ::core::ffi::c_int) as fixed_t;
        (*mo).momy = (P_Random() - P_Random() << 12 as ::core::ffi::c_int) as fixed_t;
    }
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_ChangeSector(mut sector: *mut sector_t, mut crunch: boolean) -> boolean {
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    nofit = false_0 as boolean;
    crushchange = crunch;
    x = (*sector).blockbox[BOXLEFT as ::core::ffi::c_int as usize];
    while x <= (*sector).blockbox[BOXRIGHT as ::core::ffi::c_int as usize] {
        y = (*sector).blockbox[BOXBOTTOM as ::core::ffi::c_int as usize];
        while y <= (*sector).blockbox[BOXTOP as ::core::ffi::c_int as usize] {
            P_BlockThingsIterator(
                x,
                y,
                Some(PIT_ChangeSector as unsafe extern "C" fn(*mut mobj_t) -> boolean),
            );
            y += 1;
        }
        x += 1;
    }
    return nofit;
}
unsafe extern "C" fn SpechitOverrun(mut ld: *mut line_t) {
    static mut baseaddr: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut addr: ::core::ffi::c_uint = 0;
    if baseaddr == 0 as ::core::ffi::c_uint {
        let mut p: ::core::ffi::c_int = 0;
        p = M_CheckParmWithArgs(
            b"-spechit\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            1 as ::core::ffi::c_int,
        );
        if p > 0 as ::core::ffi::c_int {
            M_StrToInt(
                *myargv.offset((p + 1 as ::core::ffi::c_int) as isize),
                &raw mut baseaddr as *mut ::core::ffi::c_int,
            );
        } else {
            baseaddr = DEFAULT_SPECHIT_MAGIC as ::core::ffi::c_uint;
        }
    }
    addr = (baseaddr as ::core::ffi::c_long
        + ld.offset_from(lines) as ::core::ffi::c_long * 0x3e as ::core::ffi::c_long)
        as ::core::ffi::c_uint;
    match numspechit {
        9 | 10 | 11 | 12 => {
            tmbbox[(numspechit - 9 as ::core::ffi::c_int) as usize] = addr as fixed_t;
        }
        13 => {
            crushchange = addr as boolean;
        }
        14 => {
            nofit = addr as boolean;
        }
        _ => {
            fprintf(
                stderr,
                b"SpechitOverrun: Warning: unable to emulatean overrun where numspechit=%i\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                numspechit,
            );
        }
    };
}
