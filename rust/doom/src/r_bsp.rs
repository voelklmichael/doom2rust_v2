use crate::types::*;
use crate::src::i_system::{I_Error};
use crate::src::r_main::{R_PointOnSide, R_PointToAngle};
use crate::src::r_plane::{R_FindPlane};
use crate::src::r_segs::{R_StoreWallRange};
use crate::src::r_things::{R_AddSprites};
use crate::src::game::GAME;
#[no_mangle]
pub unsafe extern "C" fn R_ClearDrawSegs() {
    GAME.r_bsp.ds_p = &raw mut GAME.r_bsp.drawsegs as *mut drawseg_t;
}
#[no_mangle]
pub unsafe extern "C" fn R_ClipSolidWallSegment(
    mut first: ::core::ffi::c_int,
    mut last: ::core::ffi::c_int,
) {
    let mut current_block: u64;
    let mut next: *mut cliprange_t = ::core::ptr::null_mut::<cliprange_t>();
    let mut start: *mut cliprange_t = ::core::ptr::null_mut::<cliprange_t>();
    start = &raw mut GAME.r_bsp.solidsegs as *mut cliprange_t;
    while (*start).last < first - 1 as ::core::ffi::c_int {
        start = start.offset(1);
    }
    if first < (*start).first {
        if last < (*start).first - 1 as ::core::ffi::c_int {
            R_StoreWallRange(first, last);
            next = GAME.r_bsp.newend;
            GAME.r_bsp.newend = GAME.r_bsp.newend.offset(1);
            while next != start {
                *next = *next.offset(-(1 as ::core::ffi::c_int as isize));
                next = next.offset(-1);
            }
            (*next).first = first;
            (*next).last = last;
            return;
        }
        R_StoreWallRange(first, (*start).first - 1 as ::core::ffi::c_int);
        (*start).first = first;
    }
    if last <= (*start).last {
        return;
    }
    next = start;
    loop {
        if !(last
            >= (*next.offset(1 as ::core::ffi::c_int as isize)).first - 1 as ::core::ffi::c_int)
        {
            current_block = 224731115979188411;
            break;
        }
        R_StoreWallRange(
            (*next).last + 1 as ::core::ffi::c_int,
            (*next.offset(1 as ::core::ffi::c_int as isize)).first - 1 as ::core::ffi::c_int,
        );
        next = next.offset(1);
        if !(last <= (*next).last) {
            continue;
        }
        (*start).last = (*next).last;
        current_block = 8647883160013848903;
        break;
    }
    match current_block {
        224731115979188411 => {
            R_StoreWallRange((*next).last + 1 as ::core::ffi::c_int, last);
            (*start).last = last;
        }
        _ => {}
    }
    if next == start {
        return;
    }
    loop {
        let fresh0 = next;
        next = next.offset(1);
        if !(fresh0 != GAME.r_bsp.newend) {
            break;
        }
        start = start.offset(1);
        *start = *next;
    }
    GAME.r_bsp.newend = start.offset(1 as ::core::ffi::c_int as isize);
}
#[no_mangle]
pub unsafe extern "C" fn R_ClipPassWallSegment(
    mut first: ::core::ffi::c_int,
    mut last: ::core::ffi::c_int,
) {
    let mut start: *mut cliprange_t = ::core::ptr::null_mut::<cliprange_t>();
    start = &raw mut GAME.r_bsp.solidsegs as *mut cliprange_t;
    while (*start).last < first - 1 as ::core::ffi::c_int {
        start = start.offset(1);
    }
    if first < (*start).first {
        if last < (*start).first - 1 as ::core::ffi::c_int {
            R_StoreWallRange(first, last);
            return;
        }
        R_StoreWallRange(first, (*start).first - 1 as ::core::ffi::c_int);
    }
    if last <= (*start).last {
        return;
    }
    while last >= (*start.offset(1 as ::core::ffi::c_int as isize)).first - 1 as ::core::ffi::c_int
    {
        R_StoreWallRange(
            (*start).last + 1 as ::core::ffi::c_int,
            (*start.offset(1 as ::core::ffi::c_int as isize)).first - 1 as ::core::ffi::c_int,
        );
        start = start.offset(1);
        if last <= (*start).last {
            return;
        }
    }
    R_StoreWallRange((*start).last + 1 as ::core::ffi::c_int, last);
}
#[no_mangle]
pub unsafe extern "C" fn R_ClearClipSegs() {
    GAME.r_bsp.solidsegs[0 as ::core::ffi::c_int as usize].first = -(0x7fffffff as ::core::ffi::c_int);
    GAME.r_bsp.solidsegs[0 as ::core::ffi::c_int as usize].last = -(1 as ::core::ffi::c_int);
    GAME.r_bsp.solidsegs[1 as ::core::ffi::c_int as usize].first = GAME.r_draw.viewwidth;
    GAME.r_bsp.solidsegs[1 as ::core::ffi::c_int as usize].last = 0x7fffffff as ::core::ffi::c_int;
    GAME.r_bsp.newend = (&raw mut GAME.r_bsp.solidsegs as *mut cliprange_t).offset(2 as ::core::ffi::c_int as isize);
}
#[no_mangle]
pub unsafe extern "C" fn R_AddLine(mut line: *mut seg_t) {
    let mut x1: ::core::ffi::c_int = 0;
    let mut x2: ::core::ffi::c_int = 0;
    let mut angle1: angle_t = 0;
    let mut angle2: angle_t = 0;
    let mut span: angle_t = 0;
    let mut tspan: angle_t = 0;
    GAME.r_bsp.curline = line;
    angle1 = R_PointToAngle((*(*line).v1).x, (*(*line).v1).y);
    angle2 = R_PointToAngle((*(*line).v2).x, (*(*line).v2).y);
    span = angle1.wrapping_sub(angle2);
    if span >= ANG180 {
        return;
    }
    GAME.r_segs.rw_angle1 = angle1 as ::core::ffi::c_int;
    angle1 = angle1.wrapping_sub(GAME.r_main.viewangle);
    angle2 = angle2.wrapping_sub(GAME.r_main.viewangle);
    tspan = angle1.wrapping_add(GAME.r_main.clipangle);
    if tspan > (2 as angle_t).wrapping_mul(GAME.r_main.clipangle) {
        tspan = tspan.wrapping_sub((2 as angle_t).wrapping_mul(GAME.r_main.clipangle));
        if tspan >= span {
            return;
        }
        angle1 = GAME.r_main.clipangle;
    }
    tspan = GAME.r_main.clipangle.wrapping_sub(angle2);
    if tspan > (2 as angle_t).wrapping_mul(GAME.r_main.clipangle) {
        tspan = tspan.wrapping_sub((2 as angle_t).wrapping_mul(GAME.r_main.clipangle));
        if tspan >= span {
            return;
        }
        angle2 = GAME.r_main.clipangle.wrapping_neg();
    }
    angle1 = angle1.wrapping_add(ANG90 as angle_t) >> ANGLETOFINESHIFT;
    angle2 = angle2.wrapping_add(ANG90 as angle_t) >> ANGLETOFINESHIFT;
    x1 = GAME.r_main.viewangletox[angle1 as usize];
    x2 = GAME.r_main.viewangletox[angle2 as usize];
    if x1 == x2 {
        return;
    }
    GAME.r_bsp.backsector = (*line).backsector;
    if !GAME.r_bsp.backsector.is_null() {
        if !((*GAME.r_bsp.backsector).ceilingheight <= (*GAME.r_bsp.frontsector).floorheight
            || (*GAME.r_bsp.backsector).floorheight >= (*GAME.r_bsp.frontsector).ceilingheight)
        {
            if !((*GAME.r_bsp.backsector).ceilingheight != (*GAME.r_bsp.frontsector).ceilingheight
                || (*GAME.r_bsp.backsector).floorheight != (*GAME.r_bsp.frontsector).floorheight)
            {
                if (*GAME.r_bsp.backsector).ceilingpic as ::core::ffi::c_int
                    == (*GAME.r_bsp.frontsector).ceilingpic as ::core::ffi::c_int
                    && (*GAME.r_bsp.backsector).floorpic as ::core::ffi::c_int
                        == (*GAME.r_bsp.frontsector).floorpic as ::core::ffi::c_int
                    && (*GAME.r_bsp.backsector).lightlevel as ::core::ffi::c_int
                        == (*GAME.r_bsp.frontsector).lightlevel as ::core::ffi::c_int
                    && (*(*GAME.r_bsp.curline).sidedef).midtexture as ::core::ffi::c_int
                        == 0 as ::core::ffi::c_int
                {
                    return;
                }
            }
            R_ClipPassWallSegment(x1, x2 - 1 as ::core::ffi::c_int);
            return;
        }
    }
    R_ClipSolidWallSegment(x1, x2 - 1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn R_CheckBBox(mut bspcoord: *mut fixed_t) -> boolean {
    let mut boxx: ::core::ffi::c_int = 0;
    let mut boxy: ::core::ffi::c_int = 0;
    let mut boxpos: ::core::ffi::c_int = 0;
    let mut x1: fixed_t = 0;
    let mut y1: fixed_t = 0;
    let mut x2: fixed_t = 0;
    let mut y2: fixed_t = 0;
    let mut angle1: angle_t = 0;
    let mut angle2: angle_t = 0;
    let mut span: angle_t = 0;
    let mut tspan: angle_t = 0;
    let mut start: *mut cliprange_t = ::core::ptr::null_mut::<cliprange_t>();
    let mut sx1: ::core::ffi::c_int = 0;
    let mut sx2: ::core::ffi::c_int = 0;
    if GAME.r_main.viewx <= *bspcoord.offset(BOXLEFT as ::core::ffi::c_int as isize) {
        boxx = 0 as ::core::ffi::c_int;
    } else if GAME.r_main.viewx < *bspcoord.offset(BOXRIGHT as ::core::ffi::c_int as isize) {
        boxx = 1 as ::core::ffi::c_int;
    } else {
        boxx = 2 as ::core::ffi::c_int;
    }
    if GAME.r_main.viewy >= *bspcoord.offset(BOXTOP as ::core::ffi::c_int as isize) {
        boxy = 0 as ::core::ffi::c_int;
    } else if GAME.r_main.viewy > *bspcoord.offset(BOXBOTTOM as ::core::ffi::c_int as isize) {
        boxy = 1 as ::core::ffi::c_int;
    } else {
        boxy = 2 as ::core::ffi::c_int;
    }
    boxpos = (boxy << 2 as ::core::ffi::c_int) + boxx;
    if boxpos == 5 as ::core::ffi::c_int {
        return true_0 as boolean;
    }
    x1 = *bspcoord.offset(GAME.r_bsp.checkcoord[boxpos as usize][0 as ::core::ffi::c_int as usize] as isize);
    y1 = *bspcoord.offset(GAME.r_bsp.checkcoord[boxpos as usize][1 as ::core::ffi::c_int as usize] as isize);
    x2 = *bspcoord.offset(GAME.r_bsp.checkcoord[boxpos as usize][2 as ::core::ffi::c_int as usize] as isize);
    y2 = *bspcoord.offset(GAME.r_bsp.checkcoord[boxpos as usize][3 as ::core::ffi::c_int as usize] as isize);
    angle1 = R_PointToAngle(x1, y1).wrapping_sub(GAME.r_main.viewangle);
    angle2 = R_PointToAngle(x2, y2).wrapping_sub(GAME.r_main.viewangle);
    span = angle1.wrapping_sub(angle2);
    if span >= ANG180 {
        return true_0 as boolean;
    }
    tspan = angle1.wrapping_add(GAME.r_main.clipangle);
    if tspan > (2 as angle_t).wrapping_mul(GAME.r_main.clipangle) {
        tspan = tspan.wrapping_sub((2 as angle_t).wrapping_mul(GAME.r_main.clipangle));
        if tspan >= span {
            return false_0 as boolean;
        }
        angle1 = GAME.r_main.clipangle;
    }
    tspan = GAME.r_main.clipangle.wrapping_sub(angle2);
    if tspan > (2 as angle_t).wrapping_mul(GAME.r_main.clipangle) {
        tspan = tspan.wrapping_sub((2 as angle_t).wrapping_mul(GAME.r_main.clipangle));
        if tspan >= span {
            return false_0 as boolean;
        }
        angle2 = GAME.r_main.clipangle.wrapping_neg();
    }
    angle1 = angle1.wrapping_add(ANG90 as angle_t) >> ANGLETOFINESHIFT;
    angle2 = angle2.wrapping_add(ANG90 as angle_t) >> ANGLETOFINESHIFT;
    sx1 = GAME.r_main.viewangletox[angle1 as usize];
    sx2 = GAME.r_main.viewangletox[angle2 as usize];
    if sx1 == sx2 {
        return false_0 as boolean;
    }
    sx2 -= 1;
    start = &raw mut GAME.r_bsp.solidsegs as *mut cliprange_t;
    while (*start).last < sx2 {
        start = start.offset(1);
    }
    if sx1 >= (*start).first && sx2 <= (*start).last {
        return false_0 as boolean;
    }
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn R_Subsector(mut num: ::core::ffi::c_int) {
    let mut count: ::core::ffi::c_int = 0;
    let mut line: *mut seg_t = ::core::ptr::null_mut::<seg_t>();
    let mut sub: *mut subsector_t = ::core::ptr::null_mut::<subsector_t>();
    if num >= GAME.p_setup.numsubsectors {
        I_Error(
            b"R_Subsector: ss %i with numss = %i\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            num,
            GAME.p_setup.numsubsectors,
        );
    }
    GAME.r_main.sscount += 1;
    sub = GAME.p_setup.subsectors.offset(num as isize) as *mut subsector_t;
    GAME.r_bsp.frontsector = (*sub).sector;
    count = (*sub).numlines as ::core::ffi::c_int;
    line = GAME.p_setup.segs.offset((*sub).firstline as isize) as *mut seg_t;
    if (*GAME.r_bsp.frontsector).floorheight < GAME.r_main.viewz {
        GAME.r_plane.floorplane = R_FindPlane(
            (*GAME.r_bsp.frontsector).floorheight,
            (*GAME.r_bsp.frontsector).floorpic as ::core::ffi::c_int,
            (*GAME.r_bsp.frontsector).lightlevel as ::core::ffi::c_int,
        );
    } else {
        GAME.r_plane.floorplane = ::core::ptr::null_mut::<visplane_t>();
    }
    if (*GAME.r_bsp.frontsector).ceilingheight > GAME.r_main.viewz
        || (*GAME.r_bsp.frontsector).ceilingpic as ::core::ffi::c_int == GAME.r_sky.skyflatnum
    {
        GAME.r_plane.ceilingplane = R_FindPlane(
            (*GAME.r_bsp.frontsector).ceilingheight,
            (*GAME.r_bsp.frontsector).ceilingpic as ::core::ffi::c_int,
            (*GAME.r_bsp.frontsector).lightlevel as ::core::ffi::c_int,
        );
    } else {
        GAME.r_plane.ceilingplane = ::core::ptr::null_mut::<visplane_t>();
    }
    R_AddSprites(GAME.r_bsp.frontsector);
    loop {
        let fresh1 = count;
        count = count - 1;
        if !(fresh1 != 0) {
            break;
        }
        R_AddLine(line);
        line = line.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_RenderBSPNode(mut bspnum: ::core::ffi::c_int) {
    let mut bsp: *mut node_t = ::core::ptr::null_mut::<node_t>();
    let mut side: ::core::ffi::c_int = 0;
    if bspnum & NF_SUBSECTOR != 0 {
        if bspnum == -(1 as ::core::ffi::c_int) {
            R_Subsector(0 as ::core::ffi::c_int);
        } else {
            R_Subsector(bspnum & !NF_SUBSECTOR);
        }
        return;
    }
    bsp = GAME.p_setup.nodes.offset(bspnum as isize) as *mut node_t;
    side = R_PointOnSide(GAME.r_main.viewx, GAME.r_main.viewy, bsp);
    R_RenderBSPNode((*bsp).children[side as usize] as ::core::ffi::c_int);
    if R_CheckBBox(
        &raw mut *(&raw mut (*bsp).bbox as *mut [fixed_t; 4])
            .offset((side ^ 1 as ::core::ffi::c_int) as isize) as *mut fixed_t,
    ) != 0
    {
        R_RenderBSPNode(
            (*bsp).children[(side ^ 1 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int,
        );
    }
}

pub struct RBspState {
    pub sidedef: *mut side_t,
    pub linedef: *mut line_t,
    pub frontsector: *mut sector_t,
    pub backsector: *mut sector_t,
    pub drawsegs: [drawseg_t; 256],
    pub ds_p: *mut drawseg_t,
    pub newend: *mut cliprange_t,
    pub solidsegs: [cliprange_t; 32],
    pub checkcoord: [[::core::ffi::c_int; 4]; 12],
    pub curline: *mut seg_t,
}
impl RBspState {
    pub const fn new() -> Self {
        Self {
            sidedef: ::core::ptr::null::<side_t>() as *mut side_t,
            linedef: ::core::ptr::null::<line_t>() as *mut line_t,
            frontsector: ::core::ptr::null::<sector_t>() as *mut sector_t,
            backsector: ::core::ptr::null::<sector_t>() as *mut sector_t,
            drawsegs: [drawseg_s {
    curline: ::core::ptr::null::<seg_t>() as *mut seg_t,
    x1: 0,
    x2: 0,
    scale1: 0,
    scale2: 0,
    scalestep: 0,
    silhouette: 0,
    bsilheight: 0,
    tsilheight: 0,
    sprtopclip: ::core::ptr::null::<::core::ffi::c_short>() as *mut ::core::ffi::c_short,
    sprbottomclip: ::core::ptr::null::<::core::ffi::c_short>() as *mut ::core::ffi::c_short,
    maskedtexturecol: ::core::ptr::null::<::core::ffi::c_short>() as *mut ::core::ffi::c_short,
}; 256],
            ds_p: ::core::ptr::null::<drawseg_t>() as *mut drawseg_t,
            newend: ::core::ptr::null::<cliprange_t>() as *mut cliprange_t,
            solidsegs: [cliprange_t { first: 0, last: 0 }; 32],
            checkcoord: [
    [
        3 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    ],
    [
        3 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    ],
    [
        3 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    ],
    [0 as ::core::ffi::c_int; 4],
    [
        2 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    ],
    [
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    ],
    [
        3 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    ],
    [0 as ::core::ffi::c_int; 4],
    [
        2 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    ],
    [
        2 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    ],
    [
        2 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    ],
    [0; 4],
],
            curline: ::core::ptr::null::<seg_t>() as *mut seg_t,
        }
    }
}
