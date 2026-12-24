//! Drawing of patches on the frame, and screenshots (C: v_video.c).
use crate::game::GameState;
use crate::i_system::i_error;
use crate::i_video::{MOUSE_ACCELERATION, MOUSE_THRESHOLD, USEMOUSE, get_palette_index};
use crate::m_misc::m_file_exists;
use crate::prelude::*;
use crate::r_data::rd_i32;
use crate::types::*;
use crate::w_wad::{PatchH, Wad};

/// A buffer as wide as the screen, and the WAD with the patches to draw on it.
pub struct Canvas<'a> {
    pub pixels: &'a mut [u8],
    pub wad: &'a Wad,
}

/// Anything that can lend the frame to draw on.
pub trait AsCanvas {
    fn canvas(&mut self) -> Canvas<'_>;
}
impl AsCanvas for GameState {
    fn canvas(&mut self) -> Canvas<'_> {
        Canvas {
            pixels: &mut self.i_video.video,
            wad: &self.w_wad,
        }
    }
}

fn byte_at(d: &[u8], i: usize) -> u8 {
    d.get(i).copied().unwrap_or(0)
}

/// Is the rectangle completely on the screen?
fn on_screen((x, y): (i32, i32), (width, height): (i32, i32)) -> bool {
    x >= 0 && x + width <= SCREENWIDTH && y >= 0 && y + height <= SCREENHEIGHT
}

fn offset(x: i32, y: i32) -> usize {
    (y * SCREENWIDTH + x) as usize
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
    pub fn draw(&mut self, x: i32, y: i32, patch: PatchH) {
        self.draw_patch(x, y, patch, false);
    }

    /// Draws the patch with the name `name` with its origin at (`x`, `y`).
    pub fn draw_named(&mut self, x: i32, y: i32, name: &str) {
        self.draw(x, y, self.wad.patch(name));
    }

    /// Draws `patch` mirrored.
    pub fn draw_flipped(&mut self, x: i32, y: i32, patch: PatchH) {
        self.draw_patch(x, y, patch, true);
    }

    fn draw_patch(&mut self, x: i32, y: i32, patch: PatchH, flipped: bool) {
        if patch == PatchH::NONE {
            return;
        }
        let (width, height) = (self.wad.patch_width(patch), self.wad.patch_height(patch));
        let left = x - self.wad.patch_leftoffset(patch);
        let top = y - self.wad.patch_topoffset(patch);
        assert!(
            on_screen((left, top), (width, height)),
            "Bad V_DrawPatch x={left} y={top} patch.width={width} patch.height={height}"
        );
        let data = &self.wad.lumps[patch.0].data;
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
                    to += SCREENWIDTH as usize;
                }
                post += length + 4;
            }
        }
    }

    fn fill_box(&mut self, x: i32, y: i32, width: i32, height: i32, color: u8) {
        for row in 0..height {
            let from = offset(x, y + row);
            self.pixels[from..from + width as usize].fill(color);
        }
    }

    fn outline_box(&mut self, x: i32, y: i32, width: i32, height: i32, color: u8) {
        self.fill_box(x, y, width, 1, color);
        self.fill_box(x, y + height - 1, width, 1, color);
        self.fill_box(x, y, 1, height, color);
        self.fill_box(x + width - 1, y, 1, height, color);
    }
}

pub fn v_draw_patch(g: &mut impl AsCanvas, x: i32, y: i32, patch: PatchH) {
    g.canvas().draw(x, y, patch);
}
pub fn draw_patch_flipped(g: &mut impl AsCanvas, x: i32, y: i32, patch: PatchH) {
    g.canvas().draw_flipped(x, y, patch);
}
pub fn draw_patch_direct(g: &mut impl AsCanvas, x: i32, y: i32, patch: PatchH) {
    v_draw_patch(g, x, y, patch);
}

/// `pixels` as a PCX file.
fn pcx_file(pixels: &[u8], palette: &[u8]) -> Vec<u8> {
    let (width, height) = (SCREENWIDTH as u16, SCREENHEIGHT as u16);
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
        .find(|name| !m_file_exists(&mut *g.host, name));
    let Some(name) = name else {
        i_error(g, "V_ScreenShot: Couldn't create a PCX");
    };
    let palette = g.w_wad.lump_data(g.w_wad.get_num_for_name("PLAYPAL"));
    let file = pcx_file(&g.i_video.video, palette);
    g.host.write_file(&name, &file);
}

/// Shows the speed of the mouse while the controls are tested: white up to the threshold of the
/// acceleration, yellow above it.
pub fn draw_mouse_speed_box(g: &mut GameState, speed: i32) {
    const WIDTH: i32 = 120;
    const HEIGHT: i32 = 9;
    const LEFT: i32 = SCREENWIDTH - WIDTH - 10;
    const TOP: i32 = 15;
    /// Where the threshold is.
    const RED_LINE: i32 = WIDTH / 3;

    let mut color = |r, green, b| get_palette_index(g, r, green, b) as u8;
    let background = color(0x77, 0x77, 0x77);
    let border = color(0x55, 0x55, 0x55);
    let red = color(0xff, 0, 0);
    let black = color(0, 0, 0);
    let yellow = color(0xff, 0xff, 0);
    let white = color(0xff, 0xff, 0xff);
    if USEMOUSE == 0 || (MOUSE_ACCELERATION - 1.0).abs() < 0.01 {
        return;
    }
    let mut canvas = g.canvas();
    canvas.fill_box(LEFT, TOP, WIDTH, HEIGHT, background);
    canvas.outline_box(LEFT, TOP, WIDTH, HEIGHT, border);
    // `speed` without the acceleration
    let speed = if speed < MOUSE_THRESHOLD {
        speed
    } else {
        ((speed - MOUSE_THRESHOLD) as f32 / MOUSE_ACCELERATION) as i32 + MOUSE_THRESHOLD
    };
    let length = (speed * RED_LINE / MOUSE_THRESHOLD).min(WIDTH - 1);
    let middle = TOP + HEIGHT / 2;
    canvas.fill_box(LEFT + 1, TOP + 4, WIDTH - 2, 1, black);
    canvas.fill_box(LEFT + 1, middle, length.min(RED_LINE), 1, white);
    if length > RED_LINE {
        canvas.fill_box(LEFT + RED_LINE, middle, length - RED_LINE, 1, yellow);
    }
    canvas.fill_box(LEFT + RED_LINE, TOP + 1, 1, HEIGHT - 2, red);
}

pub struct ScreenState {
    /// The border around a shrunken view.
    pub background: Vec<u8>,
    /// The status bar without its numbers and icons.
    pub status_bar_backing: Vec<u8>,
}
impl ScreenState {
    pub const fn new() -> Self {
        Self {
            background: Vec::new(),
            status_bar_backing: Vec::new(),
        }
    }
}
