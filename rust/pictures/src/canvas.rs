//! Drawing of patches on the frame (C: v_video.c).
use alloc::vec::Vec;
use doom_wad::bytes::{read_i32, read_u8};
use doom_wad::{Patch, Wad};

pub const SCREEN_WIDTH: i32 = 320;
pub const SCREEN_HEIGHT: i32 = 200;

/// A patch that was drawn, and where its top left corner is on the screen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Drawn {
    pub lump: usize,
    pub left: i32,
    pub top: i32,
    pub is_flipped: bool,
}

/// A picture as wide as the screen, and the WAD with the patches to draw on it.
pub struct Canvas<'a> {
    pixels: &'a mut [u8],
    /// For each pixel whether something was drawn on it. Empty if nobody wants to know.
    covered: &'a mut [bool],
    /// How many pixels a pixel of the screen has in both directions. Places and sizes are those on the
    /// screen.
    scale: usize,
    /// Where patches are listed instead of drawn, if they are.
    list: Option<&'a mut Vec<Drawn>>,
    pub wad: &'a Wad,
}

/// Is the rectangle completely on the screen?
fn on_screen((x, y): (i32, i32), (width, height): (i32, i32)) -> bool {
    x >= 0 && x + width <= SCREEN_WIDTH && y >= 0 && y + height <= SCREEN_HEIGHT
}

fn offset(x: i32, y: i32) -> usize {
    (y * SCREEN_WIDTH + x) as usize
}

impl<'a> Canvas<'a> {
    pub fn new(pixels: &'a mut [u8], scale: usize, wad: &'a Wad) -> Self {
        Self {
            pixels,
            covered: &mut [],
            scale,
            list: None,
            wad,
        }
    }

    /// Marks the pixels that are drawn on from now on in `covered`, which has one entry for each pixel.
    pub fn marking(self, covered: &'a mut [bool]) -> Self {
        Self { covered, ..self }
    }

    /// Lists patches in `list` from now on instead of drawing them.
    pub fn listing(self, list: &'a mut Vec<Drawn>) -> Self {
        Self {
            list: Some(list),
            ..self
        }
    }

    pub fn is_listing(&self) -> bool {
        self.list.is_some()
    }

    /// Sets a pixel of the screen. What lies below the picture is left out.
    pub fn put(&mut self, x: i32, y: i32, color: u8) {
        let first = offset(x, y * self.scale as i32) * self.scale;
        for row in 0..self.scale {
            let at = first + row * SCREEN_WIDTH as usize * self.scale;
            if let Some(pixels) = self.pixels.get_mut(at..at + self.scale) {
                pixels.fill(color);
            }
            if let Some(covered) = self.covered.get_mut(at..at + self.scale) {
                covered.fill(true);
            }
        }
    }

    /// Sets the pixels to the right of (`x`, `y`).
    pub fn put_row(&mut self, x: i32, y: i32, colors: &[u8]) {
        let width = SCREEN_WIDTH as usize * self.scale;
        let from = x as usize * self.scale;
        let rows = &mut self.pixels[y as usize * self.scale * width..][..self.scale * width];
        let (first, others) = rows.split_at_mut(width);
        let first = &mut first[from..from + colors.len() * self.scale];
        for (pixels, &color) in first.chunks_mut(self.scale).zip(colors) {
            pixels.fill(color);
        }
        for other in others.chunks_mut(width) {
            other[from..from + first.len()].copy_from_slice(first);
        }
        if !self.covered.is_empty() {
            let rows = &mut self.covered[y as usize * self.scale * width..][..self.scale * width];
            for row in rows.chunks_mut(width) {
                row[from..from + colors.len() * self.scale].fill(true);
            }
        }
    }

    /// Fills the first `rows` rows.
    pub fn fill_rows(&mut self, rows: i32, color: u8) {
        let end = offset(0, rows) * self.scale * self.scale;
        self.pixels[..end].fill(color);
        if !self.covered.is_empty() {
            self.covered[..end].fill(true);
        }
    }

    /// Copies a rectangle from `source`, which is as wide as the screen. What lies below the end of
    /// `source` is black.
    pub fn copy_rect(
        &mut self,
        source: &[u8],
        (from_x, from_y): (i32, i32),
        size: (i32, i32),
        (x, y): (i32, i32),
    ) {
        assert!(
            on_screen((from_x, from_y), size) && on_screen((x, y), size),
            "Bad V_CopyRect"
        );
        let (width, height) = size;
        for row in 0..height {
            let from = offset(from_x, from_y + row);
            let black = [0; SCREEN_WIDTH as usize];
            let pixels = source.get(from..from + width as usize);
            self.put_row(x, y + row, pixels.unwrap_or(&black[..width as usize]));
        }
    }

    /// Draws `patch` with its origin at (`x`, `y`).
    pub fn draw(&mut self, x: i32, y: i32, patch: Patch) {
        self.draw_patch(x, y, patch, false);
    }

    /// Draws the patch with the name `name` with its origin at (`x`, `y`).
    pub fn draw_named(&mut self, x: i32, y: i32, name: &str) {
        self.draw(x, y, self.wad.patch(name));
    }

    /// Draws `patch` mirrored.
    pub fn draw_flipped(&mut self, x: i32, y: i32, patch: Patch) {
        self.draw_patch(x, y, patch, true);
    }

    fn draw_patch(&mut self, x: i32, y: i32, patch: Patch, flipped: bool) {
        let (width, height) = (self.wad.patch_width(patch), self.wad.patch_height(patch));
        let left = x - self.wad.patch_left_offset(patch);
        let top = y - self.wad.patch_top_offset(patch);
        assert!(
            on_screen((left, top), (width, height)),
            "Bad V_DrawPatch x={left} y={top} patch.width={width} patch.height={height}"
        );
        if let Some(list) = &mut self.list {
            list.push(Drawn {
                lump: patch.lump(),
                left,
                top,
                is_flipped: flipped,
            });
            return;
        }
        let data = self.wad.patch_data(patch);
        for column in 0..width {
            let source = if flipped { width - 1 - column } else { column };
            let mut post = read_i32(data, 8 + 4 * source as usize) as usize;
            // Each post has its first row, its length, a byte of padding, the pixels, another byte of
            // padding.
            while let Some(&first_row) = data.get(post)
                && first_row != 0xff
            {
                let length = read_u8(data, post + 1) as usize;
                for i in 0..length {
                    let row = top + first_row as i32 + i as i32;
                    self.put(left + column, row, read_u8(data, post + 3 + i));
                }
                post += length + 4;
            }
        }
    }
}
