//! Texture, flat and sprite data loading and lookup (C: r_data.c).
use crate::error::DoomError;
use crate::game::GameState;
use crate::i_system::{console_stdout, i_error};
use crate::prelude::*;
use crate::r_draw::Src;
use crate::renderer::Scene;
use crate::sim::AsSim;
use crate::sim::Sim;
use crate::types::*;
use crate::w_wad::{Wad, name_key};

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

/// One patch of a texture definition (TEXTUREx lump entry, patch number resolved to a lump).
#[derive(Clone, Copy)]
pub struct TexPatch {
    pub originx: i16,
    pub originy: i16,
    pub patch: usize,
}
pub struct Texture {
    pub name: [u8; 8],
    pub width: i16,
    pub height: i16,
    pub patches: Vec<TexPatch>,
}

/// Copies the posts of one patch column into a composite column of `cacheheight` bytes.
/// `col` starts at the first post (topdelta, length, pad, data..., pad, ..., 0xff).
fn draw_column_in_cache(col: &[u8], cache: &mut [u8], originy: i32, cacheheight: i32) {
    let mut p = 0usize;
    while p < col.len() && col[p] != 0xff {
        let topdelta = col[p] as i32;
        let mut count = rd_u8(col, p + 1) as i32;
        let source = p + 3;
        let mut position = originy + topdelta;
        if position < 0 {
            count += position;
            // vanilla does not advance the source pointer when clipping at the top
            position = 0;
        }
        if position + count > cacheheight {
            count = cacheheight - position;
        }
        if count > 0 {
            let n = count as usize;
            for k in 0..n {
                // data bytes past the end of the lump read as 0
                let v = rd_u8(col, source + k);
                let d = position as usize + k;
                if d < cache.len() {
                    cache[d] = v;
                }
            }
        }
        p += rd_u8(col, p + 1) as usize + 4;
    }
}

pub fn generate_composite(s: &mut Scene, texnum: usize) {
    let tn = texnum;
    let size = s.assets.texturecompositesize[tn] as usize;
    // zero-initialised (vanilla: uninitialised zone block; the gaps are never drawn)
    let mut block = vec![0u8; size];
    let texture = &s.assets.textures[tn];
    let collump = &s.assets.texturecolumnlump[tn];
    let colofs = &s.assets.texturecolumnofs[tn];
    for patch in &texture.patches {
        let realpatch = &s.lumps[patch.patch].data;
        let x1 = patch.originx as i32;
        let mut x2 = x1 + rd_i16(realpatch, 0) as i32;
        let mut x = if x1 < 0 { 0 } else { x1 };
        if x2 > texture.width as i32 {
            x2 = texture.width as i32;
        }
        while x < x2 {
            if collump[x as usize].is_none() {
                let ofs = rd_i32(realpatch, 8 + 4 * (x - x1) as usize) as usize;
                let start = (colofs[x as usize] as usize).min(block.len());
                draw_column_in_cache(
                    realpatch.get(ofs..).unwrap_or(&[]),
                    &mut block[start..],
                    patch.originy as i32,
                    texture.height as i32,
                );
            }
            x += 1;
        }
    }
    s.assets.texturecomposite[tn] = block;
}

pub fn generate_lookup(g: &mut GameState, texnum: usize) {
    let tn = texnum;
    g.assets.texturecomposite[tn] = Vec::new();
    g.assets.texturecompositesize[tn] = 0;
    let width = g.assets.textures[tn].width as usize;
    let height = g.assets.textures[tn].height as i32;
    let mut patchcount = vec![0u8; width];
    let mut collump = vec![Some(0); width];
    let mut colofs = vec![0u16; width];
    let mut compositesize = 0i32;
    let patches = g.assets.textures[tn].patches.clone();
    for patch in &patches {
        let realpatch = &g.w_wad.lumps[patch.patch].data;
        let x1 = patch.originx as i32;
        let mut x2 = x1 + rd_i16(realpatch, 0) as i32;
        let mut x = if x1 < 0 { 0 } else { x1 };
        if x2 > width as i32 {
            x2 = width as i32;
        }
        while x < x2 {
            patchcount[x as usize] = patchcount[x as usize].wrapping_add(1);
            collump[x as usize] = Some(patch.patch);
            colofs[x as usize] = (rd_i32(realpatch, 8 + 4 * (x - x1) as usize) + 3) as u16;
            x += 1;
        }
    }
    for x in 0..width {
        if patchcount[x] == 0 {
            host_println!(
                g,
                "R_GenerateLookup: column without a patch ({})",
                crate::w_wad::name8(&g.assets.textures[tn].name)
            );
            // vanilla returns here, leaving the remaining columns unset
            g.assets.texturecolumnlump[tn] = collump;
            g.assets.texturecolumnofs[tn] = colofs;
            g.assets.texturecompositesize[tn] = compositesize;
            return;
        }
        if patchcount[x] > 1 {
            collump[x] = None;
            colofs[x] = compositesize as u16;
            if compositesize > 0x10000 - height {
                i_error(
                    g,
                    &::alloc::format!("R_GenerateLookup: texture {} is >64k", texnum),
                );
            }
            compositesize += height;
        }
    }
    g.assets.texturecolumnlump[tn] = collump;
    g.assets.texturecolumnofs[tn] = colofs;
    g.assets.texturecompositesize[tn] = compositesize;
}

/// Source and offset of column `col` of texture `tex` (the column's first byte, past the
/// post header for patch based columns). Out-of-range reads of the source read as 0.
pub fn get_column(s: &mut Scene, tex: usize, col: i32) -> (Src, usize) {
    let t = tex;
    let col = (col & s.assets.texturewidthmask[t]) as usize;
    let lump = s.assets.texturecolumnlump[t][col];
    let ofs = s.assets.texturecolumnofs[t][col] as usize;
    if let Some(lump @ 1..) = lump {
        return (Src::Lump(lump), ofs);
    }
    if s.assets.texturecomposite[t].is_empty() && s.assets.texturecompositesize[t] > 0 {
        generate_composite(s, tex);
    }
    (Src::Composite(t), ofs)
}

pub fn init_textures(g: &mut GameState) {
    // PNAMES: patch number -> lump
    let pn_lump = g.w_wad.get_num_for_name("PNAMES");
    let pnames = g.w_wad.lump_data(pn_lump).to_vec();
    let nummappatches = rd_i32(&pnames, 0);
    let mut patchlookup: Vec<Option<usize>> = Vec::with_capacity(nummappatches.max(0) as usize);
    for i in 0..nummappatches.max(0) as usize {
        // PNAMES entries are 8 byte, possibly unterminated names
        let raw: Vec<u8> = (0..8).map(|k| rd_u8(&pnames, 4 + i * 8 + k)).collect();
        let n = raw.iter().position(|&c| c == 0).unwrap_or(8);
        let name = String::from_utf8_lossy(&raw[..n]).into_owned();
        patchlookup.push(g.w_wad.check_num_for_name(&name));
    }
    let l1 = g.w_wad.get_num_for_name("TEXTURE1");
    let maptex1 = g.w_wad.lump_data(l1).to_vec();
    let l2 = g.w_wad.check_num_for_name("TEXTURE2");
    let maptex2: Vec<u8> = if let Some(l2) = l2 {
        g.w_wad.lump_data(l2).to_vec()
    } else {
        Vec::new()
    };
    let numtextures1 = rd_i32(&maptex1, 0).max(0) as usize;
    let numtextures2 = if l2.is_some() {
        rd_i32(&maptex2, 0).max(0) as usize
    } else {
        0
    };
    let numtextures = numtextures1 + numtextures2;
    g.assets.numtextures = numtextures;
    let temp1 = g.w_wad.get_num_for_name("S_START");
    let temp2 = g.w_wad.get_num_for_name("S_END") - 1;
    let temp3 = (temp2 - temp1).div_ceil(64) + numtextures.div_ceil(64);
    if console_stdout() {
        host_print!(g, "[");
        for _ in 0..temp3 + 9 {
            host_print!(g, " ");
        }
        host_print!(g, "]");
        for _ in 0..temp3 + 10 {
            host_print!(g, "\x08");
        }
    }
    let mut textures: Vec<Texture> = Vec::with_capacity(numtextures);
    for i in 0..numtextures {
        if i & 63 == 0 {
            host_print!(g, ".");
        }
        let (maptex, maxoff, dir_index) = if i < numtextures1 {
            (&maptex1, maptex1.len() as i32, i)
        } else {
            (&maptex2, maptex2.len() as i32, i - numtextures1)
        };
        let offset = rd_i32(maptex, 4 + 4 * dir_index);
        if offset > maxoff {
            i_error(g, "R_InitTextures: bad texture directory");
        }
        let m = offset.max(0) as usize;
        let mut name = [0_u8; 8];
        for (k, c) in name.iter_mut().enumerate() {
            *c = rd_u8(maptex, m + k);
        }
        let width = rd_i16(maptex, m + 12);
        let height = rd_i16(maptex, m + 14);
        let patchcount = rd_i16(maptex, m + 20);
        let mut patches = Vec::new();
        for j in 0..patchcount.max(0) as usize {
            let at = m + 22 + 10 * j;
            let pn = rd_i16(maptex, at + 4);
            let found = usize::try_from(pn)
                .ok()
                .and_then(|pn| patchlookup.get(pn).copied().flatten());
            let Some(patch) = found else {
                i_error(
                    g,
                    &::alloc::format!(
                        "R_InitTextures: Missing patch in texture {}",
                        crate::w_wad::name8(&name)
                    ),
                );
            };
            patches.push(TexPatch {
                originx: rd_i16(maptex, at),
                originy: rd_i16(maptex, at + 2),
                patch,
            });
        }
        let mut j = 1i32;
        while j * 2 <= width as i32 {
            j <<= 1;
        }
        g.assets.texturewidthmask.push(j - 1);
        g.assets.textureheight.push(Fixed::from_map(height));
        textures.push(Texture {
            name,
            width,
            height,
            patches,
        });
    }
    let n = numtextures;
    g.assets.textures = textures;
    g.assets.texturecolumnlump = vec![Vec::new(); n];
    g.assets.texturecolumnofs = vec![Vec::new(); n];
    g.assets.texturecomposite = vec![Vec::new(); n];
    g.assets.texturecompositesize = vec![0; n];
    for i in 0..numtextures {
        generate_lookup(g, i);
    }
    g.assets.texturetranslation = (0..=numtextures).collect();
    // first texture with a given name wins (vanilla: hash chains in index order)
    let mut h = ::alloc::collections::BTreeMap::new();
    for (i, t) in g.assets.textures.iter().enumerate() {
        h.entry(name_key(&t.name)).or_insert(i);
    }
    g.assets.textures_hash = h;
}

pub fn init_flats(assets: &mut Assets, w_wad: &Wad) {
    assets.firstflat = w_wad.get_num_for_name("F_START") + 1;
    assets.sky_flat = w_wad.get_num_for_name("F_SKY1") - assets.firstflat;
    assets.lastflat = w_wad.get_num_for_name("F_END") - 1;
    assets.numflats = assets.lastflat - assets.firstflat + 1;
    assets.flattranslation = (0..=assets.numflats).collect();
}

pub fn init_sprite_lumps(g: &mut Sim) {
    g.assets.firstspritelump = g.w_wad.get_num_for_name("S_START") + 1;
    g.assets.lastspritelump = g.w_wad.get_num_for_name("S_END") - 1;
    g.assets.numspritelumps = g.assets.lastspritelump - g.assets.firstspritelump + 1;
    g.assets.spritewidth.clear();
    g.assets.spriteoffset.clear();
    g.assets.spritetopoffset.clear();
    for i in 0..g.assets.numspritelumps {
        if i & 63 == 0 {
            host_print!(g, ".");
        }
        let lump = g.assets.firstspritelump + i;
        let d = &g.w_wad.lumps[lump].data;
        g.assets.spritewidth.push(Fixed::from_map(rd_i16(d, 0)));
        g.assets.spriteoffset.push(Fixed::from_map(rd_i16(d, 4)));
        g.assets.spritetopoffset.push(Fixed::from_map(rd_i16(d, 6)));
    }
}

pub fn init_colormaps(w_wad: &Wad, assets: &mut Assets) {
    let lump = w_wad.get_num_for_name("COLORMAP");
    assets.colormaps = w_wad.lump_data(lump).to_vec();
}

pub fn r_init_data(g: &mut GameState) {
    init_textures(g);
    host_print!(g, ".");
    init_flats(&mut g.assets, &g.w_wad);
    host_print!(g, ".");
    init_sprite_lumps(&mut g.sim());
    host_print!(g, ".");
    init_colormaps(&g.w_wad, &mut g.assets);
}

impl Assets {
    /// The number of a flat, counted from the first one.
    pub fn flat(&self, wad: &Wad, name: &str) -> Result<usize, DoomError> {
        let shown = || String::from_utf8_lossy(&name.as_bytes()[..name.len().min(8)]).into_owned();
        let lump = wad
            .check_num_for_name(name)
            .ok_or_else(|| DoomError::MissingFlat(shown()))?;
        Ok(lump - self.firstflat)
    }
    /// The number of a texture; names that start with "-" stand for no texture.
    pub fn check_texture(&self, name: &str) -> Option<usize> {
        if name.starts_with('-') {
            return Some(0);
        }
        self.textures_hash.get(&name_key(name.as_bytes())).copied()
    }
    pub fn texture(&self, name: &str) -> Result<usize, DoomError> {
        self.check_texture(name)
            .ok_or_else(|| DoomError::MissingTexture(name.to_string()))
    }
}

pub struct Assets {
    /// The flat that stands for the open sky.
    pub sky_flat: usize,
    pub firstflat: usize,
    pub lastflat: usize,
    pub numflats: usize,
    pub firstspritelump: usize,
    pub lastspritelump: usize,
    pub numspritelumps: usize,
    pub numtextures: usize,
    pub textures: Vec<Texture>,
    pub textures_hash: ::alloc::collections::BTreeMap<[u8; 8], usize>,
    pub texturewidthmask: Vec<i32>,
    pub textureheight: Vec<Fixed>,
    pub texturecompositesize: Vec<i32>,
    /// The patch a column comes from; `None` for a column put together from several.
    pub texturecolumnlump: Vec<Vec<Option<usize>>>,
    pub texturecolumnofs: Vec<Vec<u16>>,
    pub texturecomposite: Vec<Vec<u8>>,
    pub flattranslation: Vec<usize>,
    pub texturetranslation: Vec<usize>,
    pub spritewidth: Vec<Fixed>,
    pub spriteoffset: Vec<Fixed>,
    pub spritetopoffset: Vec<Fixed>,
    pub colormaps: Vec<u8>,
}
impl Assets {
    pub const fn new() -> Self {
        Self {
            sky_flat: 0,
            firstflat: 0,
            lastflat: 0,
            numflats: 0,
            firstspritelump: 0,
            lastspritelump: 0,
            numspritelumps: 0,
            numtextures: 0,
            textures: Vec::new(),
            textures_hash: ::alloc::collections::BTreeMap::new(),
            texturewidthmask: Vec::new(),
            textureheight: Vec::new(),
            texturecompositesize: Vec::new(),
            texturecolumnlump: Vec::new(),
            texturecolumnofs: Vec::new(),
            texturecomposite: Vec::new(),
            flattranslation: Vec::new(),
            texturetranslation: Vec::new(),
            spritewidth: Vec::new(),
            spriteoffset: Vec::new(),
            spritetopoffset: Vec::new(),
            colormaps: Vec::new(),
        }
    }
}
