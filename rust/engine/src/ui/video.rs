//! The picture of the game and its colors, and how it gets on the screen (C: video.c).
use crate::game::GameState;
use crate::host::Frame;
use crate::math::tables::GAMMATABLE;
use crate::prelude::*;

pub type Pixel = u32;

pub const DOOMGENERIC_RESX: i32 = 640;
pub const DOOMGENERIC_RESY: i32 = 400;

/// How often each pixel of the picture is repeated in both directions.
const SCALE: usize = 2;
const _: () = assert!(
    DOOMGENERIC_RESX == SCREEN_WIDTH * SCALE as i32
        && DOOMGENERIC_RESY == SCREEN_HEIGHT * SCALE as i32
);

pub struct VideoState {
    /// The picture, as numbers of colors in the palette.
    pub pixels: Vec<u8>,
    /// What each of them looks like, as `0x00RRGGBB`.
    colors: [Pixel; 256],
    /// The last picture that was shown, scaled up and in these colors.
    pub frame: Vec<Pixel>,
    /// How much brighter than normal the colors are, from 0 to 4.
    pub gamma: usize,
}

impl VideoState {
    pub fn new() -> Self {
        Self {
            pixels: vec![0; (SCREEN_WIDTH * SCREEN_HEIGHT) as usize],
            colors: [0; 256],
            frame: vec![0; (DOOMGENERIC_RESX * DOOMGENERIC_RESY) as usize],
            gamma: 0,
        }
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
        const WIDTH: usize = DOOMGENERIC_RESX as usize;
        let rows = self.pixels.chunks(SCREEN_WIDTH as usize);
        for (row, scaled) in rows.zip(self.frame.chunks_mut(WIDTH * SCALE)) {
            let (first, others) = scaled.split_at_mut(WIDTH);
            for (pixels, &color) in first.chunks_mut(SCALE).zip(row) {
                pixels.fill(self.colors[color as usize]);
            }
            for other in others.chunks_mut(WIDTH) {
                other.copy_from_slice(first);
            }
        }
    }
}

pub fn finish_update(g: &mut GameState) {
    g.video.scale_up();
    let state_hash = if g.host.wants_state_hash() {
        crate::game::oracle::oracle_state_hash(g)
    } else {
        0
    };
    g.host.present(&Frame {
        tic: g.world.gametic,
        pixels: &g.video.frame,
        state_hash,
    });
}
