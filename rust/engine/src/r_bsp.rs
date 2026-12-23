//! BSP traversal and wall/sector clipping for rendering (C: r_bsp.c).
use crate::r_main::{R_PointOnSide, R_PointToAngle};
use crate::r_plane::{R_FindPlane, NOPLANE};
use crate::r_segs::R_StoreWallRange;
use crate::r_things::R_AddSprites;
use crate::renderer::Scene;
use crate::types::SegRef;
use crate::types::*;
use crate::types::{SideRef, SubsectorRef};
pub fn R_ClearDrawSegs(s: &mut Scene) {
    s.view.bsp.ds_p = 0;
}
pub fn R_ClipSolidWallSegment(s: &mut Scene, angle1: Angle, first: i32, last: i32) {
    let mut start = 0usize;
    while s.view.bsp.solidsegs[start].last < first - 1 {
        start += 1;
    }
    if first < s.view.bsp.solidsegs[start].first {
        if last < s.view.bsp.solidsegs[start].first - 1 {
            R_StoreWallRange(s, angle1, first, last);
            let mut next = s.view.bsp.newend;
            s.view.bsp.newend += 1;
            while next != start {
                s.view.bsp.solidsegs[next] = s.view.bsp.solidsegs[next - 1];
                next -= 1;
            }
            s.view.bsp.solidsegs[next].first = first;
            s.view.bsp.solidsegs[next].last = last;
            return;
        }
        let f = s.view.bsp.solidsegs[start].first - 1;
        R_StoreWallRange(s, angle1, first, f);
        s.view.bsp.solidsegs[start].first = first;
    }
    if last <= s.view.bsp.solidsegs[start].last {
        return;
    }
    let mut next = start;
    let mut merged = false;
    while last >= s.view.bsp.solidsegs[next + 1].first - 1 {
        let (a, b) = (
            s.view.bsp.solidsegs[next].last + 1,
            s.view.bsp.solidsegs[next + 1].first - 1,
        );
        R_StoreWallRange(s, angle1, a, b);
        next += 1;
        if last <= s.view.bsp.solidsegs[next].last {
            s.view.bsp.solidsegs[start].last = s.view.bsp.solidsegs[next].last;
            merged = true;
            break;
        }
    }
    if !merged {
        let a = s.view.bsp.solidsegs[next].last + 1;
        R_StoreWallRange(s, angle1, a, last);
        s.view.bsp.solidsegs[start].last = last;
    }
    if next == start {
        return;
    }
    loop {
        let cur = next;
        next += 1;
        if cur == s.view.bsp.newend {
            break;
        }
        start += 1;
        s.view.bsp.solidsegs[start] = s.view.bsp.solidsegs[next];
    }
    s.view.bsp.newend = start + 1;
}
pub fn R_ClipPassWallSegment(s: &mut Scene, angle1: Angle, first: i32, last: i32) {
    let mut start = 0usize;
    while s.view.bsp.solidsegs[start].last < first - 1 {
        start += 1;
    }
    if first < s.view.bsp.solidsegs[start].first {
        if last < s.view.bsp.solidsegs[start].first - 1 {
            R_StoreWallRange(s, angle1, first, last);
            return;
        }
        let f = s.view.bsp.solidsegs[start].first - 1;
        R_StoreWallRange(s, angle1, first, f);
    }
    if last <= s.view.bsp.solidsegs[start].last {
        return;
    }
    while last >= s.view.bsp.solidsegs[start + 1].first - 1 {
        let (a, b) = (
            s.view.bsp.solidsegs[start].last + 1,
            s.view.bsp.solidsegs[start + 1].first - 1,
        );
        R_StoreWallRange(s, angle1, a, b);
        start += 1;
        if last <= s.view.bsp.solidsegs[start].last {
            return;
        }
    }
    let a = s.view.bsp.solidsegs[start].last + 1;
    R_StoreWallRange(s, angle1, a, last);
}
pub fn R_ClearClipSegs(s: &mut Scene) {
    s.view.bsp.solidsegs[0_usize].first = -0x7fffffff_i32;
    s.view.bsp.solidsegs[0_usize].last = -1;
    s.view.bsp.solidsegs[1_usize].first = s.view.draw.viewwidth;
    s.view.bsp.solidsegs[1_usize].last = 0x7fffffff_i32;
    s.view.bsp.newend = 2;
}
pub fn R_AddLine(s: &mut Scene, line: SegRef) {
    let mut angle1: Angle;
    let mut angle2: Angle;

    let mut tspan: Angle;
    s.view.bsp.curline = line;
    angle1 = R_PointToAngle(
        &s.view.main,
        line.get(&s.level).v1.get(&s.level).x,
        line.get(&s.level).v1.get(&s.level).y,
    );
    angle2 = R_PointToAngle(
        &s.view.main,
        line.get(&s.level).v2.get(&s.level).x,
        line.get(&s.level).v2.get(&s.level).y,
    );
    let span: Angle = angle1.wrapping_sub(angle2);
    if span >= ANG180 {
        return;
    }
    let seg_angle1 = angle1;
    angle1 = angle1.wrapping_sub(s.view.main.viewangle);
    angle2 = angle2.wrapping_sub(s.view.main.viewangle);
    tspan = angle1.wrapping_add(s.view.main.clipangle);
    if tspan > Angle(2).wrapping_mul(s.view.main.clipangle) {
        tspan = tspan.wrapping_sub(Angle(2).wrapping_mul(s.view.main.clipangle));
        if tspan >= span {
            return;
        }
        angle1 = s.view.main.clipangle;
    }
    tspan = s.view.main.clipangle.wrapping_sub(angle2);
    if tspan > Angle(2).wrapping_mul(s.view.main.clipangle) {
        tspan = tspan.wrapping_sub(Angle(2).wrapping_mul(s.view.main.clipangle));
        if tspan >= span {
            return;
        }
        angle2 = s.view.main.clipangle.wrapping_neg();
    }
    let x1: i32 = s.view.main.viewangletox[angle1.wrapping_add(ANG90).fine()];
    let x2: i32 = s.view.main.viewangletox[angle2.wrapping_add(ANG90).fine()];
    if x1 == x2 {
        return;
    }
    s.view.bsp.backsector = line.get(&s.level).backsector;
    if !s.view.bsp.backsector.is_none()
        && !(s.view.bsp.backsector.get(&s.level).ceilingheight
            <= s.view.bsp.frontsector.get(&s.level).floorheight
            || s.view.bsp.backsector.get(&s.level).floorheight
                >= s.view.bsp.frontsector.get(&s.level).ceilingheight)
    {
        if !(s.view.bsp.backsector.get(&s.level).ceilingheight
            != s.view.bsp.frontsector.get(&s.level).ceilingheight
            || s.view.bsp.backsector.get(&s.level).floorheight
                != s.view.bsp.frontsector.get(&s.level).floorheight)
            && s.view.bsp.backsector.get(&s.level).ceilingpic as i32
                == s.view.bsp.frontsector.get(&s.level).ceilingpic as i32
            && s.view.bsp.backsector.get(&s.level).floorpic as i32
                == s.view.bsp.frontsector.get(&s.level).floorpic as i32
            && s.view.bsp.backsector.get(&s.level).lightlevel as i32
                == s.view.bsp.frontsector.get(&s.level).lightlevel as i32
            && (s.view.bsp.curline.get(&s.level).sidedef)
                .get(&s.level)
                .midtexture as i32
                == 0
        {
            return;
        }
        R_ClipPassWallSegment(s, seg_angle1, x1, x2 - 1);
        return;
    }
    R_ClipSolidWallSegment(s, seg_angle1, x1, x2 - 1);
}
pub fn R_CheckBBox(s: &mut Scene, bspcoord: [Fixed; 4]) -> bool {
    let mut angle1: Angle;
    let mut angle2: Angle;

    let mut tspan: Angle;
    let mut start: usize;

    let mut sx2: i32;
    let boxx: i32 = if s.view.main.viewx <= bspcoord[(BOXLEFT as i32) as usize] {
        0
    } else if s.view.main.viewx < bspcoord[(BOXRIGHT as i32) as usize] {
        1
    } else {
        2
    };
    let boxy: i32 = if s.view.main.viewy >= bspcoord[(BOXTOP as i32) as usize] {
        0
    } else if s.view.main.viewy > bspcoord[(BOXBOTTOM as i32) as usize] {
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
    angle1 = R_PointToAngle(&s.view.main, x1, y1).wrapping_sub(s.view.main.viewangle);
    angle2 = R_PointToAngle(&s.view.main, x2, y2).wrapping_sub(s.view.main.viewangle);
    let span: Angle = angle1.wrapping_sub(angle2);
    if span >= ANG180 {
        return true;
    }
    tspan = angle1.wrapping_add(s.view.main.clipangle);
    if tspan > Angle(2).wrapping_mul(s.view.main.clipangle) {
        tspan = tspan.wrapping_sub(Angle(2).wrapping_mul(s.view.main.clipangle));
        if tspan >= span {
            return false;
        }
        angle1 = s.view.main.clipangle;
    }
    tspan = s.view.main.clipangle.wrapping_sub(angle2);
    if tspan > Angle(2).wrapping_mul(s.view.main.clipangle) {
        tspan = tspan.wrapping_sub(Angle(2).wrapping_mul(s.view.main.clipangle));
        if tspan >= span {
            return false;
        }
        angle2 = s.view.main.clipangle.wrapping_neg();
    }
    let sx1: i32 = s.view.main.viewangletox[angle1.wrapping_add(ANG90).fine()];
    sx2 = s.view.main.viewangletox[angle2.wrapping_add(ANG90).fine()];
    if sx1 == sx2 {
        return false;
    }
    sx2 -= 1;
    start = 0;
    while s.view.bsp.solidsegs[start].last < sx2 {
        start += 1;
    }
    !(sx1 >= s.view.bsp.solidsegs[start].first && sx2 <= s.view.bsp.solidsegs[start].last)
}
pub fn R_Subsector(s: &mut Scene, num: i32) {
    let mut count: i32;
    let mut line: SegRef;

    if num >= s.level.numsubsectors {
        {
            let __a0 = &::alloc::format!(
                "R_Subsector: ss {} with numss = {}",
                num,
                s.level.numsubsectors
            );
            panic!("{}", __a0);
        };
    }
    s.view.main.sscount += 1;
    let sub: SubsectorRef = SubsectorRef(num as i64);
    s.view.bsp.frontsector = sub.get(&s.level).sector;
    count = sub.get(&s.level).numlines as i32;
    line = SegRef(((sub.get(&s.level).firstline) as usize) as i64);
    if s.view.bsp.frontsector.get(&s.level).floorheight < s.view.main.viewz {
        s.view.plane.floorplane = {
            let __a0 = s.view.bsp.frontsector.get(&s.level).floorheight;
            let __a1 = s.view.bsp.frontsector.get(&s.level).floorpic as i32;
            let __a2 = s.view.bsp.frontsector.get(&s.level).lightlevel as i32;
            R_FindPlane(s, __a0, __a1, __a2)
        };
    } else {
        s.view.plane.floorplane = NOPLANE;
    }
    if s.view.bsp.frontsector.get(&s.level).ceilingheight > s.view.main.viewz
        || s.view.bsp.frontsector.get(&s.level).ceilingpic as i32 == s.view.sky.skyflatnum
    {
        s.view.plane.ceilingplane = {
            let __a0 = s.view.bsp.frontsector.get(&s.level).ceilingheight;
            let __a1 = s.view.bsp.frontsector.get(&s.level).ceilingpic as i32;
            let __a2 = s.view.bsp.frontsector.get(&s.level).lightlevel as i32;
            R_FindPlane(s, __a0, __a1, __a2)
        };
    } else {
        s.view.plane.ceilingplane = NOPLANE;
    }
    {
        let __a0 = s.view.bsp.frontsector;
        R_AddSprites(s, __a0);
    };
    while count != 0 {
        count -= 1;
        R_AddLine(s, line);
        line = SegRef(line.0 + 1);
    }
}
pub fn R_RenderBSPNode(s: &mut Scene, bspnum: i32) {
    if bspnum & NF_SUBSECTOR != 0 {
        if bspnum == -1 {
            R_Subsector(s, 0);
        } else {
            R_Subsector(s, bspnum & !NF_SUBSECTOR);
        }
        return;
    }
    let bsp = s.level.nodes[bspnum as usize];
    let side = R_PointOnSide(s.view.main.viewx, s.view.main.viewy, &bsp);
    R_RenderBSPNode(s, bsp.children[side as usize] as i32);
    if R_CheckBBox(s, bsp.bbox[(side ^ 1) as usize]) {
        R_RenderBSPNode(s, bsp.children[(side ^ 1) as usize] as i32);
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
