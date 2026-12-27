//! The picture of the game and its colors, and how it gets on the screen (C: video.c).
use crate::config::View;
use crate::game::GameState;
use crate::host::Frame;
use crate::prelude::*;
use doom_pictures::canvas::{Canvas, Drawn};
use doom_pictures::scene::Art;
use doom_sim::math::tables::GAMMATABLE;
use doom_wad::Wad;

pub type Pixel = u32;

/// The frame has at least this many pixels for a pixel of the screen in both directions, as in
/// doomgeneric.
const MIN_FRAME_SCALE: usize = 2;
/// The finest picture. In a finer one the columns in the middle would be closer to each other than the
/// angles of the tables.
const MAX_SCALE: usize = 4;

/// What makes a pixel of an overlay visible.
const OPAQUE: Pixel = 0xff00_0000;

pub struct VideoState {
    /// The picture, as numbers of colors in the palette.
    pub pixels: Vec<u8>,
    /// How many pixels a pixel of the screen has in the picture in both directions.
    pub scale: usize,
    /// What each of them looks like, as `0x00RRGGBB`.
    colors: [Pixel; 256],
    /// The last picture that was shown, scaled up and in these colors.
    frame: Vec<Pixel>,
    /// While only an overlay is drawn: which pixels are part of it. Else it is empty.
    covered: Vec<bool>,
    /// What is on the overlay, if the host draws the pictures itself.
    pub pictures: Vec<Drawn>,
    is_listing: bool,
    /// How much brighter than normal the colors are, from 0 to 4.
    pub gamma: usize,
}

impl VideoState {
    pub fn new(scale: usize) -> Self {
        let scale = scale.clamp(1, MAX_SCALE);
        let frame_scale = scale.max(MIN_FRAME_SCALE);
        let screen = (SCREEN_WIDTH * SCREEN_HEIGHT) as usize;
        Self {
            pixels: vec![0; screen * scale * scale],
            scale,
            colors: [0; 256],
            frame: vec![0; screen * frame_scale * frame_scale],
            covered: Vec::new(),
            pictures: Vec::new(),
            is_listing: false,
            gamma: 0,
        }
    }

    /// How many pixels a pixel of the screen has in the frame in both directions.
    pub fn frame_scale(&self) -> usize {
        self.scale.max(MIN_FRAME_SCALE)
    }

    /// The last picture that was shown.
    pub fn shown(&self, tic: i32, (view, art): (View, Art), state_hash: u64) -> Frame<'_> {
        Frame {
            tic,
            width: SCREEN_WIDTH as usize * self.frame_scale(),
            height: SCREEN_HEIGHT as usize * self.frame_scale(),
            pixels: &self.frame,
            overlaid: self.is_overlay().then_some(view),
            art,
            state_hash,
        }
    }

    /// The picture to draw on.
    pub fn canvas<'a>(&'a mut self, wad: &'a Wad) -> Canvas<'a> {
        let canvas = Canvas::new(&mut self.pixels, self.scale, wad).marking(&mut self.covered);
        if self.is_listing {
            canvas.listing(&mut self.pictures)
        } else {
            canvas
        }
    }

    /// Starts an overlay with nothing on it. Its pictures are only listed if the host draws them.
    pub fn start_overlay(&mut self, is_listing: bool) {
        self.is_listing = is_listing;
        self.pictures.clear();
        self.covered.clear();
        self.covered.resize(self.pixels.len(), false);
    }

    /// Starts a frame that is drawn on what the last one showed.
    pub fn end_overlay(&mut self) {
        self.is_listing = false;
        self.pictures.clear();
        self.covered.clear();
    }

    pub fn is_overlay(&self) -> bool {
        !self.covered.is_empty()
    }

    /// `palette` holds 256 RGB triples.
    pub fn set_palette(&mut self, palette: &[u8]) {
        let gamma = &GAMMATABLE[self.gamma];
        for (color, rgb) in self.colors.iter_mut().zip(palette.as_chunks::<3>().0) {
            let [r, g, b] = rgb.map(|part| gamma[part as usize]);
            *color = Pixel::from_be_bytes([0, r, g, b]);
        }
    }

    fn scale_up(&mut self) {
        let repeat = self.frame_scale() / self.scale;
        let width = SCREEN_WIDTH as usize * self.frame_scale();
        let rows = self.pixels.chunks(SCREEN_WIDTH as usize * self.scale);
        let mut covered = self.covered.chunks(SCREEN_WIDTH as usize * self.scale);
        for (row, scaled) in rows.zip(self.frame.chunks_mut(width * repeat)) {
            let (first, others) = scaled.split_at_mut(width);
            for (pixels, &color) in first.chunks_mut(repeat).zip(row) {
                pixels.fill(self.colors[color as usize]);
            }
            if let Some(covered) = covered.next() {
                for (pixels, &is_covered) in first.chunks_mut(repeat).zip(covered) {
                    for pixel in pixels {
                        *pixel = if is_covered { *pixel | OPAQUE } else { 0 };
                    }
                }
            }
            for other in others.chunks_mut(width) {
                other.copy_from_slice(first);
            }
        }
    }
}

impl GameState {
    /// The frame to draw on.
    pub fn canvas(&mut self) -> Canvas<'_> {
        self.video.canvas(&self.wad)
    }
}

pub fn finish_update(g: &mut GameState) {
    if !g.config.no_view {
        g.video.scale_up();
    }
    let state_hash = if g.host.wants_state_hash() {
        crate::game::oracle::oracle_state_hash(g)
    } else {
        0
    };
    g.host.present(
        &g.video
            .shown(g.world.gametic, (g.display.view, g.display.art), state_hash),
    );
}
