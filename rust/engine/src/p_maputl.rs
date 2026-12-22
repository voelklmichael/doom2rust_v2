//! Map geometry utilities: blockmap iteration, line sides, intercepts (C: p_maputl.c).
use crate::p_setup::PSetupState;
use crate::prelude::*;
use crate::types::LineRef;
use crate::types::MobjRef;
use crate::types::SubsectorRef;
use crate::types::*;

use crate::game::GameState;
use crate::r_main::R_PointInSubsector;
pub fn P_AproxDistance(mut dx: Fixed, mut dy: Fixed) -> Fixed {
    dx = dx.wrapping_abs();
    dy = dy.wrapping_abs();
    if dx < dy {
        return dx + dy - Fixed(dx >> 1);
    }
    dx + dy - Fixed(dy >> 1)
}
pub fn P_PointOnLineSide(ps: &PSetupState, x: Fixed, y: Fixed, line: LineRef) -> i32 {
    if line.get(ps).dx == Fixed(0) {
        if x <= line.get(ps).v1.get(ps).x {
            return (line.get(ps).dy > Fixed(0)) as i32;
        }
        return (line.get(ps).dy < Fixed(0)) as i32;
    }
    if line.get(ps).dy == Fixed(0) {
        if y <= line.get(ps).v1.get(ps).y {
            return (line.get(ps).dx < Fixed(0)) as i32;
        }
        return (line.get(ps).dx > Fixed(0)) as i32;
    }
    let dx: Fixed = x - line.get(ps).v1.get(ps).x;
    let dy: Fixed = y - line.get(ps).v1.get(ps).y;
    let left: Fixed = Fixed(line.get(ps).dy >> FRACBITS) * dx;
    let right: Fixed = dy * Fixed(line.get(ps).dx >> FRACBITS);
    if right < left {
        return 0;
    }
    1
}
pub fn P_BoxOnLineSide(ps: &PSetupState, tmbox: &[Fixed; 4], ld: LineRef) -> i32 {
    let mut p1: i32;
    let mut p2: i32;
    match ld.get(ps).slopetype {
        ST_HORIZONTAL => {
            p1 = (tmbox[BOXTOP] > ld.get(ps).v1.get(ps).y) as i32;
            p2 = (tmbox[BOXBOTTOM] > ld.get(ps).v1.get(ps).y) as i32;
            if ld.get(ps).dx < Fixed(0) {
                p1 ^= 1;
                p2 ^= 1;
            }
        }
        ST_VERTICAL => {
            p1 = (tmbox[BOXRIGHT] < ld.get(ps).v1.get(ps).x) as i32;
            p2 = (tmbox[BOXLEFT] < ld.get(ps).v1.get(ps).x) as i32;
            if ld.get(ps).dy < Fixed(0) {
                p1 ^= 1;
                p2 ^= 1;
            }
        }
        ST_POSITIVE => {
            p1 = P_PointOnLineSide(ps, tmbox[BOXLEFT], tmbox[BOXTOP], ld);
            p2 = P_PointOnLineSide(ps, tmbox[BOXRIGHT], tmbox[BOXBOTTOM], ld);
        }
        ST_NEGATIVE => {
            p1 = P_PointOnLineSide(ps, tmbox[BOXRIGHT], tmbox[BOXTOP], ld);
            p2 = P_PointOnLineSide(ps, tmbox[BOXLEFT], tmbox[BOXBOTTOM], ld);
        }
    }
    if p1 == p2 {
        return p1;
    }
    -1
}
pub fn P_PointOnDivlineSide(x: Fixed, y: Fixed, line: divline_t) -> i32 {
    if line.dx == Fixed(0) {
        if x <= line.x {
            return (line.dy > Fixed(0)) as i32;
        }
        return (line.dy < Fixed(0)) as i32;
    }
    if line.dy == Fixed(0) {
        if y <= line.y {
            return (line.dx < Fixed(0)) as i32;
        }
        return (line.dx > Fixed(0)) as i32;
    }
    let dx: Fixed = x - line.x;
    let dy: Fixed = y - line.y;
    if (line.dy ^ line.dx ^ dx ^ dy).0 as u32 & 0x80000000_u32 != 0 {
        if (line.dy ^ dx).0 as u32 & 0x80000000_u32 != 0 {
            return 1;
        }
        return 0;
    }
    let left: Fixed = Fixed(line.dy >> 8) * Fixed(dx >> 8);
    let right: Fixed = Fixed(dy >> 8) * Fixed(line.dx >> 8);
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
pub fn P_InterceptVector(v2: divline_t, v1: divline_t) -> Fixed {
    let den: Fixed = (Fixed(v1.dy >> 8) * v2.dx) - (Fixed(v1.dx >> 8) * v2.dy);
    if den == Fixed(0) {
        return Fixed(0);
    }
    let num: Fixed = (Fixed((v1.x - v2.x) >> 8) * v1.dy) + (Fixed((v2.y - v1.y) >> 8) * v1.dx);
    let frac: Fixed = num / den;
    frac
}
/// The vertical gap a two-sided line leaves between its sectors.
#[derive(Copy, Clone)]
pub struct LineOpening {
    pub top: Fixed,
    pub bottom: Fixed,
    pub range: Fixed,
    /// The lower of the two floors.
    pub lowfloor: Fixed,
}
/// The opening of `linedef`. A one-sided line only closes the range: like C, the other
/// values are then those of the line looked at before.
#[allow(deprecated)]
pub fn P_LineOpening(level: &PSetupState, mu: &mut PMaputlState, linedef: LineRef) -> LineOpening {
    let open = &mut mu.opening;
    let line = linedef.get(level);
    if line.sidenum[1] as i32 == -1 {
        open.range = Fixed(0);
        return *open;
    }
    let front = line.frontsector.get(level);
    let back = line.backsector.get(level);
    open.top = front.ceilingheight.min(back.ceilingheight);
    open.bottom = front.floorheight.max(back.floorheight);
    open.lowfloor = front.floorheight.min(back.floorheight);
    open.range = open.top - open.bottom;
    *open
}
pub fn P_UnsetThingPosition(g: &mut GameState, thing: MobjRef) {
    let blockx: i32;
    let blocky: i32;
    if g.world.thinkers.mobj(thing).flags & MF_NOSECTOR == 0 {
        if !!g.world.thinkers.alive(g.world.thinkers.mobj(thing).snext) {
            g.world
                .thinkers
                .mobj_mut(g.world.thinkers.mobj(thing).snext)
                .sprev = g.world.thinkers.mobj(thing).sprev;
        }
        if !!g.world.thinkers.alive(g.world.thinkers.mobj(thing).sprev) {
            g.world
                .thinkers
                .mobj_mut(g.world.thinkers.mobj(thing).sprev)
                .snext = g.world.thinkers.mobj(thing).snext;
        } else {
            ((g.world.thinkers.mobj(thing).subsector)
                .get(&g.world.level)
                .sector)
                .get_mut(&mut g.world.level)
                .thinglist = g.world.thinkers.mobj(thing).snext;
        }
    }
    if g.world.thinkers.mobj(thing).flags & MF_NOBLOCKMAP == 0 {
        if !!g.world.thinkers.alive(g.world.thinkers.mobj(thing).bnext) {
            g.world
                .thinkers
                .mobj_mut(g.world.thinkers.mobj(thing).bnext)
                .bprev = g.world.thinkers.mobj(thing).bprev;
        }
        if !!g.world.thinkers.alive(g.world.thinkers.mobj(thing).bprev) {
            g.world
                .thinkers
                .mobj_mut(g.world.thinkers.mobj(thing).bprev)
                .bnext = g.world.thinkers.mobj(thing).bnext;
        } else {
            blockx = (g.world.thinkers.mobj(thing).x - g.world.level.bmaporgx) >> MAPBLOCKSHIFT;
            blocky = (g.world.thinkers.mobj(thing).y - g.world.level.bmaporgy) >> MAPBLOCKSHIFT;
            if blockx >= 0
                && blockx < g.world.level.bmapwidth
                && blocky >= 0
                && blocky < g.world.level.bmapheight
            {
                g.world.level.blocklinks[(blocky * g.world.level.bmapwidth + blockx) as usize] =
                    g.world.thinkers.mobj(thing).bnext;
            }
        }
    }
}
pub fn P_SetThingPosition(g: &mut GameState, thing: MobjRef) {
    let sec: SectorRef;
    let blockx: i32;
    let blocky: i32;
    let _link: *mut *mut mobj_t = ::core::ptr::null_mut::<*mut mobj_t>();
    let ss: SubsectorRef = R_PointInSubsector(
        &g.world.level,
        g.world.thinkers.mobj(thing).x,
        g.world.thinkers.mobj(thing).y,
    );
    g.world.thinkers.mobj_mut(thing).subsector = ss;
    if g.world.thinkers.mobj(thing).flags & MF_NOSECTOR == 0 {
        sec = ss.get(&g.world.level).sector;
        g.world.thinkers.mobj_mut(thing).sprev = MobjRef::NONE;
        g.world.thinkers.mobj_mut(thing).snext = sec.get(&g.world.level).thinglist;
        if !!g.world.thinkers.alive(sec.get(&g.world.level).thinglist) {
            g.world
                .thinkers
                .mobj_mut(sec.get(&g.world.level).thinglist)
                .sprev = thing;
        }
        sec.get_mut(&mut g.world.level).thinglist = thing;
    }
    if g.world.thinkers.mobj(thing).flags & MF_NOBLOCKMAP == 0 {
        blockx = (g.world.thinkers.mobj(thing).x - g.world.level.bmaporgx) >> MAPBLOCKSHIFT;
        blocky = (g.world.thinkers.mobj(thing).y - g.world.level.bmaporgy) >> MAPBLOCKSHIFT;
        if blockx >= 0
            && blockx < g.world.level.bmapwidth
            && blocky >= 0
            && blocky < g.world.level.bmapheight
        {
            let idx = (blocky * g.world.level.bmapwidth + blockx) as usize;
            let head = g.world.level.blocklinks[idx];
            g.world.thinkers.mobj_mut(thing).bprev = MobjRef::NONE;
            g.world.thinkers.mobj_mut(thing).bnext = g.world.level.blocklinks[idx];
            if !head.is_none() {
                g.world.thinkers.mobj_mut(head).bprev = thing;
            }
            g.world.level.blocklinks[idx] = thing;
        } else {
            g.world.thinkers.mobj_mut(thing).bprev = MobjRef::NONE;
            g.world.thinkers.mobj_mut(thing).bnext = g.world.thinkers.mobj(thing).bprev;
        }
    }
}
pub fn P_BlockLinesIterator(
    g: &mut GameState,
    x: i32,
    y: i32,
    mut func: impl FnMut(&mut GameState, LineRef) -> bool,
) -> bool {
    let mut offset: i32;
    let mut ld: LineRef;
    if x < 0 || y < 0 || x >= g.world.level.bmapwidth || y >= g.world.level.bmapheight {
        return true;
    }
    offset = y * g.world.level.bmapwidth + x;
    offset = g
        .world
        .level
        .blockmaplump
        .get(4 + offset as usize)
        .copied()
        .unwrap_or(-1) as i32;
    let mut list = offset as usize;
    while g.world.level.blockmaplump.get(list).copied().unwrap_or(-1) != -1 {
        ld = LineRef(((g.world.level.blockmaplump[list]) as usize) as i64);
        if ld.get(&g.world.level).validcount != g.world.level.validcount {
            ld.get_mut(&mut g.world.level).validcount = g.world.level.validcount;
            if !func(g, ld) {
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
    mut func: impl FnMut(&mut GameState, MobjRef) -> bool,
) -> bool {
    let mut mobj: MobjRef;
    if x < 0 || y < 0 || x >= g.world.level.bmapwidth || y >= g.world.level.bmapheight {
        return true;
    }
    mobj = g.world.level.blocklinks[(y * g.world.level.bmapwidth + x) as usize];
    while !mobj.is_none() {
        if !func(g, mobj) {
            return false;
        }
        mobj = g.world.thinkers.mobj(mobj).bnext;
    }
    true
}
pub fn PIT_AddLineIntercepts(g: &mut GameState, ld: LineRef) -> bool {
    let s1: i32;
    let s2: i32;

    if g.world.traversal.trace.dx > FRACUNIT * 16
        || g.world.traversal.trace.dy > FRACUNIT * 16
        || g.world.traversal.trace.dx < -FRACUNIT * 16
        || g.world.traversal.trace.dy < -FRACUNIT * 16
    {
        s1 = P_PointOnDivlineSide(
            ld.get(&g.world.level).v1.get(&g.world.level).x,
            ld.get(&g.world.level).v1.get(&g.world.level).y,
            g.world.traversal.trace,
        );
        s2 = P_PointOnDivlineSide(
            ld.get(&g.world.level).v2.get(&g.world.level).x,
            ld.get(&g.world.level).v2.get(&g.world.level).y,
            g.world.traversal.trace,
        );
    } else {
        s1 = {
            let __a0 = g.world.traversal.trace.x;
            let __a1 = g.world.traversal.trace.y;
            P_PointOnLineSide(&g.world.level, __a0, __a1, ld)
        };
        s2 = {
            let __a0 = g.world.traversal.trace.x + g.world.traversal.trace.dx;
            let __a1 = g.world.traversal.trace.y + g.world.traversal.trace.dy;
            P_PointOnLineSide(&g.world.level, __a0, __a1, ld)
        };
    }
    if s1 == s2 {
        return true;
    }
    let dl: divline_t = P_MakeDivline(&g.world.level, ld);
    let frac: Fixed = P_InterceptVector(g.world.traversal.trace, dl);
    if frac < Fixed(0) {
        return true;
    }
    if g.world.traversal.earlyout && frac < FRACUNIT && ld.get(&g.world.level).backsector.is_none()
    {
        return false;
    }
    let n = g.world.traversal.intercepts.len() as i32;
    let ic = intercept_t {
        frac,
        isaline: true,
        d: C2RustUnnamed_98e6d6ff {
            thing: MobjRef::NONE,
            line: ld,
        },
    };
    g.world.traversal.intercepts.push(ic);
    InterceptsOverrun(g, n, ic);
    true
}
pub fn PIT_AddThingIntercepts(g: &mut GameState, thing: MobjRef) -> bool {
    let x1: Fixed;
    let y1: Fixed;
    let x2: Fixed;
    let y2: Fixed;

    let mut dl: divline_t = divline_t {
        x: Fixed(0),
        y: Fixed(0),
        dx: Fixed(0),
        dy: Fixed(0),
    };

    let tracepositive: bool = g.world.traversal.trace.dx ^ g.world.traversal.trace.dy > Fixed(0);
    if tracepositive {
        x1 = g.world.thinkers.mobj(thing).x - g.world.thinkers.mobj(thing).radius;
        y1 = g.world.thinkers.mobj(thing).y + g.world.thinkers.mobj(thing).radius;
        x2 = g.world.thinkers.mobj(thing).x + g.world.thinkers.mobj(thing).radius;
        y2 = g.world.thinkers.mobj(thing).y - g.world.thinkers.mobj(thing).radius;
    } else {
        x1 = g.world.thinkers.mobj(thing).x - g.world.thinkers.mobj(thing).radius;
        y1 = g.world.thinkers.mobj(thing).y - g.world.thinkers.mobj(thing).radius;
        x2 = g.world.thinkers.mobj(thing).x + g.world.thinkers.mobj(thing).radius;
        y2 = g.world.thinkers.mobj(thing).y + g.world.thinkers.mobj(thing).radius;
    }
    let s1: i32 = P_PointOnDivlineSide(x1, y1, g.world.traversal.trace);
    let s2: i32 = P_PointOnDivlineSide(x2, y2, g.world.traversal.trace);
    if s1 == s2 {
        return true;
    }
    dl.x = x1;
    dl.y = y1;
    dl.dx = x2 - x1;
    dl.dy = y2 - y1;
    let frac: Fixed = P_InterceptVector(g.world.traversal.trace, dl);
    if frac < Fixed(0) {
        return true;
    }
    let n = g.world.traversal.intercepts.len() as i32;
    let ic = intercept_t {
        frac,
        isaline: false,
        d: C2RustUnnamed_98e6d6ff {
            thing,
            line: LineRef::NONE,
        },
    };
    g.world.traversal.intercepts.push(ic);
    InterceptsOverrun(g, n, ic);
    true
}
pub fn P_TraverseIntercepts(
    g: &mut GameState,
    mut func: impl FnMut(&mut GameState, intercept_t) -> bool,
    maxfrac: Fixed,
) -> bool {
    let _count: i32 = 0;
    let mut dist: Fixed;
    let mut in_0: usize = 0;
    let mut count = g.world.traversal.intercepts.len() as i32;
    while count != 0 {
        count -= 1;
        dist = Fixed(INT_MAX);
        for (k, sc) in g.world.traversal.intercepts.iter().enumerate() {
            if sc.frac < dist {
                dist = sc.frac;
                in_0 = k;
            }
        }
        if dist > maxfrac {
            return true;
        }
        let ic = g.world.traversal.intercepts[in_0];
        if !func(g, ic) {
            return false;
        }
        g.world.traversal.intercepts[in_0].frac = Fixed(INT_MAX);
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
#[allow(deprecated)]
fn InterceptsMemoryOverrun(g: &mut GameState, location: i32, value: i32) {
    let mut i = 0usize;
    let mut offset = 0;
    while INTERCEPTS_OVERRUN[i].0 != 0 {
        let (len, t) = INTERCEPTS_OVERRUN[i];
        if offset + len > location {
            match t {
                Ovr::None => {}
                Ovr::LowFloor => g.world.traversal.opening.lowfloor = Fixed(value),
                Ovr::OpenBottom => g.world.traversal.opening.bottom = Fixed(value),
                Ovr::OpenTop => g.world.traversal.opening.top = Fixed(value),
                Ovr::OpenRange => g.world.traversal.opening.range = Fixed(value),
                Ovr::BulletSlope => g.world.weapons.bulletslope = Fixed(value),
                Ovr::BmapWidth => g.world.level.bmapwidth = value,
                Ovr::BmapOrgX => g.world.level.bmaporgx = Fixed(value),
                Ovr::BmapOrgY => g.world.level.bmaporgy = Fixed(value),
                Ovr::BmapHeight => g.world.level.bmapheight = value,
                Ovr::PlayerStarts => {
                    let index = ((location - offset) / 2) as usize;
                    let set = |g: &mut GameState, k: usize, v: i16| {
                        if let Some(p) = g.world.level.playerstarts.get_mut(k / 5) {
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
    InterceptsMemoryOverrun(g, location, intercept.frac.0);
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
    mut x1: Fixed,
    mut y1: Fixed,
    mut x2: Fixed,
    mut y2: Fixed,
    flags: i32,
    trav: impl FnMut(&mut GameState, intercept_t) -> bool,
) -> bool {
    let xstep: Fixed;
    let ystep: Fixed;
    let mut partial: Fixed;
    let mut xintercept: Fixed;
    let mut yintercept: Fixed;
    let mut mapx: i32;
    let mut mapy: i32;
    let mapxstep: i32;
    let mapystep: i32;
    g.world.traversal.earlyout = (flags & PT_EARLYOUT) != 0;
    g.world.level.validcount += 1;
    g.world.traversal.intercepts.clear();
    if (x1 - g.world.level.bmaporgx) & (MAPBLOCKSIZE - Fixed(1)) == Fixed(0) {
        x1 += FRACUNIT;
    }
    if (y1 - g.world.level.bmaporgy) & (MAPBLOCKSIZE - Fixed(1)) == Fixed(0) {
        y1 += FRACUNIT;
    }
    g.world.traversal.trace.x = x1;
    g.world.traversal.trace.y = y1;
    g.world.traversal.trace.dx = x2 - x1;
    g.world.traversal.trace.dy = y2 - y1;
    x1 -= g.world.level.bmaporgx;
    y1 -= g.world.level.bmaporgy;
    let xt1: Fixed = Fixed(x1 >> MAPBLOCKSHIFT);
    let yt1: Fixed = Fixed(y1 >> MAPBLOCKSHIFT);
    x2 -= g.world.level.bmaporgx;
    y2 -= g.world.level.bmaporgy;
    let xt2: Fixed = Fixed(x2 >> MAPBLOCKSHIFT);
    let yt2: Fixed = Fixed(y2 >> MAPBLOCKSHIFT);
    if xt2 > xt1 {
        mapxstep = 1;
        partial = FRACUNIT - (x1.sar(MAPBTOFRAC) & (FRACUNIT - Fixed(1)));
        ystep = (y2 - y1) / ((x2 - x1).wrapping_abs());
    } else if xt2 < xt1 {
        mapxstep = -1;
        partial = x1.sar(MAPBTOFRAC) & (FRACUNIT - Fixed(1));
        ystep = (y2 - y1) / ((x2 - x1).wrapping_abs());
    } else {
        mapxstep = 0;
        partial = FRACUNIT;
        ystep = 256 * FRACUNIT;
    }
    yintercept = y1.sar(MAPBTOFRAC) + (partial * ystep);
    if yt2 > yt1 {
        mapystep = 1;
        partial = FRACUNIT - (y1.sar(MAPBTOFRAC) & (FRACUNIT - Fixed(1)));
        xstep = (x2 - x1) / ((y2 - y1).wrapping_abs());
    } else if yt2 < yt1 {
        mapystep = -1;
        partial = y1.sar(MAPBTOFRAC) & (FRACUNIT - Fixed(1));
        xstep = (x2 - x1) / ((y2 - y1).wrapping_abs());
    } else {
        mapystep = 0;
        partial = FRACUNIT;
        xstep = 256 * FRACUNIT;
    }
    xintercept = x1.sar(MAPBTOFRAC) + (partial * xstep);
    mapx = xt1.0;
    mapy = yt1.0;
    for _ in 0..64 {
        if flags & PT_ADDLINES != 0 && !P_BlockLinesIterator(g, mapx, mapy, PIT_AddLineIntercepts) {
            return false;
        }
        if flags & PT_ADDTHINGS != 0
            && !P_BlockThingsIterator(g, mapx, mapy, PIT_AddThingIntercepts)
        {
            return false;
        }
        if mapx == xt2.0 && mapy == yt2.0 {
            break;
        }
        if yintercept >> FRACBITS == Fixed(mapy).0 {
            yintercept += ystep;
            mapx += mapxstep;
        } else if xintercept >> FRACBITS == Fixed(mapx).0 {
            xintercept += xstep;
            mapy += mapystep;
        }
    }
    P_TraverseIntercepts(g, trav, FRACUNIT)
}

pub struct PMaputlState {
    pub intercepts: Vec<intercept_t>,
    pub trace: divline_t,
    pub earlyout: bool,
    /// The last line opening; use the value `P_LineOpening` returns instead.
    #[deprecated(
        note = "C compatibility: one-sided lines and the intercepts overrun see the previous values"
    )]
    pub opening: LineOpening,
}
impl PMaputlState {
    #[allow(deprecated)]
    pub const fn new() -> Self {
        Self {
            opening: LineOpening {
                top: Fixed(0),
                bottom: Fixed(0),
                range: Fixed(0),
                lowfloor: Fixed(0),
            },
            intercepts: Vec::new(),
            trace: divline_t {
                x: Fixed(0),
                y: Fixed(0),
                dx: Fixed(0),
                dy: Fixed(0),
            },
            earlyout: false,
        }
    }
}
