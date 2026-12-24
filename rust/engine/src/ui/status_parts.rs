//! What the status bar is made of: numbers and icons on a background (C: st_lib.c).
use crate::prelude::*;
use crate::ui::canvas::Canvas;
use crate::ui::status_bar::ST_HEIGHT;
use crate::ui::status_bar::ST_Y;
use crate::wad::{Patch, Wad};

/// The empty status bar, to erase numbers and icons with.
pub struct Background(Vec<u8>);
impl Background {
    pub const fn new() -> Self {
        Self(Vec::new())
    }

    /// Lets `draw` draw the background; the top of the status bar is at 0.
    pub fn paint(&mut self, wad: &Wad, draw: impl FnOnce(&mut Canvas)) {
        self.0.resize((SCREEN_WIDTH * ST_HEIGHT) as usize, 0);
        draw(&mut Canvas {
            pixels: &mut self.0,
            wad,
        });
    }

    /// Shows the background in a rectangle of the screen.
    pub fn restore(&self, canvas: &mut Canvas, (x, y): (i32, i32), size: (i32, i32)) {
        assert!(y >= ST_Y, "only the status bar has a background");
        canvas.copy_rect(&self.0, (x, y - ST_Y), size, (x, y));
    }
}

/// The patches of the digits 0 to 9 and of the minus sign.
pub struct Digits {
    pub digits: [Patch; 10],
    pub minus: Patch,
}
impl Digits {
    /// Draws `number` with its right edge at `right`, over the background; a missing number just erases
    /// the old one. Digits beyond `width` are left out, but a negative number becomes the lowest one that
    /// fits.
    pub fn draw(
        &self,
        canvas: &mut Canvas,
        background: &Background,
        (right, y): (i32, i32),
        width: i32,
        number: Option<i32>,
    ) {
        let digit_width = canvas.wad.patch_width(self.digits[0]);
        let height = canvas.wad.patch_height(self.digits[0]);
        let size = (width * digit_width, height);
        background.restore(canvas, (right - size.0, y), size);
        let Some(number) = number else {
            return;
        };
        let lowest = match width {
            2 => -9,
            3 => -99,
            _ => i32::MIN,
        };
        let mut rest = number.max(lowest).wrapping_abs();
        let mut x = right;
        for _ in 0..width {
            x -= digit_width;
            canvas.draw(x, y, self.digits[(rest % 10) as usize]);
            rest /= 10;
            if rest == 0 {
                break;
            }
        }
        if number < 0 {
            canvas.draw(x - 8, y, self.minus);
        }
    }
}

/// A place for one of several patches.
#[derive(Copy, Clone)]
pub struct Icon {
    x: i32,
    y: i32,
    /// The patch that is on the screen.
    shown: Option<Patch>,
}
impl Icon {
    pub const fn new((x, y): (i32, i32)) -> Self {
        Self { x, y, shown: None }
    }

    /// Forgets what is on the screen.
    pub fn reset(&mut self) {
        self.shown = None;
    }

    /// Shows `patch`, if it is not on the screen already or if everything is to be drawn again
    /// (`refresh`). Without a patch the old one stays.
    pub fn draw(
        &mut self,
        canvas: &mut Canvas,
        background: &Background,
        patch: Option<Patch>,
        refresh: bool,
    ) {
        let Some(patch) = patch else {
            return;
        };
        if self.shown == Some(patch) && !refresh {
            return;
        }
        if let Some(old) = self.shown {
            let wad = canvas.wad;
            let corner = (
                self.x - wad.patch_left_offset(old),
                self.y - wad.patch_top_offset(old),
            );
            let size = (wad.patch_width(old), wad.patch_height(old));
            background.restore(canvas, corner, size);
        }
        canvas.draw(self.x, self.y, patch);
        self.shown = Some(patch);
    }
}
