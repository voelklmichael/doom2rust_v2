use crate::types::LineRef;
use crate::src::p_setup::PSetupState;
use crate::types::MobjRef;
use crate::types::*;
use crate::src::m_fixed::{FixedDiv, FixedMul};
use crate::src::p_pspr::{bulletslope};
use crate::src::p_setup::{bmapheight, bmaporgx, bmaporgy, bmapwidth, playerstarts};
use crate::src::r_main::{R_PointInSubsector};
use crate::src::game::{GameState};
#[no_mangle]
pub unsafe extern "C" fn P_AproxDistance(mut dx: fixed_t, mut dy: fixed_t) -> fixed_t {
    dx = (dx as ::core::ffi::c_int).wrapping_abs() as fixed_t;
    dy = (dy as ::core::ffi::c_int).wrapping_abs() as fixed_t;
    if dx < dy {
        return dx + dy - (dx >> 1 as ::core::ffi::c_int);
    }
    return dx + dy - (dy >> 1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn P_PointOnLineSide(ps: &PSetupState,
    mut x: fixed_t,
    mut y: fixed_t,
    mut line: *mut line_t,
) -> ::core::ffi::c_int {
    let mut dx: fixed_t = 0;
    let mut dy: fixed_t = 0;
    let mut left: fixed_t = 0;
    let mut right: fixed_t = 0;
    if (*line).dx == 0 {
        if x <= (*(*line).v1.ptr(&(*ps))).x {
            return ((*line).dy > 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
        }
        return ((*line).dy < 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    }
    if (*line).dy == 0 {
        if y <= (*(*line).v1.ptr(&(*ps))).y {
            return ((*line).dx < 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
        }
        return ((*line).dx > 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    }
    dx = x - (*(*line).v1.ptr(&(*ps))).x;
    dy = y - (*(*line).v1.ptr(&(*ps))).y;
    left = FixedMul((*line).dy >> FRACBITS, dx);
    right = FixedMul(dy, (*line).dx >> FRACBITS);
    if right < left {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn P_BoxOnLineSide(ps: &PSetupState,
    mut tmbox: *mut fixed_t,
    mut ld: *mut line_t,
) -> ::core::ffi::c_int {
    let mut p1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut p2: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    match (*ld).slopetype as ::core::ffi::c_uint {
        0 => {
            p1 = (*tmbox.offset(BOXTOP as ::core::ffi::c_int as isize) > (*(*ld).v1.ptr(&(*ps))).y)
                as ::core::ffi::c_int;
            p2 = (*tmbox.offset(BOXBOTTOM as ::core::ffi::c_int as isize) > (*(*ld).v1.ptr(&(*ps))).y)
                as ::core::ffi::c_int;
            if (*ld).dx < 0 as ::core::ffi::c_int {
                p1 ^= 1 as ::core::ffi::c_int;
                p2 ^= 1 as ::core::ffi::c_int;
            }
        }
        1 => {
            p1 = (*tmbox.offset(BOXRIGHT as ::core::ffi::c_int as isize) < (*(*ld).v1.ptr(&(*ps))).x)
                as ::core::ffi::c_int;
            p2 = (*tmbox.offset(BOXLEFT as ::core::ffi::c_int as isize) < (*(*ld).v1.ptr(&(*ps))).x)
                as ::core::ffi::c_int;
            if (*ld).dy < 0 as ::core::ffi::c_int {
                p1 ^= 1 as ::core::ffi::c_int;
                p2 ^= 1 as ::core::ffi::c_int;
            }
        }
        2 => {
            p1 = { P_PointOnLineSide(&(*ps), *tmbox.offset(BOXLEFT as ::core::ffi::c_int as isize), *tmbox.offset(BOXTOP as ::core::ffi::c_int as isize), ld) };
            p2 = { P_PointOnLineSide(&(*ps), *tmbox.offset(BOXRIGHT as ::core::ffi::c_int as isize), *tmbox.offset(BOXBOTTOM as ::core::ffi::c_int as isize), ld) };
        }
        3 => {
            p1 = { P_PointOnLineSide(&(*ps), *tmbox.offset(BOXRIGHT as ::core::ffi::c_int as isize), *tmbox.offset(BOXTOP as ::core::ffi::c_int as isize), ld) };
            p2 = { P_PointOnLineSide(&(*ps), *tmbox.offset(BOXLEFT as ::core::ffi::c_int as isize), *tmbox.offset(BOXBOTTOM as ::core::ffi::c_int as isize), ld) };
        }
        _ => {}
    }
    if p1 == p2 {
        return p1;
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn P_PointOnDivlineSide(
    mut x: fixed_t,
    mut y: fixed_t,
    mut line: *mut divline_t,
) -> ::core::ffi::c_int {
    let mut dx: fixed_t = 0;
    let mut dy: fixed_t = 0;
    let mut left: fixed_t = 0;
    let mut right: fixed_t = 0;
    if (*line).dx == 0 {
        if x <= (*line).x {
            return ((*line).dy > 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
        }
        return ((*line).dy < 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    }
    if (*line).dy == 0 {
        if y <= (*line).y {
            return ((*line).dx < 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
        }
        return ((*line).dx > 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    }
    dx = x - (*line).x;
    dy = y - (*line).y;
    if ((*line).dy ^ (*line).dx ^ dx ^ dy) as ::core::ffi::c_uint
        & 0x80000000 as ::core::ffi::c_uint
        != 0
    {
        if ((*line).dy ^ dx) as ::core::ffi::c_uint & 0x80000000 as ::core::ffi::c_uint != 0 {
            return 1 as ::core::ffi::c_int;
        }
        return 0 as ::core::ffi::c_int;
    }
    left = FixedMul(
        (*line).dy >> 8 as ::core::ffi::c_int,
        dx >> 8 as ::core::ffi::c_int,
    );
    right = FixedMul(
        dy >> 8 as ::core::ffi::c_int,
        (*line).dx >> 8 as ::core::ffi::c_int,
    );
    if right < left {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn P_MakeDivline(ps: &PSetupState,mut li: *mut line_t, mut dl: *mut divline_t) {
    (*dl).x = (*(*li).v1.ptr(&(*ps))).x;
    (*dl).y = (*(*li).v1.ptr(&(*ps))).y;
    (*dl).dx = (*li).dx;
    (*dl).dy = (*li).dy;
}
#[no_mangle]
pub unsafe extern "C" fn P_InterceptVector(
    mut v2: *mut divline_t,
    mut v1: *mut divline_t,
) -> fixed_t {
    let mut frac: fixed_t = 0;
    let mut num: fixed_t = 0;
    let mut den: fixed_t = 0;
    den = FixedMul((*v1).dy >> 8 as ::core::ffi::c_int, (*v2).dx)
        - FixedMul((*v1).dx >> 8 as ::core::ffi::c_int, (*v2).dy);
    if den == 0 as ::core::ffi::c_int {
        return 0 as fixed_t;
    }
    num = FixedMul((*v1).x - (*v2).x >> 8 as ::core::ffi::c_int, (*v1).dy)
        + FixedMul((*v2).y - (*v1).y >> 8 as ::core::ffi::c_int, (*v1).dx);
    frac = FixedDiv(num, den);
    return frac;
}
#[no_mangle]
pub static mut opentop: fixed_t = 0;
#[no_mangle]
pub static mut openbottom: fixed_t = 0;
#[no_mangle]
pub static mut openrange: fixed_t = 0;
#[no_mangle]
pub static mut lowfloor: fixed_t = 0;
#[no_mangle]
pub unsafe extern "C" fn P_LineOpening(g: &mut GameState, mut linedef: *mut line_t) {
    let mut front: SectorRef = SectorRef::NONE;
    let mut back: SectorRef = SectorRef::NONE;
    if (*linedef).sidenum[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
        == -(1 as ::core::ffi::c_int)
    {
        openrange = 0 as ::core::ffi::c_int as fixed_t;
        return;
    }
    front = (*linedef).frontsector;
    back = (*linedef).backsector;
    if front.get(&g.p_setup).ceilingheight < back.get(&g.p_setup).ceilingheight {
        opentop = front.get(&g.p_setup).ceilingheight;
    } else {
        opentop = back.get(&g.p_setup).ceilingheight;
    }
    if front.get(&g.p_setup).floorheight > back.get(&g.p_setup).floorheight {
        openbottom = front.get(&g.p_setup).floorheight;
        lowfloor = back.get(&g.p_setup).floorheight;
    } else {
        openbottom = back.get(&g.p_setup).floorheight;
        lowfloor = front.get(&g.p_setup).floorheight;
    }
    openrange = opentop - openbottom;
}
#[no_mangle]
pub unsafe extern "C" fn P_UnsetThingPosition(g: &mut GameState, thing: MobjRef) {
    let mut blockx: ::core::ffi::c_int = 0;
    let mut blocky: ::core::ffi::c_int = 0;
    if g.p_tick.mobj(thing).flags & MF_NOSECTOR as ::core::ffi::c_int == 0 {
        if !!g.p_tick.alive(g.p_tick.mobj(thing).snext) {
            g.p_tick.mobj_mut(g.p_tick.mobj(thing).snext).sprev = g.p_tick.mobj(thing).sprev;
        }
        if !!g.p_tick.alive(g.p_tick.mobj(thing).sprev) {
            g.p_tick.mobj_mut(g.p_tick.mobj(thing).sprev).snext = g.p_tick.mobj(thing).snext;
        } else {
            ((*g.p_tick.mobj(thing).subsector.ptr(&g.p_setup)).sector).get_mut(&mut g.p_setup).thinglist = g.p_tick.mobj(thing).snext;
        }
    }
    if g.p_tick.mobj(thing).flags & MF_NOBLOCKMAP as ::core::ffi::c_int == 0 {
        if !!g.p_tick.alive(g.p_tick.mobj(thing).bnext) {
            g.p_tick.mobj_mut(g.p_tick.mobj(thing).bnext).bprev = g.p_tick.mobj(thing).bprev;
        }
        if !!g.p_tick.alive(g.p_tick.mobj(thing).bprev) {
            g.p_tick.mobj_mut(g.p_tick.mobj(thing).bprev).bnext = g.p_tick.mobj(thing).bnext;
        } else {
            blockx = (g.p_tick.mobj(thing).x - bmaporgx >> MAPBLOCKSHIFT) as ::core::ffi::c_int;
            blocky = (g.p_tick.mobj(thing).y - bmaporgy >> MAPBLOCKSHIFT) as ::core::ffi::c_int;
            if blockx >= 0 as ::core::ffi::c_int
                && blockx < bmapwidth
                && blocky >= 0 as ::core::ffi::c_int
                && blocky < bmapheight
            {
                g.p_setup.blocklinks[(blocky * bmapwidth + blockx) as usize] = g.p_tick.mobj(thing).bnext;
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_SetThingPosition(g: &mut GameState, thing: MobjRef) {
    let mut ss: *mut subsector_t = ::core::ptr::null_mut::<subsector_t>();
    let mut sec: SectorRef = SectorRef::NONE;
    let mut blockx: ::core::ffi::c_int = 0;
    let mut blocky: ::core::ffi::c_int = 0;
    let mut link: *mut *mut mobj_t = ::core::ptr::null_mut::<*mut mobj_t>();
    ss = R_PointInSubsector(g, g.p_tick.mobj(thing).x, g.p_tick.mobj(thing).y);
    g.p_tick.mobj_mut(thing).subsector = SubsectorRef::of(&g.p_setup, ss as *mut subsector_s);
    if g.p_tick.mobj(thing).flags & MF_NOSECTOR as ::core::ffi::c_int == 0 {
        sec = (*ss).sector;
        g.p_tick.mobj_mut(thing).sprev = MobjRef::of(::core::ptr::null_mut::<mobj_s>());
        g.p_tick.mobj_mut(thing).snext = sec.get(&g.p_setup).thinglist;
        if !!g.p_tick.alive(sec.get(&g.p_setup).thinglist) {
            g.p_tick.mobj_mut(sec.get(&g.p_setup).thinglist).sprev = thing;
        }
        sec.get_mut(&mut g.p_setup).thinglist = thing;
    }
    if g.p_tick.mobj(thing).flags & MF_NOBLOCKMAP as ::core::ffi::c_int == 0 {
        blockx = (g.p_tick.mobj(thing).x - bmaporgx >> MAPBLOCKSHIFT) as ::core::ffi::c_int;
        blocky = (g.p_tick.mobj(thing).y - bmaporgy >> MAPBLOCKSHIFT) as ::core::ffi::c_int;
        if blockx >= 0 as ::core::ffi::c_int
            && blockx < bmapwidth
            && blocky >= 0 as ::core::ffi::c_int
            && blocky < bmapheight
        {
            let idx = (blocky * bmapwidth + blockx) as usize;
            let head = g.p_setup.blocklinks[idx].ptr(&g.p_tick);
            g.p_tick.mobj_mut(thing).bprev = MobjRef::NONE;
            g.p_tick.mobj_mut(thing).bnext = g.p_setup.blocklinks[idx];
            if !head.is_null() {
                (*head).bprev = thing;
            }
            g.p_setup.blocklinks[idx] = thing;
        } else {
            g.p_tick.mobj_mut(thing).bprev = MobjRef::of(::core::ptr::null_mut::<mobj_s>());
            g.p_tick.mobj_mut(thing).bnext = g.p_tick.mobj(thing).bprev;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_BlockLinesIterator(g: &mut GameState, 
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut func: Option<unsafe extern "C" fn(&mut GameState, *mut line_t) -> boolean>,
) -> boolean {
    let mut offset: ::core::ffi::c_int = 0;
    let mut list: *mut ::core::ffi::c_short = ::core::ptr::null_mut::<::core::ffi::c_short>();
    let mut ld: LineRef = LineRef::NONE;
    if x < 0 as ::core::ffi::c_int
        || y < 0 as ::core::ffi::c_int
        || x >= bmapwidth
        || y >= bmapheight
    {
        return true_0 as boolean;
    }
    offset = y * bmapwidth + x;
    offset = *g.p_setup.blockmap.offset(offset as isize) as ::core::ffi::c_int;
    list = g.p_setup.blockmaplump.offset(offset as isize);
    while *list as ::core::ffi::c_int != -(1 as ::core::ffi::c_int) {
        ld = LineRef::of(&g.p_setup, (g.p_setup.lines.as_ptr() as *mut line_t).offset(*list as isize) as *mut line_t);
        if !(ld.get(&g.p_setup).validcount == g.r_main.validcount) {
            ld.get_mut(&mut g.p_setup).validcount = g.r_main.validcount;
            if func.expect("non-null function pointer")(g, ld.ptr(&g.p_setup)) == 0 {
                return false_0 as boolean;
            }
        }
        list = list.offset(1);
    }
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_BlockThingsIterator(g: &mut GameState, 
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut func: Option<unsafe extern "C" fn(&mut GameState, MobjRef) -> boolean>,
) -> boolean {
    let mut mobj: MobjRef = MobjRef::NONE;
    if x < 0 as ::core::ffi::c_int
        || y < 0 as ::core::ffi::c_int
        || x >= bmapwidth
        || y >= bmapheight
    {
        return true_0 as boolean;
    }
    mobj = g.p_setup.blocklinks[(y * bmapwidth + x) as usize];
    while !mobj.is_none() {
        if func.expect("non-null function pointer")(g, mobj) == 0 {
            return false_0 as boolean;
        }
        mobj = g.p_tick.mobj(mobj).bnext;
    }
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn PIT_AddLineIntercepts(g: &mut GameState, mut ld: *mut line_t) -> boolean {
    let mut s1: ::core::ffi::c_int = 0;
    let mut s2: ::core::ffi::c_int = 0;
    let mut frac: fixed_t = 0;
    let mut dl: divline_t = divline_t {
        x: 0,
        y: 0,
        dx: 0,
        dy: 0,
    };
    if g.p_maputl.trace.dx > FRACUNIT * 16 as ::core::ffi::c_int
        || g.p_maputl.trace.dy > FRACUNIT * 16 as ::core::ffi::c_int
        || g.p_maputl.trace.dx < -FRACUNIT * 16 as ::core::ffi::c_int
        || g.p_maputl.trace.dy < -FRACUNIT * 16 as ::core::ffi::c_int
    {
        s1 = P_PointOnDivlineSide((*(*ld).v1.ptr(&g.p_setup)).x, (*(*ld).v1.ptr(&g.p_setup)).y, &raw mut g.p_maputl.trace);
        s2 = P_PointOnDivlineSide((*(*ld).v2.ptr(&g.p_setup)).x, (*(*ld).v2.ptr(&g.p_setup)).y, &raw mut g.p_maputl.trace);
    } else {
        s1 = { let __a0 = g.p_maputl.trace.x; let __a1 = g.p_maputl.trace.y; P_PointOnLineSide(&g.p_setup, __a0, __a1, ld) };
        s2 = { let __a0 = g.p_maputl.trace.x + g.p_maputl.trace.dx; let __a1 = g.p_maputl.trace.y + g.p_maputl.trace.dy; P_PointOnLineSide(&g.p_setup, __a0, __a1, ld) };
    }
    if s1 == s2 {
        return true_0 as boolean;
    }
    { P_MakeDivline(&g.p_setup, ld, &raw mut dl); };
    frac = P_InterceptVector(&raw mut g.p_maputl.trace, &raw mut dl);
    if frac < 0 as ::core::ffi::c_int {
        return true_0 as boolean;
    }
    if g.p_maputl.earlyout != 0 && frac < FRACUNIT && (*ld).backsector.is_none() {
        return false_0 as boolean;
    }
    (*g.p_maputl.intercept_p).frac = frac;
    (*g.p_maputl.intercept_p).isaline = true_0 as boolean;
    (*g.p_maputl.intercept_p).d.line = ld;
    InterceptsOverrun(
        g.p_maputl.intercept_p.offset_from(&raw mut g.p_maputl.intercepts as *mut intercept_t) as ::core::ffi::c_long
            as ::core::ffi::c_int,
        g.p_maputl.intercept_p,
    );
    g.p_maputl.intercept_p = g.p_maputl.intercept_p.offset(1);
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn PIT_AddThingIntercepts(g: &mut GameState, thing: MobjRef) -> boolean {
    let mut x1: fixed_t = 0;
    let mut y1: fixed_t = 0;
    let mut x2: fixed_t = 0;
    let mut y2: fixed_t = 0;
    let mut s1: ::core::ffi::c_int = 0;
    let mut s2: ::core::ffi::c_int = 0;
    let mut tracepositive: boolean = 0;
    let mut dl: divline_t = divline_t {
        x: 0,
        y: 0,
        dx: 0,
        dy: 0,
    };
    let mut frac: fixed_t = 0;
    tracepositive =
        (g.p_maputl.trace.dx ^ g.p_maputl.trace.dy > 0 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean;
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
    s1 = P_PointOnDivlineSide(x1, y1, &raw mut g.p_maputl.trace);
    s2 = P_PointOnDivlineSide(x2, y2, &raw mut g.p_maputl.trace);
    if s1 == s2 {
        return true_0 as boolean;
    }
    dl.x = x1;
    dl.y = y1;
    dl.dx = x2 - x1;
    dl.dy = y2 - y1;
    frac = P_InterceptVector(&raw mut g.p_maputl.trace, &raw mut dl);
    if frac < 0 as ::core::ffi::c_int {
        return true_0 as boolean;
    }
    (*g.p_maputl.intercept_p).frac = frac;
    (*g.p_maputl.intercept_p).isaline = false_0 as boolean;
    (*g.p_maputl.intercept_p).d.thing = thing;
    InterceptsOverrun(
        g.p_maputl.intercept_p.offset_from(&raw mut g.p_maputl.intercepts as *mut intercept_t) as ::core::ffi::c_long
            as ::core::ffi::c_int,
        g.p_maputl.intercept_p,
    );
    g.p_maputl.intercept_p = g.p_maputl.intercept_p.offset(1);
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_TraverseIntercepts(g: &mut GameState, 
    mut func: traverser_t,
    mut maxfrac: fixed_t,
) -> boolean {
    let mut count: ::core::ffi::c_int = 0;
    let mut dist: fixed_t = 0;
    let mut scan: *mut intercept_t = ::core::ptr::null_mut::<intercept_t>();
    let mut in_0: *mut intercept_t = ::core::ptr::null_mut::<intercept_t>();
    count = g.p_maputl.intercept_p.offset_from(&raw mut g.p_maputl.intercepts as *mut intercept_t) as ::core::ffi::c_long
        as ::core::ffi::c_int;
    in_0 = ::core::ptr::null_mut::<intercept_t>();
    loop {
        let fresh0 = count;
        count = count - 1;
        if !(fresh0 != 0) {
            break;
        }
        dist = INT_MAX as fixed_t;
        scan = &raw mut g.p_maputl.intercepts as *mut intercept_t;
        while scan < g.p_maputl.intercept_p {
            if (*scan).frac < dist {
                dist = (*scan).frac;
                in_0 = scan;
            }
            scan = scan.offset(1);
        }
        if dist > maxfrac {
            return true_0 as boolean;
        }
        if func.expect("non-null function pointer")(g, in_0) == 0 {
            return false_0 as boolean;
        }
        (*in_0).frac = INT_MAX as fixed_t;
    }
    return true_0 as boolean;
}
static mut intercepts_overrun: [intercepts_overrun_t; 23] = unsafe {
    [
        intercepts_overrun_t {
            len: 4 as ::core::ffi::c_int,
            addr: NULL,
            int16_array: false_0 as boolean,
        },
        intercepts_overrun_t {
            len: 4 as ::core::ffi::c_int,
            addr: NULL,
            int16_array: false_0 as boolean,
        },
        intercepts_overrun_t {
            len: 4 as ::core::ffi::c_int,
            addr: NULL,
            int16_array: false_0 as boolean,
        },
        intercepts_overrun_t {
            len: 4 as ::core::ffi::c_int,
            addr: &raw const lowfloor as *mut fixed_t as *mut ::core::ffi::c_void,
            int16_array: false_0 as boolean,
        },
        intercepts_overrun_t {
            len: 4 as ::core::ffi::c_int,
            addr: &raw const openbottom as *mut fixed_t as *mut ::core::ffi::c_void,
            int16_array: false_0 as boolean,
        },
        intercepts_overrun_t {
            len: 4 as ::core::ffi::c_int,
            addr: &raw const opentop as *mut fixed_t as *mut ::core::ffi::c_void,
            int16_array: false_0 as boolean,
        },
        intercepts_overrun_t {
            len: 4 as ::core::ffi::c_int,
            addr: &raw const openrange as *mut fixed_t as *mut ::core::ffi::c_void,
            int16_array: false_0 as boolean,
        },
        intercepts_overrun_t {
            len: 4 as ::core::ffi::c_int,
            addr: NULL,
            int16_array: false_0 as boolean,
        },
        intercepts_overrun_t {
            len: 120 as ::core::ffi::c_int,
            addr: NULL,
            int16_array: false_0 as boolean,
        },
        intercepts_overrun_t {
            len: 8 as ::core::ffi::c_int,
            addr: NULL,
            int16_array: false_0 as boolean,
        },
        intercepts_overrun_t {
            len: 4 as ::core::ffi::c_int,
            addr: &raw const bulletslope as *mut fixed_t as *mut ::core::ffi::c_void,
            int16_array: false_0 as boolean,
        },
        intercepts_overrun_t {
            len: 4 as ::core::ffi::c_int,
            addr: NULL,
            int16_array: false_0 as boolean,
        },
        intercepts_overrun_t {
            len: 4 as ::core::ffi::c_int,
            addr: NULL,
            int16_array: false_0 as boolean,
        },
        intercepts_overrun_t {
            len: 4 as ::core::ffi::c_int,
            addr: NULL,
            int16_array: false_0 as boolean,
        },
        intercepts_overrun_t {
            len: 40 as ::core::ffi::c_int,
            addr: &raw const playerstarts as *mut [mapthing_t; 4] as *mut ::core::ffi::c_void,
            int16_array: true_0 as boolean,
        },
        intercepts_overrun_t {
            len: 4 as ::core::ffi::c_int,
            addr: NULL,
            int16_array: false_0 as boolean,
        },
        intercepts_overrun_t {
            len: 4 as ::core::ffi::c_int,
            addr: &raw const bmapwidth as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
            int16_array: false_0 as boolean,
        },
        intercepts_overrun_t {
            len: 4 as ::core::ffi::c_int,
            addr: NULL,
            int16_array: false_0 as boolean,
        },
        intercepts_overrun_t {
            len: 4 as ::core::ffi::c_int,
            addr: &raw const bmaporgx as *mut fixed_t as *mut ::core::ffi::c_void,
            int16_array: false_0 as boolean,
        },
        intercepts_overrun_t {
            len: 4 as ::core::ffi::c_int,
            addr: &raw const bmaporgy as *mut fixed_t as *mut ::core::ffi::c_void,
            int16_array: false_0 as boolean,
        },
        intercepts_overrun_t {
            len: 4 as ::core::ffi::c_int,
            addr: NULL,
            int16_array: false_0 as boolean,
        },
        intercepts_overrun_t {
            len: 4 as ::core::ffi::c_int,
            addr: &raw const bmapheight as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
            int16_array: false_0 as boolean,
        },
        intercepts_overrun_t {
            len: 0 as ::core::ffi::c_int,
            addr: NULL,
            int16_array: false_0 as boolean,
        },
    ]
};
unsafe extern "C" fn InterceptsMemoryOverrun(
    mut location: ::core::ffi::c_int,
    mut value: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut offset: ::core::ffi::c_int = 0;
    let mut index: ::core::ffi::c_int = 0;
    let mut addr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    i = 0 as ::core::ffi::c_int;
    offset = 0 as ::core::ffi::c_int;
    while intercepts_overrun[i as usize].len != 0 as ::core::ffi::c_int {
        if offset + intercepts_overrun[i as usize].len > location {
            addr = intercepts_overrun[i as usize].addr;
            if !addr.is_null() {
                if intercepts_overrun[i as usize].int16_array != 0 {
                    index = (location - offset) / 2 as ::core::ffi::c_int;
                    *(addr as *mut ::core::ffi::c_short).offset(index as isize) =
                        (value & 0xffff as ::core::ffi::c_int) as ::core::ffi::c_short;
                    *(addr as *mut ::core::ffi::c_short)
                        .offset((index + 1 as ::core::ffi::c_int) as isize) =
                        (value >> 16 as ::core::ffi::c_int & 0xffff as ::core::ffi::c_int)
                            as ::core::ffi::c_short;
                } else {
                    index = (location - offset) / 4 as ::core::ffi::c_int;
                    *(addr as *mut ::core::ffi::c_int).offset(index as isize) = value;
                }
            }
            break;
        } else {
            offset += intercepts_overrun[i as usize].len;
            i += 1;
        }
    }
}
unsafe extern "C" fn InterceptsOverrun(
    mut num_intercepts: ::core::ffi::c_int,
    mut intercept: *mut intercept_t,
) {
    let mut location: ::core::ffi::c_int = 0;
    if num_intercepts <= MAXINTERCEPTS_ORIGINAL {
        return;
    }
    location = (num_intercepts - MAXINTERCEPTS_ORIGINAL - 1 as ::core::ffi::c_int)
        * 12 as ::core::ffi::c_int;
    InterceptsMemoryOverrun(location, (*intercept).frac as ::core::ffi::c_int);
    InterceptsMemoryOverrun(
        location + 4 as ::core::ffi::c_int,
        (*intercept).isaline as ::core::ffi::c_int,
    );
    InterceptsMemoryOverrun(
        location + 8 as ::core::ffi::c_int,
        (*intercept).d.thing .0 as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn P_PathTraverse(g: &mut GameState, 
    mut x1: fixed_t,
    mut y1: fixed_t,
    mut x2: fixed_t,
    mut y2: fixed_t,
    mut flags: ::core::ffi::c_int,
    mut trav: Option<unsafe extern "C" fn(&mut GameState, *mut intercept_t) -> boolean>,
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
    let mut mapx: ::core::ffi::c_int = 0;
    let mut mapy: ::core::ffi::c_int = 0;
    let mut mapxstep: ::core::ffi::c_int = 0;
    let mut mapystep: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    g.p_maputl.earlyout = (flags & PT_EARLYOUT) as boolean;
    g.r_main.validcount += 1;
    g.p_maputl.intercept_p = &raw mut g.p_maputl.intercepts as *mut intercept_t;
    if x1 as ::core::ffi::c_int - bmaporgx as ::core::ffi::c_int
        & MAPBLOCKSIZE - 1 as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        x1 += FRACUNIT;
    }
    if y1 as ::core::ffi::c_int - bmaporgy as ::core::ffi::c_int
        & MAPBLOCKSIZE - 1 as ::core::ffi::c_int
        == 0 as ::core::ffi::c_int
    {
        y1 += FRACUNIT;
    }
    g.p_maputl.trace.x = x1;
    g.p_maputl.trace.y = y1;
    g.p_maputl.trace.dx = x2 - x1;
    g.p_maputl.trace.dy = y2 - y1;
    x1 -= bmaporgx;
    y1 -= bmaporgy;
    xt1 = x1 >> MAPBLOCKSHIFT;
    yt1 = y1 >> MAPBLOCKSHIFT;
    x2 -= bmaporgx;
    y2 -= bmaporgy;
    xt2 = x2 >> MAPBLOCKSHIFT;
    yt2 = y2 >> MAPBLOCKSHIFT;
    if xt2 > xt1 {
        mapxstep = 1 as ::core::ffi::c_int;
        partial = (FRACUNIT
            - (x1 as ::core::ffi::c_int >> MAPBTOFRAC & FRACUNIT - 1 as ::core::ffi::c_int))
            as fixed_t;
        ystep = FixedDiv(
            y2 - y1,
            (x2 as ::core::ffi::c_int - x1 as ::core::ffi::c_int).wrapping_abs() as fixed_t,
        );
    } else if xt2 < xt1 {
        mapxstep = -(1 as ::core::ffi::c_int);
        partial = (x1 as ::core::ffi::c_int >> MAPBTOFRAC & FRACUNIT - 1 as ::core::ffi::c_int)
            as fixed_t;
        ystep = FixedDiv(
            y2 - y1,
            (x2 as ::core::ffi::c_int - x1 as ::core::ffi::c_int).wrapping_abs() as fixed_t,
        );
    } else {
        mapxstep = 0 as ::core::ffi::c_int;
        partial = FRACUNIT as fixed_t;
        ystep = (256 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    }
    yintercept = (y1 >> MAPBTOFRAC) + FixedMul(partial, ystep);
    if yt2 > yt1 {
        mapystep = 1 as ::core::ffi::c_int;
        partial = (FRACUNIT
            - (y1 as ::core::ffi::c_int >> MAPBTOFRAC & FRACUNIT - 1 as ::core::ffi::c_int))
            as fixed_t;
        xstep = FixedDiv(
            x2 - x1,
            (y2 as ::core::ffi::c_int - y1 as ::core::ffi::c_int).wrapping_abs() as fixed_t,
        );
    } else if yt2 < yt1 {
        mapystep = -(1 as ::core::ffi::c_int);
        partial = (y1 as ::core::ffi::c_int >> MAPBTOFRAC & FRACUNIT - 1 as ::core::ffi::c_int)
            as fixed_t;
        xstep = FixedDiv(
            x2 - x1,
            (y2 as ::core::ffi::c_int - y1 as ::core::ffi::c_int).wrapping_abs() as fixed_t,
        );
    } else {
        mapystep = 0 as ::core::ffi::c_int;
        partial = FRACUNIT as fixed_t;
        xstep = (256 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    }
    xintercept = (x1 >> MAPBTOFRAC) + FixedMul(partial, xstep);
    mapx = xt1 as ::core::ffi::c_int;
    mapy = yt1 as ::core::ffi::c_int;
    count = 0 as ::core::ffi::c_int;
    while count < 64 as ::core::ffi::c_int {
        if flags & PT_ADDLINES != 0 {
            if P_BlockLinesIterator(g, 
                mapx,
                mapy,
                Some(PIT_AddLineIntercepts as unsafe extern "C" fn(&mut GameState, *mut line_t) -> boolean),
            ) == 0
            {
                return false_0 as boolean;
            }
        }
        if flags & PT_ADDTHINGS != 0 {
            if P_BlockThingsIterator(g, 
                mapx,
                mapy,
                Some(PIT_AddThingIntercepts as unsafe extern "C" fn(&mut GameState, MobjRef) -> boolean),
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
    return P_TraverseIntercepts(g, trav as traverser_t, FRACUNIT);
}

pub struct PMaputlState {
    pub intercepts: [intercept_t; 189],
    pub intercept_p: *mut intercept_t,
    pub trace: divline_t,
    pub earlyout: boolean,
    pub ptflags: ::core::ffi::c_int,
}
impl PMaputlState {
    pub const fn new() -> Self {
        Self {
            intercepts: [intercept_t {
    frac: 0,
    isaline: 0,
    d: C2RustUnnamed_98e6d6ff {
        thing: MobjRef::NONE,
    },
}; 189],
            intercept_p: ::core::ptr::null::<intercept_t>() as *mut intercept_t,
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
