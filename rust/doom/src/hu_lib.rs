#![forbid(unsafe_code)]
//! Heads-up display widget library: text lines and input lines (C: hu_lib.c).
use crate::src::game::GameState;
use crate::src::r_draw::R_VideoErase;
use crate::src::v_video::V_DrawPatchDirect;
#[allow(unused_imports)]
use crate::src::w_wad::{
    patch_height, patch_leftoffset, patch_topoffset, patch_width, PatchH, W_Patch, W_PatchNum,
};
use crate::types::*;

pub const KEY_ENTER: i32 = 13;
pub const KEY_BACKSPACE: i32 = 0x7f_i32;

/// One line of HUD text (owned bytes; vanilla used an 81 byte buffer, `HU_MAXLINELENGTH` = 80).
/// The font is always `g.hu_stuff.hu_font`.
#[derive(Clone, Default)]
pub struct hu_textline_t {
    pub x: i32,
    pub y: i32,
    pub sc: i32,
    pub l: Vec<u8>,
    pub needsupdate: i32,
}
impl hu_textline_t {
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
pub struct hu_stext_t {
    pub l: [hu_textline_t; 4],
    pub h: i32,
    pub cl: i32,
    pub laston: bool,
}
const HU_EMPTY_LINE: hu_textline_t = hu_textline_t::new();
impl hu_stext_t {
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
pub struct hu_itext_t {
    pub l: hu_textline_t,
    pub lm: i32,
    pub laston: bool,
}
impl hu_itext_t {
    pub const fn new() -> Self {
        Self {
            l: hu_textline_t::new(),
            lm: 0,
            laston: false,
        }
    }
}

pub fn HUlib_clearTextLine(t: &mut hu_textline_t) {
    t.l.clear();
    t.needsupdate = true_0;
}
pub fn HUlib_initTextLine(t: &mut hu_textline_t, x: i32, y: i32, sc: i32) {
    t.x = x;
    t.y = y;
    t.sc = sc;
    HUlib_clearTextLine(t);
}
pub fn HUlib_addCharToTextLine(t: &mut hu_textline_t, ch: u8) -> bool {
    if t.l.len() as i32 == HU_MAXLINELENGTH {
        return false;
    }
    t.l.push(ch);
    t.needsupdate = 4;
    true
}
pub fn HUlib_delCharFromTextLine(t: &mut hu_textline_t) -> bool {
    if t.l.pop().is_none() {
        return false;
    }
    t.needsupdate = 4;
    true
}
pub fn HUlib_drawTextLine(g: &mut GameState, l: &hu_textline_t, drawcursor: bool) {
    let mut x: i32 = l.x;
    for &ch in l.l.iter() {
        let c = ch.to_ascii_uppercase() as i32;
        if c != ' ' as i32 && c >= l.sc && c <= '_' as i32 {
            let patch = g.hu_stuff.hu_font[(c - l.sc) as usize];
            let w = patch_width(g, patch);
            if x + w > SCREENWIDTH {
                break;
            }
            V_DrawPatchDirect(g, x, l.y, patch);
            x += w;
        } else {
            x += 4;
            if x >= SCREENWIDTH {
                break;
            }
        }
    }
    if drawcursor {
        let cursor = g.hu_stuff.hu_font[('_' as i32 - l.sc) as usize];
        if x + patch_width(g, cursor) <= SCREENWIDTH {
            V_DrawPatchDirect(g, x, l.y, cursor);
        }
    }
}
pub fn HUlib_eraseTextLine(g: &mut GameState, l: &mut hu_textline_t) {
    if !g.am_map.automapactive && g.r_draw.viewwindowx != 0 && l.needsupdate != 0 {
        let lh = patch_height(g, g.hu_stuff.hu_font[0]) + 1;
        let mut y = l.y;
        let mut yoffset = y * SCREENWIDTH;
        while y < l.y + lh {
            if y < g.r_draw.viewwindowy || y >= g.r_draw.viewwindowy + g.r_draw.viewheight {
                R_VideoErase(g, yoffset as u32, SCREENWIDTH);
            } else {
                let vx = g.r_draw.viewwindowx;
                R_VideoErase(g, yoffset as u32, vx);
                let off = (yoffset + vx + g.r_draw.viewwidth) as u32;
                R_VideoErase(g, off, vx);
            }
            y += 1;
            yoffset += SCREENWIDTH;
        }
    }
    if l.needsupdate != 0 {
        l.needsupdate -= 1;
    }
}
pub fn HUlib_initSText(
    s: &mut hu_stext_t,
    x: i32,
    y: i32,
    h: i32,
    font_height: i32,
    startchar: i32,
) {
    s.h = h;
    s.laston = true;
    s.cl = 0;
    for i in 0..h {
        HUlib_initTextLine(
            &mut s.l[i as usize],
            x,
            y - i * (font_height + 1),
            startchar,
        );
    }
}
pub fn HUlib_addLineToSText(s: &mut hu_stext_t) {
    s.cl += 1;
    if s.cl == s.h {
        s.cl = 0;
    }
    HUlib_clearTextLine(&mut s.l[s.cl as usize]);
    for i in 0..s.h {
        s.l[i as usize].needsupdate = 4;
    }
}
pub fn HUlib_addMessageToSText(s: &mut hu_stext_t, prefix: Option<&str>, msg: &str) {
    HUlib_addLineToSText(s);
    for b in prefix.unwrap_or("").bytes().chain(msg.bytes()) {
        HUlib_addCharToTextLine(&mut s.l[s.cl as usize], b);
    }
}
pub fn HUlib_drawSText(g: &mut GameState, s: &hu_stext_t, on: bool) {
    if !on {
        return;
    }
    for i in 0..s.h {
        let mut idx = s.cl - i;
        if idx < 0 {
            idx += s.h;
        }
        HUlib_drawTextLine(g, &s.l[idx as usize], false);
    }
}
pub fn HUlib_eraseSText(g: &mut GameState, s: &mut hu_stext_t, on: bool) {
    for i in 0..s.h {
        if s.laston && !on {
            s.l[i as usize].needsupdate = 4;
        }
        HUlib_eraseTextLine(g, &mut s.l[i as usize]);
    }
    s.laston = on;
}
pub fn HUlib_initIText(it: &mut hu_itext_t, x: i32, y: i32, startchar: i32) {
    it.lm = 0;
    it.laston = true;
    HUlib_initTextLine(&mut it.l, x, y, startchar);
}
pub fn HUlib_delCharFromIText(it: &mut hu_itext_t) {
    if it.l.l.len() as i32 != it.lm {
        HUlib_delCharFromTextLine(&mut it.l);
    }
}
pub fn HUlib_resetIText(it: &mut hu_itext_t) {
    it.lm = 0;
    HUlib_clearTextLine(&mut it.l);
}
pub fn HUlib_keyInIText(it: &mut hu_itext_t, ch: u8) -> bool {
    let ch = ch.to_ascii_uppercase();
    if ch as i32 >= ' ' as i32 && ch as i32 <= '_' as i32 {
        HUlib_addCharToTextLine(&mut it.l, ch);
    } else if ch as i32 == KEY_BACKSPACE {
        HUlib_delCharFromIText(it);
    } else if ch as i32 != KEY_ENTER {
        return false;
    }
    true
}
pub fn HUlib_drawIText(g: &mut GameState, it: &hu_itext_t, on: bool) {
    if !on {
        return;
    }
    HUlib_drawTextLine(g, &it.l, true);
}
pub fn HUlib_eraseIText(g: &mut GameState, it: &mut hu_itext_t, on: bool) {
    if it.laston && !on {
        it.l.needsupdate = 4;
    }
    HUlib_eraseTextLine(g, &mut it.l);
    it.laston = on;
}
