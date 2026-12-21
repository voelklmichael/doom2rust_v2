#![forbid(unsafe_code)]
use crate::types::SubsectorRef;
use crate::types::LineRef;
use crate::src::p_setup::PSetupState;
use crate::types::MobjRef;
use crate::types::*;
use crate::src::m_fixed::{FixedDiv, FixedMul};


use crate::src::r_main::{R_PointInSubsector};
use crate::src::game::{GameState};
pub fn P_AproxDistance(mut dx: fixed_t, mut dy: fixed_t) -> fixed_t {
    dx = dx.wrapping_abs() as fixed_t;
    dy = dy.wrapping_abs() as fixed_t;
    if dx < dy {
        return dx + dy - (dx >> 1);
    }
    return dx + dy - (dy >> 1);
}
pub fn P_PointOnLineSide(ps: &PSetupState,
    x: fixed_t,
    y: fixed_t,
    line: LineRef,
) -> i32 {
    let mut dx: fixed_t = 0;
    let mut dy: fixed_t = 0;
    let mut left: fixed_t = 0;
    let mut right: fixed_t = 0;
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
    dx = x - line.get(ps).v1.get(ps).x;
    dy = y - line.get(ps).v1.get(ps).y;
    left = FixedMul(line.get(ps).dy >> FRACBITS, dx);
    right = FixedMul(dy, line.get(ps).dx >> FRACBITS);
    if right < left {
        return 0;
    }
    return 1;
}
pub fn P_BoxOnLineSide(ps: &PSetupState,
    tmbox: &[fixed_t; 4],
    ld: LineRef,
) -> i32 {
    let mut p1: i32 = 0;
    let mut p2: i32 = 0;
    match ld.get(ps).slopetype {
        0 => {
            p1 = (tmbox[BOXTOP as usize] > ld.get(ps).v1.get(ps).y)
                as i32;
            p2 = (tmbox[BOXBOTTOM as usize] > ld.get(ps).v1.get(ps).y)
                as i32;
            if ld.get(ps).dx < 0 {
                p1 ^= 1;
                p2 ^= 1;
            }
        }
        1 => {
            p1 = (tmbox[BOXRIGHT as usize] < ld.get(ps).v1.get(ps).x)
                as i32;
            p2 = (tmbox[BOXLEFT as usize] < ld.get(ps).v1.get(ps).x)
                as i32;
            if ld.get(ps).dy < 0 {
                p1 ^= 1;
                p2 ^= 1;
            }
        }
        2 => {
            p1 = P_PointOnLineSide(&(*ps), tmbox[BOXLEFT as usize], tmbox[BOXTOP as usize], ld);
            p2 = P_PointOnLineSide(&(*ps), tmbox[BOXRIGHT as usize], tmbox[BOXBOTTOM as usize], ld);
        }
        3 => {
            p1 = P_PointOnLineSide(&(*ps), tmbox[BOXRIGHT as usize], tmbox[BOXTOP as usize], ld);
            p2 = P_PointOnLineSide(&(*ps), tmbox[BOXLEFT as usize], tmbox[BOXBOTTOM as usize], ld);
        }
        _ => {}
    }
    if p1 == p2 {
        return p1;
    }
    return -1;
}
pub fn P_PointOnDivlineSide(
    x: fixed_t,
    y: fixed_t,
    line: divline_t,
) -> i32 {
    let mut dx: fixed_t = 0;
    let mut dy: fixed_t = 0;
    let mut left: fixed_t = 0;
    let mut right: fixed_t = 0;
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
    dx = x - line.x;
    dy = y - line.y;
    if (line.dy ^ line.dx ^ dx ^ dy) as u32
        & 0x80000000_u32
        != 0
    {
        if (line.dy ^ dx) as u32 & 0x80000000_u32 != 0 {
            return 1;
        }
        return 0;
    }
    left = FixedMul(
        line.dy >> 8,
        dx >> 8,
    );
    right = FixedMul(
        dy >> 8,
        line.dx >> 8,
    );
    if right < left {
        return 0;
    }
    return 1;
}
pub fn P_MakeDivline(ps: &PSetupState, li: LineRef) -> divline_t {
    let v1 = li.get(ps).v1.get(ps);
    divline_t { x: v1.x, y: v1.y, dx: li.get(ps).dx, dy: li.get(ps).dy }
}
pub fn P_InterceptVector(
    v2: divline_t,
    v1: divline_t,
) -> fixed_t {
    let mut frac: fixed_t = 0;
    let mut num: fixed_t = 0;
    let mut den: fixed_t = 0;
    den = FixedMul(v1.dy >> 8, v2.dx)
        - FixedMul(v1.dx >> 8, v2.dy);
    if den == 0 {
        return 0 as fixed_t;
    }
    num = FixedMul(v1.x - v2.x >> 8, v1.dy)
        + FixedMul(v2.y - v1.y >> 8, v1.dx);
    frac = FixedDiv(num, den);
    return frac;
}
pub fn P_LineOpening(g: &mut GameState, linedef: LineRef) {
    let mut front: SectorRef = SectorRef::NONE;
    let mut back: SectorRef = SectorRef::NONE;
    if linedef.get(&g.p_setup).sidenum[1 as usize] as i32
        == -1
    {
        g.p_maputl.openrange = 0 as fixed_t;
        return;
    }
    front = linedef.get(&g.p_setup).frontsector;
    back = linedef.get(&g.p_setup).backsector;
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
    let mut blockx: i32 = 0;
    let mut blocky: i32 = 0;
    if g.p_tick.mobj(thing).flags & MF_NOSECTOR as i32 == 0 {
        if !!g.p_tick.alive(g.p_tick.mobj(thing).snext) {
            g.p_tick.mobj_mut(g.p_tick.mobj(thing).snext).sprev = g.p_tick.mobj(thing).sprev;
        }
        if !!g.p_tick.alive(g.p_tick.mobj(thing).sprev) {
            g.p_tick.mobj_mut(g.p_tick.mobj(thing).sprev).snext = g.p_tick.mobj(thing).snext;
        } else {
            ((g.p_tick.mobj(thing).subsector).get(&g.p_setup).sector).get_mut(&mut g.p_setup).thinglist = g.p_tick.mobj(thing).snext;
        }
    }
    if g.p_tick.mobj(thing).flags & MF_NOBLOCKMAP as i32 == 0 {
        if !!g.p_tick.alive(g.p_tick.mobj(thing).bnext) {
            g.p_tick.mobj_mut(g.p_tick.mobj(thing).bnext).bprev = g.p_tick.mobj(thing).bprev;
        }
        if !!g.p_tick.alive(g.p_tick.mobj(thing).bprev) {
            g.p_tick.mobj_mut(g.p_tick.mobj(thing).bprev).bnext = g.p_tick.mobj(thing).bnext;
        } else {
            blockx = g.p_tick.mobj(thing).x - g.p_setup.bmaporgx >> MAPBLOCKSHIFT;
            blocky = g.p_tick.mobj(thing).y - g.p_setup.bmaporgy >> MAPBLOCKSHIFT;
            if blockx >= 0
                && blockx < g.p_setup.bmapwidth
                && blocky >= 0
                && blocky < g.p_setup.bmapheight
            {
                g.p_setup.blocklinks[(blocky * g.p_setup.bmapwidth + blockx) as usize] = g.p_tick.mobj(thing).bnext;
            }
        }
    }
}
pub fn P_SetThingPosition(g: &mut GameState, thing: MobjRef) {
    let mut ss: SubsectorRef = SubsectorRef::NONE;
    let mut sec: SectorRef = SectorRef::NONE;
    let mut blockx: i32 = 0;
    let mut blocky: i32 = 0;
    let _link: *mut *mut mobj_t = ::core::ptr::null_mut::<*mut mobj_t>();
    ss = R_PointInSubsector(g, g.p_tick.mobj(thing).x, g.p_tick.mobj(thing).y);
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
        blockx = g.p_tick.mobj(thing).x - g.p_setup.bmaporgx >> MAPBLOCKSHIFT;
        blocky = g.p_tick.mobj(thing).y - g.p_setup.bmaporgy >> MAPBLOCKSHIFT;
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
pub fn P_BlockLinesIterator(g: &mut GameState, 
    x: i32,
    y: i32,
    func: Option<fn(&mut GameState, LineRef) -> boolean>,
) -> boolean {
    let mut offset: i32 = 0;
    let mut ld: LineRef = LineRef::NONE;
    if x < 0
        || y < 0
        || x >= g.p_setup.bmapwidth
        || y >= g.p_setup.bmapheight
    {
        return true_0 as boolean;
    }
    offset = y * g.p_setup.bmapwidth + x;
    offset = g.p_setup.blockmaplump.get(4 + offset as usize).copied().unwrap_or(-1) as i32;
    let mut list = offset as usize;
    while g.p_setup.blockmaplump.get(list).copied().unwrap_or(-1) != -1 {
        ld = LineRef(((g.p_setup.blockmaplump[list]) as usize) as i64);
        if !(ld.get(&g.p_setup).validcount == g.r_main.validcount) {
            ld.get_mut(&mut g.p_setup).validcount = g.r_main.validcount;
            if func.expect("non-null function pointer")(g, ld) == 0 {
                return false_0 as boolean;
            }
        }
        list += 1;
    }
    return true_0 as boolean;
}
pub fn P_BlockThingsIterator(g: &mut GameState, 
    x: i32,
    y: i32,
    func: Option<fn(&mut GameState, MobjRef) -> boolean>,
) -> boolean {
    let mut mobj: MobjRef = MobjRef::NONE;
    if x < 0
        || y < 0
        || x >= g.p_setup.bmapwidth
        || y >= g.p_setup.bmapheight
    {
        return true_0 as boolean;
    }
    mobj = g.p_setup.blocklinks[(y * g.p_setup.bmapwidth + x) as usize];
    while !mobj.is_none() {
        if func.expect("non-null function pointer")(g, mobj) == 0 {
            return false_0 as boolean;
        }
        mobj = g.p_tick.mobj(mobj).bnext;
    }
    return true_0 as boolean;
}
pub fn PIT_AddLineIntercepts(g: &mut GameState, ld: LineRef) -> boolean {
    let mut s1: i32 = 0;
    let mut s2: i32 = 0;
    let mut frac: fixed_t = 0;
    let mut dl: divline_t = divline_t {
        x: 0,
        y: 0,
        dx: 0,
        dy: 0,
    };
    if g.p_maputl.trace.dx > FRACUNIT * 16
        || g.p_maputl.trace.dy > FRACUNIT * 16
        || g.p_maputl.trace.dx < -FRACUNIT * 16
        || g.p_maputl.trace.dy < -FRACUNIT * 16
    {
        s1 = P_PointOnDivlineSide(ld.get(&g.p_setup).v1.get(&g.p_setup).x, ld.get(&g.p_setup).v1.get(&g.p_setup).y, g.p_maputl.trace);
        s2 = P_PointOnDivlineSide(ld.get(&g.p_setup).v2.get(&g.p_setup).x, ld.get(&g.p_setup).v2.get(&g.p_setup).y, g.p_maputl.trace);
    } else {
        s1 = { let __a0 = g.p_maputl.trace.x; let __a1 = g.p_maputl.trace.y; P_PointOnLineSide(&g.p_setup, __a0, __a1, ld) };
        s2 = { let __a0 = g.p_maputl.trace.x + g.p_maputl.trace.dx; let __a1 = g.p_maputl.trace.y + g.p_maputl.trace.dy; P_PointOnLineSide(&g.p_setup, __a0, __a1, ld) };
    }
    if s1 == s2 {
        return true_0 as boolean;
    }
    dl = P_MakeDivline(&g.p_setup, ld);
    frac = P_InterceptVector(g.p_maputl.trace, dl);
    if frac < 0 {
        return true_0 as boolean;
    }
    if g.p_maputl.earlyout != 0 && frac < FRACUNIT && ld.get(&g.p_setup).backsector.is_none() {
        return false_0 as boolean;
    }
    let n = g.p_maputl.intercepts.len() as i32;
    let ic = intercept_t { frac, isaline: true_0 as boolean, d: C2RustUnnamed_98e6d6ff { thing: MobjRef::NONE, line: ld } };
    g.p_maputl.intercepts.push(ic);
    InterceptsOverrun(g, n, ic);
    return true_0 as boolean;
}
pub fn PIT_AddThingIntercepts(g: &mut GameState, thing: MobjRef) -> boolean {
    let mut x1: fixed_t = 0;
    let mut y1: fixed_t = 0;
    let mut x2: fixed_t = 0;
    let mut y2: fixed_t = 0;
    let mut s1: i32 = 0;
    let mut s2: i32 = 0;
    let mut tracepositive: boolean = 0;
    let mut dl: divline_t = divline_t {
        x: 0,
        y: 0,
        dx: 0,
        dy: 0,
    };
    let mut frac: fixed_t = 0;
    tracepositive =
        (g.p_maputl.trace.dx ^ g.p_maputl.trace.dy > 0) as i32 as boolean;
    if tracepositive != 0 {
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
    s1 = P_PointOnDivlineSide(x1, y1, g.p_maputl.trace);
    s2 = P_PointOnDivlineSide(x2, y2, g.p_maputl.trace);
    if s1 == s2 {
        return true_0 as boolean;
    }
    dl.x = x1;
    dl.y = y1;
    dl.dx = x2 - x1;
    dl.dy = y2 - y1;
    frac = P_InterceptVector(g.p_maputl.trace, dl);
    if frac < 0 {
        return true_0 as boolean;
    }
    let n = g.p_maputl.intercepts.len() as i32;
    let ic = intercept_t { frac, isaline: false_0 as boolean, d: C2RustUnnamed_98e6d6ff { thing, line: LineRef::NONE } };
    g.p_maputl.intercepts.push(ic);
    InterceptsOverrun(g, n, ic);
    return true_0 as boolean;
}
pub fn P_TraverseIntercepts(g: &mut GameState, 
    func: traverser_t,
    maxfrac: fixed_t,
) -> boolean {
    let _count: i32 = 0;
    let mut dist: fixed_t = 0;
    let mut in_0: usize = 0;
    let mut count = g.p_maputl.intercepts.len() as i32;
    loop {
        let fresh0 = count;
        count = count - 1;
        if !(fresh0 != 0) {
            break;
        }
        dist = INT_MAX as fixed_t;
        for (k, sc) in g.p_maputl.intercepts.iter().enumerate() {
            if sc.frac < dist {
                dist = sc.frac;
                in_0 = k;
            }
        }
        if dist > maxfrac {
            return true_0 as boolean;
        }
        let ic = g.p_maputl.intercepts[in_0];
        if func.expect("non-null function pointer")(g, ic) == 0 {
            return false_0 as boolean;
        }
        g.p_maputl.intercepts[in_0].frac = INT_MAX as fixed_t;
    }
    return true_0 as boolean;
}
#[derive(Copy, Clone)]
enum Ovr { None, LowFloor, OpenBottom, OpenTop, OpenRange, BulletSlope, PlayerStarts, BmapWidth, BmapOrgX, BmapOrgY, BmapHeight }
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
                            match k % 5 { 0 => p.x = v, 1 => p.y = v, 2 => p.angle = v, 3 => p.type_0 = v, _ => p.options = v }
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
fn InterceptsOverrun(g: &mut GameState,
    num_intercepts: i32,
    intercept: intercept_t,
) {
    let mut location: i32 = 0;
    if num_intercepts <= MAXINTERCEPTS_ORIGINAL {
        return;
    }
    location = (num_intercepts - MAXINTERCEPTS_ORIGINAL - 1)
        * 12;
    InterceptsMemoryOverrun(g, location, intercept.frac);
    InterceptsMemoryOverrun(g,
        location + 4,
        intercept.isaline as i32,
    );
    InterceptsMemoryOverrun(g,
        location + 8,
        (if intercept.isaline != 0 { intercept.d.line.0 } else { intercept.d.thing.0 as i64 }) as i32,
    );
}
pub fn P_PathTraverse(g: &mut GameState, 
    mut x1: fixed_t,
    mut y1: fixed_t,
    mut x2: fixed_t,
    mut y2: fixed_t,
    flags: i32,
    trav: Option<fn(&mut GameState, intercept_t) -> boolean>,
) -> boolean {
    let mut xt1: fixed_t = 0;
    let mut yt1: fixed_t = 0;
    let mut xt2: fixed_t = 0;
    let mut yt2: fixed_t = 0;
    let mut xstep: fixed_t = 0;
    let mut ystep: fixed_t = 0;
    let mut partial: fixed_t = 0;
    let mut xintercept: fixed_t = 0;
    let mut yintercept: fixed_t = 0;
    let mut mapx: i32 = 0;
    let mut mapy: i32 = 0;
    let mut mapxstep: i32 = 0;
    let mut mapystep: i32 = 0;
    let mut count: i32 = 0;
    g.p_maputl.earlyout = (flags & PT_EARLYOUT) as boolean;
    g.r_main.validcount += 1;
    g.p_maputl.intercepts.clear();
    if x1 - g.p_setup.bmaporgx
        & MAPBLOCKSIZE - 1
        == 0
    {
        x1 += FRACUNIT;
    }
    if y1 - g.p_setup.bmaporgy
        & MAPBLOCKSIZE - 1
        == 0
    {
        y1 += FRACUNIT;
    }
    g.p_maputl.trace.x = x1;
    g.p_maputl.trace.y = y1;
    g.p_maputl.trace.dx = x2 - x1;
    g.p_maputl.trace.dy = y2 - y1;
    x1 -= g.p_setup.bmaporgx;
    y1 -= g.p_setup.bmaporgy;
    xt1 = x1 >> MAPBLOCKSHIFT;
    yt1 = y1 >> MAPBLOCKSHIFT;
    x2 -= g.p_setup.bmaporgx;
    y2 -= g.p_setup.bmaporgy;
    xt2 = x2 >> MAPBLOCKSHIFT;
    yt2 = y2 >> MAPBLOCKSHIFT;
    if xt2 > xt1 {
        mapxstep = 1;
        partial = (FRACUNIT
            - (x1 >> MAPBTOFRAC & FRACUNIT - 1))
            as fixed_t;
        ystep = FixedDiv(
            y2 - y1,
            (x2 - x1).wrapping_abs() as fixed_t,
        );
    } else if xt2 < xt1 {
        mapxstep = -1;
        partial = (x1 >> MAPBTOFRAC & FRACUNIT - 1)
            as fixed_t;
        ystep = FixedDiv(
            y2 - y1,
            (x2 - x1).wrapping_abs() as fixed_t,
        );
    } else {
        mapxstep = 0;
        partial = FRACUNIT as fixed_t;
        ystep = (256 * FRACUNIT) as fixed_t;
    }
    yintercept = (y1 >> MAPBTOFRAC) + FixedMul(partial, ystep);
    if yt2 > yt1 {
        mapystep = 1;
        partial = (FRACUNIT
            - (y1 >> MAPBTOFRAC & FRACUNIT - 1))
            as fixed_t;
        xstep = FixedDiv(
            x2 - x1,
            (y2 - y1).wrapping_abs() as fixed_t,
        );
    } else if yt2 < yt1 {
        mapystep = -1;
        partial = (y1 >> MAPBTOFRAC & FRACUNIT - 1)
            as fixed_t;
        xstep = FixedDiv(
            x2 - x1,
            (y2 - y1).wrapping_abs() as fixed_t,
        );
    } else {
        mapystep = 0;
        partial = FRACUNIT as fixed_t;
        xstep = (256 * FRACUNIT) as fixed_t;
    }
    xintercept = (x1 >> MAPBTOFRAC) + FixedMul(partial, xstep);
    mapx = xt1 as i32;
    mapy = yt1 as i32;
    count = 0;
    while count < 64 {
        if flags & PT_ADDLINES != 0 {
            if P_BlockLinesIterator(g, 
                mapx,
                mapy,
                Some(PIT_AddLineIntercepts),
            ) == 0
            {
                return false_0 as boolean;
            }
        }
        if flags & PT_ADDTHINGS != 0 {
            if P_BlockThingsIterator(g, 
                mapx,
                mapy,
                Some(PIT_AddThingIntercepts),
            ) == 0
            {
                return false_0 as boolean;
            }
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
    return P_TraverseIntercepts(g, trav, FRACUNIT);
}

pub struct PMaputlState {
    pub intercepts: Vec<intercept_t>,
    pub trace: divline_t,
    pub earlyout: boolean,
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
            earlyout: 0,
            ptflags: 0,
        }
    }
}
