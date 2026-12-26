//! The pictures of the view as textures: those of the WAD, or finer ones from a folder.
use crate::level::Level;
use doom_gl::{Filter, Painter, Texture, Vertex};
use doom_pictures::image::Image;
use doom_wad::name8;
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Key {
    White,
    Wall(usize),
    Flat(usize),
    /// The number of a lump.
    Sprite(usize),
    /// The top of a solid wall.
    Cap,
    /// The barrel model's picture.
    Barrel,
    /// The top of an arch: plain like `Cap`, but it has to let the player show through.
    Lintel,
}

/// Triangles by the picture on them.
pub type Batches = HashMap<Key, Vec<Vertex>>;

/// A texture with its size in map units, and where its origin is.
#[derive(Clone, Copy)]
pub struct Picture {
    pub texture: Texture,
    pub width: f32,
    pub height: f32,
    pub left: f32,
    pub top: f32,
}

pub struct Textures {
    pictures: HashMap<Key, Picture>,
    /// Where the finer pictures and the models are, if there are any.
    pub folder: Option<PathBuf>,
}

impl Textures {
    pub fn new(painter: &Painter, folder: Option<PathBuf>) -> Self {
        let mut textures = Self {
            pictures: HashMap::new(),
            folder,
        };
        let white = Picture {
            texture: painter.upload((1, 1), &[0xff; 4], Filter::Sharp),
            width: 1.0,
            height: 1.0,
            left: 0.0,
            top: 0.0,
        };
        let cap = textures.finer(painter, "props", "CAP").unwrap_or(white);
        let barrel = textures.finer(painter, "props", "barrel").unwrap_or(white);
        textures.pictures.extend([
            (Key::White, white),
            (Key::Cap, cap),
            (Key::Lintel, cap),
            (Key::Barrel, barrel),
        ]);
        textures
    }

    /// Whether the tops of walls have a picture; else they are plain.
    pub fn has_cap(&self) -> bool {
        self.pictures[&Key::Cap].texture != self.pictures[&Key::White].texture
    }

    /// The picture, which is loaded when it is first needed.
    pub fn get(&mut self, painter: &Painter, level: &Level, key: Key) -> Picture {
        if let Some(&picture) = self.pictures.get(&key) {
            return picture;
        }
        let picture = self.load(painter, level, key);
        self.pictures.insert(key, picture);
        picture
    }

    /// Draws triangles whose pictures were all asked for before.
    pub fn draw(&self, painter: &Painter, batches: &Batches) {
        for (key, corners) in batches {
            painter.draw(self.pictures[key].texture, corners);
        }
    }

    fn load(&self, painter: &Painter, level: &Level, key: Key) -> Picture {
        let (assets, wad) = (level.scene.assets, level.scene.wad);
        let (finer, image) = match key {
            Key::Wall(texture) => {
                let name = name8(&assets.textures[texture].name).to_ascii_uppercase();
                let image = Image::of_texture(assets, wad, texture);
                (self.finer(painter, "textures", &name), image)
            }
            Key::Flat(flat) => {
                let lump = assets.surfaces.first_flat() + flat;
                let name = name8(&wad.lumps[lump].name).to_ascii_uppercase();
                (
                    self.finer(painter, "flats", &name),
                    Image::of_flat(wad, lump),
                )
            }
            Key::Sprite(lump) => (None, Image::of_patch(wad, lump)),
            Key::White | Key::Cap | Key::Barrel | Key::Lintel => unreachable!("made at the start"),
        };
        finer.unwrap_or_else(|| Picture {
            texture: painter.upload((image.width, image.height), &image.rgba, Filter::Sharp),
            width: image.width as f32,
            height: image.height as f32,
            left: image.left as f32,
            top: image.top as f32,
        })
    }

    /// A finer picture for a wall or floor. Its size is the one in map units, so that it lies where the original would.
    ///
    /// The file has the width and height in pixels, those in map units, all as `u32`, and then the pixels.
    fn finer(&self, painter: &Painter, folder: &str, name: &str) -> Option<Picture> {
        let path = self.folder.as_ref()?.join(folder);
        let data = std::fs::read(path.join(format!("{name}.rgba"))).ok()?;
        let (header, pixels) = data.split_at_checked(16)?;
        let word = |i: usize| u32::from_le_bytes(std::array::from_fn(|k| header[4 * i + k]));
        let size = (word(0) as usize, word(1) as usize);
        if pixels.len() != size.0 * size.1 * 4 {
            eprintln!("{name}.rgba: wrong size, keeping the original");
            return None;
        }
        Some(Picture {
            texture: painter.upload(size, pixels, Filter::Smooth),
            width: word(2) as f32,
            height: word(3) as f32,
            left: 0.0,
            top: 0.0,
        })
    }
}
