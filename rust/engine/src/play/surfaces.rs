//! What the rules have to know of the textures and flats, whose pictures are only for the view.
use crate::error::DoomError;
use crate::prelude::*;
use crate::wad::{Wad, name_key};
use alloc::collections::BTreeMap;

#[derive(Default)]
pub struct Surfaces {
    texture_numbers: BTreeMap<[u8; 8], usize>,
    texture_heights: Vec<Fixed>,
    first_flat: usize,
    /// The flat that stands for the open sky.
    pub sky_flat: usize,
}

impl Surfaces {
    /// `textures` are the names and heights of all textures, in their order.
    pub fn new(
        wad: &Wad,
        textures: impl Iterator<Item = ([u8; 8], Fixed)>,
    ) -> Result<Self, DoomError> {
        let first_flat = wad.find("F_START")? + 1;
        let mut surfaces = Self {
            first_flat,
            sky_flat: wad.find("F_SKY1")? - first_flat,
            ..Self::default()
        };
        for (number, (name, height)) in textures.enumerate() {
            // the first texture with a name wins
            surfaces.texture_numbers.entry(name).or_insert(number);
            surfaces.texture_heights.push(height);
        }
        Ok(surfaces)
    }

    /// The lump of the first flat.
    pub fn first_flat(&self) -> usize {
        self.first_flat
    }

    /// The number of a flat, counted from the first one.
    pub fn flat(&self, wad: &Wad, name: &str) -> Result<usize, DoomError> {
        let shown = || String::from_utf8_lossy(&name.as_bytes()[..name.len().min(8)]).into_owned();
        let lump = wad
            .number_of(name)
            .ok_or_else(|| DoomError::MissingFlat(shown()))?;
        Ok(lump - self.first_flat)
    }

    /// The number of a texture; names that start with "-" stand for no texture.
    pub fn check_texture(&self, name: &str) -> Option<usize> {
        if name.starts_with('-') {
            return Some(0);
        }
        self.texture_numbers
            .get(&name_key(name.as_bytes()))
            .copied()
    }

    pub fn texture(&self, name: &str) -> Result<usize, DoomError> {
        self.check_texture(name)
            .ok_or_else(|| DoomError::MissingTexture(name.to_string()))
    }

    pub fn texture_height(&self, texture: usize) -> Fixed {
        self.texture_heights[texture]
    }
}
