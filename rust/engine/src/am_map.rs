//! Automap: line/thing drawing, panning, zoom and marks (C: am_map.c).
use crate::m_cheat::check_cheat;
use crate::overlay::Overlay;
use crate::prelude::*;
use crate::types::*;
use crate::w_wad::{w_patch, PatchH};

use crate::game::GameState;
use crate::st_stuff::st_responder;
use crate::v_video::v_draw_patch;
pub const THINTRIANGLE_GUY: [Mline; 3] = [
    Mline {
        a: Mpoint {
            x: Fixed((-0.5f64 * R as f64) as i32),
            y: Fixed((-0.7f64 * R as f64) as i32),
        },
        b: Mpoint {
            x: Fixed(1 << FRACBITS),
            y: Fixed(0),
        },
    },
    Mline {
        a: Mpoint {
            x: Fixed(1 << FRACBITS),
            y: Fixed(0),
        },
        b: Mpoint {
            x: Fixed((-0.5f64 * R as f64) as i32),
            y: Fixed((0.7f64 * R as f64) as i32),
        },
    },
    Mline {
        a: Mpoint {
            x: Fixed((-0.5f64 * R as f64) as i32),
            y: Fixed((0.7f64 * R as f64) as i32),
        },
        b: Mpoint {
            x: Fixed((-0.5f64 * R as f64) as i32),
            y: Fixed((-0.7f64 * R as f64) as i32),
        },
    },
];
pub fn activate_new_scale(g: &mut Overlay) {
    g.ui.automap.m_x += g.ui.automap.m_w / 2;
    g.ui.automap.m_y += g.ui.automap.m_h / 2;
    g.ui.automap.m_w = (Fixed(g.ui.automap.f_w) << 16) * g.ui.automap.scale_ftom;
    g.ui.automap.m_h = (Fixed(g.ui.automap.f_h) << 16) * g.ui.automap.scale_ftom;
    g.ui.automap.m_x -= g.ui.automap.m_w / 2;
    g.ui.automap.m_y -= g.ui.automap.m_h / 2;
    g.ui.automap.m_x2 = g.ui.automap.m_x + g.ui.automap.m_w;
    g.ui.automap.m_y2 = g.ui.automap.m_y + g.ui.automap.m_h;
}
pub fn save_scale_and_loc(g: &mut Overlay) {
    g.ui.automap.old_m_x = g.ui.automap.m_x;
    g.ui.automap.old_m_y = g.ui.automap.m_y;
    g.ui.automap.old_m_w = g.ui.automap.m_w;
    g.ui.automap.old_m_h = g.ui.automap.m_h;
}
pub fn restore_scale_and_loc(g: &mut Overlay) {
    g.ui.automap.m_w = g.ui.automap.old_m_w;
    g.ui.automap.m_h = g.ui.automap.old_m_h;
    if g.ui.automap.followplayer == 0 {
        g.ui.automap.m_x = g.ui.automap.old_m_x;
        g.ui.automap.m_y = g.ui.automap.old_m_y;
    } else {
        g.ui.automap.m_x = g
            .world
            .thinkers
            .mobj(g.world.roster.players[g.ui.automap.plr].mo)
            .x
            - g.ui.automap.m_w / 2;
        g.ui.automap.m_y = g
            .world
            .thinkers
            .mobj(g.world.roster.players[g.ui.automap.plr].mo)
            .y
            - g.ui.automap.m_h / 2;
    }
    g.ui.automap.m_x2 = g.ui.automap.m_x + g.ui.automap.m_w;
    g.ui.automap.m_y2 = g.ui.automap.m_y + g.ui.automap.m_h;
    g.ui.automap.scale_mtof = (Fixed(g.ui.automap.f_w) << FRACBITS) / g.ui.automap.m_w;
    g.ui.automap.scale_ftom = FRACUNIT / g.ui.automap.scale_mtof;
}
pub fn add_mark(g: &mut Overlay) {
    g.ui.automap.markpoints[g.ui.automap.markpointnum].x = g.ui.automap.m_x + g.ui.automap.m_w / 2;
    g.ui.automap.markpoints[g.ui.automap.markpointnum].y = g.ui.automap.m_y + g.ui.automap.m_h / 2;
    g.ui.automap.markpointnum = (g.ui.automap.markpointnum + 1) % AM_NUMMARKPOINTS;
}
pub fn find_min_max_boundaries(g: &mut Overlay) {
    g.ui.automap.min_y = Fixed(INT_MAX);
    g.ui.automap.min_x = g.ui.automap.min_y;
    g.ui.automap.max_y = Fixed(-INT_MAX);
    g.ui.automap.max_x = g.ui.automap.max_y;
    for i in 0..g.world.level.numvertexes {
        if g.world.level.vertexes[i].x < g.ui.automap.min_x {
            g.ui.automap.min_x = g.world.level.vertexes[i].x;
        } else if g.world.level.vertexes[i].x > g.ui.automap.max_x {
            g.ui.automap.max_x = g.world.level.vertexes[i].x;
        }
        if g.world.level.vertexes[i].y < g.ui.automap.min_y {
            g.ui.automap.min_y = g.world.level.vertexes[i].y;
        } else if g.world.level.vertexes[i].y > g.ui.automap.max_y {
            g.ui.automap.max_y = g.world.level.vertexes[i].y;
        }
    }
    g.ui.automap.max_w = g.ui.automap.max_x - g.ui.automap.min_x;
    g.ui.automap.max_h = g.ui.automap.max_y - g.ui.automap.min_y;
    g.ui.automap.min_w = 2 * 16 * FRACUNIT;
    g.ui.automap.min_h = 2 * 16 * FRACUNIT;
    let a: Fixed = (Fixed(g.ui.automap.f_w) << FRACBITS) / g.ui.automap.max_w;
    let b: Fixed = (Fixed(g.ui.automap.f_h) << FRACBITS) / g.ui.automap.max_h;
    g.ui.automap.min_scale_mtof = if a < b { a } else { b };
    g.ui.automap.max_scale_mtof = (Fixed(g.ui.automap.f_h) << FRACBITS) / (2 * 16 * FRACUNIT);
}
pub fn change_window_loc(g: &mut Overlay) {
    if g.ui.automap.m_paninc.x != Fixed(0) || g.ui.automap.m_paninc.y != Fixed(0) {
        g.ui.automap.followplayer = 0;
        g.ui.automap.f_oldloc.x = Fixed(INT_MAX);
    }
    g.ui.automap.m_x += g.ui.automap.m_paninc.x;
    g.ui.automap.m_y += g.ui.automap.m_paninc.y;
    if g.ui.automap.m_x + g.ui.automap.m_w / 2 > g.ui.automap.max_x {
        g.ui.automap.m_x = g.ui.automap.max_x - g.ui.automap.m_w / 2;
    } else if (g.ui.automap.m_x + g.ui.automap.m_w / 2) < g.ui.automap.min_x {
        g.ui.automap.m_x = g.ui.automap.min_x - g.ui.automap.m_w / 2;
    }
    if g.ui.automap.m_y + g.ui.automap.m_h / 2 > g.ui.automap.max_y {
        g.ui.automap.m_y = g.ui.automap.max_y - g.ui.automap.m_h / 2;
    } else if (g.ui.automap.m_y + g.ui.automap.m_h / 2) < g.ui.automap.min_y {
        g.ui.automap.m_y = g.ui.automap.min_y - g.ui.automap.m_h / 2;
    }
    g.ui.automap.m_x2 = g.ui.automap.m_x + g.ui.automap.m_w;
    g.ui.automap.m_y2 = g.ui.automap.m_y + g.ui.automap.m_h;
}
pub fn am_init_variables(g: &mut GameState) {
    let st_notify = Event::AutomapEntered;
    g.ui.automap.automapactive = true;
    g.ui.automap.f_oldloc.x = Fixed(INT_MAX);
    g.ui.automap.amclock = 0;
    g.ui.automap.lightlev = 0;
    g.ui.automap.m_paninc.y = Fixed(0);
    g.ui.automap.m_paninc.x = g.ui.automap.m_paninc.y;
    g.ui.automap.ftom_zoommul = FRACUNIT;
    g.ui.automap.mtof_zoommul = FRACUNIT;
    g.ui.automap.m_w = (Fixed(g.ui.automap.f_w) << 16) * g.ui.automap.scale_ftom;
    g.ui.automap.m_h = (Fixed(g.ui.automap.f_h) << 16) * g.ui.automap.scale_ftom;
    if g.world.roster.playeringame[g.rules.consoleplayer] {
        g.ui.automap.plr = g.rules.consoleplayer;
    } else {
        g.ui.automap.plr = 0_usize;
        for pnum in 0..MAXPLAYERS {
            if g.world.roster.playeringame[pnum] {
                g.ui.automap.plr = pnum;
                break;
            }
        }
    }
    g.ui.automap.m_x = g
        .world
        .thinkers
        .mobj(g.world.roster.players[g.ui.automap.plr].mo)
        .x
        - g.ui.automap.m_w / 2;
    g.ui.automap.m_y = g
        .world
        .thinkers
        .mobj(g.world.roster.players[g.ui.automap.plr].mo)
        .y
        - g.ui.automap.m_h / 2;
    change_window_loc(&mut g.overlay());
    g.ui.automap.old_m_x = g.ui.automap.m_x;
    g.ui.automap.old_m_y = g.ui.automap.m_y;
    g.ui.automap.old_m_w = g.ui.automap.m_w;
    g.ui.automap.old_m_h = g.ui.automap.m_h;
    st_responder(g, &st_notify);
}
pub fn load_pics(g: &mut Overlay) {
    for i in 0..10 {
        let namebuf_s: String = ::alloc::format!("AMMNUM{}", i);
        g.ui.automap.marknums[i as usize] = w_patch(&g.w_wad, &namebuf_s);
    }
}
pub fn clear_marks(g: &mut Overlay) {
    for i in 0..AM_NUMMARKPOINTS {
        g.ui.automap.markpoints[i].x = Fixed(-1);
    }
    g.ui.automap.markpointnum = 0;
}
pub fn level_init(g: &mut Overlay) {
    g.ui.automap.leveljuststarted = 0;
    g.ui.automap.f_y = 0;
    g.ui.automap.f_x = g.ui.automap.f_y;
    g.ui.automap.f_w = FINIT_WIDTH;
    g.ui.automap.f_h = FINIT_HEIGHT;
    clear_marks(g);
    find_min_max_boundaries(g);
    g.ui.automap.scale_mtof =
        g.ui.automap.min_scale_mtof / (Fixed((0.7f64 * FRACUNIT.0 as f64) as i32));
    if g.ui.automap.scale_mtof > g.ui.automap.max_scale_mtof {
        g.ui.automap.scale_mtof = g.ui.automap.min_scale_mtof;
    }
    g.ui.automap.scale_ftom = FRACUNIT / g.ui.automap.scale_mtof;
}
pub fn am_stop(g: &mut GameState) {
    // Vanilla fills this event's fields in the wrong order: the status bar sees a key press
    // (which breaks off half-typed cheats) and never learns that the automap closed.
    let st_notify = Event::KeyDown { key: 0, typed: 0 };
    g.ui.automap.automapactive = false;
    st_responder(g, &st_notify);
    g.ui.automap.stopped = true;
}
pub fn am_start(g: &mut GameState) {
    if !g.ui.automap.stopped {
        am_stop(g);
    }
    g.ui.automap.stopped = false;
    if g.ui.automap.lastlevel != Some((g.rules.gameepisode, g.rules.gamemap)) {
        level_init(&mut g.overlay());
        g.ui.automap.lastlevel = Some((g.rules.gameepisode, g.rules.gamemap));
    }
    am_init_variables(g);
    load_pics(&mut g.overlay());
}
pub fn min_out_window_scale(g: &mut Overlay) {
    g.ui.automap.scale_mtof = g.ui.automap.min_scale_mtof;
    g.ui.automap.scale_ftom = FRACUNIT / g.ui.automap.scale_mtof;
    activate_new_scale(g);
}
pub fn max_out_window_scale(g: &mut Overlay) {
    g.ui.automap.scale_mtof = g.ui.automap.max_scale_mtof;
    g.ui.automap.scale_ftom = FRACUNIT / g.ui.automap.scale_mtof;
    activate_new_scale(g);
}
pub fn am_responder(g: &mut GameState, ev: &Event) -> bool {
    let mut rc: bool = false;
    if !g.ui.automap.automapactive {
        if matches!(
            *ev,
            Event::KeyDown {
                key: crate::m_controls::KEY_MAP_TOGGLE,
                ..
            }
        ) {
            am_start(g);
            g.g_game.viewactive = false;
            rc = true;
        }
    } else if let Event::KeyDown { key, typed } = *ev {
        rc = true;
        if key == crate::m_controls::KEY_MAP_EAST {
            if g.ui.automap.followplayer == 0 {
                g.ui.automap.m_paninc.x = (Fixed(4) << 16) * g.ui.automap.scale_ftom;
            } else {
                rc = false;
            }
        } else if key == crate::m_controls::KEY_MAP_WEST {
            if g.ui.automap.followplayer == 0 {
                g.ui.automap.m_paninc.x = -((Fixed(4) << 16) * g.ui.automap.scale_ftom);
            } else {
                rc = false;
            }
        } else if key == crate::m_controls::KEY_MAP_NORTH {
            if g.ui.automap.followplayer == 0 {
                g.ui.automap.m_paninc.y = (Fixed(4) << 16) * g.ui.automap.scale_ftom;
            } else {
                rc = false;
            }
        } else if key == crate::m_controls::KEY_MAP_SOUTH {
            if g.ui.automap.followplayer == 0 {
                g.ui.automap.m_paninc.y = -((Fixed(4) << 16) * g.ui.automap.scale_ftom);
            } else {
                rc = false;
            }
        } else if key == crate::m_controls::KEY_MAP_ZOOMOUT {
            g.ui.automap.mtof_zoommul = Fixed(M_ZOOMOUT);
            g.ui.automap.ftom_zoommul = Fixed(M_ZOOMIN);
        } else if key == crate::m_controls::KEY_MAP_ZOOMIN {
            g.ui.automap.mtof_zoommul = Fixed(M_ZOOMIN);
            g.ui.automap.ftom_zoommul = Fixed(M_ZOOMOUT);
        } else if key == crate::m_controls::KEY_MAP_TOGGLE {
            g.ui.automap.bigstate = 0;
            g.g_game.viewactive = true;
            am_stop(g);
        } else if key == crate::m_controls::KEY_MAP_MAXZOOM {
            g.ui.automap.bigstate = (g.ui.automap.bigstate == 0) as i32;
            if g.ui.automap.bigstate != 0 {
                save_scale_and_loc(&mut g.overlay());
                min_out_window_scale(&mut g.overlay());
            } else {
                restore_scale_and_loc(&mut g.overlay());
            }
        } else if key == crate::m_controls::KEY_MAP_FOLLOW {
            g.ui.automap.followplayer = (g.ui.automap.followplayer == 0) as i32;
            g.ui.automap.f_oldloc.x = Fixed(INT_MAX);
            if g.ui.automap.followplayer != 0 {
                g.world.roster.players[g.ui.automap.plr].message = Some("Follow Mode ON");
            } else {
                g.world.roster.players[g.ui.automap.plr].message = Some("Follow Mode OFF");
            }
        } else if key == crate::m_controls::KEY_MAP_GRID {
            g.ui.automap.grid = (g.ui.automap.grid == 0) as i32;
            if g.ui.automap.grid != 0 {
                g.world.roster.players[g.ui.automap.plr].message = Some("Grid ON");
            } else {
                g.world.roster.players[g.ui.automap.plr].message = Some("Grid OFF");
            }
        } else if key == crate::m_controls::KEY_MAP_MARK {
            let buffer = ::alloc::format!("{} {}", "Marked Spot", g.ui.automap.markpointnum);
            g.world.roster.players[g.ui.automap.plr].message =
                Some(crate::cstr::intern(g, &buffer));
            add_mark(&mut g.overlay());
        } else if key == crate::m_controls::KEY_MAP_CLEARMARK {
            clear_marks(&mut g.overlay());
            g.world.roster.players[g.ui.automap.plr].message = Some("All Marks Cleared");
        } else {
            rc = false;
        }
        if g.rules.deathmatch == 0 && check_cheat(&mut g.ui.automap.cheat_amap, typed) {
            rc = false;
            g.ui.automap.cheating = (g.ui.automap.cheating + 1) % 3;
        }
    } else if let Event::KeyUp { key } = *ev {
        rc = false;
        if key == crate::m_controls::KEY_MAP_EAST || key == crate::m_controls::KEY_MAP_WEST {
            if g.ui.automap.followplayer == 0 {
                g.ui.automap.m_paninc.x = Fixed(0);
            }
        } else if key == crate::m_controls::KEY_MAP_NORTH || key == crate::m_controls::KEY_MAP_SOUTH
        {
            if g.ui.automap.followplayer == 0 {
                g.ui.automap.m_paninc.y = Fixed(0);
            }
        } else if key == crate::m_controls::KEY_MAP_ZOOMOUT
            || key == crate::m_controls::KEY_MAP_ZOOMIN
        {
            g.ui.automap.mtof_zoommul = FRACUNIT;
            g.ui.automap.ftom_zoommul = FRACUNIT;
        }
    }
    rc
}
pub fn change_window_scale(g: &mut Overlay) {
    g.ui.automap.scale_mtof = g.ui.automap.scale_mtof * g.ui.automap.mtof_zoommul;
    g.ui.automap.scale_ftom = FRACUNIT / g.ui.automap.scale_mtof;
    if g.ui.automap.scale_mtof < g.ui.automap.min_scale_mtof {
        min_out_window_scale(g);
    } else if g.ui.automap.scale_mtof > g.ui.automap.max_scale_mtof {
        max_out_window_scale(g);
    } else {
        activate_new_scale(g);
    };
}
pub fn do_follow_player(g: &mut Overlay) {
    if g.ui.automap.f_oldloc.x
        != g.world
            .thinkers
            .mobj(g.world.roster.players[g.ui.automap.plr].mo)
            .x
        || g.ui.automap.f_oldloc.y
            != g.world
                .thinkers
                .mobj(g.world.roster.players[g.ui.automap.plr].mo)
                .y
    {
        g.ui.automap.m_x = ((Fixed(
            ((g.world
                .thinkers
                .mobj(g.world.roster.players[g.ui.automap.plr].mo)
                .x
                * g.ui.automap.scale_mtof)
                >> 16)
                << 16,
        )) * g.ui.automap.scale_ftom)
            - g.ui.automap.m_w / 2;
        g.ui.automap.m_y = ((Fixed(
            ((g.world
                .thinkers
                .mobj(g.world.roster.players[g.ui.automap.plr].mo)
                .y
                * g.ui.automap.scale_mtof)
                >> 16)
                << 16,
        )) * g.ui.automap.scale_ftom)
            - g.ui.automap.m_h / 2;
        g.ui.automap.m_x2 = g.ui.automap.m_x + g.ui.automap.m_w;
        g.ui.automap.m_y2 = g.ui.automap.m_y + g.ui.automap.m_h;
        g.ui.automap.f_oldloc.x = g
            .world
            .thinkers
            .mobj(g.world.roster.players[g.ui.automap.plr].mo)
            .x;
        g.ui.automap.f_oldloc.y = g
            .world
            .thinkers
            .mobj(g.world.roster.players[g.ui.automap.plr].mo)
            .y;
    }
}
pub fn am_ticker(g: &mut Overlay) {
    if !g.ui.automap.automapactive {
        return;
    }
    g.ui.automap.amclock += 1;
    if g.ui.automap.followplayer != 0 {
        do_follow_player(g);
    }
    if g.ui.automap.ftom_zoommul != FRACUNIT {
        change_window_scale(g);
    }
    if g.ui.automap.m_paninc.x != Fixed(0) || g.ui.automap.m_paninc.y != Fixed(0) {
        change_window_loc(g);
    }
}
pub fn clear_fb(g: &mut Overlay, color: i32) {
    let n = (g.ui.automap.f_w * g.ui.automap.f_h) as usize;
    g.i_video.video[..n].fill(color as u8);
}
/// One side of the clipping rectangle (C: `LEFT`/`RIGHT`/`BOTTOM`/`TOP` outcode bits).
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Edge {
    Left,
    Right,
    Bottom,
    Top,
}
/// Cohen-Sutherland region code of a point relative to the clipping rectangle: inside, beyond one edge, or beyond a
/// corner (the C code's bitmask; opposite edges cannot combine).
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Outcode {
    Inside,
    Left,
    Right,
    Bottom,
    Top,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}
impl Outcode {
    pub fn new(vertical: Option<Edge>, horizontal: Option<Edge>) -> Outcode {
        match (vertical, horizontal) {
            (None, None) => Outcode::Inside,
            (None, Some(Edge::Left)) => Outcode::Left,
            (None, Some(Edge::Right)) => Outcode::Right,
            (Some(Edge::Bottom), None) => Outcode::Bottom,
            (Some(Edge::Top), None) => Outcode::Top,
            (Some(Edge::Top), Some(Edge::Left)) => Outcode::TopLeft,
            (Some(Edge::Top), Some(Edge::Right)) => Outcode::TopRight,
            (Some(Edge::Bottom), Some(Edge::Left)) => Outcode::BottomLeft,
            (Some(Edge::Bottom), Some(Edge::Right)) => Outcode::BottomRight,
            _ => unreachable!("vertical edge must be Top/Bottom and horizontal Left/Right"),
        }
    }
    pub fn vertical(self) -> Option<Edge> {
        match self {
            Outcode::Top | Outcode::TopLeft | Outcode::TopRight => Some(Edge::Top),
            Outcode::Bottom | Outcode::BottomLeft | Outcode::BottomRight => Some(Edge::Bottom),
            _ => None,
        }
    }
    pub fn horizontal(self) -> Option<Edge> {
        match self {
            Outcode::Left | Outcode::TopLeft | Outcode::BottomLeft => Some(Edge::Left),
            Outcode::Right | Outcode::TopRight | Outcode::BottomRight => Some(Edge::Right),
            _ => None,
        }
    }
    /// The edge clipped against first (C order: top, bottom, right, left), if outside.
    pub fn first_edge(self) -> Option<Edge> {
        self.vertical().or(self.horizontal())
    }
    /// True when both points lie beyond the same edge, so the segment is entirely invisible.
    pub fn shares_edge(self, other: Outcode) -> bool {
        (self.vertical().is_some() && self.vertical() == other.vertical())
            || (self.horizontal().is_some() && self.horizontal() == other.horizontal())
    }
}
fn map_outcode(g: &Overlay, p: Mpoint) -> Outcode {
    let v = if p.y > g.ui.automap.m_y2 {
        Some(Edge::Top)
    } else if p.y < g.ui.automap.m_y {
        Some(Edge::Bottom)
    } else {
        None
    };
    let h = if p.x < g.ui.automap.m_x {
        Some(Edge::Left)
    } else if p.x > g.ui.automap.m_x2 {
        Some(Edge::Right)
    } else {
        None
    };
    Outcode::new(v, h)
}
fn screen_outcode(g: &Overlay, p: Fpoint) -> Outcode {
    let v = if p.y < 0 {
        Some(Edge::Top)
    } else if p.y >= g.ui.automap.f_h {
        Some(Edge::Bottom)
    } else {
        None
    };
    let h = if p.x < 0 {
        Some(Edge::Left)
    } else if p.x >= g.ui.automap.f_w {
        Some(Edge::Right)
    } else {
        None
    };
    Outcode::new(v, h)
}
pub fn clip_mline(g: &mut Overlay, ml: &Mline, fl: &mut Fline) -> bool {
    let mut tmp: Fpoint = Fpoint { x: 0, y: 0 };
    let mut dx: i32;
    let mut dy: i32;
    if map_outcode(g, ml.a).shares_edge(map_outcode(g, ml.b)) {
        return false;
    }
    fl.a.x = g.ui.automap.f_x + (((ml.a.x - g.ui.automap.m_x) * g.ui.automap.scale_mtof) >> 16);
    fl.a.y = g.ui.automap.f_y
        + (g.ui.automap.f_h - (((ml.a.y - g.ui.automap.m_y) * g.ui.automap.scale_mtof) >> 16));
    fl.b.x = g.ui.automap.f_x + (((ml.b.x - g.ui.automap.m_x) * g.ui.automap.scale_mtof) >> 16);
    fl.b.y = g.ui.automap.f_y
        + (g.ui.automap.f_h - (((ml.b.y - g.ui.automap.m_y) * g.ui.automap.scale_mtof) >> 16));
    let mut outcode1 = screen_outcode(g, fl.a);
    let mut outcode2 = screen_outcode(g, fl.b);
    if outcode1.shares_edge(outcode2) {
        return false;
    }
    while outcode1 != Outcode::Inside || outcode2 != Outcode::Inside {
        let outside = if outcode1 != Outcode::Inside {
            outcode1
        } else {
            outcode2
        };
        match outside.first_edge() {
            Some(Edge::Top) => {
                dy = fl.a.y - fl.b.y;
                dx = fl.b.x - fl.a.x;
                tmp.x = fl.a.x + dx * fl.a.y / dy;
                tmp.y = 0;
            }
            Some(Edge::Bottom) => {
                dy = fl.a.y - fl.b.y;
                dx = fl.b.x - fl.a.x;
                tmp.x = fl.a.x + dx * (fl.a.y - g.ui.automap.f_h) / dy;
                tmp.y = g.ui.automap.f_h - 1;
            }
            Some(Edge::Right) => {
                dy = fl.b.y - fl.a.y;
                dx = fl.b.x - fl.a.x;
                tmp.y = fl.a.y + dy * (g.ui.automap.f_w - 1 - fl.a.x) / dx;
                tmp.x = g.ui.automap.f_w - 1;
            }
            Some(Edge::Left) => {
                dy = fl.b.y - fl.a.y;
                dx = fl.b.x - fl.a.x;
                tmp.y = fl.a.y + dy * -fl.a.x / dx;
                tmp.x = 0;
            }
            None => {
                tmp.x = 0;
                tmp.y = 0;
            }
        }
        if outside == outcode1 {
            fl.a = tmp;
            outcode1 = screen_outcode(g, fl.a);
        } else {
            fl.b = tmp;
            outcode2 = screen_outcode(g, fl.b);
        }
        if outcode1.shares_edge(outcode2) {
            return false;
        }
    }
    true
}
#[allow(deprecated)]
pub fn draw_fline(g: &mut Overlay, fl: &Fline, color: i32) {
    let mut d: i32;
    if fl.a.x < 0
        || fl.a.x >= g.ui.automap.f_w
        || fl.a.y < 0
        || fl.a.y >= g.ui.automap.f_h
        || fl.b.x < 0
        || fl.b.x >= g.ui.automap.f_w
        || fl.b.y < 0
        || fl.b.y >= g.ui.automap.f_h
    {
        host_eprint!(g, "g.ui.automap.fuck {} \r", g.ui.automap.fuck);
        g.ui.automap.fuck += 1;
        return;
    }
    let dx: i32 = fl.b.x - fl.a.x;
    let ax: i32 = 2 * (if dx < 0 { -dx } else { dx });
    let sx: i32 = if dx < 0 { -1 } else { 1 };
    let dy: i32 = fl.b.y - fl.a.y;
    let ay: i32 = 2 * (if dy < 0 { -dy } else { dy });
    let sy: i32 = if dy < 0 { -1 } else { 1 };
    let mut x: i32 = fl.a.x;
    let mut y: i32 = fl.a.y;
    if ax > ay {
        d = ay - ax / 2;
        loop {
            g.i_video.video[(y * g.ui.automap.f_w + x) as usize] = color as Byte;
            if x == fl.b.x {
                return;
            }
            if d >= 0 {
                y += sy;
                d -= ax;
            }
            x += sx;
            d += ay;
        }
    } else {
        d = ax - ay / 2;
        loop {
            g.i_video.video[(y * g.ui.automap.f_w + x) as usize] = color as Byte;
            if y == fl.b.y {
                return;
            }
            if d >= 0 {
                x += sx;
                d -= ay;
            }
            y += sy;
            d += ax;
        }
    };
}
pub fn draw_mline(g: &mut Overlay, ml: &Mline, color: i32) {
    let mut fl: Fline = Fline {
        a: Fpoint { x: 0, y: 0 },
        b: Fpoint { x: 0, y: 0 },
    };
    if clip_mline(g, ml, &mut fl) {
        draw_fline(g, &fl, color);
    }
}
pub fn draw_grid(g: &mut Overlay, color: i32) {
    let mut ml: Mline = Mline {
        a: Mpoint {
            x: Fixed(0),
            y: Fixed(0),
        },
        b: Mpoint {
            x: Fixed(0),
            y: Fixed(0),
        },
    };
    let mut start: Fixed = g.ui.automap.m_x;
    if (start - g.world.level.bmaporgx) % (MAPBLOCKUNITS << FRACBITS) != Fixed(0) {
        start += Fixed(MAPBLOCKUNITS << FRACBITS)
            - (start - g.world.level.bmaporgx) % (MAPBLOCKUNITS << FRACBITS);
    }
    let mut end: Fixed = g.ui.automap.m_x + g.ui.automap.m_w;
    ml.a.y = g.ui.automap.m_y;
    ml.b.y = g.ui.automap.m_y + g.ui.automap.m_h;
    let mut x: Fixed = start;
    while x < end {
        ml.a.x = x;
        ml.b.x = x;
        draw_mline(g, &ml, color);
        x += Fixed(MAPBLOCKUNITS << FRACBITS);
    }
    start = g.ui.automap.m_y;
    if (start - g.world.level.bmaporgy) % (MAPBLOCKUNITS << FRACBITS) != Fixed(0) {
        start += Fixed(MAPBLOCKUNITS << FRACBITS)
            - (start - g.world.level.bmaporgy) % (MAPBLOCKUNITS << FRACBITS);
    }
    end = g.ui.automap.m_y + g.ui.automap.m_h;
    ml.a.x = g.ui.automap.m_x;
    ml.b.x = g.ui.automap.m_x + g.ui.automap.m_w;
    let mut y: Fixed = start;
    while y < end {
        ml.a.y = y;
        ml.b.y = y;
        draw_mline(g, &ml, color);
        y += Fixed(MAPBLOCKUNITS << FRACBITS);
    }
}
pub fn draw_walls(g: &mut Overlay) {
    let mut l: Mline = Mline {
        a: Mpoint {
            x: Fixed(0),
            y: Fixed(0),
        },
        b: Mpoint {
            x: Fixed(0),
            y: Fixed(0),
        },
    };
    for i in 0..g.world.level.numlines {
        l.a.x = (g.world.level.lines[i].v1).get(&g.world.level).x;
        l.a.y = (g.world.level.lines[i].v1).get(&g.world.level).y;
        l.b.x = (g.world.level.lines[i].v2).get(&g.world.level).x;
        l.b.y = (g.world.level.lines[i].v2).get(&g.world.level).y;
        if g.ui.automap.cheating != 0 || g.world.level.lines[i].flags & ML_MAPPED != 0 {
            if !(g.world.level.lines[i].flags & LINE_NEVERSEE != 0 && g.ui.automap.cheating == 0) {
                if g.world.level.lines[i].backsector.is_none() {
                    draw_mline(g, &l, WALLCOLORS + g.ui.automap.lightlev);
                } else if g.world.level.lines[i].special == 39 {
                    draw_mline(g, &l, WALLCOLORS + WALLRANGE / 2);
                } else if g.world.level.lines[i].flags & ML_SECRET != 0 {
                    if g.ui.automap.cheating != 0 {
                        draw_mline(g, &l, SECRETWALLCOLORS + g.ui.automap.lightlev);
                    } else {
                        draw_mline(g, &l, WALLCOLORS + g.ui.automap.lightlev);
                    }
                } else if (g.world.level.lines[i].backsector)
                    .get(&g.world.level)
                    .floorheight
                    != (g.world.level.lines[i].frontsector)
                        .get(&g.world.level)
                        .floorheight
                {
                    draw_mline(g, &l, FDWALLCOLORS + g.ui.automap.lightlev);
                } else if (g.world.level.lines[i].backsector)
                    .get(&g.world.level)
                    .ceilingheight
                    != (g.world.level.lines[i].frontsector)
                        .get(&g.world.level)
                        .ceilingheight
                {
                    draw_mline(g, &l, CDWALLCOLORS + g.ui.automap.lightlev);
                } else if g.ui.automap.cheating != 0 {
                    draw_mline(g, &l, TSWALLCOLORS + g.ui.automap.lightlev);
                }
            }
        } else if g.world.roster.players[g.ui.automap.plr].powers[PwAllmap] != 0
            && g.world.level.lines[i].flags & LINE_NEVERSEE == 0
        {
            draw_mline(g, &l, GRAYS + 3);
        }
    }
}
pub fn am_rotate(x: &mut Fixed, y: &mut Fixed, a: Angle) {
    let tmpx: Fixed = ((*x) * a.cos()) - ((*y) * a.sin());
    *y = ((*x) * a.sin()) + ((*y) * a.cos());
    *x = tmpx;
}
pub fn draw_line_character(
    g: &mut Overlay,
    lineguy: &[Mline],
    scale: Fixed,
    angle: Angle,
    color: i32,
    x: Fixed,
    y: Fixed,
) {
    let mut l: Mline = Mline {
        a: Mpoint {
            x: Fixed(0),
            y: Fixed(0),
        },
        b: Mpoint {
            x: Fixed(0),
            y: Fixed(0),
        },
    };
    let mut i: i32 = 0;
    while (i as usize) < lineguy.len() {
        l.a.x = lineguy[i as usize].a.x;
        l.a.y = lineguy[i as usize].a.y;
        if scale != Fixed(0) {
            l.a.x = scale * l.a.x;
            l.a.y = scale * l.a.y;
        }
        if angle != Angle(0) {
            am_rotate(&mut l.a.x, &mut l.a.y, angle);
        }
        l.a.x += x;
        l.a.y += y;
        l.b.x = lineguy[i as usize].b.x;
        l.b.y = lineguy[i as usize].b.y;
        if scale != Fixed(0) {
            l.b.x = scale * l.b.x;
            l.b.y = scale * l.b.y;
        }
        if angle != Angle(0) {
            am_rotate(&mut l.b.x, &mut l.b.y, angle);
        }
        l.b.x += x;
        l.b.y += y;
        draw_mline(g, &l, color);
        i += 1;
    }
}
pub fn draw_players(g: &mut GameState) {
    let their_colors: [i32; 4] = [GREENS, GRAYS, BROWNS, REDS];
    let mut their_color: i32 = -1;
    if !g.rules.netgame {
        if g.ui.automap.cheating != 0 {
            {
                let value = CHEAT_PLAYER_ARROW;
                let angle = g
                    .world
                    .thinkers
                    .mobj(g.world.roster.players[g.ui.automap.plr].mo)
                    .angle;
                let x = g
                    .world
                    .thinkers
                    .mobj(g.world.roster.players[g.ui.automap.plr].mo)
                    .x;
                let y = g
                    .world
                    .thinkers
                    .mobj(g.world.roster.players[g.ui.automap.plr].mo)
                    .y;
                draw_line_character(&mut g.overlay(), &value, Fixed(0), angle, WHITE, x, y);
            }
        } else {
            {
                let value = PLAYER_ARROW;
                let angle = g
                    .world
                    .thinkers
                    .mobj(g.world.roster.players[g.ui.automap.plr].mo)
                    .angle;
                let x = g
                    .world
                    .thinkers
                    .mobj(g.world.roster.players[g.ui.automap.plr].mo)
                    .x;
                let y = g
                    .world
                    .thinkers
                    .mobj(g.world.roster.players[g.ui.automap.plr].mo)
                    .y;
                draw_line_character(&mut g.overlay(), &value, Fixed(0), angle, WHITE, x, y);
            }
        }
        return;
    }
    for i in 0..MAXPLAYERS {
        their_color += 1;
        let p: usize = i;
        if !(g.rules.deathmatch != 0 && !g.demo.singledemo && p != g.ui.automap.plr)
            && !(!g.world.roster.playeringame[i])
        {
            let color: i32;
            if g.world.roster.players[p].powers[PwInvisibility] != 0 {
                color = 246;
            } else {
                color = their_colors[their_color as usize];
            }
            {
                let value = PLAYER_ARROW;
                let angle = g.world.thinkers.mobj(g.world.roster.players[p].mo).angle;
                let x = g.world.thinkers.mobj(g.world.roster.players[p].mo).x;
                let y = g.world.thinkers.mobj(g.world.roster.players[p].mo).y;
                draw_line_character(&mut g.overlay(), &value, Fixed(0), angle, color, x, y);
            }
        }
    }
}
pub fn draw_things(g: &mut Overlay, colors: i32) {
    for i in 0..g.world.level.numsectors {
        let mut t: MobjRef = g.world.level.sectors[i].thinglist;
        while !t.is_none() {
            let thintriangle_guy = THINTRIANGLE_GUY;
            {
                let color = colors + g.ui.automap.lightlev;
                draw_line_character(
                    g,
                    &thintriangle_guy,
                    Fixed(16) << FRACBITS,
                    {
                        let m = g.world.thinkers.mobj(t);
                        m.angle
                    },
                    color,
                    g.world.thinkers.mobj(t).x,
                    g.world.thinkers.mobj(t).y,
                );
            };
            t = g.world.thinkers.mobj(t).snext;
        }
    }
}
pub fn draw_marks(g: &mut Overlay) {
    for i in 0..AM_NUMMARKPOINTS {
        if g.ui.automap.markpoints[i].x != Fixed(-1) {
            let w: i32 = 5;
            let h: i32 = 6;
            let fx: i32 = g.ui.automap.f_x
                + (((g.ui.automap.markpoints[i].x - g.ui.automap.m_x) * g.ui.automap.scale_mtof)
                    >> 16);
            let fy: i32 = g.ui.automap.f_y
                + (g.ui.automap.f_h
                    - (((g.ui.automap.markpoints[i].y - g.ui.automap.m_y)
                        * g.ui.automap.scale_mtof)
                        >> 16));
            if fx >= g.ui.automap.f_x
                && fx <= g.ui.automap.f_w - w
                && fy >= g.ui.automap.f_y
                && fy <= g.ui.automap.f_h - h
            {
                v_draw_patch(g, fx, fy, g.ui.automap.marknums[i]);
            }
        }
    }
}
pub fn draw_crosshair(g: &mut Overlay, color: i32) {
    let at = (g.ui.automap.f_w * (g.ui.automap.f_h + 1) / 2) as usize;
    g.i_video.video[at] = color as Byte;
}
pub fn am_drawer(g: &mut GameState) {
    if !g.ui.automap.automapactive {
        return;
    }
    clear_fb(&mut g.overlay(), BACKGROUND);
    if g.ui.automap.grid != 0 {
        draw_grid(&mut g.overlay(), GRIDCOLORS);
    }
    draw_walls(&mut g.overlay());
    draw_players(g);
    if g.ui.automap.cheating == 2 {
        draw_things(&mut g.overlay(), THINGCOLORS);
    }
    draw_crosshair(&mut g.overlay(), XHAIRCOLORS);
    draw_marks(&mut g.overlay());
}
pub fn am_map_static_init(g: &mut Overlay) {
    g.ui.automap.cheat_amap = Cheatseq {
        sequence: *b"iddt\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: ::core::mem::size_of::<[i8; 5]>().wrapping_sub(1_usize),
        parameter_chars: 0,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
}

pub struct AmMapState {
    #[deprecated(note = "C compatibility: leftover debug counter of am_map.c")]
    fuck: i32,
    bigstate: i32,
    /// Episode and map the map view was last set up for.
    lastlevel: Option<(usize, usize)>,

    cheating: i32,
    grid: i32,
    leveljuststarted: i32,
    pub automapactive: bool,

    f_x: i32,
    f_y: i32,
    f_w: i32,
    f_h: i32,
    lightlev: i32,
    amclock: i32,
    m_paninc: Mpoint,
    mtof_zoommul: Fixed,
    ftom_zoommul: Fixed,
    m_y: Fixed,
    m_x: Fixed,
    m_y2: Fixed,
    m_x2: Fixed,
    m_w: Fixed,
    m_h: Fixed,
    min_x: Fixed,
    min_y: Fixed,
    max_x: Fixed,
    max_y: Fixed,
    max_w: Fixed,
    max_h: Fixed,
    min_w: Fixed,
    min_h: Fixed,
    min_scale_mtof: Fixed,
    max_scale_mtof: Fixed,
    old_m_h: Fixed,
    old_m_w: Fixed,
    old_m_y: Fixed,
    old_m_x: Fixed,
    f_oldloc: Mpoint,
    scale_mtof: Fixed,
    scale_ftom: Fixed,
    plr: usize,
    marknums: [PatchH; 10],
    markpoints: [Mpoint; 10],
    markpointnum: usize,
    followplayer: i32,
    cheat_amap: Cheatseq,
    stopped: bool,
}
impl AmMapState {
    #[allow(deprecated)]
    pub const fn new() -> Self {
        Self {
            fuck: 0,
            bigstate: 0,
            lastlevel: None,

            cheating: 0,
            grid: 0,
            leveljuststarted: 1,
            automapactive: false,

            f_x: 0,
            f_y: 0,
            f_w: 0,
            f_h: 0,
            lightlev: 0,
            amclock: 0,
            m_paninc: Mpoint {
                x: Fixed(0),
                y: Fixed(0),
            },
            mtof_zoommul: Fixed(0),
            ftom_zoommul: Fixed(0),
            m_y: Fixed(0),
            m_x: Fixed(0),
            m_y2: Fixed(0),
            m_x2: Fixed(0),
            m_w: Fixed(0),
            m_h: Fixed(0),
            min_x: Fixed(0),
            min_y: Fixed(0),
            max_x: Fixed(0),
            max_y: Fixed(0),
            max_w: Fixed(0),
            max_h: Fixed(0),
            min_w: Fixed(0),
            min_h: Fixed(0),
            min_scale_mtof: Fixed(0),
            max_scale_mtof: Fixed(0),
            old_m_h: Fixed(0),
            old_m_w: Fixed(0),
            old_m_y: Fixed(0),
            old_m_x: Fixed(0),
            f_oldloc: Mpoint {
                x: Fixed(0),
                y: Fixed(0),
            },
            scale_mtof: Fixed((INITSCALEMTOF) as i32),
            scale_ftom: Fixed(0),
            plr: 0,
            marknums: [PatchH::NONE; 10],
            markpoints: [Mpoint {
                x: Fixed(0),
                y: Fixed(0),
            }; 10],
            markpointnum: 0,
            followplayer: 1,
            cheat_amap: Cheatseq {
                sequence: [0; 25],
                sequence_len: 0,
                parameter_chars: 0,
                chars_read: 0,
                param_chars_read: 0,
                parameter_buf: [0; 5],
            },
            stopped: true,
        }
    }
}

pub static PLAYER_ARROW: [Mline; 7] = [
    Mline {
        a: Mpoint {
            x: Fixed(-R_0 + R_0 / 8),
            y: Fixed(0),
        },
        b: Mpoint {
            x: Fixed(R_0),
            y: Fixed(0),
        },
    },
    Mline {
        a: Mpoint {
            x: Fixed(R_0),
            y: Fixed(0),
        },
        b: Mpoint {
            x: Fixed(R_0 - R_0 / 2),
            y: Fixed(R_0 / 4),
        },
    },
    Mline {
        a: Mpoint {
            x: Fixed(R_0),
            y: Fixed(0),
        },
        b: Mpoint {
            x: Fixed(R_0 - R_0 / 2),
            y: Fixed(-R_0 / 4),
        },
    },
    Mline {
        a: Mpoint {
            x: Fixed(-R_0 + R_0 / 8),
            y: Fixed(0),
        },
        b: Mpoint {
            x: Fixed(-R_0 - R_0 / 8),
            y: Fixed(R_0 / 4),
        },
    },
    Mline {
        a: Mpoint {
            x: Fixed(-R_0 + R_0 / 8),
            y: Fixed(0),
        },
        b: Mpoint {
            x: Fixed(-R_0 - R_0 / 8),
            y: Fixed(-R_0 / 4),
        },
    },
    Mline {
        a: Mpoint {
            x: Fixed(-R_0 + 3 * R_0 / 8),
            y: Fixed(0),
        },
        b: Mpoint {
            x: Fixed(-R_0 + R_0 / 8),
            y: Fixed(R_0 / 4),
        },
    },
    Mline {
        a: Mpoint {
            x: Fixed(-R_0 + 3 * R_0 / 8),
            y: Fixed(0),
        },
        b: Mpoint {
            x: Fixed(-R_0 + R_0 / 8),
            y: Fixed(-R_0 / 4),
        },
    },
];
pub static CHEAT_PLAYER_ARROW: [Mline; 16] = [
    Mline {
        a: Mpoint {
            x: Fixed(-R_1 + R_1 / 8),
            y: Fixed(0),
        },
        b: Mpoint {
            x: Fixed(R_1),
            y: Fixed(0),
        },
    },
    Mline {
        a: Mpoint {
            x: Fixed(R_1),
            y: Fixed(0),
        },
        b: Mpoint {
            x: Fixed(R_1 - R_1 / 2),
            y: Fixed(R_1 / 6),
        },
    },
    Mline {
        a: Mpoint {
            x: Fixed(R_1),
            y: Fixed(0),
        },
        b: Mpoint {
            x: Fixed(R_1 - R_1 / 2),
            y: Fixed(-R_1 / 6),
        },
    },
    Mline {
        a: Mpoint {
            x: Fixed(-R_1 + R_1 / 8),
            y: Fixed(0),
        },
        b: Mpoint {
            x: Fixed(-R_1 - R_1 / 8),
            y: Fixed(R_1 / 6),
        },
    },
    Mline {
        a: Mpoint {
            x: Fixed(-R_1 + R_1 / 8),
            y: Fixed(0),
        },
        b: Mpoint {
            x: Fixed(-R_1 - R_1 / 8),
            y: Fixed(-R_1 / 6),
        },
    },
    Mline {
        a: Mpoint {
            x: Fixed(-R_1 + 3 * R_1 / 8),
            y: Fixed(0),
        },
        b: Mpoint {
            x: Fixed(-R_1 + R_1 / 8),
            y: Fixed(R_1 / 6),
        },
    },
    Mline {
        a: Mpoint {
            x: Fixed(-R_1 + 3 * R_1 / 8),
            y: Fixed(0),
        },
        b: Mpoint {
            x: Fixed(-R_1 + R_1 / 8),
            y: Fixed(-R_1 / 6),
        },
    },
    Mline {
        a: Mpoint {
            x: Fixed(-R_1 / 2),
            y: Fixed(0),
        },
        b: Mpoint {
            x: Fixed(-R_1 / 2),
            y: Fixed(-R_1 / 6),
        },
    },
    Mline {
        a: Mpoint {
            x: Fixed(-R_1 / 2),
            y: Fixed(-R_1 / 6),
        },
        b: Mpoint {
            x: Fixed(-R_1 / 2 + R_1 / 6),
            y: Fixed(-R_1 / 6),
        },
    },
    Mline {
        a: Mpoint {
            x: Fixed(-R_1 / 2 + R_1 / 6),
            y: Fixed(-R_1 / 6),
        },
        b: Mpoint {
            x: Fixed(-R_1 / 2 + R_1 / 6),
            y: Fixed(R_1 / 4),
        },
    },
    Mline {
        a: Mpoint {
            x: Fixed(-R_1 / 6),
            y: Fixed(0),
        },
        b: Mpoint {
            x: Fixed(-R_1 / 6),
            y: Fixed(-R_1 / 6),
        },
    },
    Mline {
        a: Mpoint {
            x: Fixed(-R_1 / 6),
            y: Fixed(-R_1 / 6),
        },
        b: Mpoint {
            x: Fixed(0),
            y: Fixed(-R_1 / 6),
        },
    },
    Mline {
        a: Mpoint {
            x: Fixed(0),
            y: Fixed(-R_1 / 6),
        },
        b: Mpoint {
            x: Fixed(0),
            y: Fixed(R_1 / 4),
        },
    },
    Mline {
        a: Mpoint {
            x: Fixed(R_1 / 6),
            y: Fixed(R_1 / 4),
        },
        b: Mpoint {
            x: Fixed(R_1 / 6),
            y: Fixed(-R_1 / 7),
        },
    },
    Mline {
        a: Mpoint {
            x: Fixed(R_1 / 6),
            y: Fixed(-R_1 / 7),
        },
        b: Mpoint {
            x: Fixed(R_1 / 6 + R_1 / 32),
            y: Fixed(-R_1 / 7 - R_1 / 32),
        },
    },
    Mline {
        a: Mpoint {
            x: Fixed(R_1 / 6 + R_1 / 32),
            y: Fixed(-R_1 / 7 - R_1 / 32),
        },
        b: Mpoint {
            x: Fixed(R_1 / 6 + R_1 / 10),
            y: Fixed(-R_1 / 7),
        },
    },
];
pub const FINIT_WIDTH: i32 = SCREENWIDTH;
pub const FINIT_HEIGHT: i32 = SCREENHEIGHT - 32;

#[derive(Copy, Clone)]
pub struct Mpoint {
    pub x: Fixed,
    pub y: Fixed,
}
#[derive(Copy, Clone)]
pub struct Mline {
    pub a: Mpoint,
    pub b: Mpoint,
}
#[derive(Copy, Clone)]
pub struct Fline {
    pub a: Fpoint,
    pub b: Fpoint,
}
#[derive(Copy, Clone)]
pub struct Fpoint {
    pub x: i32,
    pub y: i32,
}
pub const ML_DONTDRAW: i32 = 128;
pub const REDS: i32 = 256 - 5 * 16;
pub const REDRANGE: i32 = 16;
pub const GREENS: i32 = 7 * 16;
pub const GRAYS: i32 = 6 * 16;
pub const GRAYSRANGE: i32 = 16;
pub const BROWNS: i32 = 4 * 16;
pub const YELLOWS: i32 = 256 - 32 + 7;
pub const BLACK: i32 = 0;
pub const WHITE: i32 = 256 - 47;
pub const BACKGROUND: i32 = BLACK;
pub const WALLCOLORS: i32 = REDS;
pub const WALLRANGE: i32 = REDRANGE;
pub const TSWALLCOLORS: i32 = GRAYS;
pub const FDWALLCOLORS: i32 = BROWNS;
pub const CDWALLCOLORS: i32 = YELLOWS;
pub const THINGCOLORS: i32 = GREENS;
pub const SECRETWALLCOLORS: i32 = WALLCOLORS;
pub const GRIDCOLORS: i32 = GRAYS + GRAYSRANGE / 2;
pub const XHAIRCOLORS: i32 = GRAYS;
pub const AM_NUMMARKPOINTS: usize = 10;
pub const INITSCALEMTOF: f64 = 0.2f64 * FRACUNIT.0 as f64;
pub const M_ZOOMIN: i32 = (1.02f64 * FRACUNIT.0 as f64) as i32;
pub const M_ZOOMOUT: i32 = (FRACUNIT.0 as f64 / 1.02f64) as i32;
pub const LINE_NEVERSEE: i32 = ML_DONTDRAW;
pub const R_0: i32 = 8 * 16 * (1 << FRACBITS) / 7;
pub const R_1: i32 = 8 * 16 * (1 << FRACBITS) / 7;
pub const R: i32 = 1 << FRACBITS;
