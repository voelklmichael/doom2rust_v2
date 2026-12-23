//! Heads-up display widget library: text lines and input lines (C: hu_lib.c).
use crate::game::GameState;
use crate::overlay::Overlay;
use crate::prelude::*;
use crate::r_draw::video_erase;
use crate::types::*;
use crate::v_video::draw_patch_direct;
use crate::w_wad::{patch_height, patch_width};

/// One line of HUD text (owned bytes; vanilla used an 81 byte buffer, `HU_MAXLINELENGTH` = 80).
/// The font is always `g.ui.hud.hu_font`.
#[derive(Clone, Default)]
pub struct HuTextline {
    pub x: i32,
    pub y: i32,
    pub sc: i32,
    pub l: Vec<u8>,
    pub needsupdate: i32,
}
impl HuTextline {
    pub const fn new() -> Self {
        Self {
            x: 0,
            y: 0,
            sc: 0,
            l: Vec::new(),
            needsupdate: 0,
        }
    }
}
/// Scrolling text. Whether it is shown (`on`) is passed by the caller.
#[derive(Clone, Default)]
pub struct HuStext {
    pub l: [HuTextline; 4],
    pub h: i32,
    pub cl: i32,
    pub laston: bool,
}
const HU_EMPTY_LINE: HuTextline = HuTextline::new();
impl HuStext {
    pub const fn new() -> Self {
        Self {
            l: [HU_EMPTY_LINE; 4],
            h: 0,
            cl: 0,
            laston: false,
        }
    }
}
/// Input text.
#[derive(Clone, Default)]
pub struct HuItext {
    pub l: HuTextline,
    pub lm: i32,
    pub laston: bool,
}
impl HuItext {
    pub const fn new() -> Self {
        Self {
            l: HuTextline::new(),
            lm: 0,
            laston: false,
        }
    }
}

pub fn clear_text_line(t: &mut HuTextline) {
    t.l.clear();
    t.needsupdate = 1;
}
pub fn init_text_line(t: &mut HuTextline, x: i32, y: i32, sc: i32) {
    t.x = x;
    t.y = y;
    t.sc = sc;
    clear_text_line(t);
}
pub fn add_char_to_text_line(t: &mut HuTextline, ch: u8) -> bool {
    if t.l.len() as i32 == HU_MAXLINELENGTH {
        return false;
    }
    t.l.push(ch);
    t.needsupdate = 4;
    true
}
pub fn del_char_from_text_line(t: &mut HuTextline) -> bool {
    if t.l.pop().is_none() {
        return false;
    }
    t.needsupdate = 4;
    true
}
pub fn draw_text_line(g: &mut Overlay, l: &HuTextline, drawcursor: bool) {
    let mut x: i32 = l.x;
    for &ch in l.l.iter() {
        let c = ch.to_ascii_uppercase() as i32;
        if c != ' ' as i32 && c >= l.sc && c <= '_' as i32 {
            let patch = g.ui.hud.hu_font[(c - l.sc) as usize];
            let w = patch_width(&g.w_wad, patch);
            if x + w > SCREENWIDTH {
                break;
            }
            draw_patch_direct(g, x, l.y, patch);
            x += w;
        } else {
            x += 4;
            if x >= SCREENWIDTH {
                break;
            }
        }
    }
    if drawcursor {
        let cursor = g.ui.hud.hu_font[('_' as i32 - l.sc) as usize];
        if x + patch_width(&g.w_wad, cursor) <= SCREENWIDTH {
            draw_patch_direct(g, x, l.y, cursor);
        }
    }
}
pub fn erase_text_line(g: &mut GameState, l: &mut HuTextline) {
    if !g.ui.automap.automapactive && g.renderer.draw.viewwindowx != 0 && l.needsupdate != 0 {
        let lh = patch_height(&g.w_wad, g.ui.hud.hu_font[0]) + 1;
        let mut y = l.y;
        let mut yoffset = y * SCREENWIDTH;
        while y < l.y + lh {
            if y < g.renderer.draw.viewwindowy
                || y >= g.renderer.draw.viewwindowy + g.renderer.draw.viewheight
            {
                video_erase(g, yoffset as u32, SCREENWIDTH);
            } else {
                let vx = g.renderer.draw.viewwindowx;
                video_erase(g, yoffset as u32, vx);
                let off = (yoffset + vx + g.renderer.draw.viewwidth) as u32;
                video_erase(g, off, vx);
            }
            y += 1;
            yoffset += SCREENWIDTH;
        }
    }
    if l.needsupdate != 0 {
        l.needsupdate -= 1;
    }
}
pub fn init_s_text(s: &mut HuStext, x: i32, y: i32, h: i32, font_height: i32, startchar: i32) {
    s.h = h;
    s.laston = true;
    s.cl = 0;
    for i in 0..h {
        init_text_line(
            &mut s.l[i as usize],
            x,
            y - i * (font_height + 1),
            startchar,
        );
    }
}
pub fn add_line_to_s_text(s: &mut HuStext) {
    s.cl += 1;
    if s.cl == s.h {
        s.cl = 0;
    }
    clear_text_line(&mut s.l[s.cl as usize]);
    for i in 0..s.h {
        s.l[i as usize].needsupdate = 4;
    }
}
pub fn add_message_to_s_text(s: &mut HuStext, prefix: Option<&str>, msg: &str) {
    add_line_to_s_text(s);
    for b in prefix.unwrap_or("").bytes().chain(msg.bytes()) {
        add_char_to_text_line(&mut s.l[s.cl as usize], b);
    }
}
pub fn draw_s_text(g: &mut Overlay, s: &HuStext, on: bool) {
    if !on {
        return;
    }
    for i in 0..s.h {
        let mut idx = s.cl - i;
        if idx < 0 {
            idx += s.h;
        }
        draw_text_line(g, &s.l[idx as usize], false);
    }
}
pub fn erase_s_text(g: &mut GameState, s: &mut HuStext, on: bool) {
    for i in 0..s.h {
        if s.laston && !on {
            s.l[i as usize].needsupdate = 4;
        }
        erase_text_line(g, &mut s.l[i as usize]);
    }
    s.laston = on;
}
pub fn init_i_text(it: &mut HuItext, x: i32, y: i32, startchar: i32) {
    it.lm = 0;
    it.laston = true;
    init_text_line(&mut it.l, x, y, startchar);
}
pub fn del_char_from_i_text(it: &mut HuItext) {
    if it.l.l.len() as i32 != it.lm {
        del_char_from_text_line(&mut it.l);
    }
}
pub fn reset_i_text(it: &mut HuItext) {
    it.lm = 0;
    clear_text_line(&mut it.l);
}
pub fn key_in_i_text(it: &mut HuItext, ch: u8) -> bool {
    let ch = ch.to_ascii_uppercase();
    if (b' '..=b'_').contains(&ch) {
        add_char_to_text_line(&mut it.l, ch);
    } else if ch == KEY_BACKSPACE {
        del_char_from_i_text(it);
    } else if ch != KEY_ENTER {
        return false;
    }
    true
}
pub fn draw_i_text(g: &mut Overlay, it: &HuItext, on: bool) {
    if !on {
        return;
    }
    draw_text_line(g, &it.l, true);
}
pub fn erase_i_text(g: &mut GameState, it: &mut HuItext, on: bool) {
    if it.laston && !on {
        it.l.needsupdate = 4;
    }
    erase_text_line(g, &mut it.l);
    it.laston = on;
}

pub const HU_MAXLINELENGTH: i32 = 80;
