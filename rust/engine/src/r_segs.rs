//! Wall segment rendering (C: r_segs.c).
use crate::p_setup::Side;
use crate::r_draw::{Column, ColumnStyle, Light};
use crate::r_plane::{CLIP_NEGONE, CLIP_NULL, CLIP_SCREENH, check_plane};
use crate::r_things::draw_masked_column;
use crate::renderer::{Renderer, Scene};
use crate::types::LineFlags;
use crate::types::SegRef;
use crate::types::{
    ANG90, ANG180, Angle, Byte, FRACBITS, FRACUNIT, Fixed, INT_MAX, INT_MIN, MAXDRAWSEGS,
    SIL_BOTTOM, SIL_TOP, SectorRef,
};
/// The light level of a wall in a sector as bright as this.
fn wall_light_level(s: &Scene, curline: SegRef, lightlevel: i32) -> i32 {
    let seg = &s.level[curline];
    let (v1, v2) = (&s.level[seg.v1], &s.level[seg.v2]);
    // fake contrast: horizontal walls darker, vertical ones brighter
    let contrast = if v1.y == v2.y {
        -1
    } else if v1.x == v2.x {
        1
    } else {
        0
    };
    s.view.pov.light_level(lightlevel, contrast)
}

/// How large a wall is drawn that is seen at `angle`; `normal` is at a right angle to the wall, and
/// `distance` that of the line it is part of.
fn wall_scale(view: &Renderer, angle: Angle, normal: Angle, distance: Fixed) -> Fixed {
    let size = (view.window.center_x * (ANG90 + angle - normal).sin()) << view.window.detail_shift;
    let depth = distance * (ANG90 + angle - view.pov.angle).sin();
    let largest = 64 * FRACUNIT;
    if depth.0 > size >> FRACBITS {
        (size / depth).clamp(Fixed(256), largest)
    } else {
        largest
    }
}

/// Draws the see-through middle texture of drawseg `ds` between columns `x1` and `x2`.
pub fn render_masked_seg_range(s: &mut Scene, ds: usize, x1: i32, x2: i32) {
    let drawseg = s.view.bsp.drawsegs[ds];
    s.view.bsp.curline = drawseg.curline;
    let seg = &s.level[drawseg.curline];
    s.view.bsp.frontsector = seg.frontsector;
    s.view.bsp.backsector = seg.backsector;
    let side = s.level[seg.sidedef];
    let linedef = seg.linedef;
    let front = &s.level[s.view.bsp.frontsector];
    let back = s
        .view
        .bsp
        .backsector
        .expect("a see-through wall has a sector behind it");
    let back = &s.level[back];
    let (front_floor, front_ceiling) = (front.floorheight, front.ceilingheight);
    let (back_floor, back_ceiling) = (back.floorheight, back.ceilingheight);
    let lightlevel = front.lightlevel;

    let texnum = s.assets.texturetranslation[side.midtexture];
    let light_level = wall_light_level(s, drawseg.curline, lightlevel);
    let masked_col = drawseg.maskedtexturecol;
    let mut scale = drawseg.scale1 + (x1 - drawseg.x1) * drawseg.scalestep;

    let pegged_bottom = s.level[linedef].flags.intersects(LineFlags::DONTPEGBOTTOM);
    let texture_mid = if pegged_bottom {
        front_floor.max(back_floor) + s.assets.textures[texnum].height - s.view.pov.z
    } else {
        front_ceiling.min(back_ceiling) - s.view.pov.z
    };
    for x in x1..=x2 {
        let clip = |array: isize| (array + x as isize) as usize;
        let column = s.view.plane.clipmem[clip(masked_col)] as i32;
        if column != SHRT_MAX {
            let light = s.view.light(light_level, scale);
            let (source, start) = s.assets.texture_column(s.lumps, texnum, column);
            let column = Column {
                x,
                top: s.view.plane.clipmem[clip(drawseg.sprtopclip)] as i32 + 1,
                bottom: s.view.plane.clipmem[clip(drawseg.sprbottomclip)] as i32 - 1,
                source,
                // the header of the post is in front of the pixels
                start: start.wrapping_sub(3),
                texture_mid: texture_mid + side.rowoffset,
                step: Fixed((0xffffffff_u32.wrapping_div(scale.0 as u32)) as i32),
                style: ColumnStyle::Lit(light),
            };
            draw_masked_column(s, column, scale);
            s.view.plane.clipmem[clip(masked_col)] = SHRT_MAX as i16;
        }
        // the scale steps even over columns already drawn
        scale += drawseg.scalestep;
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
    mid_texture: usize,
    top_texture: usize,
    bottom_texture: usize,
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
    light_level: i32,
}

/// What the columns of all textures of a wall have in common at one `x`.
#[derive(Clone, Copy)]
struct Stripe {
    x: i32,
    texture_column: i32,
    step: Fixed,
    light: Light,
}

fn draw_wall_column(
    s: &mut Scene,
    stripe: Stripe,
    texture: usize,
    texture_mid: Fixed,
    top: i32,
    bottom: i32,
) {
    let (source, start) = s
        .assets
        .texture_column(s.lumps, texture, stripe.texture_column);
    s.draw_column(Column {
        x: stripe.x,
        top,
        bottom,
        source,
        start,
        texture_mid,
        step: stripe.step,
        style: ColumnStyle::Lit(stripe.light),
    });
}

fn set_plane_column(s: &mut Scene, plane: usize, x: i32, top: i32, bottom: i32) {
    if top <= bottom {
        let visplane = &mut s.view.plane.visplanes[plane];
        visplane.top[(x + 1) as usize] = top as Byte;
        visplane.bottom[(x + 1) as usize] = bottom as Byte;
    }
}

fn render_seg_loop(s: &mut Scene, wall: &mut Wall) {
    while wall.x < wall.stop_x {
        let x = wall.x as usize;
        let ceiling = s.view.plane.ceilingclip[x] as i32;
        let floor = s.view.plane.floorclip[x] as i32;
        let yl = ((wall.top_frac + Fixed(HEIGHTUNIT) - Fixed(1)) >> HEIGHTBITS).max(ceiling + 1);
        if wall.mark_ceiling {
            let plane = s.view.plane.ceilingplane;
            set_plane_column(s, plane, wall.x, ceiling + 1, (yl - 1).min(floor - 1));
        }
        let yh = (wall.bottom_frac >> HEIGHTBITS).min(floor - 1);
        if wall.mark_floor {
            let plane = s.view.plane.floorplane;
            set_plane_column(s, plane, wall.x, (yh + 1).max(ceiling + 1), floor - 1);
        }

        let mut stripe = Stripe {
            x: wall.x,
            texture_column: 0,
            step: Fixed(0),
            light: Light::FULL,
        };
        if wall.textured {
            let angle = wall
                .center_angle
                .wrapping_add(s.view.window.x_to_angle[x])
                .fine();
            // Vanilla indexes finetangent[4096] with angle 0..8191; the upper half reads past the table,
            // into the table that follows it in the C binary (finesine). Reproduce that (docs/DEVIATIONS.md).
            let tan = if angle < crate::tables::FINETANGENT.len() {
                crate::tables::FINETANGENT[angle]
            } else {
                crate::tables::FINESINE[angle - crate::tables::FINETANGENT.len()]
            };
            stripe.texture_column = (wall.offset - (Fixed(tan.0) * wall.distance)) >> FRACBITS;
            stripe.light = s.view.light(wall.light_level, wall.scale);
            stripe.step = Fixed((0xffffffff_u32.wrapping_div(wall.scale.0 as u32)) as i32);
        }

        if wall.mid_texture != 0 {
            draw_wall_column(s, stripe, wall.mid_texture, wall.mid_texturemid, yl, yh);
            s.view.plane.ceilingclip[x] = s.view.window.height as i16;
            s.view.plane.floorclip[x] = -1;
        } else {
            if wall.top_texture != 0 {
                let mid = (wall.pix_high >> HEIGHTBITS).min(s.view.plane.floorclip[x] as i32 - 1);
                wall.pix_high += wall.pix_high_step;
                if mid >= yl {
                    draw_wall_column(s, stripe, wall.top_texture, wall.top_texturemid, yl, mid);
                    s.view.plane.ceilingclip[x] = mid as i16;
                } else {
                    s.view.plane.ceilingclip[x] = (yl - 1) as i16;
                }
            } else if wall.mark_ceiling {
                s.view.plane.ceilingclip[x] = (yl - 1) as i16;
            }
            if wall.bottom_texture != 0 {
                let mid = ((wall.pix_low + Fixed(HEIGHTUNIT) - Fixed(1)) >> HEIGHTBITS)
                    .max(s.view.plane.ceilingclip[x] as i32 + 1);
                wall.pix_low += wall.pix_low_step;
                if mid <= yh {
                    draw_wall_column(
                        s,
                        stripe,
                        wall.bottom_texture,
                        wall.bottom_texturemid,
                        mid,
                        yh,
                    );
                    s.view.plane.floorclip[x] = mid as i16;
                } else {
                    s.view.plane.floorclip[x] = (yh + 1) as i16;
                }
            } else if wall.mark_floor {
                s.view.plane.floorclip[x] = (yh + 1) as i16;
            }
            if let Some(masked_col) = wall.masked_col {
                s.view.plane.clipmem[(masked_col + wall.x as isize) as usize] =
                    stripe.texture_column as i16;
            }
        }
        wall.scale += wall.scale_step;
        wall.top_frac += wall.top_step;
        wall.bottom_frac += wall.bottom_step;
        wall.x += 1;
    }
}

/// Saves a column clip array for sprite drawing and returns its `clipmem` offset minus `start`.
fn save_clip(s: &mut Scene, floor: bool, start: i32, stop_x: i32) -> isize {
    let dst = s.view.plane.lastopening;
    let clip = if floor {
        &s.view.plane.floorclip
    } else {
        &s.view.plane.ceilingclip
    };
    let n = (stop_x - start) as usize;
    s.view.plane.clipmem[dst as usize..][..n].copy_from_slice(&clip[start as usize..][..n]);
    s.view.plane.lastopening += n as isize;
    dst - start as isize
}

/// Draws columns `start..=stop` of the current seg (`curline`), seen at `angle1` for its first
/// vertex, and records them as a drawseg.
/// A wall with a single side: it closes off everything behind it.
fn one_sided_wall(s: &mut Scene, wall: &mut Wall, ds: usize, side: &Side, flags: LineFlags) {
    let viewz = s.view.pov.z;
    let front = &s.level[s.view.bsp.frontsector];
    let (front_floor, world_top) = (front.floorheight, front.ceilingheight - viewz);
    wall.mid_texture = s.assets.texturetranslation[side.midtexture];
    wall.mark_floor = true;
    wall.mark_ceiling = true;
    wall.mid_texturemid = if flags.intersects(LineFlags::DONTPEGBOTTOM) {
        front_floor + s.assets.textures[side.midtexture].height - viewz
    } else {
        world_top
    };
    wall.mid_texturemid += side.rowoffset;
    let drawseg = &mut s.view.bsp.drawsegs[ds];
    drawseg.silhouette = SIL_BOTH;
    drawseg.sprtopclip = CLIP_SCREENH;
    drawseg.sprbottomclip = CLIP_NEGONE;
    drawseg.bsilheight = Fixed(INT_MAX);
    drawseg.tsilheight = Fixed(INT_MIN);
}

/// A wall with a sector behind it: upper and lower textures around an opening, which may
/// hold a see-through middle texture. Returns the heights of the ceiling in front and of
/// the ceiling and floor behind, relative to the eye.
fn two_sided_wall(
    s: &mut Scene,
    wall: &mut Wall,
    ds: usize,
    side: &Side,
    back: SectorRef,
    flags: LineFlags,
) -> (Fixed, Fixed, Fixed) {
    let viewz = s.view.pov.z;
    let start = wall.x;
    let front = &s.level[s.view.bsp.frontsector];
    let (front_floor, front_ceiling) = (front.floorheight, front.ceilingheight);
    let (front_floorpic, front_ceilingpic) = (front.floorpic, front.ceilingpic);
    let front_light = front.lightlevel;
    let mut world_top = front_ceiling - viewz;
    let world_bottom = front_floor - viewz;
    let back = &s.level[back];
    let (back_floor, back_ceiling) = (back.floorheight, back.ceilingheight);
    let (back_floorpic, back_ceilingpic) = (back.floorpic, back.ceilingpic);
    let back_light = back.lightlevel;

    let drawseg = &mut s.view.bsp.drawsegs[ds];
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
    // no upper wall between two skies
    if front_ceilingpic == s.assets.sky_flat && back_ceilingpic == s.assets.sky_flat {
        world_top = world_high;
    }
    wall.mark_floor =
        world_low != world_bottom || back_floorpic != front_floorpic || back_light != front_light;
    wall.mark_ceiling =
        world_high != world_top || back_ceilingpic != front_ceilingpic || back_light != front_light;
    if back_ceiling <= front_floor || back_floor >= front_ceiling {
        // closed door
        wall.mark_floor = true;
        wall.mark_ceiling = true;
    }
    if world_high < world_top {
        wall.top_texture = s.assets.texturetranslation[side.toptexture];
        wall.top_texturemid = if flags.intersects(LineFlags::DONTPEGTOP) {
            world_top
        } else {
            back_ceiling + s.assets.textures[side.toptexture].height - viewz
        };
    }
    if world_low > world_bottom {
        wall.bottom_texture = s.assets.texturetranslation[side.bottomtexture];
        wall.bottom_texturemid = if flags.intersects(LineFlags::DONTPEGBOTTOM) {
            world_top
        } else {
            world_low
        };
    }
    wall.top_texturemid += side.rowoffset;
    wall.bottom_texturemid += side.rowoffset;
    if side.midtexture != 0 {
        let masked_col = s.view.plane.lastopening - start as isize;
        wall.masked_col = Some(masked_col);
        s.view.bsp.drawsegs[ds].maskedtexturecol = masked_col;
        s.view.plane.lastopening += (wall.stop_x - start) as isize;
    }
    (world_top, world_high, world_low)
}

/// The column of the texture to start with and the light levels of a textured wall.
fn align_texture(
    s: &mut Scene,
    wall: &mut Wall,
    angle1: Angle,
    normalangle: Angle,
    hyp: Fixed,
    offset: Fixed,
) {
    let mut offsetangle = normalangle.wrapping_sub(angle1);
    if offsetangle > ANG180 {
        offsetangle = offsetangle.wrapping_neg();
    }
    wall.offset = hyp * offsetangle.min(ANG90).sin();
    if normalangle.wrapping_sub(angle1) < ANG180 {
        wall.offset = -wall.offset;
    }
    wall.offset += offset;
    wall.center_angle = ANG90
        .wrapping_add(s.view.pov.angle)
        .wrapping_sub(normalangle);
    wall.light_level = wall_light_level(
        s,
        s.view.bsp.curline,
        s.level[s.view.bsp.frontsector].lightlevel,
    );
}

/// Where the top and bottom of the wall and of its opening are on screen, per column.
fn project_heights(
    s: &Scene,
    wall: &mut Wall,
    mut world_top: Fixed,
    mut world_bottom: Fixed,
    world_back: Option<(Fixed, Fixed)>,
) {
    let (scale, scale_step) = (wall.scale, wall.scale_step);
    let center = s.view.window.center_y.sar(4);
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
}

/// Keeps what sprites behind this wall have to be clipped against.
fn save_sprite_clips(s: &mut Scene, wall: &Wall, ds: usize, start: i32) {
    let masked = wall.masked_col.is_some();
    let stop_x = wall.stop_x;
    if (s.view.bsp.drawsegs[ds].silhouette & SIL_TOP != 0 || masked)
        && s.view.bsp.drawsegs[ds].sprtopclip == CLIP_NULL
    {
        s.view.bsp.drawsegs[ds].sprtopclip = save_clip(s, false, start, stop_x);
    }
    if (s.view.bsp.drawsegs[ds].silhouette & SIL_BOTTOM != 0 || masked)
        && s.view.bsp.drawsegs[ds].sprbottomclip == CLIP_NULL
    {
        s.view.bsp.drawsegs[ds].sprbottomclip = save_clip(s, true, start, stop_x);
    }
    let drawseg = &mut s.view.bsp.drawsegs[ds];
    if masked && drawseg.silhouette & SIL_TOP == 0 {
        drawseg.silhouette |= SIL_TOP;
        drawseg.tsilheight = Fixed(INT_MIN);
    }
    if masked && drawseg.silhouette & SIL_BOTTOM == 0 {
        drawseg.silhouette |= SIL_BOTTOM;
        drawseg.bsilheight = Fixed(INT_MAX);
    }
}

pub fn store_wall_range(s: &mut Scene, angle1: Angle, start: i32, stop: i32) {
    if s.view.bsp.ds_p == MAXDRAWSEGS {
        return;
    }
    if start >= s.view.window.columns || start > stop {
        panic!("Bad R_RenderWallRange: {} to {}", start, stop);
    }
    let ds = s.view.bsp.ds_p;
    let curline = s.view.bsp.curline;
    let seg = &s.level[curline];
    let (v1x, v1y) = (s.level[seg.v1].x, s.level[seg.v1].y);
    let (seg_angle, seg_offset) = (seg.angle, seg.offset);
    let (side, linedef) = (s.level[seg.sidedef], seg.linedef);
    let line = &mut s.level[linedef];
    line.flags |= LineFlags::MAPPED;
    let flags = line.flags;

    let normalangle = seg_angle.wrapping_add(ANG90);
    let offsetangle =
        Angle(normalangle.wrapping_sub(angle1).signed().wrapping_abs() as u32).min(ANG90);
    let hyp = s.view.pov.distance_to(v1x, v1y);
    let distance = hyp * ANG90.wrapping_sub(offsetangle).sin();

    let start_angle = s
        .view
        .pov
        .angle
        .wrapping_add(s.view.window.x_to_angle[start as usize]);
    let scale = wall_scale(s.view, start_angle, normalangle, distance);
    s.view.bsp.drawsegs[ds].x1 = start;
    s.view.bsp.drawsegs[ds].x2 = stop;
    s.view.bsp.drawsegs[ds].curline = curline;
    s.view.bsp.drawsegs[ds].scale1 = scale;
    let mut scale_step = Fixed(0);
    if stop > start {
        let stop_angle = s
            .view
            .pov
            .angle
            .wrapping_add(s.view.window.x_to_angle[stop as usize]);
        let scale2 = wall_scale(s.view, stop_angle, normalangle, distance);
        scale_step = (scale2 - scale) / (stop - start);
        s.view.bsp.drawsegs[ds].scale2 = scale2;
        s.view.bsp.drawsegs[ds].scalestep = scale_step;
    } else {
        s.view.bsp.drawsegs[ds].scale2 = scale;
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
        light_level: 0,
    };

    let viewz = s.view.pov.z;
    let front = &s.level[s.view.bsp.frontsector];
    let (front_floor, front_ceiling) = (front.floorheight, front.ceilingheight);
    let front_ceilingpic = front.ceilingpic;
    let mut world_top = front_ceiling - viewz;
    let world_bottom = front_floor - viewz;
    // Heights of the sector behind, if there is one.
    let mut world_back: Option<(Fixed, Fixed)> = None;
    s.view.bsp.drawsegs[ds].maskedtexturecol = CLIP_NULL;

    if let Some(back) = s.view.bsp.backsector {
        let (top, high, low) = two_sided_wall(s, &mut wall, ds, &side, back, flags);
        world_top = top;
        world_back = Some((high, low));
    } else {
        one_sided_wall(s, &mut wall, ds, &side, flags);
    }

    wall.textured = (wall.mid_texture | wall.top_texture | wall.bottom_texture) != 0
        || wall.masked_col.is_some();
    if wall.textured {
        let offset = side.textureoffset + seg_offset;
        align_texture(s, &mut wall, angle1, normalangle, hyp, offset);
    }
    // Planes on the wrong side of the view height are invisible.
    if front_floor >= viewz {
        wall.mark_floor = false;
    }
    if front_ceiling <= viewz && front_ceilingpic != s.assets.sky_flat {
        wall.mark_ceiling = false;
    }

    project_heights(s, &mut wall, world_top, world_bottom, world_back);

    if wall.mark_ceiling {
        s.view.plane.ceilingplane = check_plane(s, s.view.plane.ceilingplane, start, stop);
    }
    if wall.mark_floor {
        s.view.plane.floorplane = check_plane(s, s.view.plane.floorplane, start, stop);
    }
    render_seg_loop(s, &mut wall);

    save_sprite_clips(s, &wall, ds, start);
    s.view.bsp.ds_p += 1;
}

pub const SHRT_MAX: i32 = __SHRT_MAX__;
pub const SIL_BOTH: i32 = 3;
pub const HEIGHTBITS: i32 = 12;
pub const HEIGHTUNIT: i32 = 1 << HEIGHTBITS;
pub const __SHRT_MAX__: i32 = 32767;
