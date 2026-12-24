//! The picture of the game and its colors, and how it gets on the screen (C: i_video.c).
use crate::game::GameState;
use crate::host::Frame;
use crate::math::tables::GAMMATABLE;
use crate::prelude::*;
use crate::types::*;

/// How often each pixel of the picture is repeated in both directions.
const SCALE: usize = 2;
const _: () = assert!(
    DOOMGENERIC_RESX == SCREENWIDTH * SCALE as i32
        && DOOMGENERIC_RESY == SCREENHEIGHT * SCALE as i32
);

pub struct VideoState {
    /// The picture, as numbers of colors in the palette.
    pub video: Vec<u8>,
    /// What each of them looks like, as `0x00RRGGBB`.
    colors: [Pixel; 256],
    /// The last picture that was shown, scaled up and in these colors.
    pub frame: Vec<Pixel>,
    /// How much brighter than normal the colors are, from 0 to 4.
    pub usegamma: usize,
}

impl VideoState {
    pub fn new() -> Self {
        Self {
            video: vec![0; (SCREENWIDTH * SCREENHEIGHT) as usize],
            colors: [0; 256],
            frame: vec![0; (DOOMGENERIC_RESX * DOOMGENERIC_RESY) as usize],
            usegamma: 0,
        }
    }

    /// `palette` holds 256 RGB triples.
    pub fn set_palette(&mut self, palette: &[u8]) {
        let gamma = &GAMMATABLE[self.usegamma];
        for (color, rgb) in self.colors.iter_mut().zip(palette.as_chunks::<3>().0) {
            let [r, g, b] = rgb.map(|part| gamma[part as usize]);
            *color = Pixel::from_be_bytes([0, r, g, b]);
        }
    }

    fn scale_up(&mut self) {
        const WIDTH: usize = DOOMGENERIC_RESX as usize;
        let rows = self.video.chunks(SCREENWIDTH as usize);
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
    g.i_video.scale_up();
    let state_hash = if g.host.wants_state_hash() {
        crate::game::oracle::oracle_state_hash(g)
    } else {
        0
    };
    g.host.present(&Frame {
        tic: g.world.gametic,
        pixels: &g.i_video.frame,
        state_hash,
    });
}
