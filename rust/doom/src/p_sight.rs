use crate::types::SegRef;
use crate::types::{VertexRef, SideRef, SubsectorRef};
use crate::types::LineRef;
use crate::types::*;
use crate::src::i_system::{I_Error};
use crate::src::m_fixed::{FixedDiv, FixedMul};
use crate::src::game::{GameState};
#[no_mangle]
pub unsafe extern "C" fn P_DivlineSide(
    mut x: fixed_t,
    mut y: fixed_t,
    mut node: *mut divline_t,
) -> ::core::ffi::c_int {
    let mut dx: fixed_t = 0;
    let mut dy: fixed_t = 0;
    let mut left: fixed_t = 0;
    let mut right: fixed_t = 0;
    if (*node).dx == 0 {
        if x == (*node).x {
            return 2 as ::core::ffi::c_int;
        }
        if x <= (*node).x {
            return ((*node).dy > 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
        }
        return ((*node).dy < 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    }
    if (*node).dy == 0 {
        if x == (*node).y {
            return 2 as ::core::ffi::c_int;
        }
        if y <= (*node).y {
            return ((*node).dx < 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
        }
        return ((*node).dx > 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    }
    dx = x - (*node).x;
    dy = y - (*node).y;
    left = ((*node).dy >> FRACBITS) * (dx >> FRACBITS);
    right = (dy >> FRACBITS) * ((*node).dx >> FRACBITS);
    if right < left {
        return 0 as ::core::ffi::c_int;
    }
    if left == right {
        return 2 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn P_InterceptVector2(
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
pub unsafe extern "C" fn P_CrossSubsector(g: &mut GameState, mut num: ::core::ffi::c_int) -> boolean {
    let mut seg: SegRef = SegRef::NONE;
    let mut line: LineRef = LineRef::NONE;
    let mut s1: ::core::ffi::c_int = 0;
    let mut s2: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut sub: SubsectorRef = SubsectorRef::NONE;
    let mut front: SectorRef = SectorRef::NONE;
    let mut back: SectorRef = SectorRef::NONE;
    let mut opentop: fixed_t = 0;
    let mut openbottom: fixed_t = 0;
    let mut divl: divline_t = divline_t {
        x: 0,
        y: 0,
        dx: 0,
        dy: 0,
    };
    let mut v1: VertexRef = VertexRef::NONE;
    let mut v2: VertexRef = VertexRef::NONE;
    let mut frac: fixed_t = 0;
    let mut slope: fixed_t = 0;
    if num >= g.p_setup.numsubsectors {
        { let __a0 = &::std::format!("P_CrossSubsector: ss {} with numss = {}", num, g.p_setup.numsubsectors); I_Error(g, __a0); };
    }
    sub = SubsectorRef(num as i64);
    count = sub.get(&g.p_setup).numlines as ::core::ffi::c_int;
    seg = SegRef::of(&g.p_setup, (g.p_setup.segs.as_ptr() as *mut seg_t).offset(sub.get(&g.p_setup).firstline as isize) as *mut seg_t);
    while count != 0 {
        line = seg.get(&g.p_setup).linedef;
        if !(line.get(&g.p_setup).validcount == g.r_main.validcount) {
            line.get_mut(&mut g.p_setup).validcount = g.r_main.validcount;
            v1 = line.get(&g.p_setup).v1;
            v2 = line.get(&g.p_setup).v2;
            s1 = P_DivlineSide(v1.get(&g.p_setup).x, v1.get(&g.p_setup).y, &raw mut g.p_sight.strace);
            s2 = P_DivlineSide(v2.get(&g.p_setup).x, v2.get(&g.p_setup).y, &raw mut g.p_sight.strace);
            if !(s1 == s2) {
                divl.x = v1.get(&g.p_setup).x;
                divl.y = v1.get(&g.p_setup).y;
                divl.dx = v2.get(&g.p_setup).x - v1.get(&g.p_setup).x;
                divl.dy = v2.get(&g.p_setup).y - v1.get(&g.p_setup).y;
                s1 = P_DivlineSide(g.p_sight.strace.x, g.p_sight.strace.y, &raw mut divl);
                s2 = P_DivlineSide(g.p_sight.t2x, g.p_sight.t2y, &raw mut divl);
                if !(s1 == s2) {
                    if line.get(&g.p_setup).backsector.is_none() {
                        return false_0 as boolean;
                    }
                    if line.get(&g.p_setup).flags as ::core::ffi::c_int & ML_TWOSIDED == 0 {
                        return false_0 as boolean;
                    }
                    front = seg.get(&g.p_setup).frontsector;
                    back = seg.get(&g.p_setup).backsector;
                    if !(front.get(&g.p_setup).floorheight == back.get(&g.p_setup).floorheight
                        && front.get(&g.p_setup).ceilingheight == back.get(&g.p_setup).ceilingheight)
                    {
                        if front.get(&g.p_setup).ceilingheight < back.get(&g.p_setup).ceilingheight {
                            g.p_maputl.opentop = front.get(&g.p_setup).ceilingheight;
                        } else {
                            g.p_maputl.opentop = back.get(&g.p_setup).ceilingheight;
                        }
                        if front.get(&g.p_setup).floorheight > back.get(&g.p_setup).floorheight {
                            g.p_maputl.openbottom = front.get(&g.p_setup).floorheight;
                        } else {
                            g.p_maputl.openbottom = back.get(&g.p_setup).floorheight;
                        }
                        if g.p_maputl.openbottom >= g.p_maputl.opentop {
                            return false_0 as boolean;
                        }
                        frac = P_InterceptVector2(&raw mut g.p_sight.strace, &raw mut divl);
                        if front.get(&g.p_setup).floorheight != back.get(&g.p_setup).floorheight {
                            slope = FixedDiv(g.p_maputl.openbottom - g.p_sight.sightzstart, frac);
                            if slope > g.p_sight.bottomslope {
                                g.p_sight.bottomslope = slope;
                            }
                        }
                        if front.get(&g.p_setup).ceilingheight != back.get(&g.p_setup).ceilingheight {
                            slope = FixedDiv(g.p_maputl.opentop - g.p_sight.sightzstart, frac);
                            if slope < g.p_sight.topslope {
                                g.p_sight.topslope = slope;
                            }
                        }
                        if g.p_sight.topslope <= g.p_sight.bottomslope {
                            return false_0 as boolean;
                        }
                    }
                }
            }
        }
        seg = SegRef(seg.0 + 1);
        count -= 1;
    }
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_CrossBSPNode(g: &mut GameState, mut bspnum: ::core::ffi::c_int) -> boolean {
    let mut bsp: *mut node_t = ::core::ptr::null_mut::<node_t>();
    let mut side: ::core::ffi::c_int = 0;
    if bspnum & NF_SUBSECTOR != 0 {
        if bspnum == -(1 as ::core::ffi::c_int) {
            return P_CrossSubsector(g, 0 as ::core::ffi::c_int);
        } else {
            return P_CrossSubsector(g, bspnum & !NF_SUBSECTOR);
        }
    }
    bsp = (g.p_setup.nodes.as_ptr() as *mut node_t).offset(bspnum as isize) as *mut node_t;
    side = P_DivlineSide(g.p_sight.strace.x, g.p_sight.strace.y, bsp as *mut divline_t);
    if side == 2 as ::core::ffi::c_int {
        side = 0 as ::core::ffi::c_int;
    }
    if P_CrossBSPNode(g, (*bsp).children[side as usize] as ::core::ffi::c_int) == 0 {
        return false_0 as boolean;
    }
    if side == P_DivlineSide(g.p_sight.t2x, g.p_sight.t2y, bsp as *mut divline_t) {
        return true_0 as boolean;
    }
    return P_CrossBSPNode(g, 
        (*bsp).children[(side ^ 1 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn P_CheckSight(g: &mut GameState, t1: MobjRef, t2: MobjRef) -> boolean {
    let mut s1: ::core::ffi::c_int = 0;
    let mut s2: ::core::ffi::c_int = 0;
    let mut pnum: ::core::ffi::c_int = 0;
    let mut bytenum: ::core::ffi::c_int = 0;
    let mut bitnum: ::core::ffi::c_int = 0;
    s1 =
        (g.p_tick.mobj(t1).subsector).get(&g.p_setup).sector.ptr(&g.p_setup).offset_from((g.p_setup.sectors.as_ptr() as *mut sector_t)) as ::core::ffi::c_long as ::core::ffi::c_int;
    s2 =
        (g.p_tick.mobj(t2).subsector).get(&g.p_setup).sector.ptr(&g.p_setup).offset_from((g.p_setup.sectors.as_ptr() as *mut sector_t)) as ::core::ffi::c_long as ::core::ffi::c_int;
    pnum = s1 * g.p_setup.numsectors + s2;
    bytenum = pnum >> 3 as ::core::ffi::c_int;
    bitnum = (1 as ::core::ffi::c_int) << (pnum & 7 as ::core::ffi::c_int);
    if *g.p_setup.rejectmatrix.offset(bytenum as isize) as ::core::ffi::c_int & bitnum != 0 {
        g.p_sight.sightcounts[0 as ::core::ffi::c_int as usize] += 1;
        return false_0 as boolean;
    }
    g.p_sight.sightcounts[1 as ::core::ffi::c_int as usize] += 1;
    g.r_main.validcount += 1;
    g.p_sight.sightzstart = g.p_tick.mobj(t1).z + g.p_tick.mobj(t1).height - (g.p_tick.mobj(t1).height >> 2 as ::core::ffi::c_int);
    g.p_sight.topslope = g.p_tick.mobj(t2).z + g.p_tick.mobj(t2).height - g.p_sight.sightzstart;
    g.p_sight.bottomslope = g.p_tick.mobj(t2).z - g.p_sight.sightzstart;
    g.p_sight.strace.x = g.p_tick.mobj(t1).x;
    g.p_sight.strace.y = g.p_tick.mobj(t1).y;
    g.p_sight.t2x = g.p_tick.mobj(t2).x;
    g.p_sight.t2y = g.p_tick.mobj(t2).y;
    g.p_sight.strace.dx = g.p_tick.mobj(t2).x - g.p_tick.mobj(t1).x;
    g.p_sight.strace.dy = g.p_tick.mobj(t2).y - g.p_tick.mobj(t1).y;
    return { let __a0 = g.p_setup.numnodes - 1 as ::core::ffi::c_int; P_CrossBSPNode(g, __a0) };
}

pub struct PSightState {
    pub sightzstart: fixed_t,
    pub topslope: fixed_t,
    pub bottomslope: fixed_t,
    pub strace: divline_t,
    pub t2x: fixed_t,
    pub t2y: fixed_t,
    pub sightcounts: [::core::ffi::c_int; 2],
}
impl PSightState {
    pub const fn new() -> Self {
        Self {
            sightzstart: 0,
            topslope: 0,
            bottomslope: 0,
            strace: divline_t {
    x: 0,
    y: 0,
    dx: 0,
    dy: 0,
},
            t2x: 0,
            t2y: 0,
            sightcounts: [0; 2],
        }
    }
}
