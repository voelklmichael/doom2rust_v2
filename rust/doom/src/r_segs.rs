use crate::src::i_system::{I_Error};
use crate::src::m_fixed::{FixedMul};
use crate::src::r_bsp::{backsector, curline, drawsegs, ds_p, frontsector, linedef, sidedef};
use crate::src::r_data::{R_GetColumn, textureheight, texturetranslation};
use crate::src::r_draw::{dc_colormap, dc_iscale, dc_source, dc_texturemid, dc_x, dc_yh, dc_yl, viewheight, viewwidth};
use crate::src::r_main::{R_PointToDist, R_ScaleFromGlobalAngle, centeryfrac, colfunc, extralight, fixedcolormap, scalelight, viewangle, viewz, xtoviewangle};
use crate::src::r_plane::{R_CheckPlane};
use crate::src::r_sky::{skyflatnum};
use crate::src::r_things::{R_DrawMaskedColumn, mceilingclip, mfloorclip, negonearray, screenheightarray, sprtopscreen, spryscale};
use crate::src::tables::{finesine, finetangent};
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
use crate::src::game::GAME;
extern "C" {
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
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
        if yl < GAME.r_plane.ceilingclip[rw_x as usize] as ::core::ffi::c_int + 1 as ::core::ffi::c_int {
            yl = GAME.r_plane.ceilingclip[rw_x as usize] as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
        }
        if markceiling != 0 {
            top = GAME.r_plane.ceilingclip[rw_x as usize] as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
            bottom = yl - 1 as ::core::ffi::c_int;
            if bottom >= GAME.r_plane.floorclip[rw_x as usize] as ::core::ffi::c_int {
                bottom = GAME.r_plane.floorclip[rw_x as usize] as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
            }
            if top <= bottom {
                (*GAME.r_plane.ceilingplane).top[rw_x as usize] = top as byte;
                (*GAME.r_plane.ceilingplane).bottom[rw_x as usize] = bottom as byte;
            }
        }
        yh = (bottomfrac >> HEIGHTBITS) as ::core::ffi::c_int;
        if yh >= GAME.r_plane.floorclip[rw_x as usize] as ::core::ffi::c_int {
            yh = GAME.r_plane.floorclip[rw_x as usize] as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        }
        if markfloor != 0 {
            top = yh + 1 as ::core::ffi::c_int;
            bottom = GAME.r_plane.floorclip[rw_x as usize] as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
            if top <= GAME.r_plane.ceilingclip[rw_x as usize] as ::core::ffi::c_int {
                top = GAME.r_plane.ceilingclip[rw_x as usize] as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
            }
            if top <= bottom {
                (*GAME.r_plane.floorplane).top[rw_x as usize] = top as byte;
                (*GAME.r_plane.floorplane).bottom[rw_x as usize] = bottom as byte;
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
            GAME.r_plane.ceilingclip[rw_x as usize] = viewheight as ::core::ffi::c_short;
            GAME.r_plane.floorclip[rw_x as usize] = -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
        } else {
            if toptexture != 0 {
                mid = (pixhigh >> HEIGHTBITS) as ::core::ffi::c_int;
                pixhigh += pixhighstep;
                if mid >= GAME.r_plane.floorclip[rw_x as usize] as ::core::ffi::c_int {
                    mid = GAME.r_plane.floorclip[rw_x as usize] as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
                }
                if mid >= yl {
                    dc_yl = yl;
                    dc_yh = mid;
                    dc_texturemid = rw_toptexturemid;
                    dc_source = R_GetColumn(toptexture, texturecolumn as ::core::ffi::c_int);
                    colfunc.expect("non-null function pointer")();
                    GAME.r_plane.ceilingclip[rw_x as usize] = mid as ::core::ffi::c_short;
                } else {
                    GAME.r_plane.ceilingclip[rw_x as usize] =
                        (yl - 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
                }
            } else if markceiling != 0 {
                GAME.r_plane.ceilingclip[rw_x as usize] = (yl - 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
            }
            if bottomtexture != 0 {
                mid = pixlow as ::core::ffi::c_int + HEIGHTUNIT - 1 as ::core::ffi::c_int
                    >> HEIGHTBITS;
                pixlow += pixlowstep;
                if mid <= GAME.r_plane.ceilingclip[rw_x as usize] as ::core::ffi::c_int {
                    mid =
                        GAME.r_plane.ceilingclip[rw_x as usize] as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
                }
                if mid <= yh {
                    dc_yl = mid;
                    dc_yh = yh;
                    dc_texturemid = rw_bottomtexturemid;
                    dc_source = R_GetColumn(bottomtexture, texturecolumn as ::core::ffi::c_int);
                    colfunc.expect("non-null function pointer")();
                    GAME.r_plane.floorclip[rw_x as usize] = mid as ::core::ffi::c_short;
                } else {
                    GAME.r_plane.floorclip[rw_x as usize] =
                        (yh + 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
                }
            } else if markfloor != 0 {
                GAME.r_plane.floorclip[rw_x as usize] = (yh + 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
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
            maskedtexturecol = GAME.r_plane.lastopening.offset(-(rw_x as isize));
            (*ds_p).maskedtexturecol = maskedtexturecol;
            GAME.r_plane.lastopening = GAME.r_plane.lastopening.offset((rw_stopx - rw_x) as isize);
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
        GAME.r_plane.ceilingplane = R_CheckPlane(GAME.r_plane.ceilingplane, rw_x, rw_stopx - 1 as ::core::ffi::c_int);
    }
    if markfloor != 0 {
        GAME.r_plane.floorplane = R_CheckPlane(GAME.r_plane.floorplane, rw_x, rw_stopx - 1 as ::core::ffi::c_int);
    }
    R_RenderSegLoop();
    if ((*ds_p).silhouette & SIL_TOP != 0 || maskedtexture != 0) && (*ds_p).sprtopclip.is_null() {
        memcpy(
            GAME.r_plane.lastopening as *mut ::core::ffi::c_void,
            (&raw mut GAME.r_plane.ceilingclip as *mut ::core::ffi::c_short).offset(start as isize)
                as *const ::core::ffi::c_void,
            (2 as ::core::ffi::c_int * (rw_stopx - start)) as size_t,
        );
        (*ds_p).sprtopclip = GAME.r_plane.lastopening.offset(-(start as isize));
        GAME.r_plane.lastopening = GAME.r_plane.lastopening.offset((rw_stopx - start) as isize);
    }
    if ((*ds_p).silhouette & SIL_BOTTOM != 0 || maskedtexture != 0)
        && (*ds_p).sprbottomclip.is_null()
    {
        memcpy(
            GAME.r_plane.lastopening as *mut ::core::ffi::c_void,
            (&raw mut GAME.r_plane.floorclip as *mut ::core::ffi::c_short).offset(start as isize)
                as *const ::core::ffi::c_void,
            (2 as ::core::ffi::c_int * (rw_stopx - start)) as size_t,
        );
        (*ds_p).sprbottomclip = GAME.r_plane.lastopening.offset(-(start as isize));
        GAME.r_plane.lastopening = GAME.r_plane.lastopening.offset((rw_stopx - start) as isize);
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
