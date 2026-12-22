//! Floor/ceiling visplane rendering (C: r_plane.c).
use crate::game::GameState;
use crate::i_system::I_Error;
use crate::r_data::R_GetColumn;
use crate::r_draw::CM_NULL;
use crate::types::*;
use crate::w_wad::{W_LumpData, W_ReleaseLumpNum};
pub fn R_InitPlanes() {}
pub fn R_MapPlane(g: &mut GameState, y: i32, x1: i32, x2: i32) {
    let distance: Fixed;

    let mut index: u32;
    if x2 < x1 || x1 < 0 || x2 >= g.renderer.draw.viewwidth || y > g.renderer.draw.viewheight {
        I_Error(g, &::alloc::format!("R_MapPlane: {}, {} at {}", x1, x2, y));
    }
    if g.renderer.plane.planeheight != g.renderer.plane.cachedheight[y as usize] {
        g.renderer.plane.cachedheight[y as usize] = g.renderer.plane.planeheight;
        g.renderer.plane.cacheddistance[y as usize] =
            g.renderer.plane.planeheight * g.renderer.plane.yslope[y as usize];
        distance = g.renderer.plane.cacheddistance[y as usize];
        g.renderer.plane.cachedxstep[y as usize] = distance * g.renderer.plane.basexscale;
        g.renderer.draw.ds_xstep = g.renderer.plane.cachedxstep[y as usize];
        g.renderer.plane.cachedystep[y as usize] = distance * g.renderer.plane.baseyscale;
        g.renderer.draw.ds_ystep = g.renderer.plane.cachedystep[y as usize];
    } else {
        distance = g.renderer.plane.cacheddistance[y as usize];
        g.renderer.draw.ds_xstep = g.renderer.plane.cachedxstep[y as usize];
        g.renderer.draw.ds_ystep = g.renderer.plane.cachedystep[y as usize];
    }
    let length: Fixed = distance * g.renderer.plane.distscale[x1 as usize];
    let angle: Angle = g
        .renderer
        .main
        .viewangle
        .wrapping_add(g.renderer.main.xtoviewangle[x1 as usize]);
    g.renderer.draw.ds_xfrac = g.renderer.main.viewx + (angle.cos() * length);
    g.renderer.draw.ds_yfrac = -g.renderer.main.viewy - (angle.sin() * length);
    if g.renderer.main.fixedcolormap != CM_NULL {
        g.renderer.draw.ds_colormap = g.renderer.main.fixedcolormap;
    } else {
        index = (distance >> LIGHTZSHIFT) as u32;
        if index >= MAXLIGHTZ as u32 {
            index = (MAXLIGHTZ - 1) as u32;
        }
        g.renderer.draw.ds_colormap = g.renderer.plane.planezlight[index as usize];
    }
    g.renderer.draw.ds_y = y;
    g.renderer.draw.ds_x1 = x1;
    g.renderer.draw.ds_x2 = x2;
    g.renderer.main.spanfunc.expect("non-null function pointer")(g);
}
pub fn R_ClearPlanes(g: &mut GameState) {
    for i in 0..g.renderer.draw.viewwidth {
        g.renderer.plane.floorclip[i as usize] = g.renderer.draw.viewheight as i16;
        g.renderer.plane.ceilingclip[i as usize] = -1_i16;
    }
    g.renderer.plane.lastvisplane = 0;
    g.renderer.plane.lastopening = CLIP_OPENINGS;
    g.renderer.plane.cachedheight = [Fixed(0); 200];
    let angle: Angle = g.renderer.main.viewangle.wrapping_sub(ANG90);
    g.renderer.plane.basexscale = angle.cos() / g.renderer.main.centerxfrac;
    g.renderer.plane.baseyscale = -(angle.sin() / g.renderer.main.centerxfrac);
}
pub fn R_FindPlane(
    g: &mut GameState,
    mut height: Fixed,
    picnum: i32,
    mut lightlevel: i32,
) -> usize {
    if picnum == g.renderer.sky.skyflatnum {
        height = Fixed(0);
        lightlevel = 0;
    }
    let mut check = 0usize;
    while check < g.renderer.plane.lastvisplane {
        let p = &g.renderer.plane.visplanes[check];
        if height == p.height && picnum == p.picnum && lightlevel == p.lightlevel {
            break;
        }
        check += 1;
    }
    if check < g.renderer.plane.lastvisplane {
        return check;
    }
    if g.renderer.plane.lastvisplane == MAXVISPLANES as usize {
        I_Error(g, "R_FindPlane: no more visplanes");
    }
    g.renderer.plane.lastvisplane += 1;
    let p = &mut g.renderer.plane.visplanes[check];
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
    let (intrl, unionl) = if start < g.renderer.plane.visplanes[pl].minx {
        (g.renderer.plane.visplanes[pl].minx, start)
    } else {
        (start, g.renderer.plane.visplanes[pl].minx)
    };
    let (intrh, unionh) = if stop > g.renderer.plane.visplanes[pl].maxx {
        (g.renderer.plane.visplanes[pl].maxx, stop)
    } else {
        (stop, g.renderer.plane.visplanes[pl].maxx)
    };
    let mut x = intrl;
    while x <= intrh {
        if g.renderer.plane.visplanes[pl].top[(x + 1) as usize] != 0xff {
            break;
        }
        x += 1;
    }
    if x > intrh {
        g.renderer.plane.visplanes[pl].minx = unionl;
        g.renderer.plane.visplanes[pl].maxx = unionh;
        return pl;
    }
    let last = g.renderer.plane.lastvisplane;
    if last >= MAXVISPLANES as usize {
        I_Error(g, "R_CheckPlane: no more visplanes");
    }
    let (h, pic, light) = (
        g.renderer.plane.visplanes[pl].height,
        g.renderer.plane.visplanes[pl].picnum,
        g.renderer.plane.visplanes[pl].lightlevel,
    );
    let n = &mut g.renderer.plane.visplanes[last];
    n.height = h;
    n.picnum = pic;
    n.lightlevel = light;
    g.renderer.plane.lastvisplane += 1;
    pl = last;
    let n = &mut g.renderer.plane.visplanes[pl];
    n.minx = start;
    n.maxx = stop;
    n.top[1..321].fill(0xff);
    pl
}
pub fn R_MakeSpans(g: &mut GameState, x: i32, mut t1: i32, mut b1: i32, mut t2: i32, mut b2: i32) {
    while t1 < t2 && t1 <= b1 {
        {
            let __a1 = g.renderer.plane.spanstart[t1 as usize];
            R_MapPlane(g, t1, __a1, x - 1);
        };
        t1 += 1;
    }
    while b1 > b2 && b1 >= t1 {
        {
            let __a1 = g.renderer.plane.spanstart[b1 as usize];
            R_MapPlane(g, b1, __a1, x - 1);
        };
        b1 -= 1;
    }
    while t2 < t1 && t2 <= b2 {
        g.renderer.plane.spanstart[t2 as usize] = x;
        t2 += 1;
    }
    while b2 > b1 && b2 >= t2 {
        g.renderer.plane.spanstart[b2 as usize] = x;
        b2 -= 1;
    }
}
pub fn R_DrawPlanes(g: &mut GameState) {
    if g.renderer.bsp.ds_p > MAXDRAWSEGS as usize {
        I_Error(
            g,
            &::alloc::format!("R_DrawPlanes: drawsegs overflow ({})", g.renderer.bsp.ds_p),
        );
    }
    if g.renderer.plane.lastvisplane > MAXVISPLANES as usize {
        I_Error(
            g,
            &::alloc::format!(
                "R_DrawPlanes: visplane overflow ({})",
                g.renderer.plane.lastvisplane
            ),
        );
    }
    if g.renderer.plane.lastopening - CLIP_OPENINGS > (SCREENWIDTH * 64) as isize {
        I_Error(
            g,
            &::alloc::format!(
                "R_DrawPlanes: opening overflow ({})",
                g.renderer.plane.lastopening - CLIP_OPENINGS
            ),
        );
    }
    for pli in 0..g.renderer.plane.lastvisplane {
        let (minx, maxx, picnum) = {
            let pl = &g.renderer.plane.visplanes[pli];
            (pl.minx, pl.maxx, pl.picnum)
        };
        if minx > maxx {
            continue;
        }
        if picnum == g.renderer.sky.skyflatnum {
            g.renderer.draw.dc_iscale =
                Fixed(g.renderer.things.pspriteiscale >> g.renderer.main.detailshift);
            g.renderer.draw.dc_colormap = 0;
            g.renderer.draw.dc_texturemid = Fixed(g.renderer.sky.skytexturemid);
            for x in minx..=maxx {
                g.renderer.draw.dc_yl =
                    g.renderer.plane.visplanes[pli].top[(x + 1) as usize] as i32;
                g.renderer.draw.dc_yh =
                    g.renderer.plane.visplanes[pli].bottom[(x + 1) as usize] as i32;
                if g.renderer.draw.dc_yl <= g.renderer.draw.dc_yh {
                    let angle = (g
                        .renderer
                        .main
                        .viewangle
                        .wrapping_add(g.renderer.main.xtoviewangle[x as usize])
                        >> ANGLETOSKYSHIFT) as i32;
                    g.renderer.draw.dc_x = x;
                    (g.renderer.draw.dc_source, g.renderer.draw.dc_source_ofs) =
                        R_GetColumn(g, g.renderer.sky.skytexture, angle);
                    g.renderer.main.colfunc.expect("non-null function pointer")(g);
                }
            }
        } else {
            let lumpnum = g.assets.firstflat + g.assets.flattranslation[picnum as usize];
            W_LumpData(g, lumpnum as u32);
            g.renderer.draw.ds_source = lumpnum as usize;
            g.renderer.plane.planeheight =
                (g.renderer.plane.visplanes[pli].height - g.renderer.main.viewz).wrapping_abs();
            let mut light = (g.renderer.plane.visplanes[pli].lightlevel >> LIGHTSEGSHIFT)
                + g.renderer.main.extralight;
            if light >= LIGHTLEVELS {
                light = LIGHTLEVELS - 1;
            }
            if light < 0 {
                light = 0;
            }
            g.renderer.plane.planezlight = g.renderer.main.zlight[light as usize];
            g.renderer.plane.visplanes[pli].top[(maxx + 1 + 1) as usize] = 0xff;
            g.renderer.plane.visplanes[pli].top[(minx - 1 + 1) as usize] = 0xff;
            let stop = maxx + 1;
            for x in minx..=stop {
                let (t1, b1, t2, b2) = {
                    let pl = &g.renderer.plane.visplanes[pli];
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
    pub height: Fixed,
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
impl RPlaneState {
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
}
