//! Line-of-sight checks (C: p_sight.c).
use crate::game::GameState;
use crate::i_system::I_Error;
use crate::types::LineRef;
use crate::types::SegRef;
use crate::types::*;
use crate::types::{SubsectorRef, VertexRef};
pub fn P_DivlineSide(x: Fixed, y: Fixed, node: divline_t) -> i32 {
    if node.dx == Fixed(0) {
        if x == node.x {
            return 2;
        }
        if x <= node.x {
            return (node.dy > Fixed(0)) as i32;
        }
        return (node.dy < Fixed(0)) as i32;
    }
    if node.dy == Fixed(0) {
        if x == node.y {
            return 2;
        }
        if y <= node.y {
            return (node.dx < Fixed(0)) as i32;
        }
        return (node.dx > Fixed(0)) as i32;
    }
    let dx: Fixed = x - node.x;
    let dy: Fixed = y - node.y;
    let left: Fixed = Fixed((node.dy >> FRACBITS) * (dx >> FRACBITS));
    let right: Fixed = Fixed((dy >> FRACBITS) * (node.dx >> FRACBITS));
    if right < left {
        return 0;
    }
    if left == right {
        return 2;
    }
    1
}
pub fn P_InterceptVector2(v2: divline_t, v1: divline_t) -> Fixed {
    let den: Fixed = (Fixed(v1.dy >> 8) * v2.dx) - (Fixed(v1.dx >> 8) * v2.dy);
    if den == Fixed(0) {
        return Fixed(0);
    }
    let num: Fixed = (Fixed((v1.x - v2.x) >> 8) * v1.dy) + (Fixed((v2.y - v1.y) >> 8) * v1.dx);
    let frac: Fixed = num / den;
    frac
}
pub fn P_CrossSubsector(g: &mut GameState, num: i32) -> bool {
    let mut seg: SegRef;
    let mut line: LineRef;
    let mut s1: i32;
    let mut s2: i32;
    let mut count: i32;

    let mut front: SectorRef;
    let mut back: SectorRef;
    let _opentop: Fixed = Fixed(0);
    let _openbottom: Fixed = Fixed(0);
    let mut divl: divline_t = divline_t {
        x: Fixed(0),
        y: Fixed(0),
        dx: Fixed(0),
        dy: Fixed(0),
    };
    let mut v1: VertexRef;
    let mut v2: VertexRef;
    let mut frac: Fixed;
    let mut slope: Fixed;
    if num >= g.p_setup.numsubsectors {
        {
            let __a0 = &::alloc::format!(
                "P_CrossSubsector: ss {} with numss = {}",
                num,
                g.p_setup.numsubsectors
            );
            I_Error(g, __a0);
        };
    }
    let sub: SubsectorRef = SubsectorRef(num as i64);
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
                            slope = (g.p_maputl.openbottom - g.p_sight.sightzstart) / frac;
                            if slope > g.p_sight.bottomslope {
                                g.p_sight.bottomslope = slope;
                            }
                        }
                        if front.get(&g.p_setup).ceilingheight != back.get(&g.p_setup).ceilingheight
                        {
                            slope = (g.p_maputl.opentop - g.p_sight.sightzstart) / frac;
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
    let mut side: i32;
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
    let s1: i32 = g.p_tick.mobj(t1).subsector.get(&g.p_setup).sector.0 as i32;
    let s2: i32 = g.p_tick.mobj(t2).subsector.get(&g.p_setup).sector.0 as i32;
    let pnum: i32 = s1 * g.p_setup.numsectors + s2;
    let bytenum: i32 = pnum >> 3;
    let bitnum: i32 = 1 << (pnum & 7);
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
        g.p_tick.mobj(t1).z + g.p_tick.mobj(t1).height - Fixed(g.p_tick.mobj(t1).height >> 2);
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
    pub sightzstart: Fixed,
    pub topslope: Fixed,
    pub bottomslope: Fixed,
    pub strace: divline_t,
    pub t2x: Fixed,
    pub t2y: Fixed,
    pub sightcounts: [i32; 2],
}
impl PSightState {
    pub const fn new() -> Self {
        Self {
            sightzstart: Fixed(0),
            topslope: Fixed(0),
            bottomslope: Fixed(0),
            strace: divline_t {
                x: Fixed(0),
                y: Fixed(0),
                dx: Fixed(0),
                dy: Fixed(0),
            },
            t2x: Fixed(0),
            t2y: Fixed(0),
            sightcounts: [0; 2],
        }
    }
}

impl Default for PSightState {
    fn default() -> Self {
        Self::new()
    }
}
