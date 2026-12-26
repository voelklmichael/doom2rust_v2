//! The melting transition from one picture to the next (C: f_wipe.c).
use crate::game::random::RandomState;
use crate::prelude::*;

/// The old picture slides down in columns of this width.
const COLUMN_WIDTH: usize = 2;
const COLUMNS: usize = SCREEN_WIDTH as usize / COLUMN_WIDTH;

pub struct Melt {
    /// How many pixels a pixel of the screen has in the pictures in both directions.
    scale: usize,
    old: Vec<u8>,
    new: Vec<u8>,
    /// How far each column of the old picture has slid down. A negative one waits for so many tics.
    offsets: [i32; COLUMNS],
}

impl Melt {
    pub fn new(old: Vec<u8>, new: Vec<u8>, scale: usize, random: &mut RandomState) -> Self {
        // Neighbours start at nearly the same time.
        let mut offset = -(random.show_random() % 16);
        let mut offsets = [offset; COLUMNS];
        for next in &mut offsets[1..] {
            offset = (offset + random.show_random() % 3 - 1).clamp(-15, 0);
            *next = offset;
        }
        // Vanilla has offsets for each pixel, and uses the first half of them.
        for _ in COLUMNS..SCREEN_WIDTH as usize {
            random.show_random();
        }
        Self {
            scale,
            old,
            new,
            offsets,
        }
    }

    /// Moves the picture on `screen` on by `tics`; returns true when nothing is left to move.
    pub fn advance(&mut self, tics: i32, screen: &mut [u8]) -> bool {
        let mut done = true;
        for _ in 0..tics {
            for (column, offset) in self.offsets.iter_mut().enumerate() {
                if *offset >= SCREEN_HEIGHT {
                    continue;
                }
                done = false;
                if *offset < 0 {
                    *offset += 1;
                    continue;
                }
                let speed = if *offset < 16 { *offset + 1 } else { 8 };
                let from = *offset;
                *offset = (from + speed).min(SCREEN_HEIGHT);
                let to = *offset;
                copy_column(
                    screen,
                    &self.new,
                    self.scale,
                    column,
                    (from, from),
                    to - from,
                );
                let rest = SCREEN_HEIGHT - to;
                copy_column(screen, &self.old, self.scale, column, (0, to), rest);
            }
        }
        done
    }
}

/// Copies `rows` rows of a column from row `from` of `source` to row `to` of `screen`.
fn copy_column(
    screen: &mut [u8],
    source: &[u8],
    scale: usize,
    column: usize,
    (from, to): (i32, i32),
    rows: i32,
) {
    let width = COLUMN_WIDTH * scale;
    let at = |row: usize| row * SCREEN_WIDTH as usize * scale + column * width;
    let (from, to) = (from as usize * scale, to as usize * scale);
    for row in 0..rows as usize * scale {
        let pixels = &source[at(from + row)..][..width];
        screen[at(to + row)..][..width].copy_from_slice(pixels);
    }
}
