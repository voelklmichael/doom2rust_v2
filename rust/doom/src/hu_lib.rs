use crate::types::*;
#[allow(unused_imports)]
use crate::src::w_wad::{PatchH, W_Patch, W_PatchNum, patch_width, patch_height, patch_leftoffset, patch_topoffset};
use crate::src::r_draw::{R_VideoErase};
use crate::src::v_video::{V_DrawPatchDirect};
use crate::src::game::{GameState};

pub const KEY_ENTER: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const KEY_BACKSPACE: ::core::ffi::c_int = 0x7f as ::core::ffi::c_int;

/// One line of HUD text (owned bytes; vanilla used an 81 byte buffer, `HU_MAXLINELENGTH` = 80).
/// The font is always `g.hu_stuff.hu_font`.
#[derive(Clone, Default)]
pub struct hu_textline_t {
    pub x: ::core::ffi::c_int,
    pub y: ::core::ffi::c_int,
    pub sc: ::core::ffi::c_int,
    pub l: Vec<u8>,
    pub needsupdate: ::core::ffi::c_int,
}
impl hu_textline_t {
    pub const fn new() -> Self {
        Self { x: 0, y: 0, sc: 0, l: Vec::new(), needsupdate: 0 }
    }
}
/// Scrolling text. Whether it is shown (`on`) is passed by the caller.
#[derive(Clone, Default)]
pub struct hu_stext_t {
    pub l: [hu_textline_t; 4],
    pub h: ::core::ffi::c_int,
    pub cl: ::core::ffi::c_int,
    pub laston: boolean,
}
const HU_EMPTY_LINE: hu_textline_t = hu_textline_t::new();
impl hu_stext_t {
    pub const fn new() -> Self {
        Self { l: [HU_EMPTY_LINE; 4], h: 0, cl: 0, laston: 0 }
    }
}
/// Input text.
#[derive(Clone, Default)]
pub struct hu_itext_t {
    pub l: hu_textline_t,
    pub lm: ::core::ffi::c_int,
    pub laston: boolean,
}
impl hu_itext_t {
    pub const fn new() -> Self {
        Self { l: hu_textline_t::new(), lm: 0, laston: 0 }
    }
}

pub fn HUlib_clearTextLine(t: &mut hu_textline_t) {
    t.l.clear();
    t.needsupdate = true_0;
}
pub fn HUlib_initTextLine(t: &mut hu_textline_t, x: ::core::ffi::c_int, y: ::core::ffi::c_int, sc: ::core::ffi::c_int) {
    t.x = x;
    t.y = y;
    t.sc = sc;
    HUlib_clearTextLine(t);
}
pub fn HUlib_addCharToTextLine(t: &mut hu_textline_t, ch: u8) -> boolean {
    if t.l.len() as ::core::ffi::c_int == HU_MAXLINELENGTH {
        return false_0 as boolean;
    }
    t.l.push(ch);
    t.needsupdate = 4;
    true_0 as boolean
}
pub fn HUlib_delCharFromTextLine(t: &mut hu_textline_t) -> boolean {
    if t.l.pop().is_none() {
        return false_0 as boolean;
    }
    t.needsupdate = 4;
    true_0 as boolean
}
pub unsafe fn HUlib_drawTextLine(g: &mut GameState, l: &hu_textline_t, drawcursor: boolean) {
    let mut x: ::core::ffi::c_int = l.x;
    for &ch in l.l.iter() {
        let c = ch.to_ascii_uppercase() as ::core::ffi::c_int;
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
    if drawcursor != 0 {
        let cursor = g.hu_stuff.hu_font[('_' as i32 - l.sc) as usize];
        if x + patch_width(g, cursor) <= SCREENWIDTH {
            V_DrawPatchDirect(g, x, l.y, cursor);
        }
    }
}
pub unsafe fn HUlib_eraseTextLine(g: &mut GameState, l: &mut hu_textline_t) {
    if g.am_map.automapactive == 0 && g.r_draw.viewwindowx != 0 && l.needsupdate != 0 {
        let lh = patch_height(g, g.hu_stuff.hu_font[0]) + 1;
        let mut y = l.y;
        let mut yoffset = y * SCREENWIDTH;
        while y < l.y + lh {
            if y < g.r_draw.viewwindowy || y >= g.r_draw.viewwindowy + g.r_draw.viewheight {
                R_VideoErase(g, yoffset as ::core::ffi::c_uint, SCREENWIDTH);
            } else {
                let vx = g.r_draw.viewwindowx;
                R_VideoErase(g, yoffset as ::core::ffi::c_uint, vx);
                let off = (yoffset + vx + g.r_draw.viewwidth) as ::core::ffi::c_uint;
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
pub fn HUlib_initSText(s: &mut hu_stext_t, x: ::core::ffi::c_int, y: ::core::ffi::c_int, h: ::core::ffi::c_int, font_height: ::core::ffi::c_int, startchar: ::core::ffi::c_int) {
    s.h = h;
    s.laston = true_0 as boolean;
    s.cl = 0;
    for i in 0..h {
        HUlib_initTextLine(&mut s.l[i as usize], x, y - i * (font_height + 1), startchar);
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
pub unsafe fn HUlib_drawSText(g: &mut GameState, s: &hu_stext_t, on: bool) {
    if !on {
        return;
    }
    for i in 0..s.h {
        let mut idx = s.cl - i;
        if idx < 0 {
            idx += s.h;
        }
        HUlib_drawTextLine(g, &s.l[idx as usize], false_0 as boolean);
    }
}
pub unsafe fn HUlib_eraseSText(g: &mut GameState, s: &mut hu_stext_t, on: bool) {
    for i in 0..s.h {
        if s.laston != 0 && !on {
            s.l[i as usize].needsupdate = 4;
        }
        HUlib_eraseTextLine(g, &mut s.l[i as usize]);
    }
    s.laston = on as boolean;
}
pub fn HUlib_initIText(it: &mut hu_itext_t, x: ::core::ffi::c_int, y: ::core::ffi::c_int, startchar: ::core::ffi::c_int) {
    it.lm = 0;
    it.laston = true_0 as boolean;
    HUlib_initTextLine(&mut it.l, x, y, startchar);
}
pub fn HUlib_delCharFromIText(it: &mut hu_itext_t) {
    if it.l.l.len() as ::core::ffi::c_int != it.lm {
        HUlib_delCharFromTextLine(&mut it.l);
    }
}
pub fn HUlib_resetIText(it: &mut hu_itext_t) {
    it.lm = 0;
    HUlib_clearTextLine(&mut it.l);
}
pub fn HUlib_keyInIText(it: &mut hu_itext_t, ch: u8) -> boolean {
    let ch = ch.to_ascii_uppercase();
    if ch as ::core::ffi::c_int >= ' ' as i32 && ch as ::core::ffi::c_int <= '_' as i32 {
        HUlib_addCharToTextLine(&mut it.l, ch);
    } else if ch as ::core::ffi::c_int == KEY_BACKSPACE {
        HUlib_delCharFromIText(it);
    } else if ch as ::core::ffi::c_int != KEY_ENTER {
        return false_0 as boolean;
    }
    true_0 as boolean
}
pub unsafe fn HUlib_drawIText(g: &mut GameState, it: &hu_itext_t, on: bool) {
    if !on {
        return;
    }
    HUlib_drawTextLine(g, &it.l, true_0 as boolean);
}
pub unsafe fn HUlib_eraseIText(g: &mut GameState, it: &mut hu_itext_t, on: bool) {
    if it.laston != 0 && !on {
        it.l.needsupdate = 4;
    }
    HUlib_eraseTextLine(g, &mut it.l);
    it.laston = on as boolean;
}
