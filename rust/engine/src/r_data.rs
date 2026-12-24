//! Textures, flats, sprites and colour maps from the WAD (C: r_data.c).
use crate::error::DoomError;
use crate::host::Host;
use crate::prelude::*;
use crate::r_draw::Src;
use crate::sprites::{Spritedef, Spriteframe, load_sprites};
use crate::types::*;
use crate::w_wad::{Lump, Wad, name_key, name8};

/// The bits of a frame without the "full brightness" one.
const FF_FRAMEMASK: i32 = 0x7fff;

/// Little-endian reads from a lump; bytes past the end read as 0 (vanilla read past the lump).
fn rd_u8(b: &[u8], at: usize) -> u8 {
    b.get(at).copied().unwrap_or(0)
}
pub fn rd_i16(b: &[u8], at: usize) -> i16 {
    i16::from_le_bytes([rd_u8(b, at), rd_u8(b, at + 1)])
}
pub fn rd_i32(b: &[u8], at: usize) -> i32 {
    i32::from_le_bytes([
        rd_u8(b, at),
        rd_u8(b, at + 1),
        rd_u8(b, at + 2),
        rd_u8(b, at + 3),
    ])
}
fn rd_name(b: &[u8], at: usize) -> [u8; 8] {
    core::array::from_fn(|i| rd_u8(b, at + i))
}

/// A patch on a texture.
#[derive(Clone, Copy)]
struct TexturePatch {
    x: i32,
    y: i32,
    lump: usize,
}
impl TexturePatch {
    /// The columns of a texture of this width that the patch covers, each with the offset of its
    /// posts in the patch.
    fn columns(self, patch: &[u8], width: i32) -> impl Iterator<Item = (usize, usize)> {
        let end = width.min(self.x + rd_i16(patch, 0) as i32);
        (self.x.max(0)..end).map(move |x| {
            let posts = rd_i32(patch, 8 + 4 * (x - self.x) as usize);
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
    name: [u8; 8],
    width: i32,
    pub height: Fixed,
    patches: Vec<TexturePatch>,
    columns: Vec<Column>,
    /// The columns that lie on several patches; empty until the first of them is drawn.
    pub composite: Vec<u8>,
    composite_size: usize,
}

impl Texture {
    /// Reads a definition from a TEXTURE1 or TEXTURE2 lump.
    fn parse(definition: &[u8], patch_lumps: &[Option<usize>]) -> Result<Self, DoomError> {
        let name = rd_name(definition, 0);
        let mut patches = Vec::new();
        for i in 0..rd_i16(definition, 20).max(0) as usize {
            let at = 22 + 10 * i;
            let lump = patch_lumps
                .get(rd_i16(definition, at + 4) as usize)
                .copied()
                .flatten()
                .ok_or_else(|| DoomError::MissingPatch(name8(&name)))?;
            patches.push(TexturePatch {
                x: rd_i16(definition, at) as i32,
                y: rd_i16(definition, at + 2) as i32,
                lump,
            });
        }
        Ok(Self {
            name,
            width: rd_i16(definition, 12) as i32,
            height: Fixed::from_map(rd_i16(definition, 14)),
            patches,
            columns: Vec::new(),
            composite: Vec::new(),
            composite_size: 0,
        })
    }

    /// Works out where each column comes from. Vanilla stops at a column without a patch.
    fn find_columns(&mut self, wad: &Wad, host: &mut dyn Host) -> Result<(), DoomError> {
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
                host.print(&format!(
                    "R_GenerateLookup: column without a patch ({})\n",
                    name8(&self.name)
                ));
                break;
            }
            if count > 1 {
                if self.composite_size + height > 0x10000 {
                    return Err(DoomError::TextureTooLarge(name8(&self.name)));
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
        let length = rd_u8(posts, at + 1) as i32;
        let top = y + posts[at] as i32;
        // a post cut off at the top still starts with its first pixel, as in vanilla
        let bottom = (top + length).min(height);
        for (i, row) in (top.max(0)..bottom).enumerate() {
            if let Some(pixel) = column.get_mut(row as usize) {
                *pixel = rd_u8(posts, at + 3 + i);
            }
        }
        at += length as usize + 4;
    }
}

/// The lumps that the patch numbers in texture definitions stand for.
fn load_patch_names(wad: &Wad) -> Result<Vec<Option<usize>>, DoomError> {
    let names = wad.read(wad.find("PNAMES")?)?;
    let count = rd_i32(names, 0).max(0) as usize;
    let lump = |i| wad.check_num_for_name(&name8(&rd_name(names, 4 + 8 * i)));
    Ok((0..count).map(lump).collect())
}

fn load_textures(wad: &Wad) -> Result<Vec<Texture>, DoomError> {
    let patch_lumps = load_patch_names(wad)?;
    // the shareware game has no TEXTURE2
    let second = wad.check_num_for_name("TEXTURE2");
    let mut textures = Vec::new();
    for lump in [Some(wad.find("TEXTURE1")?), second].into_iter().flatten() {
        let data = wad.read(lump)?;
        for i in 0..rd_i32(data, 0).max(0) as usize {
            let offset = rd_i32(data, 4 + 4 * i) as usize;
            let definition = data.get(offset..).ok_or(DoomError::BadTextureDirectory)?;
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

/// The pictures of the 3D view.
#[derive(Default)]
pub struct Assets {
    pub textures: Vec<Texture>,
    texture_numbers: ::alloc::collections::BTreeMap<[u8; 8], usize>,
    /// The texture shown for each texture, which changes for animated ones.
    pub texturetranslation: Vec<usize>,
    first_flat: usize,
    /// The flat that stands for the open sky.
    pub sky_flat: usize,
    /// The flat shown for each flat, which changes for animated ones.
    pub flattranslation: Vec<usize>,
    pub firstspritelump: usize,
    pub sprite_lumps: Vec<SpriteLump>,
    sprites: Vec<Spritedef>,
    pub colormaps: Vec<u8>,
}

impl Assets {
    /// Loads everything; `modified` says that lumps may take the place of original sprites.
    pub fn load(wad: &Wad, modified: bool, host: &mut dyn Host) -> Result<Self, DoomError> {
        let mut textures = load_textures(wad)?;
        for texture in &mut textures {
            texture.find_columns(wad, host)?;
        }
        let mut texture_numbers = ::alloc::collections::BTreeMap::new();
        for (i, texture) in textures.iter().enumerate() {
            // the first texture with a name wins
            texture_numbers.entry(name_key(&texture.name)).or_insert(i);
        }

        let first_flat = wad.find("F_START")? + 1;
        let flats = wad.find("F_END")? - first_flat;

        let firstspritelump = wad.find("S_START")? + 1;
        let sprite_range = firstspritelump..wad.find("S_END")?;
        let sprite_lumps = wad.lumps[sprite_range.clone()]
            .iter()
            .map(|lump| SpriteLump {
                width: Fixed::from_map(rd_i16(&lump.data, 0)),
                offset: Fixed::from_map(rd_i16(&lump.data, 4)),
                top_offset: Fixed::from_map(rd_i16(&lump.data, 6)),
            });

        Ok(Self {
            texturetranslation: (0..textures.len()).collect(),
            textures,
            texture_numbers,
            first_flat,
            sky_flat: wad.find("F_SKY1")? - first_flat,
            flattranslation: (0..flats).collect(),
            firstspritelump,
            sprite_lumps: sprite_lumps.collect(),
            sprites: load_sprites(wad, sprite_range, modified)?,
            colormaps: wad.read(wad.find("COLORMAP")?)?.to_vec(),
        })
    }

    /// The number of a flat, counted from the first one.
    pub fn flat(&self, wad: &Wad, name: &str) -> Result<usize, DoomError> {
        let shown = || String::from_utf8_lossy(&name.as_bytes()[..name.len().min(8)]).into_owned();
        let lump = wad
            .check_num_for_name(name)
            .ok_or_else(|| DoomError::MissingFlat(shown()))?;
        Ok(lump - self.first_flat)
    }

    /// The lump that currently shows a flat.
    pub fn flat_lump(&self, flat: usize) -> usize {
        self.first_flat + self.flattranslation[flat]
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
    pub fn sprite_frame(&self, sprite: SpriteNum, frame: i32) -> Spriteframe {
        let frames = &self.sprites[sprite as usize].spriteframes;
        match frames.get((frame & FF_FRAMEMASK) as usize) {
            Some(frame) => *frame,
            None => panic!("R_ProjectSprite: invalid sprite frame {sprite:?} : {frame} "),
        }
    }
}
