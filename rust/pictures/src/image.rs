//! Pictures decoded to colours, for views that do not draw with the palette.
use crate::assets::Assets;
use alloc::vec;
use alloc::vec::Vec;
use doom_sim::prelude::FRACBITS;
use doom_wad::Wad;
use doom_wad::bytes::{read_i16, read_i32, read_u8};

pub struct Image {
    pub width: usize,
    pub height: usize,
    /// Red, green, blue and opacity of each pixel, the top row first.
    pub rgba: Vec<u8>,
    /// Where the origin of a sprite is in it; 0 for walls and flats.
    pub left: i32,
    pub top: i32,
}

impl Image {
    fn empty(width: i32, height: i32) -> Self {
        let (width, height) = (width.max(1) as usize, height.max(1) as usize);
        Self {
            width,
            height,
            rgba: vec![0; width * height * 4],
            left: 0,
            top: 0,
        }
    }

    /// A lump with a picture made of columns.
    pub fn of_patch(wad: &Wad, lump: usize) -> Self {
        let patch = &wad.lumps[lump].data;
        let field = |at| read_i16(patch, at) as i32;
        let mut image = Self {
            left: field(4),
            top: field(6),
            ..Self::empty(field(0), field(2))
        };
        image.add_patch(wad.data_of("PLAYPAL"), patch, 0, 0);
        image
    }

    pub fn of_texture(assets: &Assets, wad: &Wad, texture: usize) -> Self {
        let texture = &assets.textures[texture];
        let mut image = Self::empty(texture.width, texture.height >> FRACBITS);
        for patch in &texture.patches {
            let data = &wad.lumps[patch.lump].data;
            image.add_patch(wad.data_of("PLAYPAL"), data, patch.x, patch.y);
        }
        image
    }

    /// A lump with a flat.
    pub fn of_flat(wad: &Wad, lump: usize) -> Self {
        let mut image = Self::empty(64, 64);
        let (palette, flat) = (wad.data_of("PLAYPAL"), &wad.lumps[lump].data);
        for (i, pixel) in image.rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            *pixel = color(palette, read_u8(flat, i));
        }
        image
    }

    /// Whether one can see through some of it.
    pub fn has_holes(&self) -> bool {
        self.rgba
            .as_chunks::<4>()
            .0
            .iter()
            .any(|&[_, _, _, opacity]| opacity == 0)
    }

    /// Draws a patch with its top left corner at `(x, y)`.
    fn add_patch(&mut self, palette: &[u8], patch: &[u8], x: i32, y: i32) {
        for column in 0..read_i16(patch, 0) as i32 {
            let to = x + column;
            if !(0..self.width as i32).contains(&to) {
                continue;
            }
            let mut post = read_i32(patch, 8 + 4 * column as usize) as usize;
            while let Some(&first_row) = patch.get(post)
                && first_row != 0xff
            {
                let length = read_u8(patch, post + 1) as usize;
                for i in 0..length {
                    let row = y + first_row as i32 + i as i32;
                    if (0..self.height as i32).contains(&row) {
                        let at = (row as usize * self.width + to as usize) * 4;
                        let pixel = color(palette, read_u8(patch, post + 3 + i));
                        self.rgba[at..at + 4].copy_from_slice(&pixel);
                    }
                }
                post += length + 4;
            }
        }
    }
}

fn color(palette: &[u8], number: u8) -> [u8; 4] {
    let part = |i| read_u8(palette, number as usize * 3 + i);
    [part(0), part(1), part(2), 0xff]
}
