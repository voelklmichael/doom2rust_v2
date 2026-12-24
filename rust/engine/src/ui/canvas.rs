//! Drawing of patches on the frame, and screenshots (C: v_video.c).
use crate::game::GameState;
use crate::game::exit::fail;
use crate::prelude::*;
use crate::render::assets::rd_i32;
use crate::wad::{Patch, Wad};

pub const SCREEN_WIDTH: i32 = 320;
pub const SCREEN_HEIGHT: i32 = 200;

/// A buffer as wide as the screen, and the WAD with the patches to draw on it.
pub struct Canvas<'a> {
    pub pixels: &'a mut [u8],
    pub wad: &'a Wad,
}

impl GameState {
    /// The frame to draw on.
    pub fn canvas(&mut self) -> Canvas<'_> {
        Canvas {
            pixels: &mut self.video.pixels,
            wad: &self.wad,
        }
    }
}

fn byte_at(d: &[u8], i: usize) -> u8 {
    d.get(i).copied().unwrap_or(0)
}

/// Is the rectangle completely on the screen?
fn on_screen((x, y): (i32, i32), (width, height): (i32, i32)) -> bool {
    x >= 0 && x + width <= SCREEN_WIDTH && y >= 0 && y + height <= SCREEN_HEIGHT
}

fn offset(x: i32, y: i32) -> usize {
    (y * SCREEN_WIDTH + x) as usize
}

impl Canvas<'_> {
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
            let to = offset(x, y + row);
            let target = &mut self.pixels[to..to + width as usize];
            match source.get(from..from + width as usize) {
                Some(pixels) => target.copy_from_slice(pixels),
                None => target.fill(0),
            }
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
        let data = self.wad.patch_data(patch);
        for column in 0..width {
            let source = if flipped { width - 1 - column } else { column };
            let mut post = rd_i32(data, 8 + 4 * source as usize) as usize;
            // Each post has its first row, its length, a byte of padding, the pixels, another byte of
            // padding.
            while let Some(&first_row) = data.get(post)
                && first_row != 0xff
            {
                let length = byte_at(data, post + 1) as usize;
                let mut to = offset(left + column, top + first_row as i32);
                for i in 0..length {
                    if let Some(pixel) = self.pixels.get_mut(to) {
                        *pixel = byte_at(data, post + 3 + i);
                    }
                    to += SCREEN_WIDTH as usize;
                }
                post += length + 4;
            }
        }
    }
}

/// `pixels` as a PCX file.
fn pcx_file(pixels: &[u8], palette: &[u8]) -> Vec<u8> {
    let (width, height) = (SCREEN_WIDTH as u16, SCREEN_HEIGHT as u16);
    let mut file = vec![0; 128];
    // manufacturer, version, run length encoding, bits per pixel
    file[..4].copy_from_slice(&[10, 5, 1, 8]);
    file[8..10].copy_from_slice(&(width - 1).to_le_bytes());
    file[10..12].copy_from_slice(&(height - 1).to_le_bytes());
    file[12..14].copy_from_slice(&width.to_le_bytes());
    file[14..16].copy_from_slice(&height.to_le_bytes());
    // colour planes, bytes per line, palette type
    file[65] = 1;
    file[66..68].copy_from_slice(&width.to_le_bytes());
    file[68..70].copy_from_slice(&2_u16.to_le_bytes());
    for &pixel in pixels {
        // A byte with the two highest bits set is a count: here always 1.
        if pixel & 0xc0 == 0xc0 {
            file.push(0xc1);
        }
        file.push(pixel);
    }
    file.push(0xc);
    file.extend_from_slice(&palette[..768]);
    file
}

/// Saves the frame under the first free name.
pub fn save_screen_shot(g: &mut GameState) {
    let name = (0..=99)
        .map(|n| format!("DOOM{n:02}.pcx"))
        .find(|name| !g.host.file_exists(name));
    let Some(name) = name else {
        fail(g, "V_ScreenShot: Couldn't create a PCX");
    };
    let palette = g.wad.data_of("PLAYPAL");
    let file = pcx_file(&g.video.pixels, palette);
    g.host.write_file(&name, &file);
}
