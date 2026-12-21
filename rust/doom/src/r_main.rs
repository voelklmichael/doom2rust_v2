use crate::types::SegRef;
use crate::types::{VertexRef, LineRef, SideRef, SubsectorRef, SectorRef};
use crate::src::p_setup::PSetupState;
use crate::src::d_loop::{NetUpdate};
use crate::src::m_fixed::{FixedDiv, FixedMul};
use crate::src::r_bsp::{R_ClearClipSegs, R_ClearDrawSegs, R_RenderBSPNode};
use crate::src::r_data::{R_InitData};
use crate::src::r_draw::{CM_NULL, R_DrawColumn, R_DrawColumnLow, R_DrawFuzzColumn, R_DrawFuzzColumnLow, R_DrawSpan, R_DrawSpanLow, R_DrawTranslatedColumn, R_DrawTranslatedColumnLow, R_InitBuffer, R_InitTranslationTables};
use crate::src::r_plane::{CLIP_SCREENH, R_ClearPlanes, R_DrawPlanes, R_InitPlanes};
use crate::src::r_sky::{R_InitSkyMap};
use crate::src::r_things::{R_ClearSprites, R_DrawMasked};
use crate::src::tables::{SlopeDiv};
use crate::types::{
    ANG180,
    ANG270,
    ANG90,
    ANGLETOFINESHIFT,
    BOXBOTTOM,
    BOXLEFT,
    BOXRIGHT,
    BOXTOP,
    DBITS,
    DISTMAP,
    FIELDOFVIEW,
    FINEANGLES,
    FRACBITS,
    FRACUNIT,
    LIGHTLEVELS,
    LIGHTSCALESHIFT,
    LIGHTZSHIFT,
    MAXLIGHTSCALE,
    MAXLIGHTZ,
    NF_SUBSECTOR,
    NUMCOLORMAPS,
    SCREENHEIGHT,
    SCREENWIDTH,
    angle_t,
    boolean,
    false_0,
    fixed_t,
    lighttable_t,
    node_t,
    player_t,
    seg_t,
    subsector_t,
    true_0,
};
use crate::src::game::{GameState};
pub unsafe fn R_PointOnSide(
    mut x: fixed_t,
    mut y: fixed_t,
    mut node: *mut node_t,
) -> ::core::ffi::c_int {
    let mut dx: fixed_t = 0;
    let mut dy: fixed_t = 0;
    let mut left: fixed_t = 0;
    let mut right: fixed_t = 0;
    if (*node).dx == 0 {
        if x <= (*node).x {
            return ((*node).dy > 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
        }
        return ((*node).dy < 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    }
    if (*node).dy == 0 {
        if y <= (*node).y {
            return ((*node).dx < 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
        }
        return ((*node).dx > 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    }
    dx = x - (*node).x;
    dy = y - (*node).y;
    if ((*node).dy ^ (*node).dx ^ dx ^ dy) as ::core::ffi::c_uint
        & 0x80000000 as ::core::ffi::c_uint
        != 0
    {
        if ((*node).dy ^ dx) as ::core::ffi::c_uint & 0x80000000 as ::core::ffi::c_uint != 0 {
            return 1 as ::core::ffi::c_int;
        }
        return 0 as ::core::ffi::c_int;
    }
    left = FixedMul((*node).dy >> FRACBITS, dx);
    right = FixedMul(dy, (*node).dx >> FRACBITS);
    if right < left {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
pub unsafe fn R_PointOnSegSide(ps: &PSetupState,
    mut x: fixed_t,
    mut y: fixed_t,
    line: SegRef,
) -> ::core::ffi::c_int {
    let mut lx: fixed_t = 0;
    let mut ly: fixed_t = 0;
    let mut ldx: fixed_t = 0;
    let mut ldy: fixed_t = 0;
    let mut dx: fixed_t = 0;
    let mut dy: fixed_t = 0;
    let mut left: fixed_t = 0;
    let mut right: fixed_t = 0;
    lx = (*line.get(ps).v1.ptr(&(*ps))).x;
    ly = (*line.get(ps).v1.ptr(&(*ps))).y;
    ldx = (*line.get(ps).v2.ptr(&(*ps))).x - lx;
    ldy = (*line.get(ps).v2.ptr(&(*ps))).y - ly;
    if ldx == 0 {
        if x <= lx {
            return (ldy > 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
        }
        return (ldy < 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    }
    if ldy == 0 {
        if y <= ly {
            return (ldx < 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
        }
        return (ldx > 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    }
    dx = x - lx;
    dy = y - ly;
    if (ldy ^ ldx ^ dx ^ dy) as ::core::ffi::c_uint & 0x80000000 as ::core::ffi::c_uint != 0 {
        if (ldy ^ dx) as ::core::ffi::c_uint & 0x80000000 as ::core::ffi::c_uint != 0 {
            return 1 as ::core::ffi::c_int;
        }
        return 0 as ::core::ffi::c_int;
    }
    left = FixedMul(ldy >> FRACBITS, dx);
    right = FixedMul(dy, ldx >> FRACBITS);
    if right < left {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
pub fn R_PointToAngle(g: &mut GameState, mut x: fixed_t, mut y: fixed_t) -> angle_t {
    x -= g.r_main.viewx;
    y -= g.r_main.viewy;
    if x == 0 && y == 0 {
        return 0 as angle_t;
    }
    if x >= 0 as ::core::ffi::c_int {
        if y >= 0 as ::core::ffi::c_int {
            if x > y {
                return g.tables.tantoangle
                    [SlopeDiv(y as ::core::ffi::c_uint, x as ::core::ffi::c_uint) as usize];
            } else {
                return ((ANG90 - 1 as ::core::ffi::c_int) as angle_t).wrapping_sub(
                    g.tables.tantoangle
                        [SlopeDiv(x as ::core::ffi::c_uint, y as ::core::ffi::c_uint) as usize],
                );
            }
        } else {
            y = -y;
            if x > y {
                return g.tables.tantoangle
                    [SlopeDiv(y as ::core::ffi::c_uint, x as ::core::ffi::c_uint) as usize]
                    .wrapping_neg();
            } else {
                return ANG270.wrapping_add(
                    g.tables.tantoangle
                        [SlopeDiv(x as ::core::ffi::c_uint, y as ::core::ffi::c_uint) as usize],
                );
            }
        }
    } else {
        x = -x;
        if y >= 0 as ::core::ffi::c_int {
            if x > y {
                return ANG180.wrapping_sub(1 as angle_t).wrapping_sub(
                    g.tables.tantoangle
                        [SlopeDiv(y as ::core::ffi::c_uint, x as ::core::ffi::c_uint) as usize],
                );
            } else {
                return (ANG90 as angle_t).wrapping_add(
                    g.tables.tantoangle
                        [SlopeDiv(x as ::core::ffi::c_uint, y as ::core::ffi::c_uint) as usize],
                );
            }
        } else {
            y = -y;
            if x > y {
                return ANG180.wrapping_add(
                    g.tables.tantoangle
                        [SlopeDiv(y as ::core::ffi::c_uint, x as ::core::ffi::c_uint) as usize],
                );
            } else {
                return ANG270.wrapping_sub(1 as angle_t).wrapping_sub(
                    g.tables.tantoangle
                        [SlopeDiv(x as ::core::ffi::c_uint, y as ::core::ffi::c_uint) as usize],
                );
            }
        }
    };
}
pub fn R_PointToAngle2(g: &mut GameState, 
    mut x1: fixed_t,
    mut y1: fixed_t,
    mut x2: fixed_t,
    mut y2: fixed_t,
) -> angle_t {
    g.r_main.viewx = x1;
    g.r_main.viewy = y1;
    return R_PointToAngle(g, x2, y2);
}
pub fn R_PointToDist(g: &mut GameState, mut x: fixed_t, mut y: fixed_t) -> fixed_t {
    let mut angle: ::core::ffi::c_int = 0;
    let mut dx: fixed_t = 0;
    let mut dy: fixed_t = 0;
    let mut temp: fixed_t = 0;
    let mut dist: fixed_t = 0;
    let mut frac: fixed_t = 0;
    dx = (x as ::core::ffi::c_int - g.r_main.viewx as ::core::ffi::c_int).wrapping_abs() as fixed_t;
    dy = (y as ::core::ffi::c_int - g.r_main.viewy as ::core::ffi::c_int).wrapping_abs() as fixed_t;
    if dy > dx {
        temp = dx;
        dx = dy;
        dy = temp;
    }
    if dx != 0 as ::core::ffi::c_int {
        frac = FixedDiv(dy, dx);
    } else {
        frac = 0 as ::core::ffi::c_int as fixed_t;
    }
    angle = (g.tables.tantoangle[(frac >> DBITS) as usize].wrapping_add(ANG90 as angle_t)
        >> ANGLETOFINESHIFT) as ::core::ffi::c_int;
    dist = FixedDiv(dx, g.tables.finesine[angle as usize]);
    return dist;
}
pub fn R_InitPointToAngle() {}
pub fn R_ScaleFromGlobalAngle(g: &mut GameState, mut visangle: angle_t) -> fixed_t {
    let mut scale: fixed_t = 0;
    let mut anglea: angle_t = 0;
    let mut angleb: angle_t = 0;
    let mut sinea: ::core::ffi::c_int = 0;
    let mut sineb: ::core::ffi::c_int = 0;
    let mut num: fixed_t = 0;
    let mut den: ::core::ffi::c_int = 0;
    anglea = (ANG90 as angle_t).wrapping_add(visangle.wrapping_sub(g.r_main.viewangle));
    angleb = (ANG90 as angle_t).wrapping_add(visangle.wrapping_sub(g.r_segs.rw_normalangle));
    sinea = g.tables.finesine[(anglea >> ANGLETOFINESHIFT) as usize] as ::core::ffi::c_int;
    sineb = g.tables.finesine[(angleb >> ANGLETOFINESHIFT) as usize] as ::core::ffi::c_int;
    num = FixedMul(g.r_main.projection, sineb as fixed_t) << g.r_main.detailshift;
    den = FixedMul(g.r_segs.rw_distance, sinea as fixed_t) as ::core::ffi::c_int;
    if den > num >> 16 as ::core::ffi::c_int {
        scale = FixedDiv(num, den as fixed_t);
        if scale > 64 as ::core::ffi::c_int * FRACUNIT {
            scale = (64 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
        } else if scale < 256 as ::core::ffi::c_int {
            scale = 256 as ::core::ffi::c_int as fixed_t;
        }
    } else {
        scale = (64 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    }
    return scale;
}
pub fn R_InitTables() {}
pub fn R_InitTextureMapping(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_int = 0;
    let mut t: ::core::ffi::c_int = 0;
    let mut focallength: fixed_t = 0;
    focallength = FixedDiv(
        g.r_main.centerxfrac,
        g.tables.finetangent[(FINEANGLES / 4 as ::core::ffi::c_int + FIELDOFVIEW / 2 as ::core::ffi::c_int)
            as usize],
    );
    i = 0 as ::core::ffi::c_int;
    while i < FINEANGLES / 2 as ::core::ffi::c_int {
        if g.tables.finetangent[i as usize] > FRACUNIT * 2 as ::core::ffi::c_int {
            t = -(1 as ::core::ffi::c_int);
        } else if g.tables.finetangent[i as usize] < -FRACUNIT * 2 as ::core::ffi::c_int {
            t = g.r_draw.viewwidth + 1 as ::core::ffi::c_int;
        } else {
            t = FixedMul(g.tables.finetangent[i as usize], focallength) as ::core::ffi::c_int;
            t = g.r_main.centerxfrac as ::core::ffi::c_int - t + FRACUNIT - 1 as ::core::ffi::c_int
                >> FRACBITS;
            if t < -(1 as ::core::ffi::c_int) {
                t = -(1 as ::core::ffi::c_int);
            } else if t > g.r_draw.viewwidth + 1 as ::core::ffi::c_int {
                t = g.r_draw.viewwidth + 1 as ::core::ffi::c_int;
            }
        }
        g.r_main.viewangletox[i as usize] = t;
        i += 1;
    }
    x = 0 as ::core::ffi::c_int;
    while x <= g.r_draw.viewwidth {
        i = 0 as ::core::ffi::c_int;
        while g.r_main.viewangletox[i as usize] > x {
            i += 1;
        }
        g.r_main.xtoviewangle[x as usize] = ((i << ANGLETOFINESHIFT) - ANG90) as angle_t;
        x += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < FINEANGLES / 2 as ::core::ffi::c_int {
        t = FixedMul(g.tables.finetangent[i as usize], focallength) as ::core::ffi::c_int;
        t = g.r_main.centerx - t;
        if g.r_main.viewangletox[i as usize] == -(1 as ::core::ffi::c_int) {
            g.r_main.viewangletox[i as usize] = 0 as ::core::ffi::c_int;
        } else if g.r_main.viewangletox[i as usize] == g.r_draw.viewwidth + 1 as ::core::ffi::c_int {
            g.r_main.viewangletox[i as usize] = g.r_draw.viewwidth;
        }
        i += 1;
    }
    g.r_main.clipangle = g.r_main.xtoviewangle[0 as ::core::ffi::c_int as usize];
}
pub fn R_InitLightTables(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut level: ::core::ffi::c_int = 0;
    let mut startmap: ::core::ffi::c_int = 0;
    let mut scale: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < LIGHTLEVELS {
        startmap =
            (LIGHTLEVELS - 1 as ::core::ffi::c_int - i) * 2 as ::core::ffi::c_int * NUMCOLORMAPS
                / LIGHTLEVELS;
        j = 0 as ::core::ffi::c_int;
        while j < MAXLIGHTZ {
            scale = FixedDiv(
                SCREENWIDTH / 2 as fixed_t * FRACUNIT,
                (j as fixed_t + 1 as fixed_t) << LIGHTZSHIFT,
            ) as ::core::ffi::c_int;
            scale >>= LIGHTSCALESHIFT;
            level = startmap - scale / DISTMAP;
            if level < 0 as ::core::ffi::c_int {
                level = 0 as ::core::ffi::c_int;
            }
            if level >= NUMCOLORMAPS {
                level = NUMCOLORMAPS - 1 as ::core::ffi::c_int;
            }
            g.r_main.zlight[i as usize][j as usize] = (level * 256 as ::core::ffi::c_int) as usize;
            j += 1;
        }
        i += 1;
    }
}
pub fn R_SetViewSize(g: &mut GameState, 
    mut blocks: ::core::ffi::c_int,
    mut detail: ::core::ffi::c_int,
) {
    g.r_main.setsizeneeded = true_0 as boolean;
    g.r_main.setblocks = blocks;
    g.r_main.setdetail = detail;
}
pub fn R_ExecuteSetViewSize(g: &mut GameState) {
    let mut cosadj: fixed_t = 0;
    let mut dy: fixed_t = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut level: ::core::ffi::c_int = 0;
    let mut startmap: ::core::ffi::c_int = 0;
    g.r_main.setsizeneeded = false_0 as boolean;
    if g.r_main.setblocks == 11 as ::core::ffi::c_int {
        g.r_draw.scaledviewwidth = SCREENWIDTH;
        g.r_draw.viewheight = SCREENHEIGHT;
    } else {
        g.r_draw.scaledviewwidth = g.r_main.setblocks * 32 as ::core::ffi::c_int;
        g.r_draw.viewheight = g.r_main.setblocks * 168 as ::core::ffi::c_int / 10 as ::core::ffi::c_int
            & !(7 as ::core::ffi::c_int);
    }
    g.r_main.detailshift = g.r_main.setdetail;
    g.r_draw.viewwidth = g.r_draw.scaledviewwidth >> g.r_main.detailshift;
    g.r_main.centery = g.r_draw.viewheight / 2 as ::core::ffi::c_int;
    g.r_main.centerx = g.r_draw.viewwidth / 2 as ::core::ffi::c_int;
    g.r_main.centerxfrac = (g.r_main.centerx << FRACBITS) as fixed_t;
    g.r_main.centeryfrac = (g.r_main.centery << FRACBITS) as fixed_t;
    g.r_main.projection = g.r_main.centerxfrac;
    if g.r_main.detailshift == 0 {
        g.r_main.basecolfunc = Some(R_DrawColumn as fn(&mut GameState));
        g.r_main.colfunc = g.r_main.basecolfunc;
        g.r_main.fuzzcolfunc = Some(R_DrawFuzzColumn as fn(&mut GameState));
        g.r_main.transcolfunc = Some(R_DrawTranslatedColumn as fn(&mut GameState));
        g.r_main.spanfunc = Some(R_DrawSpan as fn(&mut GameState));
    } else {
        g.r_main.basecolfunc = Some(R_DrawColumnLow as fn(&mut GameState));
        g.r_main.colfunc = g.r_main.basecolfunc;
        g.r_main.fuzzcolfunc = Some(R_DrawFuzzColumnLow as fn(&mut GameState));
        g.r_main.transcolfunc = Some(R_DrawTranslatedColumnLow as fn(&mut GameState));
        g.r_main.spanfunc = Some(R_DrawSpanLow as fn(&mut GameState));
    }
    { let __a0 = g.r_draw.scaledviewwidth; let __a1 = g.r_draw.viewheight; R_InitBuffer(g, __a0, __a1); };
    R_InitTextureMapping(g);
    g.r_things.pspritescale = (FRACUNIT * g.r_draw.viewwidth / SCREENWIDTH) as fixed_t;
    g.r_things.pspriteiscale = (FRACUNIT * SCREENWIDTH / g.r_draw.viewwidth) as fixed_t;
    i = 0 as ::core::ffi::c_int;
    while i < g.r_draw.viewwidth {
        g.r_plane.clipmem[(CLIP_SCREENH + i as isize) as usize] = g.r_draw.viewheight as ::core::ffi::c_short;
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < g.r_draw.viewheight {
        dy = (((i - g.r_draw.viewheight / 2 as ::core::ffi::c_int) << FRACBITS)
            + FRACUNIT / 2 as ::core::ffi::c_int) as fixed_t;
        dy = (dy as ::core::ffi::c_int).wrapping_abs() as fixed_t;
        g.r_plane.yslope[i as usize] = FixedDiv(
            ((g.r_draw.viewwidth as fixed_t) << g.r_main.detailshift) / 2 as fixed_t * FRACUNIT,
            dy,
        );
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < g.r_draw.viewwidth {
        cosadj = (g.tables.finesine[2048 + ((g.r_main.xtoviewangle[i as usize] >> ANGLETOFINESHIFT)) as usize]
                as ::core::ffi::c_int).wrapping_abs() as fixed_t;
        g.r_plane.distscale[i as usize] = FixedDiv(FRACUNIT, cosadj);
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < LIGHTLEVELS {
        startmap =
            (LIGHTLEVELS - 1 as ::core::ffi::c_int - i) * 2 as ::core::ffi::c_int * NUMCOLORMAPS
                / LIGHTLEVELS;
        j = 0 as ::core::ffi::c_int;
        while j < MAXLIGHTSCALE {
            level = startmap - j * SCREENWIDTH / (g.r_draw.viewwidth << g.r_main.detailshift) / DISTMAP;
            if level < 0 as ::core::ffi::c_int {
                level = 0 as ::core::ffi::c_int;
            }
            if level >= NUMCOLORMAPS {
                level = NUMCOLORMAPS - 1 as ::core::ffi::c_int;
            }
            g.r_main.scalelight[i as usize][j as usize] = (level * 256 as ::core::ffi::c_int) as usize;
            j += 1;
        }
        i += 1;
    }
}
pub fn R_Init(g: &mut GameState) {
    R_InitData(g);
    ::std::print!(".");
    R_InitPointToAngle();
    ::std::print!(".");
    R_InitTables();
    ::std::print!(".");
    { let __a0 = g.m_menu.screenblocks; let __a1 = g.m_menu.detailLevel; R_SetViewSize(g, __a0, __a1); };
    R_InitPlanes();
    ::std::print!(".");
    R_InitLightTables(g);
    ::std::print!(".");
    R_InitSkyMap(g);
    R_InitTranslationTables(g);
    ::std::print!(".");
    g.r_main.framecount = 0 as ::core::ffi::c_int;
}
pub fn R_PointInSubsector(g: &mut GameState, mut x: fixed_t, mut y: fixed_t) -> SubsectorRef {
    if g.p_setup.numnodes == 0 {
        return SubsectorRef(0);
    }
    let mut nodenum: ::core::ffi::c_int = g.p_setup.numnodes - 1 as ::core::ffi::c_int;
    while nodenum & NF_SUBSECTOR == 0 {
        // SAFETY: the node comes from the level's node array
        let (side, child) = unsafe {
            let node = (g.p_setup.nodes.as_ptr() as *mut node_t).offset(nodenum as isize);
            let side = R_PointOnSide(x, y, node);
            (side, (*node).children[side as usize] as ::core::ffi::c_int)
        };
        let _ = side;
        nodenum = child;
    }
    SubsectorRef((nodenum & !NF_SUBSECTOR) as i64)
}
pub unsafe fn R_SetupFrame(g: &mut GameState, mut player: *mut player_t) {
    let mut i: ::core::ffi::c_int = 0;
    g.r_main.viewplayer = player;
    g.r_main.viewx = (*(*player).mo.ptr(&g.p_tick)).x;
    g.r_main.viewy = (*(*player).mo.ptr(&g.p_tick)).y;
    g.r_main.viewangle = (*(*player).mo.ptr(&g.p_tick))
        .angle
        .wrapping_add(g.r_main.viewangleoffset as angle_t);
    g.r_main.extralight = (*player).extralight;
    g.r_main.viewz = (*player).viewz;
    g.r_main.viewsin = g.tables.finesine[(g.r_main.viewangle >> ANGLETOFINESHIFT) as usize];
    g.r_main.viewcos = g.tables.finesine[2048 + ((g.r_main.viewangle >> ANGLETOFINESHIFT)) as usize];
    g.r_main.sscount = 0 as ::core::ffi::c_int;
    if (*player).fixedcolormap != 0 {
        g.r_main.fixedcolormap = ((*player).fixedcolormap * 256 as ::core::ffi::c_int) as usize;
        i = 0 as ::core::ffi::c_int;
        while i < MAXLIGHTSCALE {
            g.r_main.scalelightfixed[i as usize] = g.r_main.fixedcolormap;
            i += 1;
        }
        g.r_segs.walllights = g.r_main.scalelightfixed;
    } else {
        g.r_main.fixedcolormap = CM_NULL;
    }
    g.r_main.framecount += 1;
    g.r_main.validcount += 1;
}
pub unsafe fn R_RenderPlayerView(g: &mut GameState, mut player: *mut player_t) {
    R_SetupFrame(g, player);
    R_ClearClipSegs(g);
    R_ClearDrawSegs(g);
    R_ClearPlanes(g);
    R_ClearSprites(g);
    NetUpdate(g);
    { let __a0 = g.p_setup.numnodes - 1 as ::core::ffi::c_int; R_RenderBSPNode(g, __a0); };
    NetUpdate(g);
    R_DrawPlanes(g);
    NetUpdate(g);
    R_DrawMasked(g);
    NetUpdate(g);
}

pub struct RMainState {
    pub viewangleoffset: ::core::ffi::c_int,
    pub fixedcolormap: usize,
    pub centerx: ::core::ffi::c_int,
    pub centery: ::core::ffi::c_int,
    pub centerxfrac: fixed_t,
    pub centeryfrac: fixed_t,
    pub projection: fixed_t,
    pub framecount: ::core::ffi::c_int,
    pub sscount: ::core::ffi::c_int,
    pub linecount: ::core::ffi::c_int,
    pub loopcount: ::core::ffi::c_int,
    pub viewx: fixed_t,
    pub viewy: fixed_t,
    pub viewz: fixed_t,
    pub viewangle: angle_t,
    pub viewcos: fixed_t,
    pub viewsin: fixed_t,
    pub viewplayer: *mut player_t,
    pub detailshift: ::core::ffi::c_int,
    pub clipangle: angle_t,
    pub viewangletox: [::core::ffi::c_int; 4096],
    pub xtoviewangle: [angle_t; 321],
    pub scalelight: [[usize; 48]; 16],
    pub scalelightfixed: [usize; 48],
    pub zlight: [[usize; 128]; 16],
    pub extralight: ::core::ffi::c_int,
    pub colfunc: Option<fn(&mut GameState)>,
    pub basecolfunc: Option<fn(&mut GameState)>,
    pub fuzzcolfunc: Option<fn(&mut GameState)>,
    pub transcolfunc: Option<fn(&mut GameState)>,
    pub spanfunc: Option<fn(&mut GameState)>,
    pub setsizeneeded: boolean,
    pub setblocks: ::core::ffi::c_int,
    pub setdetail: ::core::ffi::c_int,
    pub validcount: ::core::ffi::c_int,
}
impl RMainState {
    pub const fn new() -> Self {
        Self {
            viewangleoffset: 0,
            fixedcolormap: CM_NULL,
            centerx: 0,
            centery: 0,
            centerxfrac: 0,
            centeryfrac: 0,
            projection: 0,
            framecount: 0,
            sscount: 0,
            linecount: 0,
            loopcount: 0,
            viewx: 0,
            viewy: 0,
            viewz: 0,
            viewangle: 0,
            viewcos: 0,
            viewsin: 0,
            viewplayer: ::core::ptr::null::<player_t>() as *mut player_t,
            detailshift: 0,
            clipangle: 0,
            viewangletox: [0; 4096],
            xtoviewangle: [0; 321],
            scalelight: [[0; 48]; 16],
            scalelightfixed: [0; 48],
            zlight: [[0; 128]; 16],
            extralight: 0,
            colfunc: None,
            basecolfunc: None,
            fuzzcolfunc: None,
            transcolfunc: None,
            spanfunc: None,
            setsizeneeded: 0,
            setblocks: 0,
            setdetail: 0,
            validcount: 1 as ::core::ffi::c_int,
        }
    }
}
