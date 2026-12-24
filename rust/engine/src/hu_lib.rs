//! Heads-up display widget library: text lines and input lines (C: hu_lib.c).
use crate::game::GameState;
use crate::overlay::Overlay;
use crate::prelude::*;
use crate::r_draw::video_erase;
use crate::types::*;
use crate::v_video::draw_patch_direct;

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

pub fn draw_text_line(g: &mut Overlay, l: &HuTextline, drawcursor: bool) {
    let mut x: i32 = l.x;
    for &ch in l.l.iter() {
        let c = ch.to_ascii_uppercase() as i32;
        if c != ' ' as i32 && c >= l.sc && c <= '_' as i32 {
            let patch = g.ui.hud.hu_font[(c - l.sc) as usize];
            let w = g.w_wad.patch_width(patch);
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
        if x + g.w_wad.patch_width(cursor) <= SCREENWIDTH {
            draw_patch_direct(g, x, l.y, cursor);
        }
    }
}
pub fn erase_text_line(g: &mut GameState, l: &mut HuTextline) {
    if !g.ui.automap.automapactive && g.renderer.draw.viewwindowx != 0 && l.needsupdate != 0 {
        let lh = g.w_wad.patch_height(g.ui.hud.hu_font[0]) + 1;
        let mut y = l.y;
        let mut yoffset = y * SCREENWIDTH;
        while y < l.y + lh {
            if y < g.renderer.draw.viewwindowy
                || y >= g.renderer.draw.viewwindowy + g.renderer.draw.viewheight
            {
                video_erase(&mut g.v_video, &mut g.i_video, yoffset as u32, SCREENWIDTH);
            } else {
                let vx = g.renderer.draw.viewwindowx;
                video_erase(&mut g.v_video, &mut g.i_video, yoffset as u32, vx);
                let off = (yoffset + vx + g.renderer.draw.viewwidth) as u32;
                video_erase(&mut g.v_video, &mut g.i_video, off, vx);
            }
            y += 1;
            yoffset += SCREENWIDTH;
        }
    }
    if l.needsupdate != 0 {
        l.needsupdate -= 1;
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

impl HuTextline {
    pub fn clear(&mut self) {
        self.l.clear();
        self.needsupdate = 1;
    }
    pub fn init(&mut self, x: i32, y: i32, sc: i32) {
        self.x = x;
        self.y = y;
        self.sc = sc;
        self.clear();
    }
    pub fn add_char(&mut self, ch: u8) -> bool {
        if self.l.len() as i32 == HU_MAXLINELENGTH {
            return false;
        }
        self.l.push(ch);
        self.needsupdate = 4;
        true
    }
    pub fn del_char(&mut self) -> bool {
        if self.l.pop().is_none() {
            return false;
        }
        self.needsupdate = 4;
        true
    }
}

impl HuStext {
    pub fn init(&mut self, x: i32, y: i32, h: i32, font_height: i32, startchar: i32) {
        self.h = h;
        self.laston = true;
        self.cl = 0;
        for i in 0..h {
            self.l[i as usize].init(x, y - i * (font_height + 1), startchar);
        }
    }
    pub fn add_line(&mut self) {
        self.cl += 1;
        if self.cl == self.h {
            self.cl = 0;
        }
        self.l[self.cl as usize].clear();
        for i in 0..self.h {
            self.l[i as usize].needsupdate = 4;
        }
    }
    pub fn add_message(&mut self, prefix: Option<&str>, msg: &str) {
        self.add_line();
        for b in prefix.unwrap_or("").bytes().chain(msg.bytes()) {
            self.l[self.cl as usize].add_char(b);
        }
    }
}

impl HuItext {
    pub fn init(&mut self, x: i32, y: i32, startchar: i32) {
        self.lm = 0;
        self.laston = true;
        self.l.init(x, y, startchar);
    }
    pub fn del_char(&mut self) {
        if self.l.l.len() as i32 != self.lm {
            self.l.del_char();
        }
    }
    pub fn reset(&mut self) {
        self.lm = 0;
        self.l.clear();
    }
    pub fn key_in(&mut self, ch: u8) -> bool {
        let ch = ch.to_ascii_uppercase();
        if (b' '..=b'_').contains(&ch) {
            self.l.add_char(ch);
        } else if ch == KEY_BACKSPACE {
            self.del_char();
        } else if ch != KEY_ENTER {
            return false;
        }
        true
    }
}
