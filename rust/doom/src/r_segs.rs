use crate::types::SegRef;
use crate::src::i_system::{I_Error};
use crate::src::m_fixed::{FixedMul};
use crate::src::r_data::{R_GetColumn};
use crate::src::r_draw::CM_NULL;
use crate::src::r_main::{R_PointToDist, R_ScaleFromGlobalAngle};
use crate::src::r_plane::{R_CheckPlane, CLIP_NULL, CLIP_SCREENH, CLIP_NEGONE};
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
};
use crate::src::game::{GameState};
pub unsafe fn R_RenderMaskedSegRange(g: &mut GameState, 
    ds: usize,
    mut x1: ::core::ffi::c_int,
    mut x2: ::core::ffi::c_int,
) {
    let mut index: ::core::ffi::c_uint = 0;
    let mut col: *mut column_t = ::core::ptr::null_mut::<column_t>();
    let mut lightnum: ::core::ffi::c_int = 0;
    let mut texnum: ::core::ffi::c_int = 0;
    g.r_bsp.curline = SegRef::of(&g.p_setup, g.r_bsp.drawsegs[ds].curline.ptr(&g.p_setup));
    g.r_bsp.frontsector = g.r_bsp.curline.get(&g.p_setup).frontsector;
    g.r_bsp.backsector = g.r_bsp.curline.get(&g.p_setup).backsector;
    texnum = g.r_data.texturetranslation[(*g.r_bsp.curline.get(&g.p_setup).sidedef.ptr(&g.p_setup)).midtexture as usize];
    lightnum = (g.r_bsp.frontsector.get(&g.p_setup).lightlevel as ::core::ffi::c_int >> LIGHTSEGSHIFT) + g.r_main.extralight;
    if (*g.r_bsp.curline.get(&g.p_setup).v1.ptr(&g.p_setup)).y == (*g.r_bsp.curline.get(&g.p_setup).v2.ptr(&g.p_setup)).y {
        lightnum -= 1;
    } else if (*g.r_bsp.curline.get(&g.p_setup).v1.ptr(&g.p_setup)).x == (*g.r_bsp.curline.get(&g.p_setup).v2.ptr(&g.p_setup)).x {
        lightnum += 1;
    }
    if lightnum < 0 as ::core::ffi::c_int {
        g.r_segs.walllights = g.r_main.scalelight[(0 as ::core::ffi::c_int) as usize];
    } else if lightnum >= LIGHTLEVELS {
        g.r_segs.walllights = g.r_main.scalelight[((LIGHTLEVELS - 1 as ::core::ffi::c_int)) as usize];
    } else {
        g.r_segs.walllights = g.r_main.scalelight[(lightnum) as usize];
    }
    g.r_segs.maskedtexturecol = g.r_bsp.drawsegs[ds].maskedtexturecol;
    g.r_segs.rw_scalestep = g.r_bsp.drawsegs[ds].scalestep;
    g.r_things.spryscale = g.r_bsp.drawsegs[ds].scale1 + (x1 as fixed_t - g.r_bsp.drawsegs[ds].x1 as fixed_t) * g.r_segs.rw_scalestep;
    g.r_things.mfloorclip = g.r_bsp.drawsegs[ds].sprbottomclip;
    g.r_things.mceilingclip = g.r_bsp.drawsegs[ds].sprtopclip;
    if (g.r_bsp.curline.get(&g.p_setup).linedef).get(&g.p_setup).flags as ::core::ffi::c_int & ML_DONTPEGBOTTOM != 0 {
        g.r_draw.dc_texturemid = if g.r_bsp.frontsector.get(&g.p_setup).floorheight > g.r_bsp.backsector.get(&g.p_setup).floorheight {
            g.r_bsp.frontsector.get(&g.p_setup).floorheight
        } else {
            g.r_bsp.backsector.get(&g.p_setup).floorheight
        };
        g.r_draw.dc_texturemid = g.r_draw.dc_texturemid + g.r_data.textureheight[texnum as usize] - g.r_main.viewz;
    } else {
        g.r_draw.dc_texturemid = if g.r_bsp.frontsector.get(&g.p_setup).ceilingheight < g.r_bsp.backsector.get(&g.p_setup).ceilingheight {
            g.r_bsp.frontsector.get(&g.p_setup).ceilingheight
        } else {
            g.r_bsp.backsector.get(&g.p_setup).ceilingheight
        };
        g.r_draw.dc_texturemid = g.r_draw.dc_texturemid - g.r_main.viewz;
    }
    g.r_draw.dc_texturemid += (*g.r_bsp.curline.get(&g.p_setup).sidedef.ptr(&g.p_setup)).rowoffset;
    if g.r_main.fixedcolormap != CM_NULL {
        g.r_draw.dc_colormap = g.r_main.fixedcolormap;
    }
    g.r_draw.dc_x = x1;
    while g.r_draw.dc_x <= x2 {
        if g.r_plane.clipmem[(g.r_segs.maskedtexturecol + g.r_draw.dc_x as isize) as usize] as ::core::ffi::c_int != SHRT_MAX {
            if g.r_main.fixedcolormap == CM_NULL {
                index = (g.r_things.spryscale >> LIGHTSCALESHIFT) as ::core::ffi::c_uint;
                if index >= MAXLIGHTSCALE as ::core::ffi::c_uint {
                    index = (MAXLIGHTSCALE - 1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
                }
                g.r_draw.dc_colormap = g.r_segs.walllights[index as usize];
            }
            g.r_things.sprtopscreen = g.r_main.centeryfrac - FixedMul(g.r_draw.dc_texturemid, g.r_things.spryscale);
            g.r_draw.dc_iscale = (0xffffffff as ::core::ffi::c_uint)
                .wrapping_div(g.r_things.spryscale as ::core::ffi::c_uint) as fixed_t;
            let mcol = g.r_plane.clipmem[(g.r_segs.maskedtexturecol + g.r_draw.dc_x as isize) as usize] as ::core::ffi::c_int;
            let (csrc, cofs) = R_GetColumn(g, texnum, mcol);
            // the column header sits 3 bytes before the data (vanilla: pointer arithmetic)
            R_DrawMaskedColumn(g, csrc, cofs.wrapping_sub(3));
            g.r_plane.clipmem[(g.r_segs.maskedtexturecol + g.r_draw.dc_x as isize) as usize] = SHRT_MAX as ::core::ffi::c_short;
        }
        g.r_things.spryscale += g.r_segs.rw_scalestep;
        g.r_draw.dc_x += 1;
    }
}
pub fn R_RenderSegLoop(g: &mut GameState) {
    let mut angle: angle_t = 0;
    let mut index: ::core::ffi::c_uint = 0;
    let mut yl: ::core::ffi::c_int = 0;
    let mut yh: ::core::ffi::c_int = 0;
    let mut mid: ::core::ffi::c_int = 0;
    let mut texturecolumn: fixed_t = 0;
    let mut top: ::core::ffi::c_int = 0;
    let mut bottom: ::core::ffi::c_int = 0;
    while g.r_segs.rw_x < g.r_segs.rw_stopx {
        yl = g.r_segs.topfrac as ::core::ffi::c_int + HEIGHTUNIT - 1 as ::core::ffi::c_int >> HEIGHTBITS;
        if yl < g.r_plane.ceilingclip[g.r_segs.rw_x as usize] as ::core::ffi::c_int + 1 as ::core::ffi::c_int {
            yl = g.r_plane.ceilingclip[g.r_segs.rw_x as usize] as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
        }
        if g.r_segs.markceiling != 0 {
            top = g.r_plane.ceilingclip[g.r_segs.rw_x as usize] as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
            bottom = yl - 1 as ::core::ffi::c_int;
            if bottom >= g.r_plane.floorclip[g.r_segs.rw_x as usize] as ::core::ffi::c_int {
                bottom = g.r_plane.floorclip[g.r_segs.rw_x as usize] as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
            }
            if top <= bottom {
                g.r_plane.visplanes[g.r_plane.ceilingplane].top[(g.r_segs.rw_x + 1) as usize] = top as byte;
                g.r_plane.visplanes[g.r_plane.ceilingplane].bottom[(g.r_segs.rw_x + 1) as usize] = bottom as byte;
            }
        }
        yh = (g.r_segs.bottomfrac >> HEIGHTBITS) as ::core::ffi::c_int;
        if yh >= g.r_plane.floorclip[g.r_segs.rw_x as usize] as ::core::ffi::c_int {
            yh = g.r_plane.floorclip[g.r_segs.rw_x as usize] as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
        }
        if g.r_segs.markfloor != 0 {
            top = yh + 1 as ::core::ffi::c_int;
            bottom = g.r_plane.floorclip[g.r_segs.rw_x as usize] as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
            if top <= g.r_plane.ceilingclip[g.r_segs.rw_x as usize] as ::core::ffi::c_int {
                top = g.r_plane.ceilingclip[g.r_segs.rw_x as usize] as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
            }
            if top <= bottom {
                g.r_plane.visplanes[g.r_plane.floorplane].top[(g.r_segs.rw_x + 1) as usize] = top as byte;
                g.r_plane.visplanes[g.r_plane.floorplane].bottom[(g.r_segs.rw_x + 1) as usize] = bottom as byte;
            }
        }
        if g.r_segs.segtextured != 0 {
            angle = g.r_segs.rw_centerangle.wrapping_add(g.r_main.xtoviewangle[g.r_segs.rw_x as usize]) >> ANGLETOFINESHIFT;
            texturecolumn = g.r_segs.rw_offset - FixedMul(g.tables.finetangent[angle as usize], g.r_segs.rw_distance);
            texturecolumn >>= FRACBITS;
            index = (g.r_segs.rw_scale >> LIGHTSCALESHIFT) as ::core::ffi::c_uint;
            if index >= MAXLIGHTSCALE as ::core::ffi::c_uint {
                index = (MAXLIGHTSCALE - 1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
            }
            g.r_draw.dc_colormap = g.r_segs.walllights[index as usize];
            g.r_draw.dc_x = g.r_segs.rw_x;
            g.r_draw.dc_iscale = (0xffffffff as ::core::ffi::c_uint)
                .wrapping_div(g.r_segs.rw_scale as ::core::ffi::c_uint) as fixed_t;
        } else {
            texturecolumn = 0 as ::core::ffi::c_int as fixed_t;
        }
        if g.r_segs.midtexture != 0 {
            g.r_draw.dc_yl = yl;
            g.r_draw.dc_yh = yh;
            g.r_draw.dc_texturemid = g.r_segs.rw_midtexturemid;
            (g.r_draw.dc_source, g.r_draw.dc_source_ofs) = R_GetColumn(g, g.r_segs.midtexture, texturecolumn as ::core::ffi::c_int);
            g.r_main.colfunc.expect("non-null function pointer")(g);
            g.r_plane.ceilingclip[g.r_segs.rw_x as usize] = g.r_draw.viewheight as ::core::ffi::c_short;
            g.r_plane.floorclip[g.r_segs.rw_x as usize] = -(1 as ::core::ffi::c_int) as ::core::ffi::c_short;
        } else {
            if g.r_segs.toptexture != 0 {
                mid = (g.r_segs.pixhigh >> HEIGHTBITS) as ::core::ffi::c_int;
                g.r_segs.pixhigh += g.r_segs.pixhighstep;
                if mid >= g.r_plane.floorclip[g.r_segs.rw_x as usize] as ::core::ffi::c_int {
                    mid = g.r_plane.floorclip[g.r_segs.rw_x as usize] as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
                }
                if mid >= yl {
                    g.r_draw.dc_yl = yl;
                    g.r_draw.dc_yh = mid;
                    g.r_draw.dc_texturemid = g.r_segs.rw_toptexturemid;
                    (g.r_draw.dc_source, g.r_draw.dc_source_ofs) = R_GetColumn(g, g.r_segs.toptexture, texturecolumn as ::core::ffi::c_int);
                    g.r_main.colfunc.expect("non-null function pointer")(g);
                    g.r_plane.ceilingclip[g.r_segs.rw_x as usize] = mid as ::core::ffi::c_short;
                } else {
                    g.r_plane.ceilingclip[g.r_segs.rw_x as usize] =
                        (yl - 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
                }
            } else if g.r_segs.markceiling != 0 {
                g.r_plane.ceilingclip[g.r_segs.rw_x as usize] = (yl - 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
            }
            if g.r_segs.bottomtexture != 0 {
                mid = g.r_segs.pixlow as ::core::ffi::c_int + HEIGHTUNIT - 1 as ::core::ffi::c_int
                    >> HEIGHTBITS;
                g.r_segs.pixlow += g.r_segs.pixlowstep;
                if mid <= g.r_plane.ceilingclip[g.r_segs.rw_x as usize] as ::core::ffi::c_int {
                    mid =
                        g.r_plane.ceilingclip[g.r_segs.rw_x as usize] as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
                }
                if mid <= yh {
                    g.r_draw.dc_yl = mid;
                    g.r_draw.dc_yh = yh;
                    g.r_draw.dc_texturemid = g.r_segs.rw_bottomtexturemid;
                    (g.r_draw.dc_source, g.r_draw.dc_source_ofs) = R_GetColumn(g, g.r_segs.bottomtexture, texturecolumn as ::core::ffi::c_int);
                    g.r_main.colfunc.expect("non-null function pointer")(g);
                    g.r_plane.floorclip[g.r_segs.rw_x as usize] = mid as ::core::ffi::c_short;
                } else {
                    g.r_plane.floorclip[g.r_segs.rw_x as usize] =
                        (yh + 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
                }
            } else if g.r_segs.markfloor != 0 {
                g.r_plane.floorclip[g.r_segs.rw_x as usize] = (yh + 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
            }
            if g.r_segs.maskedtexture != 0 {
                g.r_plane.clipmem[(g.r_segs.maskedtexturecol + g.r_segs.rw_x as isize) as usize] = texturecolumn as ::core::ffi::c_short;
            }
        }
        g.r_segs.rw_scale += g.r_segs.rw_scalestep;
        g.r_segs.topfrac += g.r_segs.topstep;
        g.r_segs.bottomfrac += g.r_segs.bottomstep;
        g.r_segs.rw_x += 1;
    }
}
pub unsafe fn R_StoreWallRange(g: &mut GameState, 
    mut start: ::core::ffi::c_int,
    mut stop: ::core::ffi::c_int,
) {
    let mut hyp: fixed_t = 0;
    let mut sineval: fixed_t = 0;
    let mut distangle: angle_t = 0;
    let mut offsetangle: angle_t = 0;
    let mut vtop: fixed_t = 0;
    let mut lightnum: ::core::ffi::c_int = 0;
    if g.r_bsp.ds_p == MAXDRAWSEGS as usize {
        return;
    }
    if start >= g.r_draw.viewwidth || start > stop {
        I_Error(g, &::std::format!("Bad R_RenderWallRange: {} to {}", start, stop));
    }
    g.r_bsp.sidedef = g.r_bsp.curline.get(&g.p_setup).sidedef;
    g.r_bsp.linedef = g.r_bsp.curline.get(&g.p_setup).linedef;
    g.r_bsp.linedef.get_mut(&mut g.p_setup).flags = (g.r_bsp.linedef.get(&g.p_setup).flags as ::core::ffi::c_int | ML_MAPPED) as ::core::ffi::c_short;
    g.r_segs.rw_normalangle = g.r_bsp.curline.get(&g.p_setup).angle.wrapping_add(ANG90 as angle_t);
    offsetangle =
        (g.r_segs.rw_normalangle.wrapping_sub(g.r_segs.rw_angle1 as angle_t) as ::core::ffi::c_int).wrapping_abs() as angle_t;
    if offsetangle > ANG90 as angle_t {
        offsetangle = ANG90 as angle_t;
    }
    distangle = (ANG90 as angle_t).wrapping_sub(offsetangle);
    hyp = { let __a0 = (*g.r_bsp.curline.get(&g.p_setup).v1.ptr(&g.p_setup)).x; let __a1 = (*g.r_bsp.curline.get(&g.p_setup).v1.ptr(&g.p_setup)).y; R_PointToDist(g, __a0, __a1) };
    sineval = g.tables.finesine[(distangle >> ANGLETOFINESHIFT) as usize];
    g.r_segs.rw_distance = FixedMul(hyp, sineval);
    g.r_segs.rw_x = start;
    g.r_bsp.drawsegs[g.r_bsp.ds_p].x1 = g.r_segs.rw_x;
    g.r_bsp.drawsegs[g.r_bsp.ds_p].x2 = stop;
    g.r_bsp.drawsegs[g.r_bsp.ds_p].curline = g.r_bsp.curline;
    g.r_segs.rw_stopx = stop + 1 as ::core::ffi::c_int;
    g.r_segs.rw_scale = { let __a0 = g.r_main.viewangle.wrapping_add(g.r_main.xtoviewangle[start as usize]); R_ScaleFromGlobalAngle(g, __a0) };
    g.r_bsp.drawsegs[g.r_bsp.ds_p].scale1 = g.r_segs.rw_scale;
    if stop > start {
        let __va = g.r_main.viewangle.wrapping_add(g.r_main.xtoviewangle[stop as usize]);
        let __sc = R_ScaleFromGlobalAngle(g, __va);
        g.r_bsp.drawsegs[g.r_bsp.ds_p].scale2 = __sc;
        g.r_segs.rw_scalestep = ((g.r_bsp.drawsegs[g.r_bsp.ds_p].scale2 as ::core::ffi::c_int - g.r_segs.rw_scale as ::core::ffi::c_int)
            / (stop - start)) as fixed_t;
        g.r_bsp.drawsegs[g.r_bsp.ds_p].scalestep = g.r_segs.rw_scalestep;
    } else {
        g.r_bsp.drawsegs[g.r_bsp.ds_p].scale2 = g.r_bsp.drawsegs[g.r_bsp.ds_p].scale1;
    }
    g.r_segs.worldtop = (g.r_bsp.frontsector.get(&g.p_setup).ceilingheight - g.r_main.viewz) as ::core::ffi::c_int;
    g.r_segs.worldbottom = (g.r_bsp.frontsector.get(&g.p_setup).floorheight - g.r_main.viewz) as ::core::ffi::c_int;
    g.r_segs.maskedtexture = 0 as boolean;
    g.r_segs.bottomtexture = g.r_segs.maskedtexture as ::core::ffi::c_int;
    g.r_segs.toptexture = g.r_segs.bottomtexture;
    g.r_segs.midtexture = g.r_segs.toptexture;
    g.r_bsp.drawsegs[g.r_bsp.ds_p].maskedtexturecol = CLIP_NULL;
    if g.r_bsp.backsector.is_none() {
        g.r_segs.midtexture = g.r_data.texturetranslation[g.r_bsp.sidedef.get(&g.p_setup).midtexture as usize];
        g.r_segs.markceiling = true_0 as boolean;
        g.r_segs.markfloor = g.r_segs.markceiling;
        if g.r_bsp.linedef.get(&g.p_setup).flags as ::core::ffi::c_int & ML_DONTPEGBOTTOM != 0 {
            vtop =
                g.r_bsp.frontsector.get(&g.p_setup).floorheight + g.r_data.textureheight[g.r_bsp.sidedef.get(&g.p_setup).midtexture as usize];
            g.r_segs.rw_midtexturemid = vtop - g.r_main.viewz;
        } else {
            g.r_segs.rw_midtexturemid = g.r_segs.worldtop as fixed_t;
        }
        g.r_segs.rw_midtexturemid += g.r_bsp.sidedef.get(&g.p_setup).rowoffset;
        g.r_bsp.drawsegs[g.r_bsp.ds_p].silhouette = SIL_BOTH;
        g.r_bsp.drawsegs[g.r_bsp.ds_p].sprtopclip = CLIP_SCREENH;
        g.r_bsp.drawsegs[g.r_bsp.ds_p].sprbottomclip = CLIP_NEGONE;
        g.r_bsp.drawsegs[g.r_bsp.ds_p].bsilheight = INT_MAX as fixed_t;
        g.r_bsp.drawsegs[g.r_bsp.ds_p].tsilheight = INT_MIN as fixed_t;
    } else {
        g.r_bsp.drawsegs[g.r_bsp.ds_p].sprbottomclip = CLIP_NULL;
        g.r_bsp.drawsegs[g.r_bsp.ds_p].sprtopclip = g.r_bsp.drawsegs[g.r_bsp.ds_p].sprbottomclip;
        g.r_bsp.drawsegs[g.r_bsp.ds_p].silhouette = 0 as ::core::ffi::c_int;
        if g.r_bsp.frontsector.get(&g.p_setup).floorheight > g.r_bsp.backsector.get(&g.p_setup).floorheight {
            g.r_bsp.drawsegs[g.r_bsp.ds_p].silhouette = SIL_BOTTOM;
            g.r_bsp.drawsegs[g.r_bsp.ds_p].bsilheight = g.r_bsp.frontsector.get(&g.p_setup).floorheight;
        } else if g.r_bsp.backsector.get(&g.p_setup).floorheight > g.r_main.viewz {
            g.r_bsp.drawsegs[g.r_bsp.ds_p].silhouette = SIL_BOTTOM;
            g.r_bsp.drawsegs[g.r_bsp.ds_p].bsilheight = INT_MAX as fixed_t;
        }
        if g.r_bsp.frontsector.get(&g.p_setup).ceilingheight < g.r_bsp.backsector.get(&g.p_setup).ceilingheight {
            g.r_bsp.drawsegs[g.r_bsp.ds_p].silhouette |= SIL_TOP;
            g.r_bsp.drawsegs[g.r_bsp.ds_p].tsilheight = g.r_bsp.frontsector.get(&g.p_setup).ceilingheight;
        } else if g.r_bsp.backsector.get(&g.p_setup).ceilingheight < g.r_main.viewz {
            g.r_bsp.drawsegs[g.r_bsp.ds_p].silhouette |= SIL_TOP;
            g.r_bsp.drawsegs[g.r_bsp.ds_p].tsilheight = INT_MIN as fixed_t;
        }
        if g.r_bsp.backsector.get(&g.p_setup).ceilingheight <= g.r_bsp.frontsector.get(&g.p_setup).floorheight {
            g.r_bsp.drawsegs[g.r_bsp.ds_p].sprbottomclip = CLIP_NEGONE;
            g.r_bsp.drawsegs[g.r_bsp.ds_p].bsilheight = INT_MAX as fixed_t;
            g.r_bsp.drawsegs[g.r_bsp.ds_p].silhouette |= SIL_BOTTOM;
        }
        if g.r_bsp.backsector.get(&g.p_setup).floorheight >= g.r_bsp.frontsector.get(&g.p_setup).ceilingheight {
            g.r_bsp.drawsegs[g.r_bsp.ds_p].sprtopclip = CLIP_SCREENH;
            g.r_bsp.drawsegs[g.r_bsp.ds_p].tsilheight = INT_MIN as fixed_t;
            g.r_bsp.drawsegs[g.r_bsp.ds_p].silhouette |= SIL_TOP;
        }
        g.r_segs.worldhigh = (g.r_bsp.backsector.get(&g.p_setup).ceilingheight - g.r_main.viewz) as ::core::ffi::c_int;
        g.r_segs.worldlow = (g.r_bsp.backsector.get(&g.p_setup).floorheight - g.r_main.viewz) as ::core::ffi::c_int;
        if g.r_bsp.frontsector.get(&g.p_setup).ceilingpic as ::core::ffi::c_int == g.r_sky.skyflatnum
            && g.r_bsp.backsector.get(&g.p_setup).ceilingpic as ::core::ffi::c_int == g.r_sky.skyflatnum
        {
            g.r_segs.worldtop = g.r_segs.worldhigh;
        }
        if g.r_segs.worldlow != g.r_segs.worldbottom
            || g.r_bsp.backsector.get(&g.p_setup).floorpic as ::core::ffi::c_int
                != g.r_bsp.frontsector.get(&g.p_setup).floorpic as ::core::ffi::c_int
            || g.r_bsp.backsector.get(&g.p_setup).lightlevel as ::core::ffi::c_int
                != g.r_bsp.frontsector.get(&g.p_setup).lightlevel as ::core::ffi::c_int
        {
            g.r_segs.markfloor = true_0 as boolean;
        } else {
            g.r_segs.markfloor = false_0 as boolean;
        }
        if g.r_segs.worldhigh != g.r_segs.worldtop
            || g.r_bsp.backsector.get(&g.p_setup).ceilingpic as ::core::ffi::c_int
                != g.r_bsp.frontsector.get(&g.p_setup).ceilingpic as ::core::ffi::c_int
            || g.r_bsp.backsector.get(&g.p_setup).lightlevel as ::core::ffi::c_int
                != g.r_bsp.frontsector.get(&g.p_setup).lightlevel as ::core::ffi::c_int
        {
            g.r_segs.markceiling = true_0 as boolean;
        } else {
            g.r_segs.markceiling = false_0 as boolean;
        }
        if g.r_bsp.backsector.get(&g.p_setup).ceilingheight <= g.r_bsp.frontsector.get(&g.p_setup).floorheight
            || g.r_bsp.backsector.get(&g.p_setup).floorheight >= g.r_bsp.frontsector.get(&g.p_setup).ceilingheight
        {
            g.r_segs.markfloor = true_0 as boolean;
            g.r_segs.markceiling = g.r_segs.markfloor;
        }
        if g.r_segs.worldhigh < g.r_segs.worldtop {
            g.r_segs.toptexture = g.r_data.texturetranslation[g.r_bsp.sidedef.get(&g.p_setup).toptexture as usize];
            if g.r_bsp.linedef.get(&g.p_setup).flags as ::core::ffi::c_int & ML_DONTPEGTOP != 0 {
                g.r_segs.rw_toptexturemid = g.r_segs.worldtop as fixed_t;
            } else {
                vtop = g.r_bsp.backsector.get(&g.p_setup).ceilingheight
                    + g.r_data.textureheight[g.r_bsp.sidedef.get(&g.p_setup).toptexture as usize];
                g.r_segs.rw_toptexturemid = vtop - g.r_main.viewz;
            }
        }
        if g.r_segs.worldlow > g.r_segs.worldbottom {
            g.r_segs.bottomtexture = g.r_data.texturetranslation[g.r_bsp.sidedef.get(&g.p_setup).bottomtexture as usize];
            if g.r_bsp.linedef.get(&g.p_setup).flags as ::core::ffi::c_int & ML_DONTPEGBOTTOM != 0 {
                g.r_segs.rw_bottomtexturemid = g.r_segs.worldtop as fixed_t;
            } else {
                g.r_segs.rw_bottomtexturemid = g.r_segs.worldlow as fixed_t;
            }
        }
        g.r_segs.rw_toptexturemid += g.r_bsp.sidedef.get(&g.p_setup).rowoffset;
        g.r_segs.rw_bottomtexturemid += g.r_bsp.sidedef.get(&g.p_setup).rowoffset;
        if g.r_bsp.sidedef.get(&g.p_setup).midtexture != 0 {
            g.r_segs.maskedtexture = true_0 as boolean;
            g.r_segs.maskedtexturecol = g.r_plane.lastopening - g.r_segs.rw_x as isize;
            g.r_bsp.drawsegs[g.r_bsp.ds_p].maskedtexturecol = g.r_segs.maskedtexturecol;
            g.r_plane.lastopening += (g.r_segs.rw_stopx - g.r_segs.rw_x) as isize;
        }
    }
    g.r_segs.segtextured = (g.r_segs.midtexture | g.r_segs.toptexture | g.r_segs.bottomtexture) as boolean | g.r_segs.maskedtexture;
    if g.r_segs.segtextured != 0 {
        offsetangle = g.r_segs.rw_normalangle.wrapping_sub(g.r_segs.rw_angle1 as angle_t);
        if offsetangle > ANG180 {
            offsetangle = offsetangle.wrapping_neg();
        }
        if offsetangle > ANG90 as angle_t {
            offsetangle = ANG90 as angle_t;
        }
        sineval = g.tables.finesine[(offsetangle >> ANGLETOFINESHIFT) as usize];
        g.r_segs.rw_offset = FixedMul(hyp, sineval);
        if g.r_segs.rw_normalangle.wrapping_sub(g.r_segs.rw_angle1 as angle_t) < ANG180 {
            g.r_segs.rw_offset = -g.r_segs.rw_offset;
        }
        g.r_segs.rw_offset += g.r_bsp.sidedef.get(&g.p_setup).textureoffset + g.r_bsp.curline.get(&g.p_setup).offset;
        g.r_segs.rw_centerangle = (ANG90 as angle_t)
            .wrapping_add(g.r_main.viewangle)
            .wrapping_sub(g.r_segs.rw_normalangle);
        if g.r_main.fixedcolormap == CM_NULL {
            lightnum =
                (g.r_bsp.frontsector.get(&g.p_setup).lightlevel as ::core::ffi::c_int >> LIGHTSEGSHIFT) + g.r_main.extralight;
            if (*g.r_bsp.curline.get(&g.p_setup).v1.ptr(&g.p_setup)).y == (*g.r_bsp.curline.get(&g.p_setup).v2.ptr(&g.p_setup)).y {
                lightnum -= 1;
            } else if (*g.r_bsp.curline.get(&g.p_setup).v1.ptr(&g.p_setup)).x == (*g.r_bsp.curline.get(&g.p_setup).v2.ptr(&g.p_setup)).x {
                lightnum += 1;
            }
            if lightnum < 0 as ::core::ffi::c_int {
                g.r_segs.walllights = g.r_main.scalelight[(0 as ::core::ffi::c_int) as usize];
            } else if lightnum >= LIGHTLEVELS {
                g.r_segs.walllights = g.r_main.scalelight[((LIGHTLEVELS - 1 as ::core::ffi::c_int)) as usize];
            } else {
                g.r_segs.walllights = g.r_main.scalelight[(lightnum) as usize];
            }
        }
    }
    if g.r_bsp.frontsector.get(&g.p_setup).floorheight >= g.r_main.viewz {
        g.r_segs.markfloor = false_0 as boolean;
    }
    if g.r_bsp.frontsector.get(&g.p_setup).ceilingheight <= g.r_main.viewz
        && g.r_bsp.frontsector.get(&g.p_setup).ceilingpic as ::core::ffi::c_int != g.r_sky.skyflatnum
    {
        g.r_segs.markceiling = false_0 as boolean;
    }
    g.r_segs.worldtop >>= 4 as ::core::ffi::c_int;
    g.r_segs.worldbottom >>= 4 as ::core::ffi::c_int;
    g.r_segs.topstep = -FixedMul(g.r_segs.rw_scalestep, g.r_segs.worldtop as fixed_t);
    g.r_segs.topfrac = (g.r_main.centeryfrac >> 4 as ::core::ffi::c_int) - FixedMul(g.r_segs.worldtop as fixed_t, g.r_segs.rw_scale);
    g.r_segs.bottomstep = -FixedMul(g.r_segs.rw_scalestep, g.r_segs.worldbottom as fixed_t);
    g.r_segs.bottomfrac =
        (g.r_main.centeryfrac >> 4 as ::core::ffi::c_int) - FixedMul(g.r_segs.worldbottom as fixed_t, g.r_segs.rw_scale);
    if !g.r_bsp.backsector.is_none() {
        g.r_segs.worldhigh >>= 4 as ::core::ffi::c_int;
        g.r_segs.worldlow >>= 4 as ::core::ffi::c_int;
        if g.r_segs.worldhigh < g.r_segs.worldtop {
            g.r_segs.pixhigh =
                (g.r_main.centeryfrac >> 4 as ::core::ffi::c_int) - FixedMul(g.r_segs.worldhigh as fixed_t, g.r_segs.rw_scale);
            g.r_segs.pixhighstep = -FixedMul(g.r_segs.rw_scalestep, g.r_segs.worldhigh as fixed_t);
        }
        if g.r_segs.worldlow > g.r_segs.worldbottom {
            g.r_segs.pixlow =
                (g.r_main.centeryfrac >> 4 as ::core::ffi::c_int) - FixedMul(g.r_segs.worldlow as fixed_t, g.r_segs.rw_scale);
            g.r_segs.pixlowstep = -FixedMul(g.r_segs.rw_scalestep, g.r_segs.worldlow as fixed_t);
        }
    }
    if g.r_segs.markceiling != 0 {
        g.r_plane.ceilingplane = R_CheckPlane(g, g.r_plane.ceilingplane, g.r_segs.rw_x, g.r_segs.rw_stopx - 1 as ::core::ffi::c_int);
    }
    if g.r_segs.markfloor != 0 {
        g.r_plane.floorplane = R_CheckPlane(g, g.r_plane.floorplane, g.r_segs.rw_x, g.r_segs.rw_stopx - 1 as ::core::ffi::c_int);
    }
    R_RenderSegLoop(g);
    if (g.r_bsp.drawsegs[g.r_bsp.ds_p].silhouette & SIL_TOP != 0 || g.r_segs.maskedtexture != 0) && g.r_bsp.drawsegs[g.r_bsp.ds_p].sprtopclip == CLIP_NULL {
        {
            let n = (g.r_segs.rw_stopx - start) as usize;
            let dst = g.r_plane.lastopening as usize;
            for k in 0..n {
                g.r_plane.clipmem[dst + k] = g.r_plane.ceilingclip[start as usize + k];
            }
        }
        g.r_bsp.drawsegs[g.r_bsp.ds_p].sprtopclip = g.r_plane.lastopening - start as isize;
        g.r_plane.lastopening += (g.r_segs.rw_stopx - start) as isize;
    }
    if (g.r_bsp.drawsegs[g.r_bsp.ds_p].silhouette & SIL_BOTTOM != 0 || g.r_segs.maskedtexture != 0)
        && g.r_bsp.drawsegs[g.r_bsp.ds_p].sprbottomclip == CLIP_NULL
    {
        {
            let n = (g.r_segs.rw_stopx - start) as usize;
            let dst = g.r_plane.lastopening as usize;
            for k in 0..n {
                g.r_plane.clipmem[dst + k] = g.r_plane.floorclip[start as usize + k];
            }
        }
        g.r_bsp.drawsegs[g.r_bsp.ds_p].sprbottomclip = g.r_plane.lastopening - start as isize;
        g.r_plane.lastopening += (g.r_segs.rw_stopx - start) as isize;
    }
    if g.r_segs.maskedtexture != 0 && g.r_bsp.drawsegs[g.r_bsp.ds_p].silhouette & SIL_TOP == 0 {
        g.r_bsp.drawsegs[g.r_bsp.ds_p].silhouette |= SIL_TOP;
        g.r_bsp.drawsegs[g.r_bsp.ds_p].tsilheight = INT_MIN as fixed_t;
    }
    if g.r_segs.maskedtexture != 0 && g.r_bsp.drawsegs[g.r_bsp.ds_p].silhouette & SIL_BOTTOM == 0 {
        g.r_bsp.drawsegs[g.r_bsp.ds_p].silhouette |= SIL_BOTTOM;
        g.r_bsp.drawsegs[g.r_bsp.ds_p].bsilheight = INT_MAX as fixed_t;
    }
    g.r_bsp.ds_p += 1;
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
    pub walllights: [usize; 48],
    pub maskedtexturecol: isize,
    pub toptexture: ::core::ffi::c_int,
}
impl RSegsState {
    pub const fn new() -> Self {
        Self {
            toptexture: 0,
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
            walllights: [0; 48],
            maskedtexturecol: CLIP_NULL,
        }
    }
}
