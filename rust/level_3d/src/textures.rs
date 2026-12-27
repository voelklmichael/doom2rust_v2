//! The pictures of the view as textures: those of the WAD as they are or upscaled, or finer ones from a folder.
use crate::level::Level;
use doom_gl::{Filter, Painter, Texture, Vertex};
use doom_pictures::image::Image;
use doom_pictures::scene::Art;
use doom_wad::name8;
use doom_xbrz::{Border, Enlarger, Pixel};
use std::collections::HashMap;
use std::path::PathBuf;

/// How many times larger upscaled pictures are in both directions.
const UPSCALED: usize = 4;
/// How many pixels around a sprite are left empty when it is upscaled, so that its outermost ones get smooth edges too.
const MARGIN: usize = 1;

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
    /// How much of the size is an empty margin at each side.
    pub margin: f32,
}

pub struct Textures {
    pictures: HashMap<(Art, Key), Picture>,
    /// The mean colors of walls.
    tones: HashMap<usize, [f32; 3]>,
    /// Which of them are shown.
    pub art: Art,
    enlarger: Enlarger,
    /// Where the finer pictures are, if there are any.
    folder: Option<PathBuf>,
}

impl Textures {
    pub fn new(painter: &Painter, folder: Option<PathBuf>) -> Self {
        let mut textures = Self {
            pictures: HashMap::new(),
            tones: HashMap::new(),
            art: Art::Original,
            enlarger: Enlarger::new(UPSCALED),
            folder,
        };
        let white = Picture {
            texture: painter.upload((1, 1), &[0xff; 4], Filter::Sharp),
            width: 1.0,
            height: 1.0,
            left: 0.0,
            top: 0.0,
            margin: 0.0,
        };
        let cap = textures.finer(painter, "props", "CAP").unwrap_or(white);
        let barrel = textures.finer(painter, "props", "barrel").unwrap_or(white);
        for (art, cap, barrel) in [
            (Art::Original, white, white),
            (Art::Upscaled, white, white),
            (Art::Hd, cap, barrel),
        ] {
            textures.pictures.extend([
                ((art, Key::White), white),
                ((art, Key::Cap), cap),
                ((art, Key::Lintel), cap),
                ((art, Key::Barrel), barrel),
            ]);
        }
        textures
    }

    /// Whether the tops of walls have a picture; else they are plain.
    pub fn has_cap(&self) -> bool {
        let texture = |key| self.pictures[&(self.art, key)].texture;
        texture(Key::Cap) != texture(Key::White)
    }

    /// The mean color of the original `texture` of a wall.
    pub fn tone(&mut self, level: &Level, texture: usize) -> [f32; 3] {
        let scene = &level.scene;
        *self.tones.entry(texture).or_insert_with(|| {
            let image = Image::of_texture(scene.assets, scene.wad, texture);
            let pixels = image.rgba.as_chunks::<4>().0;
            let solid = pixels.iter().filter(|pixel| pixel[3] != 0);
            let count = solid.clone().count().max(1) as f32;
            [0, 1, 2].map(|i| solid.clone().map(|p| p[i] as f32).sum::<f32>() / count / 255.0)
        })
    }

    /// The picture, which is loaded when it is first needed.
    pub fn get(&mut self, painter: &Painter, level: &Level, key: Key) -> Picture {
        if let Some(&picture) = self.pictures.get(&(self.art, key)) {
            return picture;
        }
        let picture = self.load(painter, level, key);
        self.pictures.insert((self.art, key), picture);
        picture
    }

    /// Draws triangles whose pictures were all asked for before.
    pub fn draw(&self, painter: &Painter, batches: &Batches) {
        for (key, corners) in batches {
            painter.draw(self.pictures[&(self.art, *key)].texture, corners);
        }
    }

    fn load(&self, painter: &Painter, level: &Level, key: Key) -> Picture {
        let (assets, wad) = (level.scene.assets, level.scene.wad);
        let (folder, name, image) = match key {
            Key::Wall(texture) => {
                let image = Image::of_texture(assets, wad, texture);
                ("textures", &assets.textures[texture].name, image)
            }
            Key::Flat(flat) => {
                let lump = assets.surfaces.first_flat() + flat;
                ("flats", &wad.lumps[lump].name, Image::of_flat(wad, lump))
            }
            Key::Sprite(lump) => {
                let image = Image::of_patch(wad, lump);
                ("sprites", &wad.lumps[lump].name, image)
            }
            Key::White | Key::Cap | Key::Barrel | Key::Lintel => unreachable!("made at the start"),
        };
        let is_sprite = matches!(key, Key::Sprite(_));
        if self.art == Art::Hd {
            let name = name8(name).to_ascii_uppercase();
            if let Some(finer) = self.finer(painter, folder, &name) {
                // that of a sprite has the same margin as an upscaled one
                let margin = if is_sprite { MARGIN } else { 0 };
                return Picture {
                    left: (image.left + margin as i32) as f32,
                    top: (image.top + margin as i32) as f32,
                    margin: margin as f32,
                    ..finer
                };
            }
        }
        match self.art {
            Art::Original => Picture {
                texture: painter.upload((image.width, image.height), &image.rgba, Filter::Sharp),
                width: image.width as f32,
                height: image.height as f32,
                left: image.left as f32,
                top: image.top as f32,
                margin: 0.0,
            },
            Art::Upscaled | Art::Hd => self.upscaled(painter, &image, is_sprite),
        }
    }

    fn upscaled(&self, painter: &Painter, image: &Image, is_sprite: bool) -> Picture {
        let (margin, border) = if is_sprite {
            (MARGIN, Border::Ends)
        } else {
            (0, Border::Repeats)
        };
        let (width, height) = (image.width + 2 * margin, image.height + 2 * margin);
        let mut pixels = vec![[0; 4]; width * height];
        for (y, row) in image.rgba.chunks(image.width * 4).enumerate() {
            let start = (y + margin) * width + margin;
            pixels[start..start + image.width].copy_from_slice(row.as_chunks::<4>().0);
        }
        let mut large = self.enlarger.enlarge(&pixels, width, border);
        if pixels.iter().any(|pixel| pixel[3] == 0) {
            fill_colors(&mut large, &pixels, width);
        }
        let size = (width * UPSCALED, height * UPSCALED);
        Picture {
            texture: painter.upload(size, large.as_flattened(), Filter::Smooth),
            width: width as f32,
            height: height as f32,
            left: (image.left + margin as i32) as f32,
            top: (image.top + margin as i32) as f32,
            margin: margin as f32,
        }
    }

    /// A finer picture for a wall, a floor or a sprite. Its size is the one in map units, so that it lies where the original would.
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
            texture: painter.upload(size, pixels, Filter::Relief),
            width: word(2) as f32,
            height: word(3) as f32,
            left: 0.0,
            top: 0.0,
            margin: 0.0,
        })
    }
}

/// Gives the empty pixels of an upscaled picture the color of what is next to them in the `original`: smooth filters mix it
/// into the edges.
fn fill_colors(large: &mut [Pixel], original: &[Pixel], width: usize) {
    let height = original.len() / width;
    let around = |x: usize, y: usize| {
        let mut sum = [0; 3];
        let mut count = 0;
        for y in y.saturating_sub(1)..(y + 2).min(height) {
            for pixel in &original[y * width..][x.saturating_sub(1)..(x + 2).min(width)] {
                if pixel[3] != 0 {
                    count += 1;
                    for (sum, &part) in sum.iter_mut().zip(pixel) {
                        *sum += part as u32;
                    }
                }
            }
        }
        sum.map(|sum| (sum / count.max(1)) as u8)
    };
    for (i, _) in original.iter().enumerate().filter(|(_, p)| p[3] == 0) {
        let (x, y) = (i % width, i / width);
        let [r, g, b] = around(x, y);
        for row in 0..UPSCALED {
            let start = (y * UPSCALED + row) * width * UPSCALED + x * UPSCALED;
            for pixel in &mut large[start..start + UPSCALED] {
                if pixel[3] == 0 {
                    *pixel = [r, g, b, 0];
                }
            }
        }
    }
}
