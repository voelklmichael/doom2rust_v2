#![forbid(unsafe_code)]
//! BSP traversal and wall/sector clipping for rendering (C: r_bsp.c).
use crate::src::game::GameState;
use crate::src::i_system::I_Error;
use crate::src::r_main::{R_PointOnSide, R_PointToAngle};
use crate::src::r_plane::{R_FindPlane, NOPLANE};
use crate::src::r_segs::R_StoreWallRange;
use crate::src::r_things::R_AddSprites;
use crate::types::SegRef;
use crate::types::*;
use crate::types::{SideRef, SubsectorRef};
pub fn R_ClearDrawSegs(g: &mut GameState) {
    g.r_bsp.ds_p = 0;
}
pub fn R_ClipSolidWallSegment(g: &mut GameState, first: i32, last: i32) {
    let mut start = 0usize;
    while g.r_bsp.solidsegs[start].last < first - 1 {
        start += 1;
    }
    if first < g.r_bsp.solidsegs[start].first {
        if last < g.r_bsp.solidsegs[start].first - 1 {
            R_StoreWallRange(g, first, last);
            let mut next = g.r_bsp.newend;
            g.r_bsp.newend += 1;
            while next != start {
                g.r_bsp.solidsegs[next] = g.r_bsp.solidsegs[next - 1];
                next -= 1;
            }
            g.r_bsp.solidsegs[next].first = first;
            g.r_bsp.solidsegs[next].last = last;
            return;
        }
        let f = g.r_bsp.solidsegs[start].first - 1;
        R_StoreWallRange(g, first, f);
        g.r_bsp.solidsegs[start].first = first;
    }
    if last <= g.r_bsp.solidsegs[start].last {
        return;
    }
    let mut next = start;
    let mut merged = false;
    while last >= g.r_bsp.solidsegs[next + 1].first - 1 {
        let (a, b) = (
            g.r_bsp.solidsegs[next].last + 1,
            g.r_bsp.solidsegs[next + 1].first - 1,
        );
        R_StoreWallRange(g, a, b);
        next += 1;
        if last <= g.r_bsp.solidsegs[next].last {
            g.r_bsp.solidsegs[start].last = g.r_bsp.solidsegs[next].last;
            merged = true;
            break;
        }
    }
    if !merged {
        let a = g.r_bsp.solidsegs[next].last + 1;
        R_StoreWallRange(g, a, last);
        g.r_bsp.solidsegs[start].last = last;
    }
    if next == start {
        return;
    }
    loop {
        let cur = next;
        next += 1;
        if cur == g.r_bsp.newend {
            break;
        }
        start += 1;
        g.r_bsp.solidsegs[start] = g.r_bsp.solidsegs[next];
    }
    g.r_bsp.newend = start + 1;
}
pub fn R_ClipPassWallSegment(g: &mut GameState, first: i32, last: i32) {
    let mut start = 0usize;
    while g.r_bsp.solidsegs[start].last < first - 1 {
        start += 1;
    }
    if first < g.r_bsp.solidsegs[start].first {
        if last < g.r_bsp.solidsegs[start].first - 1 {
            R_StoreWallRange(g, first, last);
            return;
        }
        let f = g.r_bsp.solidsegs[start].first - 1;
        R_StoreWallRange(g, first, f);
    }
    if last <= g.r_bsp.solidsegs[start].last {
        return;
    }
    while last >= g.r_bsp.solidsegs[start + 1].first - 1 {
        let (a, b) = (
            g.r_bsp.solidsegs[start].last + 1,
            g.r_bsp.solidsegs[start + 1].first - 1,
        );
        R_StoreWallRange(g, a, b);
        start += 1;
        if last <= g.r_bsp.solidsegs[start].last {
            return;
        }
    }
    let a = g.r_bsp.solidsegs[start].last + 1;
    R_StoreWallRange(g, a, last);
}
pub fn R_ClearClipSegs(g: &mut GameState) {
    g.r_bsp.solidsegs[0_usize].first = -0x7fffffff_i32;
    g.r_bsp.solidsegs[0_usize].last = -1;
    g.r_bsp.solidsegs[1_usize].first = g.r_draw.viewwidth;
    g.r_bsp.solidsegs[1_usize].last = 0x7fffffff_i32;
    g.r_bsp.newend = 2;
}
pub fn R_AddLine(g: &mut GameState, line: SegRef) {
    let mut x1: i32 = 0;
    let mut x2: i32 = 0;
    let mut angle1: angle_t = 0;
    let mut angle2: angle_t = 0;
    let mut span: angle_t = 0;
    let mut tspan: angle_t = 0;
    g.r_bsp.curline = line;
    angle1 = R_PointToAngle(
        g,
        line.get(&g.p_setup).v1.get(&g.p_setup).x,
        line.get(&g.p_setup).v1.get(&g.p_setup).y,
    );
    angle2 = R_PointToAngle(
        g,
        line.get(&g.p_setup).v2.get(&g.p_setup).x,
        line.get(&g.p_setup).v2.get(&g.p_setup).y,
    );
    span = angle1.wrapping_sub(angle2);
    if span >= ANG180 {
        return;
    }
    g.r_segs.rw_angle1 = angle1 as i32;
    angle1 = angle1.wrapping_sub(g.r_main.viewangle);
    angle2 = angle2.wrapping_sub(g.r_main.viewangle);
    tspan = angle1.wrapping_add(g.r_main.clipangle);
    if tspan > (2 as angle_t).wrapping_mul(g.r_main.clipangle) {
        tspan = tspan.wrapping_sub((2 as angle_t).wrapping_mul(g.r_main.clipangle));
        if tspan >= span {
            return;
        }
        angle1 = g.r_main.clipangle;
    }
    tspan = g.r_main.clipangle.wrapping_sub(angle2);
    if tspan > (2 as angle_t).wrapping_mul(g.r_main.clipangle) {
        tspan = tspan.wrapping_sub((2 as angle_t).wrapping_mul(g.r_main.clipangle));
        if tspan >= span {
            return;
        }
        angle2 = g.r_main.clipangle.wrapping_neg();
    }
    angle1 = angle1.wrapping_add(ANG90 as angle_t) >> ANGLETOFINESHIFT;
    angle2 = angle2.wrapping_add(ANG90 as angle_t) >> ANGLETOFINESHIFT;
    x1 = g.r_main.viewangletox[angle1 as usize];
    x2 = g.r_main.viewangletox[angle2 as usize];
    if x1 == x2 {
        return;
    }
    g.r_bsp.backsector = line.get(&g.p_setup).backsector;
    if !g.r_bsp.backsector.is_none()
        && !(g.r_bsp.backsector.get(&g.p_setup).ceilingheight
            <= g.r_bsp.frontsector.get(&g.p_setup).floorheight
            || g.r_bsp.backsector.get(&g.p_setup).floorheight
                >= g.r_bsp.frontsector.get(&g.p_setup).ceilingheight)
    {
        if !(g.r_bsp.backsector.get(&g.p_setup).ceilingheight
            != g.r_bsp.frontsector.get(&g.p_setup).ceilingheight
            || g.r_bsp.backsector.get(&g.p_setup).floorheight
                != g.r_bsp.frontsector.get(&g.p_setup).floorheight)
            && g.r_bsp.backsector.get(&g.p_setup).ceilingpic as i32
                == g.r_bsp.frontsector.get(&g.p_setup).ceilingpic as i32
            && g.r_bsp.backsector.get(&g.p_setup).floorpic as i32
                == g.r_bsp.frontsector.get(&g.p_setup).floorpic as i32
            && g.r_bsp.backsector.get(&g.p_setup).lightlevel as i32
                == g.r_bsp.frontsector.get(&g.p_setup).lightlevel as i32
            && (g.r_bsp.curline.get(&g.p_setup).sidedef)
                .get(&g.p_setup)
                .midtexture as i32
                == 0
        {
            return;
        }
        R_ClipPassWallSegment(g, x1, x2 - 1);
        return;
    }
    R_ClipSolidWallSegment(g, x1, x2 - 1);
}
pub fn R_CheckBBox(g: &mut GameState, bspcoord: [fixed_t; 4]) -> bool {
    let mut boxx: i32 = 0;
    let mut boxy: i32 = 0;
    let mut boxpos: i32 = 0;
    let mut x1: fixed_t = 0;
    let mut y1: fixed_t = 0;
    let mut x2: fixed_t = 0;
    let mut y2: fixed_t = 0;
    let mut angle1: angle_t = 0;
    let mut angle2: angle_t = 0;
    let mut span: angle_t = 0;
    let mut tspan: angle_t = 0;
    let mut start: usize;
    let mut sx1: i32 = 0;
    let mut sx2: i32 = 0;
    if g.r_main.viewx <= bspcoord[(BOXLEFT as i32) as usize] {
        boxx = 0;
    } else if g.r_main.viewx < bspcoord[(BOXRIGHT as i32) as usize] {
        boxx = 1;
    } else {
        boxx = 2;
    }
    if g.r_main.viewy >= bspcoord[(BOXTOP as i32) as usize] {
        boxy = 0;
    } else if g.r_main.viewy > bspcoord[(BOXBOTTOM as i32) as usize] {
        boxy = 1;
    } else {
        boxy = 2;
    }
    boxpos = (boxy << 2) + boxx;
    if boxpos == 5 {
        return true;
    }
    x1 = bspcoord[(g.r_bsp.checkcoord[boxpos as usize][0_usize]) as usize];
    y1 = bspcoord[(g.r_bsp.checkcoord[boxpos as usize][1_usize]) as usize];
    x2 = bspcoord[(g.r_bsp.checkcoord[boxpos as usize][2_usize]) as usize];
    y2 = bspcoord[(g.r_bsp.checkcoord[boxpos as usize][3_usize]) as usize];
    angle1 = R_PointToAngle(g, x1, y1).wrapping_sub(g.r_main.viewangle);
    angle2 = R_PointToAngle(g, x2, y2).wrapping_sub(g.r_main.viewangle);
    span = angle1.wrapping_sub(angle2);
    if span >= ANG180 {
        return true;
    }
    tspan = angle1.wrapping_add(g.r_main.clipangle);
    if tspan > (2 as angle_t).wrapping_mul(g.r_main.clipangle) {
        tspan = tspan.wrapping_sub((2 as angle_t).wrapping_mul(g.r_main.clipangle));
        if tspan >= span {
            return false;
        }
        angle1 = g.r_main.clipangle;
    }
    tspan = g.r_main.clipangle.wrapping_sub(angle2);
    if tspan > (2 as angle_t).wrapping_mul(g.r_main.clipangle) {
        tspan = tspan.wrapping_sub((2 as angle_t).wrapping_mul(g.r_main.clipangle));
        if tspan >= span {
            return false;
        }
        angle2 = g.r_main.clipangle.wrapping_neg();
    }
    angle1 = angle1.wrapping_add(ANG90 as angle_t) >> ANGLETOFINESHIFT;
    angle2 = angle2.wrapping_add(ANG90 as angle_t) >> ANGLETOFINESHIFT;
    sx1 = g.r_main.viewangletox[angle1 as usize];
    sx2 = g.r_main.viewangletox[angle2 as usize];
    if sx1 == sx2 {
        return false;
    }
    sx2 -= 1;
    start = 0;
    while g.r_bsp.solidsegs[start].last < sx2 {
        start += 1;
    }
    if sx1 >= g.r_bsp.solidsegs[start].first && sx2 <= g.r_bsp.solidsegs[start].last {
        return false;
    }
    true
}
pub fn R_Subsector(g: &mut GameState, num: i32) {
    let mut count: i32 = 0;
    let mut line: SegRef = SegRef::NONE;
    let mut sub: SubsectorRef = SubsectorRef::NONE;
    if num >= g.p_setup.numsubsectors {
        {
            let __a0 = &::std::format!(
                "R_Subsector: ss {} with numss = {}",
                num,
                g.p_setup.numsubsectors
            );
            I_Error(g, __a0);
        };
    }
    g.r_main.sscount += 1;
    sub = SubsectorRef(num as i64);
    g.r_bsp.frontsector = sub.get(&g.p_setup).sector;
    count = sub.get(&g.p_setup).numlines as i32;
    line = SegRef(((sub.get(&g.p_setup).firstline) as usize) as i64);
    if g.r_bsp.frontsector.get(&g.p_setup).floorheight < g.r_main.viewz {
        g.r_plane.floorplane = {
            let __a0 = g.r_bsp.frontsector.get(&g.p_setup).floorheight;
            let __a1 = g.r_bsp.frontsector.get(&g.p_setup).floorpic as i32;
            let __a2 = g.r_bsp.frontsector.get(&g.p_setup).lightlevel as i32;
            R_FindPlane(g, __a0, __a1, __a2)
        };
    } else {
        g.r_plane.floorplane = NOPLANE;
    }
    if g.r_bsp.frontsector.get(&g.p_setup).ceilingheight > g.r_main.viewz
        || g.r_bsp.frontsector.get(&g.p_setup).ceilingpic as i32 == g.r_sky.skyflatnum
    {
        g.r_plane.ceilingplane = {
            let __a0 = g.r_bsp.frontsector.get(&g.p_setup).ceilingheight;
            let __a1 = g.r_bsp.frontsector.get(&g.p_setup).ceilingpic as i32;
            let __a2 = g.r_bsp.frontsector.get(&g.p_setup).lightlevel as i32;
            R_FindPlane(g, __a0, __a1, __a2)
        };
    } else {
        g.r_plane.ceilingplane = NOPLANE;
    }
    {
        let __a0 = g.r_bsp.frontsector;
        R_AddSprites(g, __a0);
    };
    loop {
        let fresh1 = count;
        count -= 1;
        if fresh1 == 0 {
            break;
        }
        R_AddLine(g, line);
        line = SegRef(line.0 + 1);
    }
}
pub fn R_RenderBSPNode(g: &mut GameState, bspnum: i32) {
    if bspnum & NF_SUBSECTOR != 0 {
        if bspnum == -1 {
            R_Subsector(g, 0);
        } else {
            R_Subsector(g, bspnum & !NF_SUBSECTOR);
        }
        return;
    }
    let bsp = g.p_setup.nodes[bspnum as usize];
    let side = R_PointOnSide(g.r_main.viewx, g.r_main.viewy, &bsp);
    R_RenderBSPNode(g, bsp.children[side as usize] as i32);
    if R_CheckBBox(g, bsp.bbox[(side ^ 1) as usize]) {
        R_RenderBSPNode(g, bsp.children[(side ^ 1) as usize] as i32);
    }
}

pub struct RBspState {
    pub sidedef: SideRef,
    pub linedef: LineRef,
    pub frontsector: SectorRef,
    pub backsector: SectorRef,
    pub drawsegs: [drawseg_t; 256],
    pub ds_p: usize,
    pub newend: usize,
    pub solidsegs: [cliprange_t; 32],
    pub checkcoord: [[i32; 4]; 12],
    pub curline: SegRef,
}
impl RBspState {
    pub const fn new() -> Self {
        Self {
            sidedef: SideRef::NONE,
            linedef: LineRef::NONE,
            frontsector: SectorRef::NONE,
            backsector: SectorRef::NONE,
            drawsegs: [drawseg_s {
                curline: SegRef::NONE,
                x1: 0,
                x2: 0,
                scale1: 0,
                scale2: 0,
                scalestep: 0,
                silhouette: 0,
                bsilheight: 0,
                tsilheight: 0,
                sprtopclip: crate::src::r_plane::CLIP_NULL,
                sprbottomclip: crate::src::r_plane::CLIP_NULL,
                maskedtexturecol: crate::src::r_plane::CLIP_NULL,
            }; 256],
            ds_p: 0,
            newend: 0,
            solidsegs: [cliprange_t { first: 0, last: 0 }; 32],
            checkcoord: [
                [3, 0, 2, 1],
                [3, 0, 2, 0],
                [3, 1, 2, 0],
                [0; 4],
                [2, 0, 2, 1],
                [0, 0, 0, 0],
                [3, 1, 3, 0],
                [0; 4],
                [2, 0, 3, 1],
                [2, 1, 3, 1],
                [2, 1, 3, 0],
                [0; 4],
            ],
            curline: SegRef::NONE,
        }
    }
}
