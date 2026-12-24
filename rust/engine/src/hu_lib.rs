//! Heads-up display widget library: text lines and input lines (C: hu_lib.c).
use crate::game::GameState;
use crate::prelude::*;
use crate::r_draw::video_erase;
use crate::types::*;
use crate::v_video::Canvas;
use crate::w_wad::{PatchH, Wad};

/// The small font of the menus, the messages and the finale: one patch for each character from `!` to `_`.
pub struct Font {
    glyphs: [PatchH; 63],
}
impl Font {
    const FIRST: u8 = b'!';
    /// Width of a space, and of every character that the font does not have.
    const SPACE: i32 = 4;

    pub const fn new() -> Self {
        Self {
            glyphs: [PatchH::NONE; 63],
        }
    }

    pub fn load(wad: &Wad) -> Self {
        Self {
            glyphs: core::array::from_fn(|i| {
                wad.patch(&format!("STCFN{:03}", usize::from(Self::FIRST) + i))
            }),
        }
    }

    /// The patch for `character`; small letters look like capital ones.
    fn glyph(&self, character: u8) -> Option<PatchH> {
        let index = character.to_ascii_uppercase().checked_sub(Self::FIRST)?;
        self.glyphs.get(usize::from(index)).copied()
    }

    pub fn line_height(&self, wad: &Wad) -> i32 {
        wad.patch_height(self.glyphs[0])
    }

    /// Width of a text of one line.
    pub fn text_width(&self, wad: &Wad, text: &str) -> i32 {
        text.bytes()
            .map(|character| match self.glyph(character) {
                Some(glyph) => wad.patch_width(glyph),
                None => Self::SPACE,
            })
            .sum()
    }

    pub fn text_height(&self, wad: &Wad, text: &str) -> i32 {
        let newlines = text.bytes().filter(|&b| b == b'\n').count();
        self.line_height(wad) * (1 + newlines as i32)
    }

    /// Draws `text` from (`left`, `y`) on, with lines `line_step` apart, up to the first character
    /// that does not fit on the screen. Returns where the next character of the last line would be.
    pub fn draw(
        &self,
        canvas: &mut Canvas,
        (left, mut y): (i32, i32),
        line_step: i32,
        text: impl IntoIterator<Item = u8>,
    ) -> i32 {
        let mut x = left;
        for character in text {
            if character == b'\n' {
                x = left;
                y += line_step;
            } else if let Some(glyph) = self.glyph(character) {
                let width = canvas.wad.patch_width(glyph);
                if x + width > SCREENWIDTH {
                    break;
                }
                canvas.draw(x, y, glyph);
                x += width;
            } else {
                x += Self::SPACE;
            }
        }
        x
    }
}

/// One line of HUD text (owned bytes; vanilla used an 81 byte buffer, `HU_MAXLINELENGTH` = 80).
#[derive(Clone, Default)]
pub struct HuTextline {
    pub x: i32,
    pub y: i32,
    pub l: Vec<u8>,
    pub needsupdate: i32,
}
impl HuTextline {
    pub const fn new() -> Self {
        Self {
            x: 0,
            y: 0,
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

pub fn draw_text_line(canvas: &mut Canvas, font: &Font, l: &HuTextline, drawcursor: bool) {
    let cursor = drawcursor.then_some(b'_');
    font.draw(canvas, (l.x, l.y), 0, l.l.iter().copied().chain(cursor));
}
pub fn erase_text_line(g: &mut GameState, l: &mut HuTextline) {
    if !g.ui.automap.automapactive && g.renderer.draw.viewwindowx != 0 && l.needsupdate != 0 {
        let lh = g.ui.font.line_height(&g.w_wad) + 1;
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
pub fn draw_s_text(canvas: &mut Canvas, font: &Font, s: &HuStext, on: bool) {
    if !on {
        return;
    }
    for i in 0..s.h {
        let mut idx = s.cl - i;
        if idx < 0 {
            idx += s.h;
        }
        draw_text_line(canvas, font, &s.l[idx as usize], false);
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
pub fn draw_i_text(canvas: &mut Canvas, font: &Font, it: &HuItext, on: bool) {
    if !on {
        return;
    }
    draw_text_line(canvas, font, &it.l, true);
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
    pub fn init(&mut self, x: i32, y: i32) {
        self.x = x;
        self.y = y;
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
    pub fn init(&mut self, x: i32, y: i32, h: i32, font_height: i32) {
        self.h = h;
        self.laston = true;
        self.cl = 0;
        for i in 0..h {
            self.l[i as usize].init(x, y - i * (font_height + 1));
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
    pub fn init(&mut self, x: i32, y: i32) {
        self.lm = 0;
        self.laston = true;
        self.l.init(x, y);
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
