use crate::types::*;
use crate::src::i_system::{I_Error};
use crate::src::m_argv::{M_CheckParmWithArgs};
use crate::src::m_fixed::{FixedDiv, FixedMul};
use crate::src::m_misc::{M_StrToInt};
use crate::src::m_random::{P_Random};
use crate::src::p_inter::{P_DamageMobj, P_TouchSpecialThing};
use crate::src::p_maputl::{P_AproxDistance, P_BlockLinesIterator, P_BlockThingsIterator, P_BoxOnLineSide, P_LineOpening, P_PathTraverse, P_PointOnLineSide, P_SetThingPosition, P_UnsetThingPosition, lowfloor, openbottom, openrange, opentop};
use crate::src::p_mobj::{P_RemoveMobj, P_SetMobjState, P_SpawnBlood, P_SpawnMobj, P_SpawnPuff, P_SubstNullMobj};
use crate::src::p_setup::{bmaporgx, bmaporgy};
use crate::src::p_sight::{P_CheckSight};
use crate::src::p_spec::{P_CrossSpecialLine, P_ShootSpecialLine};
use crate::src::p_switch::{P_UseSpecialLine};
use crate::src::r_main::{R_PointInSubsector, R_PointToAngle2};
use crate::src::s_sound::{S_StartSound};
use crate::src::game::GAME;
extern "C" {
    static mut stderr: *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn PIT_StompThing(mut thing: *mut mobj_t) -> boolean {
    let mut blockdist: fixed_t = 0;
    if (*thing).flags & MF_SHOOTABLE as ::core::ffi::c_int == 0 {
        return true_0 as boolean;
    }
    blockdist = (*thing).radius + (*GAME.p_map.tmthing).radius;
    if abs((*thing).x as ::core::ffi::c_int - GAME.p_map.tmx as ::core::ffi::c_int) >= blockdist
        || abs((*thing).y as ::core::ffi::c_int - GAME.p_map.tmy as ::core::ffi::c_int) >= blockdist
    {
        return true_0 as boolean;
    }
    if thing == GAME.p_map.tmthing {
        return true_0 as boolean;
    }
    if (*GAME.p_map.tmthing).player.is_null() && GAME.g_game.gamemap != 30 as ::core::ffi::c_int {
        return false_0 as boolean;
    }
    P_DamageMobj(thing, GAME.p_map.tmthing, GAME.p_map.tmthing, 10000 as ::core::ffi::c_int);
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
    GAME.p_map.tmthing = thing;
    GAME.p_map.tmflags = (*thing).flags;
    GAME.p_map.tmx = x;
    GAME.p_map.tmy = y;
    GAME.p_map.tmbbox[BOXTOP as ::core::ffi::c_int as usize] = y + (*GAME.p_map.tmthing).radius;
    GAME.p_map.tmbbox[BOXBOTTOM as ::core::ffi::c_int as usize] = y - (*GAME.p_map.tmthing).radius;
    GAME.p_map.tmbbox[BOXRIGHT as ::core::ffi::c_int as usize] = x + (*GAME.p_map.tmthing).radius;
    GAME.p_map.tmbbox[BOXLEFT as ::core::ffi::c_int as usize] = x - (*GAME.p_map.tmthing).radius;
    newsubsec = R_PointInSubsector(&mut GAME, x, y);
    GAME.p_map.ceilingline = ::core::ptr::null_mut::<line_t>();
    GAME.p_map.tmdropoffz = (*(*newsubsec).sector).floorheight;
    GAME.p_map.tmfloorz = GAME.p_map.tmdropoffz;
    GAME.p_map.tmceilingz = (*(*newsubsec).sector).ceilingheight;
    GAME.r_main.validcount += 1;
    GAME.p_map.numspechit = 0 as ::core::ffi::c_int;
    xl = GAME.p_map.tmbbox[BOXLEFT as ::core::ffi::c_int as usize]
        - bmaporgx as ::core::ffi::c_int
        - 32 as ::core::ffi::c_int * FRACUNIT
        >> MAPBLOCKSHIFT;
    xh = GAME.p_map.tmbbox[BOXRIGHT as ::core::ffi::c_int as usize] - bmaporgx as ::core::ffi::c_int
        + 32 as ::core::ffi::c_int * FRACUNIT
        >> MAPBLOCKSHIFT;
    yl = GAME.p_map.tmbbox[BOXBOTTOM as ::core::ffi::c_int as usize]
        - bmaporgy as ::core::ffi::c_int
        - 32 as ::core::ffi::c_int * FRACUNIT
        >> MAPBLOCKSHIFT;
    yh = GAME.p_map.tmbbox[BOXTOP as ::core::ffi::c_int as usize] - bmaporgy as ::core::ffi::c_int
        + 32 as ::core::ffi::c_int * FRACUNIT
        >> MAPBLOCKSHIFT;
    bx = xl;
    while bx <= xh {
        by = yl;
        while by <= yh {
            if P_BlockThingsIterator(&mut GAME, 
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
    P_UnsetThingPosition(&mut GAME, thing);
    (*thing).floorz = GAME.p_map.tmfloorz;
    (*thing).ceilingz = GAME.p_map.tmceilingz;
    (*thing).x = x;
    (*thing).y = y;
    P_SetThingPosition(&mut GAME, thing);
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn PIT_CheckLine(mut ld: *mut line_t) -> boolean {
    if GAME.p_map.tmbbox[BOXRIGHT as ::core::ffi::c_int as usize]
        <= (*ld).bbox[BOXLEFT as ::core::ffi::c_int as usize]
        || GAME.p_map.tmbbox[BOXLEFT as ::core::ffi::c_int as usize]
            >= (*ld).bbox[BOXRIGHT as ::core::ffi::c_int as usize]
        || GAME.p_map.tmbbox[BOXTOP as ::core::ffi::c_int as usize]
            <= (*ld).bbox[BOXBOTTOM as ::core::ffi::c_int as usize]
        || GAME.p_map.tmbbox[BOXBOTTOM as ::core::ffi::c_int as usize]
            >= (*ld).bbox[BOXTOP as ::core::ffi::c_int as usize]
    {
        return true_0 as boolean;
    }
    if P_BoxOnLineSide(&raw mut GAME.p_map.tmbbox as *mut fixed_t, ld) != -(1 as ::core::ffi::c_int) {
        return true_0 as boolean;
    }
    if (*ld).backsector.is_null() {
        return false_0 as boolean;
    }
    if (*GAME.p_map.tmthing).flags & MF_MISSILE as ::core::ffi::c_int == 0 {
        if (*ld).flags as ::core::ffi::c_int & ML_BLOCKING != 0 {
            return false_0 as boolean;
        }
        if (*GAME.p_map.tmthing).player.is_null() && (*ld).flags as ::core::ffi::c_int & ML_BLOCKMONSTERS != 0
        {
            return false_0 as boolean;
        }
    }
    P_LineOpening(ld);
    if opentop < GAME.p_map.tmceilingz {
        GAME.p_map.tmceilingz = opentop;
        GAME.p_map.ceilingline = ld;
    }
    if openbottom > GAME.p_map.tmfloorz {
        GAME.p_map.tmfloorz = openbottom;
    }
    if lowfloor < GAME.p_map.tmdropoffz {
        GAME.p_map.tmdropoffz = lowfloor;
    }
    if (*ld).special != 0 {
        GAME.p_map.spechit[GAME.p_map.numspechit as usize] = ld;
        GAME.p_map.numspechit += 1;
        if GAME.p_map.numspechit > MAXSPECIALCROSS_ORIGINAL {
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
    blockdist = (*thing).radius + (*GAME.p_map.tmthing).radius;
    if abs((*thing).x as ::core::ffi::c_int - GAME.p_map.tmx as ::core::ffi::c_int) >= blockdist
        || abs((*thing).y as ::core::ffi::c_int - GAME.p_map.tmy as ::core::ffi::c_int) >= blockdist
    {
        return true_0 as boolean;
    }
    if thing == GAME.p_map.tmthing {
        return true_0 as boolean;
    }
    if (*GAME.p_map.tmthing).flags & MF_SKULLFLY as ::core::ffi::c_int != 0 {
        damage = (P_Random(&mut GAME) % 8 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            * (*(*GAME.p_map.tmthing).info).damage;
        P_DamageMobj(thing, GAME.p_map.tmthing, GAME.p_map.tmthing, damage);
        (*GAME.p_map.tmthing).flags &= !(MF_SKULLFLY as ::core::ffi::c_int);
        (*GAME.p_map.tmthing).momz = 0 as ::core::ffi::c_int as fixed_t;
        (*GAME.p_map.tmthing).momy = (*GAME.p_map.tmthing).momz;
        (*GAME.p_map.tmthing).momx = (*GAME.p_map.tmthing).momy;
        P_SetMobjState(GAME.p_map.tmthing, (*(*GAME.p_map.tmthing).info).spawnstate as statenum_t);
        return false_0 as boolean;
    }
    if (*GAME.p_map.tmthing).flags & MF_MISSILE as ::core::ffi::c_int != 0 {
        if (*GAME.p_map.tmthing).z > (*thing).z + (*thing).height {
            return true_0 as boolean;
        }
        if (*GAME.p_map.tmthing).z + (*GAME.p_map.tmthing).height < (*thing).z {
            return true_0 as boolean;
        }
        if !(*GAME.p_map.tmthing).target.is_null()
            && ((*(*GAME.p_map.tmthing).target).type_0 as ::core::ffi::c_uint
                == (*thing).type_0 as ::core::ffi::c_uint
                || (*(*GAME.p_map.tmthing).target).type_0 as ::core::ffi::c_uint
                    == MT_KNIGHT as ::core::ffi::c_int as ::core::ffi::c_uint
                    && (*thing).type_0 as ::core::ffi::c_uint
                        == MT_BRUISER as ::core::ffi::c_int as ::core::ffi::c_uint
                || (*(*GAME.p_map.tmthing).target).type_0 as ::core::ffi::c_uint
                    == MT_BRUISER as ::core::ffi::c_int as ::core::ffi::c_uint
                    && (*thing).type_0 as ::core::ffi::c_uint
                        == MT_KNIGHT as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            if thing == (*GAME.p_map.tmthing).target {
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
        damage = (P_Random(&mut GAME) % 8 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            * (*(*GAME.p_map.tmthing).info).damage;
        P_DamageMobj(thing, GAME.p_map.tmthing, (*GAME.p_map.tmthing).target as *mut mobj_t, damage);
        return false_0 as boolean;
    }
    if (*thing).flags & MF_SPECIAL as ::core::ffi::c_int != 0 {
        solid = ((*thing).flags & MF_SOLID as ::core::ffi::c_int) as boolean;
        if GAME.p_map.tmflags & MF_PICKUP as ::core::ffi::c_int != 0 {
            P_TouchSpecialThing(thing, GAME.p_map.tmthing);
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
    GAME.p_map.tmthing = thing;
    GAME.p_map.tmflags = (*thing).flags;
    GAME.p_map.tmx = x;
    GAME.p_map.tmy = y;
    GAME.p_map.tmbbox[BOXTOP as ::core::ffi::c_int as usize] = y + (*GAME.p_map.tmthing).radius;
    GAME.p_map.tmbbox[BOXBOTTOM as ::core::ffi::c_int as usize] = y - (*GAME.p_map.tmthing).radius;
    GAME.p_map.tmbbox[BOXRIGHT as ::core::ffi::c_int as usize] = x + (*GAME.p_map.tmthing).radius;
    GAME.p_map.tmbbox[BOXLEFT as ::core::ffi::c_int as usize] = x - (*GAME.p_map.tmthing).radius;
    newsubsec = R_PointInSubsector(&mut GAME, x, y);
    GAME.p_map.ceilingline = ::core::ptr::null_mut::<line_t>();
    GAME.p_map.tmdropoffz = (*(*newsubsec).sector).floorheight;
    GAME.p_map.tmfloorz = GAME.p_map.tmdropoffz;
    GAME.p_map.tmceilingz = (*(*newsubsec).sector).ceilingheight;
    GAME.r_main.validcount += 1;
    GAME.p_map.numspechit = 0 as ::core::ffi::c_int;
    if GAME.p_map.tmflags & MF_NOCLIP as ::core::ffi::c_int != 0 {
        return true_0 as boolean;
    }
    xl = GAME.p_map.tmbbox[BOXLEFT as ::core::ffi::c_int as usize]
        - bmaporgx as ::core::ffi::c_int
        - 32 as ::core::ffi::c_int * FRACUNIT
        >> MAPBLOCKSHIFT;
    xh = GAME.p_map.tmbbox[BOXRIGHT as ::core::ffi::c_int as usize] - bmaporgx as ::core::ffi::c_int
        + 32 as ::core::ffi::c_int * FRACUNIT
        >> MAPBLOCKSHIFT;
    yl = GAME.p_map.tmbbox[BOXBOTTOM as ::core::ffi::c_int as usize]
        - bmaporgy as ::core::ffi::c_int
        - 32 as ::core::ffi::c_int * FRACUNIT
        >> MAPBLOCKSHIFT;
    yh = GAME.p_map.tmbbox[BOXTOP as ::core::ffi::c_int as usize] - bmaporgy as ::core::ffi::c_int
        + 32 as ::core::ffi::c_int * FRACUNIT
        >> MAPBLOCKSHIFT;
    bx = xl;
    while bx <= xh {
        by = yl;
        while by <= yh {
            if P_BlockThingsIterator(&mut GAME, 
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
    xl = (GAME.p_map.tmbbox[BOXLEFT as ::core::ffi::c_int as usize] - bmaporgx >> MAPBLOCKSHIFT)
        as ::core::ffi::c_int;
    xh = (GAME.p_map.tmbbox[BOXRIGHT as ::core::ffi::c_int as usize] - bmaporgx >> MAPBLOCKSHIFT)
        as ::core::ffi::c_int;
    yl = (GAME.p_map.tmbbox[BOXBOTTOM as ::core::ffi::c_int as usize] - bmaporgy >> MAPBLOCKSHIFT)
        as ::core::ffi::c_int;
    yh = (GAME.p_map.tmbbox[BOXTOP as ::core::ffi::c_int as usize] - bmaporgy >> MAPBLOCKSHIFT)
        as ::core::ffi::c_int;
    bx = xl;
    while bx <= xh {
        by = yl;
        while by <= yh {
            if P_BlockLinesIterator(&mut GAME, 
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
    GAME.p_map.floatok = false_0 as boolean;
    if P_CheckPosition(thing, x, y) == 0 {
        return false_0 as boolean;
    }
    if (*thing).flags & MF_NOCLIP as ::core::ffi::c_int == 0 {
        if GAME.p_map.tmceilingz - GAME.p_map.tmfloorz < (*thing).height {
            return false_0 as boolean;
        }
        GAME.p_map.floatok = true_0 as boolean;
        if (*thing).flags & MF_TELEPORT as ::core::ffi::c_int == 0
            && GAME.p_map.tmceilingz - (*thing).z < (*thing).height
        {
            return false_0 as boolean;
        }
        if (*thing).flags & MF_TELEPORT as ::core::ffi::c_int == 0
            && GAME.p_map.tmfloorz - (*thing).z > 24 as ::core::ffi::c_int * FRACUNIT
        {
            return false_0 as boolean;
        }
        if (*thing).flags & (MF_DROPOFF as ::core::ffi::c_int | MF_FLOAT as ::core::ffi::c_int) == 0
            && GAME.p_map.tmfloorz - GAME.p_map.tmdropoffz > 24 as ::core::ffi::c_int * FRACUNIT
        {
            return false_0 as boolean;
        }
    }
    P_UnsetThingPosition(&mut GAME, thing);
    oldx = (*thing).x;
    oldy = (*thing).y;
    (*thing).floorz = GAME.p_map.tmfloorz;
    (*thing).ceilingz = GAME.p_map.tmceilingz;
    (*thing).x = x;
    (*thing).y = y;
    P_SetThingPosition(&mut GAME, thing);
    if (*thing).flags & (MF_TELEPORT as ::core::ffi::c_int | MF_NOCLIP as ::core::ffi::c_int) == 0 {
        loop {
            let fresh0 = GAME.p_map.numspechit;
            GAME.p_map.numspechit = GAME.p_map.numspechit - 1;
            if !(fresh0 != 0) {
                break;
            }
            ld = GAME.p_map.spechit[GAME.p_map.numspechit as usize];
            side = P_PointOnLineSide((*thing).x, (*thing).y, ld);
            oldside = P_PointOnLineSide(oldx, oldy, ld);
            if side != oldside {
                if (*ld).special != 0 {
                    P_CrossSpecialLine(GAME.alias(), 
                        ld.offset_from(GAME.p_setup.lines) as ::core::ffi::c_long as ::core::ffi::c_int,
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
    (*thing).floorz = GAME.p_map.tmfloorz;
    (*thing).ceilingz = GAME.p_map.tmceilingz;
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
        GAME.p_map.tmymove = 0 as ::core::ffi::c_int as fixed_t;
        return;
    }
    if (*ld).slopetype as ::core::ffi::c_uint
        == ST_VERTICAL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        GAME.p_map.tmxmove = 0 as ::core::ffi::c_int as fixed_t;
        return;
    }
    side = P_PointOnLineSide((*GAME.p_map.slidemo).x, (*GAME.p_map.slidemo).y, ld);
    lineangle = R_PointToAngle2(&mut GAME, 0 as fixed_t, 0 as fixed_t, (*ld).dx, (*ld).dy);
    if side == 1 as ::core::ffi::c_int {
        lineangle = (lineangle as ::core::ffi::c_uint).wrapping_add(ANG180) as angle_t as angle_t;
    }
    moveangle = R_PointToAngle2(GAME.alias(), 0 as fixed_t, 0 as fixed_t, GAME.p_map.tmxmove, GAME.p_map.tmymove);
    deltaangle = moveangle.wrapping_sub(lineangle);
    if deltaangle > ANG180 {
        deltaangle = (deltaangle as ::core::ffi::c_uint).wrapping_add(ANG180) as angle_t as angle_t;
    }
    lineangle >>= ANGLETOFINESHIFT;
    deltaangle >>= ANGLETOFINESHIFT;
    movelen = P_AproxDistance(GAME.p_map.tmxmove, GAME.p_map.tmymove);
    newlen = FixedMul(movelen, *GAME.tables.finecosine.offset(deltaangle as isize));
    GAME.p_map.tmxmove = FixedMul(newlen, *GAME.tables.finecosine.offset(lineangle as isize));
    GAME.p_map.tmymove = FixedMul(newlen, GAME.tables.finesine[lineangle as usize]);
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
        if P_PointOnLineSide((*GAME.p_map.slidemo).x, (*GAME.p_map.slidemo).y, li) != 0 {
            return true_0 as boolean;
        }
    } else {
        P_LineOpening(li);
        if !(openrange < (*GAME.p_map.slidemo).height) {
            if !(opentop - (*GAME.p_map.slidemo).z < (*GAME.p_map.slidemo).height) {
                if !(openbottom - (*GAME.p_map.slidemo).z > 24 as ::core::ffi::c_int * FRACUNIT) {
                    return true_0 as boolean;
                }
            }
        }
    }
    if (*in_0).frac < GAME.p_map.bestslidefrac {
        GAME.p_map.secondslidefrac = GAME.p_map.bestslidefrac;
        GAME.p_map.secondslideline = GAME.p_map.bestslideline;
        GAME.p_map.bestslidefrac = (*in_0).frac;
        GAME.p_map.bestslideline = li;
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
    GAME.p_map.slidemo = mo;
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
        GAME.p_map.bestslidefrac = (FRACUNIT + 1 as ::core::ffi::c_int) as fixed_t;
        P_PathTraverse(&mut GAME, 
            leadx,
            leady,
            leadx + (*mo).momx,
            leady + (*mo).momy,
            PT_ADDLINES,
            Some(PTR_SlideTraverse as unsafe extern "C" fn(*mut intercept_t) -> boolean),
        );
        P_PathTraverse(&mut GAME, 
            trailx,
            leady,
            trailx + (*mo).momx,
            leady + (*mo).momy,
            PT_ADDLINES,
            Some(PTR_SlideTraverse as unsafe extern "C" fn(*mut intercept_t) -> boolean),
        );
        P_PathTraverse(&mut GAME, 
            leadx,
            traily,
            leadx + (*mo).momx,
            traily + (*mo).momy,
            PT_ADDLINES,
            Some(PTR_SlideTraverse as unsafe extern "C" fn(*mut intercept_t) -> boolean),
        );
        if GAME.p_map.bestslidefrac == FRACUNIT + 1 as ::core::ffi::c_int {
            break;
        }
        GAME.p_map.bestslidefrac -= 0x800 as ::core::ffi::c_int;
        if GAME.p_map.bestslidefrac > 0 as ::core::ffi::c_int {
            newx = FixedMul((*mo).momx, GAME.p_map.bestslidefrac);
            newy = FixedMul((*mo).momy, GAME.p_map.bestslidefrac);
            if P_TryMove(mo, (*mo).x + newx, (*mo).y + newy) == 0 {
                break;
            }
        }
        GAME.p_map.bestslidefrac = (FRACUNIT
            - (GAME.p_map.bestslidefrac as ::core::ffi::c_int + 0x800 as ::core::ffi::c_int))
            as fixed_t;
        if GAME.p_map.bestslidefrac > FRACUNIT {
            GAME.p_map.bestslidefrac = FRACUNIT as fixed_t;
        }
        if GAME.p_map.bestslidefrac <= 0 as ::core::ffi::c_int {
            return;
        }
        GAME.p_map.tmxmove = FixedMul((*mo).momx, GAME.p_map.bestslidefrac);
        GAME.p_map.tmymove = FixedMul((*mo).momy, GAME.p_map.bestslidefrac);
        P_HitSlideLine(GAME.p_map.bestslideline);
        (*mo).momx = GAME.p_map.tmxmove;
        (*mo).momy = GAME.p_map.tmymove;
        if P_TryMove(mo, (*mo).x + GAME.p_map.tmxmove, (*mo).y + GAME.p_map.tmymove) == 0 {
            continue;
        }
        return;
    }
    if P_TryMove(mo, (*mo).x, (*mo).y + (*mo).momy) == 0 {
        P_TryMove(mo, (*mo).x + (*mo).momx, (*mo).y);
    }
}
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
        dist = FixedMul(GAME.p_map.attackrange, (*in_0).frac);
        if (*li).backsector.is_null()
            || (*(*li).frontsector).floorheight != (*(*li).backsector).floorheight
        {
            slope = FixedDiv(openbottom - GAME.p_map.shootz, dist);
            if slope > GAME.p_sight.bottomslope {
                GAME.p_sight.bottomslope = slope;
            }
        }
        if (*li).backsector.is_null()
            || (*(*li).frontsector).ceilingheight != (*(*li).backsector).ceilingheight
        {
            slope = FixedDiv(opentop - GAME.p_map.shootz, dist);
            if slope < GAME.p_sight.topslope {
                GAME.p_sight.topslope = slope;
            }
        }
        if GAME.p_sight.topslope <= GAME.p_sight.bottomslope {
            return false_0 as boolean;
        }
        return true_0 as boolean;
    }
    th = (*in_0).d.thing;
    if th == GAME.p_map.shootthing {
        return true_0 as boolean;
    }
    if (*th).flags & MF_SHOOTABLE as ::core::ffi::c_int == 0 {
        return true_0 as boolean;
    }
    dist = FixedMul(GAME.p_map.attackrange, (*in_0).frac);
    thingtopslope = FixedDiv((*th).z + (*th).height - GAME.p_map.shootz, dist);
    if thingtopslope < GAME.p_sight.bottomslope {
        return true_0 as boolean;
    }
    thingbottomslope = FixedDiv((*th).z - GAME.p_map.shootz, dist);
    if thingbottomslope > GAME.p_sight.topslope {
        return true_0 as boolean;
    }
    if thingtopslope > GAME.p_sight.topslope {
        thingtopslope = GAME.p_sight.topslope;
    }
    if thingbottomslope < GAME.p_sight.bottomslope {
        thingbottomslope = GAME.p_sight.bottomslope;
    }
    GAME.p_map.aimslope = ((thingtopslope as ::core::ffi::c_int + thingbottomslope as ::core::ffi::c_int)
        / 2 as ::core::ffi::c_int) as fixed_t;
    GAME.p_map.linetarget = th;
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
            P_ShootSpecialLine(GAME.alias(), GAME.p_map.shootthing, li);
        }
        if !((*li).flags as ::core::ffi::c_int & ML_TWOSIDED == 0) {
            P_LineOpening(li);
            dist = FixedMul(GAME.p_map.attackrange, (*in_0).frac);
            if (*li).backsector.is_null() {
                slope = FixedDiv(openbottom - GAME.p_map.shootz, dist);
                if slope > GAME.p_map.aimslope {
                    current_block = 12397509846962117245;
                } else {
                    slope = FixedDiv(opentop - GAME.p_map.shootz, dist);
                    if slope < GAME.p_map.aimslope {
                        current_block = 12397509846962117245;
                    } else {
                        current_block = 4808432441040389987;
                    }
                }
            } else {
                if (*(*li).frontsector).floorheight != (*(*li).backsector).floorheight {
                    slope = FixedDiv(openbottom - GAME.p_map.shootz, dist);
                    if slope > GAME.p_map.aimslope {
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
                            slope = FixedDiv(opentop - GAME.p_map.shootz, dist);
                            if slope < GAME.p_map.aimslope {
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
        frac = (*in_0).frac - FixedDiv(4 as fixed_t * FRACUNIT, GAME.p_map.attackrange);
        x = GAME.p_maputl.trace.x + FixedMul(GAME.p_maputl.trace.dx, frac);
        y = GAME.p_maputl.trace.y + FixedMul(GAME.p_maputl.trace.dy, frac);
        z = GAME.p_map.shootz + FixedMul(GAME.p_map.aimslope, FixedMul(frac, GAME.p_map.attackrange));
        if (*(*li).frontsector).ceilingpic as ::core::ffi::c_int == GAME.r_sky.skyflatnum {
            if z > (*(*li).frontsector).ceilingheight {
                return false_0 as boolean;
            }
            if !(*li).backsector.is_null()
                && (*(*li).backsector).ceilingpic as ::core::ffi::c_int == GAME.r_sky.skyflatnum
            {
                return false_0 as boolean;
            }
        }
        P_SpawnPuff(x, y, z);
        return false_0 as boolean;
    } else {
        th = (*in_0).d.thing;
        if th == GAME.p_map.shootthing {
            return true_0 as boolean;
        }
        if (*th).flags & MF_SHOOTABLE as ::core::ffi::c_int == 0 {
            return true_0 as boolean;
        }
        dist = FixedMul(GAME.p_map.attackrange, (*in_0).frac);
        thingtopslope = FixedDiv((*th).z + (*th).height - GAME.p_map.shootz, dist);
        if thingtopslope < GAME.p_map.aimslope {
            return true_0 as boolean;
        }
        thingbottomslope = FixedDiv((*th).z - GAME.p_map.shootz, dist);
        if thingbottomslope > GAME.p_map.aimslope {
            return true_0 as boolean;
        }
        frac = (*in_0).frac - FixedDiv(10 as fixed_t * FRACUNIT, GAME.p_map.attackrange);
        x = GAME.p_maputl.trace.x + FixedMul(GAME.p_maputl.trace.dx, frac);
        y = GAME.p_maputl.trace.y + FixedMul(GAME.p_maputl.trace.dy, frac);
        z = GAME.p_map.shootz + FixedMul(GAME.p_map.aimslope, FixedMul(frac, GAME.p_map.attackrange));
        if (*(*in_0).d.thing).flags & MF_NOBLOOD as ::core::ffi::c_int != 0 {
            P_SpawnPuff(x, y, z);
        } else {
            P_SpawnBlood(x, y, z, GAME.p_map.la_damage);
        }
        if GAME.p_map.la_damage != 0 {
            P_DamageMobj(th, GAME.p_map.shootthing, GAME.p_map.shootthing, GAME.p_map.la_damage);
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
    GAME.p_map.shootthing = t1;
    x2 = (*t1).x + (distance >> FRACBITS) * *GAME.tables.finecosine.offset(angle as isize);
    y2 = (*t1).y + (distance >> FRACBITS) * GAME.tables.finesine[angle as usize];
    GAME.p_map.shootz = ((*t1).z as ::core::ffi::c_int
        + ((*t1).height as ::core::ffi::c_int >> 1 as ::core::ffi::c_int)
        + 8 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    GAME.p_sight.topslope = (100 as ::core::ffi::c_int * FRACUNIT / 160 as ::core::ffi::c_int) as fixed_t;
    GAME.p_sight.bottomslope = (-(100 as ::core::ffi::c_int) * FRACUNIT / 160 as ::core::ffi::c_int) as fixed_t;
    GAME.p_map.attackrange = distance;
    GAME.p_map.linetarget = ::core::ptr::null_mut::<mobj_t>();
    P_PathTraverse(&mut GAME, 
        (*t1).x,
        (*t1).y,
        x2,
        y2,
        PT_ADDLINES | PT_ADDTHINGS,
        Some(PTR_AimTraverse as unsafe extern "C" fn(*mut intercept_t) -> boolean),
    );
    if !GAME.p_map.linetarget.is_null() {
        return GAME.p_map.aimslope;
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
    GAME.p_map.shootthing = t1;
    GAME.p_map.la_damage = damage;
    x2 = (*t1).x + (distance >> FRACBITS) * *GAME.tables.finecosine.offset(angle as isize);
    y2 = (*t1).y + (distance >> FRACBITS) * GAME.tables.finesine[angle as usize];
    GAME.p_map.shootz = ((*t1).z as ::core::ffi::c_int
        + ((*t1).height as ::core::ffi::c_int >> 1 as ::core::ffi::c_int)
        + 8 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    GAME.p_map.attackrange = distance;
    GAME.p_map.aimslope = slope;
    P_PathTraverse(&mut GAME, 
        (*t1).x,
        (*t1).y,
        x2,
        y2,
        PT_ADDLINES | PT_ADDTHINGS,
        Some(PTR_ShootTraverse as unsafe extern "C" fn(*mut intercept_t) -> boolean),
    );
}
#[no_mangle]
pub unsafe extern "C" fn PTR_UseTraverse(mut in_0: *mut intercept_t) -> boolean {
    let mut side: ::core::ffi::c_int = 0;
    if (*(*in_0).d.line).special == 0 {
        P_LineOpening((*in_0).d.line);
        if openrange <= 0 as ::core::ffi::c_int {
            S_StartSound(GAME.alias(), 
                GAME.p_map.usething as *mut ::core::ffi::c_void,
                sfx_noway as ::core::ffi::c_int,
            );
            return false_0 as boolean;
        }
        return true_0 as boolean;
    }
    side = 0 as ::core::ffi::c_int;
    if P_PointOnLineSide((*GAME.p_map.usething).x, (*GAME.p_map.usething).y, (*in_0).d.line) == 1 as ::core::ffi::c_int {
        side = 1 as ::core::ffi::c_int;
    }
    P_UseSpecialLine(GAME.alias(), GAME.p_map.usething, (*in_0).d.line, side);
    return false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_UseLines(mut player: *mut player_t) {
    let mut angle: ::core::ffi::c_int = 0;
    let mut x1: fixed_t = 0;
    let mut y1: fixed_t = 0;
    let mut x2: fixed_t = 0;
    let mut y2: fixed_t = 0;
    GAME.p_map.usething = (*player).mo;
    angle = ((*(*player).mo).angle >> ANGLETOFINESHIFT) as ::core::ffi::c_int;
    x1 = (*(*player).mo).x;
    y1 = (*(*player).mo).y;
    x2 = x1 + (USERANGE >> FRACBITS) * *GAME.tables.finecosine.offset(angle as isize);
    y2 = y1 + (USERANGE >> FRACBITS) * GAME.tables.finesine[angle as usize];
    P_PathTraverse(&mut GAME, 
        x1,
        y1,
        x2,
        y2,
        PT_ADDLINES,
        Some(PTR_UseTraverse as unsafe extern "C" fn(*mut intercept_t) -> boolean),
    );
}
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
    dx = abs((*thing).x as ::core::ffi::c_int - (*GAME.p_map.bombspot).x as ::core::ffi::c_int) as fixed_t;
    dy = abs((*thing).y as ::core::ffi::c_int - (*GAME.p_map.bombspot).y as ::core::ffi::c_int) as fixed_t;
    dist = if dx > dy { dx } else { dy };
    dist = dist - (*thing).radius >> FRACBITS;
    if dist < 0 as ::core::ffi::c_int {
        dist = 0 as ::core::ffi::c_int as fixed_t;
    }
    if dist >= GAME.p_map.bombdamage {
        return true_0 as boolean;
    }
    if P_CheckSight(GAME.alias(), thing, GAME.p_map.bombspot) != 0 {
        P_DamageMobj(
            thing,
            GAME.p_map.bombspot,
            GAME.p_map.bombsource,
            GAME.p_map.bombdamage - dist as ::core::ffi::c_int,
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
    GAME.p_map.bombspot = spot;
    GAME.p_map.bombsource = source;
    GAME.p_map.bombdamage = damage;
    y = yl;
    while y <= yh {
        x = xl;
        while x <= xh {
            P_BlockThingsIterator(&mut GAME, 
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
    GAME.p_map.nofit = true_0 as boolean;
    if GAME.p_map.crushchange != 0 && GAME.p_tick.leveltime & 3 as ::core::ffi::c_int == 0 {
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
        (*mo).momx = (P_Random(&mut GAME) - P_Random(&mut GAME) << 12 as ::core::ffi::c_int) as fixed_t;
        (*mo).momy = (P_Random(&mut GAME) - P_Random(&mut GAME) << 12 as ::core::ffi::c_int) as fixed_t;
    }
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_ChangeSector(mut sector: *mut sector_t, mut crunch: boolean) -> boolean {
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    GAME.p_map.nofit = false_0 as boolean;
    GAME.p_map.crushchange = crunch;
    x = (*sector).blockbox[BOXLEFT as ::core::ffi::c_int as usize];
    while x <= (*sector).blockbox[BOXRIGHT as ::core::ffi::c_int as usize] {
        y = (*sector).blockbox[BOXBOTTOM as ::core::ffi::c_int as usize];
        while y <= (*sector).blockbox[BOXTOP as ::core::ffi::c_int as usize] {
            P_BlockThingsIterator(&mut GAME, 
                x,
                y,
                Some(PIT_ChangeSector as unsafe extern "C" fn(*mut mobj_t) -> boolean),
            );
            y += 1;
        }
        x += 1;
    }
    return GAME.p_map.nofit;
}
unsafe extern "C" fn SpechitOverrun(mut ld: *mut line_t) {
    static mut baseaddr: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut addr: ::core::ffi::c_uint = 0;
    if baseaddr == 0 as ::core::ffi::c_uint {
        let mut p: ::core::ffi::c_int = 0;
        p = M_CheckParmWithArgs(&mut GAME, 
            b"-spechit\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            1 as ::core::ffi::c_int,
        );
        if p > 0 as ::core::ffi::c_int {
            M_StrToInt(
                *GAME.m_argv.myargv.offset((p + 1 as ::core::ffi::c_int) as isize),
                &raw mut baseaddr as *mut ::core::ffi::c_int,
            );
        } else {
            baseaddr = DEFAULT_SPECHIT_MAGIC as ::core::ffi::c_uint;
        }
    }
    addr = (baseaddr as ::core::ffi::c_long
        + ld.offset_from(GAME.p_setup.lines) as ::core::ffi::c_long * 0x3e as ::core::ffi::c_long)
        as ::core::ffi::c_uint;
    match GAME.p_map.numspechit {
        9 | 10 | 11 | 12 => {
            GAME.p_map.tmbbox[(GAME.p_map.numspechit - 9 as ::core::ffi::c_int) as usize] = addr as fixed_t;
        }
        13 => {
            GAME.p_map.crushchange = addr as boolean;
        }
        14 => {
            GAME.p_map.nofit = addr as boolean;
        }
        _ => {
            fprintf(
                stderr,
                b"SpechitOverrun: Warning: unable to emulatean overrun where numspechit=%i\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                GAME.p_map.numspechit,
            );
        }
    };
}

pub struct PMapState {
    pub tmbbox: [fixed_t; 4],
    pub tmthing: *mut mobj_t,
    pub tmflags: ::core::ffi::c_int,
    pub tmx: fixed_t,
    pub tmy: fixed_t,
    pub floatok: boolean,
    pub tmfloorz: fixed_t,
    pub tmceilingz: fixed_t,
    pub tmdropoffz: fixed_t,
    pub ceilingline: *mut line_t,
    pub spechit: [*mut line_t; 20],
    pub numspechit: ::core::ffi::c_int,
    pub bestslidefrac: fixed_t,
    pub secondslidefrac: fixed_t,
    pub bestslideline: *mut line_t,
    pub secondslideline: *mut line_t,
    pub slidemo: *mut mobj_t,
    pub tmxmove: fixed_t,
    pub tmymove: fixed_t,
    pub linetarget: *mut mobj_t,
    pub shootthing: *mut mobj_t,
    pub shootz: fixed_t,
    pub la_damage: ::core::ffi::c_int,
    pub attackrange: fixed_t,
    pub aimslope: fixed_t,
    pub usething: *mut mobj_t,
    pub bombsource: *mut mobj_t,
    pub bombspot: *mut mobj_t,
    pub bombdamage: ::core::ffi::c_int,
    pub crushchange: boolean,
    pub nofit: boolean,
}
impl PMapState {
    pub const fn new() -> Self {
        Self {
            tmbbox: [0; 4],
            tmthing: ::core::ptr::null::<mobj_t>() as *mut mobj_t,
            tmflags: 0,
            tmx: 0,
            tmy: 0,
            floatok: 0,
            tmfloorz: 0,
            tmceilingz: 0,
            tmdropoffz: 0,
            ceilingline: ::core::ptr::null::<line_t>() as *mut line_t,
            spechit: [::core::ptr::null::<line_t>() as *mut line_t; 20],
            numspechit: 0,
            bestslidefrac: 0,
            secondslidefrac: 0,
            bestslideline: ::core::ptr::null::<line_t>() as *mut line_t,
            secondslideline: ::core::ptr::null::<line_t>() as *mut line_t,
            slidemo: ::core::ptr::null::<mobj_t>() as *mut mobj_t,
            tmxmove: 0,
            tmymove: 0,
            linetarget: ::core::ptr::null::<mobj_t>() as *mut mobj_t,
            shootthing: ::core::ptr::null::<mobj_t>() as *mut mobj_t,
            shootz: 0,
            la_damage: 0,
            attackrange: 0,
            aimslope: 0,
            usething: ::core::ptr::null::<mobj_t>() as *mut mobj_t,
            bombsource: ::core::ptr::null::<mobj_t>() as *mut mobj_t,
            bombspot: ::core::ptr::null::<mobj_t>() as *mut mobj_t,
            bombdamage: 0,
            crushchange: 0,
            nofit: 0,
        }
    }
}
