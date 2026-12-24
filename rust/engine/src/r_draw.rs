//! Drawing columns and spans of pixels into the view, and the border around it (C: r_draw.c).
use crate::game::GameState;
use crate::prelude::*;
use crate::r_data::Texture;
use crate::renderer::Scene;
use crate::types::{FRACBITS, Fixed, GameMode, SCREENHEIGHT, SCREENWIDTH};
use crate::v_video::Canvas;
use crate::w_wad::Lump;

/// The number of a colormap, which darkens all colors: 0 is full brightness and 31 almost black.
/// The one after these inverts the colors, for invulnerability.
#[derive(Clone, Copy)]
pub struct Light(pub usize);
impl Light {
    pub const FULL: Light = Light(0);
    /// What the shimmer of partial invisibility does to the pixels behind it.
    const FUZZ: Light = Light(6);

    /// The color to draw for each color.
    fn colormap(self, colormaps: &[u8]) -> &[u8; 256] {
        colormaps[self.0 * 256..]
            .first_chunk()
            .expect("a colormap has 256 colors")
    }
}

/// Where the pixels of a column are.
#[derive(Clone, Copy)]
pub enum Src {
    /// In a lump.
    Lump(usize),
    /// In the composite of a texture.
    Composite(usize),
}
impl Src {
    pub fn pixels<'a>(self, lumps: &'a [Lump], textures: &'a [Texture]) -> &'a [u8] {
        match self {
            Src::Lump(lump) => &lumps[lump].data,
            Src::Composite(texture) => &textures[texture].composite,
        }
    }
}

/// How a column is drawn.
#[derive(Clone, Copy)]
pub enum ColumnStyle {
    Lit(Light),
    /// Lit, with the green of a player's suit replaced by 16 other colors from the given one on.
    Suit(Light, u8),
    /// The shimmer of partial invisibility: darkens what is behind it.
    Fuzz,
}

/// A column of a wall or sprite, or a part of one.
#[derive(Clone, Copy)]
pub struct Column {
    pub x: i32,
    /// The first and the last row.
    pub top: i32,
    pub bottom: i32,
    pub source: Src,
    /// Where in the source the pixels start.
    pub start: usize,
    /// The row of the texture at the height of the eye.
    pub texture_mid: Fixed,
    /// How far to go in the texture for each pixel.
    pub step: Fixed,
    pub style: ColumnStyle,
}

/// A part of a row of a floor or ceiling.
pub struct Span {
    pub y: i32,
    /// The first and the last column.
    pub x1: i32,
    pub x2: i32,
    /// The lump of the flat.
    pub flat: usize,
    /// The place in the flat of the first pixel, and how far to go for each pixel.
    pub start: (Fixed, Fixed),
    pub step: (Fixed, Fixed),
    pub light: Light,
}
impl Span {
    /// Two coordinates in one number: 6 bits before the point and 10 after it for each, as flats
    /// repeat after 64 pixels.
    fn pack((x, y): (Fixed, Fixed)) -> u32 {
        (x << 10).0 as u32 & 0xffff0000 | (y >> 6 & 0xffff) as u32
    }
}

impl Scene<'_> {
    /// Draws a column, two pixels wide in low detail. Pixels past the end of the source are 0.
    pub fn draw_column(&mut self, column: Column) {
        let low_detail = self.view.window.detail_shift != 0;
        let (mut top, mut bottom) = (column.top, column.bottom);
        let is_fuzz = matches!(column.style, ColumnStyle::Fuzz);
        if is_fuzz {
            // the rows above and below are read as well
            top = top.max(1);
            bottom = bottom.min(self.view.window.height - 2);
        }
        if top > bottom {
            return;
        }
        let x = column.x << self.view.window.detail_shift;
        if x < 0 || x + low_detail as i32 >= SCREENWIDTH || top < 0 || bottom >= SCREENHEIGHT {
            let kind = if is_fuzz { "Fuzz" } else { "" };
            panic!("R_Draw{kind}Column: {top} to {bottom} at {x}");
        }
        let first = self.view.window.offset(column.x, top);
        let count = (bottom - top + 1) as usize;

        let colormaps = &self.assets.colormaps;
        let pixels = column.source.pixels(self.lumps, &self.assets.textures);
        let mut position = column.texture_mid + column.step * (top - self.view.window.height / 2);
        let mut next_row = || {
            let row = position >> FRACBITS;
            position += column.step;
            row as usize
        };
        let rows = self.video[first..]
            .chunks_mut(SCREENWIDTH as usize)
            .take(count);
        match column.style {
            ColumnStyle::Lit(light) => {
                let colormap = light.colormap(colormaps);
                let pixels = pixels.get(column.start..).unwrap_or(&[]);
                fill_rows(rows, low_detail, || {
                    let pixel = pixels.get(next_row() & 127).copied().unwrap_or(0);
                    colormap[pixel as usize]
                });
            }
            ColumnStyle::Suit(light, colors) => {
                let colormap = light.colormap(colormaps);
                fill_rows(rows, low_detail, || {
                    // the byte before the pixels, if rounding puts the first row at -1
                    let at = column.start.wrapping_add(next_row());
                    let color = match pixels.get(at).copied().unwrap_or(0) {
                        green @ 0x70..=0x7f => colors + (green & 0xf),
                        other => other,
                    };
                    colormap[color as usize]
                });
            }
            ColumnStyle::Fuzz => self.draw_fuzz(first, count, 1 + low_detail as usize),
        }
    }

    /// Replaces pixels by darkened ones from the row above or below.
    fn draw_fuzz(&mut self, first: usize, rows: usize, width: usize) {
        let colormap = Light::FUZZ.colormap(&self.assets.colormaps);
        let next = &mut self.view.fuzz;
        for row in 0..rows {
            let left = first + row * SCREENWIDTH as usize;
            for at in left..left + width {
                let behind = at.wrapping_add_signed(FUZZ_ROWS[*next] * SCREENWIDTH as isize);
                self.video[at] = colormap[self.video[behind] as usize];
            }
            *next = (*next + 1) % FUZZ_ROWS.len();
        }
    }

    /// Draws a span, each pixel twice in low detail. Pixels past the end of the flat are 0.
    pub fn draw_span(&mut self, span: &Span) {
        let flat = &self.lumps[span.flat].data;
        let colormap = span.light.colormap(&self.assets.colormaps);
        let mut position = Span::pack(span.start);
        let step = Span::pack(span.step);
        let mut next_color = || {
            let at = (position >> 26 | position >> 4 & 0xfc0) as usize;
            position = position.wrapping_add(step);
            colormap[flat.get(at).copied().unwrap_or(0) as usize]
        };
        let detail_shift = self.view.window.detail_shift;
        let first = self.view.window.offset(span.x1, span.y);
        let width = ((span.x2 - span.x1 + 1) << detail_shift) as usize;
        let row = &mut self.video[first..first + width];
        if detail_shift == 0 {
            for pixel in row {
                *pixel = next_color();
            }
        } else {
            for pixels in row.as_chunks_mut::<2>().0 {
                pixels.fill(next_color());
            }
        }
    }
}

/// Sets the first pixel of each row, or the first two.
fn fill_rows<'a>(
    rows: impl Iterator<Item = &'a mut [u8]>,
    two: bool,
    mut next_color: impl FnMut() -> u8,
) {
    if two {
        for row in rows {
            row[..2].fill(next_color());
        }
    } else {
        for row in rows {
            row[0] = next_color();
        }
    }
}

pub fn fill_back_screen(g: &mut GameState) {
    let name1: &str = "FLOOR7_2";
    let name2: &str = "GRNROCK";
    if g.renderer.window.width == SCREENWIDTH {
        g.v_video.background = Vec::new();
        return;
    }
    if g.v_video.background.is_empty() {
        g.v_video.background = vec![0u8; (SCREENWIDTH * (SCREENHEIGHT - SBARHEIGHT)) as usize];
    }
    let name = if g.doomstat.gamemode == GameMode::Commercial {
        name2
    } else {
        name1
    };
    let lump = g.w_wad.get_num_for_name(name);
    let flat = &g.w_wad.lumps[lump].data;
    let bg = &mut g.v_video.background;
    let mut dest = 0usize;
    for y in 0..(SCREENHEIGHT - SBARHEIGHT) {
        let row = ((y & 63) << 6) as usize;
        for _ in 0..SCREENWIDTH / 64 {
            for k in 0..64 {
                bg[dest + k] = flat.get(row + k).copied().unwrap_or(0);
            }
            dest += 64;
        }
        let rem = (SCREENWIDTH & 63) as usize;
        for k in 0..rem {
            bg[dest + k] = flat.get(row + k).copied().unwrap_or(0);
        }
        dest += rem;
    }
    let view = &g.renderer.window;
    let (left, top) = (view.left, view.top);
    let (width, height) = (view.width, view.height);
    let mut canvas = Canvas {
        pixels: &mut g.v_video.background,
        wad: &g.w_wad,
    };
    for x in (left..left + width).step_by(8) {
        canvas.draw_named(x, top - 8, "brdr_t");
        canvas.draw_named(x, top + height, "brdr_b");
    }
    for y in (top..top + height).step_by(8) {
        canvas.draw_named(left - 8, y, "brdr_l");
        canvas.draw_named(left + width, y, "brdr_r");
    }
    canvas.draw_named(left - 8, top - 8, "brdr_tl");
    canvas.draw_named(left + width, top - 8, "brdr_tr");
    canvas.draw_named(left - 8, top + height, "brdr_bl");
    canvas.draw_named(left + width, top + height, "brdr_br");
}
pub fn video_erase(
    v_video: &crate::v_video::ScreenState,
    i_video: &mut crate::i_video::VideoState,
    ofs: u32,
    count: i32,
) {
    if !v_video.background.is_empty() {
        let (o, c) = (ofs as usize, count as usize);
        i_video.video[o..o + c].copy_from_slice(&v_video.background[o..o + c]);
    }
}
pub fn draw_view_border(g: &mut GameState) {
    if g.renderer.window.width == SCREENWIDTH {
        return;
    }
    let top: i32 = (SCREENHEIGHT - SBARHEIGHT - g.renderer.window.height) / 2;
    let mut side: i32 = (SCREENWIDTH - g.renderer.window.width) / 2;
    video_erase(&g.v_video, &mut g.i_video, 0_u32, top * SCREENWIDTH + side);
    let mut ofs: i32 = (g.renderer.window.height + top) * SCREENWIDTH - side;
    video_erase(
        &g.v_video,
        &mut g.i_video,
        ofs as u32,
        top * SCREENWIDTH + side,
    );
    ofs = top * SCREENWIDTH + SCREENWIDTH - side;
    side <<= 1;
    for _ in 1..g.renderer.window.height {
        video_erase(&g.v_video, &mut g.i_video, ofs as u32, side);
        ofs += SCREENWIDTH;
    }
}

/// The row that each pixel of the fuzz is taken from: the one below or the one above.
static FUZZ_ROWS: [isize; 50] = [
    1, -1, 1, -1, 1, 1, -1, 1, 1, -1, 1, 1, 1, -1, 1, 1, 1, -1, -1, -1, -1, 1, -1, -1, 1, 1, 1, 1,
    -1, 1, -1, 1, 1, -1, -1, 1, 1, -1, -1, -1, -1, 1, 1, 1, 1, -1, 1, 1, -1, 1,
];

pub const SBARHEIGHT: i32 = 32;
