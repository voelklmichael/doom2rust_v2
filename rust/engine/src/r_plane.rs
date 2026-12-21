//! Floor/ceiling visplane rendering (C: r_plane.c).
use crate::game::GameState;
use crate::i_system::I_Error;
use crate::m_fixed::{FixedDiv, FixedMul};
#[allow(unused_imports)]
use crate::prelude::*;
use crate::r_data::R_GetColumn;
use crate::r_draw::CM_NULL;
use crate::types::*;
use crate::w_wad::{W_LumpData, W_ReleaseLumpNum};
pub fn R_InitPlanes() {}
pub fn R_MapPlane(g: &mut GameState, y: i32, x1: i32, x2: i32) {
    let distance: fixed_t;

    let mut index: u32;
    if x2 < x1 || x1 < 0 || x2 >= g.r_draw.viewwidth || y > g.r_draw.viewheight {
        I_Error(g, &::alloc::format!("R_MapPlane: {}, {} at {}", x1, x2, y));
    }
    if g.r_plane.planeheight != g.r_plane.cachedheight[y as usize] {
        g.r_plane.cachedheight[y as usize] = g.r_plane.planeheight;
        g.r_plane.cacheddistance[y as usize] =
            FixedMul(g.r_plane.planeheight, g.r_plane.yslope[y as usize]);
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
    let length: fixed_t = FixedMul(distance, g.r_plane.distscale[x1 as usize]);
    let angle: angle_t = g
        .r_main
        .viewangle
        .wrapping_add(g.r_main.xtoviewangle[x1 as usize])
        >> ANGLETOFINESHIFT;
    g.r_draw.ds_xfrac =
        g.r_main.viewx + FixedMul(g.tables.finesine[2048 + (angle) as usize], length);
    g.r_draw.ds_yfrac = -g.r_main.viewy - FixedMul(g.tables.finesine[angle as usize], length);
    if g.r_main.fixedcolormap != CM_NULL {
        g.r_draw.ds_colormap = g.r_main.fixedcolormap;
    } else {
        index = (distance >> LIGHTZSHIFT) as u32;
        if index >= MAXLIGHTZ as u32 {
            index = (MAXLIGHTZ - 1) as u32;
        }
        g.r_draw.ds_colormap = g.r_plane.planezlight[index as usize];
    }
    g.r_draw.ds_y = y;
    g.r_draw.ds_x1 = x1;
    g.r_draw.ds_x2 = x2;
    g.r_main.spanfunc.expect("non-null function pointer")(g);
}
pub fn R_ClearPlanes(g: &mut GameState) {
    let mut i: i32;

    i = 0;
    while i < g.r_draw.viewwidth {
        g.r_plane.floorclip[i as usize] = g.r_draw.viewheight as i16;
        g.r_plane.ceilingclip[i as usize] = -1_i16;
        i += 1;
    }
    g.r_plane.lastvisplane = 0;
    g.r_plane.lastopening = CLIP_OPENINGS;
    g.r_plane.cachedheight = [0; 200];
    let angle: angle_t = g.r_main.viewangle.wrapping_sub(ANG90 as angle_t) >> ANGLETOFINESHIFT;
    g.r_plane.basexscale = FixedDiv(
        g.tables.finesine[2048 + (angle) as usize],
        g.r_main.centerxfrac,
    );
    g.r_plane.baseyscale = -FixedDiv(g.tables.finesine[angle as usize], g.r_main.centerxfrac);
}
pub fn R_FindPlane(
    g: &mut GameState,
    mut height: fixed_t,
    picnum: i32,
    mut lightlevel: i32,
) -> usize {
    if picnum == g.r_sky.skyflatnum {
        height = 0;
        lightlevel = 0;
    }
    let mut check = 0usize;
    while check < g.r_plane.lastvisplane {
        let p = &g.r_plane.visplanes[check];
        if height == p.height && picnum == p.picnum && lightlevel == p.lightlevel {
            break;
        }
        check += 1;
    }
    if check < g.r_plane.lastvisplane {
        return check;
    }
    if g.r_plane.lastvisplane == MAXVISPLANES as usize {
        I_Error(g, "R_FindPlane: no more visplanes");
    }
    g.r_plane.lastvisplane += 1;
    let p = &mut g.r_plane.visplanes[check];
    p.height = height;
    p.picnum = picnum;
    p.lightlevel = lightlevel;
    p.minx = SCREENWIDTH;
    p.maxx = -1;
    // only the columns are cleared; the pad bytes at either end are left alone (like vanilla)
    p.top[1..321].fill(0xff);
    check
}
pub fn R_CheckPlane(g: &mut GameState, mut pl: usize, start: i32, stop: i32) -> usize {
    let (intrl, unionl) = if start < g.r_plane.visplanes[pl].minx {
        (g.r_plane.visplanes[pl].minx, start)
    } else {
        (start, g.r_plane.visplanes[pl].minx)
    };
    let (intrh, unionh) = if stop > g.r_plane.visplanes[pl].maxx {
        (g.r_plane.visplanes[pl].maxx, stop)
    } else {
        (stop, g.r_plane.visplanes[pl].maxx)
    };
    let mut x = intrl;
    while x <= intrh {
        if g.r_plane.visplanes[pl].top[(x + 1) as usize] != 0xff {
            break;
        }
        x += 1;
    }
    if x > intrh {
        g.r_plane.visplanes[pl].minx = unionl;
        g.r_plane.visplanes[pl].maxx = unionh;
        return pl;
    }
    let last = g.r_plane.lastvisplane;
    if last >= MAXVISPLANES as usize {
        I_Error(g, "R_CheckPlane: no more visplanes");
    }
    let (h, pic, light) = (
        g.r_plane.visplanes[pl].height,
        g.r_plane.visplanes[pl].picnum,
        g.r_plane.visplanes[pl].lightlevel,
    );
    let n = &mut g.r_plane.visplanes[last];
    n.height = h;
    n.picnum = pic;
    n.lightlevel = light;
    g.r_plane.lastvisplane += 1;
    pl = last;
    let n = &mut g.r_plane.visplanes[pl];
    n.minx = start;
    n.maxx = stop;
    n.top[1..321].fill(0xff);
    pl
}
pub fn R_MakeSpans(g: &mut GameState, x: i32, mut t1: i32, mut b1: i32, mut t2: i32, mut b2: i32) {
    while t1 < t2 && t1 <= b1 {
        {
            let __a1 = g.r_plane.spanstart[t1 as usize];
            R_MapPlane(g, t1, __a1, x - 1);
        };
        t1 += 1;
    }
    while b1 > b2 && b1 >= t1 {
        {
            let __a1 = g.r_plane.spanstart[b1 as usize];
            R_MapPlane(g, b1, __a1, x - 1);
        };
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
pub fn R_DrawPlanes(g: &mut GameState) {
    if g.r_bsp.ds_p > MAXDRAWSEGS as usize {
        I_Error(
            g,
            &::alloc::format!("R_DrawPlanes: drawsegs overflow ({})", g.r_bsp.ds_p),
        );
    }
    if g.r_plane.lastvisplane > MAXVISPLANES as usize {
        I_Error(
            g,
            &::alloc::format!(
                "R_DrawPlanes: visplane overflow ({})",
                g.r_plane.lastvisplane
            ),
        );
    }
    if g.r_plane.lastopening - CLIP_OPENINGS > (SCREENWIDTH * 64) as isize {
        I_Error(
            g,
            &::alloc::format!(
                "R_DrawPlanes: opening overflow ({})",
                g.r_plane.lastopening - CLIP_OPENINGS
            ),
        );
    }
    for pli in 0..g.r_plane.lastvisplane {
        let (minx, maxx, picnum) = {
            let pl = &g.r_plane.visplanes[pli];
            (pl.minx, pl.maxx, pl.picnum)
        };
        if minx > maxx {
            continue;
        }
        if picnum == g.r_sky.skyflatnum {
            g.r_draw.dc_iscale = g.r_things.pspriteiscale >> g.r_main.detailshift;
            g.r_draw.dc_colormap = 0;
            g.r_draw.dc_texturemid = g.r_sky.skytexturemid;
            for x in minx..=maxx {
                g.r_draw.dc_yl = g.r_plane.visplanes[pli].top[(x + 1) as usize] as i32;
                g.r_draw.dc_yh = g.r_plane.visplanes[pli].bottom[(x + 1) as usize] as i32;
                if g.r_draw.dc_yl <= g.r_draw.dc_yh {
                    let angle = (g
                        .r_main
                        .viewangle
                        .wrapping_add(g.r_main.xtoviewangle[x as usize])
                        >> ANGLETOSKYSHIFT) as i32;
                    g.r_draw.dc_x = x;
                    (g.r_draw.dc_source, g.r_draw.dc_source_ofs) =
                        R_GetColumn(g, g.r_sky.skytexture, angle);
                    g.r_main.colfunc.expect("non-null function pointer")(g);
                }
            }
        } else {
            let lumpnum = g.r_data.firstflat + g.r_data.flattranslation[picnum as usize];
            W_LumpData(g, lumpnum as u32);
            g.r_draw.ds_source = lumpnum as usize;
            g.r_plane.planeheight =
                (g.r_plane.visplanes[pli].height - g.r_main.viewz).wrapping_abs();
            let mut light =
                (g.r_plane.visplanes[pli].lightlevel >> LIGHTSEGSHIFT) + g.r_main.extralight;
            if light >= LIGHTLEVELS {
                light = LIGHTLEVELS - 1;
            }
            if light < 0 {
                light = 0;
            }
            g.r_plane.planezlight = g.r_main.zlight[light as usize];
            g.r_plane.visplanes[pli].top[(maxx + 1 + 1) as usize] = 0xff;
            g.r_plane.visplanes[pli].top[(minx - 1 + 1) as usize] = 0xff;
            let stop = maxx + 1;
            for x in minx..=stop {
                let (t1, b1, t2, b2) = {
                    let pl = &g.r_plane.visplanes[pli];
                    (
                        pl.top[x as usize] as i32,
                        pl.bottom[x as usize] as i32,
                        pl.top[(x + 1) as usize] as i32,
                        pl.bottom[(x + 1) as usize] as i32,
                    )
                };
                R_MakeSpans(g, x, t1, b1, t2, b2);
            }
            W_ReleaseLumpNum(g, lumpnum);
        }
    }
}

/// A visible floor/ceiling plane. `top`/`bottom` hold the columns -1..=320 at index `x + 1`
/// (vanilla `pad1/top[320]/pad2` and `pad3/bottom[320]/pad4`: the pad bytes are read by
/// `R_MakeSpans` for the columns next to the plane and are never written except `top`).
#[derive(Clone, Copy)]
pub struct Visplane {
    pub height: fixed_t,
    pub picnum: i32,
    pub lightlevel: i32,
    pub minx: i32,
    pub maxx: i32,
    pub top: [byte; 322],
    pub bottom: [byte; 322],
}
impl Visplane {
    pub const fn new() -> Self {
        Self {
            height: 0,
            picnum: 0,
            lightlevel: 0,
            minx: 0,
            maxx: 0,
            top: [0; 322],
            bottom: [0; 322],
        }
    }
}

impl Default for Visplane {
    fn default() -> Self {
        Self::new()
    }
}
/// Null clip pointer (vanilla NULL `short *`).
pub const CLIP_NULL: isize = isize::MIN;
/// Layout of `RPlaneState::clipmem`: openings, then the fixed clip arrays of r_things.
pub const CLIP_OPENINGS: isize = 0;
pub const CLIP_NEGONE: isize = 20480;
pub const CLIP_SCREENH: isize = CLIP_NEGONE + 320;
pub const CLIP_BOT: isize = CLIP_SCREENH + 320;
pub const CLIP_TOP: isize = CLIP_BOT + 320;
pub const CLIP_LEN: usize = (CLIP_TOP + 320) as usize;
pub const NOPLANE: usize = usize::MAX;

pub struct RPlaneState {
    pub floorfunc: planefunction_t,
    pub ceilingfunc: planefunction_t,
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
    pub spanstop: [i32; 200],
    pub planezlight: [usize; 128],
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
            visplanes: [Visplane::new(); 128],
            lastvisplane: 0,
            floorplane: NOPLANE,
            ceilingplane: NOPLANE,
            clipmem: [0; CLIP_LEN],
            lastopening: 0,
            floorclip: [0; 320],
            ceilingclip: [0; 320],
            spanstart: [0; 200],
            spanstop: [0; 200],
            planezlight: [0; 128],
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

impl Default for RPlaneState {
    fn default() -> Self {
        Self::new()
    }
}
