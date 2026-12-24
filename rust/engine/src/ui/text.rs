//! The font, and lines of text on the HUD (C: hu_lib.c).
use crate::prelude::*;
use crate::render::draw::Border;
use crate::render::view::ViewWindow;
use crate::types::*;
use crate::ui::canvas::Canvas;
use crate::wad::{Patch, Wad};

/// The small font of the menus, the messages and the finale: one patch for each character from `!` to `_`.
pub struct Font {
    /// Empty until the WAD is loaded.
    glyphs: Vec<Patch>,
}
impl Font {
    const FIRST: u8 = b'!';
    /// Width of a space, and of every character that the font does not have.
    const SPACE: i32 = 4;

    pub const fn new() -> Self {
        Self { glyphs: Vec::new() }
    }

    pub fn load(wad: &Wad) -> Self {
        Self {
            glyphs: (Self::FIRST..=b'_')
                .map(|character| wad.patch(&format!("STCFN{character:03}")))
                .collect(),
        }
    }

    /// The patch for `character`; small letters look like capital ones.
    fn glyph(&self, character: u8) -> Option<Patch> {
        let index = character.to_ascii_uppercase().checked_sub(Self::FIRST)?;
        self.glyphs.get(usize::from(index)).copied()
    }

    pub fn line_height(&self, wad: &Wad) -> i32 {
        self.glyphs
            .first()
            .map_or(0, |&glyph| wad.patch_height(glyph))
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

/// A line of text on the screen.
///
/// The view does not draw over its border, so the text there has to be erased when it changes. That is
/// done for a few frames after the change.
pub struct TextLine {
    x: i32,
    y: i32,
    text: String,
    /// Frames in which the line still has to be erased.
    stale: u32,
}
impl TextLine {
    pub const MAX_LENGTH: usize = 80;
    /// How many frames a line is erased after a change.
    const STALE: u32 = 4;

    pub const fn new() -> Self {
        Self {
            x: 0,
            y: 0,
            text: String::new(),
            stale: 0,
        }
    }

    /// An empty line at a new place.
    pub fn start(&mut self, (x, y): (i32, i32)) {
        self.x = x;
        self.y = y;
        self.clear();
    }

    pub fn top(&self) -> i32 {
        self.y
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn clear(&mut self) {
        self.text.clear();
        self.stale = 1;
    }

    pub fn set_text(&mut self, prefix: &str, text: &str) {
        self.edit(|line| {
            line.clear();
            line.push_str(prefix);
            line.push_str(text);
            line.truncate(line.floor_char_boundary(Self::MAX_LENGTH));
        });
    }

    /// Changes the text, and returns what `change` returns.
    pub fn edit<R>(&mut self, change: impl FnOnce(&mut String) -> R) -> R {
        self.stale = Self::STALE;
        change(&mut self.text)
    }

    /// Draws the text with `end` behind it.
    pub fn draw(&self, canvas: &mut Canvas, font: &Font, end: &str) {
        let text = self.text.bytes().chain(end.bytes());
        font.draw(canvas, (self.x, self.y), 0, text);
    }

    /// Calls `erase` if the text on the screen is old.
    pub fn fade(&mut self, erase: impl FnOnce(&Self)) {
        if self.stale != 0 {
            erase(self);
            self.stale -= 1;
        }
    }
}

/// A line that is only shown at times.
pub struct ToggledLine {
    pub line: TextLine,
    shown: bool,
    was_shown: bool,
}
impl ToggledLine {
    pub const fn new() -> Self {
        Self {
            line: TextLine::new(),
            shown: false,
            was_shown: false,
        }
    }

    /// A hidden, empty line. What the last level showed there has to be erased.
    pub fn start(&mut self, at: (i32, i32)) {
        self.line.start(at);
        self.shown = false;
        self.was_shown = true;
    }

    pub fn is_shown(&self) -> bool {
        self.shown
    }

    pub fn show(&mut self) {
        self.shown = true;
    }

    pub fn hide(&mut self) {
        self.shown = false;
    }

    pub fn draw(&self, canvas: &mut Canvas, font: &Font, end: &str) {
        if self.shown {
            self.line.draw(canvas, font, end);
        }
    }

    pub fn fade(&mut self, erase: impl FnOnce(&TextLine)) {
        if self.was_shown && !self.shown {
            self.line.stale = TextLine::STALE;
        }
        self.was_shown = self.shown;
        self.line.fade(erase);
    }
}

/// Shows the border again in `height` rows from `top` on, on both sides of the view or, above and below
/// it, in the whole row.
pub fn erase_rows(view: &ViewWindow, border: &Border, video: &mut [u8], top: i32, height: i32) {
    let view_rows = view.top..view.top + view.height;
    for y in top..top + height {
        let row = (y * SCREENWIDTH) as usize;
        if view_rows.contains(&y) {
            let side = view.left as usize;
            border.show(video, row..row + side);
            // in low detail this is too far to the left, as in vanilla
            let right = row + side + view.columns as usize;
            border.show(video, right..right + side);
        } else {
            border.show(video, row..row + SCREENWIDTH as usize);
        }
    }
}
