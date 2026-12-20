use crate::types::*;
extern "C" {
    fn I_Error(error: *mut ::core::ffi::c_char, ...);
    static mut viewwidth: ::core::ffi::c_int;
    static mut segs: *mut seg_t;
    static mut numsubsectors: ::core::ffi::c_int;
    static mut subsectors: *mut subsector_t;
    static mut nodes: *mut node_t;
    static mut viewx: fixed_t;
    static mut viewy: fixed_t;
    static mut viewz: fixed_t;
    static mut viewangle: angle_t;
    static mut clipangle: angle_t;
    static mut viewangletox: [::core::ffi::c_int; 4096];
    static mut rw_angle1: ::core::ffi::c_int;
    static mut sscount: ::core::ffi::c_int;
    static mut floorplane: *mut visplane_t;
    static mut ceilingplane: *mut visplane_t;
    fn R_PointOnSide(x: fixed_t, y: fixed_t, node: *mut node_t) -> ::core::ffi::c_int;
    fn R_PointToAngle(x: fixed_t, y: fixed_t) -> angle_t;
    fn R_FindPlane(
        height: fixed_t,
        picnum: ::core::ffi::c_int,
        lightlevel: ::core::ffi::c_int,
    ) -> *mut visplane_t;
    fn R_AddSprites(sec: *mut sector_t);
    static mut skyflatnum: ::core::ffi::c_int;
    fn R_StoreWallRange(start: ::core::ffi::c_int, stop: ::core::ffi::c_int);
}
#[no_mangle]
pub static mut curline: *mut seg_t = ::core::ptr::null::<seg_t>() as *mut seg_t;
#[no_mangle]
pub static mut sidedef: *mut side_t = ::core::ptr::null::<side_t>() as *mut side_t;
#[no_mangle]
pub static mut linedef: *mut line_t = ::core::ptr::null::<line_t>() as *mut line_t;
#[no_mangle]
pub static mut frontsector: *mut sector_t = ::core::ptr::null::<sector_t>() as *mut sector_t;
#[no_mangle]
pub static mut backsector: *mut sector_t = ::core::ptr::null::<sector_t>() as *mut sector_t;
#[no_mangle]
pub static mut drawsegs: [drawseg_t; 256] = [drawseg_s {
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
}; 256];
#[no_mangle]
pub static mut ds_p: *mut drawseg_t = ::core::ptr::null::<drawseg_t>() as *mut drawseg_t;
#[no_mangle]
pub unsafe extern "C" fn R_ClearDrawSegs() {
    ds_p = &raw mut drawsegs as *mut drawseg_t;
}
#[no_mangle]
pub static mut newend: *mut cliprange_t = ::core::ptr::null::<cliprange_t>() as *mut cliprange_t;
#[no_mangle]
pub static mut solidsegs: [cliprange_t; 32] = [cliprange_t { first: 0, last: 0 }; 32];
#[no_mangle]
pub unsafe extern "C" fn R_ClipSolidWallSegment(
    mut first: ::core::ffi::c_int,
    mut last: ::core::ffi::c_int,
) {
    let mut current_block: u64;
    let mut next: *mut cliprange_t = ::core::ptr::null_mut::<cliprange_t>();
    let mut start: *mut cliprange_t = ::core::ptr::null_mut::<cliprange_t>();
    start = &raw mut solidsegs as *mut cliprange_t;
    while (*start).last < first - 1 as ::core::ffi::c_int {
        start = start.offset(1);
    }
    if first < (*start).first {
        if last < (*start).first - 1 as ::core::ffi::c_int {
            R_StoreWallRange(first, last);
            next = newend;
            newend = newend.offset(1);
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
        if !(fresh0 != newend) {
            break;
        }
        start = start.offset(1);
        *start = *next;
    }
    newend = start.offset(1 as ::core::ffi::c_int as isize);
}
#[no_mangle]
pub unsafe extern "C" fn R_ClipPassWallSegment(
    mut first: ::core::ffi::c_int,
    mut last: ::core::ffi::c_int,
) {
    let mut start: *mut cliprange_t = ::core::ptr::null_mut::<cliprange_t>();
    start = &raw mut solidsegs as *mut cliprange_t;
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
    solidsegs[0 as ::core::ffi::c_int as usize].first = -(0x7fffffff as ::core::ffi::c_int);
    solidsegs[0 as ::core::ffi::c_int as usize].last = -(1 as ::core::ffi::c_int);
    solidsegs[1 as ::core::ffi::c_int as usize].first = viewwidth;
    solidsegs[1 as ::core::ffi::c_int as usize].last = 0x7fffffff as ::core::ffi::c_int;
    newend = (&raw mut solidsegs as *mut cliprange_t).offset(2 as ::core::ffi::c_int as isize);
}
#[no_mangle]
pub unsafe extern "C" fn R_AddLine(mut line: *mut seg_t) {
    let mut x1: ::core::ffi::c_int = 0;
    let mut x2: ::core::ffi::c_int = 0;
    let mut angle1: angle_t = 0;
    let mut angle2: angle_t = 0;
    let mut span: angle_t = 0;
    let mut tspan: angle_t = 0;
    curline = line;
    angle1 = R_PointToAngle((*(*line).v1).x, (*(*line).v1).y);
    angle2 = R_PointToAngle((*(*line).v2).x, (*(*line).v2).y);
    span = angle1.wrapping_sub(angle2);
    if span >= ANG180 {
        return;
    }
    rw_angle1 = angle1 as ::core::ffi::c_int;
    angle1 = angle1.wrapping_sub(viewangle);
    angle2 = angle2.wrapping_sub(viewangle);
    tspan = angle1.wrapping_add(clipangle);
    if tspan > (2 as angle_t).wrapping_mul(clipangle) {
        tspan = tspan.wrapping_sub((2 as angle_t).wrapping_mul(clipangle));
        if tspan >= span {
            return;
        }
        angle1 = clipangle;
    }
    tspan = clipangle.wrapping_sub(angle2);
    if tspan > (2 as angle_t).wrapping_mul(clipangle) {
        tspan = tspan.wrapping_sub((2 as angle_t).wrapping_mul(clipangle));
        if tspan >= span {
            return;
        }
        angle2 = clipangle.wrapping_neg();
    }
    angle1 = angle1.wrapping_add(ANG90 as angle_t) >> ANGLETOFINESHIFT;
    angle2 = angle2.wrapping_add(ANG90 as angle_t) >> ANGLETOFINESHIFT;
    x1 = viewangletox[angle1 as usize];
    x2 = viewangletox[angle2 as usize];
    if x1 == x2 {
        return;
    }
    backsector = (*line).backsector;
    if !backsector.is_null() {
        if !((*backsector).ceilingheight <= (*frontsector).floorheight
            || (*backsector).floorheight >= (*frontsector).ceilingheight)
        {
            if !((*backsector).ceilingheight != (*frontsector).ceilingheight
                || (*backsector).floorheight != (*frontsector).floorheight)
            {
                if (*backsector).ceilingpic as ::core::ffi::c_int
                    == (*frontsector).ceilingpic as ::core::ffi::c_int
                    && (*backsector).floorpic as ::core::ffi::c_int
                        == (*frontsector).floorpic as ::core::ffi::c_int
                    && (*backsector).lightlevel as ::core::ffi::c_int
                        == (*frontsector).lightlevel as ::core::ffi::c_int
                    && (*(*curline).sidedef).midtexture as ::core::ffi::c_int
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
pub static mut checkcoord: [[::core::ffi::c_int; 4]; 12] = [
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
];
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
    if viewx <= *bspcoord.offset(BOXLEFT as ::core::ffi::c_int as isize) {
        boxx = 0 as ::core::ffi::c_int;
    } else if viewx < *bspcoord.offset(BOXRIGHT as ::core::ffi::c_int as isize) {
        boxx = 1 as ::core::ffi::c_int;
    } else {
        boxx = 2 as ::core::ffi::c_int;
    }
    if viewy >= *bspcoord.offset(BOXTOP as ::core::ffi::c_int as isize) {
        boxy = 0 as ::core::ffi::c_int;
    } else if viewy > *bspcoord.offset(BOXBOTTOM as ::core::ffi::c_int as isize) {
        boxy = 1 as ::core::ffi::c_int;
    } else {
        boxy = 2 as ::core::ffi::c_int;
    }
    boxpos = (boxy << 2 as ::core::ffi::c_int) + boxx;
    if boxpos == 5 as ::core::ffi::c_int {
        return true_0 as boolean;
    }
    x1 = *bspcoord.offset(checkcoord[boxpos as usize][0 as ::core::ffi::c_int as usize] as isize);
    y1 = *bspcoord.offset(checkcoord[boxpos as usize][1 as ::core::ffi::c_int as usize] as isize);
    x2 = *bspcoord.offset(checkcoord[boxpos as usize][2 as ::core::ffi::c_int as usize] as isize);
    y2 = *bspcoord.offset(checkcoord[boxpos as usize][3 as ::core::ffi::c_int as usize] as isize);
    angle1 = R_PointToAngle(x1, y1).wrapping_sub(viewangle);
    angle2 = R_PointToAngle(x2, y2).wrapping_sub(viewangle);
    span = angle1.wrapping_sub(angle2);
    if span >= ANG180 {
        return true_0 as boolean;
    }
    tspan = angle1.wrapping_add(clipangle);
    if tspan > (2 as angle_t).wrapping_mul(clipangle) {
        tspan = tspan.wrapping_sub((2 as angle_t).wrapping_mul(clipangle));
        if tspan >= span {
            return false_0 as boolean;
        }
        angle1 = clipangle;
    }
    tspan = clipangle.wrapping_sub(angle2);
    if tspan > (2 as angle_t).wrapping_mul(clipangle) {
        tspan = tspan.wrapping_sub((2 as angle_t).wrapping_mul(clipangle));
        if tspan >= span {
            return false_0 as boolean;
        }
        angle2 = clipangle.wrapping_neg();
    }
    angle1 = angle1.wrapping_add(ANG90 as angle_t) >> ANGLETOFINESHIFT;
    angle2 = angle2.wrapping_add(ANG90 as angle_t) >> ANGLETOFINESHIFT;
    sx1 = viewangletox[angle1 as usize];
    sx2 = viewangletox[angle2 as usize];
    if sx1 == sx2 {
        return false_0 as boolean;
    }
    sx2 -= 1;
    start = &raw mut solidsegs as *mut cliprange_t;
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
    if num >= numsubsectors {
        I_Error(
            b"R_Subsector: ss %i with numss = %i\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            num,
            numsubsectors,
        );
    }
    sscount += 1;
    sub = subsectors.offset(num as isize) as *mut subsector_t;
    frontsector = (*sub).sector;
    count = (*sub).numlines as ::core::ffi::c_int;
    line = segs.offset((*sub).firstline as isize) as *mut seg_t;
    if (*frontsector).floorheight < viewz {
        floorplane = R_FindPlane(
            (*frontsector).floorheight,
            (*frontsector).floorpic as ::core::ffi::c_int,
            (*frontsector).lightlevel as ::core::ffi::c_int,
        );
    } else {
        floorplane = ::core::ptr::null_mut::<visplane_t>();
    }
    if (*frontsector).ceilingheight > viewz
        || (*frontsector).ceilingpic as ::core::ffi::c_int == skyflatnum
    {
        ceilingplane = R_FindPlane(
            (*frontsector).ceilingheight,
            (*frontsector).ceilingpic as ::core::ffi::c_int,
            (*frontsector).lightlevel as ::core::ffi::c_int,
        );
    } else {
        ceilingplane = ::core::ptr::null_mut::<visplane_t>();
    }
    R_AddSprites(frontsector);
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
    bsp = nodes.offset(bspnum as isize) as *mut node_t;
    side = R_PointOnSide(viewx, viewy, bsp);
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
