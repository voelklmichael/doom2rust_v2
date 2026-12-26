//! Lines of text on the HUD (C: hu_lib.c).
use crate::prelude::*;
use crate::render::draw::Border;
use crate::render::view::ViewWindow;
use doom_pictures::canvas::Canvas;
use doom_pictures::font::Font;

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
pub fn erase_rows(view: &ViewWindow, border: &Border, canvas: &mut Canvas, top: i32, height: i32) {
    let view_rows = view.top..view.top + view.height;
    for y in top..top + height {
        if view_rows.contains(&y) {
            border.show(canvas, y, 0..view.left);
            // in low detail this is too far to the left, as in vanilla
            let right = view.left + (view.width >> view.detail_shift);
            border.show(canvas, y, right..right + view.left);
        } else {
            border.show(canvas, y, 0..SCREEN_WIDTH);
        }
    }
}
