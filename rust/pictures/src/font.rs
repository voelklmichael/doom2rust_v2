//! The small font.
use crate::canvas::{Canvas, SCREEN_WIDTH};
use doom_sim::prelude::*;
use doom_wad::{Patch, Wad};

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
                if x + width > SCREEN_WIDTH {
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
