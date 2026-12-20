use crate::types::{
    ANG180,
    ANG90,
    ANGLETOFINESHIFT,
    FRACBITS,
    HEIGHTBITS,
    HEIGHTUNIT,
    INT_MAX,
    INT_MIN,
    LIGHTLEVELS,
    LIGHTSCALESHIFT,
    LIGHTSEGSHIFT,
    MAXDRAWSEGS,
    MAXLIGHTSCALE,
    ML_DONTPEGBOTTOM,
    ML_DONTPEGTOP,
    ML_MAPPED,
    SHRT_MAX,
    SIL_BOTH,
    SIL_BOTTOM,
    SIL_TOP,
    angle_t,
    boolean,
    byte,
    column_t,
    drawseg_t,
    false_0,
    fixed_t,
    lighttable_t,
    line_t,
    sector_t,
    seg_t,
    side_t,
    size_t,
    true_0,
    visplane_t,
};
extern "C" {
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn I_Error(error: *mut ::core::ffi::c_char, ...);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn FixedMul(a: fixed_t, b: fixed_t) -> fixed_t;
    static finesine: [fixed_t; 10240];
    static finetangent: [fixed_t; 4096];
    static mut skyflatnum: ::core::ffi::c_int;
    static mut textureheight: *mut fixed_t;
    static mut viewwidth: ::core::ffi::c_int;
    static mut viewheight: ::core::ffi::c_int;
    static mut texturetranslation: *mut ::core::ffi::c_int;
    static mut viewz: fixed_t;
    static mut viewangle: angle_t;
    static mut xtoviewangle: [angle_t; 321];
    static mut floorplane: *mut visplane_t;
    static mut ceilingplane: *mut visplane_t;
    fn R_GetColumn(tex: ::core::ffi::c_int, col: ::core::ffi::c_int) -> *mut byte;
    static mut centeryfrac: fixed_t;
    static mut scalelight: [[*mut lighttable_t; 48]; 16];
    static mut extralight: ::core::ffi::c_int;
    static mut fixedcolormap: *mut lighttable_t;
    static mut colfunc: Option<unsafe extern "C" fn() -> ()>;
    fn R_PointToDist(x: fixed_t, y: fixed_t) -> fixed_t;
    fn R_ScaleFromGlobalAngle(visangle: angle_t) -> fixed_t;
    static mut curline: *mut seg_t;
    static mut sidedef: *mut side_t;
    static mut linedef: *mut line_t;
    static mut frontsector: *mut sector_t;
    static mut backsector: *mut sector_t;
    static mut drawsegs: [drawseg_t; 256];
    static mut ds_p: *mut drawseg_t;
    static mut lastopening: *mut ::core::ffi::c_short;
    static mut floorclip: [::core::ffi::c_short; 320];
    static mut ceilingclip: [::core::ffi::c_short; 320];
    fn R_CheckPlane(
        pl: *mut visplane_t,
        start: ::core::ffi::c_int,
        stop: ::core::ffi::c_int,
    ) -> *mut visplane_t;
    static mut negonearray: [::core::ffi::c_short; 320];
    static mut screenheightarray: [::core::ffi::c_short; 320];
    static mut mfloorclip: *mut ::core::ffi::c_short;
    static mut mceilingclip: *mut ::core::ffi::c_short;
    static mut spryscale: fixed_t;
    static mut sprtopscreen: fixed_t;
    fn R_DrawMaskedColumn(column: *mut column_t);
    static mut dc_colormap: *mut lighttable_t;
    static mut dc_x: ::core::ffi::c_int;
    static mut dc_yl: ::core::ffi::c_int;
    static mut dc_yh: ::core::ffi::c_int;
    static mut dc_iscale: fixed_t;
    static mut dc_texturemid: fixed_t;
    static mut dc_source: *mut byte;
}
#[no_mangle]
pub static mut segtextured: boolean = 0;
#[no_mangle]
pub static mut markfloor: boolean = 0;
#[no_mangle]
pub static mut markceiling: boolean = 0;
#[no_mangle]
pub static mut maskedtexture: boolean = 0;
#[no_mangle]
pub static mut toptexture: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut bottomtexture: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut midtexture: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut rw_normalangle: angle_t = 0;
#[no_mangle]
pub static mut rw_angle1: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut rw_x: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut rw_stopx: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut rw_centerangle: angle_t = 0;
#[no_mangle]
pub static mut rw_offset: fixed_t = 0;
#[no_mangle]
pub static mut rw_distance: fixed_t = 0;
#[no_mangle]
pub static mut rw_scale: fixed_t = 0;
#[no_mangle]
pub static mut rw_scalestep: fixed_t = 0;
#[no_mangle]
pub static mut rw_midtexturemid: fixed_t = 0;
#[no_mangle]
pub static mut rw_toptexturemid: fixed_t = 0;
#[no_mangle]
pub static mut rw_bottomtexturemid: fixed_t = 0;
#[no_mangle]
pub static mut worldtop: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut worldbottom: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut worldhigh: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut worldlow: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut pixhigh: fixed_t = 0;
#[no_mangle]
pub static mut pixlow: fixed_t = 0;
#[no_mangle]
pub static mut pixhighstep: fixed_t = 0;
#[no_mangle]
pub static mut pixlowstep: fixed_t = 0;
#[no_mangle]
pub static mut topfrac: fixed_t = 0;
#[no_mangle]
pub static mut topstep: fixed_t = 0;
#[no_mangle]
pub static mut bottomfrac: fixed_t = 0;
#[no_mangle]
pub static mut bottomstep: fixed_t = 0;
#[no_mangle]
pub static mut walllights: *mut *mut lighttable_t =
    ::core::ptr::null::<*mut lighttable_t>() as *mut *mut lighttable_t;
#[no_mangle]
pub static mut maskedtexturecol: *mut ::core::ffi::c_short =
    ::core::ptr::null::<::core::ffi::c_short>() as *mut ::core::ffi::c_short;
#[no_mangle]
pub unsafe extern "C" fn R_RenderMaskedSegRange(
    mut ds: *mut drawseg_t,
    mut x1: ::core::ffi::c_int,
    mut x2: ::core::ffi::c_int,
) {
    let mut index: ::core::ffi::c_uint = 0;
    let mut col: *mut column_t = ::core::ptr::null_mut::<column_t>();
    let mut lightnum: ::core::ffi::c_int = 0;
    let mut texnum: ::core::ffi::c_int = 0;
    curline = (*ds).curline;
    frontsector = (*curline).frontsector;
    backsector = (*curline).backsector;
    texnum = *texturetranslation.offset((*(*curline).sidedef).midtexture as isize);
    lightnum = ((*frontsector).lightlevel as ::core::ffi::c_int >> LIGHTSEGSHIFT) + extralight;
    if (*(*curline).v1).y == (*(*curline).v2).y {
        lightnum -= 1;
    } else if (*(*curline).v1).x == (*(*curline).v2).x {
        lightnum += 1;
    }
    if lightnum < 0 as ::core::ffi::c_int {
        walllights = &raw mut *(&raw mut scalelight as *mut [*mut lighttable_t; 48])
            .offset(0 as ::core::ffi::c_int as isize)
            as *mut *mut lighttable_t;
    } else if lightnum >= LIGHTLEVELS {
        walllights = &raw mut *(&raw mut scalelight as *mut [*mut lighttable_t; 48])
            .offset((LIGHTLEVELS - 1 as ::core::ffi::c_int) as isize)
            as *mut *mut lighttable_t;
    } else {
        walllights = &raw mut *(&raw mut scalelight as *mut [*mut lighttable_t; 48])
            .offset(lightnum as isize) as *mut *mut lighttable_t;
    }
    maskedtexturecol = (*ds).maskedtexturecol;
    rw_scalestep = (*ds).scalestep;
    spryscale = (*ds).scale1 + (x1 as fixed_t - (*ds).x1 as fixed_t) * rw_scalestep;
    mfloorclip = (*ds).sprbottomclip;
    mceilingclip = (*ds).sprtopclip;
    if (*(*curline).linedef).flags as ::core::ffi::c_int & ML_DONTPEGBOTTOM != 0 {
        dc_texturemid = if (*frontsector).floorheight > (*backsector).floorheight {
            (*frontsector).floorheight
        } else {
            (*backsector).floorheight
        };
        dc_texturemid = dc_texturemid + *textureheight.offset(texnum as isize) - viewz;
    } else {
        dc_texturemid = if (*frontsector).ceilingheight < (*backsector).ceilingheight {
            (*frontsector).ceilingheight
        } else {
            (*backsector).ceilingheight
        };
        dc_texturemid = dc_texturemid - viewz;
    }
    dc_texturemid += (*(*curline).sidedef).rowoffset;
    if !fixedcolormap.is_null() {
        dc_colormap = fixedcolormap;
    }
    dc_x = x1;
    while dc_x <= x2 {
        if *maskedtexturecol.offset(dc_x as isize) as ::core::ffi::c_int != SHRT_MAX {
            if fixedcolormap.is_null() {
                index = (spryscale >> LIGHTSCALESHIFT) as ::core::ffi::c_uint;
                if index >= MAXLIGHTSCALE as ::core::ffi::c_uint {
                    index = (MAXLIGHTSCALE - 1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
                }
                dc_colormap = *walllights.offset(index as isize);
            }
            sprtopscreen = centeryfrac - FixedMul(dc_texturemid, spryscale);
            dc_iscale = (0xffffffff as ::core::ffi::c_uint)
                .wrapping_div(spryscale as ::core::ffi::c_uint) as fixed_t;
            col = R_GetColumn(
                texnum,
                *maskedtexturecol.offset(dc_x as isize) as ::core::ffi::c_int,
            )
            .offset(-(3 as ::core::ffi::c_int as isize)) as *mut column_t;
            R_DrawMaskedColumn(col);
            *maskedtexturecol.offset(dc_x as isize) = SHRT_MAX as ::core::ffi::c_short;
        }
        spryscale += rw_scalestep;
        dc_x += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_RenderSegLoop() {
    let mut angle: angle_t = 0;
    let mut index: ::core::ffi::c_uint = 0;
    let mut yl: ::core::ffi::c_int = 0;
    let mut yh: ::core::ffi::c_int = 0;
    let mut mid: ::core::ffi::c_int = 0;
    let mut texturecolumn: fixed_t = 0;
    let mut top: ::core::ffi::c_int = 0;
    let mut bottom: ::core::ffi::c_int = 0;
    while rw_x < rw_stopx {
        yl = topfrac as ::core::ffi::c_int + HEIGHTUNIT - 1 as ::core::ffi::c_int >> HEIGHTBITS;
        if yl < ceilingclip[rw_x as usize] as ::core::ffi::c_int + 1 as ::core::ffi::c_int {
            yl = ceilingclip[rw_x as usize] as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
        }
        if markceiling != 0 {
            top = ceilingclip[rw_x as usize] as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
            bottom = yl - 1 as ::core::ffi::c_int;
            if bottom >= floorclip[rw_x as usize] as ::core::ffi::c_int {
                bottom = floorclip[rw_x as usize] as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
            }
            if top <= bottom {
                (*ceilingplane).top[rw_x as usize] = top as byte;
                (*ceilingplane).bottom[rw_x as usize] = bottom as byte;
            }
        }
        yh = (bottomfrac >> HEIGHTBITS) as ::core::ffi::c_int;
        if yh >= floorclip[rw_x as usize] as ::core::ffi::c_int {
            yh = floorclip[rw_x as usize] as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        }
        if markfloor != 0 {
            top = yh + 1 as ::core::ffi::c_int;
            bottom = floorclip[rw_x as usize] as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
            if top <= ceilingclip[rw_x as usize] as ::core::ffi::c_int {
                top = ceilingclip[rw_x as usize] as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
            }
            if top <= bottom {
                (*floorplane).top[rw_x as usize] = top as byte;
                (*floorplane).bottom[rw_x as usize] = bottom as byte;
            }
        }
        if segtextured != 0 {
            angle = rw_centerangle.wrapping_add(xtoviewangle[rw_x as usize]) >> ANGLETOFINESHIFT;
            texturecolumn = rw_offset - FixedMul(finetangent[angle as usize], rw_distance);
            texturecolumn >>= FRACBITS;
            index = (rw_scale >> LIGHTSCALESHIFT) as ::core::ffi::c_uint;
            if index >= MAXLIGHTSCALE as ::core::ffi::c_uint {
                index = (MAXLIGHTSCALE - 1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
            }
            dc_colormap = *walllights.offset(index as isize);
            dc_x = rw_x;
            dc_iscale = (0xffffffff as ::core::ffi::c_uint)
                .wrapping_div(rw_scale as ::core::ffi::c_uint) as fixed_t;
        } else {
            texturecolumn = 0 as ::core::ffi::c_int as fixed_t;
        }
        if midtexture != 0 {
            dc_yl = yl;
            dc_yh = yh;
            dc_texturemid = rw_midtexturemid;
            dc_source = R_GetColumn(midtexture, texturecolumn as ::core::ffi::c_int);
            colfunc.expect("non-null function pointer")();
            ceilingclip[rw_x as usize] = viewheight as ::core::ffi::c_short;
            floorclip[rw_x as usize] = -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
        } else {
            if toptexture != 0 {
                mid = (pixhigh >> HEIGHTBITS) as ::core::ffi::c_int;
                pixhigh += pixhighstep;
                if mid >= floorclip[rw_x as usize] as ::core::ffi::c_int {
                    mid = floorclip[rw_x as usize] as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
                }
                if mid >= yl {
                    dc_yl = yl;
                    dc_yh = mid;
                    dc_texturemid = rw_toptexturemid;
                    dc_source = R_GetColumn(toptexture, texturecolumn as ::core::ffi::c_int);
                    colfunc.expect("non-null function pointer")();
                    ceilingclip[rw_x as usize] = mid as ::core::ffi::c_short;
                } else {
                    ceilingclip[rw_x as usize] =
                        (yl - 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
                }
            } else if markceiling != 0 {
                ceilingclip[rw_x as usize] = (yl - 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
            }
            if bottomtexture != 0 {
                mid = pixlow as ::core::ffi::c_int + HEIGHTUNIT - 1 as ::core::ffi::c_int
                    >> HEIGHTBITS;
                pixlow += pixlowstep;
                if mid <= ceilingclip[rw_x as usize] as ::core::ffi::c_int {
                    mid =
                        ceilingclip[rw_x as usize] as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
                }
                if mid <= yh {
                    dc_yl = mid;
                    dc_yh = yh;
                    dc_texturemid = rw_bottomtexturemid;
                    dc_source = R_GetColumn(bottomtexture, texturecolumn as ::core::ffi::c_int);
                    colfunc.expect("non-null function pointer")();
                    floorclip[rw_x as usize] = mid as ::core::ffi::c_short;
                } else {
                    floorclip[rw_x as usize] =
                        (yh + 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
                }
            } else if markfloor != 0 {
                floorclip[rw_x as usize] = (yh + 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
            }
            if maskedtexture != 0 {
                *maskedtexturecol.offset(rw_x as isize) = texturecolumn as ::core::ffi::c_short;
            }
        }
        rw_scale += rw_scalestep;
        topfrac += topstep;
        bottomfrac += bottomstep;
        rw_x += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn R_StoreWallRange(
    mut start: ::core::ffi::c_int,
    mut stop: ::core::ffi::c_int,
) {
    let mut hyp: fixed_t = 0;
    let mut sineval: fixed_t = 0;
    let mut distangle: angle_t = 0;
    let mut offsetangle: angle_t = 0;
    let mut vtop: fixed_t = 0;
    let mut lightnum: ::core::ffi::c_int = 0;
    if ds_p == (&raw mut drawsegs as *mut drawseg_t).offset(MAXDRAWSEGS as isize) as *mut drawseg_t
    {
        return;
    }
    if start >= viewwidth || start > stop {
        I_Error(
            b"Bad R_RenderWallRange: %i to %i\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            start,
            stop,
        );
    }
    sidedef = (*curline).sidedef;
    linedef = (*curline).linedef;
    (*linedef).flags = ((*linedef).flags as ::core::ffi::c_int | ML_MAPPED) as ::core::ffi::c_short;
    rw_normalangle = (*curline).angle.wrapping_add(ANG90 as angle_t);
    offsetangle =
        abs(rw_normalangle.wrapping_sub(rw_angle1 as angle_t) as ::core::ffi::c_int) as angle_t;
    if offsetangle > ANG90 as angle_t {
        offsetangle = ANG90 as angle_t;
    }
    distangle = (ANG90 as angle_t).wrapping_sub(offsetangle);
    hyp = R_PointToDist((*(*curline).v1).x, (*(*curline).v1).y);
    sineval = finesine[(distangle >> ANGLETOFINESHIFT) as usize];
    rw_distance = FixedMul(hyp, sineval);
    rw_x = start;
    (*ds_p).x1 = rw_x;
    (*ds_p).x2 = stop;
    (*ds_p).curline = curline;
    rw_stopx = stop + 1 as ::core::ffi::c_int;
    rw_scale = R_ScaleFromGlobalAngle(viewangle.wrapping_add(xtoviewangle[start as usize]));
    (*ds_p).scale1 = rw_scale;
    if stop > start {
        (*ds_p).scale2 =
            R_ScaleFromGlobalAngle(viewangle.wrapping_add(xtoviewangle[stop as usize]));
        rw_scalestep = (((*ds_p).scale2 as ::core::ffi::c_int - rw_scale as ::core::ffi::c_int)
            / (stop - start)) as fixed_t;
        (*ds_p).scalestep = rw_scalestep;
    } else {
        (*ds_p).scale2 = (*ds_p).scale1;
    }
    worldtop = ((*frontsector).ceilingheight - viewz) as ::core::ffi::c_int;
    worldbottom = ((*frontsector).floorheight - viewz) as ::core::ffi::c_int;
    maskedtexture = 0 as boolean;
    bottomtexture = maskedtexture as ::core::ffi::c_int;
    toptexture = bottomtexture;
    midtexture = toptexture;
    (*ds_p).maskedtexturecol = ::core::ptr::null_mut::<::core::ffi::c_short>();
    if backsector.is_null() {
        midtexture = *texturetranslation.offset((*sidedef).midtexture as isize);
        markceiling = true_0 as boolean;
        markfloor = markceiling;
        if (*linedef).flags as ::core::ffi::c_int & ML_DONTPEGBOTTOM != 0 {
            vtop =
                (*frontsector).floorheight + *textureheight.offset((*sidedef).midtexture as isize);
            rw_midtexturemid = vtop - viewz;
        } else {
            rw_midtexturemid = worldtop as fixed_t;
        }
        rw_midtexturemid += (*sidedef).rowoffset;
        (*ds_p).silhouette = SIL_BOTH;
        (*ds_p).sprtopclip = &raw mut screenheightarray as *mut ::core::ffi::c_short;
        (*ds_p).sprbottomclip = &raw mut negonearray as *mut ::core::ffi::c_short;
        (*ds_p).bsilheight = INT_MAX as fixed_t;
        (*ds_p).tsilheight = INT_MIN as fixed_t;
    } else {
        (*ds_p).sprbottomclip = ::core::ptr::null_mut::<::core::ffi::c_short>();
        (*ds_p).sprtopclip = (*ds_p).sprbottomclip;
        (*ds_p).silhouette = 0 as ::core::ffi::c_int;
        if (*frontsector).floorheight > (*backsector).floorheight {
            (*ds_p).silhouette = SIL_BOTTOM;
            (*ds_p).bsilheight = (*frontsector).floorheight;
        } else if (*backsector).floorheight > viewz {
            (*ds_p).silhouette = SIL_BOTTOM;
            (*ds_p).bsilheight = INT_MAX as fixed_t;
        }
        if (*frontsector).ceilingheight < (*backsector).ceilingheight {
            (*ds_p).silhouette |= SIL_TOP;
            (*ds_p).tsilheight = (*frontsector).ceilingheight;
        } else if (*backsector).ceilingheight < viewz {
            (*ds_p).silhouette |= SIL_TOP;
            (*ds_p).tsilheight = INT_MIN as fixed_t;
        }
        if (*backsector).ceilingheight <= (*frontsector).floorheight {
            (*ds_p).sprbottomclip = &raw mut negonearray as *mut ::core::ffi::c_short;
            (*ds_p).bsilheight = INT_MAX as fixed_t;
            (*ds_p).silhouette |= SIL_BOTTOM;
        }
        if (*backsector).floorheight >= (*frontsector).ceilingheight {
            (*ds_p).sprtopclip = &raw mut screenheightarray as *mut ::core::ffi::c_short;
            (*ds_p).tsilheight = INT_MIN as fixed_t;
            (*ds_p).silhouette |= SIL_TOP;
        }
        worldhigh = ((*backsector).ceilingheight - viewz) as ::core::ffi::c_int;
        worldlow = ((*backsector).floorheight - viewz) as ::core::ffi::c_int;
        if (*frontsector).ceilingpic as ::core::ffi::c_int == skyflatnum
            && (*backsector).ceilingpic as ::core::ffi::c_int == skyflatnum
        {
            worldtop = worldhigh;
        }
        if worldlow != worldbottom
            || (*backsector).floorpic as ::core::ffi::c_int
                != (*frontsector).floorpic as ::core::ffi::c_int
            || (*backsector).lightlevel as ::core::ffi::c_int
                != (*frontsector).lightlevel as ::core::ffi::c_int
        {
            markfloor = true_0 as boolean;
        } else {
            markfloor = false_0 as boolean;
        }
        if worldhigh != worldtop
            || (*backsector).ceilingpic as ::core::ffi::c_int
                != (*frontsector).ceilingpic as ::core::ffi::c_int
            || (*backsector).lightlevel as ::core::ffi::c_int
                != (*frontsector).lightlevel as ::core::ffi::c_int
        {
            markceiling = true_0 as boolean;
        } else {
            markceiling = false_0 as boolean;
        }
        if (*backsector).ceilingheight <= (*frontsector).floorheight
            || (*backsector).floorheight >= (*frontsector).ceilingheight
        {
            markfloor = true_0 as boolean;
            markceiling = markfloor;
        }
        if worldhigh < worldtop {
            toptexture = *texturetranslation.offset((*sidedef).toptexture as isize);
            if (*linedef).flags as ::core::ffi::c_int & ML_DONTPEGTOP != 0 {
                rw_toptexturemid = worldtop as fixed_t;
            } else {
                vtop = (*backsector).ceilingheight
                    + *textureheight.offset((*sidedef).toptexture as isize);
                rw_toptexturemid = vtop - viewz;
            }
        }
        if worldlow > worldbottom {
            bottomtexture = *texturetranslation.offset((*sidedef).bottomtexture as isize);
            if (*linedef).flags as ::core::ffi::c_int & ML_DONTPEGBOTTOM != 0 {
                rw_bottomtexturemid = worldtop as fixed_t;
            } else {
                rw_bottomtexturemid = worldlow as fixed_t;
            }
        }
        rw_toptexturemid += (*sidedef).rowoffset;
        rw_bottomtexturemid += (*sidedef).rowoffset;
        if (*sidedef).midtexture != 0 {
            maskedtexture = true_0 as boolean;
            maskedtexturecol = lastopening.offset(-(rw_x as isize));
            (*ds_p).maskedtexturecol = maskedtexturecol;
            lastopening = lastopening.offset((rw_stopx - rw_x) as isize);
        }
    }
    segtextured = (midtexture | toptexture | bottomtexture) as boolean | maskedtexture;
    if segtextured != 0 {
        offsetangle = rw_normalangle.wrapping_sub(rw_angle1 as angle_t);
        if offsetangle > ANG180 {
            offsetangle = offsetangle.wrapping_neg();
        }
        if offsetangle > ANG90 as angle_t {
            offsetangle = ANG90 as angle_t;
        }
        sineval = finesine[(offsetangle >> ANGLETOFINESHIFT) as usize];
        rw_offset = FixedMul(hyp, sineval);
        if rw_normalangle.wrapping_sub(rw_angle1 as angle_t) < ANG180 {
            rw_offset = -rw_offset;
        }
        rw_offset += (*sidedef).textureoffset + (*curline).offset;
        rw_centerangle = (ANG90 as angle_t)
            .wrapping_add(viewangle)
            .wrapping_sub(rw_normalangle);
        if fixedcolormap.is_null() {
            lightnum =
                ((*frontsector).lightlevel as ::core::ffi::c_int >> LIGHTSEGSHIFT) + extralight;
            if (*(*curline).v1).y == (*(*curline).v2).y {
                lightnum -= 1;
            } else if (*(*curline).v1).x == (*(*curline).v2).x {
                lightnum += 1;
            }
            if lightnum < 0 as ::core::ffi::c_int {
                walllights = &raw mut *(&raw mut scalelight as *mut [*mut lighttable_t; 48])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut *mut lighttable_t;
            } else if lightnum >= LIGHTLEVELS {
                walllights = &raw mut *(&raw mut scalelight as *mut [*mut lighttable_t; 48])
                    .offset((LIGHTLEVELS - 1 as ::core::ffi::c_int) as isize)
                    as *mut *mut lighttable_t;
            } else {
                walllights = &raw mut *(&raw mut scalelight as *mut [*mut lighttable_t; 48])
                    .offset(lightnum as isize)
                    as *mut *mut lighttable_t;
            }
        }
    }
    if (*frontsector).floorheight >= viewz {
        markfloor = false_0 as boolean;
    }
    if (*frontsector).ceilingheight <= viewz
        && (*frontsector).ceilingpic as ::core::ffi::c_int != skyflatnum
    {
        markceiling = false_0 as boolean;
    }
    worldtop >>= 4 as ::core::ffi::c_int;
    worldbottom >>= 4 as ::core::ffi::c_int;
    topstep = -FixedMul(rw_scalestep, worldtop as fixed_t);
    topfrac = (centeryfrac >> 4 as ::core::ffi::c_int) - FixedMul(worldtop as fixed_t, rw_scale);
    bottomstep = -FixedMul(rw_scalestep, worldbottom as fixed_t);
    bottomfrac =
        (centeryfrac >> 4 as ::core::ffi::c_int) - FixedMul(worldbottom as fixed_t, rw_scale);
    if !backsector.is_null() {
        worldhigh >>= 4 as ::core::ffi::c_int;
        worldlow >>= 4 as ::core::ffi::c_int;
        if worldhigh < worldtop {
            pixhigh =
                (centeryfrac >> 4 as ::core::ffi::c_int) - FixedMul(worldhigh as fixed_t, rw_scale);
            pixhighstep = -FixedMul(rw_scalestep, worldhigh as fixed_t);
        }
        if worldlow > worldbottom {
            pixlow =
                (centeryfrac >> 4 as ::core::ffi::c_int) - FixedMul(worldlow as fixed_t, rw_scale);
            pixlowstep = -FixedMul(rw_scalestep, worldlow as fixed_t);
        }
    }
    if markceiling != 0 {
        ceilingplane = R_CheckPlane(ceilingplane, rw_x, rw_stopx - 1 as ::core::ffi::c_int);
    }
    if markfloor != 0 {
        floorplane = R_CheckPlane(floorplane, rw_x, rw_stopx - 1 as ::core::ffi::c_int);
    }
    R_RenderSegLoop();
    if ((*ds_p).silhouette & SIL_TOP != 0 || maskedtexture != 0) && (*ds_p).sprtopclip.is_null() {
        memcpy(
            lastopening as *mut ::core::ffi::c_void,
            (&raw mut ceilingclip as *mut ::core::ffi::c_short).offset(start as isize)
                as *const ::core::ffi::c_void,
            (2 as ::core::ffi::c_int * (rw_stopx - start)) as size_t,
        );
        (*ds_p).sprtopclip = lastopening.offset(-(start as isize));
        lastopening = lastopening.offset((rw_stopx - start) as isize);
    }
    if ((*ds_p).silhouette & SIL_BOTTOM != 0 || maskedtexture != 0)
        && (*ds_p).sprbottomclip.is_null()
    {
        memcpy(
            lastopening as *mut ::core::ffi::c_void,
            (&raw mut floorclip as *mut ::core::ffi::c_short).offset(start as isize)
                as *const ::core::ffi::c_void,
            (2 as ::core::ffi::c_int * (rw_stopx - start)) as size_t,
        );
        (*ds_p).sprbottomclip = lastopening.offset(-(start as isize));
        lastopening = lastopening.offset((rw_stopx - start) as isize);
    }
    if maskedtexture != 0 && (*ds_p).silhouette & SIL_TOP == 0 {
        (*ds_p).silhouette |= SIL_TOP;
        (*ds_p).tsilheight = INT_MIN as fixed_t;
    }
    if maskedtexture != 0 && (*ds_p).silhouette & SIL_BOTTOM == 0 {
        (*ds_p).silhouette |= SIL_BOTTOM;
        (*ds_p).bsilheight = INT_MAX as fixed_t;
    }
    ds_p = ds_p.offset(1);
}
