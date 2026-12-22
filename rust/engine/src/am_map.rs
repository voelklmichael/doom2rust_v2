//! Automap: line/thing drawing, panning, zoom and marks (C: am_map.c).
use crate::m_cheat::cht_CheckCheat;
use crate::prelude::*;
use crate::types::*;
use crate::w_wad::{PatchH, W_Patch};

use crate::game::GameState;
use crate::st_stuff::ST_Responder;
use crate::v_video::{V_DrawPatch, V_MarkRect};
use crate::w_wad::W_ReleaseLumpName;
pub const AM_MSGENTERED: i32 = AM_MSGHEADER | ('e' as i32) << 8;
pub const AM_MSGEXITED: i32 = AM_MSGHEADER | ('x' as i32) << 8;
pub const THINTRIANGLE_GUY: [mline_t; 3] = [
    mline_t {
        a: mpoint_t {
            x: Fixed((-0.5f64 * R as f64) as i32),
            y: Fixed((-0.7f64 * R as f64) as i32),
        },
        b: mpoint_t {
            x: Fixed(1 << FRACBITS),
            y: Fixed(0),
        },
    },
    mline_t {
        a: mpoint_t {
            x: Fixed(1 << FRACBITS),
            y: Fixed(0),
        },
        b: mpoint_t {
            x: Fixed((-0.5f64 * R as f64) as i32),
            y: Fixed((0.7f64 * R as f64) as i32),
        },
    },
    mline_t {
        a: mpoint_t {
            x: Fixed((-0.5f64 * R as f64) as i32),
            y: Fixed((0.7f64 * R as f64) as i32),
        },
        b: mpoint_t {
            x: Fixed((-0.5f64 * R as f64) as i32),
            y: Fixed((-0.7f64 * R as f64) as i32),
        },
    },
];
pub fn AM_activateNewScale(g: &mut GameState) {
    g.am_map.m_x += g.am_map.m_w / 2;
    g.am_map.m_y += g.am_map.m_h / 2;
    g.am_map.m_w = (Fixed(g.am_map.f_w) << 16) * g.am_map.scale_ftom;
    g.am_map.m_h = (Fixed(g.am_map.f_h) << 16) * g.am_map.scale_ftom;
    g.am_map.m_x -= g.am_map.m_w / 2;
    g.am_map.m_y -= g.am_map.m_h / 2;
    g.am_map.m_x2 = g.am_map.m_x + g.am_map.m_w;
    g.am_map.m_y2 = g.am_map.m_y + g.am_map.m_h;
}
pub fn AM_saveScaleAndLoc(g: &mut GameState) {
    g.am_map.old_m_x = g.am_map.m_x;
    g.am_map.old_m_y = g.am_map.m_y;
    g.am_map.old_m_w = g.am_map.m_w;
    g.am_map.old_m_h = g.am_map.m_h;
}
pub fn AM_restoreScaleAndLoc(g: &mut GameState) {
    g.am_map.m_w = g.am_map.old_m_w;
    g.am_map.m_h = g.am_map.old_m_h;
    if g.am_map.followplayer == 0 {
        g.am_map.m_x = g.am_map.old_m_x;
        g.am_map.m_y = g.am_map.old_m_y;
    } else {
        g.am_map.m_x = g.p_tick.mobj(g.g_game.players[g.am_map.plr].mo).x - g.am_map.m_w / 2;
        g.am_map.m_y = g.p_tick.mobj(g.g_game.players[g.am_map.plr].mo).y - g.am_map.m_h / 2;
    }
    g.am_map.m_x2 = g.am_map.m_x + g.am_map.m_w;
    g.am_map.m_y2 = g.am_map.m_y + g.am_map.m_h;
    g.am_map.scale_mtof = (Fixed(g.am_map.f_w) << FRACBITS) / g.am_map.m_w;
    g.am_map.scale_ftom = FRACUNIT / g.am_map.scale_mtof;
}
pub fn AM_addMark(g: &mut GameState) {
    g.am_map.markpoints[g.am_map.markpointnum as usize].x = g.am_map.m_x + g.am_map.m_w / 2;
    g.am_map.markpoints[g.am_map.markpointnum as usize].y = g.am_map.m_y + g.am_map.m_h / 2;
    g.am_map.markpointnum = (g.am_map.markpointnum + 1) % AM_NUMMARKPOINTS;
}
pub fn AM_findMinMaxBoundaries(g: &mut GameState) {
    let mut i: i32;

    g.am_map.min_y = Fixed(INT_MAX);
    g.am_map.min_x = g.am_map.min_y;
    g.am_map.max_y = Fixed(-INT_MAX);
    g.am_map.max_x = g.am_map.max_y;
    i = 0;
    while i < g.p_setup.numvertexes {
        if g.p_setup.vertexes[(i) as usize].x < g.am_map.min_x {
            g.am_map.min_x = g.p_setup.vertexes[(i) as usize].x;
        } else if g.p_setup.vertexes[(i) as usize].x > g.am_map.max_x {
            g.am_map.max_x = g.p_setup.vertexes[(i) as usize].x;
        }
        if g.p_setup.vertexes[(i) as usize].y < g.am_map.min_y {
            g.am_map.min_y = g.p_setup.vertexes[(i) as usize].y;
        } else if g.p_setup.vertexes[(i) as usize].y > g.am_map.max_y {
            g.am_map.max_y = g.p_setup.vertexes[(i) as usize].y;
        }
        i += 1;
    }
    g.am_map.max_w = g.am_map.max_x - g.am_map.min_x;
    g.am_map.max_h = g.am_map.max_y - g.am_map.min_y;
    g.am_map.min_w = 2 * 16 * FRACUNIT;
    g.am_map.min_h = 2 * 16 * FRACUNIT;
    let a: Fixed = (Fixed(g.am_map.f_w) << FRACBITS) / g.am_map.max_w;
    let b: Fixed = (Fixed(g.am_map.f_h) << FRACBITS) / g.am_map.max_h;
    g.am_map.min_scale_mtof = if a < b { a } else { b };
    g.am_map.max_scale_mtof = (Fixed(g.am_map.f_h) << FRACBITS) / (2 * 16 * FRACUNIT);
}
pub fn AM_changeWindowLoc(g: &mut GameState) {
    if g.am_map.m_paninc.x != Fixed(0) || g.am_map.m_paninc.y != Fixed(0) {
        g.am_map.followplayer = 0;
        g.am_map.f_oldloc.x = Fixed(INT_MAX);
    }
    g.am_map.m_x += g.am_map.m_paninc.x;
    g.am_map.m_y += g.am_map.m_paninc.y;
    if g.am_map.m_x + g.am_map.m_w / 2 > g.am_map.max_x {
        g.am_map.m_x = g.am_map.max_x - g.am_map.m_w / 2;
    } else if (g.am_map.m_x + g.am_map.m_w / 2) < g.am_map.min_x {
        g.am_map.m_x = g.am_map.min_x - g.am_map.m_w / 2;
    }
    if g.am_map.m_y + g.am_map.m_h / 2 > g.am_map.max_y {
        g.am_map.m_y = g.am_map.max_y - g.am_map.m_h / 2;
    } else if (g.am_map.m_y + g.am_map.m_h / 2) < g.am_map.min_y {
        g.am_map.m_y = g.am_map.min_y - g.am_map.m_h / 2;
    }
    g.am_map.m_x2 = g.am_map.m_x + g.am_map.m_w;
    g.am_map.m_y2 = g.am_map.m_y + g.am_map.m_h;
}
pub fn AM_initVariables(g: &mut GameState) {
    let mut pnum: i32;
    let st_notify: event_t = event_t {
        type_0: ev_keyup,
        data1: AM_MSGENTERED,
        data2: 0,
        data3: 0,
        data4: 0,
    };
    g.am_map.automapactive = true;
    g.am_map.f_oldloc.x = Fixed(INT_MAX);
    g.am_map.amclock = 0;
    g.am_map.lightlev = 0;
    g.am_map.m_paninc.y = Fixed(0);
    g.am_map.m_paninc.x = g.am_map.m_paninc.y;
    g.am_map.ftom_zoommul = FRACUNIT;
    g.am_map.mtof_zoommul = FRACUNIT;
    g.am_map.m_w = (Fixed(g.am_map.f_w) << 16) * g.am_map.scale_ftom;
    g.am_map.m_h = (Fixed(g.am_map.f_h) << 16) * g.am_map.scale_ftom;
    if g.g_game.playeringame[g.g_game.consoleplayer as usize] {
        g.am_map.plr = (g.g_game.consoleplayer) as usize;
    } else {
        g.am_map.plr = 0_usize;
        pnum = 0;
        while pnum < MAXPLAYERS {
            if g.g_game.playeringame[pnum as usize] {
                g.am_map.plr = (pnum) as usize;
                break;
            } else {
                pnum += 1;
            }
        }
    }
    g.am_map.m_x = g.p_tick.mobj(g.g_game.players[g.am_map.plr].mo).x - g.am_map.m_w / 2;
    g.am_map.m_y = g.p_tick.mobj(g.g_game.players[g.am_map.plr].mo).y - g.am_map.m_h / 2;
    AM_changeWindowLoc(g);
    g.am_map.old_m_x = g.am_map.m_x;
    g.am_map.old_m_y = g.am_map.m_y;
    g.am_map.old_m_w = g.am_map.m_w;
    g.am_map.old_m_h = g.am_map.m_h;
    ST_Responder(g, &st_notify);
}
pub fn AM_loadPics(g: &mut GameState) {
    let mut i: i32;
    i = 0;
    while i < 10 {
        let namebuf_s: String = ::alloc::format!("AMMNUM{}", i);
        g.am_map.marknums[i as usize] = W_Patch(g, &namebuf_s);
        i += 1;
    }
}
pub fn AM_unloadPics(g: &mut GameState) {
    let mut i: i32;
    i = 0;
    while i < 10 {
        let namebuf_s: String = ::alloc::format!("AMMNUM{}", i);
        W_ReleaseLumpName(g, &namebuf_s);
        i += 1;
    }
}
pub fn AM_clearMarks(g: &mut GameState) {
    let mut i: i32;
    i = 0;
    while i < AM_NUMMARKPOINTS {
        g.am_map.markpoints[i as usize].x = Fixed(-1);
        i += 1;
    }
    g.am_map.markpointnum = 0;
}
pub fn AM_LevelInit(g: &mut GameState) {
    g.am_map.leveljuststarted = 0;
    g.am_map.f_y = 0;
    g.am_map.f_x = g.am_map.f_y;
    g.am_map.f_w = g.am_map.finit_width;
    g.am_map.f_h = g.am_map.finit_height;
    AM_clearMarks(g);
    AM_findMinMaxBoundaries(g);
    g.am_map.scale_mtof = g.am_map.min_scale_mtof / (Fixed((0.7f64 * FRACUNIT.0 as f64) as i32));
    if g.am_map.scale_mtof > g.am_map.max_scale_mtof {
        g.am_map.scale_mtof = g.am_map.min_scale_mtof;
    }
    g.am_map.scale_ftom = FRACUNIT / g.am_map.scale_mtof;
}
pub fn AM_Stop(g: &mut GameState) {
    let st_notify: event_t = event_t {
        type_0: ev_keydown,
        data1: ev_keyup as i32,
        data2: AM_MSGEXITED,
        data3: 0,
        data4: 0,
    };
    AM_unloadPics(g);
    g.am_map.automapactive = false;
    ST_Responder(g, &st_notify);
    g.am_map.stopped = true;
}
pub fn AM_Start(g: &mut GameState) {
    if !g.am_map.stopped {
        AM_Stop(g);
    }
    g.am_map.stopped = false;
    if g.am_map.lastlevel != g.g_game.gamemap || g.am_map.lastepisode != g.g_game.gameepisode {
        AM_LevelInit(g);
        g.am_map.lastlevel = g.g_game.gamemap;
        g.am_map.lastepisode = g.g_game.gameepisode;
    }
    AM_initVariables(g);
    AM_loadPics(g);
}
pub fn AM_minOutWindowScale(g: &mut GameState) {
    g.am_map.scale_mtof = g.am_map.min_scale_mtof;
    g.am_map.scale_ftom = FRACUNIT / g.am_map.scale_mtof;
    AM_activateNewScale(g);
}
pub fn AM_maxOutWindowScale(g: &mut GameState) {
    g.am_map.scale_mtof = g.am_map.max_scale_mtof;
    g.am_map.scale_ftom = FRACUNIT / g.am_map.scale_mtof;
    AM_activateNewScale(g);
}
pub fn AM_Responder(g: &mut GameState, ev: &event_t) -> bool {
    let mut rc: bool;
    let key: i32;
    rc = false;
    if !g.am_map.automapactive {
        if ev.type_0 == ev_keydown && ev.data1 == g.m_controls.key_map_toggle {
            AM_Start(g);
            g.g_game.viewactive = false;
            rc = true;
        }
    } else if ev.type_0 == ev_keydown {
        rc = true;
        key = ev.data1;
        if key == g.m_controls.key_map_east {
            if g.am_map.followplayer == 0 {
                g.am_map.m_paninc.x = (Fixed(4) << 16) * g.am_map.scale_ftom;
            } else {
                rc = false;
            }
        } else if key == g.m_controls.key_map_west {
            if g.am_map.followplayer == 0 {
                g.am_map.m_paninc.x = -((Fixed(4) << 16) * g.am_map.scale_ftom);
            } else {
                rc = false;
            }
        } else if key == g.m_controls.key_map_north {
            if g.am_map.followplayer == 0 {
                g.am_map.m_paninc.y = (Fixed(4) << 16) * g.am_map.scale_ftom;
            } else {
                rc = false;
            }
        } else if key == g.m_controls.key_map_south {
            if g.am_map.followplayer == 0 {
                g.am_map.m_paninc.y = -((Fixed(4) << 16) * g.am_map.scale_ftom);
            } else {
                rc = false;
            }
        } else if key == g.m_controls.key_map_zoomout {
            g.am_map.mtof_zoommul = Fixed(M_ZOOMOUT);
            g.am_map.ftom_zoommul = Fixed(M_ZOOMIN);
        } else if key == g.m_controls.key_map_zoomin {
            g.am_map.mtof_zoommul = Fixed(M_ZOOMIN);
            g.am_map.ftom_zoommul = Fixed(M_ZOOMOUT);
        } else if key == g.m_controls.key_map_toggle {
            g.am_map.bigstate = 0;
            g.g_game.viewactive = true;
            AM_Stop(g);
        } else if key == g.m_controls.key_map_maxzoom {
            g.am_map.bigstate = (g.am_map.bigstate == 0) as i32;
            if g.am_map.bigstate != 0 {
                AM_saveScaleAndLoc(g);
                AM_minOutWindowScale(g);
            } else {
                AM_restoreScaleAndLoc(g);
            }
        } else if key == g.m_controls.key_map_follow {
            g.am_map.followplayer = (g.am_map.followplayer == 0) as i32;
            g.am_map.f_oldloc.x = Fixed(INT_MAX);
            if g.am_map.followplayer != 0 {
                g.g_game.players[g.am_map.plr].message = Some("Follow Mode ON");
            } else {
                g.g_game.players[g.am_map.plr].message = Some("Follow Mode OFF");
            }
        } else if key == g.m_controls.key_map_grid {
            g.am_map.grid = (g.am_map.grid == 0) as i32;
            if g.am_map.grid != 0 {
                g.g_game.players[g.am_map.plr].message = Some("Grid ON");
            } else {
                g.g_game.players[g.am_map.plr].message = Some("Grid OFF");
            }
        } else if key == g.m_controls.key_map_mark {
            let buffer = ::alloc::format!("{} {}", "Marked Spot", g.am_map.markpointnum);
            g.g_game.players[g.am_map.plr].message = Some(crate::cstr::intern(g, &buffer));
            AM_addMark(g);
        } else if key == g.m_controls.key_map_clearmark {
            AM_clearMarks(g);
            g.g_game.players[g.am_map.plr].message = Some("All Marks Cleared");
        } else {
            rc = false;
        }
        if g.g_game.deathmatch == 0 && cht_CheckCheat(&mut g.am_map.cheat_amap, ev.data2 as i8) {
            rc = false;
            g.am_map.cheating = (g.am_map.cheating + 1) % 3;
        }
    } else if ev.type_0 == ev_keyup {
        rc = false;
        key = ev.data1;
        if key == g.m_controls.key_map_east || key == g.m_controls.key_map_west {
            if g.am_map.followplayer == 0 {
                g.am_map.m_paninc.x = Fixed(0);
            }
        } else if key == g.m_controls.key_map_north || key == g.m_controls.key_map_south {
            if g.am_map.followplayer == 0 {
                g.am_map.m_paninc.y = Fixed(0);
            }
        } else if key == g.m_controls.key_map_zoomout || key == g.m_controls.key_map_zoomin {
            g.am_map.mtof_zoommul = FRACUNIT;
            g.am_map.ftom_zoommul = FRACUNIT;
        }
    }
    rc
}
pub fn AM_changeWindowScale(g: &mut GameState) {
    g.am_map.scale_mtof = g.am_map.scale_mtof * g.am_map.mtof_zoommul;
    g.am_map.scale_ftom = FRACUNIT / g.am_map.scale_mtof;
    if g.am_map.scale_mtof < g.am_map.min_scale_mtof {
        AM_minOutWindowScale(g);
    } else if g.am_map.scale_mtof > g.am_map.max_scale_mtof {
        AM_maxOutWindowScale(g);
    } else {
        AM_activateNewScale(g);
    };
}
pub fn AM_doFollowPlayer(g: &mut GameState) {
    if g.am_map.f_oldloc.x != g.p_tick.mobj(g.g_game.players[g.am_map.plr].mo).x
        || g.am_map.f_oldloc.y != g.p_tick.mobj(g.g_game.players[g.am_map.plr].mo).y
    {
        g.am_map.m_x = ((Fixed(
            ((g.p_tick.mobj(g.g_game.players[g.am_map.plr].mo).x * g.am_map.scale_mtof) >> 16)
                << 16,
        )) * g.am_map.scale_ftom)
            - g.am_map.m_w / 2;
        g.am_map.m_y = ((Fixed(
            ((g.p_tick.mobj(g.g_game.players[g.am_map.plr].mo).y * g.am_map.scale_mtof) >> 16)
                << 16,
        )) * g.am_map.scale_ftom)
            - g.am_map.m_h / 2;
        g.am_map.m_x2 = g.am_map.m_x + g.am_map.m_w;
        g.am_map.m_y2 = g.am_map.m_y + g.am_map.m_h;
        g.am_map.f_oldloc.x = g.p_tick.mobj(g.g_game.players[g.am_map.plr].mo).x;
        g.am_map.f_oldloc.y = g.p_tick.mobj(g.g_game.players[g.am_map.plr].mo).y;
    }
}
pub fn AM_Ticker(g: &mut GameState) {
    if !g.am_map.automapactive {
        return;
    }
    g.am_map.amclock += 1;
    if g.am_map.followplayer != 0 {
        AM_doFollowPlayer(g);
    }
    if g.am_map.ftom_zoommul != FRACUNIT {
        AM_changeWindowScale(g);
    }
    if g.am_map.m_paninc.x != Fixed(0) || g.am_map.m_paninc.y != Fixed(0) {
        AM_changeWindowLoc(g);
    }
}
pub fn AM_clearFB(g: &mut GameState, color: i32) {
    let n = (g.am_map.f_w * g.am_map.f_h) as usize;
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
fn map_outcode(g: &GameState, p: mpoint_t) -> Outcode {
    let v = if p.y > g.am_map.m_y2 {
        Some(Edge::Top)
    } else if p.y < g.am_map.m_y {
        Some(Edge::Bottom)
    } else {
        None
    };
    let h = if p.x < g.am_map.m_x {
        Some(Edge::Left)
    } else if p.x > g.am_map.m_x2 {
        Some(Edge::Right)
    } else {
        None
    };
    Outcode::new(v, h)
}
fn screen_outcode(g: &GameState, p: fpoint_t) -> Outcode {
    let v = if p.y < 0 {
        Some(Edge::Top)
    } else if p.y >= g.am_map.f_h {
        Some(Edge::Bottom)
    } else {
        None
    };
    let h = if p.x < 0 {
        Some(Edge::Left)
    } else if p.x >= g.am_map.f_w {
        Some(Edge::Right)
    } else {
        None
    };
    Outcode::new(v, h)
}
pub fn AM_clipMline(g: &mut GameState, ml: &mline_t, fl: &mut fline_t) -> bool {
    let mut tmp: fpoint_t = fpoint_t { x: 0, y: 0 };
    let mut dx: i32;
    let mut dy: i32;
    if map_outcode(g, ml.a).shares_edge(map_outcode(g, ml.b)) {
        return false;
    }
    fl.a.x = g.am_map.f_x + (((ml.a.x - g.am_map.m_x) * g.am_map.scale_mtof) >> 16);
    fl.a.y =
        g.am_map.f_y + (g.am_map.f_h - (((ml.a.y - g.am_map.m_y) * g.am_map.scale_mtof) >> 16));
    fl.b.x = g.am_map.f_x + (((ml.b.x - g.am_map.m_x) * g.am_map.scale_mtof) >> 16);
    fl.b.y =
        g.am_map.f_y + (g.am_map.f_h - (((ml.b.y - g.am_map.m_y) * g.am_map.scale_mtof) >> 16));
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
                tmp.x = fl.a.x + dx * (fl.a.y - g.am_map.f_h) / dy;
                tmp.y = g.am_map.f_h - 1;
            }
            Some(Edge::Right) => {
                dy = fl.b.y - fl.a.y;
                dx = fl.b.x - fl.a.x;
                tmp.y = fl.a.y + dy * (g.am_map.f_w - 1 - fl.a.x) / dx;
                tmp.x = g.am_map.f_w - 1;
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
pub fn AM_drawFline(g: &mut GameState, fl: &fline_t, color: i32) {
    let mut x: i32;
    let mut y: i32;

    let mut d: i32;
    if fl.a.x < 0
        || fl.a.x >= g.am_map.f_w
        || fl.a.y < 0
        || fl.a.y >= g.am_map.f_h
        || fl.b.x < 0
        || fl.b.x >= g.am_map.f_w
        || fl.b.y < 0
        || fl.b.y >= g.am_map.f_h
    {
        host_eprint!(g, "g.am_map.fuck {} \r", g.am_map.fuck);
        g.am_map.fuck += 1;
        return;
    }
    let dx: i32 = fl.b.x - fl.a.x;
    let ax: i32 = 2 * (if dx < 0 { -dx } else { dx });
    let sx: i32 = if dx < 0 { -1 } else { 1 };
    let dy: i32 = fl.b.y - fl.a.y;
    let ay: i32 = 2 * (if dy < 0 { -dy } else { dy });
    let sy: i32 = if dy < 0 { -1 } else { 1 };
    x = fl.a.x;
    y = fl.a.y;
    if ax > ay {
        d = ay - ax / 2;
        loop {
            g.i_video.video[(y * g.am_map.f_w + x) as usize] = color as byte;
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
            g.i_video.video[(y * g.am_map.f_w + x) as usize] = color as byte;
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
pub fn AM_drawMline(g: &mut GameState, ml: &mline_t, color: i32) {
    let mut fl: fline_t = fline_t {
        a: fpoint_t { x: 0, y: 0 },
        b: fpoint_t { x: 0, y: 0 },
    };
    if AM_clipMline(g, ml, &mut fl) {
        AM_drawFline(g, &fl, color);
    }
}
pub fn AM_drawGrid(g: &mut GameState, color: i32) {
    let mut x: Fixed;
    let mut y: Fixed;
    let mut start: Fixed;
    let mut end: Fixed;
    let mut ml: mline_t = mline_t {
        a: mpoint_t {
            x: Fixed(0),
            y: Fixed(0),
        },
        b: mpoint_t {
            x: Fixed(0),
            y: Fixed(0),
        },
    };
    start = g.am_map.m_x;
    if (start - g.p_setup.bmaporgx) % (MAPBLOCKUNITS << FRACBITS) != Fixed(0) {
        start += Fixed(MAPBLOCKUNITS << FRACBITS)
            - (start - g.p_setup.bmaporgx) % (MAPBLOCKUNITS << FRACBITS);
    }
    end = g.am_map.m_x + g.am_map.m_w;
    ml.a.y = g.am_map.m_y;
    ml.b.y = g.am_map.m_y + g.am_map.m_h;
    x = start;
    while x < end {
        ml.a.x = x;
        ml.b.x = x;
        AM_drawMline(g, &ml, color);
        x += Fixed(MAPBLOCKUNITS << FRACBITS);
    }
    start = g.am_map.m_y;
    if (start - g.p_setup.bmaporgy) % (MAPBLOCKUNITS << FRACBITS) != Fixed(0) {
        start += Fixed(MAPBLOCKUNITS << FRACBITS)
            - (start - g.p_setup.bmaporgy) % (MAPBLOCKUNITS << FRACBITS);
    }
    end = g.am_map.m_y + g.am_map.m_h;
    ml.a.x = g.am_map.m_x;
    ml.b.x = g.am_map.m_x + g.am_map.m_w;
    y = start;
    while y < end {
        ml.a.y = y;
        ml.b.y = y;
        AM_drawMline(g, &ml, color);
        y += Fixed(MAPBLOCKUNITS << FRACBITS);
    }
}
pub fn AM_drawWalls(g: &mut GameState) {
    let mut i: i32;
    let mut l: mline_t = mline_t {
        a: mpoint_t {
            x: Fixed(0),
            y: Fixed(0),
        },
        b: mpoint_t {
            x: Fixed(0),
            y: Fixed(0),
        },
    };
    i = 0;
    while i < g.p_setup.numlines {
        l.a.x = (g.p_setup.lines[(i) as usize].v1).get(&g.p_setup).x;
        l.a.y = (g.p_setup.lines[(i) as usize].v1).get(&g.p_setup).y;
        l.b.x = (g.p_setup.lines[(i) as usize].v2).get(&g.p_setup).x;
        l.b.y = (g.p_setup.lines[(i) as usize].v2).get(&g.p_setup).y;
        if g.am_map.cheating != 0 || g.p_setup.lines[(i) as usize].flags as i32 & ML_MAPPED != 0 {
            if !(g.p_setup.lines[(i) as usize].flags as i32 & LINE_NEVERSEE != 0
                && g.am_map.cheating == 0)
            {
                if g.p_setup.lines[(i) as usize].backsector.is_none() {
                    {
                        let __a1 = WALLCOLORS + g.am_map.lightlev;
                        AM_drawMline(g, &l, __a1);
                    };
                } else if g.p_setup.lines[(i) as usize].special as i32 == 39 {
                    AM_drawMline(g, &l, WALLCOLORS + WALLRANGE / 2);
                } else if g.p_setup.lines[(i) as usize].flags as i32 & ML_SECRET != 0 {
                    if g.am_map.cheating != 0 {
                        {
                            let __a1 = SECRETWALLCOLORS + g.am_map.lightlev;
                            AM_drawMline(g, &l, __a1);
                        };
                    } else {
                        {
                            let __a1 = WALLCOLORS + g.am_map.lightlev;
                            AM_drawMline(g, &l, __a1);
                        };
                    }
                } else if (g.p_setup.lines[(i) as usize].backsector)
                    .get(&g.p_setup)
                    .floorheight
                    != (g.p_setup.lines[(i) as usize].frontsector)
                        .get(&g.p_setup)
                        .floorheight
                {
                    {
                        let __a1 = FDWALLCOLORS + g.am_map.lightlev;
                        AM_drawMline(g, &l, __a1);
                    };
                } else if (g.p_setup.lines[(i) as usize].backsector)
                    .get(&g.p_setup)
                    .ceilingheight
                    != (g.p_setup.lines[(i) as usize].frontsector)
                        .get(&g.p_setup)
                        .ceilingheight
                {
                    {
                        let __a1 = CDWALLCOLORS + g.am_map.lightlev;
                        AM_drawMline(g, &l, __a1);
                    };
                } else if g.am_map.cheating != 0 {
                    {
                        let __a1 = TSWALLCOLORS + g.am_map.lightlev;
                        AM_drawMline(g, &l, __a1);
                    };
                }
            }
        } else if g.g_game.players[g.am_map.plr].powers[pw_allmap as i32 as usize] != 0
            && g.p_setup.lines[(i) as usize].flags as i32 & LINE_NEVERSEE == 0
        {
            AM_drawMline(g, &l, GRAYS + 3);
        }
        i += 1;
    }
}
pub fn AM_rotate(g: &mut GameState, x: &mut Fixed, y: &mut Fixed, a: Angle) {
    let tmpx: Fixed = ((*x) * Fixed(a.cos(&g.tables))) - ((*y) * Fixed(a.sin(&g.tables)));
    *y = ((*x) * Fixed(a.sin(&g.tables))) + ((*y) * Fixed(a.cos(&g.tables)));
    *x = tmpx;
}
pub fn AM_drawLineCharacter(
    g: &mut GameState,
    lineguy: &[mline_t],
    scale: Fixed,
    angle: Angle,
    color: i32,
    x: Fixed,
    y: Fixed,
) {
    let mut i: i32;
    let mut l: mline_t = mline_t {
        a: mpoint_t {
            x: Fixed(0),
            y: Fixed(0),
        },
        b: mpoint_t {
            x: Fixed(0),
            y: Fixed(0),
        },
    };
    i = 0;
    while (i as usize) < lineguy.len() {
        l.a.x = lineguy[i as usize].a.x;
        l.a.y = lineguy[i as usize].a.y;
        if scale != Fixed(0) {
            l.a.x = scale * l.a.x;
            l.a.y = scale * l.a.y;
        }
        if angle != Angle(0) {
            AM_rotate(g, &mut l.a.x, &mut l.a.y, angle);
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
            AM_rotate(g, &mut l.b.x, &mut l.b.y, angle);
        }
        l.b.x += x;
        l.b.y += y;
        AM_drawMline(g, &l, color);
        i += 1;
    }
}
pub fn AM_drawPlayers(g: &mut GameState) {
    let mut i: i32;
    let mut p: usize;
    let their_colors: [i32; 4] = [GREENS, GRAYS, BROWNS, REDS];
    let mut their_color: i32 = -1;
    let mut color: i32;
    if !g.g_game.netgame {
        if g.am_map.cheating != 0 {
            {
                let __a0 = g.am_map.cheat_player_arrow;
                let __a3 = g.p_tick.mobj(g.g_game.players[g.am_map.plr].mo).angle;
                let __a5 = g.p_tick.mobj(g.g_game.players[g.am_map.plr].mo).x;
                let __a6 = g.p_tick.mobj(g.g_game.players[g.am_map.plr].mo).y;
                AM_drawLineCharacter(g, &__a0, Fixed(0), __a3, WHITE, __a5, __a6);
            };
        } else {
            {
                let __a0 = g.am_map.player_arrow;
                let __a3 = g.p_tick.mobj(g.g_game.players[g.am_map.plr].mo).angle;
                let __a5 = g.p_tick.mobj(g.g_game.players[g.am_map.plr].mo).x;
                let __a6 = g.p_tick.mobj(g.g_game.players[g.am_map.plr].mo).y;
                AM_drawLineCharacter(g, &__a0, Fixed(0), __a3, WHITE, __a5, __a6);
            };
        }
        return;
    }
    i = 0;
    while i < MAXPLAYERS {
        their_color += 1;
        p = (i) as usize;
        if !(g.g_game.deathmatch != 0 && !g.g_game.singledemo && p != g.am_map.plr)
            && !(!g.g_game.playeringame[i as usize])
        {
            if g.g_game.players[p].powers[pw_invisibility as i32 as usize] != 0 {
                color = 246;
            } else {
                color = their_colors[their_color as usize];
            }
            {
                let __a0 = g.am_map.player_arrow;
                let __a3 = g.p_tick.mobj(g.g_game.players[p].mo).angle;
                let __a5 = g.p_tick.mobj(g.g_game.players[p].mo).x;
                let __a6 = g.p_tick.mobj(g.g_game.players[p].mo).y;
                AM_drawLineCharacter(g, &__a0, Fixed(0), __a3, color, __a5, __a6);
            };
        }
        i += 1;
    }
}
pub fn AM_drawThings(g: &mut GameState, colors: i32, _colorrange: i32) {
    let mut i: i32;
    let mut t: MobjRef;
    i = 0;
    while i < g.p_setup.numsectors {
        t = g.p_setup.sectors[(i) as usize].thinglist;
        while !t.is_none() {
            let thintriangle_guy = THINTRIANGLE_GUY;
            {
                let __a4 = colors + g.am_map.lightlev;
                AM_drawLineCharacter(
                    g,
                    &thintriangle_guy,
                    Fixed(16) << FRACBITS,
                    {
                        let m = g.p_tick.mobj(t);
                        m.angle
                    },
                    __a4,
                    g.p_tick.mobj(t).x,
                    g.p_tick.mobj(t).y,
                );
            };
            t = g.p_tick.mobj(t).snext;
        }
        i += 1;
    }
}
pub fn AM_drawMarks(g: &mut GameState) {
    let mut i: i32;
    let mut fx: i32;
    let mut fy: i32;
    let mut w: i32;
    let mut h: i32;
    i = 0;
    while i < AM_NUMMARKPOINTS {
        if g.am_map.markpoints[i as usize].x != Fixed(-1) {
            w = 5;
            h = 6;
            fx = g.am_map.f_x
                + (((g.am_map.markpoints[i as usize].x - g.am_map.m_x) * g.am_map.scale_mtof)
                    >> 16);
            fy = g.am_map.f_y
                + (g.am_map.f_h
                    - (((g.am_map.markpoints[i as usize].y - g.am_map.m_y) * g.am_map.scale_mtof)
                        >> 16));
            if fx >= g.am_map.f_x
                && fx <= g.am_map.f_w - w
                && fy >= g.am_map.f_y
                && fy <= g.am_map.f_h - h
            {
                {
                    let __a2 = g.am_map.marknums[i as usize];
                    V_DrawPatch(g, fx, fy, __a2);
                };
            }
        }
        i += 1;
    }
}
pub fn AM_drawCrosshair(g: &mut GameState, color: i32) {
    let at = (g.am_map.f_w * (g.am_map.f_h + 1) / 2) as usize;
    g.i_video.video[at] = color as byte;
}
pub fn AM_Drawer(g: &mut GameState) {
    if !g.am_map.automapactive {
        return;
    }
    AM_clearFB(g, BACKGROUND);
    if g.am_map.grid != 0 {
        AM_drawGrid(g, GRIDCOLORS);
    }
    AM_drawWalls(g);
    AM_drawPlayers(g);
    if g.am_map.cheating == 2 {
        AM_drawThings(g, THINGCOLORS, THINGRANGE);
    }
    AM_drawCrosshair(g, XHAIRCOLORS);
    AM_drawMarks(g);
    {
        let __a0 = g.am_map.f_x;
        let __a1 = g.am_map.f_y;
        let __a2 = g.am_map.f_w;
        let __a3 = g.am_map.f_h;
        V_MarkRect(g, __a0, __a1, __a2, __a3);
    };
}
pub fn am_map_static_init(g: &mut GameState) {
    g.am_map.cheat_amap = cheatseq_t {
        sequence: *b"iddt\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        sequence_len: ::core::mem::size_of::<[i8; 5]>().wrapping_sub(1_usize),
        parameter_chars: 0,
        chars_read: 0_usize,
        param_chars_read: 0,
        parameter_buf: *b"\0\0\0\0\0",
    };
}

pub struct AmMapState {
    pub fuck: i32,
    pub bigstate: i32,
    pub lastepisode: i32,
    pub lastlevel: i32,
    pub player_arrow: [mline_t; 7],
    pub cheat_player_arrow: [mline_t; 16],
    pub cheating: i32,
    pub grid: i32,
    pub leveljuststarted: i32,
    pub automapactive: bool,
    pub finit_width: i32,
    pub finit_height: i32,
    pub f_x: i32,
    pub f_y: i32,
    pub f_w: i32,
    pub f_h: i32,
    pub lightlev: i32,
    pub amclock: i32,
    pub m_paninc: mpoint_t,
    pub mtof_zoommul: Fixed,
    pub ftom_zoommul: Fixed,
    pub m_y: Fixed,
    pub m_x: Fixed,
    pub m_y2: Fixed,
    pub m_x2: Fixed,
    pub m_w: Fixed,
    pub m_h: Fixed,
    pub min_x: Fixed,
    pub min_y: Fixed,
    pub max_x: Fixed,
    pub max_y: Fixed,
    pub max_w: Fixed,
    pub max_h: Fixed,
    pub min_w: Fixed,
    pub min_h: Fixed,
    pub min_scale_mtof: Fixed,
    pub max_scale_mtof: Fixed,
    pub old_m_h: Fixed,
    pub old_m_w: Fixed,
    pub old_m_y: Fixed,
    pub old_m_x: Fixed,
    pub f_oldloc: mpoint_t,
    pub scale_mtof: Fixed,
    pub scale_ftom: Fixed,
    pub plr: usize,
    pub marknums: [PatchH; 10],
    pub markpoints: [mpoint_t; 10],
    pub markpointnum: i32,
    pub followplayer: i32,
    pub cheat_amap: cheatseq_t,
    pub stopped: bool,
}
impl AmMapState {
    pub const fn new() -> Self {
        Self {
            fuck: 0,
            bigstate: 0,
            lastepisode: -1,
            lastlevel: -1,
            player_arrow: [
                mline_t {
                    a: mpoint_t {
                        x: Fixed(-R_0 + R_0 / 8),
                        y: Fixed(0),
                    },
                    b: mpoint_t {
                        x: Fixed(R_0),
                        y: Fixed(0),
                    },
                },
                mline_t {
                    a: mpoint_t {
                        x: Fixed(R_0),
                        y: Fixed(0),
                    },
                    b: mpoint_t {
                        x: Fixed(R_0 - R_0 / 2),
                        y: Fixed(R_0 / 4),
                    },
                },
                mline_t {
                    a: mpoint_t {
                        x: Fixed(R_0),
                        y: Fixed(0),
                    },
                    b: mpoint_t {
                        x: Fixed(R_0 - R_0 / 2),
                        y: Fixed(-R_0 / 4),
                    },
                },
                mline_t {
                    a: mpoint_t {
                        x: Fixed(-R_0 + R_0 / 8),
                        y: Fixed(0),
                    },
                    b: mpoint_t {
                        x: Fixed(-R_0 - R_0 / 8),
                        y: Fixed(R_0 / 4),
                    },
                },
                mline_t {
                    a: mpoint_t {
                        x: Fixed(-R_0 + R_0 / 8),
                        y: Fixed(0),
                    },
                    b: mpoint_t {
                        x: Fixed(-R_0 - R_0 / 8),
                        y: Fixed(-R_0 / 4),
                    },
                },
                mline_t {
                    a: mpoint_t {
                        x: Fixed(-R_0 + 3 * R_0 / 8),
                        y: Fixed(0),
                    },
                    b: mpoint_t {
                        x: Fixed(-R_0 + R_0 / 8),
                        y: Fixed(R_0 / 4),
                    },
                },
                mline_t {
                    a: mpoint_t {
                        x: Fixed(-R_0 + 3 * R_0 / 8),
                        y: Fixed(0),
                    },
                    b: mpoint_t {
                        x: Fixed(-R_0 + R_0 / 8),
                        y: Fixed(-R_0 / 4),
                    },
                },
            ],
            cheat_player_arrow: [
                mline_t {
                    a: mpoint_t {
                        x: Fixed(-R_1 + R_1 / 8),
                        y: Fixed(0),
                    },
                    b: mpoint_t {
                        x: Fixed(R_1),
                        y: Fixed(0),
                    },
                },
                mline_t {
                    a: mpoint_t {
                        x: Fixed(R_1),
                        y: Fixed(0),
                    },
                    b: mpoint_t {
                        x: Fixed(R_1 - R_1 / 2),
                        y: Fixed(R_1 / 6),
                    },
                },
                mline_t {
                    a: mpoint_t {
                        x: Fixed(R_1),
                        y: Fixed(0),
                    },
                    b: mpoint_t {
                        x: Fixed(R_1 - R_1 / 2),
                        y: Fixed(-R_1 / 6),
                    },
                },
                mline_t {
                    a: mpoint_t {
                        x: Fixed(-R_1 + R_1 / 8),
                        y: Fixed(0),
                    },
                    b: mpoint_t {
                        x: Fixed(-R_1 - R_1 / 8),
                        y: Fixed(R_1 / 6),
                    },
                },
                mline_t {
                    a: mpoint_t {
                        x: Fixed(-R_1 + R_1 / 8),
                        y: Fixed(0),
                    },
                    b: mpoint_t {
                        x: Fixed(-R_1 - R_1 / 8),
                        y: Fixed(-R_1 / 6),
                    },
                },
                mline_t {
                    a: mpoint_t {
                        x: Fixed(-R_1 + 3 * R_1 / 8),
                        y: Fixed(0),
                    },
                    b: mpoint_t {
                        x: Fixed(-R_1 + R_1 / 8),
                        y: Fixed(R_1 / 6),
                    },
                },
                mline_t {
                    a: mpoint_t {
                        x: Fixed(-R_1 + 3 * R_1 / 8),
                        y: Fixed(0),
                    },
                    b: mpoint_t {
                        x: Fixed(-R_1 + R_1 / 8),
                        y: Fixed(-R_1 / 6),
                    },
                },
                mline_t {
                    a: mpoint_t {
                        x: Fixed(-R_1 / 2),
                        y: Fixed(0),
                    },
                    b: mpoint_t {
                        x: Fixed(-R_1 / 2),
                        y: Fixed(-R_1 / 6),
                    },
                },
                mline_t {
                    a: mpoint_t {
                        x: Fixed(-R_1 / 2),
                        y: Fixed(-R_1 / 6),
                    },
                    b: mpoint_t {
                        x: Fixed(-R_1 / 2 + R_1 / 6),
                        y: Fixed(-R_1 / 6),
                    },
                },
                mline_t {
                    a: mpoint_t {
                        x: Fixed(-R_1 / 2 + R_1 / 6),
                        y: Fixed(-R_1 / 6),
                    },
                    b: mpoint_t {
                        x: Fixed(-R_1 / 2 + R_1 / 6),
                        y: Fixed(R_1 / 4),
                    },
                },
                mline_t {
                    a: mpoint_t {
                        x: Fixed(-R_1 / 6),
                        y: Fixed(0),
                    },
                    b: mpoint_t {
                        x: Fixed(-R_1 / 6),
                        y: Fixed(-R_1 / 6),
                    },
                },
                mline_t {
                    a: mpoint_t {
                        x: Fixed(-R_1 / 6),
                        y: Fixed(-R_1 / 6),
                    },
                    b: mpoint_t {
                        x: Fixed(0),
                        y: Fixed(-R_1 / 6),
                    },
                },
                mline_t {
                    a: mpoint_t {
                        x: Fixed(0),
                        y: Fixed(-R_1 / 6),
                    },
                    b: mpoint_t {
                        x: Fixed(0),
                        y: Fixed(R_1 / 4),
                    },
                },
                mline_t {
                    a: mpoint_t {
                        x: Fixed(R_1 / 6),
                        y: Fixed(R_1 / 4),
                    },
                    b: mpoint_t {
                        x: Fixed(R_1 / 6),
                        y: Fixed(-R_1 / 7),
                    },
                },
                mline_t {
                    a: mpoint_t {
                        x: Fixed(R_1 / 6),
                        y: Fixed(-R_1 / 7),
                    },
                    b: mpoint_t {
                        x: Fixed(R_1 / 6 + R_1 / 32),
                        y: Fixed(-R_1 / 7 - R_1 / 32),
                    },
                },
                mline_t {
                    a: mpoint_t {
                        x: Fixed(R_1 / 6 + R_1 / 32),
                        y: Fixed(-R_1 / 7 - R_1 / 32),
                    },
                    b: mpoint_t {
                        x: Fixed(R_1 / 6 + R_1 / 10),
                        y: Fixed(-R_1 / 7),
                    },
                },
            ],
            cheating: 0,
            grid: 0,
            leveljuststarted: 1,
            automapactive: false,
            finit_width: SCREENWIDTH,
            finit_height: SCREENHEIGHT - 32,
            f_x: 0,
            f_y: 0,
            f_w: 0,
            f_h: 0,
            lightlev: 0,
            amclock: 0,
            m_paninc: mpoint_t {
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
            f_oldloc: mpoint_t {
                x: Fixed(0),
                y: Fixed(0),
            },
            scale_mtof: Fixed((INITSCALEMTOF) as i32),
            scale_ftom: Fixed(0),
            plr: 0,
            marknums: [PatchH::NONE; 10],
            markpoints: [mpoint_t {
                x: Fixed(0),
                y: Fixed(0),
            }; 10],
            markpointnum: 0,
            followplayer: 1,
            cheat_amap: cheatseq_t {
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

impl Default for AmMapState {
    fn default() -> Self {
        Self::new()
    }
}
