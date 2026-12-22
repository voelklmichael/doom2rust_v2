//! Renderer setup, view transform and frame driver (C: r_main.c).
use crate::d_loop::NetUpdate;
use crate::game::GameState;
use crate::p_setup::PSetupState;
use crate::r_bsp::{R_ClearClipSegs, R_ClearDrawSegs, R_RenderBSPNode};
use crate::r_data::R_InitData;
use crate::r_draw::{
    R_DrawColumn, R_DrawColumnLow, R_DrawFuzzColumn, R_DrawFuzzColumnLow, R_DrawSpan,
    R_DrawSpanLow, R_DrawTranslatedColumn, R_DrawTranslatedColumnLow, R_InitBuffer,
    R_InitTranslationTables, CM_NULL,
};
use crate::r_plane::{R_ClearPlanes, R_DrawPlanes, R_InitPlanes, CLIP_SCREENH};
use crate::r_sky::R_InitSkyMap;
use crate::r_things::{R_ClearSprites, R_DrawMasked};
use crate::tables::SlopeDiv;
use crate::types::SegRef;
use crate::types::SubsectorRef;
use crate::types::{
    node_t, Angle, Fixed, ANG180, ANG270, ANG90, ANGLETOFINESHIFT, DBITS, DISTMAP, FIELDOFVIEW,
    FINEANGLES, FRACBITS, FRACUNIT, LIGHTLEVELS, LIGHTSCALESHIFT, LIGHTZSHIFT, MAXLIGHTSCALE,
    MAXLIGHTZ, NF_SUBSECTOR, NUMCOLORMAPS, SCREENHEIGHT, SCREENWIDTH,
};
pub fn R_PointOnSide(x: Fixed, y: Fixed, node: &node_t) -> i32 {
    if node.dx == Fixed(0) {
        if x <= node.x {
            return (node.dy > Fixed(0)) as i32;
        }
        return (node.dy < Fixed(0)) as i32;
    }
    if node.dy == Fixed(0) {
        if y <= node.y {
            return (node.dx < Fixed(0)) as i32;
        }
        return (node.dx > Fixed(0)) as i32;
    }
    let dx: Fixed = x - node.x;
    let dy: Fixed = y - node.y;
    if (node.dy ^ node.dx ^ dx ^ dy).0 as u32 & 0x80000000_u32 != 0 {
        if (node.dy ^ dx).0 as u32 & 0x80000000_u32 != 0 {
            return 1;
        }
        return 0;
    }
    let left: Fixed = Fixed(node.dy >> FRACBITS) * dx;
    let right: Fixed = dy * Fixed(node.dx >> FRACBITS);
    if right < left {
        return 0;
    }
    1
}
pub fn R_PointOnSegSide(ps: &PSetupState, x: Fixed, y: Fixed, line: SegRef) -> i32 {
    let lx: Fixed = line.get(ps).v1.get(ps).x;
    let ly: Fixed = line.get(ps).v1.get(ps).y;
    let ldx: Fixed = line.get(ps).v2.get(ps).x - lx;
    let ldy: Fixed = line.get(ps).v2.get(ps).y - ly;
    if ldx == Fixed(0) {
        if x <= lx {
            return (ldy > Fixed(0)) as i32;
        }
        return (ldy < Fixed(0)) as i32;
    }
    if ldy == Fixed(0) {
        if y <= ly {
            return (ldx < Fixed(0)) as i32;
        }
        return (ldx > Fixed(0)) as i32;
    }
    let dx: Fixed = x - lx;
    let dy: Fixed = y - ly;
    if (ldy ^ ldx ^ dx ^ dy).0 as u32 & 0x80000000_u32 != 0 {
        if (ldy ^ dx).0 as u32 & 0x80000000_u32 != 0 {
            return 1;
        }
        return 0;
    }
    let left: Fixed = Fixed(ldy >> FRACBITS) * dx;
    let right: Fixed = dy * Fixed(ldx >> FRACBITS);
    if right < left {
        return 0;
    }
    1
}
/// Angle from the view point to `(x, y)`.
pub fn R_PointToAngle(view: &RMainState, x: Fixed, y: Fixed) -> Angle {
    vector_angle(x - view.viewx, y - view.viewy)
}
/// Angle of the vector `(x, y)`.
fn vector_angle(mut x: Fixed, mut y: Fixed) -> Angle {
    if x == Fixed(0) && y == Fixed(0) {
        return Angle(0);
    }
    if x >= Fixed(0) {
        if y >= Fixed(0) {
            if x > y {
                crate::tables::TANTOANGLE[SlopeDiv(y.0 as u32, x.0 as u32) as usize]
            } else {
                ANG90.wrapping_sub(Angle(1)).wrapping_sub(
                    crate::tables::TANTOANGLE[SlopeDiv(x.0 as u32, y.0 as u32) as usize],
                )
            }
        } else {
            y = -y;
            if x > y {
                crate::tables::TANTOANGLE[SlopeDiv(y.0 as u32, x.0 as u32) as usize].wrapping_neg()
            } else {
                ANG270.wrapping_add(
                    crate::tables::TANTOANGLE[SlopeDiv(x.0 as u32, y.0 as u32) as usize],
                )
            }
        }
    } else {
        x = -x;
        if y >= Fixed(0) {
            if x > y {
                ANG180.wrapping_sub(Angle(1)).wrapping_sub(
                    crate::tables::TANTOANGLE[SlopeDiv(y.0 as u32, x.0 as u32) as usize],
                )
            } else {
                (ANG90).wrapping_add(
                    crate::tables::TANTOANGLE[SlopeDiv(x.0 as u32, y.0 as u32) as usize],
                )
            }
        } else {
            y = -y;
            if x > y {
                ANG180.wrapping_add(
                    crate::tables::TANTOANGLE[SlopeDiv(y.0 as u32, x.0 as u32) as usize],
                )
            } else {
                ANG270.wrapping_sub(Angle(1)).wrapping_sub(
                    crate::tables::TANTOANGLE[SlopeDiv(x.0 as u32, y.0 as u32) as usize],
                )
            }
        }
    }
}
/// Angle from `(x1, y1)` to `(x2, y2)`.
pub fn R_PointToAngle2(x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed) -> Angle {
    vector_angle(x2 - x1, y2 - y1)
}
pub fn R_PointToDist(view: &RMainState, x: Fixed, y: Fixed) -> Fixed {
    let mut dx: Fixed;
    let mut dy: Fixed;
    let temp: Fixed;

    dx = (x - view.viewx).wrapping_abs();
    dy = (y - view.viewy).wrapping_abs();
    if dy > dx {
        temp = dx;
        dx = dy;
        dy = temp;
    }
    let frac: Fixed = if dx != Fixed(0) { dy / dx } else { Fixed(0) };
    let angle: Angle = crate::tables::TANTOANGLE[(frac >> DBITS) as usize].wrapping_add(ANG90);
    let dist: Fixed = dx / angle.sin();
    dist
}
pub fn R_InitPointToAngle() {}
pub fn R_ScaleFromGlobalAngle(
    g: &GameState,
    visangle: Angle,
    normalangle: Angle,
    distance: Fixed,
) -> Fixed {
    let mut scale: Fixed;

    let anglea: Angle = (ANG90).wrapping_add(visangle.wrapping_sub(g.renderer.main.viewangle));
    let angleb: Angle = (ANG90).wrapping_add(visangle.wrapping_sub(normalangle));
    let sinea: Fixed = anglea.sin();
    let sineb: Fixed = angleb.sin();
    let num: Fixed = (g.renderer.main.projection * sineb) << g.renderer.main.detailshift;
    let den: i32 = (distance * sinea).0;
    if den > num >> 16 {
        scale = num / Fixed(den);
        if scale > 64 * FRACUNIT {
            scale = 64 * FRACUNIT;
        } else if scale < Fixed(256) {
            scale = Fixed(256);
        }
    } else {
        scale = 64 * FRACUNIT;
    }
    scale
}
pub fn R_InitTables() {}
pub fn R_InitTextureMapping(g: &mut GameState) {
    let mut i: i32;
    let mut x: i32;
    let mut t: i32;

    let focallength: Fixed = g.renderer.main.centerxfrac
        / crate::tables::FINETANGENT[(FINEANGLES / 4 + FIELDOFVIEW / 2) as usize];
    for i in 0..FINEANGLES / 2 {
        if crate::tables::FINETANGENT[i as usize] > FRACUNIT * 2 {
            t = -1;
        } else if crate::tables::FINETANGENT[i as usize] < -FRACUNIT * 2 {
            t = g.renderer.draw.viewwidth + 1;
        } else {
            t = (crate::tables::FINETANGENT[i as usize] * focallength).0;
            t = (g.renderer.main.centerxfrac - Fixed(t) + FRACUNIT - Fixed(1)) >> FRACBITS;
            if t < -1 {
                t = -1;
            } else if t > g.renderer.draw.viewwidth + 1 {
                t = g.renderer.draw.viewwidth + 1;
            }
        }
        g.renderer.main.viewangletox[i as usize] = t;
    }
    x = 0;
    while x <= g.renderer.draw.viewwidth {
        i = 0;
        while g.renderer.main.viewangletox[i as usize] > x {
            i += 1;
        }
        g.renderer.main.xtoviewangle[x as usize] =
            Angle((i << ANGLETOFINESHIFT) as u32).wrapping_sub(ANG90);
        x += 1;
    }
    for i in 0..FINEANGLES / 2 {
        if g.renderer.main.viewangletox[i as usize] == -1 {
            g.renderer.main.viewangletox[i as usize] = 0;
        } else if g.renderer.main.viewangletox[i as usize] == g.renderer.draw.viewwidth + 1 {
            g.renderer.main.viewangletox[i as usize] = g.renderer.draw.viewwidth;
        }
    }
    g.renderer.main.clipangle = g.renderer.main.xtoviewangle[0_usize];
}
pub fn R_InitLightTables(g: &mut GameState) {
    let mut level: i32;
    let mut startmap: i32;
    let mut scale: i32;
    for i in 0..LIGHTLEVELS {
        startmap = (LIGHTLEVELS - 1 - i) * 2 * NUMCOLORMAPS / LIGHTLEVELS;
        for j in 0..MAXLIGHTZ {
            scale = ((SCREENWIDTH / 2 * FRACUNIT) / Fixed((j + 1) << LIGHTZSHIFT)).0;
            scale >>= LIGHTSCALESHIFT;
            level = startmap - scale / DISTMAP;
            if level < 0 {
                level = 0;
            }
            if level >= NUMCOLORMAPS {
                level = NUMCOLORMAPS - 1;
            }
            g.renderer.main.zlight[i as usize][j as usize] = (level * 256) as usize;
        }
    }
}
pub fn R_SetViewSize(g: &mut GameState, blocks: i32, detail: i32) {
    g.renderer.main.setsizeneeded = true;
    g.renderer.main.setblocks = blocks;
    g.renderer.main.setdetail = detail;
}
pub fn R_ExecuteSetViewSize(g: &mut GameState) {
    let mut cosadj: Fixed;
    let mut dy: Fixed;
    let mut level: i32;
    let mut startmap: i32;
    g.renderer.main.setsizeneeded = false;
    if g.renderer.main.setblocks == 11 {
        g.renderer.draw.scaledviewwidth = SCREENWIDTH;
        g.renderer.draw.viewheight = SCREENHEIGHT;
    } else {
        g.renderer.draw.scaledviewwidth = g.renderer.main.setblocks * 32;
        g.renderer.draw.viewheight = (g.renderer.main.setblocks * 168 / 10) & !7;
    }
    g.renderer.main.detailshift = g.renderer.main.setdetail;
    g.renderer.draw.viewwidth = g.renderer.draw.scaledviewwidth >> g.renderer.main.detailshift;
    g.renderer.main.centery = g.renderer.draw.viewheight / 2;
    g.renderer.main.centerx = g.renderer.draw.viewwidth / 2;
    g.renderer.main.centerxfrac = Fixed(g.renderer.main.centerx << FRACBITS);
    g.renderer.main.centeryfrac = Fixed(g.renderer.main.centery << FRACBITS);
    g.renderer.main.projection = g.renderer.main.centerxfrac;
    if g.renderer.main.detailshift == 0 {
        g.renderer.main.basecolfunc = Some(R_DrawColumn as fn(&mut GameState));
        g.renderer.main.colfunc = g.renderer.main.basecolfunc;
        g.renderer.main.fuzzcolfunc = Some(R_DrawFuzzColumn as fn(&mut GameState));
        g.renderer.main.transcolfunc = Some(R_DrawTranslatedColumn as fn(&mut GameState));
        g.renderer.main.spanfunc = Some(R_DrawSpan as fn(&mut GameState));
    } else {
        g.renderer.main.basecolfunc = Some(R_DrawColumnLow as fn(&mut GameState));
        g.renderer.main.colfunc = g.renderer.main.basecolfunc;
        g.renderer.main.fuzzcolfunc = Some(R_DrawFuzzColumnLow as fn(&mut GameState));
        g.renderer.main.transcolfunc = Some(R_DrawTranslatedColumnLow as fn(&mut GameState));
        g.renderer.main.spanfunc = Some(R_DrawSpanLow as fn(&mut GameState));
    }
    {
        let __a0 = g.renderer.draw.scaledviewwidth;
        let __a1 = g.renderer.draw.viewheight;
        R_InitBuffer(g, __a0, __a1);
    };
    R_InitTextureMapping(g);
    g.renderer.things.pspritescale = FRACUNIT * g.renderer.draw.viewwidth / SCREENWIDTH;
    g.renderer.things.pspriteiscale = FRACUNIT * SCREENWIDTH / g.renderer.draw.viewwidth;
    for i in 0..g.renderer.draw.viewwidth {
        g.renderer.plane.clipmem[(CLIP_SCREENH + i as isize) as usize] =
            g.renderer.draw.viewheight as i16;
    }
    for i in 0..g.renderer.draw.viewheight {
        dy = Fixed((i - g.renderer.draw.viewheight / 2) << FRACBITS) + FRACUNIT / 2;
        dy = Fixed(dy.0.wrapping_abs());
        g.renderer.plane.yslope[i as usize] =
            ((Fixed(g.renderer.draw.viewwidth) << g.renderer.main.detailshift) / 2 * FRACUNIT.0)
                / dy;
    }
    for i in 0..g.renderer.draw.viewwidth {
        cosadj = Fixed(
            (crate::tables::FINESINE
                [2048 + (g.renderer.main.xtoviewangle[i as usize] >> ANGLETOFINESHIFT) as usize]
                .wrapping_abs())
            .0,
        );
        g.renderer.plane.distscale[i as usize] = FRACUNIT / cosadj;
    }
    for i in 0..LIGHTLEVELS {
        startmap = (LIGHTLEVELS - 1 - i) * 2 * NUMCOLORMAPS / LIGHTLEVELS;
        for j in 0..MAXLIGHTSCALE {
            level = startmap
                - j * SCREENWIDTH
                    / (g.renderer.draw.viewwidth << g.renderer.main.detailshift)
                    / DISTMAP;
            if level < 0 {
                level = 0;
            }
            if level >= NUMCOLORMAPS {
                level = NUMCOLORMAPS - 1;
            }
            g.renderer.main.scalelight[i as usize][j as usize] = (level * 256) as usize;
        }
    }
}
pub fn R_Init(g: &mut GameState) {
    R_InitData(g);
    host_print!(g, ".");
    R_InitPointToAngle();
    host_print!(g, ".");
    R_InitTables();
    host_print!(g, ".");
    {
        let __a0 = g.m_menu.screenblocks;
        let __a1 = g.m_menu.detailLevel;
        R_SetViewSize(g, __a0, __a1);
    };
    R_InitPlanes();
    host_print!(g, ".");
    R_InitLightTables(g);
    host_print!(g, ".");
    R_InitSkyMap(g);
    R_InitTranslationTables(g);
    host_print!(g, ".");
    g.renderer.main.framecount = 0;
}
pub fn R_PointInSubsector(level: &PSetupState, x: Fixed, y: Fixed) -> SubsectorRef {
    if level.numnodes == 0 {
        return SubsectorRef(0);
    }
    let mut nodenum: i32 = level.numnodes - 1;
    while nodenum & NF_SUBSECTOR == 0 {
        let node = &level.nodes[nodenum as usize];
        let side = R_PointOnSide(x, y, node);
        nodenum = node.children[side as usize] as i32;
    }
    SubsectorRef((nodenum & !NF_SUBSECTOR) as i64)
}
pub fn R_SetupFrame(g: &mut GameState, player_num: usize) {
    let player = g.g_game.players[player_num];
    g.renderer.main.viewplayer = player_num;
    g.renderer.main.viewx = g.p_tick.mobj(player.mo).x;
    g.renderer.main.viewy = g.p_tick.mobj(player.mo).y;
    g.renderer.main.viewangle = g
        .p_tick
        .mobj(player.mo)
        .angle
        .wrapping_add(Angle(VIEWANGLEOFFSET as u32));
    g.renderer.main.extralight = player.extralight;
    g.renderer.main.viewz = player.viewz;
    g.renderer.main.viewsin = Fixed(g.renderer.main.viewangle.sin().0);
    g.renderer.main.viewcos = Fixed(g.renderer.main.viewangle.cos().0);
    g.renderer.main.sscount = 0;
    if player.fixedcolormap != 0 {
        g.renderer.main.fixedcolormap = (player.fixedcolormap * 256) as usize;
        for i in 0..MAXLIGHTSCALE {
            g.renderer.main.scalelightfixed[i as usize] = g.renderer.main.fixedcolormap;
        }
    } else {
        g.renderer.main.fixedcolormap = CM_NULL;
    }
    g.renderer.main.framecount += 1;
    g.renderer.main.validcount += 1;
}
pub fn R_RenderPlayerView(g: &mut GameState, player: usize) {
    R_SetupFrame(g, player);
    R_ClearClipSegs(g);
    R_ClearDrawSegs(g);
    R_ClearPlanes(g);
    R_ClearSprites(g);
    NetUpdate(g);
    {
        let __a0 = g.p_setup.numnodes - 1;
        R_RenderBSPNode(g, __a0);
    };
    NetUpdate(g);
    R_DrawPlanes(g);
    NetUpdate(g);
    R_DrawMasked(g);
    NetUpdate(g);
}

pub struct RMainState {
    pub fixedcolormap: usize,
    pub centerx: i32,
    pub centery: i32,
    pub centerxfrac: Fixed,
    pub centeryfrac: Fixed,
    pub projection: Fixed,
    pub framecount: i32,
    pub sscount: i32,
    pub viewx: Fixed,
    pub viewy: Fixed,
    pub viewz: Fixed,
    pub viewangle: Angle,
    pub viewcos: Fixed,
    pub viewsin: Fixed,
    pub viewplayer: usize,
    pub detailshift: i32,
    pub clipangle: Angle,
    pub viewangletox: [i32; 4096],
    pub xtoviewangle: [Angle; 321],
    pub scalelight: [[usize; 48]; 16],
    pub scalelightfixed: [usize; 48],
    pub zlight: [[usize; 128]; 16],
    pub extralight: i32,
    pub colfunc: Option<fn(&mut GameState)>,
    pub basecolfunc: Option<fn(&mut GameState)>,
    pub fuzzcolfunc: Option<fn(&mut GameState)>,
    pub transcolfunc: Option<fn(&mut GameState)>,
    pub spanfunc: Option<fn(&mut GameState)>,
    pub setsizeneeded: bool,
    pub setblocks: i32,
    pub setdetail: i32,
    pub validcount: i32,
}
impl RMainState {
    pub const fn new() -> Self {
        Self {
            fixedcolormap: CM_NULL,
            centerx: 0,
            centery: 0,
            centerxfrac: Fixed(0),
            centeryfrac: Fixed(0),
            projection: Fixed(0),
            framecount: 0,
            sscount: 0,
            viewx: Fixed(0),
            viewy: Fixed(0),
            viewz: Fixed(0),
            viewangle: Angle(0),
            viewcos: Fixed(0),
            viewsin: Fixed(0),
            viewplayer: 0,
            detailshift: 0,
            clipangle: Angle(0),
            viewangletox: [0; 4096],
            xtoviewangle: [Angle(0); 321],
            scalelight: [[0; 48]; 16],
            scalelightfixed: [0; 48],
            zlight: [[0; 128]; 16],
            extralight: 0,
            colfunc: None,
            basecolfunc: None,
            fuzzcolfunc: None,
            transcolfunc: None,
            spanfunc: None,
            setsizeneeded: false,
            setblocks: 0,
            setdetail: 0,
            validcount: 1,
        }
    }
}

pub const VIEWANGLEOFFSET: i32 = 0;
