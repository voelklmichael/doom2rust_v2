use crate::types::*;
extern "C" {
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn I_Error(error: *mut ::core::ffi::c_char, ...);
    fn W_CacheLumpNum(
        lump: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn W_ReleaseLumpNum(lump: ::core::ffi::c_int);
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn FixedMul(a: fixed_t, b: fixed_t) -> fixed_t;
    fn FixedDiv(a: fixed_t, b: fixed_t) -> fixed_t;
    static finesine: [fixed_t; 10240];
    static mut finecosine: *const fixed_t;
    static mut skyflatnum: ::core::ffi::c_int;
    static mut colormaps: *mut lighttable_t;
    static mut viewwidth: ::core::ffi::c_int;
    static mut viewheight: ::core::ffi::c_int;
    static mut firstflat: ::core::ffi::c_int;
    static mut flattranslation: *mut ::core::ffi::c_int;
    static mut viewx: fixed_t;
    static mut viewy: fixed_t;
    static mut viewz: fixed_t;
    static mut viewangle: angle_t;
    static mut xtoviewangle: [angle_t; 321];
    fn R_GetColumn(tex: ::core::ffi::c_int, col: ::core::ffi::c_int) -> *mut byte;
    static mut centerxfrac: fixed_t;
    static mut zlight: [[*mut lighttable_t; 128]; 16];
    static mut extralight: ::core::ffi::c_int;
    static mut fixedcolormap: *mut lighttable_t;
    static mut detailshift: ::core::ffi::c_int;
    static mut colfunc: Option<unsafe extern "C" fn() -> ()>;
    static mut spanfunc: Option<unsafe extern "C" fn() -> ()>;
    static mut drawsegs: [drawseg_t; 256];
    static mut ds_p: *mut drawseg_t;
    static mut pspriteiscale: fixed_t;
    static mut dc_colormap: *mut lighttable_t;
    static mut dc_x: ::core::ffi::c_int;
    static mut dc_yl: ::core::ffi::c_int;
    static mut dc_yh: ::core::ffi::c_int;
    static mut dc_iscale: fixed_t;
    static mut dc_texturemid: fixed_t;
    static mut dc_source: *mut byte;
    static mut ds_y: ::core::ffi::c_int;
    static mut ds_x1: ::core::ffi::c_int;
    static mut ds_x2: ::core::ffi::c_int;
    static mut ds_colormap: *mut lighttable_t;
    static mut ds_xfrac: fixed_t;
    static mut ds_yfrac: fixed_t;
    static mut ds_xstep: fixed_t;
    static mut ds_ystep: fixed_t;
    static mut ds_source: *mut byte;
    static mut skytexture: ::core::ffi::c_int;
    static mut skytexturemid: ::core::ffi::c_int;
}
#[no_mangle]
pub static mut floorfunc: planefunction_t = None;
#[no_mangle]
pub static mut ceilingfunc: planefunction_t = None;
#[no_mangle]
pub static mut visplanes: [visplane_t; 128] = [visplane_t {
    height: 0,
    picnum: 0,
    lightlevel: 0,
    minx: 0,
    maxx: 0,
    pad1: 0,
    top: [0; 320],
    pad2: 0,
    pad3: 0,
    bottom: [0; 320],
    pad4: 0,
}; 128];
#[no_mangle]
pub static mut lastvisplane: *mut visplane_t = ::core::ptr::null::<visplane_t>() as *mut visplane_t;
#[no_mangle]
pub static mut floorplane: *mut visplane_t = ::core::ptr::null::<visplane_t>() as *mut visplane_t;
#[no_mangle]
pub static mut ceilingplane: *mut visplane_t = ::core::ptr::null::<visplane_t>() as *mut visplane_t;
#[no_mangle]
pub static mut openings: [::core::ffi::c_short; 20480] = [0; 20480];
#[no_mangle]
pub static mut lastopening: *mut ::core::ffi::c_short =
    ::core::ptr::null::<::core::ffi::c_short>() as *mut ::core::ffi::c_short;
#[no_mangle]
pub static mut floorclip: [::core::ffi::c_short; 320] = [0; 320];
#[no_mangle]
pub static mut ceilingclip: [::core::ffi::c_short; 320] = [0; 320];
#[no_mangle]
pub static mut spanstart: [::core::ffi::c_int; 200] = [0; 200];
#[no_mangle]
pub static mut spanstop: [::core::ffi::c_int; 200] = [0; 200];
#[no_mangle]
pub static mut planezlight: *mut *mut lighttable_t =
    ::core::ptr::null::<*mut lighttable_t>() as *mut *mut lighttable_t;
#[no_mangle]
pub static mut planeheight: fixed_t = 0;
#[no_mangle]
pub static mut yslope: [fixed_t; 200] = [0; 200];
#[no_mangle]
pub static mut distscale: [fixed_t; 320] = [0; 320];
#[no_mangle]
pub static mut basexscale: fixed_t = 0;
#[no_mangle]
pub static mut baseyscale: fixed_t = 0;
#[no_mangle]
pub static mut cachedheight: [fixed_t; 200] = [0; 200];
#[no_mangle]
pub static mut cacheddistance: [fixed_t; 200] = [0; 200];
#[no_mangle]
pub static mut cachedxstep: [fixed_t; 200] = [0; 200];
#[no_mangle]
pub static mut cachedystep: [fixed_t; 200] = [0; 200];
#[no_mangle]
pub unsafe extern "C" fn R_InitPlanes() {}
#[no_mangle]
pub unsafe extern "C" fn R_MapPlane(
    mut y: ::core::ffi::c_int,
    mut x1: ::core::ffi::c_int,
    mut x2: ::core::ffi::c_int,
) {
    let mut angle: angle_t = 0;
    let mut distance: fixed_t = 0;
    let mut length: fixed_t = 0;
    let mut index: ::core::ffi::c_uint = 0;
    if x2 < x1 || x1 < 0 as ::core::ffi::c_int || x2 >= viewwidth || y > viewheight {
        I_Error(
            b"R_MapPlane: %i, %i at %i\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            x1,
            x2,
            y,
        );
    }
    if planeheight != cachedheight[y as usize] {
        cachedheight[y as usize] = planeheight;
        cacheddistance[y as usize] = FixedMul(planeheight, yslope[y as usize]);
        distance = cacheddistance[y as usize];
        cachedxstep[y as usize] = FixedMul(distance, basexscale);
        ds_xstep = cachedxstep[y as usize];
        cachedystep[y as usize] = FixedMul(distance, baseyscale);
        ds_ystep = cachedystep[y as usize];
    } else {
        distance = cacheddistance[y as usize];
        ds_xstep = cachedxstep[y as usize];
        ds_ystep = cachedystep[y as usize];
    }
    length = FixedMul(distance, distscale[x1 as usize]);
    angle = viewangle.wrapping_add(xtoviewangle[x1 as usize]) >> ANGLETOFINESHIFT;
    ds_xfrac = viewx + FixedMul(*finecosine.offset(angle as isize), length);
    ds_yfrac = -viewy - FixedMul(finesine[angle as usize], length);
    if !fixedcolormap.is_null() {
        ds_colormap = fixedcolormap;
    } else {
        index = (distance >> LIGHTZSHIFT) as ::core::ffi::c_uint;
        if index >= MAXLIGHTZ as ::core::ffi::c_uint {
            index = (MAXLIGHTZ - 1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
        }
        ds_colormap = *planezlight.offset(index as isize);
    }
    ds_y = y;
    ds_x1 = x1;
    ds_x2 = x2;
    spanfunc.expect("non-null function pointer")();
}
#[no_mangle]
pub unsafe extern "C" fn R_ClearPlanes() {
    let mut i: ::core::ffi::c_int = 0;
    let mut angle: angle_t = 0;
    i = 0 as ::core::ffi::c_int;
    while i < viewwidth {
        floorclip[i as usize] = viewheight as ::core::ffi::c_short;
        ceilingclip[i as usize] = -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
        i += 1;
    }
    lastvisplane = &raw mut visplanes as *mut visplane_t;
    lastopening = &raw mut openings as *mut ::core::ffi::c_short;
    memset(
        &raw mut cachedheight as *mut fixed_t as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[fixed_t; 200]>() as size_t,
    );
    angle = viewangle.wrapping_sub(ANG90 as angle_t) >> ANGLETOFINESHIFT;
    basexscale = FixedDiv(*finecosine.offset(angle as isize), centerxfrac);
    baseyscale = -FixedDiv(finesine[angle as usize], centerxfrac);
}
#[no_mangle]
pub unsafe extern "C" fn R_FindPlane(
    mut height: fixed_t,
    mut picnum: ::core::ffi::c_int,
    mut lightlevel: ::core::ffi::c_int,
) -> *mut visplane_t {
    let mut check: *mut visplane_t = ::core::ptr::null_mut::<visplane_t>();
    if picnum == skyflatnum {
        height = 0 as ::core::ffi::c_int as fixed_t;
        lightlevel = 0 as ::core::ffi::c_int;
    }
    check = &raw mut visplanes as *mut visplane_t;
    while check < lastvisplane {
        if height == (*check).height
            && picnum == (*check).picnum
            && lightlevel == (*check).lightlevel
        {
            break;
        }
        check = check.offset(1);
    }
    if check < lastvisplane {
        return check;
    }
    if lastvisplane.offset_from(&raw mut visplanes as *mut visplane_t) as ::core::ffi::c_long
        == MAXVISPLANES as ::core::ffi::c_long
    {
        I_Error(
            b"R_FindPlane: no more visplanes\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    lastvisplane = lastvisplane.offset(1);
    (*check).height = height;
    (*check).picnum = picnum;
    (*check).lightlevel = lightlevel;
    (*check).minx = SCREENWIDTH;
    (*check).maxx = -(1 as ::core::ffi::c_int);
    memset(
        &raw mut (*check).top as *mut byte as *mut ::core::ffi::c_void,
        0xff as ::core::ffi::c_int,
        ::core::mem::size_of::<[byte; 320]>() as size_t,
    );
    return check;
}
#[no_mangle]
pub unsafe extern "C" fn R_CheckPlane(
    mut pl: *mut visplane_t,
    mut start: ::core::ffi::c_int,
    mut stop: ::core::ffi::c_int,
) -> *mut visplane_t {
    let mut intrl: ::core::ffi::c_int = 0;
    let mut intrh: ::core::ffi::c_int = 0;
    let mut unionl: ::core::ffi::c_int = 0;
    let mut unionh: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_int = 0;
    if start < (*pl).minx {
        intrl = (*pl).minx;
        unionl = start;
    } else {
        unionl = (*pl).minx;
        intrl = start;
    }
    if stop > (*pl).maxx {
        intrh = (*pl).maxx;
        unionh = stop;
    } else {
        unionh = (*pl).maxx;
        intrh = stop;
    }
    x = intrl;
    while x <= intrh {
        if (*pl).top[x as usize] as ::core::ffi::c_int != 0xff as ::core::ffi::c_int {
            break;
        }
        x += 1;
    }
    if x > intrh {
        (*pl).minx = unionl;
        (*pl).maxx = unionh;
        return pl;
    }
    (*lastvisplane).height = (*pl).height;
    (*lastvisplane).picnum = (*pl).picnum;
    (*lastvisplane).lightlevel = (*pl).lightlevel;
    let fresh0 = lastvisplane;
    lastvisplane = lastvisplane.offset(1);
    pl = fresh0;
    (*pl).minx = start;
    (*pl).maxx = stop;
    memset(
        &raw mut (*pl).top as *mut byte as *mut ::core::ffi::c_void,
        0xff as ::core::ffi::c_int,
        ::core::mem::size_of::<[byte; 320]>() as size_t,
    );
    return pl;
}
#[no_mangle]
pub unsafe extern "C" fn R_MakeSpans(
    mut x: ::core::ffi::c_int,
    mut t1: ::core::ffi::c_int,
    mut b1: ::core::ffi::c_int,
    mut t2: ::core::ffi::c_int,
    mut b2: ::core::ffi::c_int,
) {
    while t1 < t2 && t1 <= b1 {
        R_MapPlane(t1, spanstart[t1 as usize], x - 1 as ::core::ffi::c_int);
        t1 += 1;
    }
    while b1 > b2 && b1 >= t1 {
        R_MapPlane(b1, spanstart[b1 as usize], x - 1 as ::core::ffi::c_int);
        b1 -= 1;
    }
    while t2 < t1 && t2 <= b2 {
        spanstart[t2 as usize] = x;
        t2 += 1;
    }
    while b2 > b1 && b2 >= t2 {
        spanstart[b2 as usize] = x;
        b2 -= 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_DrawPlanes() {
    let mut pl: *mut visplane_t = ::core::ptr::null_mut::<visplane_t>();
    let mut light: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_int = 0;
    let mut stop: ::core::ffi::c_int = 0;
    let mut angle: ::core::ffi::c_int = 0;
    let mut lumpnum: ::core::ffi::c_int = 0;
    if ds_p.offset_from(&raw mut drawsegs as *mut drawseg_t) as ::core::ffi::c_long
        > MAXDRAWSEGS as ::core::ffi::c_long
    {
        I_Error(
            b"R_DrawPlanes: drawsegs overflow (%i)\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            ds_p.offset_from(&raw mut drawsegs as *mut drawseg_t) as ::core::ffi::c_long,
        );
    }
    if lastvisplane.offset_from(&raw mut visplanes as *mut visplane_t) as ::core::ffi::c_long
        > MAXVISPLANES as ::core::ffi::c_long
    {
        I_Error(
            b"R_DrawPlanes: visplane overflow (%i)\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            lastvisplane.offset_from(&raw mut visplanes as *mut visplane_t) as ::core::ffi::c_long,
        );
    }
    if lastopening.offset_from(&raw mut openings as *mut ::core::ffi::c_short)
        as ::core::ffi::c_long
        > (SCREENWIDTH * 64 as ::core::ffi::c_int) as ::core::ffi::c_long
    {
        I_Error(
            b"R_DrawPlanes: opening overflow (%i)\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            lastopening.offset_from(&raw mut openings as *mut ::core::ffi::c_short)
                as ::core::ffi::c_long,
        );
    }
    pl = &raw mut visplanes as *mut visplane_t;
    while pl < lastvisplane {
        if !((*pl).minx > (*pl).maxx) {
            if (*pl).picnum == skyflatnum {
                dc_iscale = pspriteiscale >> detailshift;
                dc_colormap = colormaps;
                dc_texturemid = skytexturemid as fixed_t;
                x = (*pl).minx;
                while x <= (*pl).maxx {
                    dc_yl = (*pl).top[x as usize] as ::core::ffi::c_int;
                    dc_yh = (*pl).bottom[x as usize] as ::core::ffi::c_int;
                    if dc_yl <= dc_yh {
                        angle = (viewangle.wrapping_add(xtoviewangle[x as usize])
                            >> ANGLETOSKYSHIFT)
                            as ::core::ffi::c_int;
                        dc_x = x;
                        dc_source = R_GetColumn(skytexture, angle);
                        colfunc.expect("non-null function pointer")();
                    }
                    x += 1;
                }
            } else {
                lumpnum = firstflat + *flattranslation.offset((*pl).picnum as isize);
                ds_source = W_CacheLumpNum(lumpnum, PU_STATIC as ::core::ffi::c_int) as *mut byte;
                planeheight = abs((*pl).height as ::core::ffi::c_int - viewz as ::core::ffi::c_int)
                    as fixed_t;
                light = ((*pl).lightlevel >> LIGHTSEGSHIFT) + extralight;
                if light >= LIGHTLEVELS {
                    light = LIGHTLEVELS - 1 as ::core::ffi::c_int;
                }
                if light < 0 as ::core::ffi::c_int {
                    light = 0 as ::core::ffi::c_int;
                }
                planezlight = &raw mut *(&raw mut zlight as *mut [*mut lighttable_t; 128])
                    .offset(light as isize) as *mut *mut lighttable_t;
                *(&raw mut (*pl).top as *mut byte).offset((((*pl).maxx + 1 as ::core::ffi::c_int)) as isize) = 0xff as byte;
                *(&raw mut (*pl).top as *mut byte).offset((((*pl).minx - 1 as ::core::ffi::c_int)) as isize) = 0xff as byte;
                stop = (*pl).maxx + 1 as ::core::ffi::c_int;
                x = (*pl).minx;
                while x <= stop {
                    R_MakeSpans(
                        x,
                        *(&raw mut (*pl).top as *mut byte).offset(((x - 1 as ::core::ffi::c_int)) as isize) as ::core::ffi::c_int,
                        *(&raw mut (*pl).bottom as *mut byte).offset(((x - 1 as ::core::ffi::c_int)) as isize) as ::core::ffi::c_int,
                        *(&raw mut (*pl).top as *mut byte).offset((x) as isize) as ::core::ffi::c_int,
                        *(&raw mut (*pl).bottom as *mut byte).offset((x) as isize) as ::core::ffi::c_int,
                    );
                    x += 1;
                }
                W_ReleaseLumpNum(lumpnum);
            }
        }
        pl = pl.offset(1);
    }
}
