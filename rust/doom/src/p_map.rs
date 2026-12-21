#![forbid(unsafe_code)]
use crate::types::SubsectorRef;
use crate::types::LineRef;
use crate::types::MobjRef;
use crate::types::*;
use crate::src::i_system::{I_Error};
use crate::src::m_argv::{M_CheckParmWithArgs};
use crate::src::m_fixed::{FixedDiv, FixedMul};
use crate::src::m_misc::{M_StrToInt};
use crate::src::m_random::{P_Random};
use crate::src::p_inter::{P_DamageMobj, P_TouchSpecialThing};
use crate::src::p_maputl::{P_AproxDistance, P_BlockLinesIterator, P_BlockThingsIterator, P_BoxOnLineSide, P_LineOpening, P_PathTraverse, P_PointOnLineSide, P_SetThingPosition, P_UnsetThingPosition};
use crate::src::p_mobj::{P_RemoveMobj, P_SetMobjState, P_SpawnBlood, P_SpawnMobj, P_SpawnPuff, P_SubstNullMobj};

use crate::src::p_sight::{P_CheckSight};
use crate::src::p_spec::{P_CrossSpecialLine, P_ShootSpecialLine};
use crate::src::p_switch::{P_UseSpecialLine};
use crate::src::r_main::{R_PointInSubsector, R_PointToAngle2};
use crate::src::s_sound::{SoundOrigin, S_StartSound};
use crate::src::game::{GameState};
pub fn PIT_StompThing(g: &mut GameState, thing: MobjRef) -> boolean {
    let mut blockdist: fixed_t = 0;
    if g.p_tick.mobj(thing).flags & MF_SHOOTABLE as i32 == 0 {
        return true_0 as boolean;
    }
    blockdist = g.p_tick.mobj(thing).radius + g.p_tick.mobj(g.p_map.tmthing).radius;
    if (g.p_tick.mobj(thing).x - g.p_map.tmx).wrapping_abs() >= blockdist
        || (g.p_tick.mobj(thing).y - g.p_map.tmy).wrapping_abs() >= blockdist
    {
        return true_0 as boolean;
    }
    if thing == g.p_map.tmthing {
        return true_0 as boolean;
    }
    if g.p_tick.mobj(g.p_map.tmthing).player.is_none() && g.g_game.gamemap != 30 {
        return false_0 as boolean;
    }
    { let __a1 = g.p_map.tmthing; let __a2 = g.p_map.tmthing; P_DamageMobj(g, thing, __a1, __a2, 10000); };
    return true_0 as boolean;
}
pub fn P_TeleportMove(g: &mut GameState, 
    thing: MobjRef,
    x: fixed_t,
    y: fixed_t,
) -> boolean {
    let mut xl: i32 = 0;
    let mut xh: i32 = 0;
    let mut yl: i32 = 0;
    let mut yh: i32 = 0;
    let mut bx: i32 = 0;
    let mut by: i32 = 0;
    let mut newsubsec: SubsectorRef = SubsectorRef::NONE;
    g.p_map.tmthing = thing;
    g.p_map.tmflags = g.p_tick.mobj(thing).flags;
    g.p_map.tmx = x;
    g.p_map.tmy = y;
    g.p_map.tmbbox[BOXTOP as i32 as usize] = y + g.p_tick.mobj(g.p_map.tmthing).radius;
    g.p_map.tmbbox[BOXBOTTOM as i32 as usize] = y - g.p_tick.mobj(g.p_map.tmthing).radius;
    g.p_map.tmbbox[BOXRIGHT as i32 as usize] = x + g.p_tick.mobj(g.p_map.tmthing).radius;
    g.p_map.tmbbox[BOXLEFT as i32 as usize] = x - g.p_tick.mobj(g.p_map.tmthing).radius;
    newsubsec = R_PointInSubsector(g, x, y);
    g.p_map.ceilingline = LineRef::NONE;
    g.p_map.tmdropoffz = (newsubsec.get(&g.p_setup).sector).get(&g.p_setup).floorheight;
    g.p_map.tmfloorz = g.p_map.tmdropoffz;
    g.p_map.tmceilingz = (newsubsec.get(&g.p_setup).sector).get(&g.p_setup).ceilingheight;
    g.r_main.validcount += 1;
    g.p_map.numspechit = 0;
    xl = g.p_map.tmbbox[BOXLEFT as i32 as usize]
        - g.p_setup.bmaporgx
        - 32 * FRACUNIT
        >> MAPBLOCKSHIFT;
    xh = g.p_map.tmbbox[BOXRIGHT as i32 as usize] - g.p_setup.bmaporgx
        + 32 * FRACUNIT
        >> MAPBLOCKSHIFT;
    yl = g.p_map.tmbbox[BOXBOTTOM as i32 as usize]
        - g.p_setup.bmaporgy
        - 32 * FRACUNIT
        >> MAPBLOCKSHIFT;
    yh = g.p_map.tmbbox[BOXTOP as i32 as usize] - g.p_setup.bmaporgy
        + 32 * FRACUNIT
        >> MAPBLOCKSHIFT;
    bx = xl;
    while bx <= xh {
        by = yl;
        while by <= yh {
            if P_BlockThingsIterator(g, 
                bx,
                by,
                Some(PIT_StompThing),
            ) == 0
            {
                return false_0 as boolean;
            }
            by += 1;
        }
        bx += 1;
    }
    P_UnsetThingPosition(g, thing);
    g.p_tick.mobj_mut(thing).floorz = g.p_map.tmfloorz;
    g.p_tick.mobj_mut(thing).ceilingz = g.p_map.tmceilingz;
    g.p_tick.mobj_mut(thing).x = x;
    g.p_tick.mobj_mut(thing).y = y;
    P_SetThingPosition(g, thing);
    return true_0 as boolean;
}
pub fn PIT_CheckLine(g: &mut GameState, ld: LineRef) -> boolean {
    if g.p_map.tmbbox[BOXRIGHT as i32 as usize]
        <= ld.get(&g.p_setup).bbox[BOXLEFT as i32 as usize]
        || g.p_map.tmbbox[BOXLEFT as i32 as usize]
            >= ld.get(&g.p_setup).bbox[BOXRIGHT as i32 as usize]
        || g.p_map.tmbbox[BOXTOP as i32 as usize]
            <= ld.get(&g.p_setup).bbox[BOXBOTTOM as i32 as usize]
        || g.p_map.tmbbox[BOXBOTTOM as i32 as usize]
            >= ld.get(&g.p_setup).bbox[BOXTOP as i32 as usize]
    {
        return true_0 as boolean;
    }
    if P_BoxOnLineSide(&g.p_setup, &g.p_map.tmbbox, ld) != -1 {
        return true_0 as boolean;
    }
    if ld.get(&g.p_setup).backsector.is_none() {
        return false_0 as boolean;
    }
    if g.p_tick.mobj(g.p_map.tmthing).flags & MF_MISSILE as i32 == 0 {
        if ld.get(&g.p_setup).flags as i32 & ML_BLOCKING != 0 {
            return false_0 as boolean;
        }
        if g.p_tick.mobj(g.p_map.tmthing).player.is_none() && ld.get(&g.p_setup).flags as i32 & ML_BLOCKMONSTERS != 0
        {
            return false_0 as boolean;
        }
    }
    P_LineOpening(g, ld);
    if g.p_maputl.opentop < g.p_map.tmceilingz {
        g.p_map.tmceilingz = g.p_maputl.opentop;
        g.p_map.ceilingline = ld;
    }
    if g.p_maputl.openbottom > g.p_map.tmfloorz {
        g.p_map.tmfloorz = g.p_maputl.openbottom;
    }
    if g.p_maputl.lowfloor < g.p_map.tmdropoffz {
        g.p_map.tmdropoffz = g.p_maputl.lowfloor;
    }
    if ld.get(&g.p_setup).special != 0 {
        g.p_map.spechit[g.p_map.numspechit as usize] = ld;
        g.p_map.numspechit += 1;
        if g.p_map.numspechit > MAXSPECIALCROSS_ORIGINAL {
            SpechitOverrun(g, ld);
        }
    }
    return true_0 as boolean;
}
pub fn PIT_CheckThing(g: &mut GameState, thing: MobjRef) -> boolean {
    let mut blockdist: fixed_t = 0;
    let mut solid: boolean = 0;
    let mut damage: i32 = 0;
    if g.p_tick.mobj(thing).flags
        & (MF_SOLID as i32
            | MF_SPECIAL as i32
            | MF_SHOOTABLE as i32)
        == 0
    {
        return true_0 as boolean;
    }
    blockdist = g.p_tick.mobj(thing).radius + g.p_tick.mobj(g.p_map.tmthing).radius;
    if (g.p_tick.mobj(thing).x - g.p_map.tmx).wrapping_abs() >= blockdist
        || (g.p_tick.mobj(thing).y - g.p_map.tmy).wrapping_abs() >= blockdist
    {
        return true_0 as boolean;
    }
    if thing == g.p_map.tmthing {
        return true_0 as boolean;
    }
    if g.p_tick.mobj(g.p_map.tmthing).flags & MF_SKULLFLY as i32 != 0 {
        damage = (P_Random(g) % 8 + 1)
            * g.p_tick.mobj(g.p_map.tmthing).info.get(&g.info).damage;
        { let __a1 = g.p_map.tmthing; let __a2 = g.p_map.tmthing; P_DamageMobj(g, thing, __a1, __a2, damage); };
        g.p_tick.mobj_mut(g.p_map.tmthing).flags &= !(MF_SKULLFLY as i32);
        g.p_tick.mobj_mut(g.p_map.tmthing).momz = 0 as fixed_t;
        g.p_tick.mobj_mut(g.p_map.tmthing).momy = g.p_tick.mobj(g.p_map.tmthing).momz;
        g.p_tick.mobj_mut(g.p_map.tmthing).momx = g.p_tick.mobj(g.p_map.tmthing).momy;
        { let __a0 = g.p_map.tmthing; let __a1 = g.p_tick.mobj(g.p_map.tmthing).info.get(&g.info).spawnstate as statenum_t; P_SetMobjState(g, __a0, __a1); };
        return false_0 as boolean;
    }
    if g.p_tick.mobj(g.p_map.tmthing).flags & MF_MISSILE as i32 != 0 {
        if g.p_tick.mobj(g.p_map.tmthing).z > g.p_tick.mobj(thing).z + g.p_tick.mobj(thing).height {
            return true_0 as boolean;
        }
        if g.p_tick.mobj(g.p_map.tmthing).z + g.p_tick.mobj(g.p_map.tmthing).height < g.p_tick.mobj(thing).z {
            return true_0 as boolean;
        }
        if !!g.p_tick.alive(g.p_tick.mobj(g.p_map.tmthing).target)
            && (g.p_tick.mobj(g.p_tick.mobj(g.p_map.tmthing).target).type_0
                == g.p_tick.mobj(thing).type_0
                || g.p_tick.mobj(g.p_tick.mobj(g.p_map.tmthing).target).type_0
                    == MT_KNIGHT as i32 as u32
                    && g.p_tick.mobj(thing).type_0
                        == MT_BRUISER as i32 as u32
                || g.p_tick.mobj(g.p_tick.mobj(g.p_map.tmthing).target).type_0
                    == MT_BRUISER as i32 as u32
                    && g.p_tick.mobj(thing).type_0
                        == MT_KNIGHT as i32 as u32)
        {
            if thing == g.p_tick.mobj(g.p_map.tmthing).target {
                return true_0 as boolean;
            }
            if g.p_tick.mobj(thing).type_0
                != MT_PLAYER as i32 as u32
                && deh_species_infighting == 0
            {
                return false_0 as boolean;
            }
        }
        if g.p_tick.mobj(thing).flags & MF_SHOOTABLE as i32 == 0 {
            return (g.p_tick.mobj(thing).flags & MF_SOLID as i32 == 0) as i32
                as boolean;
        }
        damage = (P_Random(g) % 8 + 1)
            * g.p_tick.mobj(g.p_map.tmthing).info.get(&g.info).damage;
        { let __a1 = g.p_map.tmthing; let __a2 = g.p_tick.mobj(g.p_map.tmthing).target; P_DamageMobj(g, thing, __a1, __a2, damage); };
        return false_0 as boolean;
    }
    if g.p_tick.mobj(thing).flags & MF_SPECIAL as i32 != 0 {
        solid = (g.p_tick.mobj(thing).flags & MF_SOLID as i32) as boolean;
        if g.p_map.tmflags & MF_PICKUP as i32 != 0 {
            { let __a1 = g.p_map.tmthing; P_TouchSpecialThing(g, thing, __a1); };
        }
        return (solid == 0) as i32 as boolean;
    }
    return (g.p_tick.mobj(thing).flags & MF_SOLID as i32 == 0) as i32 as boolean;
}
pub fn P_CheckPosition(g: &mut GameState, 
    thing: MobjRef,
    x: fixed_t,
    y: fixed_t,
) -> boolean {
    let mut xl: i32 = 0;
    let mut xh: i32 = 0;
    let mut yl: i32 = 0;
    let mut yh: i32 = 0;
    let mut bx: i32 = 0;
    let mut by: i32 = 0;
    let mut newsubsec: SubsectorRef = SubsectorRef::NONE;
    g.p_map.tmthing = thing;
    g.p_map.tmflags = g.p_tick.mobj(thing).flags;
    g.p_map.tmx = x;
    g.p_map.tmy = y;
    g.p_map.tmbbox[BOXTOP as i32 as usize] = y + g.p_tick.mobj(g.p_map.tmthing).radius;
    g.p_map.tmbbox[BOXBOTTOM as i32 as usize] = y - g.p_tick.mobj(g.p_map.tmthing).radius;
    g.p_map.tmbbox[BOXRIGHT as i32 as usize] = x + g.p_tick.mobj(g.p_map.tmthing).radius;
    g.p_map.tmbbox[BOXLEFT as i32 as usize] = x - g.p_tick.mobj(g.p_map.tmthing).radius;
    newsubsec = R_PointInSubsector(g, x, y);
    g.p_map.ceilingline = LineRef::NONE;
    g.p_map.tmdropoffz = (newsubsec.get(&g.p_setup).sector).get(&g.p_setup).floorheight;
    g.p_map.tmfloorz = g.p_map.tmdropoffz;
    g.p_map.tmceilingz = (newsubsec.get(&g.p_setup).sector).get(&g.p_setup).ceilingheight;
    g.r_main.validcount += 1;
    g.p_map.numspechit = 0;
    if g.p_map.tmflags & MF_NOCLIP as i32 != 0 {
        return true_0 as boolean;
    }
    xl = g.p_map.tmbbox[BOXLEFT as i32 as usize]
        - g.p_setup.bmaporgx
        - 32 * FRACUNIT
        >> MAPBLOCKSHIFT;
    xh = g.p_map.tmbbox[BOXRIGHT as i32 as usize] - g.p_setup.bmaporgx
        + 32 * FRACUNIT
        >> MAPBLOCKSHIFT;
    yl = g.p_map.tmbbox[BOXBOTTOM as i32 as usize]
        - g.p_setup.bmaporgy
        - 32 * FRACUNIT
        >> MAPBLOCKSHIFT;
    yh = g.p_map.tmbbox[BOXTOP as i32 as usize] - g.p_setup.bmaporgy
        + 32 * FRACUNIT
        >> MAPBLOCKSHIFT;
    bx = xl;
    while bx <= xh {
        by = yl;
        while by <= yh {
            if P_BlockThingsIterator(g, 
                bx,
                by,
                Some(PIT_CheckThing),
            ) == 0
            {
                return false_0 as boolean;
            }
            by += 1;
        }
        bx += 1;
    }
    xl = g.p_map.tmbbox[BOXLEFT as i32 as usize] - g.p_setup.bmaporgx >> MAPBLOCKSHIFT;
    xh = g.p_map.tmbbox[BOXRIGHT as i32 as usize] - g.p_setup.bmaporgx >> MAPBLOCKSHIFT;
    yl = g.p_map.tmbbox[BOXBOTTOM as i32 as usize] - g.p_setup.bmaporgy >> MAPBLOCKSHIFT;
    yh = g.p_map.tmbbox[BOXTOP as i32 as usize] - g.p_setup.bmaporgy >> MAPBLOCKSHIFT;
    bx = xl;
    while bx <= xh {
        by = yl;
        while by <= yh {
            if P_BlockLinesIterator(g, 
                bx,
                by,
                Some(PIT_CheckLine),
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
pub fn P_TryMove(g: &mut GameState, 
    thing: MobjRef,
    x: fixed_t,
    y: fixed_t,
) -> boolean {
    let mut oldx: fixed_t = 0;
    let mut oldy: fixed_t = 0;
    let mut side: i32 = 0;
    let mut oldside: i32 = 0;
    let mut ld: LineRef = LineRef::NONE;
    g.p_map.floatok = false_0 as boolean;
    if P_CheckPosition(g, thing, x, y) == 0 {
        return false_0 as boolean;
    }
    if g.p_tick.mobj(thing).flags & MF_NOCLIP as i32 == 0 {
        if g.p_map.tmceilingz - g.p_map.tmfloorz < g.p_tick.mobj(thing).height {
            return false_0 as boolean;
        }
        g.p_map.floatok = true_0 as boolean;
        if g.p_tick.mobj(thing).flags & MF_TELEPORT as i32 == 0
            && g.p_map.tmceilingz - g.p_tick.mobj(thing).z < g.p_tick.mobj(thing).height
        {
            return false_0 as boolean;
        }
        if g.p_tick.mobj(thing).flags & MF_TELEPORT as i32 == 0
            && g.p_map.tmfloorz - g.p_tick.mobj(thing).z > 24 * FRACUNIT
        {
            return false_0 as boolean;
        }
        if g.p_tick.mobj(thing).flags & (MF_DROPOFF as i32 | MF_FLOAT as i32) == 0
            && g.p_map.tmfloorz - g.p_map.tmdropoffz > 24 * FRACUNIT
        {
            return false_0 as boolean;
        }
    }
    P_UnsetThingPosition(g, thing);
    oldx = g.p_tick.mobj(thing).x;
    oldy = g.p_tick.mobj(thing).y;
    g.p_tick.mobj_mut(thing).floorz = g.p_map.tmfloorz;
    g.p_tick.mobj_mut(thing).ceilingz = g.p_map.tmceilingz;
    g.p_tick.mobj_mut(thing).x = x;
    g.p_tick.mobj_mut(thing).y = y;
    P_SetThingPosition(g, thing);
    if g.p_tick.mobj(thing).flags & (MF_TELEPORT as i32 | MF_NOCLIP as i32) == 0 {
        loop {
            let fresh0 = g.p_map.numspechit;
            g.p_map.numspechit = g.p_map.numspechit - 1;
            if !(fresh0 != 0) {
                break;
            }
            ld = g.p_map.spechit[g.p_map.numspechit as usize];
            side = P_PointOnLineSide(&g.p_setup, g.p_tick.mobj(thing).x, g.p_tick.mobj(thing).y, ld);
            oldside = P_PointOnLineSide(&g.p_setup, oldx, oldy, ld);
            if side != oldside {
                if ld.get(&g.p_setup).special != 0 {
                    { let __a0 = ld.0 as i32; P_CrossSpecialLine(g, __a0, oldside, thing); };
                }
            }
        }
    }
    return true_0 as boolean;
}
pub fn P_ThingHeightClip(g: &mut GameState, thing: MobjRef) -> boolean {
    let mut onfloor: boolean = 0;
    onfloor = (g.p_tick.mobj(thing).z == g.p_tick.mobj(thing).floorz) as i32 as boolean;
    P_CheckPosition(g, thing, g.p_tick.mobj(thing).x, g.p_tick.mobj(thing).y);
    g.p_tick.mobj_mut(thing).floorz = g.p_map.tmfloorz;
    g.p_tick.mobj_mut(thing).ceilingz = g.p_map.tmceilingz;
    if onfloor != 0 {
        g.p_tick.mobj_mut(thing).z = g.p_tick.mobj(thing).floorz;
    } else if g.p_tick.mobj(thing).z + g.p_tick.mobj(thing).height > g.p_tick.mobj(thing).ceilingz {
        g.p_tick.mobj_mut(thing).z = g.p_tick.mobj(thing).ceilingz - g.p_tick.mobj(thing).height;
    }
    if g.p_tick.mobj(thing).ceilingz - g.p_tick.mobj(thing).floorz < g.p_tick.mobj(thing).height {
        return false_0 as boolean;
    }
    return true_0 as boolean;
}
pub fn P_HitSlideLine(g: &mut GameState, ld: LineRef) {
    let mut side: i32 = 0;
    let mut lineangle: angle_t = 0;
    let mut moveangle: angle_t = 0;
    let mut deltaangle: angle_t = 0;
    let mut movelen: fixed_t = 0;
    let mut newlen: fixed_t = 0;
    if ld.get(&g.p_setup).slopetype
        == ST_HORIZONTAL as i32 as u32
    {
        g.p_map.tmymove = 0 as fixed_t;
        return;
    }
    if ld.get(&g.p_setup).slopetype
        == ST_VERTICAL as i32 as u32
    {
        g.p_map.tmxmove = 0 as fixed_t;
        return;
    }
    side = { let __a0 = g.p_tick.mobj(g.p_map.slidemo).x; let __a1 = g.p_tick.mobj(g.p_map.slidemo).y; P_PointOnLineSide(&g.p_setup, __a0, __a1, ld) };
    lineangle = R_PointToAngle2(g, 0 as fixed_t, 0 as fixed_t, ld.get(&g.p_setup).dx, ld.get(&g.p_setup).dy);
    if side == 1 {
        lineangle = (lineangle as u32).wrapping_add(ANG180) as angle_t as angle_t;
    }
    moveangle = { let __a2 = g.p_map.tmxmove; let __a3 = g.p_map.tmymove; R_PointToAngle2(g, 0 as fixed_t, 0 as fixed_t, __a2, __a3) };
    deltaangle = moveangle.wrapping_sub(lineangle);
    if deltaangle > ANG180 {
        deltaangle = (deltaangle as u32).wrapping_add(ANG180) as angle_t as angle_t;
    }
    lineangle >>= ANGLETOFINESHIFT;
    deltaangle >>= ANGLETOFINESHIFT;
    movelen = P_AproxDistance(g.p_map.tmxmove, g.p_map.tmymove);
    newlen = FixedMul(movelen, g.tables.finesine[2048 + (deltaangle) as usize]);
    g.p_map.tmxmove = FixedMul(newlen, g.tables.finesine[2048 + (lineangle) as usize]);
    g.p_map.tmymove = FixedMul(newlen, g.tables.finesine[lineangle as usize]);
}
pub fn PTR_SlideTraverse(g: &mut GameState, in_0: intercept_t) -> boolean {
    let mut li: LineRef = LineRef::NONE;
    if in_0.isaline == 0 {
        I_Error(g, &::std::format!("PTR_SlideTraverse: not a line?"));
    }
    li = in_0.d.line;
    if li.get(&g.p_setup).flags as i32 & ML_TWOSIDED == 0 {
        if P_PointOnLineSide(&g.p_setup, g.p_tick.mobj(g.p_map.slidemo).x, g.p_tick.mobj(g.p_map.slidemo).y, li) != 0 {
            return true_0 as boolean;
        }
    } else {
        P_LineOpening(g, li);
        if !(g.p_maputl.openrange < g.p_tick.mobj(g.p_map.slidemo).height) {
            if !(g.p_maputl.opentop - g.p_tick.mobj(g.p_map.slidemo).z < g.p_tick.mobj(g.p_map.slidemo).height) {
                if !(g.p_maputl.openbottom - g.p_tick.mobj(g.p_map.slidemo).z > 24 * FRACUNIT) {
                    return true_0 as boolean;
                }
            }
        }
    }
    if in_0.frac < g.p_map.bestslidefrac {
        g.p_map.secondslidefrac = g.p_map.bestslidefrac;
        g.p_map.secondslideline = g.p_map.bestslideline;
        g.p_map.bestslidefrac = in_0.frac;
        g.p_map.bestslideline = li;
    }
    return false_0 as boolean;
}
pub fn P_SlideMove(g: &mut GameState, mo: MobjRef) {
    let mut leadx: fixed_t = 0;
    let mut leady: fixed_t = 0;
    let mut trailx: fixed_t = 0;
    let mut traily: fixed_t = 0;
    let mut newx: fixed_t = 0;
    let mut newy: fixed_t = 0;
    let mut hitcount: i32 = 0;
    g.p_map.slidemo = mo;
    hitcount = 0;
    loop {
        hitcount += 1;
        if hitcount == 3 {
            break;
        }
        if g.p_tick.mobj(mo).momx > 0 {
            leadx = g.p_tick.mobj(mo).x + g.p_tick.mobj(mo).radius;
            trailx = g.p_tick.mobj(mo).x - g.p_tick.mobj(mo).radius;
        } else {
            leadx = g.p_tick.mobj(mo).x - g.p_tick.mobj(mo).radius;
            trailx = g.p_tick.mobj(mo).x + g.p_tick.mobj(mo).radius;
        }
        if g.p_tick.mobj(mo).momy > 0 {
            leady = g.p_tick.mobj(mo).y + g.p_tick.mobj(mo).radius;
            traily = g.p_tick.mobj(mo).y - g.p_tick.mobj(mo).radius;
        } else {
            leady = g.p_tick.mobj(mo).y - g.p_tick.mobj(mo).radius;
            traily = g.p_tick.mobj(mo).y + g.p_tick.mobj(mo).radius;
        }
        g.p_map.bestslidefrac = (FRACUNIT + 1) as fixed_t;
        P_PathTraverse(g, 
            leadx,
            leady,
            leadx + g.p_tick.mobj(mo).momx,
            leady + g.p_tick.mobj(mo).momy,
            PT_ADDLINES,
            Some(PTR_SlideTraverse),
        );
        P_PathTraverse(g, 
            trailx,
            leady,
            trailx + g.p_tick.mobj(mo).momx,
            leady + g.p_tick.mobj(mo).momy,
            PT_ADDLINES,
            Some(PTR_SlideTraverse),
        );
        P_PathTraverse(g, 
            leadx,
            traily,
            leadx + g.p_tick.mobj(mo).momx,
            traily + g.p_tick.mobj(mo).momy,
            PT_ADDLINES,
            Some(PTR_SlideTraverse),
        );
        if g.p_map.bestslidefrac == FRACUNIT + 1 {
            break;
        }
        g.p_map.bestslidefrac -= 0x800_i32;
        if g.p_map.bestslidefrac > 0 {
            newx = FixedMul(g.p_tick.mobj(mo).momx, g.p_map.bestslidefrac);
            newy = FixedMul(g.p_tick.mobj(mo).momy, g.p_map.bestslidefrac);
            if P_TryMove(g, mo, g.p_tick.mobj(mo).x + newx, g.p_tick.mobj(mo).y + newy) == 0 {
                break;
            }
        }
        g.p_map.bestslidefrac = (FRACUNIT
            - (g.p_map.bestslidefrac + 0x800_i32))
            as fixed_t;
        if g.p_map.bestslidefrac > FRACUNIT {
            g.p_map.bestslidefrac = FRACUNIT as fixed_t;
        }
        if g.p_map.bestslidefrac <= 0 {
            return;
        }
        g.p_map.tmxmove = FixedMul(g.p_tick.mobj(mo).momx, g.p_map.bestslidefrac);
        g.p_map.tmymove = FixedMul(g.p_tick.mobj(mo).momy, g.p_map.bestslidefrac);
        { let __a0 = g.p_map.bestslideline; P_HitSlideLine(g, __a0); };
        g.p_tick.mobj_mut(mo).momx = g.p_map.tmxmove;
        g.p_tick.mobj_mut(mo).momy = g.p_map.tmymove;
        let (__nx, __ny) = (g.p_tick.mobj(mo).x + g.p_map.tmxmove, g.p_tick.mobj(mo).y + g.p_map.tmymove);
        if P_TryMove(g, mo, __nx, __ny) == 0 {
            continue;
        }
        return;
    }
    if P_TryMove(g, mo, g.p_tick.mobj(mo).x, g.p_tick.mobj(mo).y + g.p_tick.mobj(mo).momy) == 0 {
        P_TryMove(g, mo, g.p_tick.mobj(mo).x + g.p_tick.mobj(mo).momx, g.p_tick.mobj(mo).y);
    }
}
pub fn PTR_AimTraverse(g: &mut GameState, in_0: intercept_t) -> boolean {
    let mut li: LineRef = LineRef::NONE;
    let mut th: MobjRef = MobjRef::NONE;
    let mut slope: fixed_t = 0;
    let mut thingtopslope: fixed_t = 0;
    let mut thingbottomslope: fixed_t = 0;
    let mut dist: fixed_t = 0;
    if in_0.isaline != 0 {
        li = in_0.d.line;
        if li.get(&g.p_setup).flags as i32 & ML_TWOSIDED == 0 {
            return false_0 as boolean;
        }
        P_LineOpening(g, li);
        if g.p_maputl.openbottom >= g.p_maputl.opentop {
            return false_0 as boolean;
        }
        dist = FixedMul(g.p_map.attackrange, in_0.frac);
        if li.get(&g.p_setup).backsector.is_none()
            || (li.get(&g.p_setup).frontsector).get(&g.p_setup).floorheight != (li.get(&g.p_setup).backsector).get(&g.p_setup).floorheight
        {
            slope = FixedDiv(g.p_maputl.openbottom - g.p_map.shootz, dist);
            if slope > g.p_sight.bottomslope {
                g.p_sight.bottomslope = slope;
            }
        }
        if li.get(&g.p_setup).backsector.is_none()
            || (li.get(&g.p_setup).frontsector).get(&g.p_setup).ceilingheight != (li.get(&g.p_setup).backsector).get(&g.p_setup).ceilingheight
        {
            slope = FixedDiv(g.p_maputl.opentop - g.p_map.shootz, dist);
            if slope < g.p_sight.topslope {
                g.p_sight.topslope = slope;
            }
        }
        if g.p_sight.topslope <= g.p_sight.bottomslope {
            return false_0 as boolean;
        }
        return true_0 as boolean;
    }
    th = in_0.d.thing;
    if th == g.p_map.shootthing {
        return true_0 as boolean;
    }
    if g.p_tick.mobj(th).flags & MF_SHOOTABLE as i32 == 0 {
        return true_0 as boolean;
    }
    dist = FixedMul(g.p_map.attackrange, in_0.frac);
    thingtopslope = FixedDiv(g.p_tick.mobj(th).z + g.p_tick.mobj(th).height - g.p_map.shootz, dist);
    if thingtopslope < g.p_sight.bottomslope {
        return true_0 as boolean;
    }
    thingbottomslope = FixedDiv(g.p_tick.mobj(th).z - g.p_map.shootz, dist);
    if thingbottomslope > g.p_sight.topslope {
        return true_0 as boolean;
    }
    if thingtopslope > g.p_sight.topslope {
        thingtopslope = g.p_sight.topslope;
    }
    if thingbottomslope < g.p_sight.bottomslope {
        thingbottomslope = g.p_sight.bottomslope;
    }
    g.p_map.aimslope = ((thingtopslope as i32 + thingbottomslope as i32)
        / 2) as fixed_t;
    g.p_map.linetarget = th;
    return false_0 as boolean;
}
pub fn PTR_ShootTraverse(g: &mut GameState, in_0: intercept_t) -> boolean {
    let mut current_block: u64;
    let mut x: fixed_t = 0;
    let mut y: fixed_t = 0;
    let mut z: fixed_t = 0;
    let mut frac: fixed_t = 0;
    let mut li: LineRef = LineRef::NONE;
    let mut th: MobjRef = MobjRef::NONE;
    let mut slope: fixed_t = 0;
    let mut dist: fixed_t = 0;
    let mut thingtopslope: fixed_t = 0;
    let mut thingbottomslope: fixed_t = 0;
    if in_0.isaline != 0 {
        li = in_0.d.line;
        if li.get(&g.p_setup).special != 0 {
            P_ShootSpecialLine(g, g.p_map.shootthing, li);
        }
        if !(li.get(&g.p_setup).flags as i32 & ML_TWOSIDED == 0) {
            P_LineOpening(g, li);
            dist = FixedMul(g.p_map.attackrange, in_0.frac);
            if li.get(&g.p_setup).backsector.is_none() {
                slope = FixedDiv(g.p_maputl.openbottom - g.p_map.shootz, dist);
                if slope > g.p_map.aimslope {
                    current_block = 12397509846962117245;
                } else {
                    slope = FixedDiv(g.p_maputl.opentop - g.p_map.shootz, dist);
                    if slope < g.p_map.aimslope {
                        current_block = 12397509846962117245;
                    } else {
                        current_block = 4808432441040389987;
                    }
                }
            } else {
                if (li.get(&g.p_setup).frontsector).get(&g.p_setup).floorheight != (li.get(&g.p_setup).backsector).get(&g.p_setup).floorheight {
                    slope = FixedDiv(g.p_maputl.openbottom - g.p_map.shootz, dist);
                    if slope > g.p_map.aimslope {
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
                        if (li.get(&g.p_setup).frontsector).get(&g.p_setup).ceilingheight != (li.get(&g.p_setup).backsector).get(&g.p_setup).ceilingheight {
                            slope = FixedDiv(g.p_maputl.opentop - g.p_map.shootz, dist);
                            if slope < g.p_map.aimslope {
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
        frac = in_0.frac - FixedDiv(4 as fixed_t * FRACUNIT, g.p_map.attackrange);
        x = g.p_maputl.trace.x + FixedMul(g.p_maputl.trace.dx, frac);
        y = g.p_maputl.trace.y + FixedMul(g.p_maputl.trace.dy, frac);
        z = g.p_map.shootz + FixedMul(g.p_map.aimslope, FixedMul(frac, g.p_map.attackrange));
        if (li.get(&g.p_setup).frontsector).get(&g.p_setup).ceilingpic as i32 == g.r_sky.skyflatnum {
            if z > (li.get(&g.p_setup).frontsector).get(&g.p_setup).ceilingheight {
                return false_0 as boolean;
            }
            if !li.get(&g.p_setup).backsector.is_none()
                && (li.get(&g.p_setup).backsector).get(&g.p_setup).ceilingpic as i32 == g.r_sky.skyflatnum
            {
                return false_0 as boolean;
            }
        }
        P_SpawnPuff(g, x, y, z);
        return false_0 as boolean;
    } else {
        th = in_0.d.thing;
        if th == g.p_map.shootthing {
            return true_0 as boolean;
        }
        if g.p_tick.mobj(th).flags & MF_SHOOTABLE as i32 == 0 {
            return true_0 as boolean;
        }
        dist = FixedMul(g.p_map.attackrange, in_0.frac);
        thingtopslope = FixedDiv(g.p_tick.mobj(th).z + g.p_tick.mobj(th).height - g.p_map.shootz, dist);
        if thingtopslope < g.p_map.aimslope {
            return true_0 as boolean;
        }
        thingbottomslope = FixedDiv(g.p_tick.mobj(th).z - g.p_map.shootz, dist);
        if thingbottomslope > g.p_map.aimslope {
            return true_0 as boolean;
        }
        frac = in_0.frac - FixedDiv(10 as fixed_t * FRACUNIT, g.p_map.attackrange);
        x = g.p_maputl.trace.x + FixedMul(g.p_maputl.trace.dx, frac);
        y = g.p_maputl.trace.y + FixedMul(g.p_maputl.trace.dy, frac);
        z = g.p_map.shootz + FixedMul(g.p_map.aimslope, FixedMul(frac, g.p_map.attackrange));
        if g.p_tick.mobj(in_0.d.thing).flags & MF_NOBLOOD as i32 != 0 {
            P_SpawnPuff(g, x, y, z);
        } else {
            { let __a3 = g.p_map.la_damage; P_SpawnBlood(g, x, y, z, __a3); };
        }
        if g.p_map.la_damage != 0 {
            { let __a1 = g.p_map.shootthing; let __a2 = g.p_map.shootthing; let __a3 = g.p_map.la_damage; P_DamageMobj(g, th, __a1, __a2, __a3); };
        }
        return false_0 as boolean;
    };
}
pub fn P_AimLineAttack(g: &mut GameState, 
    mut t1: MobjRef,
    mut angle: angle_t,
    distance: fixed_t,
) -> fixed_t {
    let mut x2: fixed_t = 0;
    let mut y2: fixed_t = 0;
    t1 = P_SubstNullMobj(g, t1);
    angle >>= ANGLETOFINESHIFT;
    g.p_map.shootthing = t1;
    x2 = g.p_tick.mobj(t1).x + (distance >> FRACBITS) * g.tables.finesine[2048 + (angle) as usize];
    y2 = g.p_tick.mobj(t1).y + (distance >> FRACBITS) * g.tables.finesine[angle as usize];
    g.p_map.shootz = (g.p_tick.mobj(t1).z
        + (g.p_tick.mobj(t1).height >> 1)
        + 8 * FRACUNIT) as fixed_t;
    g.p_sight.topslope = (100 * FRACUNIT / 160) as fixed_t;
    g.p_sight.bottomslope = (-100 * FRACUNIT / 160) as fixed_t;
    g.p_map.attackrange = distance;
    g.p_map.linetarget = MobjRef::NONE;
    P_PathTraverse(g, 
        g.p_tick.mobj(t1).x,
        g.p_tick.mobj(t1).y,
        x2,
        y2,
        PT_ADDLINES | PT_ADDTHINGS,
        Some(PTR_AimTraverse),
    );
    if !!g.p_tick.alive(g.p_map.linetarget) {
        return g.p_map.aimslope;
    }
    return 0 as fixed_t;
}
pub fn P_LineAttack(g: &mut GameState, 
    t1: MobjRef,
    mut angle: angle_t,
    distance: fixed_t,
    slope: fixed_t,
    damage: i32,
) {
    let mut x2: fixed_t = 0;
    let mut y2: fixed_t = 0;
    angle >>= ANGLETOFINESHIFT;
    g.p_map.shootthing = t1;
    g.p_map.la_damage = damage;
    x2 = g.p_tick.mobj(t1).x + (distance >> FRACBITS) * g.tables.finesine[2048 + (angle) as usize];
    y2 = g.p_tick.mobj(t1).y + (distance >> FRACBITS) * g.tables.finesine[angle as usize];
    g.p_map.shootz = (g.p_tick.mobj(t1).z
        + (g.p_tick.mobj(t1).height >> 1)
        + 8 * FRACUNIT) as fixed_t;
    g.p_map.attackrange = distance;
    g.p_map.aimslope = slope;
    P_PathTraverse(g, 
        g.p_tick.mobj(t1).x,
        g.p_tick.mobj(t1).y,
        x2,
        y2,
        PT_ADDLINES | PT_ADDTHINGS,
        Some(PTR_ShootTraverse),
    );
}
pub fn PTR_UseTraverse(g: &mut GameState, in_0: intercept_t) -> boolean {
    let mut side: i32 = 0;
    if in_0.d.line.get(&g.p_setup).special == 0 {
        P_LineOpening(g, in_0.d.line);
        if g.p_maputl.openrange <= 0 {
            { let __a0 = SoundOrigin::mobj(g.p_map.usething); S_StartSound(g, __a0, sfx_noway as i32); };
            return false_0 as boolean;
        }
        return true_0 as boolean;
    }
    side = 0;
    if P_PointOnLineSide(&g.p_setup, g.p_tick.mobj(g.p_map.usething).x, g.p_tick.mobj(g.p_map.usething).y, in_0.d.line) == 1 {
        side = 1;
    }
    P_UseSpecialLine(g, g.p_map.usething, in_0.d.line, side);
    return false_0 as boolean;
}
pub fn P_UseLines(g: &mut GameState, player: PlayerRef) {
    let mut angle: i32 = 0;
    let mut x1: fixed_t = 0;
    let mut y1: fixed_t = 0;
    let mut x2: fixed_t = 0;
    let mut y2: fixed_t = 0;
    g.p_map.usething = player.get(&g.g_game).mo;
    angle = (g.p_tick.mobj(player.get(&g.g_game).mo).angle >> ANGLETOFINESHIFT) as i32;
    x1 = g.p_tick.mobj(player.get(&g.g_game).mo).x;
    y1 = g.p_tick.mobj(player.get(&g.g_game).mo).y;
    x2 = x1 + (USERANGE >> FRACBITS) * g.tables.finesine[2048 + (angle) as usize];
    y2 = y1 + (USERANGE >> FRACBITS) * g.tables.finesine[angle as usize];
    P_PathTraverse(g, 
        x1,
        y1,
        x2,
        y2,
        PT_ADDLINES,
        Some(PTR_UseTraverse),
    );
}
pub fn PIT_RadiusAttack(g: &mut GameState, thing: MobjRef) -> boolean {
    let mut dx: fixed_t = 0;
    let mut dy: fixed_t = 0;
    let mut dist: fixed_t = 0;
    if g.p_tick.mobj(thing).flags & MF_SHOOTABLE as i32 == 0 {
        return true_0 as boolean;
    }
    if g.p_tick.mobj(thing).type_0
        == MT_CYBORG as i32 as u32
        || g.p_tick.mobj(thing).type_0
            == MT_SPIDER as i32 as u32
    {
        return true_0 as boolean;
    }
    dx = (g.p_tick.mobj(thing).x - g.p_tick.mobj(g.p_map.bombspot).x).wrapping_abs() as fixed_t;
    dy = (g.p_tick.mobj(thing).y - g.p_tick.mobj(g.p_map.bombspot).y).wrapping_abs() as fixed_t;
    dist = if dx > dy { dx } else { dy };
    dist = dist - g.p_tick.mobj(thing).radius >> FRACBITS;
    if dist < 0 {
        dist = 0 as fixed_t;
    }
    if dist >= g.p_map.bombdamage {
        return true_0 as boolean;
    }
    let __bs = g.p_map.bombspot;
    if P_CheckSight(g, thing, __bs) != 0 {
        { let __a1 = g.p_map.bombspot; let __a2 = g.p_map.bombsource; let __a3 = g.p_map.bombdamage - dist as i32; P_DamageMobj(g, thing, __a1, __a2, __a3); };
    }
    return true_0 as boolean;
}
pub fn P_RadiusAttack(g: &mut GameState, 
    spot: MobjRef,
    source: MobjRef,
    damage: i32,
) {
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    let mut xl: i32 = 0;
    let mut xh: i32 = 0;
    let mut yl: i32 = 0;
    let mut yh: i32 = 0;
    let mut dist: fixed_t = 0;
    dist = (damage + 32 * FRACUNIT << FRACBITS) as fixed_t;
    yh = (g.p_tick.mobj(spot).y + dist - g.p_setup.bmaporgy >> MAPBLOCKSHIFT) as i32;
    yl = (g.p_tick.mobj(spot).y - dist - g.p_setup.bmaporgy >> MAPBLOCKSHIFT) as i32;
    xh = (g.p_tick.mobj(spot).x + dist - g.p_setup.bmaporgx >> MAPBLOCKSHIFT) as i32;
    xl = (g.p_tick.mobj(spot).x - dist - g.p_setup.bmaporgx >> MAPBLOCKSHIFT) as i32;
    g.p_map.bombspot = spot;
    g.p_map.bombsource = source;
    g.p_map.bombdamage = damage;
    y = yl;
    while y <= yh {
        x = xl;
        while x <= xh {
            P_BlockThingsIterator(g, 
                x,
                y,
                Some(PIT_RadiusAttack),
            );
            x += 1;
        }
        y += 1;
    }
}
pub fn PIT_ChangeSector(g: &mut GameState, thing: MobjRef) -> boolean {
    let mut mo: MobjRef = MobjRef::NONE;
    if P_ThingHeightClip(g, thing) != 0 {
        return true_0 as boolean;
    }
    if g.p_tick.mobj(thing).health <= 0 {
        P_SetMobjState(g, thing, S_GIBS);
        g.p_tick.mobj_mut(thing).flags &= !(MF_SOLID as i32);
        g.p_tick.mobj_mut(thing).height = 0 as fixed_t;
        g.p_tick.mobj_mut(thing).radius = 0 as fixed_t;
        return true_0 as boolean;
    }
    if g.p_tick.mobj(thing).flags & MF_DROPPED as i32 != 0 {
        P_RemoveMobj(g, thing);
        return true_0 as boolean;
    }
    if g.p_tick.mobj(thing).flags & MF_SHOOTABLE as i32 == 0 {
        return true_0 as boolean;
    }
    g.p_map.nofit = true_0 as boolean;
    if g.p_map.crushchange != 0 && g.p_tick.leveltime & 3 == 0 {
        P_DamageMobj(g, 
            thing,
            MobjRef::NONE,
            MobjRef::NONE,
            10,
        );
        mo = P_SpawnMobj(g, 
            g.p_tick.mobj(thing).x,
            g.p_tick.mobj(thing).y,
            g.p_tick.mobj(thing).z + g.p_tick.mobj(thing).height / 2 as fixed_t,
            MT_BLOOD,
        );
        g.p_tick.mobj_mut(mo).momx = (P_Random(g) - P_Random(g) << 12) as fixed_t;
        g.p_tick.mobj_mut(mo).momy = (P_Random(g) - P_Random(g) << 12) as fixed_t;
    }
    return true_0 as boolean;
}
pub fn P_ChangeSector(g: &mut GameState, sector: SectorRef, crunch: boolean) -> boolean {
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    g.p_map.nofit = false_0 as boolean;
    g.p_map.crushchange = crunch;
    x = sector.get(&g.p_setup).blockbox[BOXLEFT as i32 as usize];
    while x <= sector.get(&g.p_setup).blockbox[BOXRIGHT as i32 as usize] {
        y = sector.get(&g.p_setup).blockbox[BOXBOTTOM as i32 as usize];
        while y <= sector.get(&g.p_setup).blockbox[BOXTOP as i32 as usize] {
            P_BlockThingsIterator(g, 
                x,
                y,
                Some(PIT_ChangeSector),
            );
            y += 1;
        }
        x += 1;
    }
    return g.p_map.nofit;
}
fn SpechitOverrun(g: &mut GameState, ld: LineRef) {
    let mut addr: u32 = 0;
    if g.p_map.baseaddr == 0_u32 {
        let mut p: i32 = 0;
        p = M_CheckParmWithArgs(g, "-spechit", 1);
        if p > 0 {
            { let mut tmp = g.p_map.baseaddr as i32; M_StrToInt(&g.m_argv.args[(p + 1) as usize], &mut tmp); g.p_map.baseaddr = tmp as _; }
        } else {
            g.p_map.baseaddr = DEFAULT_SPECHIT_MAGIC as u32;
        }
    }
    addr = (g.p_map.baseaddr as i64
        + ld.0 * 0x3e_i64)
        as u32;
    match g.p_map.numspechit {
        9 | 10 | 11 | 12 => {
            g.p_map.tmbbox[(g.p_map.numspechit - 9) as usize] = addr as fixed_t;
        }
        13 => {
            g.p_map.crushchange = addr as boolean;
        }
        14 => {
            g.p_map.nofit = addr as boolean;
        }
        _ => {
            ::std::eprint!("SpechitOverrun: Warning: unable to emulatean overrun where numspechit={}\n", g.p_map.numspechit);
        }
    };
}

pub struct PMapState {
    pub baseaddr: u32,
    pub tmbbox: [fixed_t; 4],
    pub tmthing: MobjRef,
    pub tmflags: i32,
    pub tmx: fixed_t,
    pub tmy: fixed_t,
    pub floatok: boolean,
    pub tmfloorz: fixed_t,
    pub tmceilingz: fixed_t,
    pub tmdropoffz: fixed_t,
    pub ceilingline: LineRef,
    pub spechit: [LineRef; 20],
    pub numspechit: i32,
    pub bestslidefrac: fixed_t,
    pub secondslidefrac: fixed_t,
    pub bestslideline: LineRef,
    pub secondslideline: LineRef,
    pub slidemo: MobjRef,
    pub tmxmove: fixed_t,
    pub tmymove: fixed_t,
    pub linetarget: MobjRef,
    pub shootthing: MobjRef,
    pub shootz: fixed_t,
    pub la_damage: i32,
    pub attackrange: fixed_t,
    pub aimslope: fixed_t,
    pub usething: MobjRef,
    pub bombsource: MobjRef,
    pub bombspot: MobjRef,
    pub bombdamage: i32,
    pub crushchange: boolean,
    pub nofit: boolean,
}
impl PMapState {
    pub const fn new() -> Self {
        Self {
            baseaddr: 0_u32,
            tmbbox: [0; 4],
            tmthing: MobjRef::NONE,
            tmflags: 0,
            tmx: 0,
            tmy: 0,
            floatok: 0,
            tmfloorz: 0,
            tmceilingz: 0,
            tmdropoffz: 0,
            ceilingline: LineRef::NONE,
            spechit: [LineRef::NONE; 20],
            numspechit: 0,
            bestslidefrac: 0,
            secondslidefrac: 0,
            bestslideline: LineRef::NONE,
            secondslideline: LineRef::NONE,
            slidemo: MobjRef::NONE,
            tmxmove: 0,
            tmymove: 0,
            linetarget: MobjRef::NONE,
            shootthing: MobjRef::NONE,
            shootz: 0,
            la_damage: 0,
            attackrange: 0,
            aimslope: 0,
            usething: MobjRef::NONE,
            bombsource: MobjRef::NONE,
            bombspot: MobjRef::NONE,
            bombdamage: 0,
            crushchange: 0,
            nofit: 0,
        }
    }
}
