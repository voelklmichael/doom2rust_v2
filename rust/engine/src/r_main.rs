//! Renderer setup, view transform and frame driver (C: r_main.c).
use crate::d_loop::net_update;
use crate::game::GameState;
use crate::p_setup::Level;
use crate::r_bsp::{clear_clip_segs, clear_draw_segs, render_bsp_node};
use crate::r_data::r_init_data;
use crate::r_draw::ColumnStyle;
use crate::r_draw::{init_buffer, init_translation_tables, CM_NULL};
use crate::r_plane::{clear_planes, draw_planes, init_planes, CLIP_SCREENH};
use crate::r_sky::init_sky_map;
use crate::r_things::{clear_sprites, draw_masked};
use crate::renderer::{scene, Scene};
use crate::tables::slope_div;
use crate::types::SegRef;
use crate::types::SubsectorRef;
use crate::types::{
    Angle, Fixed, Node, ANG180, ANG270, ANG90, ANGLETOFINESHIFT, FINEANGLES, FRACBITS, FRACUNIT,
    LIGHTLEVELS, LIGHTSCALESHIFT, LIGHTZSHIFT, MAXLIGHTSCALE, MAXLIGHTZ, NF_SUBSECTOR,
    SCREENHEIGHT, SCREENWIDTH,
};
pub fn point_on_side(x: Fixed, y: Fixed, node: &Node) -> i32 {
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
/// Angle of the vector `(x, y)`.
fn vector_angle(mut x: Fixed, mut y: Fixed) -> Angle {
    if x == Fixed(0) && y == Fixed(0) {
        return Angle(0);
    }
    if x >= Fixed(0) {
        if y >= Fixed(0) {
            if x > y {
                crate::tables::TANTOANGLE[slope_div(y.0 as u32, x.0 as u32) as usize]
            } else {
                ANG90.wrapping_sub(Angle(1)).wrapping_sub(
                    crate::tables::TANTOANGLE[slope_div(x.0 as u32, y.0 as u32) as usize],
                )
            }
        } else {
            y = -y;
            if x > y {
                crate::tables::TANTOANGLE[slope_div(y.0 as u32, x.0 as u32) as usize].wrapping_neg()
            } else {
                ANG270.wrapping_add(
                    crate::tables::TANTOANGLE[slope_div(x.0 as u32, y.0 as u32) as usize],
                )
            }
        }
    } else {
        x = -x;
        if y >= Fixed(0) {
            if x > y {
                ANG180.wrapping_sub(Angle(1)).wrapping_sub(
                    crate::tables::TANTOANGLE[slope_div(y.0 as u32, x.0 as u32) as usize],
                )
            } else {
                (ANG90).wrapping_add(
                    crate::tables::TANTOANGLE[slope_div(x.0 as u32, y.0 as u32) as usize],
                )
            }
        } else {
            y = -y;
            if x > y {
                ANG180.wrapping_add(
                    crate::tables::TANTOANGLE[slope_div(y.0 as u32, x.0 as u32) as usize],
                )
            } else {
                ANG270.wrapping_sub(Angle(1)).wrapping_sub(
                    crate::tables::TANTOANGLE[slope_div(x.0 as u32, y.0 as u32) as usize],
                )
            }
        }
    }
}
/// Angle from `(x1, y1)` to `(x2, y2)`.
pub fn point_to_angle2(x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed) -> Angle {
    vector_angle(x2 - x1, y2 - y1)
}
pub fn init_point_to_angle() {}
pub fn scale_from_global_angle(
    s: &Scene,
    visangle: Angle,
    normalangle: Angle,
    distance: Fixed,
) -> Fixed {
    let mut scale: Fixed;

    let anglea: Angle = (ANG90).wrapping_add(visangle.wrapping_sub(s.view.main.viewangle));
    let angleb: Angle = (ANG90).wrapping_add(visangle.wrapping_sub(normalangle));
    let sinea: Fixed = anglea.sin();
    let sineb: Fixed = angleb.sin();
    let num: Fixed = (s.view.main.projection * sineb) << s.view.main.detailshift;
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
pub fn init_tables() {}
pub fn init_texture_mapping(
    main: &mut crate::r_main::ViewState,
    draw: &mut crate::r_draw::DrawState,
) {
    let mut i: i32;

    let focallength: Fixed =
        main.centerxfrac / crate::tables::FINETANGENT[(FINEANGLES / 4 + FIELDOFVIEW / 2) as usize];
    for i in 0..FINEANGLES / 2 {
        let mut t: i32;
        if crate::tables::FINETANGENT[i as usize] > FRACUNIT * 2 {
            t = -1;
        } else if crate::tables::FINETANGENT[i as usize] < -FRACUNIT * 2 {
            t = draw.viewwidth + 1;
        } else {
            t = (crate::tables::FINETANGENT[i as usize] * focallength).0;
            t = (main.centerxfrac - Fixed(t) + FRACUNIT - Fixed(1)) >> FRACBITS;
            if t < -1 {
                t = -1;
            } else if t > draw.viewwidth + 1 {
                t = draw.viewwidth + 1;
            }
        }
        main.viewangletox[i as usize] = t;
    }
    for x in 0..=draw.viewwidth {
        i = 0;
        while main.viewangletox[i as usize] > x {
            i += 1;
        }
        main.xtoviewangle[x as usize] = Angle((i << ANGLETOFINESHIFT) as u32).wrapping_sub(ANG90);
    }
    for i in 0..FINEANGLES / 2 {
        if main.viewangletox[i as usize] == -1 {
            main.viewangletox[i as usize] = 0;
        } else if main.viewangletox[i as usize] == draw.viewwidth + 1 {
            main.viewangletox[i as usize] = draw.viewwidth;
        }
    }
    main.clipangle = main.xtoviewangle[0_usize];
}
pub fn init_light_tables(main: &mut crate::r_main::ViewState) {
    for i in 0..LIGHTLEVELS {
        let startmap: i32 = (LIGHTLEVELS - 1 - i) * 2 * NUMCOLORMAPS / LIGHTLEVELS;
        for j in 0..MAXLIGHTZ {
            let mut scale: i32 = ((SCREENWIDTH / 2 * FRACUNIT) / Fixed((j + 1) << LIGHTZSHIFT)).0;
            scale >>= LIGHTSCALESHIFT;
            let mut level: i32 = startmap - scale / DISTMAP;
            if level < 0 {
                level = 0;
            }
            if level >= NUMCOLORMAPS {
                level = NUMCOLORMAPS - 1;
            }
            main.zlight[i as usize][j as usize] = (level * 256) as usize;
        }
    }
}
pub fn set_view_size(main: &mut crate::r_main::ViewState, blocks: i32, detail: i32) {
    main.setsizeneeded = true;
    main.setblocks = blocks;
    main.setdetail = detail;
}
pub fn execute_set_view_size(g: &mut GameState) {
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
    g.renderer.main.column_style = ColumnStyle::Normal;
    init_buffer(
        g,
        g.renderer.draw.scaledviewwidth,
        g.renderer.draw.viewheight,
    );
    init_texture_mapping(&mut g.renderer.main, &mut g.renderer.draw);
    g.renderer.things.pspritescale = FRACUNIT * g.renderer.draw.viewwidth / SCREENWIDTH;
    g.renderer.things.pspriteiscale = FRACUNIT * SCREENWIDTH / g.renderer.draw.viewwidth;
    for i in 0..g.renderer.draw.viewwidth {
        g.renderer.plane.clipmem[(CLIP_SCREENH + i as isize) as usize] =
            g.renderer.draw.viewheight as i16;
    }
    for i in 0..g.renderer.draw.viewheight {
        let mut dy: Fixed = Fixed((i - g.renderer.draw.viewheight / 2) << FRACBITS) + FRACUNIT / 2;
        dy = Fixed(dy.0.wrapping_abs());
        g.renderer.plane.yslope[i as usize] =
            ((Fixed(g.renderer.draw.viewwidth) << g.renderer.main.detailshift) / 2 * FRACUNIT.0)
                / dy;
    }
    for i in 0..g.renderer.draw.viewwidth {
        let cosadj: Fixed = Fixed(
            (crate::tables::FINESINE
                [2048 + (g.renderer.main.xtoviewangle[i as usize] >> ANGLETOFINESHIFT) as usize]
                .wrapping_abs())
            .0,
        );
        g.renderer.plane.distscale[i as usize] = FRACUNIT / cosadj;
    }
    for i in 0..LIGHTLEVELS {
        let startmap: i32 = (LIGHTLEVELS - 1 - i) * 2 * NUMCOLORMAPS / LIGHTLEVELS;
        for j in 0..MAXLIGHTSCALE {
            let mut level: i32 = startmap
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
pub fn r_init(g: &mut GameState) {
    r_init_data(g);
    host_print!(g, ".");
    init_point_to_angle();
    host_print!(g, ".");
    init_tables();
    host_print!(g, ".");
    set_view_size(
        &mut g.renderer.main,
        g.ui.menu.screenblocks,
        g.ui.menu.detail_level,
    );
    init_planes();
    host_print!(g, ".");
    init_light_tables(&mut g.renderer.main);
    host_print!(g, ".");
    init_sky_map(&mut g.renderer.sky);
    init_translation_tables(&mut g.renderer.draw);
    host_print!(g, ".");
    g.renderer.main.framecount = 0;
}
pub fn setup_frame(s: &mut Scene, player_num: usize) {
    let player = s.roster.players[player_num];
    s.view.main.viewplayer = player_num;
    s.view.main.viewx = s.thinkers.mobj(player.mo).x;
    s.view.main.viewy = s.thinkers.mobj(player.mo).y;
    s.view.main.viewangle = s
        .thinkers
        .mobj(player.mo)
        .angle
        .wrapping_add(Angle(VIEWANGLEOFFSET as u32));
    s.view.main.extralight = player.extralight;
    s.view.main.viewz = player.viewz;
    s.view.main.viewsin = Fixed(s.view.main.viewangle.sin().0);
    s.view.main.viewcos = Fixed(s.view.main.viewangle.cos().0);
    s.view.main.sscount = 0;
    if player.fixedcolormap != 0 {
        s.view.main.fixedcolormap = (player.fixedcolormap * 256) as usize;
        for i in 0..MAXLIGHTSCALE {
            s.view.main.scalelightfixed[i as usize] = s.view.main.fixedcolormap;
        }
    } else {
        s.view.main.fixedcolormap = CM_NULL;
    }
    s.view.main.framecount += 1;
    s.level.validcount += 1;
}
pub fn render_player_view(g: &mut GameState, player: usize) {
    setup_frame(&mut scene(g), player);
    clear_clip_segs(&mut scene(g));
    clear_draw_segs(&mut scene(g));
    clear_planes(&mut scene(g));
    clear_sprites(&mut scene(g));
    net_update(g);
    {
        let bspnum = g.world.level.numnodes.wrapping_sub(1);
        render_bsp_node(&mut scene(g), bspnum);
    }
    net_update(g);
    draw_planes(&mut scene(g));
    net_update(g);
    draw_masked(&mut scene(g));
    net_update(g);
}

pub struct ViewState {
    /// How the next columns are drawn.
    pub column_style: ColumnStyle,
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
    pub setsizeneeded: bool,
    pub setblocks: i32,
    pub setdetail: i32,
}
impl ViewState {
    pub const fn new() -> Self {
        Self {
            column_style: ColumnStyle::Normal,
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
            setsizeneeded: false,
            setblocks: 0,
            setdetail: 0,
        }
    }
}

pub const VIEWANGLEOFFSET: i32 = 0;

pub const SLOPEBITS: i32 = 11;
pub const DBITS: i32 = FRACBITS - SLOPEBITS;
pub const FIELDOFVIEW: i32 = 2048;
pub const DISTMAP: i32 = 2;
pub const NUMCOLORMAPS: i32 = 32;

impl Level {
    pub fn point_on_seg_side(&self, x: Fixed, y: Fixed, line: SegRef) -> i32 {
        let lx: Fixed = line.get(self).v1.get(self).x;
        let ly: Fixed = line.get(self).v1.get(self).y;
        let ldx: Fixed = line.get(self).v2.get(self).x - lx;
        let ldy: Fixed = line.get(self).v2.get(self).y - ly;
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
    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> SubsectorRef {
        if self.numnodes == 0 {
            return SubsectorRef(0);
        }
        let mut nodenum = self.numnodes - 1;
        while nodenum & NF_SUBSECTOR == 0 {
            let node = &self.nodes[nodenum];
            let side = point_on_side(x, y, node);
            nodenum = node.children[side as usize];
        }
        SubsectorRef(nodenum & !NF_SUBSECTOR)
    }
}

impl ViewState {
    /// Angle from the view point to `(x, y)`.
    pub fn point_to_angle(&self, x: Fixed, y: Fixed) -> Angle {
        vector_angle(x - self.viewx, y - self.viewy)
    }
    pub fn point_to_dist(&self, x: Fixed, y: Fixed) -> Fixed {
        let mut dx: Fixed = (x - self.viewx).wrapping_abs();
        let mut dy: Fixed = (y - self.viewy).wrapping_abs();
        if dy > dx {
            core::mem::swap(&mut dx, &mut dy);
        }
        let frac: Fixed = if dx != Fixed(0) { dy / dx } else { Fixed(0) };
        let angle: Angle = crate::tables::TANTOANGLE[(frac >> DBITS) as usize].wrapping_add(ANG90);
        let dist: Fixed = dx / angle.sin();
        dist
    }
}
