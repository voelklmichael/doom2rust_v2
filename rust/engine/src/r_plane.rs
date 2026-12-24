//! Floor/ceiling visplane rendering (C: r_plane.c).
use crate::r_draw::CM_NULL;
use crate::r_draw::r_column;
use crate::r_draw::r_span;
use crate::renderer::Scene;
use crate::types::*;
pub fn map_plane(s: &mut Scene, y: i32, x1: i32, x2: i32) {
    let distance: Fixed;

    if x2 < x1 || x1 < 0 || x2 >= s.view.draw.viewwidth || y > s.view.draw.viewheight {
        panic!("R_MapPlane: {}, {} at {}", x1, x2, y);
    }
    if s.view.plane.planeheight != s.view.plane.cachedheight[y as usize] {
        s.view.plane.cachedheight[y as usize] = s.view.plane.planeheight;
        s.view.plane.cacheddistance[y as usize] =
            s.view.plane.planeheight * s.view.plane.yslope[y as usize];
        distance = s.view.plane.cacheddistance[y as usize];
        s.view.plane.cachedxstep[y as usize] = distance * s.view.plane.basexscale;
        s.view.draw.ds_xstep = s.view.plane.cachedxstep[y as usize];
        s.view.plane.cachedystep[y as usize] = distance * s.view.plane.baseyscale;
        s.view.draw.ds_ystep = s.view.plane.cachedystep[y as usize];
    } else {
        distance = s.view.plane.cacheddistance[y as usize];
        s.view.draw.ds_xstep = s.view.plane.cachedxstep[y as usize];
        s.view.draw.ds_ystep = s.view.plane.cachedystep[y as usize];
    }
    let length: Fixed = distance * s.view.plane.distscale[x1 as usize];
    let angle: Angle = s
        .view
        .main
        .viewangle
        .wrapping_add(s.view.main.xtoviewangle[x1 as usize]);
    s.view.draw.ds_xfrac = s.view.main.viewx + (angle.cos() * length);
    s.view.draw.ds_yfrac = -s.view.main.viewy - (angle.sin() * length);
    if s.view.main.fixedcolormap != CM_NULL {
        s.view.draw.ds_colormap = s.view.main.fixedcolormap;
    } else {
        let mut index: u32 = (distance >> LIGHTZSHIFT) as u32;
        if index >= MAXLIGHTZ as u32 {
            index = (MAXLIGHTZ - 1) as u32;
        }
        s.view.draw.ds_colormap = s.view.plane.planezlight[index as usize];
    }
    s.view.draw.ds_y = y;
    s.view.draw.ds_x1 = x1;
    s.view.draw.ds_x2 = x2;
    r_span(s);
}
pub fn clear_planes(s: &mut Scene) {
    for i in 0..s.view.draw.viewwidth {
        s.view.plane.floorclip[i as usize] = s.view.draw.viewheight as i16;
        s.view.plane.ceilingclip[i as usize] = -1_i16;
    }
    s.view.plane.lastvisplane = 0;
    s.view.plane.lastopening = CLIP_OPENINGS;
    s.view.plane.cachedheight = [Fixed(0); 200];
    let angle: Angle = s.view.main.viewangle.wrapping_sub(ANG90);
    s.view.plane.basexscale = angle.cos() / s.view.main.centerxfrac;
    s.view.plane.baseyscale = -(angle.sin() / s.view.main.centerxfrac);
}
pub fn find_plane(s: &mut Scene, mut height: Fixed, picnum: usize, mut lightlevel: i32) -> usize {
    if picnum == s.assets.sky_flat {
        height = Fixed(0);
        lightlevel = 0;
    }
    let mut check = 0usize;
    while check < s.view.plane.lastvisplane {
        let p = &s.view.plane.visplanes[check];
        if height == p.height && picnum == p.picnum && lightlevel == p.lightlevel {
            break;
        }
        check += 1;
    }
    if check < s.view.plane.lastvisplane {
        return check;
    }
    if s.view.plane.lastvisplane == MAXVISPLANES {
        panic!("R_FindPlane: no more visplanes");
    }
    s.view.plane.lastvisplane += 1;
    let p = &mut s.view.plane.visplanes[check];
    p.height = height;
    p.picnum = picnum;
    p.lightlevel = lightlevel;
    p.minx = SCREENWIDTH;
    p.maxx = -1;
    // only the columns are cleared; the pad bytes at either end are left alone (like vanilla)
    p.top[1..321].fill(0xff);
    check
}
pub fn check_plane(s: &mut Scene, mut pl: usize, start: i32, stop: i32) -> usize {
    let (intrl, unionl) = if start < s.view.plane.visplanes[pl].minx {
        (s.view.plane.visplanes[pl].minx, start)
    } else {
        (start, s.view.plane.visplanes[pl].minx)
    };
    let (intrh, unionh) = if stop > s.view.plane.visplanes[pl].maxx {
        (s.view.plane.visplanes[pl].maxx, stop)
    } else {
        (stop, s.view.plane.visplanes[pl].maxx)
    };
    let mut x = intrl;
    while x <= intrh {
        if s.view.plane.visplanes[pl].top[(x + 1) as usize] != 0xff {
            break;
        }
        x += 1;
    }
    if x > intrh {
        s.view.plane.visplanes[pl].minx = unionl;
        s.view.plane.visplanes[pl].maxx = unionh;
        return pl;
    }
    let last = s.view.plane.lastvisplane;
    if last >= MAXVISPLANES {
        panic!("R_CheckPlane: no more visplanes");
    }
    let (h, pic, light) = (
        s.view.plane.visplanes[pl].height,
        s.view.plane.visplanes[pl].picnum,
        s.view.plane.visplanes[pl].lightlevel,
    );
    let n = &mut s.view.plane.visplanes[last];
    n.height = h;
    n.picnum = pic;
    n.lightlevel = light;
    s.view.plane.lastvisplane += 1;
    pl = last;
    let n = &mut s.view.plane.visplanes[pl];
    n.minx = start;
    n.maxx = stop;
    n.top[1..321].fill(0xff);
    pl
}
pub fn make_spans(s: &mut Scene, x: i32, mut t1: i32, mut b1: i32, mut t2: i32, mut b2: i32) {
    while t1 < t2 && t1 <= b1 {
        map_plane(s, t1, s.view.plane.spanstart[t1 as usize], x - 1);
        t1 += 1;
    }
    while b1 > b2 && b1 >= t1 {
        map_plane(s, b1, s.view.plane.spanstart[b1 as usize], x - 1);
        b1 -= 1;
    }
    while t2 < t1 && t2 <= b2 {
        s.view.plane.spanstart[t2 as usize] = x;
        t2 += 1;
    }
    while b2 > b1 && b2 >= t2 {
        s.view.plane.spanstart[b2 as usize] = x;
        b2 -= 1;
    }
}
pub fn draw_planes(s: &mut Scene) {
    if s.view.bsp.ds_p > MAXDRAWSEGS {
        panic!("R_DrawPlanes: drawsegs overflow ({})", s.view.bsp.ds_p);
    }
    if s.view.plane.lastvisplane > MAXVISPLANES {
        panic!(
            "R_DrawPlanes: visplane overflow ({})",
            s.view.plane.lastvisplane
        );
    }
    if s.view.plane.lastopening - CLIP_OPENINGS > (SCREENWIDTH * 64) as isize {
        panic!(
            "R_DrawPlanes: opening overflow ({})",
            s.view.plane.lastopening - CLIP_OPENINGS
        );
    }
    for pli in 0..s.view.plane.lastvisplane {
        let (minx, maxx, picnum) = {
            let pl = &s.view.plane.visplanes[pli];
            (pl.minx, pl.maxx, pl.picnum)
        };
        if minx > maxx {
            continue;
        }
        if picnum == s.assets.sky_flat {
            s.view.draw.dc_iscale = Fixed(s.view.things.pspriteiscale >> s.view.main.detailshift);
            s.view.draw.dc_colormap = 0;
            s.view.draw.dc_texturemid = Fixed(s.view.sky.skytexturemid);
            for x in minx..=maxx {
                s.view.draw.dc_yl = s.view.plane.visplanes[pli].top[(x + 1) as usize] as i32;
                s.view.draw.dc_yh = s.view.plane.visplanes[pli].bottom[(x + 1) as usize] as i32;
                if s.view.draw.dc_yl <= s.view.draw.dc_yh {
                    let angle = (s
                        .view
                        .main
                        .viewangle
                        .wrapping_add(s.view.main.xtoviewangle[x as usize])
                        >> ANGLETOSKYSHIFT) as i32;
                    s.view.draw.dc_x = x;
                    (s.view.draw.dc_source, s.view.draw.dc_source_ofs) =
                        s.assets
                            .texture_column(s.lumps, s.view.sky.skytexture, angle);
                    r_column(s);
                }
            }
        } else {
            s.view.draw.ds_source = s.assets.flat_lump(picnum);
            s.view.plane.planeheight =
                (s.view.plane.visplanes[pli].height - s.view.main.viewz).wrapping_abs();
            let mut light =
                (s.view.plane.visplanes[pli].lightlevel >> LIGHTSEGSHIFT) + s.view.main.extralight;
            if light >= LIGHTLEVELS {
                light = LIGHTLEVELS - 1;
            }
            if light < 0 {
                light = 0;
            }
            s.view.plane.planezlight = s.view.main.zlight[light as usize];
            s.view.plane.visplanes[pli].top[(maxx + 1 + 1) as usize] = 0xff;
            s.view.plane.visplanes[pli].top[(minx - 1 + 1) as usize] = 0xff;
            let stop = maxx + 1;
            for x in minx..=stop {
                let (t1, b1, t2, b2) = {
                    let pl = &s.view.plane.visplanes[pli];
                    (
                        pl.top[x as usize] as i32,
                        pl.bottom[x as usize] as i32,
                        pl.top[(x + 1) as usize] as i32,
                        pl.bottom[(x + 1) as usize] as i32,
                    )
                };
                make_spans(s, x, t1, b1, t2, b2);
            }
        }
    }
}

/// A visible floor/ceiling plane. `top`/`bottom` hold the columns -1..=320 at index `x + 1`
/// (vanilla `pad1/top[320]/pad2` and `pad3/bottom[320]/pad4`: the pad bytes are read by
/// `make_spans` for the columns next to the plane and are never written except `top`).
#[derive(Clone, Copy)]
pub struct Visplane {
    pub height: Fixed,
    pub picnum: usize,
    pub lightlevel: i32,
    pub minx: i32,
    pub maxx: i32,
    pub top: [Byte; 322],
    pub bottom: [Byte; 322],
}
impl Visplane {
    pub const fn new() -> Self {
        Self {
            height: Fixed(0),
            picnum: 0,
            lightlevel: 0,
            minx: 0,
            maxx: 0,
            top: [0; 322],
            bottom: [0; 322],
        }
    }
}

/// Stands for "no clip array".
pub const CLIP_NULL: isize = isize::MIN;
/// Layout of `PlaneState::clipmem`: openings, then the fixed clip arrays of r_things.
pub const CLIP_OPENINGS: isize = 0;
pub const CLIP_NEGONE: isize = 20480;
pub const CLIP_SCREENH: isize = CLIP_NEGONE + 320;
pub const CLIP_BOT: isize = CLIP_SCREENH + 320;
pub const CLIP_TOP: isize = CLIP_BOT + 320;
pub const CLIP_LEN: usize = (CLIP_TOP + 320) as usize;
pub const NOPLANE: usize = usize::MAX;

pub struct PlaneState {
    pub visplanes: [Visplane; 128],
    pub lastvisplane: usize,
    pub floorplane: usize,
    pub ceilingplane: usize,
    /// openings (`CLIP_OPENINGS..`) followed by negonearray, screenheightarray, clipbot, cliptop
    pub clipmem: [i16; CLIP_LEN],
    pub lastopening: isize,
    pub floorclip: [i16; 320],
    pub ceilingclip: [i16; 320],
    pub spanstart: [i32; 200],
    pub planezlight: [usize; 128],
    pub planeheight: Fixed,
    pub yslope: [Fixed; 200],
    pub distscale: [Fixed; 320],
    pub basexscale: Fixed,
    pub baseyscale: Fixed,
    pub cachedheight: [Fixed; 200],
    pub cacheddistance: [Fixed; 200],
    pub cachedxstep: [Fixed; 200],
    pub cachedystep: [Fixed; 200],
}
impl PlaneState {
    pub const fn new() -> Self {
        Self {
            visplanes: [Visplane::new(); 128],
            lastvisplane: 0,
            floorplane: NOPLANE,
            ceilingplane: NOPLANE,
            clipmem: [0; CLIP_LEN],
            lastopening: 0,
            floorclip: [0; 320],
            ceilingclip: [0; 320],
            spanstart: [0; 200],
            planezlight: [0; 128],
            planeheight: Fixed(0),
            yslope: [Fixed(0); 200],
            distscale: [Fixed(0); 320],
            basexscale: Fixed(0),
            baseyscale: Fixed(0),
            cachedheight: [Fixed(0); 200],
            cacheddistance: [Fixed(0); 200],
            cachedxstep: [Fixed(0); 200],
            cachedystep: [Fixed(0); 200],
        }
    }
    /// Fills the clip array that lets everything through at the top; the others follow the size
    /// of the view.
    pub fn init_clip_arrays(&mut self) {
        self.clipmem[CLIP_NEGONE as usize..CLIP_SCREENH as usize].fill(-1);
    }
}

pub const ANGLETOSKYSHIFT: i32 = 22;
pub const MAXVISPLANES: usize = 128;
