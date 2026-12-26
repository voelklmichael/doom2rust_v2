//! Drawing columns and spans of pixels into the view, and the border around it (C: r_draw.c).
use crate::game::GameState;
use crate::prelude::*;
use crate::prelude::{FRACBITS, Fixed, GameMode, SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::render::assets::Texture;
use crate::render::scene::Scene;
use crate::ui::canvas::Canvas;
use crate::ui::status_bar::ST_Y;
use crate::wad::Lump;
use core::ops::Range;
use serde::{Deserialize, Serialize};

/// The number of a colormap, which darkens all colors: 0 is full brightness and 31 almost black.
/// The one after these inverts the colors, for invulnerability.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Light(pub usize);
impl Light {
    pub const FULL: Light = Light(0);
    /// How one sees with light amplification.
    pub const NEARLY_FULL: Light = Light(1);
    /// How one sees while invulnerable.
    pub const INVERSE: Light = Light(32);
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
    pub path: FlatPath,
    pub light: Light,
}

/// The place in a flat of the first pixel of a span, and how far to go for each pixel. Coordinates have
/// 6 bits before the point, as flats repeat after 64 pixels.
pub enum FlatPath {
    /// As in vanilla: both coordinates in one number, with 10 bits after the point.
    Packed { start: u32, step: u32 },
    /// With 26 bits after the point.
    Exact { start: [u32; 2], step: [u32; 2] },
}

impl FlatPath {
    pub fn packed(start: (Fixed, Fixed), step: (Fixed, Fixed)) -> Self {
        let pack =
            |(x, y): (Fixed, Fixed)| (x << 10).0 as u32 & 0xffff0000 | (y >> 6 & 0xffff) as u32;
        Self::Packed {
            start: pack(start),
            step: pack(step),
        }
    }

    /// From coordinates with 32 bits after the point.
    pub fn exact(start: [i64; 2], step: [i64; 2]) -> Self {
        let cut = |at: i64| (at >> 6) as u32;
        Self::Exact {
            start: start.map(cut),
            step: step.map(cut),
        }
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
            bottom = bottom.min(self.view.window.rows - 2);
        }
        if top > bottom {
            return;
        }
        let x = column.x << self.view.window.detail_shift;
        let stride = self.view.window.stride();
        let height = SCREEN_HEIGHT * self.view.window.scale;
        if x < 0 || x + low_detail as i32 >= stride as i32 || top < 0 || bottom >= height {
            let kind = if is_fuzz { "Fuzz" } else { "" };
            panic!("R_Draw{kind}Column: {top} to {bottom} at {x}");
        }
        let first = self.view.window.offset(column.x, top);
        let count = (bottom - top + 1) as usize;

        let colormaps = &self.assets.colormaps;
        let pixels = column.source.pixels(self.lumps, &self.assets.textures);
        let mut position = column.texture_mid + column.step * (top - self.view.window.rows / 2);
        let mut next_row = || {
            let row = position >> FRACBITS;
            position += column.step;
            row as usize
        };
        let rows = (first..).step_by(stride).take(count);
        let video = &mut *self.video;
        match column.style {
            ColumnStyle::Lit(light) => {
                let colormap = light.colormap(colormaps);
                let pixels = pixels.get(column.start..).unwrap_or(&[]);
                fill_rows(video, rows, low_detail, || {
                    let pixel = pixels.get(next_row() & 127).copied().unwrap_or(0);
                    colormap[pixel as usize]
                });
            }
            ColumnStyle::Suit(light, colors) => {
                let colormap = light.colormap(colormaps);
                fill_rows(video, rows, low_detail, || {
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
        let stride = self.view.window.stride();
        let next = &mut self.view.fuzz;
        for row in 0..rows {
            let left = first + row * stride;
            for at in left..left + width {
                let behind = at.wrapping_add_signed(FUZZ_ROWS[*next] * stride as isize);
                self.video[at] = colormap[self.video[behind] as usize];
            }
            *next = (*next + 1) % FUZZ_ROWS.len();
        }
    }

    /// Draws a span, each pixel twice in low detail. Pixels past the end of the flat are 0.
    pub fn draw_span(&mut self, span: &Span) {
        let flat = &self.lumps[span.flat].data;
        let colormap = span.light.colormap(&self.assets.colormaps);
        let color = |at: u32| colormap[flat.get(at as usize).copied().unwrap_or(0) as usize];
        let detail_shift = self.view.window.detail_shift;
        let first = self.view.window.offset(span.x1, span.y);
        let width = ((span.x2 - span.x1 + 1) << detail_shift) as usize;
        let row = &mut self.video[first..first + width];
        let is_wide = detail_shift != 0;
        match span.path {
            FlatPath::Packed { start, step } => {
                let mut position = start;
                fill_columns(row, is_wide, || {
                    let at = position >> 26 | position >> 4 & 0xfc0;
                    position = position.wrapping_add(step);
                    color(at)
                });
            }
            FlatPath::Exact { start, step } => {
                let [mut x, mut y] = start;
                fill_columns(row, is_wide, || {
                    let at = x >> 26 | y >> 26 << 6;
                    x = x.wrapping_add(step[0]);
                    y = y.wrapping_add(step[1]);
                    color(at)
                });
            }
        }
    }
}

/// Sets each pixel, or each two of them.
fn fill_columns(row: &mut [u8], two: bool, mut next_color: impl FnMut() -> u8) {
    if two {
        for pixels in row.as_chunks_mut::<2>().0 {
            pixels.fill(next_color());
        }
    } else {
        for pixel in row {
            *pixel = next_color();
        }
    }
}

/// Sets the pixel where each row starts, or two of them.
fn fill_rows(
    video: &mut [u8],
    rows: impl Iterator<Item = usize>,
    two: bool,
    mut next_color: impl FnMut() -> u8,
) {
    if two {
        for at in rows {
            video[at..at + 2].fill(next_color());
        }
    } else {
        for at in rows {
            video[at] = next_color();
        }
    }
}

/// The picture around a view that is smaller than the screen; empty if there is none.
#[derive(Default)]
pub struct Border(Vec<u8>);

impl Border {
    /// Shows these columns of a row of the border on the screen.
    pub fn show(&self, canvas: &mut Canvas, y: i32, columns: Range<i32>) {
        if !self.0.is_empty() {
            let row = &self.0[(y * SCREEN_WIDTH) as usize..];
            let colors = &row[columns.start as usize..columns.end as usize];
            canvas.put_row(columns.start, y, colors);
        }
    }
}

/// Draws the border for the size of the view, to be shown later.
pub fn fill_back_screen(g: &mut GameState) {
    let window = &g.renderer.window;
    let border = &mut g.renderer.border.0;
    border.clear();
    if window.width == SCREEN_WIDTH {
        return;
    }
    let name = if g.edition.mode == GameMode::Commercial {
        "GRNROCK"
    } else {
        "FLOOR7_2"
    };
    let flat = &g.wad.lumps[g.wad.expect(name)].data;
    for y in 0..ST_Y {
        for x in 0..SCREEN_WIDTH {
            let at = (y % 64 * 64 + x % 64) as usize;
            border.push(flat.get(at).copied().unwrap_or(0));
        }
    }
    let mut canvas = Canvas::new(border, 1, &g.wad);
    let (left, top) = (window.left, window.top);
    let (right, bottom) = (left + window.width, top + window.height);
    for x in (left..right).step_by(8) {
        canvas.draw_named(x, top - 8, "brdr_t");
        canvas.draw_named(x, bottom, "brdr_b");
    }
    for y in (top..bottom).step_by(8) {
        canvas.draw_named(left - 8, y, "brdr_l");
        canvas.draw_named(right, y, "brdr_r");
    }
    canvas.draw_named(left - 8, top - 8, "brdr_tl");
    canvas.draw_named(right, top - 8, "brdr_tr");
    canvas.draw_named(left - 8, bottom, "brdr_bl");
    canvas.draw_named(right, bottom, "brdr_br");
}

/// Shows the border on the screen, everywhere around the view.
pub fn draw_view_border(g: &mut GameState) {
    let window = &g.renderer.window;
    if window.width == SCREEN_WIDTH {
        return;
    }
    let border = &g.renderer.border;
    let mut canvas = g.video.canvas(&g.wad);
    let view_rows = window.top..window.top + window.height;
    for y in 0..ST_Y {
        if view_rows.contains(&y) {
            border.show(&mut canvas, y, 0..window.left);
            border.show(&mut canvas, y, window.left + window.width..SCREEN_WIDTH);
        } else {
            border.show(&mut canvas, y, 0..SCREEN_WIDTH);
        }
    }
}

/// The row that each pixel of the fuzz is taken from: the one below or the one above.
static FUZZ_ROWS: [isize; 50] = [
    1, -1, 1, -1, 1, 1, -1, 1, 1, -1, 1, 1, 1, -1, 1, 1, 1, -1, -1, -1, -1, 1, -1, -1, 1, 1, 1, 1,
    -1, 1, -1, 1, 1, -1, -1, 1, 1, -1, -1, -1, -1, 1, 1, 1, 1, -1, 1, 1, -1, 1,
];
