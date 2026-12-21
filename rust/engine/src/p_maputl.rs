//! Map geometry utilities: blockmap iteration, line sides, intercepts (C: p_maputl.c).
use crate::m_fixed::{FixedDiv, FixedMul};
use crate::p_setup::PSetupState;
#[allow(unused_imports)]
use crate::prelude::*;
use crate::types::LineRef;
use crate::types::MobjRef;
use crate::types::SubsectorRef;
use crate::types::*;

use crate::game::GameState;
use crate::r_main::R_PointInSubsector;
pub fn P_AproxDistance(mut dx: fixed_t, mut dy: fixed_t) -> fixed_t {
    dx = dx.wrapping_abs();
    dy = dy.wrapping_abs();
    if dx < dy {
        return dx + dy - (dx >> 1);
    }
    dx + dy - (dy >> 1)
}
pub fn P_PointOnLineSide(ps: &PSetupState, x: fixed_t, y: fixed_t, line: LineRef) -> i32 {
    if line.get(ps).dx == 0 {
        if x <= line.get(ps).v1.get(ps).x {
            return (line.get(ps).dy > 0) as i32;
        }
        return (line.get(ps).dy < 0) as i32;
    }
    if line.get(ps).dy == 0 {
        if y <= line.get(ps).v1.get(ps).y {
            return (line.get(ps).dx < 0) as i32;
        }
        return (line.get(ps).dx > 0) as i32;
    }
    let dx: fixed_t = x - line.get(ps).v1.get(ps).x;
    let dy: fixed_t = y - line.get(ps).v1.get(ps).y;
    let left: fixed_t = FixedMul(line.get(ps).dy >> FRACBITS, dx);
    let right: fixed_t = FixedMul(dy, line.get(ps).dx >> FRACBITS);
    if right < left {
        return 0;
    }
    1
}
pub fn P_BoxOnLineSide(ps: &PSetupState, tmbox: &[fixed_t; 4], ld: LineRef) -> i32 {
    let mut p1: i32;
    let mut p2: i32;
    match ld.get(ps).slopetype {
        ST_HORIZONTAL => {
            p1 = (tmbox[BOXTOP as usize] > ld.get(ps).v1.get(ps).y) as i32;
            p2 = (tmbox[BOXBOTTOM as usize] > ld.get(ps).v1.get(ps).y) as i32;
            if ld.get(ps).dx < 0 {
                p1 ^= 1;
                p2 ^= 1;
            }
        }
        ST_VERTICAL => {
            p1 = (tmbox[BOXRIGHT as usize] < ld.get(ps).v1.get(ps).x) as i32;
            p2 = (tmbox[BOXLEFT as usize] < ld.get(ps).v1.get(ps).x) as i32;
            if ld.get(ps).dy < 0 {
                p1 ^= 1;
                p2 ^= 1;
            }
        }
        ST_POSITIVE => {
            p1 = P_PointOnLineSide(ps, tmbox[BOXLEFT as usize], tmbox[BOXTOP as usize], ld);
            p2 = P_PointOnLineSide(ps, tmbox[BOXRIGHT as usize], tmbox[BOXBOTTOM as usize], ld);
        }
        ST_NEGATIVE => {
            p1 = P_PointOnLineSide(ps, tmbox[BOXRIGHT as usize], tmbox[BOXTOP as usize], ld);
            p2 = P_PointOnLineSide(ps, tmbox[BOXLEFT as usize], tmbox[BOXBOTTOM as usize], ld);
        }
    }
    if p1 == p2 {
        return p1;
    }
    -1
}
pub fn P_PointOnDivlineSide(x: fixed_t, y: fixed_t, line: divline_t) -> i32 {
    if line.dx == 0 {
        if x <= line.x {
            return (line.dy > 0) as i32;
        }
        return (line.dy < 0) as i32;
    }
    if line.dy == 0 {
        if y <= line.y {
            return (line.dx < 0) as i32;
        }
        return (line.dx > 0) as i32;
    }
    let dx: fixed_t = x - line.x;
    let dy: fixed_t = y - line.y;
    if (line.dy ^ line.dx ^ dx ^ dy) as u32 & 0x80000000_u32 != 0 {
        if (line.dy ^ dx) as u32 & 0x80000000_u32 != 0 {
            return 1;
        }
        return 0;
    }
    let left: fixed_t = FixedMul(line.dy >> 8, dx >> 8);
    let right: fixed_t = FixedMul(dy >> 8, line.dx >> 8);
    if right < left {
        return 0;
    }
    1
}
pub fn P_MakeDivline(ps: &PSetupState, li: LineRef) -> divline_t {
    let v1 = li.get(ps).v1.get(ps);
    divline_t {
        x: v1.x,
        y: v1.y,
        dx: li.get(ps).dx,
        dy: li.get(ps).dy,
    }
}
pub fn P_InterceptVector(v2: divline_t, v1: divline_t) -> fixed_t {
    let den: fixed_t = FixedMul(v1.dy >> 8, v2.dx) - FixedMul(v1.dx >> 8, v2.dy);
    if den == 0 {
        return 0 as fixed_t;
    }
    let num: fixed_t = FixedMul((v1.x - v2.x) >> 8, v1.dy) + FixedMul((v2.y - v1.y) >> 8, v1.dx);
    let frac: fixed_t = FixedDiv(num, den);
    frac
}
pub fn P_LineOpening(g: &mut GameState, linedef: LineRef) {
    if linedef.get(&g.p_setup).sidenum[1_usize] as i32 == -1 {
        g.p_maputl.openrange = 0 as fixed_t;
        return;
    }
    let front: SectorRef = linedef.get(&g.p_setup).frontsector;
    let back: SectorRef = linedef.get(&g.p_setup).backsector;
    if front.get(&g.p_setup).ceilingheight < back.get(&g.p_setup).ceilingheight {
        g.p_maputl.opentop = front.get(&g.p_setup).ceilingheight;
    } else {
        g.p_maputl.opentop = back.get(&g.p_setup).ceilingheight;
    }
    if front.get(&g.p_setup).floorheight > back.get(&g.p_setup).floorheight {
        g.p_maputl.openbottom = front.get(&g.p_setup).floorheight;
        g.p_maputl.lowfloor = back.get(&g.p_setup).floorheight;
    } else {
        g.p_maputl.openbottom = back.get(&g.p_setup).floorheight;
        g.p_maputl.lowfloor = front.get(&g.p_setup).floorheight;
    }
    g.p_maputl.openrange = g.p_maputl.opentop - g.p_maputl.openbottom;
}
pub fn P_UnsetThingPosition(g: &mut GameState, thing: MobjRef) {
    let blockx: i32;
    let blocky: i32;
    if g.p_tick.mobj(thing).flags & MF_NOSECTOR as i32 == 0 {
        if !!g.p_tick.alive(g.p_tick.mobj(thing).snext) {
            g.p_tick.mobj_mut(g.p_tick.mobj(thing).snext).sprev = g.p_tick.mobj(thing).sprev;
        }
        if !!g.p_tick.alive(g.p_tick.mobj(thing).sprev) {
            g.p_tick.mobj_mut(g.p_tick.mobj(thing).sprev).snext = g.p_tick.mobj(thing).snext;
        } else {
            ((g.p_tick.mobj(thing).subsector).get(&g.p_setup).sector)
                .get_mut(&mut g.p_setup)
                .thinglist = g.p_tick.mobj(thing).snext;
        }
    }
    if g.p_tick.mobj(thing).flags & MF_NOBLOCKMAP as i32 == 0 {
        if !!g.p_tick.alive(g.p_tick.mobj(thing).bnext) {
            g.p_tick.mobj_mut(g.p_tick.mobj(thing).bnext).bprev = g.p_tick.mobj(thing).bprev;
        }
        if !!g.p_tick.alive(g.p_tick.mobj(thing).bprev) {
            g.p_tick.mobj_mut(g.p_tick.mobj(thing).bprev).bnext = g.p_tick.mobj(thing).bnext;
        } else {
            blockx = (g.p_tick.mobj(thing).x - g.p_setup.bmaporgx) >> MAPBLOCKSHIFT;
            blocky = (g.p_tick.mobj(thing).y - g.p_setup.bmaporgy) >> MAPBLOCKSHIFT;
            if blockx >= 0
                && blockx < g.p_setup.bmapwidth
                && blocky >= 0
                && blocky < g.p_setup.bmapheight
            {
                g.p_setup.blocklinks[(blocky * g.p_setup.bmapwidth + blockx) as usize] =
                    g.p_tick.mobj(thing).bnext;
            }
        }
    }
}
pub fn P_SetThingPosition(g: &mut GameState, thing: MobjRef) {
    let sec: SectorRef;
    let blockx: i32;
    let blocky: i32;
    let _link: *mut *mut mobj_t = ::core::ptr::null_mut::<*mut mobj_t>();
    let ss: SubsectorRef = R_PointInSubsector(g, g.p_tick.mobj(thing).x, g.p_tick.mobj(thing).y);
    g.p_tick.mobj_mut(thing).subsector = ss;
    if g.p_tick.mobj(thing).flags & MF_NOSECTOR as i32 == 0 {
        sec = ss.get(&g.p_setup).sector;
        g.p_tick.mobj_mut(thing).sprev = MobjRef::NONE;
        g.p_tick.mobj_mut(thing).snext = sec.get(&g.p_setup).thinglist;
        if !!g.p_tick.alive(sec.get(&g.p_setup).thinglist) {
            g.p_tick.mobj_mut(sec.get(&g.p_setup).thinglist).sprev = thing;
        }
        sec.get_mut(&mut g.p_setup).thinglist = thing;
    }
    if g.p_tick.mobj(thing).flags & MF_NOBLOCKMAP as i32 == 0 {
        blockx = (g.p_tick.mobj(thing).x - g.p_setup.bmaporgx) >> MAPBLOCKSHIFT;
        blocky = (g.p_tick.mobj(thing).y - g.p_setup.bmaporgy) >> MAPBLOCKSHIFT;
        if blockx >= 0
            && blockx < g.p_setup.bmapwidth
            && blocky >= 0
            && blocky < g.p_setup.bmapheight
        {
            let idx = (blocky * g.p_setup.bmapwidth + blockx) as usize;
            let head = g.p_setup.blocklinks[idx];
            g.p_tick.mobj_mut(thing).bprev = MobjRef::NONE;
            g.p_tick.mobj_mut(thing).bnext = g.p_setup.blocklinks[idx];
            if !head.is_none() {
                g.p_tick.mobj_mut(head).bprev = thing;
            }
            g.p_setup.blocklinks[idx] = thing;
        } else {
            g.p_tick.mobj_mut(thing).bprev = MobjRef::NONE;
            g.p_tick.mobj_mut(thing).bnext = g.p_tick.mobj(thing).bprev;
        }
    }
}
pub fn P_BlockLinesIterator(
    g: &mut GameState,
    x: i32,
    y: i32,
    func: Option<fn(&mut GameState, LineRef) -> bool>,
) -> bool {
    let mut offset: i32;
    let mut ld: LineRef;
    if x < 0 || y < 0 || x >= g.p_setup.bmapwidth || y >= g.p_setup.bmapheight {
        return true;
    }
    offset = y * g.p_setup.bmapwidth + x;
    offset = g
        .p_setup
        .blockmaplump
        .get(4 + offset as usize)
        .copied()
        .unwrap_or(-1) as i32;
    let mut list = offset as usize;
    while g.p_setup.blockmaplump.get(list).copied().unwrap_or(-1) != -1 {
        ld = LineRef(((g.p_setup.blockmaplump[list]) as usize) as i64);
        if ld.get(&g.p_setup).validcount != g.r_main.validcount {
            ld.get_mut(&mut g.p_setup).validcount = g.r_main.validcount;
            if !func.expect("non-null function pointer")(g, ld) {
                return false;
            }
        }
        list += 1;
    }
    true
}
pub fn P_BlockThingsIterator(
    g: &mut GameState,
    x: i32,
    y: i32,
    func: Option<fn(&mut GameState, MobjRef) -> bool>,
) -> bool {
    let mut mobj: MobjRef;
    if x < 0 || y < 0 || x >= g.p_setup.bmapwidth || y >= g.p_setup.bmapheight {
        return true;
    }
    mobj = g.p_setup.blocklinks[(y * g.p_setup.bmapwidth + x) as usize];
    while !mobj.is_none() {
        if !func.expect("non-null function pointer")(g, mobj) {
            return false;
        }
        mobj = g.p_tick.mobj(mobj).bnext;
    }
    true
}
pub fn PIT_AddLineIntercepts(g: &mut GameState, ld: LineRef) -> bool {
    let s1: i32;
    let s2: i32;

    if g.p_maputl.trace.dx > FRACUNIT * 16
        || g.p_maputl.trace.dy > FRACUNIT * 16
        || g.p_maputl.trace.dx < -FRACUNIT * 16
        || g.p_maputl.trace.dy < -FRACUNIT * 16
    {
        s1 = P_PointOnDivlineSide(
            ld.get(&g.p_setup).v1.get(&g.p_setup).x,
            ld.get(&g.p_setup).v1.get(&g.p_setup).y,
            g.p_maputl.trace,
        );
        s2 = P_PointOnDivlineSide(
            ld.get(&g.p_setup).v2.get(&g.p_setup).x,
            ld.get(&g.p_setup).v2.get(&g.p_setup).y,
            g.p_maputl.trace,
        );
    } else {
        s1 = {
            let __a0 = g.p_maputl.trace.x;
            let __a1 = g.p_maputl.trace.y;
            P_PointOnLineSide(&g.p_setup, __a0, __a1, ld)
        };
        s2 = {
            let __a0 = g.p_maputl.trace.x + g.p_maputl.trace.dx;
            let __a1 = g.p_maputl.trace.y + g.p_maputl.trace.dy;
            P_PointOnLineSide(&g.p_setup, __a0, __a1, ld)
        };
    }
    if s1 == s2 {
        return true;
    }
    let dl: divline_t = P_MakeDivline(&g.p_setup, ld);
    let frac: fixed_t = P_InterceptVector(g.p_maputl.trace, dl);
    if frac < 0 {
        return true;
    }
    if g.p_maputl.earlyout && frac < FRACUNIT && ld.get(&g.p_setup).backsector.is_none() {
        return false;
    }
    let n = g.p_maputl.intercepts.len() as i32;
    let ic = intercept_t {
        frac,
        isaline: true,
        d: C2RustUnnamed_98e6d6ff {
            thing: MobjRef::NONE,
            line: ld,
        },
    };
    g.p_maputl.intercepts.push(ic);
    InterceptsOverrun(g, n, ic);
    true
}
pub fn PIT_AddThingIntercepts(g: &mut GameState, thing: MobjRef) -> bool {
    let x1: fixed_t;
    let y1: fixed_t;
    let x2: fixed_t;
    let y2: fixed_t;

    let mut dl: divline_t = divline_t {
        x: 0,
        y: 0,
        dx: 0,
        dy: 0,
    };

    let tracepositive: bool = g.p_maputl.trace.dx ^ g.p_maputl.trace.dy > 0;
    if tracepositive {
        x1 = g.p_tick.mobj(thing).x - g.p_tick.mobj(thing).radius;
        y1 = g.p_tick.mobj(thing).y + g.p_tick.mobj(thing).radius;
        x2 = g.p_tick.mobj(thing).x + g.p_tick.mobj(thing).radius;
        y2 = g.p_tick.mobj(thing).y - g.p_tick.mobj(thing).radius;
    } else {
        x1 = g.p_tick.mobj(thing).x - g.p_tick.mobj(thing).radius;
        y1 = g.p_tick.mobj(thing).y - g.p_tick.mobj(thing).radius;
        x2 = g.p_tick.mobj(thing).x + g.p_tick.mobj(thing).radius;
        y2 = g.p_tick.mobj(thing).y + g.p_tick.mobj(thing).radius;
    }
    let s1: i32 = P_PointOnDivlineSide(x1, y1, g.p_maputl.trace);
    let s2: i32 = P_PointOnDivlineSide(x2, y2, g.p_maputl.trace);
    if s1 == s2 {
        return true;
    }
    dl.x = x1;
    dl.y = y1;
    dl.dx = x2 - x1;
    dl.dy = y2 - y1;
    let frac: fixed_t = P_InterceptVector(g.p_maputl.trace, dl);
    if frac < 0 {
        return true;
    }
    let n = g.p_maputl.intercepts.len() as i32;
    let ic = intercept_t {
        frac,
        isaline: false,
        d: C2RustUnnamed_98e6d6ff {
            thing,
            line: LineRef::NONE,
        },
    };
    g.p_maputl.intercepts.push(ic);
    InterceptsOverrun(g, n, ic);
    true
}
pub fn P_TraverseIntercepts(g: &mut GameState, func: traverser_t, maxfrac: fixed_t) -> bool {
    let _count: i32 = 0;
    let mut dist: fixed_t;
    let mut in_0: usize = 0;
    let mut count = g.p_maputl.intercepts.len() as i32;
    loop {
        let fresh0 = count;
        count -= 1;
        if fresh0 == 0 {
            break;
        }
        dist = INT_MAX;
        for (k, sc) in g.p_maputl.intercepts.iter().enumerate() {
            if sc.frac < dist {
                dist = sc.frac;
                in_0 = k;
            }
        }
        if dist > maxfrac {
            return true;
        }
        let ic = g.p_maputl.intercepts[in_0];
        if !func.expect("non-null function pointer")(g, ic) {
            return false;
        }
        g.p_maputl.intercepts[in_0].frac = INT_MAX;
    }
    true
}
#[derive(Copy, Clone)]
enum Ovr {
    None,
    LowFloor,
    OpenBottom,
    OpenTop,
    OpenRange,
    BulletSlope,
    PlayerStarts,
    BmapWidth,
    BmapOrgX,
    BmapOrgY,
    BmapHeight,
}
/// Memory that follows `intercepts[]` in vanilla's data segment: (length in bytes, variable) pairs.
const INTERCEPTS_OVERRUN: [(i32, Ovr); 23] = [
    (4, Ovr::None),
    (4, Ovr::None),
    (4, Ovr::None),
    (4, Ovr::LowFloor),
    (4, Ovr::OpenBottom),
    (4, Ovr::OpenTop),
    (4, Ovr::OpenRange),
    (4, Ovr::None),
    (120, Ovr::None),
    (8, Ovr::None),
    (4, Ovr::BulletSlope),
    (4, Ovr::None),
    (4, Ovr::None),
    (4, Ovr::None),
    (40, Ovr::PlayerStarts),
    (4, Ovr::None),
    (4, Ovr::BmapWidth),
    (4, Ovr::None),
    (4, Ovr::BmapOrgX),
    (4, Ovr::BmapOrgY),
    (4, Ovr::None),
    (4, Ovr::BmapHeight),
    (0, Ovr::None),
];
fn InterceptsMemoryOverrun(g: &mut GameState, location: i32, value: i32) {
    let mut i = 0usize;
    let mut offset = 0;
    while INTERCEPTS_OVERRUN[i].0 != 0 {
        let (len, t) = INTERCEPTS_OVERRUN[i];
        if offset + len > location {
            match t {
                Ovr::None => {}
                Ovr::LowFloor => g.p_maputl.lowfloor = value,
                Ovr::OpenBottom => g.p_maputl.openbottom = value,
                Ovr::OpenTop => g.p_maputl.opentop = value,
                Ovr::OpenRange => g.p_maputl.openrange = value,
                Ovr::BulletSlope => g.p_pspr.bulletslope = value,
                Ovr::BmapWidth => g.p_setup.bmapwidth = value,
                Ovr::BmapOrgX => g.p_setup.bmaporgx = value,
                Ovr::BmapOrgY => g.p_setup.bmaporgy = value,
                Ovr::BmapHeight => g.p_setup.bmapheight = value,
                Ovr::PlayerStarts => {
                    let index = ((location - offset) / 2) as usize;
                    let set = |g: &mut GameState, k: usize, v: i16| {
                        if let Some(p) = g.p_setup.playerstarts.get_mut(k / 5) {
                            match k % 5 {
                                0 => p.x = v,
                                1 => p.y = v,
                                2 => p.angle = v,
                                3 => p.type_0 = v,
                                _ => p.options = v,
                            }
                        }
                    };
                    set(g, index, (value & 0xffff) as i16);
                    set(g, index + 1, ((value >> 16) & 0xffff) as i16);
                }
            }
            break;
        } else {
            offset += len;
            i += 1;
        }
    }
}
fn InterceptsOverrun(g: &mut GameState, num_intercepts: i32, intercept: intercept_t) {
    if num_intercepts <= MAXINTERCEPTS_ORIGINAL {
        return;
    }
    let location: i32 = (num_intercepts - MAXINTERCEPTS_ORIGINAL - 1) * 12;
    InterceptsMemoryOverrun(g, location, intercept.frac);
    InterceptsMemoryOverrun(g, location + 4, intercept.isaline as i32);
    InterceptsMemoryOverrun(
        g,
        location + 8,
        (if intercept.isaline {
            intercept.d.line.0
        } else {
            intercept.d.thing.0 as i64
        }) as i32,
    );
}
pub fn P_PathTraverse(
    g: &mut GameState,
    mut x1: fixed_t,
    mut y1: fixed_t,
    mut x2: fixed_t,
    mut y2: fixed_t,
    flags: i32,
    trav: Option<fn(&mut GameState, intercept_t) -> bool>,
) -> bool {
    let xstep: fixed_t;
    let ystep: fixed_t;
    let mut partial: fixed_t;
    let mut xintercept: fixed_t;
    let mut yintercept: fixed_t;
    let mut mapx: i32;
    let mut mapy: i32;
    let mapxstep: i32;
    let mapystep: i32;
    let mut count: i32;
    g.p_maputl.earlyout = (flags & PT_EARLYOUT) != 0;
    g.r_main.validcount += 1;
    g.p_maputl.intercepts.clear();
    if (x1 - g.p_setup.bmaporgx) & (MAPBLOCKSIZE - 1) == 0 {
        x1 += FRACUNIT;
    }
    if (y1 - g.p_setup.bmaporgy) & (MAPBLOCKSIZE - 1) == 0 {
        y1 += FRACUNIT;
    }
    g.p_maputl.trace.x = x1;
    g.p_maputl.trace.y = y1;
    g.p_maputl.trace.dx = x2 - x1;
    g.p_maputl.trace.dy = y2 - y1;
    x1 -= g.p_setup.bmaporgx;
    y1 -= g.p_setup.bmaporgy;
    let xt1: fixed_t = x1 >> MAPBLOCKSHIFT;
    let yt1: fixed_t = y1 >> MAPBLOCKSHIFT;
    x2 -= g.p_setup.bmaporgx;
    y2 -= g.p_setup.bmaporgy;
    let xt2: fixed_t = x2 >> MAPBLOCKSHIFT;
    let yt2: fixed_t = y2 >> MAPBLOCKSHIFT;
    if xt2 > xt1 {
        mapxstep = 1;
        partial = FRACUNIT - ((x1 >> MAPBTOFRAC) & (FRACUNIT - 1));
        ystep = FixedDiv(y2 - y1, (x2 - x1).wrapping_abs());
    } else if xt2 < xt1 {
        mapxstep = -1;
        partial = (x1 >> MAPBTOFRAC) & (FRACUNIT - 1);
        ystep = FixedDiv(y2 - y1, (x2 - x1).wrapping_abs());
    } else {
        mapxstep = 0;
        partial = FRACUNIT;
        ystep = 256 * FRACUNIT;
    }
    yintercept = (y1 >> MAPBTOFRAC) + FixedMul(partial, ystep);
    if yt2 > yt1 {
        mapystep = 1;
        partial = FRACUNIT - ((y1 >> MAPBTOFRAC) & (FRACUNIT - 1));
        xstep = FixedDiv(x2 - x1, (y2 - y1).wrapping_abs());
    } else if yt2 < yt1 {
        mapystep = -1;
        partial = (y1 >> MAPBTOFRAC) & (FRACUNIT - 1);
        xstep = FixedDiv(x2 - x1, (y2 - y1).wrapping_abs());
    } else {
        mapystep = 0;
        partial = FRACUNIT;
        xstep = 256 * FRACUNIT;
    }
    xintercept = (x1 >> MAPBTOFRAC) + FixedMul(partial, xstep);
    mapx = xt1;
    mapy = yt1;
    count = 0;
    while count < 64 {
        if flags & PT_ADDLINES != 0
            && !P_BlockLinesIterator(g, mapx, mapy, Some(PIT_AddLineIntercepts))
        {
            return false;
        }
        if flags & PT_ADDTHINGS != 0
            && !P_BlockThingsIterator(g, mapx, mapy, Some(PIT_AddThingIntercepts))
        {
            return false;
        }
        if mapx == xt2 && mapy == yt2 {
            break;
        }
        if yintercept >> FRACBITS == mapy {
            yintercept += ystep;
            mapx += mapxstep;
        } else if xintercept >> FRACBITS == mapx {
            xintercept += xstep;
            mapy += mapystep;
        }
        count += 1;
    }
    P_TraverseIntercepts(g, trav, FRACUNIT)
}

pub struct PMaputlState {
    pub intercepts: Vec<intercept_t>,
    pub trace: divline_t,
    pub earlyout: bool,
    pub ptflags: i32,
    pub opentop: fixed_t,
    pub openbottom: fixed_t,
    pub openrange: fixed_t,
    pub lowfloor: fixed_t,
}
impl PMaputlState {
    pub const fn new() -> Self {
        Self {
            opentop: 0,
            openbottom: 0,
            openrange: 0,
            lowfloor: 0,
            intercepts: Vec::new(),
            trace: divline_t {
                x: 0,
                y: 0,
                dx: 0,
                dy: 0,
            },
            earlyout: false,
            ptflags: 0,
        }
    }
}

impl Default for PMaputlState {
    fn default() -> Self {
        Self::new()
    }
}
