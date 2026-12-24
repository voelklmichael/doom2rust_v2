//! BSP traversal and wall/sector clipping for rendering (C: r_bsp.c).
use crate::r_main::point_on_side;
use crate::r_plane::{NOPLANE, find_plane};
use crate::r_segs::store_wall_range;
use crate::r_things::add_sprites;
use crate::renderer::Scene;
use crate::types::SegRef;
use crate::types::SubsectorRef;
use crate::types::*;
pub fn clear_draw_segs(s: &mut Scene) {
    s.view.bsp.ds_p = 0;
}
pub fn clip_solid_wall_segment(s: &mut Scene, angle1: Angle, first: i32, last: i32) {
    let mut start = 0usize;
    while s.view.bsp.solidsegs[start].last < first - 1 {
        start += 1;
    }
    if first < s.view.bsp.solidsegs[start].first {
        if last < s.view.bsp.solidsegs[start].first - 1 {
            store_wall_range(s, angle1, first, last);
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
        store_wall_range(s, angle1, first, f);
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
        store_wall_range(s, angle1, a, b);
        next += 1;
        if last <= s.view.bsp.solidsegs[next].last {
            s.view.bsp.solidsegs[start].last = s.view.bsp.solidsegs[next].last;
            merged = true;
            break;
        }
    }
    if !merged {
        let a = s.view.bsp.solidsegs[next].last + 1;
        store_wall_range(s, angle1, a, last);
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
pub fn clip_pass_wall_segment(s: &mut Scene, angle1: Angle, first: i32, last: i32) {
    let mut start = 0usize;
    while s.view.bsp.solidsegs[start].last < first - 1 {
        start += 1;
    }
    if first < s.view.bsp.solidsegs[start].first {
        if last < s.view.bsp.solidsegs[start].first - 1 {
            store_wall_range(s, angle1, first, last);
            return;
        }
        let f = s.view.bsp.solidsegs[start].first - 1;
        store_wall_range(s, angle1, first, f);
    }
    if last <= s.view.bsp.solidsegs[start].last {
        return;
    }
    while last >= s.view.bsp.solidsegs[start + 1].first - 1 {
        let (a, b) = (
            s.view.bsp.solidsegs[start].last + 1,
            s.view.bsp.solidsegs[start + 1].first - 1,
        );
        store_wall_range(s, angle1, a, b);
        start += 1;
        if last <= s.view.bsp.solidsegs[start].last {
            return;
        }
    }
    let a = s.view.bsp.solidsegs[start].last + 1;
    store_wall_range(s, angle1, a, last);
}
pub fn clear_clip_segs(s: &mut Scene) {
    s.view.bsp.solidsegs[0_usize].first = -0x7fffffff_i32;
    s.view.bsp.solidsegs[0_usize].last = -1;
    s.view.bsp.solidsegs[1_usize].first = s.view.draw.viewwidth;
    s.view.bsp.solidsegs[1_usize].last = 0x7fffffff_i32;
    s.view.bsp.newend = 2;
}
pub fn add_line(s: &mut Scene, line: SegRef) {
    s.view.bsp.curline = line;
    let mut angle1: Angle = s
        .view
        .main
        .point_to_angle(s.level[s.level[line].v1].x, s.level[s.level[line].v1].y);
    let mut angle2: Angle = s
        .view
        .main
        .point_to_angle(s.level[s.level[line].v2].x, s.level[s.level[line].v2].y);
    let span: Angle = angle1.wrapping_sub(angle2);
    if span >= ANG180 {
        return;
    }
    let seg_angle1 = angle1;
    angle1 = angle1.wrapping_sub(s.view.main.viewangle);
    angle2 = angle2.wrapping_sub(s.view.main.viewangle);
    let mut tspan: Angle = angle1.wrapping_add(s.view.main.clipangle);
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
    s.view.bsp.backsector = s.level[line].backsector;
    if let Some(back) = s.view.bsp.backsector {
        let front = &s.level[s.view.bsp.frontsector];
        let back = &s.level[back];
        let closed =
            back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight;
        if !closed {
            // nothing to draw on a line between equal sectors, such as a trigger
            if back.ceilingheight == front.ceilingheight
                && back.floorheight == front.floorheight
                && back.ceilingpic == front.ceilingpic
                && back.floorpic == front.floorpic
                && back.lightlevel == front.lightlevel
                && s.level[s.level[line].sidedef].midtexture == 0
            {
                return;
            }
            clip_pass_wall_segment(s, seg_angle1, x1, x2 - 1);
            return;
        }
    }
    clip_solid_wall_segment(s, seg_angle1, x1, x2 - 1);
}
pub fn check_b_box(s: &mut Scene, bspcoord: [Fixed; 4]) -> bool {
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
    let mut angle1: Angle = s
        .view
        .main
        .point_to_angle(x1, y1)
        .wrapping_sub(s.view.main.viewangle);
    let mut angle2: Angle = s
        .view
        .main
        .point_to_angle(x2, y2)
        .wrapping_sub(s.view.main.viewangle);
    let span: Angle = angle1.wrapping_sub(angle2);
    if span >= ANG180 {
        return true;
    }
    let mut tspan: Angle = angle1.wrapping_add(s.view.main.clipangle);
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
    let mut sx2: i32 = s.view.main.viewangletox[angle2.wrapping_add(ANG90).fine()];
    if sx1 == sx2 {
        return false;
    }
    sx2 -= 1;
    let mut start: usize = 0;
    while s.view.bsp.solidsegs[start].last < sx2 {
        start += 1;
    }
    !(sx1 >= s.view.bsp.solidsegs[start].first && sx2 <= s.view.bsp.solidsegs[start].last)
}
pub fn r_subsector(s: &mut Scene, num: usize) {
    if num >= s.level.subsectors.len() {
        panic!(
            "{}",
            &::alloc::format!(
                "R_Subsector: ss {} with numss = {}",
                num,
                s.level.subsectors.len()
            )
        );
    }
    s.view.main.sscount += 1;
    let sub: SubsectorRef = SubsectorRef(num);
    s.view.bsp.frontsector = s.level[sub].sector;
    let mut count: i32 = s.level[sub].numlines as i32;
    let mut line: SegRef = SegRef(s.level[sub].firstline as usize);
    if s.level[s.view.bsp.frontsector].floorheight < s.view.main.viewz {
        s.view.plane.floorplane = find_plane(
            s,
            s.level[s.view.bsp.frontsector].floorheight,
            s.level[s.view.bsp.frontsector].floorpic,
            s.level[s.view.bsp.frontsector].lightlevel,
        );
    } else {
        s.view.plane.floorplane = NOPLANE;
    }
    if s.level[s.view.bsp.frontsector].ceilingheight > s.view.main.viewz
        || s.level[s.view.bsp.frontsector].ceilingpic == s.assets.sky_flat
    {
        s.view.plane.ceilingplane = find_plane(
            s,
            s.level[s.view.bsp.frontsector].ceilingheight,
            s.level[s.view.bsp.frontsector].ceilingpic,
            s.level[s.view.bsp.frontsector].lightlevel,
        );
    } else {
        s.view.plane.ceilingplane = NOPLANE;
    }
    add_sprites(s, s.view.bsp.frontsector);
    while count != 0 {
        count -= 1;
        add_line(s, line);
        line = SegRef(line.0 + 1);
    }
}
pub fn render_bsp_node(s: &mut Scene, bspnum: usize) {
    if bspnum & NF_SUBSECTOR != 0 {
        if bspnum == usize::MAX {
            r_subsector(s, 0);
        } else {
            r_subsector(s, bspnum & !NF_SUBSECTOR);
        }
        return;
    }
    let bsp = s.level.nodes[bspnum];
    let side = point_on_side(s.view.main.viewx, s.view.main.viewy, &bsp);
    render_bsp_node(s, bsp.children[side as usize]);
    if check_b_box(s, bsp.bbox[(side ^ 1) as usize]) {
        render_bsp_node(s, bsp.children[(side ^ 1) as usize]);
    }
}

pub struct BspState {
    /// The sector being drawn, and the one behind the current seg.
    pub frontsector: SectorRef,
    pub backsector: Option<SectorRef>,
    pub drawsegs: [Drawseg; 256],
    pub ds_p: usize,
    pub newend: usize,
    pub solidsegs: [Cliprange; 32],

    pub curline: SegRef,
}
impl BspState {
    pub const fn new() -> Self {
        Self {
            frontsector: SectorRef(0),
            backsector: None,
            drawsegs: [Drawseg {
                curline: SegRef(0),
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
            solidsegs: [Cliprange { first: 0, last: 0 }; 32],

            curline: SegRef(0),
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

#[derive(Copy, Clone)]
pub struct Drawseg {
    pub curline: SegRef,
    pub x1: i32,
    pub x2: i32,
    pub scale1: Fixed,
    pub scale2: Fixed,
    pub scalestep: Fixed,
    pub silhouette: i32,
    pub bsilheight: Fixed,
    pub tsilheight: Fixed,
    /// offsets into `PlaneState::clipmem` of column 0 (CLIP_NULL for none)
    pub sprtopclip: isize,
    pub sprbottomclip: isize,
    pub maskedtexturecol: isize,
}
#[derive(Copy, Clone)]
pub struct Cliprange {
    pub first: i32,
    pub last: i32,
}
