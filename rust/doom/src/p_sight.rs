#![forbid(unsafe_code)]
//! Line-of-sight checks (C: p_sight.c).
use crate::src::game::GameState;
use crate::src::i_system::I_Error;
use crate::src::m_fixed::{FixedDiv, FixedMul};
use crate::types::LineRef;
use crate::types::SegRef;
use crate::types::*;
use crate::types::{SubsectorRef, VertexRef};
pub fn P_DivlineSide(x: fixed_t, y: fixed_t, node: divline_t) -> i32 {
    let mut dx: fixed_t = 0;
    let mut dy: fixed_t = 0;
    let mut left: fixed_t = 0;
    let mut right: fixed_t = 0;
    if node.dx == 0 {
        if x == node.x {
            return 2;
        }
        if x <= node.x {
            return (node.dy > 0) as i32;
        }
        return (node.dy < 0) as i32;
    }
    if node.dy == 0 {
        if x == node.y {
            return 2;
        }
        if y <= node.y {
            return (node.dx < 0) as i32;
        }
        return (node.dx > 0) as i32;
    }
    dx = x - node.x;
    dy = y - node.y;
    left = (node.dy >> FRACBITS) * (dx >> FRACBITS);
    right = (dy >> FRACBITS) * (node.dx >> FRACBITS);
    if right < left {
        return 0;
    }
    if left == right {
        return 2;
    }
    1
}
pub fn P_InterceptVector2(v2: divline_t, v1: divline_t) -> fixed_t {
    let mut frac: fixed_t = 0;
    let mut num: fixed_t = 0;
    let mut den: fixed_t = 0;
    den = FixedMul(v1.dy >> 8, v2.dx) - FixedMul(v1.dx >> 8, v2.dy);
    if den == 0 {
        return 0 as fixed_t;
    }
    num = FixedMul((v1.x - v2.x) >> 8, v1.dy) + FixedMul((v2.y - v1.y) >> 8, v1.dx);
    frac = FixedDiv(num, den);
    frac
}
pub fn P_CrossSubsector(g: &mut GameState, num: i32) -> bool {
    let mut seg: SegRef = SegRef::NONE;
    let mut line: LineRef = LineRef::NONE;
    let mut s1: i32 = 0;
    let mut s2: i32 = 0;
    let mut count: i32 = 0;
    let mut sub: SubsectorRef = SubsectorRef::NONE;
    let mut front: SectorRef = SectorRef::NONE;
    let mut back: SectorRef = SectorRef::NONE;
    let _opentop: fixed_t = 0;
    let _openbottom: fixed_t = 0;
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
        {
            let __a0 = &::std::format!(
                "P_CrossSubsector: ss {} with numss = {}",
                num,
                g.p_setup.numsubsectors
            );
            I_Error(g, __a0);
        };
    }
    sub = SubsectorRef(num as i64);
    count = sub.get(&g.p_setup).numlines as i32;
    seg = SegRef(((sub.get(&g.p_setup).firstline) as usize) as i64);
    while count != 0 {
        line = seg.get(&g.p_setup).linedef;
        if line.get(&g.p_setup).validcount != g.r_main.validcount {
            line.get_mut(&mut g.p_setup).validcount = g.r_main.validcount;
            v1 = line.get(&g.p_setup).v1;
            v2 = line.get(&g.p_setup).v2;
            s1 = P_DivlineSide(v1.get(&g.p_setup).x, v1.get(&g.p_setup).y, g.p_sight.strace);
            s2 = P_DivlineSide(v2.get(&g.p_setup).x, v2.get(&g.p_setup).y, g.p_sight.strace);
            if s1 != s2 {
                divl.x = v1.get(&g.p_setup).x;
                divl.y = v1.get(&g.p_setup).y;
                divl.dx = v2.get(&g.p_setup).x - v1.get(&g.p_setup).x;
                divl.dy = v2.get(&g.p_setup).y - v1.get(&g.p_setup).y;
                s1 = P_DivlineSide(g.p_sight.strace.x, g.p_sight.strace.y, divl);
                s2 = P_DivlineSide(g.p_sight.t2x, g.p_sight.t2y, divl);
                if s1 != s2 {
                    if line.get(&g.p_setup).backsector.is_none() {
                        return false;
                    }
                    if line.get(&g.p_setup).flags as i32 & ML_TWOSIDED == 0 {
                        return false;
                    }
                    front = seg.get(&g.p_setup).frontsector;
                    back = seg.get(&g.p_setup).backsector;
                    if !(front.get(&g.p_setup).floorheight == back.get(&g.p_setup).floorheight
                        && front.get(&g.p_setup).ceilingheight
                            == back.get(&g.p_setup).ceilingheight)
                    {
                        if front.get(&g.p_setup).ceilingheight < back.get(&g.p_setup).ceilingheight
                        {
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
                            return false;
                        }
                        frac = P_InterceptVector2(g.p_sight.strace, divl);
                        if front.get(&g.p_setup).floorheight != back.get(&g.p_setup).floorheight {
                            slope = FixedDiv(g.p_maputl.openbottom - g.p_sight.sightzstart, frac);
                            if slope > g.p_sight.bottomslope {
                                g.p_sight.bottomslope = slope;
                            }
                        }
                        if front.get(&g.p_setup).ceilingheight != back.get(&g.p_setup).ceilingheight
                        {
                            slope = FixedDiv(g.p_maputl.opentop - g.p_sight.sightzstart, frac);
                            if slope < g.p_sight.topslope {
                                g.p_sight.topslope = slope;
                            }
                        }
                        if g.p_sight.topslope <= g.p_sight.bottomslope {
                            return false;
                        }
                    }
                }
            }
        }
        seg = SegRef(seg.0 + 1);
        count -= 1;
    }
    true
}
pub fn P_CrossBSPNode(g: &mut GameState, bspnum: i32) -> bool {
    let mut side: i32 = 0;
    if bspnum & NF_SUBSECTOR != 0 {
        if bspnum == -1 {
            return P_CrossSubsector(g, 0);
        } else {
            return P_CrossSubsector(g, bspnum & !NF_SUBSECTOR);
        }
    }
    let bsp: node_t = g.p_setup.nodes[bspnum as usize];
    side = P_DivlineSide(
        g.p_sight.strace.x,
        g.p_sight.strace.y,
        divline_t {
            x: bsp.x,
            y: bsp.y,
            dx: bsp.dx,
            dy: bsp.dy,
        },
    );
    if side == 2 {
        side = 0;
    }
    if !P_CrossBSPNode(g, bsp.children[side as usize] as i32) {
        return false;
    }
    if side
        == P_DivlineSide(
            g.p_sight.t2x,
            g.p_sight.t2y,
            divline_t {
                x: bsp.x,
                y: bsp.y,
                dx: bsp.dx,
                dy: bsp.dy,
            },
        )
    {
        return true;
    }
    P_CrossBSPNode(g, bsp.children[(side ^ 1) as usize] as i32)
}
pub fn P_CheckSight(g: &mut GameState, t1: MobjRef, t2: MobjRef) -> bool {
    let mut s1: i32 = 0;
    let mut s2: i32 = 0;
    let mut pnum: i32 = 0;
    let mut bytenum: i32 = 0;
    let mut bitnum: i32 = 0;
    s1 = g.p_tick.mobj(t1).subsector.get(&g.p_setup).sector.0 as i32;
    s2 = g.p_tick.mobj(t2).subsector.get(&g.p_setup).sector.0 as i32;
    pnum = s1 * g.p_setup.numsectors + s2;
    bytenum = pnum >> 3;
    bitnum = 1 << (pnum & 7);
    if g.p_setup
        .rejectmatrix
        .get(bytenum as usize)
        .copied()
        .unwrap_or(0) as i32
        & bitnum
        != 0
    {
        g.p_sight.sightcounts[0_usize] += 1;
        return false;
    }
    g.p_sight.sightcounts[1_usize] += 1;
    g.r_main.validcount += 1;
    g.p_sight.sightzstart =
        g.p_tick.mobj(t1).z + g.p_tick.mobj(t1).height - (g.p_tick.mobj(t1).height >> 2);
    g.p_sight.topslope = g.p_tick.mobj(t2).z + g.p_tick.mobj(t2).height - g.p_sight.sightzstart;
    g.p_sight.bottomslope = g.p_tick.mobj(t2).z - g.p_sight.sightzstart;
    g.p_sight.strace.x = g.p_tick.mobj(t1).x;
    g.p_sight.strace.y = g.p_tick.mobj(t1).y;
    g.p_sight.t2x = g.p_tick.mobj(t2).x;
    g.p_sight.t2y = g.p_tick.mobj(t2).y;
    g.p_sight.strace.dx = g.p_tick.mobj(t2).x - g.p_tick.mobj(t1).x;
    g.p_sight.strace.dy = g.p_tick.mobj(t2).y - g.p_tick.mobj(t1).y;
    {
        let __a0 = g.p_setup.numnodes - 1;
        P_CrossBSPNode(g, __a0)
    }
}

pub struct PSightState {
    pub sightzstart: fixed_t,
    pub topslope: fixed_t,
    pub bottomslope: fixed_t,
    pub strace: divline_t,
    pub t2x: fixed_t,
    pub t2y: fixed_t,
    pub sightcounts: [i32; 2],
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
