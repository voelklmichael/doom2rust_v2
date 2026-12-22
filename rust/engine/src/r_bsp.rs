//! BSP traversal and wall/sector clipping for rendering (C: r_bsp.c).
use crate::game::GameState;
use crate::i_system::I_Error;
use crate::r_main::{R_PointOnSide, R_PointToAngle};
use crate::r_plane::{R_FindPlane, NOPLANE};
use crate::r_segs::R_StoreWallRange;
use crate::r_things::R_AddSprites;
use crate::types::SegRef;
use crate::types::*;
use crate::types::{SideRef, SubsectorRef};
pub fn R_ClearDrawSegs(g: &mut GameState) {
    g.renderer.bsp.ds_p = 0;
}
pub fn R_ClipSolidWallSegment(g: &mut GameState, angle1: Angle, first: i32, last: i32) {
    let mut start = 0usize;
    while g.renderer.bsp.solidsegs[start].last < first - 1 {
        start += 1;
    }
    if first < g.renderer.bsp.solidsegs[start].first {
        if last < g.renderer.bsp.solidsegs[start].first - 1 {
            R_StoreWallRange(g, angle1, first, last);
            let mut next = g.renderer.bsp.newend;
            g.renderer.bsp.newend += 1;
            while next != start {
                g.renderer.bsp.solidsegs[next] = g.renderer.bsp.solidsegs[next - 1];
                next -= 1;
            }
            g.renderer.bsp.solidsegs[next].first = first;
            g.renderer.bsp.solidsegs[next].last = last;
            return;
        }
        let f = g.renderer.bsp.solidsegs[start].first - 1;
        R_StoreWallRange(g, angle1, first, f);
        g.renderer.bsp.solidsegs[start].first = first;
    }
    if last <= g.renderer.bsp.solidsegs[start].last {
        return;
    }
    let mut next = start;
    let mut merged = false;
    while last >= g.renderer.bsp.solidsegs[next + 1].first - 1 {
        let (a, b) = (
            g.renderer.bsp.solidsegs[next].last + 1,
            g.renderer.bsp.solidsegs[next + 1].first - 1,
        );
        R_StoreWallRange(g, angle1, a, b);
        next += 1;
        if last <= g.renderer.bsp.solidsegs[next].last {
            g.renderer.bsp.solidsegs[start].last = g.renderer.bsp.solidsegs[next].last;
            merged = true;
            break;
        }
    }
    if !merged {
        let a = g.renderer.bsp.solidsegs[next].last + 1;
        R_StoreWallRange(g, angle1, a, last);
        g.renderer.bsp.solidsegs[start].last = last;
    }
    if next == start {
        return;
    }
    loop {
        let cur = next;
        next += 1;
        if cur == g.renderer.bsp.newend {
            break;
        }
        start += 1;
        g.renderer.bsp.solidsegs[start] = g.renderer.bsp.solidsegs[next];
    }
    g.renderer.bsp.newend = start + 1;
}
pub fn R_ClipPassWallSegment(g: &mut GameState, angle1: Angle, first: i32, last: i32) {
    let mut start = 0usize;
    while g.renderer.bsp.solidsegs[start].last < first - 1 {
        start += 1;
    }
    if first < g.renderer.bsp.solidsegs[start].first {
        if last < g.renderer.bsp.solidsegs[start].first - 1 {
            R_StoreWallRange(g, angle1, first, last);
            return;
        }
        let f = g.renderer.bsp.solidsegs[start].first - 1;
        R_StoreWallRange(g, angle1, first, f);
    }
    if last <= g.renderer.bsp.solidsegs[start].last {
        return;
    }
    while last >= g.renderer.bsp.solidsegs[start + 1].first - 1 {
        let (a, b) = (
            g.renderer.bsp.solidsegs[start].last + 1,
            g.renderer.bsp.solidsegs[start + 1].first - 1,
        );
        R_StoreWallRange(g, angle1, a, b);
        start += 1;
        if last <= g.renderer.bsp.solidsegs[start].last {
            return;
        }
    }
    let a = g.renderer.bsp.solidsegs[start].last + 1;
    R_StoreWallRange(g, angle1, a, last);
}
pub fn R_ClearClipSegs(g: &mut GameState) {
    g.renderer.bsp.solidsegs[0_usize].first = -0x7fffffff_i32;
    g.renderer.bsp.solidsegs[0_usize].last = -1;
    g.renderer.bsp.solidsegs[1_usize].first = g.renderer.draw.viewwidth;
    g.renderer.bsp.solidsegs[1_usize].last = 0x7fffffff_i32;
    g.renderer.bsp.newend = 2;
}
pub fn R_AddLine(g: &mut GameState, line: SegRef) {
    let mut angle1: Angle;
    let mut angle2: Angle;

    let mut tspan: Angle;
    g.renderer.bsp.curline = line;
    angle1 = R_PointToAngle(
        &g.renderer.main,
        line.get(&g.p_setup).v1.get(&g.p_setup).x,
        line.get(&g.p_setup).v1.get(&g.p_setup).y,
    );
    angle2 = R_PointToAngle(
        &g.renderer.main,
        line.get(&g.p_setup).v2.get(&g.p_setup).x,
        line.get(&g.p_setup).v2.get(&g.p_setup).y,
    );
    let span: Angle = angle1.wrapping_sub(angle2);
    if span >= ANG180 {
        return;
    }
    let seg_angle1 = angle1;
    angle1 = angle1.wrapping_sub(g.renderer.main.viewangle);
    angle2 = angle2.wrapping_sub(g.renderer.main.viewangle);
    tspan = angle1.wrapping_add(g.renderer.main.clipangle);
    if tspan > Angle(2).wrapping_mul(g.renderer.main.clipangle) {
        tspan = tspan.wrapping_sub(Angle(2).wrapping_mul(g.renderer.main.clipangle));
        if tspan >= span {
            return;
        }
        angle1 = g.renderer.main.clipangle;
    }
    tspan = g.renderer.main.clipangle.wrapping_sub(angle2);
    if tspan > Angle(2).wrapping_mul(g.renderer.main.clipangle) {
        tspan = tspan.wrapping_sub(Angle(2).wrapping_mul(g.renderer.main.clipangle));
        if tspan >= span {
            return;
        }
        angle2 = g.renderer.main.clipangle.wrapping_neg();
    }
    let x1: i32 = g.renderer.main.viewangletox[angle1.wrapping_add(ANG90).fine()];
    let x2: i32 = g.renderer.main.viewangletox[angle2.wrapping_add(ANG90).fine()];
    if x1 == x2 {
        return;
    }
    g.renderer.bsp.backsector = line.get(&g.p_setup).backsector;
    if !g.renderer.bsp.backsector.is_none()
        && !(g.renderer.bsp.backsector.get(&g.p_setup).ceilingheight
            <= g.renderer.bsp.frontsector.get(&g.p_setup).floorheight
            || g.renderer.bsp.backsector.get(&g.p_setup).floorheight
                >= g.renderer.bsp.frontsector.get(&g.p_setup).ceilingheight)
    {
        if !(g.renderer.bsp.backsector.get(&g.p_setup).ceilingheight
            != g.renderer.bsp.frontsector.get(&g.p_setup).ceilingheight
            || g.renderer.bsp.backsector.get(&g.p_setup).floorheight
                != g.renderer.bsp.frontsector.get(&g.p_setup).floorheight)
            && g.renderer.bsp.backsector.get(&g.p_setup).ceilingpic as i32
                == g.renderer.bsp.frontsector.get(&g.p_setup).ceilingpic as i32
            && g.renderer.bsp.backsector.get(&g.p_setup).floorpic as i32
                == g.renderer.bsp.frontsector.get(&g.p_setup).floorpic as i32
            && g.renderer.bsp.backsector.get(&g.p_setup).lightlevel as i32
                == g.renderer.bsp.frontsector.get(&g.p_setup).lightlevel as i32
            && (g.renderer.bsp.curline.get(&g.p_setup).sidedef)
                .get(&g.p_setup)
                .midtexture as i32
                == 0
        {
            return;
        }
        R_ClipPassWallSegment(g, seg_angle1, x1, x2 - 1);
        return;
    }
    R_ClipSolidWallSegment(g, seg_angle1, x1, x2 - 1);
}
pub fn R_CheckBBox(g: &mut GameState, bspcoord: [Fixed; 4]) -> bool {
    let mut angle1: Angle;
    let mut angle2: Angle;

    let mut tspan: Angle;
    let mut start: usize;

    let mut sx2: i32;
    let boxx: i32 = if g.renderer.main.viewx <= bspcoord[(BOXLEFT as i32) as usize] {
        0
    } else if g.renderer.main.viewx < bspcoord[(BOXRIGHT as i32) as usize] {
        1
    } else {
        2
    };
    let boxy: i32 = if g.renderer.main.viewy >= bspcoord[(BOXTOP as i32) as usize] {
        0
    } else if g.renderer.main.viewy > bspcoord[(BOXBOTTOM as i32) as usize] {
        1
    } else {
        2
    };
    let boxpos: i32 = (boxy << 2) + boxx;
    if boxpos == 5 {
        return true;
    }
    let x1: Fixed = bspcoord[(CHECKCOORD[boxpos as usize][0_usize]) as usize];
    let y1: Fixed = bspcoord[(CHECKCOORD[boxpos as usize][1_usize]) as usize];
    let x2: Fixed = bspcoord[(CHECKCOORD[boxpos as usize][2_usize]) as usize];
    let y2: Fixed = bspcoord[(CHECKCOORD[boxpos as usize][3_usize]) as usize];
    angle1 = R_PointToAngle(&g.renderer.main, x1, y1).wrapping_sub(g.renderer.main.viewangle);
    angle2 = R_PointToAngle(&g.renderer.main, x2, y2).wrapping_sub(g.renderer.main.viewangle);
    let span: Angle = angle1.wrapping_sub(angle2);
    if span >= ANG180 {
        return true;
    }
    tspan = angle1.wrapping_add(g.renderer.main.clipangle);
    if tspan > Angle(2).wrapping_mul(g.renderer.main.clipangle) {
        tspan = tspan.wrapping_sub(Angle(2).wrapping_mul(g.renderer.main.clipangle));
        if tspan >= span {
            return false;
        }
        angle1 = g.renderer.main.clipangle;
    }
    tspan = g.renderer.main.clipangle.wrapping_sub(angle2);
    if tspan > Angle(2).wrapping_mul(g.renderer.main.clipangle) {
        tspan = tspan.wrapping_sub(Angle(2).wrapping_mul(g.renderer.main.clipangle));
        if tspan >= span {
            return false;
        }
        angle2 = g.renderer.main.clipangle.wrapping_neg();
    }
    let sx1: i32 = g.renderer.main.viewangletox[angle1.wrapping_add(ANG90).fine()];
    sx2 = g.renderer.main.viewangletox[angle2.wrapping_add(ANG90).fine()];
    if sx1 == sx2 {
        return false;
    }
    sx2 -= 1;
    start = 0;
    while g.renderer.bsp.solidsegs[start].last < sx2 {
        start += 1;
    }
    !(sx1 >= g.renderer.bsp.solidsegs[start].first && sx2 <= g.renderer.bsp.solidsegs[start].last)
}
pub fn R_Subsector(g: &mut GameState, num: i32) {
    let mut count: i32;
    let mut line: SegRef;

    if num >= g.p_setup.numsubsectors {
        {
            let __a0 = &::alloc::format!(
                "R_Subsector: ss {} with numss = {}",
                num,
                g.p_setup.numsubsectors
            );
            I_Error(g, __a0);
        };
    }
    g.renderer.main.sscount += 1;
    let sub: SubsectorRef = SubsectorRef(num as i64);
    g.renderer.bsp.frontsector = sub.get(&g.p_setup).sector;
    count = sub.get(&g.p_setup).numlines as i32;
    line = SegRef(((sub.get(&g.p_setup).firstline) as usize) as i64);
    if g.renderer.bsp.frontsector.get(&g.p_setup).floorheight < g.renderer.main.viewz {
        g.renderer.plane.floorplane = {
            let __a0 = g.renderer.bsp.frontsector.get(&g.p_setup).floorheight;
            let __a1 = g.renderer.bsp.frontsector.get(&g.p_setup).floorpic as i32;
            let __a2 = g.renderer.bsp.frontsector.get(&g.p_setup).lightlevel as i32;
            R_FindPlane(g, __a0, __a1, __a2)
        };
    } else {
        g.renderer.plane.floorplane = NOPLANE;
    }
    if g.renderer.bsp.frontsector.get(&g.p_setup).ceilingheight > g.renderer.main.viewz
        || g.renderer.bsp.frontsector.get(&g.p_setup).ceilingpic as i32 == g.renderer.sky.skyflatnum
    {
        g.renderer.plane.ceilingplane = {
            let __a0 = g.renderer.bsp.frontsector.get(&g.p_setup).ceilingheight;
            let __a1 = g.renderer.bsp.frontsector.get(&g.p_setup).ceilingpic as i32;
            let __a2 = g.renderer.bsp.frontsector.get(&g.p_setup).lightlevel as i32;
            R_FindPlane(g, __a0, __a1, __a2)
        };
    } else {
        g.renderer.plane.ceilingplane = NOPLANE;
    }
    {
        let __a0 = g.renderer.bsp.frontsector;
        R_AddSprites(g, __a0);
    };
    while count != 0 {
        count -= 1;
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
    let side = R_PointOnSide(g.renderer.main.viewx, g.renderer.main.viewy, &bsp);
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
                scale1: Fixed(0),
                scale2: Fixed(0),
                scalestep: Fixed(0),
                silhouette: 0,
                bsilheight: Fixed(0),
                tsilheight: Fixed(0),
                sprtopclip: crate::r_plane::CLIP_NULL,
                sprbottomclip: crate::r_plane::CLIP_NULL,
                maskedtexturecol: crate::r_plane::CLIP_NULL,
            }; 256],
            ds_p: 0,
            newend: 0,
            solidsegs: [cliprange_t { first: 0, last: 0 }; 32],

            curline: SegRef::NONE,
        }
    }
}

pub static CHECKCOORD: [[i32; 4]; 12] = [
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
];
