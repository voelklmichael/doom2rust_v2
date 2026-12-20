use crate::src::i_system::{I_Error};
use crate::src::m_fixed::{FixedMul};
use crate::src::r_data::{R_GetColumn};
use crate::src::r_main::{R_PointToDist, R_ScaleFromGlobalAngle};
use crate::src::r_plane::{R_CheckPlane};
use crate::src::r_things::{R_DrawMaskedColumn};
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
pub static mut toptexture: ::core::ffi::c_int = 0;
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
    GAME.r_bsp.curline = (*ds).curline;
    GAME.r_bsp.frontsector = (*GAME.r_bsp.curline).frontsector;
    GAME.r_bsp.backsector = (*GAME.r_bsp.curline).backsector;
    texnum = *GAME.r_data.texturetranslation.offset((*(*GAME.r_bsp.curline).sidedef).midtexture as isize);
    lightnum = ((*GAME.r_bsp.frontsector).lightlevel as ::core::ffi::c_int >> LIGHTSEGSHIFT) + GAME.r_main.extralight;
    if (*(*GAME.r_bsp.curline).v1).y == (*(*GAME.r_bsp.curline).v2).y {
        lightnum -= 1;
    } else if (*(*GAME.r_bsp.curline).v1).x == (*(*GAME.r_bsp.curline).v2).x {
        lightnum += 1;
    }
    if lightnum < 0 as ::core::ffi::c_int {
        GAME.r_segs.walllights = &raw mut *(&raw mut GAME.r_main.scalelight as *mut [*mut lighttable_t; 48])
            .offset(0 as ::core::ffi::c_int as isize)
            as *mut *mut lighttable_t;
    } else if lightnum >= LIGHTLEVELS {
        GAME.r_segs.walllights = &raw mut *(&raw mut GAME.r_main.scalelight as *mut [*mut lighttable_t; 48])
            .offset((LIGHTLEVELS - 1 as ::core::ffi::c_int) as isize)
            as *mut *mut lighttable_t;
    } else {
        GAME.r_segs.walllights = &raw mut *(&raw mut GAME.r_main.scalelight as *mut [*mut lighttable_t; 48])
            .offset(lightnum as isize) as *mut *mut lighttable_t;
    }
    GAME.r_segs.maskedtexturecol = (*ds).maskedtexturecol;
    GAME.r_segs.rw_scalestep = (*ds).scalestep;
    GAME.r_things.spryscale = (*ds).scale1 + (x1 as fixed_t - (*ds).x1 as fixed_t) * GAME.r_segs.rw_scalestep;
    GAME.r_things.mfloorclip = (*ds).sprbottomclip;
    GAME.r_things.mceilingclip = (*ds).sprtopclip;
    if (*(*GAME.r_bsp.curline).linedef).flags as ::core::ffi::c_int & ML_DONTPEGBOTTOM != 0 {
        GAME.r_draw.dc_texturemid = if (*GAME.r_bsp.frontsector).floorheight > (*GAME.r_bsp.backsector).floorheight {
            (*GAME.r_bsp.frontsector).floorheight
        } else {
            (*GAME.r_bsp.backsector).floorheight
        };
        GAME.r_draw.dc_texturemid = GAME.r_draw.dc_texturemid + *GAME.r_data.textureheight.offset(texnum as isize) - GAME.r_main.viewz;
    } else {
        GAME.r_draw.dc_texturemid = if (*GAME.r_bsp.frontsector).ceilingheight < (*GAME.r_bsp.backsector).ceilingheight {
            (*GAME.r_bsp.frontsector).ceilingheight
        } else {
            (*GAME.r_bsp.backsector).ceilingheight
        };
        GAME.r_draw.dc_texturemid = GAME.r_draw.dc_texturemid - GAME.r_main.viewz;
    }
    GAME.r_draw.dc_texturemid += (*(*GAME.r_bsp.curline).sidedef).rowoffset;
    if !GAME.r_main.fixedcolormap.is_null() {
        GAME.r_draw.dc_colormap = GAME.r_main.fixedcolormap;
    }
    GAME.r_draw.dc_x = x1;
    while GAME.r_draw.dc_x <= x2 {
        if *GAME.r_segs.maskedtexturecol.offset(GAME.r_draw.dc_x as isize) as ::core::ffi::c_int != SHRT_MAX {
            if GAME.r_main.fixedcolormap.is_null() {
                index = (GAME.r_things.spryscale >> LIGHTSCALESHIFT) as ::core::ffi::c_uint;
                if index >= MAXLIGHTSCALE as ::core::ffi::c_uint {
                    index = (MAXLIGHTSCALE - 1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
                }
                GAME.r_draw.dc_colormap = *GAME.r_segs.walllights.offset(index as isize);
            }
            GAME.r_things.sprtopscreen = GAME.r_main.centeryfrac - FixedMul(GAME.r_draw.dc_texturemid, GAME.r_things.spryscale);
            GAME.r_draw.dc_iscale = (0xffffffff as ::core::ffi::c_uint)
                .wrapping_div(GAME.r_things.spryscale as ::core::ffi::c_uint) as fixed_t;
            col = R_GetColumn(
                texnum,
                *GAME.r_segs.maskedtexturecol.offset(GAME.r_draw.dc_x as isize) as ::core::ffi::c_int,
            )
            .offset(-(3 as ::core::ffi::c_int as isize)) as *mut column_t;
            R_DrawMaskedColumn(col);
            *GAME.r_segs.maskedtexturecol.offset(GAME.r_draw.dc_x as isize) = SHRT_MAX as ::core::ffi::c_short;
        }
        GAME.r_things.spryscale += GAME.r_segs.rw_scalestep;
        GAME.r_draw.dc_x += 1;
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
    while GAME.r_segs.rw_x < GAME.r_segs.rw_stopx {
        yl = GAME.r_segs.topfrac as ::core::ffi::c_int + HEIGHTUNIT - 1 as ::core::ffi::c_int >> HEIGHTBITS;
        if yl < GAME.r_plane.ceilingclip[GAME.r_segs.rw_x as usize] as ::core::ffi::c_int + 1 as ::core::ffi::c_int {
            yl = GAME.r_plane.ceilingclip[GAME.r_segs.rw_x as usize] as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
        }
        if GAME.r_segs.markceiling != 0 {
            top = GAME.r_plane.ceilingclip[GAME.r_segs.rw_x as usize] as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
            bottom = yl - 1 as ::core::ffi::c_int;
            if bottom >= GAME.r_plane.floorclip[GAME.r_segs.rw_x as usize] as ::core::ffi::c_int {
                bottom = GAME.r_plane.floorclip[GAME.r_segs.rw_x as usize] as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
            }
            if top <= bottom {
                (*GAME.r_plane.ceilingplane).top[GAME.r_segs.rw_x as usize] = top as byte;
                (*GAME.r_plane.ceilingplane).bottom[GAME.r_segs.rw_x as usize] = bottom as byte;
            }
        }
        yh = (GAME.r_segs.bottomfrac >> HEIGHTBITS) as ::core::ffi::c_int;
        if yh >= GAME.r_plane.floorclip[GAME.r_segs.rw_x as usize] as ::core::ffi::c_int {
            yh = GAME.r_plane.floorclip[GAME.r_segs.rw_x as usize] as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        }
        if GAME.r_segs.markfloor != 0 {
            top = yh + 1 as ::core::ffi::c_int;
            bottom = GAME.r_plane.floorclip[GAME.r_segs.rw_x as usize] as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
            if top <= GAME.r_plane.ceilingclip[GAME.r_segs.rw_x as usize] as ::core::ffi::c_int {
                top = GAME.r_plane.ceilingclip[GAME.r_segs.rw_x as usize] as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
            }
            if top <= bottom {
                (*GAME.r_plane.floorplane).top[GAME.r_segs.rw_x as usize] = top as byte;
                (*GAME.r_plane.floorplane).bottom[GAME.r_segs.rw_x as usize] = bottom as byte;
            }
        }
        if GAME.r_segs.segtextured != 0 {
            angle = GAME.r_segs.rw_centerangle.wrapping_add(GAME.r_main.xtoviewangle[GAME.r_segs.rw_x as usize]) >> ANGLETOFINESHIFT;
            texturecolumn = GAME.r_segs.rw_offset - FixedMul(GAME.tables.finetangent[angle as usize], GAME.r_segs.rw_distance);
            texturecolumn >>= FRACBITS;
            index = (GAME.r_segs.rw_scale >> LIGHTSCALESHIFT) as ::core::ffi::c_uint;
            if index >= MAXLIGHTSCALE as ::core::ffi::c_uint {
                index = (MAXLIGHTSCALE - 1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
            }
            GAME.r_draw.dc_colormap = *GAME.r_segs.walllights.offset(index as isize);
            GAME.r_draw.dc_x = GAME.r_segs.rw_x;
            GAME.r_draw.dc_iscale = (0xffffffff as ::core::ffi::c_uint)
                .wrapping_div(GAME.r_segs.rw_scale as ::core::ffi::c_uint) as fixed_t;
        } else {
            texturecolumn = 0 as ::core::ffi::c_int as fixed_t;
        }
        if GAME.r_segs.midtexture != 0 {
            GAME.r_draw.dc_yl = yl;
            GAME.r_draw.dc_yh = yh;
            GAME.r_draw.dc_texturemid = GAME.r_segs.rw_midtexturemid;
            GAME.r_draw.dc_source = R_GetColumn(GAME.r_segs.midtexture, texturecolumn as ::core::ffi::c_int);
            GAME.r_main.colfunc.expect("non-null function pointer")();
            GAME.r_plane.ceilingclip[GAME.r_segs.rw_x as usize] = GAME.r_draw.viewheight as ::core::ffi::c_short;
            GAME.r_plane.floorclip[GAME.r_segs.rw_x as usize] = -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
        } else {
            if toptexture != 0 {
                mid = (GAME.r_segs.pixhigh >> HEIGHTBITS) as ::core::ffi::c_int;
                GAME.r_segs.pixhigh += GAME.r_segs.pixhighstep;
                if mid >= GAME.r_plane.floorclip[GAME.r_segs.rw_x as usize] as ::core::ffi::c_int {
                    mid = GAME.r_plane.floorclip[GAME.r_segs.rw_x as usize] as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
                }
                if mid >= yl {
                    GAME.r_draw.dc_yl = yl;
                    GAME.r_draw.dc_yh = mid;
                    GAME.r_draw.dc_texturemid = GAME.r_segs.rw_toptexturemid;
                    GAME.r_draw.dc_source = R_GetColumn(toptexture, texturecolumn as ::core::ffi::c_int);
                    GAME.r_main.colfunc.expect("non-null function pointer")();
                    GAME.r_plane.ceilingclip[GAME.r_segs.rw_x as usize] = mid as ::core::ffi::c_short;
                } else {
                    GAME.r_plane.ceilingclip[GAME.r_segs.rw_x as usize] =
                        (yl - 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
                }
            } else if GAME.r_segs.markceiling != 0 {
                GAME.r_plane.ceilingclip[GAME.r_segs.rw_x as usize] = (yl - 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
            }
            if GAME.r_segs.bottomtexture != 0 {
                mid = GAME.r_segs.pixlow as ::core::ffi::c_int + HEIGHTUNIT - 1 as ::core::ffi::c_int
                    >> HEIGHTBITS;
                GAME.r_segs.pixlow += GAME.r_segs.pixlowstep;
                if mid <= GAME.r_plane.ceilingclip[GAME.r_segs.rw_x as usize] as ::core::ffi::c_int {
                    mid =
                        GAME.r_plane.ceilingclip[GAME.r_segs.rw_x as usize] as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
                }
                if mid <= yh {
                    GAME.r_draw.dc_yl = mid;
                    GAME.r_draw.dc_yh = yh;
                    GAME.r_draw.dc_texturemid = GAME.r_segs.rw_bottomtexturemid;
                    GAME.r_draw.dc_source = R_GetColumn(GAME.r_segs.bottomtexture, texturecolumn as ::core::ffi::c_int);
                    GAME.r_main.colfunc.expect("non-null function pointer")();
                    GAME.r_plane.floorclip[GAME.r_segs.rw_x as usize] = mid as ::core::ffi::c_short;
                } else {
                    GAME.r_plane.floorclip[GAME.r_segs.rw_x as usize] =
                        (yh + 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
                }
            } else if GAME.r_segs.markfloor != 0 {
                GAME.r_plane.floorclip[GAME.r_segs.rw_x as usize] = (yh + 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
            }
            if GAME.r_segs.maskedtexture != 0 {
                *GAME.r_segs.maskedtexturecol.offset(GAME.r_segs.rw_x as isize) = texturecolumn as ::core::ffi::c_short;
            }
        }
        GAME.r_segs.rw_scale += GAME.r_segs.rw_scalestep;
        GAME.r_segs.topfrac += GAME.r_segs.topstep;
        GAME.r_segs.bottomfrac += GAME.r_segs.bottomstep;
        GAME.r_segs.rw_x += 1;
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
    if GAME.r_bsp.ds_p == (&raw mut GAME.r_bsp.drawsegs as *mut drawseg_t).offset(MAXDRAWSEGS as isize) as *mut drawseg_t
    {
        return;
    }
    if start >= GAME.r_draw.viewwidth || start > stop {
        I_Error(
            b"Bad R_RenderWallRange: %i to %i\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            start,
            stop,
        );
    }
    GAME.r_bsp.sidedef = (*GAME.r_bsp.curline).sidedef;
    GAME.r_bsp.linedef = (*GAME.r_bsp.curline).linedef;
    (*GAME.r_bsp.linedef).flags = ((*GAME.r_bsp.linedef).flags as ::core::ffi::c_int | ML_MAPPED) as ::core::ffi::c_short;
    GAME.r_segs.rw_normalangle = (*GAME.r_bsp.curline).angle.wrapping_add(ANG90 as angle_t);
    offsetangle =
        abs(GAME.r_segs.rw_normalangle.wrapping_sub(GAME.r_segs.rw_angle1 as angle_t) as ::core::ffi::c_int) as angle_t;
    if offsetangle > ANG90 as angle_t {
        offsetangle = ANG90 as angle_t;
    }
    distangle = (ANG90 as angle_t).wrapping_sub(offsetangle);
    hyp = R_PointToDist((*(*GAME.r_bsp.curline).v1).x, (*(*GAME.r_bsp.curline).v1).y);
    sineval = GAME.tables.finesine[(distangle >> ANGLETOFINESHIFT) as usize];
    GAME.r_segs.rw_distance = FixedMul(hyp, sineval);
    GAME.r_segs.rw_x = start;
    (*GAME.r_bsp.ds_p).x1 = GAME.r_segs.rw_x;
    (*GAME.r_bsp.ds_p).x2 = stop;
    (*GAME.r_bsp.ds_p).curline = GAME.r_bsp.curline;
    GAME.r_segs.rw_stopx = stop + 1 as ::core::ffi::c_int;
    GAME.r_segs.rw_scale = R_ScaleFromGlobalAngle(GAME.r_main.viewangle.wrapping_add(GAME.r_main.xtoviewangle[start as usize]));
    (*GAME.r_bsp.ds_p).scale1 = GAME.r_segs.rw_scale;
    if stop > start {
        (*GAME.r_bsp.ds_p).scale2 =
            R_ScaleFromGlobalAngle(GAME.r_main.viewangle.wrapping_add(GAME.r_main.xtoviewangle[stop as usize]));
        GAME.r_segs.rw_scalestep = (((*GAME.r_bsp.ds_p).scale2 as ::core::ffi::c_int - GAME.r_segs.rw_scale as ::core::ffi::c_int)
            / (stop - start)) as fixed_t;
        (*GAME.r_bsp.ds_p).scalestep = GAME.r_segs.rw_scalestep;
    } else {
        (*GAME.r_bsp.ds_p).scale2 = (*GAME.r_bsp.ds_p).scale1;
    }
    GAME.r_segs.worldtop = ((*GAME.r_bsp.frontsector).ceilingheight - GAME.r_main.viewz) as ::core::ffi::c_int;
    GAME.r_segs.worldbottom = ((*GAME.r_bsp.frontsector).floorheight - GAME.r_main.viewz) as ::core::ffi::c_int;
    GAME.r_segs.maskedtexture = 0 as boolean;
    GAME.r_segs.bottomtexture = GAME.r_segs.maskedtexture as ::core::ffi::c_int;
    toptexture = GAME.r_segs.bottomtexture;
    GAME.r_segs.midtexture = toptexture;
    (*GAME.r_bsp.ds_p).maskedtexturecol = ::core::ptr::null_mut::<::core::ffi::c_short>();
    if GAME.r_bsp.backsector.is_null() {
        GAME.r_segs.midtexture = *GAME.r_data.texturetranslation.offset((*GAME.r_bsp.sidedef).midtexture as isize);
        GAME.r_segs.markceiling = true_0 as boolean;
        GAME.r_segs.markfloor = GAME.r_segs.markceiling;
        if (*GAME.r_bsp.linedef).flags as ::core::ffi::c_int & ML_DONTPEGBOTTOM != 0 {
            vtop =
                (*GAME.r_bsp.frontsector).floorheight + *GAME.r_data.textureheight.offset((*GAME.r_bsp.sidedef).midtexture as isize);
            GAME.r_segs.rw_midtexturemid = vtop - GAME.r_main.viewz;
        } else {
            GAME.r_segs.rw_midtexturemid = GAME.r_segs.worldtop as fixed_t;
        }
        GAME.r_segs.rw_midtexturemid += (*GAME.r_bsp.sidedef).rowoffset;
        (*GAME.r_bsp.ds_p).silhouette = SIL_BOTH;
        (*GAME.r_bsp.ds_p).sprtopclip = &raw mut GAME.r_things.screenheightarray as *mut ::core::ffi::c_short;
        (*GAME.r_bsp.ds_p).sprbottomclip = &raw mut GAME.r_things.negonearray as *mut ::core::ffi::c_short;
        (*GAME.r_bsp.ds_p).bsilheight = INT_MAX as fixed_t;
        (*GAME.r_bsp.ds_p).tsilheight = INT_MIN as fixed_t;
    } else {
        (*GAME.r_bsp.ds_p).sprbottomclip = ::core::ptr::null_mut::<::core::ffi::c_short>();
        (*GAME.r_bsp.ds_p).sprtopclip = (*GAME.r_bsp.ds_p).sprbottomclip;
        (*GAME.r_bsp.ds_p).silhouette = 0 as ::core::ffi::c_int;
        if (*GAME.r_bsp.frontsector).floorheight > (*GAME.r_bsp.backsector).floorheight {
            (*GAME.r_bsp.ds_p).silhouette = SIL_BOTTOM;
            (*GAME.r_bsp.ds_p).bsilheight = (*GAME.r_bsp.frontsector).floorheight;
        } else if (*GAME.r_bsp.backsector).floorheight > GAME.r_main.viewz {
            (*GAME.r_bsp.ds_p).silhouette = SIL_BOTTOM;
            (*GAME.r_bsp.ds_p).bsilheight = INT_MAX as fixed_t;
        }
        if (*GAME.r_bsp.frontsector).ceilingheight < (*GAME.r_bsp.backsector).ceilingheight {
            (*GAME.r_bsp.ds_p).silhouette |= SIL_TOP;
            (*GAME.r_bsp.ds_p).tsilheight = (*GAME.r_bsp.frontsector).ceilingheight;
        } else if (*GAME.r_bsp.backsector).ceilingheight < GAME.r_main.viewz {
            (*GAME.r_bsp.ds_p).silhouette |= SIL_TOP;
            (*GAME.r_bsp.ds_p).tsilheight = INT_MIN as fixed_t;
        }
        if (*GAME.r_bsp.backsector).ceilingheight <= (*GAME.r_bsp.frontsector).floorheight {
            (*GAME.r_bsp.ds_p).sprbottomclip = &raw mut GAME.r_things.negonearray as *mut ::core::ffi::c_short;
            (*GAME.r_bsp.ds_p).bsilheight = INT_MAX as fixed_t;
            (*GAME.r_bsp.ds_p).silhouette |= SIL_BOTTOM;
        }
        if (*GAME.r_bsp.backsector).floorheight >= (*GAME.r_bsp.frontsector).ceilingheight {
            (*GAME.r_bsp.ds_p).sprtopclip = &raw mut GAME.r_things.screenheightarray as *mut ::core::ffi::c_short;
            (*GAME.r_bsp.ds_p).tsilheight = INT_MIN as fixed_t;
            (*GAME.r_bsp.ds_p).silhouette |= SIL_TOP;
        }
        GAME.r_segs.worldhigh = ((*GAME.r_bsp.backsector).ceilingheight - GAME.r_main.viewz) as ::core::ffi::c_int;
        GAME.r_segs.worldlow = ((*GAME.r_bsp.backsector).floorheight - GAME.r_main.viewz) as ::core::ffi::c_int;
        if (*GAME.r_bsp.frontsector).ceilingpic as ::core::ffi::c_int == GAME.r_sky.skyflatnum
            && (*GAME.r_bsp.backsector).ceilingpic as ::core::ffi::c_int == GAME.r_sky.skyflatnum
        {
            GAME.r_segs.worldtop = GAME.r_segs.worldhigh;
        }
        if GAME.r_segs.worldlow != GAME.r_segs.worldbottom
            || (*GAME.r_bsp.backsector).floorpic as ::core::ffi::c_int
                != (*GAME.r_bsp.frontsector).floorpic as ::core::ffi::c_int
            || (*GAME.r_bsp.backsector).lightlevel as ::core::ffi::c_int
                != (*GAME.r_bsp.frontsector).lightlevel as ::core::ffi::c_int
        {
            GAME.r_segs.markfloor = true_0 as boolean;
        } else {
            GAME.r_segs.markfloor = false_0 as boolean;
        }
        if GAME.r_segs.worldhigh != GAME.r_segs.worldtop
            || (*GAME.r_bsp.backsector).ceilingpic as ::core::ffi::c_int
                != (*GAME.r_bsp.frontsector).ceilingpic as ::core::ffi::c_int
            || (*GAME.r_bsp.backsector).lightlevel as ::core::ffi::c_int
                != (*GAME.r_bsp.frontsector).lightlevel as ::core::ffi::c_int
        {
            GAME.r_segs.markceiling = true_0 as boolean;
        } else {
            GAME.r_segs.markceiling = false_0 as boolean;
        }
        if (*GAME.r_bsp.backsector).ceilingheight <= (*GAME.r_bsp.frontsector).floorheight
            || (*GAME.r_bsp.backsector).floorheight >= (*GAME.r_bsp.frontsector).ceilingheight
        {
            GAME.r_segs.markfloor = true_0 as boolean;
            GAME.r_segs.markceiling = GAME.r_segs.markfloor;
        }
        if GAME.r_segs.worldhigh < GAME.r_segs.worldtop {
            toptexture = *GAME.r_data.texturetranslation.offset((*GAME.r_bsp.sidedef).toptexture as isize);
            if (*GAME.r_bsp.linedef).flags as ::core::ffi::c_int & ML_DONTPEGTOP != 0 {
                GAME.r_segs.rw_toptexturemid = GAME.r_segs.worldtop as fixed_t;
            } else {
                vtop = (*GAME.r_bsp.backsector).ceilingheight
                    + *GAME.r_data.textureheight.offset((*GAME.r_bsp.sidedef).toptexture as isize);
                GAME.r_segs.rw_toptexturemid = vtop - GAME.r_main.viewz;
            }
        }
        if GAME.r_segs.worldlow > GAME.r_segs.worldbottom {
            GAME.r_segs.bottomtexture = *GAME.r_data.texturetranslation.offset((*GAME.r_bsp.sidedef).bottomtexture as isize);
            if (*GAME.r_bsp.linedef).flags as ::core::ffi::c_int & ML_DONTPEGBOTTOM != 0 {
                GAME.r_segs.rw_bottomtexturemid = GAME.r_segs.worldtop as fixed_t;
            } else {
                GAME.r_segs.rw_bottomtexturemid = GAME.r_segs.worldlow as fixed_t;
            }
        }
        GAME.r_segs.rw_toptexturemid += (*GAME.r_bsp.sidedef).rowoffset;
        GAME.r_segs.rw_bottomtexturemid += (*GAME.r_bsp.sidedef).rowoffset;
        if (*GAME.r_bsp.sidedef).midtexture != 0 {
            GAME.r_segs.maskedtexture = true_0 as boolean;
            GAME.r_segs.maskedtexturecol = GAME.r_plane.lastopening.offset(-(GAME.r_segs.rw_x as isize));
            (*GAME.r_bsp.ds_p).maskedtexturecol = GAME.r_segs.maskedtexturecol;
            GAME.r_plane.lastopening = GAME.r_plane.lastopening.offset((GAME.r_segs.rw_stopx - GAME.r_segs.rw_x) as isize);
        }
    }
    GAME.r_segs.segtextured = (GAME.r_segs.midtexture | toptexture | GAME.r_segs.bottomtexture) as boolean | GAME.r_segs.maskedtexture;
    if GAME.r_segs.segtextured != 0 {
        offsetangle = GAME.r_segs.rw_normalangle.wrapping_sub(GAME.r_segs.rw_angle1 as angle_t);
        if offsetangle > ANG180 {
            offsetangle = offsetangle.wrapping_neg();
        }
        if offsetangle > ANG90 as angle_t {
            offsetangle = ANG90 as angle_t;
        }
        sineval = GAME.tables.finesine[(offsetangle >> ANGLETOFINESHIFT) as usize];
        GAME.r_segs.rw_offset = FixedMul(hyp, sineval);
        if GAME.r_segs.rw_normalangle.wrapping_sub(GAME.r_segs.rw_angle1 as angle_t) < ANG180 {
            GAME.r_segs.rw_offset = -GAME.r_segs.rw_offset;
        }
        GAME.r_segs.rw_offset += (*GAME.r_bsp.sidedef).textureoffset + (*GAME.r_bsp.curline).offset;
        GAME.r_segs.rw_centerangle = (ANG90 as angle_t)
            .wrapping_add(GAME.r_main.viewangle)
            .wrapping_sub(GAME.r_segs.rw_normalangle);
        if GAME.r_main.fixedcolormap.is_null() {
            lightnum =
                ((*GAME.r_bsp.frontsector).lightlevel as ::core::ffi::c_int >> LIGHTSEGSHIFT) + GAME.r_main.extralight;
            if (*(*GAME.r_bsp.curline).v1).y == (*(*GAME.r_bsp.curline).v2).y {
                lightnum -= 1;
            } else if (*(*GAME.r_bsp.curline).v1).x == (*(*GAME.r_bsp.curline).v2).x {
                lightnum += 1;
            }
            if lightnum < 0 as ::core::ffi::c_int {
                GAME.r_segs.walllights = &raw mut *(&raw mut GAME.r_main.scalelight as *mut [*mut lighttable_t; 48])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut *mut lighttable_t;
            } else if lightnum >= LIGHTLEVELS {
                GAME.r_segs.walllights = &raw mut *(&raw mut GAME.r_main.scalelight as *mut [*mut lighttable_t; 48])
                    .offset((LIGHTLEVELS - 1 as ::core::ffi::c_int) as isize)
                    as *mut *mut lighttable_t;
            } else {
                GAME.r_segs.walllights = &raw mut *(&raw mut GAME.r_main.scalelight as *mut [*mut lighttable_t; 48])
                    .offset(lightnum as isize)
                    as *mut *mut lighttable_t;
            }
        }
    }
    if (*GAME.r_bsp.frontsector).floorheight >= GAME.r_main.viewz {
        GAME.r_segs.markfloor = false_0 as boolean;
    }
    if (*GAME.r_bsp.frontsector).ceilingheight <= GAME.r_main.viewz
        && (*GAME.r_bsp.frontsector).ceilingpic as ::core::ffi::c_int != GAME.r_sky.skyflatnum
    {
        GAME.r_segs.markceiling = false_0 as boolean;
    }
    GAME.r_segs.worldtop >>= 4 as ::core::ffi::c_int;
    GAME.r_segs.worldbottom >>= 4 as ::core::ffi::c_int;
    GAME.r_segs.topstep = -FixedMul(GAME.r_segs.rw_scalestep, GAME.r_segs.worldtop as fixed_t);
    GAME.r_segs.topfrac = (GAME.r_main.centeryfrac >> 4 as ::core::ffi::c_int) - FixedMul(GAME.r_segs.worldtop as fixed_t, GAME.r_segs.rw_scale);
    GAME.r_segs.bottomstep = -FixedMul(GAME.r_segs.rw_scalestep, GAME.r_segs.worldbottom as fixed_t);
    GAME.r_segs.bottomfrac =
        (GAME.r_main.centeryfrac >> 4 as ::core::ffi::c_int) - FixedMul(GAME.r_segs.worldbottom as fixed_t, GAME.r_segs.rw_scale);
    if !GAME.r_bsp.backsector.is_null() {
        GAME.r_segs.worldhigh >>= 4 as ::core::ffi::c_int;
        GAME.r_segs.worldlow >>= 4 as ::core::ffi::c_int;
        if GAME.r_segs.worldhigh < GAME.r_segs.worldtop {
            GAME.r_segs.pixhigh =
                (GAME.r_main.centeryfrac >> 4 as ::core::ffi::c_int) - FixedMul(GAME.r_segs.worldhigh as fixed_t, GAME.r_segs.rw_scale);
            GAME.r_segs.pixhighstep = -FixedMul(GAME.r_segs.rw_scalestep, GAME.r_segs.worldhigh as fixed_t);
        }
        if GAME.r_segs.worldlow > GAME.r_segs.worldbottom {
            GAME.r_segs.pixlow =
                (GAME.r_main.centeryfrac >> 4 as ::core::ffi::c_int) - FixedMul(GAME.r_segs.worldlow as fixed_t, GAME.r_segs.rw_scale);
            GAME.r_segs.pixlowstep = -FixedMul(GAME.r_segs.rw_scalestep, GAME.r_segs.worldlow as fixed_t);
        }
    }
    if GAME.r_segs.markceiling != 0 {
        GAME.r_plane.ceilingplane = R_CheckPlane(GAME.r_plane.ceilingplane, GAME.r_segs.rw_x, GAME.r_segs.rw_stopx - 1 as ::core::ffi::c_int);
    }
    if GAME.r_segs.markfloor != 0 {
        GAME.r_plane.floorplane = R_CheckPlane(GAME.r_plane.floorplane, GAME.r_segs.rw_x, GAME.r_segs.rw_stopx - 1 as ::core::ffi::c_int);
    }
    R_RenderSegLoop();
    if ((*GAME.r_bsp.ds_p).silhouette & SIL_TOP != 0 || GAME.r_segs.maskedtexture != 0) && (*GAME.r_bsp.ds_p).sprtopclip.is_null() {
        memcpy(
            GAME.r_plane.lastopening as *mut ::core::ffi::c_void,
            (&raw mut GAME.r_plane.ceilingclip as *mut ::core::ffi::c_short).offset(start as isize)
                as *const ::core::ffi::c_void,
            (2 as ::core::ffi::c_int * (GAME.r_segs.rw_stopx - start)) as size_t,
        );
        (*GAME.r_bsp.ds_p).sprtopclip = GAME.r_plane.lastopening.offset(-(start as isize));
        GAME.r_plane.lastopening = GAME.r_plane.lastopening.offset((GAME.r_segs.rw_stopx - start) as isize);
    }
    if ((*GAME.r_bsp.ds_p).silhouette & SIL_BOTTOM != 0 || GAME.r_segs.maskedtexture != 0)
        && (*GAME.r_bsp.ds_p).sprbottomclip.is_null()
    {
        memcpy(
            GAME.r_plane.lastopening as *mut ::core::ffi::c_void,
            (&raw mut GAME.r_plane.floorclip as *mut ::core::ffi::c_short).offset(start as isize)
                as *const ::core::ffi::c_void,
            (2 as ::core::ffi::c_int * (GAME.r_segs.rw_stopx - start)) as size_t,
        );
        (*GAME.r_bsp.ds_p).sprbottomclip = GAME.r_plane.lastopening.offset(-(start as isize));
        GAME.r_plane.lastopening = GAME.r_plane.lastopening.offset((GAME.r_segs.rw_stopx - start) as isize);
    }
    if GAME.r_segs.maskedtexture != 0 && (*GAME.r_bsp.ds_p).silhouette & SIL_TOP == 0 {
        (*GAME.r_bsp.ds_p).silhouette |= SIL_TOP;
        (*GAME.r_bsp.ds_p).tsilheight = INT_MIN as fixed_t;
    }
    if GAME.r_segs.maskedtexture != 0 && (*GAME.r_bsp.ds_p).silhouette & SIL_BOTTOM == 0 {
        (*GAME.r_bsp.ds_p).silhouette |= SIL_BOTTOM;
        (*GAME.r_bsp.ds_p).bsilheight = INT_MAX as fixed_t;
    }
    GAME.r_bsp.ds_p = GAME.r_bsp.ds_p.offset(1);
}

pub struct RSegsState {
    pub segtextured: boolean,
    pub markfloor: boolean,
    pub markceiling: boolean,
    pub maskedtexture: boolean,
    pub bottomtexture: ::core::ffi::c_int,
    pub midtexture: ::core::ffi::c_int,
    pub rw_normalangle: angle_t,
    pub rw_angle1: ::core::ffi::c_int,
    pub rw_x: ::core::ffi::c_int,
    pub rw_stopx: ::core::ffi::c_int,
    pub rw_centerangle: angle_t,
    pub rw_offset: fixed_t,
    pub rw_distance: fixed_t,
    pub rw_scale: fixed_t,
    pub rw_scalestep: fixed_t,
    pub rw_midtexturemid: fixed_t,
    pub rw_toptexturemid: fixed_t,
    pub rw_bottomtexturemid: fixed_t,
    pub worldtop: ::core::ffi::c_int,
    pub worldbottom: ::core::ffi::c_int,
    pub worldhigh: ::core::ffi::c_int,
    pub worldlow: ::core::ffi::c_int,
    pub pixhigh: fixed_t,
    pub pixlow: fixed_t,
    pub pixhighstep: fixed_t,
    pub pixlowstep: fixed_t,
    pub topfrac: fixed_t,
    pub topstep: fixed_t,
    pub bottomfrac: fixed_t,
    pub bottomstep: fixed_t,
    pub walllights: *mut *mut lighttable_t,
    pub maskedtexturecol: *mut ::core::ffi::c_short,
}
impl RSegsState {
    pub const fn new() -> Self {
        Self {
            segtextured: 0,
            markfloor: 0,
            markceiling: 0,
            maskedtexture: 0,
            bottomtexture: 0,
            midtexture: 0,
            rw_normalangle: 0,
            rw_angle1: 0,
            rw_x: 0,
            rw_stopx: 0,
            rw_centerangle: 0,
            rw_offset: 0,
            rw_distance: 0,
            rw_scale: 0,
            rw_scalestep: 0,
            rw_midtexturemid: 0,
            rw_toptexturemid: 0,
            rw_bottomtexturemid: 0,
            worldtop: 0,
            worldbottom: 0,
            worldhigh: 0,
            worldlow: 0,
            pixhigh: 0,
            pixlow: 0,
            pixhighstep: 0,
            pixlowstep: 0,
            topfrac: 0,
            topstep: 0,
            bottomfrac: 0,
            bottomstep: 0,
            walllights: ::core::ptr::null::<*mut lighttable_t>() as *mut *mut lighttable_t,
            maskedtexturecol: ::core::ptr::null::<::core::ffi::c_short>() as *mut ::core::ffi::c_short,
        }
    }
}
