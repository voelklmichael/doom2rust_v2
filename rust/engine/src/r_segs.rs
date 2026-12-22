//! Wall segment rendering (C: r_segs.c).
use crate::game::GameState;
use crate::i_system::I_Error;
use crate::r_data::R_GetColumn;
use crate::r_draw::CM_NULL;
use crate::r_main::{R_PointToDist, R_ScaleFromGlobalAngle};
use crate::r_plane::{R_CheckPlane, CLIP_NEGONE, CLIP_NULL, CLIP_SCREENH};
use crate::r_things::R_DrawMaskedColumn;
use crate::types::SegRef;
use crate::types::{
    byte, Angle, Fixed, ANG180, ANG90, FRACBITS, HEIGHTBITS, HEIGHTUNIT, INT_MAX, INT_MIN,
    LIGHTLEVELS, LIGHTSCALESHIFT, LIGHTSEGSHIFT, MAXDRAWSEGS, MAXLIGHTSCALE, ML_DONTPEGBOTTOM,
    ML_DONTPEGTOP, ML_MAPPED, SHRT_MAX, SIL_BOTH, SIL_BOTTOM, SIL_TOP,
};
/// Wall light table for a segment in a sector of this light level.
fn wall_lights(g: &GameState, curline: SegRef, lightlevel: i16) -> [usize; 48] {
    let mut lightnum = (lightlevel as i32 >> LIGHTSEGSHIFT) + g.renderer.main.extralight;
    let seg = curline.get(&g.p_setup);
    let (v1, v2) = (seg.v1.get(&g.p_setup), seg.v2.get(&g.p_setup));
    // fake contrast: horizontal walls darker, vertical ones brighter
    if v1.y == v2.y {
        lightnum -= 1;
    } else if v1.x == v2.x {
        lightnum += 1;
    }
    g.renderer.main.scalelight[lightnum.clamp(0, LIGHTLEVELS - 1) as usize]
}

/// Draws the see-through middle texture of drawseg `ds` between columns `x1` and `x2`.
pub fn R_RenderMaskedSegRange(g: &mut GameState, ds: usize, x1: i32, x2: i32) {
    let drawseg = g.renderer.bsp.drawsegs[ds];
    g.renderer.bsp.curline = drawseg.curline;
    let seg = drawseg.curline.get(&g.p_setup);
    g.renderer.bsp.frontsector = seg.frontsector;
    g.renderer.bsp.backsector = seg.backsector;
    let side = *seg.sidedef.get(&g.p_setup);
    let linedef = seg.linedef;
    let front = g.renderer.bsp.frontsector.get(&g.p_setup);
    let back = g.renderer.bsp.backsector.get(&g.p_setup);
    let (front_floor, front_ceiling) = (front.floorheight, front.ceilingheight);
    let (back_floor, back_ceiling) = (back.floorheight, back.ceilingheight);
    let lightlevel = front.lightlevel;

    let texnum = g.assets.texturetranslation[side.midtexture as usize];
    let lights = wall_lights(g, drawseg.curline, lightlevel);
    let masked_col = drawseg.maskedtexturecol;
    g.renderer.things.spryscale = drawseg.scale1 + (x1 - drawseg.x1) * drawseg.scalestep;
    g.renderer.things.mfloorclip = drawseg.sprbottomclip;
    g.renderer.things.mceilingclip = drawseg.sprtopclip;

    let pegged_bottom = linedef.get(&g.p_setup).flags as i32 & ML_DONTPEGBOTTOM != 0;
    g.renderer.draw.dc_texturemid = if pegged_bottom {
        front_floor.max(back_floor) + g.assets.textureheight[texnum as usize]
            - g.renderer.main.viewz
    } else {
        front_ceiling.min(back_ceiling) - g.renderer.main.viewz
    };
    g.renderer.draw.dc_texturemid += side.rowoffset;
    if g.renderer.main.fixedcolormap != CM_NULL {
        g.renderer.draw.dc_colormap = g.renderer.main.fixedcolormap;
    }
    for x in x1..=x2 {
        g.renderer.draw.dc_x = x;
        let clip = (masked_col + x as isize) as usize;
        if g.renderer.plane.clipmem[clip] as i32 != SHRT_MAX {
            if g.renderer.main.fixedcolormap == CM_NULL {
                let index = (g.renderer.things.spryscale >> LIGHTSCALESHIFT) as u32;
                g.renderer.draw.dc_colormap = lights[index.min(MAXLIGHTSCALE as u32 - 1) as usize];
            }
            g.renderer.things.sprtopscreen = g.renderer.main.centeryfrac
                - (g.renderer.draw.dc_texturemid * g.renderer.things.spryscale);
            g.renderer.draw.dc_iscale =
                Fixed((0xffffffff_u32.wrapping_div(g.renderer.things.spryscale.0 as u32)) as i32);
            let column = g.renderer.plane.clipmem[clip] as i32;
            let (csrc, cofs) = R_GetColumn(g, texnum, column);
            // the column header sits 3 bytes before the data (vanilla: pointer arithmetic)
            R_DrawMaskedColumn(g, csrc, cofs.wrapping_sub(3));
            g.renderer.plane.clipmem[clip] = SHRT_MAX as i16;
        }
        // the scale steps even over columns already drawn
        g.renderer.things.spryscale += drawseg.scalestep;
    }
}

/// The wall range being drawn: which parts it has and how they step from column to column.
/// Texture numbers are 0 for absent parts.
#[derive(Clone, Copy)]
struct Wall {
    x: i32,
    stop_x: i32,
    mark_floor: bool,
    mark_ceiling: bool,
    textured: bool,
    mid_texture: i32,
    top_texture: i32,
    bottom_texture: i32,
    /// Where in `clipmem` the texture columns of a see-through middle texture are kept, minus `x`.
    masked_col: Option<isize>,
    center_angle: Angle,
    offset: Fixed,
    distance: Fixed,
    scale: Fixed,
    scale_step: Fixed,
    mid_texturemid: Fixed,
    top_texturemid: Fixed,
    bottom_texturemid: Fixed,
    pix_high: Fixed,
    pix_high_step: Fixed,
    pix_low: Fixed,
    pix_low_step: Fixed,
    top_frac: Fixed,
    top_step: Fixed,
    bottom_frac: Fixed,
    bottom_step: Fixed,
    lights: [usize; 48],
}

fn draw_column(g: &mut GameState, texture: i32, column: i32, yl: i32, yh: i32, texturemid: Fixed) {
    g.renderer.draw.dc_yl = yl;
    g.renderer.draw.dc_yh = yh;
    g.renderer.draw.dc_texturemid = texturemid;
    (g.renderer.draw.dc_source, g.renderer.draw.dc_source_ofs) = R_GetColumn(g, texture, column);
    g.renderer.main.colfunc.expect("non-null function pointer")(g);
}

fn set_plane_column(g: &mut GameState, plane: usize, x: i32, top: i32, bottom: i32) {
    if top <= bottom {
        let visplane = &mut g.renderer.plane.visplanes[plane];
        visplane.top[(x + 1) as usize] = top as byte;
        visplane.bottom[(x + 1) as usize] = bottom as byte;
    }
}

fn render_seg_loop(g: &mut GameState, wall: &mut Wall) {
    while wall.x < wall.stop_x {
        let x = wall.x as usize;
        let ceiling = g.renderer.plane.ceilingclip[x] as i32;
        let floor = g.renderer.plane.floorclip[x] as i32;
        let yl = ((wall.top_frac + Fixed(HEIGHTUNIT) - Fixed(1)) >> HEIGHTBITS).max(ceiling + 1);
        if wall.mark_ceiling {
            let plane = g.renderer.plane.ceilingplane;
            set_plane_column(g, plane, wall.x, ceiling + 1, (yl - 1).min(floor - 1));
        }
        let yh = (wall.bottom_frac >> HEIGHTBITS).min(floor - 1);
        if wall.mark_floor {
            let plane = g.renderer.plane.floorplane;
            set_plane_column(g, plane, wall.x, (yh + 1).max(ceiling + 1), floor - 1);
        }

        let mut column = 0;
        if wall.textured {
            let angle = wall
                .center_angle
                .wrapping_add(g.renderer.main.xtoviewangle[x])
                .fine();
            // Vanilla indexes finetangent[4096] with angle 0..8191; the upper half reads past the table,
            // into the table that follows it in the C binary (finesine). Reproduce that (docs/DEVIATIONS.md).
            let tan = if angle < crate::tables::FINETANGENT.len() {
                crate::tables::FINETANGENT[angle]
            } else {
                crate::tables::FINESINE[angle - crate::tables::FINETANGENT.len()]
            };
            column = (wall.offset - (Fixed(tan.0) * wall.distance)) >> FRACBITS;
            let index = (wall.scale >> LIGHTSCALESHIFT) as u32;
            g.renderer.draw.dc_colormap = wall.lights[index.min(MAXLIGHTSCALE as u32 - 1) as usize];
            g.renderer.draw.dc_x = wall.x;
            g.renderer.draw.dc_iscale =
                Fixed((0xffffffff_u32.wrapping_div(wall.scale.0 as u32)) as i32);
        }

        if wall.mid_texture != 0 {
            draw_column(g, wall.mid_texture, column, yl, yh, wall.mid_texturemid);
            g.renderer.plane.ceilingclip[x] = g.renderer.draw.viewheight as i16;
            g.renderer.plane.floorclip[x] = -1;
        } else {
            if wall.top_texture != 0 {
                let mid =
                    (wall.pix_high >> HEIGHTBITS).min(g.renderer.plane.floorclip[x] as i32 - 1);
                wall.pix_high += wall.pix_high_step;
                if mid >= yl {
                    draw_column(g, wall.top_texture, column, yl, mid, wall.top_texturemid);
                    g.renderer.plane.ceilingclip[x] = mid as i16;
                } else {
                    g.renderer.plane.ceilingclip[x] = (yl - 1) as i16;
                }
            } else if wall.mark_ceiling {
                g.renderer.plane.ceilingclip[x] = (yl - 1) as i16;
            }
            if wall.bottom_texture != 0 {
                let mid = ((wall.pix_low + Fixed(HEIGHTUNIT) - Fixed(1)) >> HEIGHTBITS)
                    .max(g.renderer.plane.ceilingclip[x] as i32 + 1);
                wall.pix_low += wall.pix_low_step;
                if mid <= yh {
                    draw_column(
                        g,
                        wall.bottom_texture,
                        column,
                        mid,
                        yh,
                        wall.bottom_texturemid,
                    );
                    g.renderer.plane.floorclip[x] = mid as i16;
                } else {
                    g.renderer.plane.floorclip[x] = (yh + 1) as i16;
                }
            } else if wall.mark_floor {
                g.renderer.plane.floorclip[x] = (yh + 1) as i16;
            }
            if let Some(masked_col) = wall.masked_col {
                g.renderer.plane.clipmem[(masked_col + wall.x as isize) as usize] = column as i16;
            }
        }
        wall.scale += wall.scale_step;
        wall.top_frac += wall.top_step;
        wall.bottom_frac += wall.bottom_step;
        wall.x += 1;
    }
}

/// Saves a column clip array for sprite drawing and returns its `clipmem` offset minus `start`.
fn save_clip(g: &mut GameState, floor: bool, start: i32, stop_x: i32) -> isize {
    let dst = g.renderer.plane.lastopening;
    let clip = if floor {
        &g.renderer.plane.floorclip
    } else {
        &g.renderer.plane.ceilingclip
    };
    let n = (stop_x - start) as usize;
    g.renderer.plane.clipmem[dst as usize..][..n].copy_from_slice(&clip[start as usize..][..n]);
    g.renderer.plane.lastopening += n as isize;
    dst - start as isize
}

/// Draws columns `start..=stop` of the current seg (`curline`), seen at `angle1` for its first
/// vertex, and records them as a drawseg.
pub fn R_StoreWallRange(g: &mut GameState, angle1: Angle, start: i32, stop: i32) {
    if g.renderer.bsp.ds_p == MAXDRAWSEGS as usize {
        return;
    }
    if start >= g.renderer.draw.viewwidth || start > stop {
        I_Error(
            g,
            &::alloc::format!("Bad R_RenderWallRange: {} to {}", start, stop),
        );
    }
    let ds = g.renderer.bsp.ds_p;
    let curline = g.renderer.bsp.curline;
    let seg = curline.get(&g.p_setup);
    let (v1x, v1y) = (seg.v1.get(&g.p_setup).x, seg.v1.get(&g.p_setup).y);
    let (seg_angle, seg_offset) = (seg.angle, seg.offset);
    g.renderer.bsp.sidedef = seg.sidedef;
    g.renderer.bsp.linedef = seg.linedef;
    let side = *g.renderer.bsp.sidedef.get(&g.p_setup);
    let line = g.renderer.bsp.linedef.get_mut(&mut g.p_setup);
    line.flags = (line.flags as i32 | ML_MAPPED) as i16;
    let flags = line.flags as i32;

    let normalangle = seg_angle.wrapping_add(ANG90);
    let offsetangle =
        Angle(normalangle.wrapping_sub(angle1).signed().wrapping_abs() as u32).min(ANG90);
    let hyp = R_PointToDist(&g.renderer.main, v1x, v1y);
    let distance = hyp * ANG90.wrapping_sub(offsetangle).sin();

    let start_angle = g
        .renderer
        .main
        .viewangle
        .wrapping_add(g.renderer.main.xtoviewangle[start as usize]);
    let scale = R_ScaleFromGlobalAngle(g, start_angle, normalangle, distance);
    g.renderer.bsp.drawsegs[ds].x1 = start;
    g.renderer.bsp.drawsegs[ds].x2 = stop;
    g.renderer.bsp.drawsegs[ds].curline = curline;
    g.renderer.bsp.drawsegs[ds].scale1 = scale;
    let mut scale_step = Fixed(0);
    if stop > start {
        let stop_angle = g
            .renderer
            .main
            .viewangle
            .wrapping_add(g.renderer.main.xtoviewangle[stop as usize]);
        let scale2 = R_ScaleFromGlobalAngle(g, stop_angle, normalangle, distance);
        scale_step = (scale2 - scale) / (stop - start);
        g.renderer.bsp.drawsegs[ds].scale2 = scale2;
        g.renderer.bsp.drawsegs[ds].scalestep = scale_step;
    } else {
        g.renderer.bsp.drawsegs[ds].scale2 = scale;
    }

    let mut wall = Wall {
        x: start,
        stop_x: stop + 1,
        mark_floor: false,
        mark_ceiling: false,
        textured: false,
        mid_texture: 0,
        top_texture: 0,
        bottom_texture: 0,
        masked_col: None,
        center_angle: Angle(0),
        offset: Fixed(0),
        distance,
        scale,
        scale_step,
        mid_texturemid: Fixed(0),
        top_texturemid: Fixed(0),
        bottom_texturemid: Fixed(0),
        pix_high: Fixed(0),
        pix_high_step: Fixed(0),
        pix_low: Fixed(0),
        pix_low_step: Fixed(0),
        top_frac: Fixed(0),
        top_step: Fixed(0),
        bottom_frac: Fixed(0),
        bottom_step: Fixed(0),
        lights: g.renderer.main.scalelightfixed,
    };

    let viewz = g.renderer.main.viewz;
    let front = g.renderer.bsp.frontsector.get(&g.p_setup);
    let (front_floor, front_ceiling) = (front.floorheight, front.ceilingheight);
    let (front_floorpic, front_ceilingpic) = (front.floorpic as i32, front.ceilingpic as i32);
    let front_light = front.lightlevel;
    let mut world_top = front_ceiling - viewz;
    let mut world_bottom = front_floor - viewz;
    // Heights of the sector behind, if there is one.
    let mut world_back: Option<(Fixed, Fixed)> = None;
    g.renderer.bsp.drawsegs[ds].maskedtexturecol = CLIP_NULL;

    if g.renderer.bsp.backsector.is_none() {
        wall.mid_texture = g.assets.texturetranslation[side.midtexture as usize];
        wall.mark_floor = true;
        wall.mark_ceiling = true;
        wall.mid_texturemid = if flags & ML_DONTPEGBOTTOM != 0 {
            front_floor + g.assets.textureheight[side.midtexture as usize] - viewz
        } else {
            world_top
        };
        wall.mid_texturemid += side.rowoffset;
        let drawseg = &mut g.renderer.bsp.drawsegs[ds];
        drawseg.silhouette = SIL_BOTH;
        drawseg.sprtopclip = CLIP_SCREENH;
        drawseg.sprbottomclip = CLIP_NEGONE;
        drawseg.bsilheight = Fixed(INT_MAX);
        drawseg.tsilheight = Fixed(INT_MIN);
    } else {
        let back = g.renderer.bsp.backsector.get(&g.p_setup);
        let (back_floor, back_ceiling) = (back.floorheight, back.ceilingheight);
        let (back_floorpic, back_ceilingpic) = (back.floorpic as i32, back.ceilingpic as i32);
        let back_light = back.lightlevel;

        let drawseg = &mut g.renderer.bsp.drawsegs[ds];
        drawseg.sprbottomclip = CLIP_NULL;
        drawseg.sprtopclip = CLIP_NULL;
        drawseg.silhouette = 0;
        if front_floor > back_floor {
            drawseg.silhouette = SIL_BOTTOM;
            drawseg.bsilheight = front_floor;
        } else if back_floor > viewz {
            drawseg.silhouette = SIL_BOTTOM;
            drawseg.bsilheight = Fixed(INT_MAX);
        }
        if front_ceiling < back_ceiling {
            drawseg.silhouette |= SIL_TOP;
            drawseg.tsilheight = front_ceiling;
        } else if back_ceiling < viewz {
            drawseg.silhouette |= SIL_TOP;
            drawseg.tsilheight = Fixed(INT_MIN);
        }
        if back_ceiling <= front_floor {
            drawseg.sprbottomclip = CLIP_NEGONE;
            drawseg.bsilheight = Fixed(INT_MAX);
            drawseg.silhouette |= SIL_BOTTOM;
        }
        if back_floor >= front_ceiling {
            drawseg.sprtopclip = CLIP_SCREENH;
            drawseg.tsilheight = Fixed(INT_MIN);
            drawseg.silhouette |= SIL_TOP;
        }

        let world_high = back_ceiling - viewz;
        let world_low = back_floor - viewz;
        world_back = Some((world_high, world_low));
        // no upper wall between two skies
        if front_ceilingpic == g.renderer.sky.skyflatnum
            && back_ceilingpic == g.renderer.sky.skyflatnum
        {
            world_top = world_high;
        }
        wall.mark_floor = world_low != world_bottom
            || back_floorpic != front_floorpic
            || back_light != front_light;
        wall.mark_ceiling = world_high != world_top
            || back_ceilingpic != front_ceilingpic
            || back_light != front_light;
        if back_ceiling <= front_floor || back_floor >= front_ceiling {
            // closed door
            wall.mark_floor = true;
            wall.mark_ceiling = true;
        }
        if world_high < world_top {
            wall.top_texture = g.assets.texturetranslation[side.toptexture as usize];
            wall.top_texturemid = if flags & ML_DONTPEGTOP != 0 {
                world_top
            } else {
                back_ceiling + g.assets.textureheight[side.toptexture as usize] - viewz
            };
        }
        if world_low > world_bottom {
            wall.bottom_texture = g.assets.texturetranslation[side.bottomtexture as usize];
            wall.bottom_texturemid = if flags & ML_DONTPEGBOTTOM != 0 {
                world_top
            } else {
                world_low
            };
        }
        wall.top_texturemid += side.rowoffset;
        wall.bottom_texturemid += side.rowoffset;
        if side.midtexture != 0 {
            let masked_col = g.renderer.plane.lastopening - start as isize;
            wall.masked_col = Some(masked_col);
            g.renderer.bsp.drawsegs[ds].maskedtexturecol = masked_col;
            g.renderer.plane.lastopening += (wall.stop_x - start) as isize;
        }
    }

    wall.textured = (wall.mid_texture | wall.top_texture | wall.bottom_texture) != 0
        || wall.masked_col.is_some();
    if wall.textured {
        let mut offsetangle = normalangle.wrapping_sub(angle1);
        if offsetangle > ANG180 {
            offsetangle = offsetangle.wrapping_neg();
        }
        wall.offset = hyp * offsetangle.min(ANG90).sin();
        if normalangle.wrapping_sub(angle1) < ANG180 {
            wall.offset = -wall.offset;
        }
        wall.offset += side.textureoffset + seg_offset;
        wall.center_angle = ANG90
            .wrapping_add(g.renderer.main.viewangle)
            .wrapping_sub(normalangle);
        if g.renderer.main.fixedcolormap == CM_NULL {
            wall.lights = wall_lights(g, curline, front_light);
        }
    }

    // Planes on the wrong side of the view height are invisible.
    if front_floor >= viewz {
        wall.mark_floor = false;
    }
    if front_ceiling <= viewz && front_ceilingpic != g.renderer.sky.skyflatnum {
        wall.mark_ceiling = false;
    }

    let center = g.renderer.main.centeryfrac.sar(4);
    world_top >>= 4;
    world_bottom >>= 4;
    wall.top_step = -(scale_step * Fixed(world_top.0));
    wall.top_frac = center - (Fixed(world_top.0) * scale);
    wall.bottom_step = -(scale_step * Fixed(world_bottom.0));
    wall.bottom_frac = center - (Fixed(world_bottom.0) * scale);
    if let Some((mut world_high, mut world_low)) = world_back {
        world_high >>= 4;
        world_low >>= 4;
        if world_high < world_top {
            wall.pix_high = center - (Fixed(world_high.0) * scale);
            wall.pix_high_step = -(scale_step * Fixed(world_high.0));
        }
        if world_low > world_bottom {
            wall.pix_low = center - (Fixed(world_low.0) * scale);
            wall.pix_low_step = -(scale_step * Fixed(world_low.0));
        }
    }

    if wall.mark_ceiling {
        g.renderer.plane.ceilingplane = R_CheckPlane(g, g.renderer.plane.ceilingplane, start, stop);
    }
    if wall.mark_floor {
        g.renderer.plane.floorplane = R_CheckPlane(g, g.renderer.plane.floorplane, start, stop);
    }
    render_seg_loop(g, &mut wall);

    let masked = wall.masked_col.is_some();
    let stop_x = wall.stop_x;
    if (g.renderer.bsp.drawsegs[ds].silhouette & SIL_TOP != 0 || masked)
        && g.renderer.bsp.drawsegs[ds].sprtopclip == CLIP_NULL
    {
        g.renderer.bsp.drawsegs[ds].sprtopclip = save_clip(g, false, start, stop_x);
    }
    if (g.renderer.bsp.drawsegs[ds].silhouette & SIL_BOTTOM != 0 || masked)
        && g.renderer.bsp.drawsegs[ds].sprbottomclip == CLIP_NULL
    {
        g.renderer.bsp.drawsegs[ds].sprbottomclip = save_clip(g, true, start, stop_x);
    }
    let drawseg = &mut g.renderer.bsp.drawsegs[ds];
    if masked && drawseg.silhouette & SIL_TOP == 0 {
        drawseg.silhouette |= SIL_TOP;
        drawseg.tsilheight = Fixed(INT_MIN);
    }
    if masked && drawseg.silhouette & SIL_BOTTOM == 0 {
        drawseg.silhouette |= SIL_BOTTOM;
        drawseg.bsilheight = Fixed(INT_MAX);
    }
    g.renderer.bsp.ds_p += 1;
}
