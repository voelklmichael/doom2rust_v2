//! Textures, flats, sprites and colour maps from the WAD (C: r_data.c).
use crate::error::PictureError;
use crate::sprites::{SpriteDefinition, SpriteFrame, load_sprites};
use doom_sim::prelude::*;
use doom_sim::surfaces::Surfaces;
use doom_wad::bytes::{read_i16, read_i32, read_u8};
use doom_wad::{Lump, Wad, name_key, name8};

/// The bits of a frame without the "full brightness" one.
const FF_FRAME_MASK: i32 = 0x7fff;

fn rd_name(b: &[u8], at: usize) -> [u8; 8] {
    core::array::from_fn(|i| read_u8(b, at + i))
}

/// A patch on a texture.
#[derive(Clone, Copy)]
pub(crate) struct TexturePatch {
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) lump: usize,
}
impl TexturePatch {
    /// The columns of a texture of this width that the patch covers, each with the offset of its
    /// posts in the patch.
    fn columns(self, patch: &[u8], width: i32) -> impl Iterator<Item = (usize, usize)> {
        let end = width.min(self.x + read_i16(patch, 0) as i32);
        (self.x.max(0)..end).map(move |x| {
            let posts = read_i32(patch, 8 + 4 * (x - self.x) as usize);
            (x as usize, posts as usize)
        })
    }
}

/// Where the pixels of a texture's column are.
#[derive(Clone, Copy)]
enum Column {
    /// On none of the patches.
    Empty,
    /// On a single patch: the offset of the first pixel in that lump.
    Patch { lump: usize, offset: u16 },
    /// On several patches: the offset in the composite of the texture.
    Composite { offset: u16 },
}

pub struct Texture {
    pub name: [u8; 8],
    pub(crate) width: i32,
    pub height: Fixed,
    pub(crate) patches: Vec<TexturePatch>,
    columns: Vec<Column>,
    /// The columns that lie on several patches; empty until the first of them is drawn.
    pub composite: Vec<u8>,
    composite_size: usize,
}

impl Texture {
    /// Reads a definition from a TEXTURE1 or TEXTURE2 lump.
    fn parse(definition: &[u8], patch_lumps: &[Option<usize>]) -> Result<Self, PictureError> {
        let name = rd_name(definition, 0);
        let mut patches = Vec::new();
        for i in 0..read_i16(definition, 20).max(0) as usize {
            let at = 22 + 10 * i;
            let lump = patch_lumps
                .get(read_i16(definition, at + 4) as usize)
                .copied()
                .flatten()
                .ok_or_else(|| PictureError::MissingPatch(name8(&name)))?;
            patches.push(TexturePatch {
                x: read_i16(definition, at) as i32,
                y: read_i16(definition, at + 2) as i32,
                lump,
            });
        }
        Ok(Self {
            name,
            width: read_i16(definition, 12) as i32,
            height: Fixed::from_map(read_i16(definition, 14)),
            patches,
            columns: Vec::new(),
            composite: Vec::new(),
            composite_size: 0,
        })
    }

    /// Works out where each column comes from. Vanilla stops at a column without a patch.
    /// Adds what is odd to `warnings`.
    fn find_columns(&mut self, wad: &Wad, warnings: &mut Vec<String>) -> Result<(), PictureError> {
        let width = self.width.max(0) as usize;
        let height = (self.height >> FRACBITS).max(0) as usize;
        let mut patch_count = vec![0; width];
        self.columns = vec![Column::Empty; width];
        for patch in &self.patches {
            for (x, posts) in patch.columns(&wad.lumps[patch.lump].data, self.width) {
                patch_count[x] += 1;
                self.columns[x] = Column::Patch {
                    lump: patch.lump,
                    // the pixels follow the three bytes that start a post
                    offset: posts.wrapping_add(3) as u16,
                };
            }
        }
        for (column, count) in self.columns.iter_mut().zip(patch_count) {
            if count == 0 {
                warnings.push(format!(
                    "R_GenerateLookup: column without a patch ({})",
                    name8(&self.name)
                ));
                break;
            }
            if count > 1 {
                if self.composite_size + height > 0x10000 {
                    return Err(PictureError::TextureTooLarge(name8(&self.name)));
                }
                *column = Column::Composite {
                    offset: self.composite_size as u16,
                };
                self.composite_size += height;
            }
        }
        Ok(())
    }

    /// Draws the columns that lie on several patches.
    fn compose(&mut self, lumps: &[Lump]) {
        // vanilla leaves what is between the posts uninitialised; it is never drawn
        let mut composite = vec![0; self.composite_size];
        let height = self.height >> FRACBITS;
        for patch in &self.patches {
            let data = &lumps[patch.lump].data;
            for (x, posts) in patch.columns(data, self.width) {
                if let Column::Composite { offset } = self.columns[x] {
                    let posts = data.get(posts..).unwrap_or(&[]);
                    draw_posts(posts, &mut composite[offset as usize..], patch.y, height);
                }
            }
        }
        self.composite = composite;
    }
}

/// Copies the posts of a patch column into a composite column that is `height` pixels high.
/// A post is: the row it starts at, its length, a padding byte, the pixels, a padding byte.
fn draw_posts(posts: &[u8], column: &mut [u8], y: i32, height: i32) {
    let mut at = 0;
    while at < posts.len() && posts[at] != 0xff {
        let length = read_u8(posts, at + 1) as i32;
        let top = y + posts[at] as i32;
        // a post cut off at the top still starts with its first pixel, as in vanilla
        let bottom = (top + length).min(height);
        for (i, row) in (top.max(0)..bottom).enumerate() {
            if let Some(pixel) = column.get_mut(row as usize) {
                *pixel = read_u8(posts, at + 3 + i);
            }
        }
        at += length as usize + 4;
    }
}

/// The lumps that the patch numbers in texture definitions stand for.
fn load_patch_names(wad: &Wad) -> Result<Vec<Option<usize>>, PictureError> {
    let names = wad.read(wad.find("PNAMES")?)?;
    let count = read_i32(names, 0).max(0) as usize;
    let lump = |i| wad.number_of(&name8(&rd_name(names, 4 + 8 * i)));
    Ok((0..count).map(lump).collect())
}

fn load_textures(wad: &Wad) -> Result<Vec<Texture>, PictureError> {
    let patch_lumps = load_patch_names(wad)?;
    // the shareware game has no TEXTURE2
    let second = wad.number_of("TEXTURE2");
    let mut textures = Vec::new();
    for lump in [Some(wad.find("TEXTURE1")?), second].into_iter().flatten() {
        let data = wad.read(lump)?;
        for i in 0..read_i32(data, 0).max(0) as usize {
            let offset = read_i32(data, 4 + 4 * i) as usize;
            let definition = data
                .get(offset..)
                .ok_or(PictureError::BadTextureDirectory)?;
            textures.push(Texture::parse(definition, &patch_lumps)?);
        }
    }
    Ok(textures)
}

/// Where a sprite's picture is in relation to the thing it shows.
#[derive(Clone, Copy)]
pub struct SpriteLump {
    pub width: Fixed,
    pub offset: Fixed,
    pub top_offset: Fixed,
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

/// The pictures of the 3D view.
#[derive(Default)]
pub struct Assets {
    pub textures: Vec<Texture>,
    /// What the rules know of the textures and flats too.
    pub surfaces: Surfaces,
    /// The texture shown for each texture, which changes for animated ones.
    pub texture_translation: Vec<usize>,
    /// The flat shown for each flat, which changes for animated ones.
    pub flat_translation: Vec<usize>,
    pub first_sprite_lump: usize,
    pub sprite_lumps: Vec<SpriteLump>,
    sprites: Vec<SpriteDefinition>,
    pub colormaps: Vec<u8>,
}

impl Assets {
    /// Loads everything; `modified` says that lumps may take the place of original sprites. Adds what is odd to
    /// `warnings`.
    pub fn load(
        wad: &Wad,
        modified: bool,
        warnings: &mut Vec<String>,
    ) -> Result<Self, PictureError> {
        let mut textures = load_textures(wad)?;
        for texture in &mut textures {
            texture.find_columns(wad, warnings)?;
        }
        let names = textures.iter().map(|t| (name_key(&t.name), t.height));
        let surfaces = Surfaces::new(wad, names)?;
        let flats = wad.find("F_END")? - surfaces.first_flat();

        let first_sprite_lump = wad.find("S_START")? + 1;
        let sprite_range = first_sprite_lump..wad.find("S_END")?;
        let sprite_lumps = wad.lumps[sprite_range.clone()]
            .iter()
            .map(|lump| SpriteLump {
                width: Fixed::from_map(read_i16(&lump.data, 0)),
                offset: Fixed::from_map(read_i16(&lump.data, 4)),
                top_offset: Fixed::from_map(read_i16(&lump.data, 6)),
            });

        Ok(Self {
            texture_translation: (0..textures.len()).collect(),
            textures,
            surfaces,
            flat_translation: (0..flats).collect(),
            first_sprite_lump,
            sprite_lumps: sprite_lumps.collect(),
            sprites: load_sprites(wad, sprite_range, modified)?,
            colormaps: wad.read(wad.find("COLORMAP")?)?.to_vec(),
        })
    }

    /// The lump that currently shows a flat.
    pub fn flat_lump(&self, flat: usize) -> usize {
        self.surfaces.first_flat() + self.flat_translation[flat]
    }

    /// Where the pixels of a texture's column are; the texture repeats every power of two.
    pub fn texture_column(&mut self, lumps: &[Lump], number: usize, x: i32) -> (Src, usize) {
        let texture = &mut self.textures[number];
        let period = 1 << texture.width.max(1).ilog2();
        let offset = match texture.columns[(x & (period - 1)) as usize] {
            Column::Patch { lump, offset } => return (Src::Lump(lump), offset as usize),
            Column::Composite { offset } => offset,
            Column::Empty => 0,
        };
        if texture.composite.is_empty() {
            texture.compose(lumps);
        }
        (Src::Composite(number), offset as usize)
    }

    /// The pictures of a thing or weapon; `frame` may have the "full brightness" bit.
    pub fn sprite_frame(&self, sprite: SpriteNum, frame: i32) -> SpriteFrame {
        let frames = &self.sprites[sprite as usize].sprite_frames;
        match frames.get((frame & FF_FRAME_MASK) as usize) {
            Some(frame) => *frame,
            None => panic!("R_ProjectSprite: invalid sprite frame {sprite:?} : {frame} "),
        }
    }
}
