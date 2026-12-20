use crate::types::*;
use crate::src::i_system::{I_Error};
use crate::src::m_fixed::{FixedDiv, FixedMul};
use crate::src::r_data::{R_GetColumn};
use crate::src::w_wad::{W_CacheLumpNum, W_ReleaseLumpNum};
use crate::src::game::{GameState};
extern "C" {
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn R_InitPlanes() {}
#[no_mangle]
pub unsafe extern "C" fn R_MapPlane(g: &mut GameState, 
    mut y: ::core::ffi::c_int,
    mut x1: ::core::ffi::c_int,
    mut x2: ::core::ffi::c_int,
) {
    let mut angle: angle_t = 0;
    let mut distance: fixed_t = 0;
    let mut length: fixed_t = 0;
    let mut index: ::core::ffi::c_uint = 0;
    if x2 < x1 || x1 < 0 as ::core::ffi::c_int || x2 >= g.r_draw.viewwidth || y > g.r_draw.viewheight {
        I_Error(g, 
            b"R_MapPlane: %i, %i at %i\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            x1,
            x2,
            y,
        );
    }
    if g.r_plane.planeheight != g.r_plane.cachedheight[y as usize] {
        g.r_plane.cachedheight[y as usize] = g.r_plane.planeheight;
        g.r_plane.cacheddistance[y as usize] = FixedMul(g.r_plane.planeheight, g.r_plane.yslope[y as usize]);
        distance = g.r_plane.cacheddistance[y as usize];
        g.r_plane.cachedxstep[y as usize] = FixedMul(distance, g.r_plane.basexscale);
        g.r_draw.ds_xstep = g.r_plane.cachedxstep[y as usize];
        g.r_plane.cachedystep[y as usize] = FixedMul(distance, g.r_plane.baseyscale);
        g.r_draw.ds_ystep = g.r_plane.cachedystep[y as usize];
    } else {
        distance = g.r_plane.cacheddistance[y as usize];
        g.r_draw.ds_xstep = g.r_plane.cachedxstep[y as usize];
        g.r_draw.ds_ystep = g.r_plane.cachedystep[y as usize];
    }
    length = FixedMul(distance, g.r_plane.distscale[x1 as usize]);
    angle = g.r_main.viewangle.wrapping_add(g.r_main.xtoviewangle[x1 as usize]) >> ANGLETOFINESHIFT;
    g.r_draw.ds_xfrac = g.r_main.viewx + FixedMul(*g.tables.finecosine.offset(angle as isize), length);
    g.r_draw.ds_yfrac = -g.r_main.viewy - FixedMul(g.tables.finesine[angle as usize], length);
    if !g.r_main.fixedcolormap.is_null() {
        g.r_draw.ds_colormap = g.r_main.fixedcolormap;
    } else {
        index = (distance >> LIGHTZSHIFT) as ::core::ffi::c_uint;
        if index >= MAXLIGHTZ as ::core::ffi::c_uint {
            index = (MAXLIGHTZ - 1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
        }
        g.r_draw.ds_colormap = *g.r_plane.planezlight.offset(index as isize);
    }
    g.r_draw.ds_y = y;
    g.r_draw.ds_x1 = x1;
    g.r_draw.ds_x2 = x2;
    g.r_main.spanfunc.expect("non-null function pointer")(g);
}
#[no_mangle]
pub unsafe extern "C" fn R_ClearPlanes(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    let mut angle: angle_t = 0;
    i = 0 as ::core::ffi::c_int;
    while i < g.r_draw.viewwidth {
        g.r_plane.floorclip[i as usize] = g.r_draw.viewheight as ::core::ffi::c_short;
        g.r_plane.ceilingclip[i as usize] = -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
        i += 1;
    }
    g.r_plane.lastvisplane = &raw mut g.r_plane.visplanes as *mut visplane_t;
    g.r_plane.lastopening = &raw mut g.r_plane.openings as *mut ::core::ffi::c_short;
    memset(
        &raw mut g.r_plane.cachedheight as *mut fixed_t as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[fixed_t; 200]>() as size_t,
    );
    angle = g.r_main.viewangle.wrapping_sub(ANG90 as angle_t) >> ANGLETOFINESHIFT;
    g.r_plane.basexscale = FixedDiv(*g.tables.finecosine.offset(angle as isize), g.r_main.centerxfrac);
    g.r_plane.baseyscale = -FixedDiv(g.tables.finesine[angle as usize], g.r_main.centerxfrac);
}
#[no_mangle]
pub unsafe extern "C" fn R_FindPlane(g: &mut GameState, 
    mut height: fixed_t,
    mut picnum: ::core::ffi::c_int,
    mut lightlevel: ::core::ffi::c_int,
) -> *mut visplane_t {
    let mut check: *mut visplane_t = ::core::ptr::null_mut::<visplane_t>();
    if picnum == g.r_sky.skyflatnum {
        height = 0 as ::core::ffi::c_int as fixed_t;
        lightlevel = 0 as ::core::ffi::c_int;
    }
    check = &raw mut g.r_plane.visplanes as *mut visplane_t;
    while check < g.r_plane.lastvisplane {
        if height == (*check).height
            && picnum == (*check).picnum
            && lightlevel == (*check).lightlevel
        {
            break;
        }
        check = check.offset(1);
    }
    if check < g.r_plane.lastvisplane {
        return check;
    }
    if g.r_plane.lastvisplane.offset_from(&raw mut g.r_plane.visplanes as *mut visplane_t) as ::core::ffi::c_long
        == MAXVISPLANES as ::core::ffi::c_long
    {
        I_Error(g, 
            b"R_FindPlane: no more visplanes\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    g.r_plane.lastvisplane = g.r_plane.lastvisplane.offset(1);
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
pub unsafe extern "C" fn R_CheckPlane(g: &mut GameState, 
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
    (*g.r_plane.lastvisplane).height = (*pl).height;
    (*g.r_plane.lastvisplane).picnum = (*pl).picnum;
    (*g.r_plane.lastvisplane).lightlevel = (*pl).lightlevel;
    let fresh0 = g.r_plane.lastvisplane;
    g.r_plane.lastvisplane = g.r_plane.lastvisplane.offset(1);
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
pub unsafe extern "C" fn R_MakeSpans(g: &mut GameState, 
    mut x: ::core::ffi::c_int,
    mut t1: ::core::ffi::c_int,
    mut b1: ::core::ffi::c_int,
    mut t2: ::core::ffi::c_int,
    mut b2: ::core::ffi::c_int,
) {
    while t1 < t2 && t1 <= b1 {
        R_MapPlane(g.alias(), t1, g.r_plane.spanstart[t1 as usize], x - 1 as ::core::ffi::c_int);
        t1 += 1;
    }
    while b1 > b2 && b1 >= t1 {
        R_MapPlane(g.alias(), b1, g.r_plane.spanstart[b1 as usize], x - 1 as ::core::ffi::c_int);
        b1 -= 1;
    }
    while t2 < t1 && t2 <= b2 {
        g.r_plane.spanstart[t2 as usize] = x;
        t2 += 1;
    }
    while b2 > b1 && b2 >= t2 {
        g.r_plane.spanstart[b2 as usize] = x;
        b2 -= 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_DrawPlanes(g: &mut GameState) {
    let mut pl: *mut visplane_t = ::core::ptr::null_mut::<visplane_t>();
    let mut light: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_int = 0;
    let mut stop: ::core::ffi::c_int = 0;
    let mut angle: ::core::ffi::c_int = 0;
    let mut lumpnum: ::core::ffi::c_int = 0;
    if g.r_bsp.ds_p.offset_from(&raw mut g.r_bsp.drawsegs as *mut drawseg_t) as ::core::ffi::c_long
        > MAXDRAWSEGS as ::core::ffi::c_long
    {
        I_Error(g.alias(), 
            b"R_DrawPlanes: drawsegs overflow (%i)\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            g.r_bsp.ds_p.offset_from(&raw mut g.r_bsp.drawsegs as *mut drawseg_t) as ::core::ffi::c_long,
        );
    }
    if g.r_plane.lastvisplane.offset_from(&raw mut g.r_plane.visplanes as *mut visplane_t) as ::core::ffi::c_long
        > MAXVISPLANES as ::core::ffi::c_long
    {
        I_Error(g.alias(), 
            b"R_DrawPlanes: visplane overflow (%i)\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            g.r_plane.lastvisplane.offset_from(&raw mut g.r_plane.visplanes as *mut visplane_t) as ::core::ffi::c_long,
        );
    }
    if g.r_plane.lastopening.offset_from(&raw mut g.r_plane.openings as *mut ::core::ffi::c_short)
        as ::core::ffi::c_long
        > (SCREENWIDTH * 64 as ::core::ffi::c_int) as ::core::ffi::c_long
    {
        I_Error(g.alias(), 
            b"R_DrawPlanes: opening overflow (%i)\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            g.r_plane.lastopening.offset_from(&raw mut g.r_plane.openings as *mut ::core::ffi::c_short)
                as ::core::ffi::c_long,
        );
    }
    pl = &raw mut g.r_plane.visplanes as *mut visplane_t;
    while pl < g.r_plane.lastvisplane {
        if !((*pl).minx > (*pl).maxx) {
            if (*pl).picnum == g.r_sky.skyflatnum {
                g.r_draw.dc_iscale = g.r_things.pspriteiscale >> g.r_main.detailshift;
                g.r_draw.dc_colormap = g.r_data.colormaps;
                g.r_draw.dc_texturemid = g.r_sky.skytexturemid as fixed_t;
                x = (*pl).minx;
                while x <= (*pl).maxx {
                    g.r_draw.dc_yl = (*pl).top[x as usize] as ::core::ffi::c_int;
                    g.r_draw.dc_yh = (*pl).bottom[x as usize] as ::core::ffi::c_int;
                    if g.r_draw.dc_yl <= g.r_draw.dc_yh {
                        angle = (g.r_main.viewangle.wrapping_add(g.r_main.xtoviewangle[x as usize])
                            >> ANGLETOSKYSHIFT)
                            as ::core::ffi::c_int;
                        g.r_draw.dc_x = x;
                        g.r_draw.dc_source = R_GetColumn(g.alias(), g.r_sky.skytexture, angle);
                        g.r_main.colfunc.expect("non-null function pointer")(g);
                    }
                    x += 1;
                }
            } else {
                lumpnum = g.r_data.firstflat + *g.r_data.flattranslation.offset((*pl).picnum as isize);
                g.r_draw.ds_source = W_CacheLumpNum(g, lumpnum, PU_STATIC as ::core::ffi::c_int) as *mut byte;
                g.r_plane.planeheight = abs((*pl).height as ::core::ffi::c_int - g.r_main.viewz as ::core::ffi::c_int)
                    as fixed_t;
                light = ((*pl).lightlevel >> LIGHTSEGSHIFT) + g.r_main.extralight;
                if light >= LIGHTLEVELS {
                    light = LIGHTLEVELS - 1 as ::core::ffi::c_int;
                }
                if light < 0 as ::core::ffi::c_int {
                    light = 0 as ::core::ffi::c_int;
                }
                g.r_plane.planezlight = &raw mut *(&raw mut g.r_main.zlight as *mut [*mut lighttable_t; 128])
                    .offset(light as isize) as *mut *mut lighttable_t;
                *(&raw mut (*pl).top as *mut byte).offset((((*pl).maxx + 1 as ::core::ffi::c_int)) as isize) = 0xff as byte;
                *(&raw mut (*pl).top as *mut byte).offset((((*pl).minx - 1 as ::core::ffi::c_int)) as isize) = 0xff as byte;
                stop = (*pl).maxx + 1 as ::core::ffi::c_int;
                x = (*pl).minx;
                while x <= stop {
                    R_MakeSpans(g, 
                        x,
                        *(&raw mut (*pl).top as *mut byte).offset(((x - 1 as ::core::ffi::c_int)) as isize) as ::core::ffi::c_int,
                        *(&raw mut (*pl).bottom as *mut byte).offset(((x - 1 as ::core::ffi::c_int)) as isize) as ::core::ffi::c_int,
                        *(&raw mut (*pl).top as *mut byte).offset((x) as isize) as ::core::ffi::c_int,
                        *(&raw mut (*pl).bottom as *mut byte).offset((x) as isize) as ::core::ffi::c_int,
                    );
                    x += 1;
                }
                W_ReleaseLumpNum(g, lumpnum);
            }
        }
        pl = pl.offset(1);
    }
}

pub struct RPlaneState {
    pub floorfunc: planefunction_t,
    pub ceilingfunc: planefunction_t,
    pub visplanes: [visplane_t; 128],
    pub lastvisplane: *mut visplane_t,
    pub floorplane: *mut visplane_t,
    pub ceilingplane: *mut visplane_t,
    pub openings: [::core::ffi::c_short; 20480],
    pub lastopening: *mut ::core::ffi::c_short,
    pub floorclip: [::core::ffi::c_short; 320],
    pub ceilingclip: [::core::ffi::c_short; 320],
    pub spanstart: [::core::ffi::c_int; 200],
    pub spanstop: [::core::ffi::c_int; 200],
    pub planezlight: *mut *mut lighttable_t,
    pub planeheight: fixed_t,
    pub yslope: [fixed_t; 200],
    pub distscale: [fixed_t; 320],
    pub basexscale: fixed_t,
    pub baseyscale: fixed_t,
    pub cachedheight: [fixed_t; 200],
    pub cacheddistance: [fixed_t; 200],
    pub cachedxstep: [fixed_t; 200],
    pub cachedystep: [fixed_t; 200],
}
impl RPlaneState {
    pub const fn new() -> Self {
        Self {
            floorfunc: None,
            ceilingfunc: None,
            visplanes: [visplane_t {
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
}; 128],
            lastvisplane: ::core::ptr::null::<visplane_t>() as *mut visplane_t,
            floorplane: ::core::ptr::null::<visplane_t>() as *mut visplane_t,
            ceilingplane: ::core::ptr::null::<visplane_t>() as *mut visplane_t,
            openings: [0; 20480],
            lastopening: ::core::ptr::null::<::core::ffi::c_short>() as *mut ::core::ffi::c_short,
            floorclip: [0; 320],
            ceilingclip: [0; 320],
            spanstart: [0; 200],
            spanstop: [0; 200],
            planezlight: ::core::ptr::null::<*mut lighttable_t>() as *mut *mut lighttable_t,
            planeheight: 0,
            yslope: [0; 200],
            distscale: [0; 320],
            basexscale: 0,
            baseyscale: 0,
            cachedheight: [0; 200],
            cacheddistance: [0; 200],
            cachedxstep: [0; 200],
            cachedystep: [0; 200],
        }
    }
}
