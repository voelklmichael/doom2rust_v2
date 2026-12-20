use crate::types::*;
extern "C" {
    fn I_Error(error: *mut ::core::ffi::c_char, ...);
    fn FixedMul(a: fixed_t, b: fixed_t) -> fixed_t;
    fn FixedDiv(a: fixed_t, b: fixed_t) -> fixed_t;
    static mut segs: *mut seg_t;
    static mut numsectors: ::core::ffi::c_int;
    static mut sectors: *mut sector_t;
    static mut numsubsectors: ::core::ffi::c_int;
    static mut subsectors: *mut subsector_t;
    static mut numnodes: ::core::ffi::c_int;
    static mut nodes: *mut node_t;
    static mut validcount: ::core::ffi::c_int;
    static mut rejectmatrix: *mut byte;
}
#[no_mangle]
pub static mut sightzstart: fixed_t = 0;
#[no_mangle]
pub static mut topslope: fixed_t = 0;
#[no_mangle]
pub static mut bottomslope: fixed_t = 0;
#[no_mangle]
pub static mut strace: divline_t = divline_t {
    x: 0,
    y: 0,
    dx: 0,
    dy: 0,
};
#[no_mangle]
pub static mut t2x: fixed_t = 0;
#[no_mangle]
pub static mut t2y: fixed_t = 0;
#[no_mangle]
pub static mut sightcounts: [::core::ffi::c_int; 2] = [0; 2];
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
pub unsafe extern "C" fn P_CrossSubsector(mut num: ::core::ffi::c_int) -> boolean {
    let mut seg: *mut seg_t = ::core::ptr::null_mut::<seg_t>();
    let mut line: *mut line_t = ::core::ptr::null_mut::<line_t>();
    let mut s1: ::core::ffi::c_int = 0;
    let mut s2: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut sub: *mut subsector_t = ::core::ptr::null_mut::<subsector_t>();
    let mut front: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut back: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut opentop: fixed_t = 0;
    let mut openbottom: fixed_t = 0;
    let mut divl: divline_t = divline_t {
        x: 0,
        y: 0,
        dx: 0,
        dy: 0,
    };
    let mut v1: *mut vertex_t = ::core::ptr::null_mut::<vertex_t>();
    let mut v2: *mut vertex_t = ::core::ptr::null_mut::<vertex_t>();
    let mut frac: fixed_t = 0;
    let mut slope: fixed_t = 0;
    if num >= numsubsectors {
        I_Error(
            b"P_CrossSubsector: ss %i with numss = %i\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            num,
            numsubsectors,
        );
    }
    sub = subsectors.offset(num as isize) as *mut subsector_t;
    count = (*sub).numlines as ::core::ffi::c_int;
    seg = segs.offset((*sub).firstline as isize) as *mut seg_t;
    while count != 0 {
        line = (*seg).linedef;
        if !((*line).validcount == validcount) {
            (*line).validcount = validcount;
            v1 = (*line).v1;
            v2 = (*line).v2;
            s1 = P_DivlineSide((*v1).x, (*v1).y, &raw mut strace);
            s2 = P_DivlineSide((*v2).x, (*v2).y, &raw mut strace);
            if !(s1 == s2) {
                divl.x = (*v1).x;
                divl.y = (*v1).y;
                divl.dx = (*v2).x - (*v1).x;
                divl.dy = (*v2).y - (*v1).y;
                s1 = P_DivlineSide(strace.x, strace.y, &raw mut divl);
                s2 = P_DivlineSide(t2x, t2y, &raw mut divl);
                if !(s1 == s2) {
                    if (*line).backsector.is_null() {
                        return false_0 as boolean;
                    }
                    if (*line).flags as ::core::ffi::c_int & ML_TWOSIDED == 0 {
                        return false_0 as boolean;
                    }
                    front = (*seg).frontsector;
                    back = (*seg).backsector;
                    if !((*front).floorheight == (*back).floorheight
                        && (*front).ceilingheight == (*back).ceilingheight)
                    {
                        if (*front).ceilingheight < (*back).ceilingheight {
                            opentop = (*front).ceilingheight;
                        } else {
                            opentop = (*back).ceilingheight;
                        }
                        if (*front).floorheight > (*back).floorheight {
                            openbottom = (*front).floorheight;
                        } else {
                            openbottom = (*back).floorheight;
                        }
                        if openbottom >= opentop {
                            return false_0 as boolean;
                        }
                        frac = P_InterceptVector2(&raw mut strace, &raw mut divl);
                        if (*front).floorheight != (*back).floorheight {
                            slope = FixedDiv(openbottom - sightzstart, frac);
                            if slope > bottomslope {
                                bottomslope = slope;
                            }
                        }
                        if (*front).ceilingheight != (*back).ceilingheight {
                            slope = FixedDiv(opentop - sightzstart, frac);
                            if slope < topslope {
                                topslope = slope;
                            }
                        }
                        if topslope <= bottomslope {
                            return false_0 as boolean;
                        }
                    }
                }
            }
        }
        seg = seg.offset(1);
        count -= 1;
    }
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_CrossBSPNode(mut bspnum: ::core::ffi::c_int) -> boolean {
    let mut bsp: *mut node_t = ::core::ptr::null_mut::<node_t>();
    let mut side: ::core::ffi::c_int = 0;
    if bspnum & NF_SUBSECTOR != 0 {
        if bspnum == -(1 as ::core::ffi::c_int) {
            return P_CrossSubsector(0 as ::core::ffi::c_int);
        } else {
            return P_CrossSubsector(bspnum & !NF_SUBSECTOR);
        }
    }
    bsp = nodes.offset(bspnum as isize) as *mut node_t;
    side = P_DivlineSide(strace.x, strace.y, bsp as *mut divline_t);
    if side == 2 as ::core::ffi::c_int {
        side = 0 as ::core::ffi::c_int;
    }
    if P_CrossBSPNode((*bsp).children[side as usize] as ::core::ffi::c_int) == 0 {
        return false_0 as boolean;
    }
    if side == P_DivlineSide(t2x, t2y, bsp as *mut divline_t) {
        return true_0 as boolean;
    }
    return P_CrossBSPNode(
        (*bsp).children[(side ^ 1 as ::core::ffi::c_int) as usize] as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn P_CheckSight(mut t1: *mut mobj_t, mut t2: *mut mobj_t) -> boolean {
    let mut s1: ::core::ffi::c_int = 0;
    let mut s2: ::core::ffi::c_int = 0;
    let mut pnum: ::core::ffi::c_int = 0;
    let mut bytenum: ::core::ffi::c_int = 0;
    let mut bitnum: ::core::ffi::c_int = 0;
    s1 =
        (*(*t1).subsector).sector.offset_from(sectors) as ::core::ffi::c_long as ::core::ffi::c_int;
    s2 =
        (*(*t2).subsector).sector.offset_from(sectors) as ::core::ffi::c_long as ::core::ffi::c_int;
    pnum = s1 * numsectors + s2;
    bytenum = pnum >> 3 as ::core::ffi::c_int;
    bitnum = (1 as ::core::ffi::c_int) << (pnum & 7 as ::core::ffi::c_int);
    if *rejectmatrix.offset(bytenum as isize) as ::core::ffi::c_int & bitnum != 0 {
        sightcounts[0 as ::core::ffi::c_int as usize] += 1;
        return false_0 as boolean;
    }
    sightcounts[1 as ::core::ffi::c_int as usize] += 1;
    validcount += 1;
    sightzstart = (*t1).z + (*t1).height - ((*t1).height >> 2 as ::core::ffi::c_int);
    topslope = (*t2).z + (*t2).height - sightzstart;
    bottomslope = (*t2).z - sightzstart;
    strace.x = (*t1).x;
    strace.y = (*t1).y;
    t2x = (*t2).x;
    t2y = (*t2).y;
    strace.dx = (*t2).x - (*t1).x;
    strace.dy = (*t2).y - (*t1).y;
    return P_CrossBSPNode(numnodes - 1 as ::core::ffi::c_int);
}
