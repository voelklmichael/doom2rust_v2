//! Texture, flat and sprite data loading and lookup (C: r_data.c).
use crate::game::GameState;
use crate::i_system::{I_ConsoleStdout, I_Error};
use crate::prelude::*;
use crate::r_draw::Src;
use crate::types::*;
use crate::w_wad::{lumpname_matches, name_key, W_CheckNumForName, W_GetNumForName, W_LumpData};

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
    pub patch: i32,
}
pub struct Texture {
    pub name: [i8; 8],
    pub width: i16,
    pub height: i16,
    pub patches: Vec<TexPatch>,
}

/// Copies the posts of one patch column into a composite column of `cacheheight` bytes.
/// `col` starts at the first post (topdelta, length, pad, data..., pad, ..., 0xff).
fn R_DrawColumnInCache(col: &[u8], cache: &mut [u8], originy: i32, cacheheight: i32) {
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

pub fn R_GenerateComposite(g: &mut GameState, texnum: i32) {
    let tn = texnum as usize;
    let size = g.r_data.texturecompositesize[tn] as usize;
    // zero-initialised (vanilla: uninitialised zone block; the gaps are never drawn)
    let mut block = vec![0u8; size];
    let texture = &g.r_data.textures[tn];
    let collump = &g.r_data.texturecolumnlump[tn];
    let colofs = &g.r_data.texturecolumnofs[tn];
    for patch in texture.patches.iter() {
        let realpatch = &g.w_wad.lumps[patch.patch as usize].data;
        let x1 = patch.originx as i32;
        let mut x2 = x1 + rd_i16(realpatch, 0) as i32;
        let mut x = if x1 < 0 { 0 } else { x1 };
        if x2 > texture.width as i32 {
            x2 = texture.width as i32;
        }
        while x < x2 {
            if (collump[x as usize] as i32) < 0 {
                let ofs = rd_i32(realpatch, 8 + 4 * (x - x1) as usize) as usize;
                let start = (colofs[x as usize] as usize).min(block.len());
                R_DrawColumnInCache(
                    realpatch.get(ofs..).unwrap_or(&[]),
                    &mut block[start..],
                    patch.originy as i32,
                    texture.height as i32,
                );
            }
            x += 1;
        }
    }
    g.r_data.texturecomposite[tn] = block;
}

pub fn R_GenerateLookup(g: &mut GameState, texnum: i32) {
    let tn = texnum as usize;
    g.r_data.texturecomposite[tn] = Vec::new();
    g.r_data.texturecompositesize[tn] = 0;
    let width = g.r_data.textures[tn].width as usize;
    let height = g.r_data.textures[tn].height as i32;
    let mut patchcount = vec![0u8; width];
    let mut collump = vec![0i16; width];
    let mut colofs = vec![0u16; width];
    let mut compositesize = 0i32;
    let patches = g.r_data.textures[tn].patches.clone();
    for patch in patches.iter() {
        let realpatch = &g.w_wad.lumps[patch.patch as usize].data;
        let x1 = patch.originx as i32;
        let mut x2 = x1 + rd_i16(realpatch, 0) as i32;
        let mut x = if x1 < 0 { 0 } else { x1 };
        if x2 > width as i32 {
            x2 = width as i32;
        }
        while x < x2 {
            patchcount[x as usize] = patchcount[x as usize].wrapping_add(1);
            collump[x as usize] = patch.patch as i16;
            colofs[x as usize] = (rd_i32(realpatch, 8 + 4 * (x - x1) as usize) + 3) as u16;
            x += 1;
        }
    }
    for x in 0..width {
        if patchcount[x] == 0 {
            host_println!(
                g,
                "R_GenerateLookup: column without a patch ({})",
                crate::cstr::name8(&g.r_data.textures[tn].name)
            );
            // vanilla returns here, leaving the remaining columns unset
            g.r_data.texturecolumnlump[tn] = collump;
            g.r_data.texturecolumnofs[tn] = colofs;
            g.r_data.texturecompositesize[tn] = compositesize;
            return;
        }
        if patchcount[x] > 1 {
            collump[x] = -1;
            colofs[x] = compositesize as u16;
            if compositesize > 0x10000 - height {
                I_Error(
                    g,
                    &::alloc::format!("R_GenerateLookup: texture {} is >64k", texnum),
                );
            }
            compositesize += height;
        }
    }
    g.r_data.texturecolumnlump[tn] = collump;
    g.r_data.texturecolumnofs[tn] = colofs;
    g.r_data.texturecompositesize[tn] = compositesize;
}

/// Source and offset of column `col` of texture `tex` (the column's first byte, past the
/// post header for patch based columns). Out-of-range reads of the source read as 0.
pub fn R_GetColumn(g: &mut GameState, tex: i32, col: i32) -> (Src, usize) {
    let t = tex as usize;
    let col = (col & g.r_data.texturewidthmask[t]) as usize;
    let lump = g.r_data.texturecolumnlump[t][col] as i32;
    let ofs = g.r_data.texturecolumnofs[t][col] as usize;
    if lump > 0 {
        W_LumpData(g, lump as u32);
        return (Src::Lump(lump as usize), ofs);
    }
    if g.r_data.texturecomposite[t].is_empty() && g.r_data.texturecompositesize[t] > 0 {
        R_GenerateComposite(g, tex);
    }
    (Src::Composite(t), ofs)
}

pub fn R_InitTextures(g: &mut GameState) {
    // PNAMES: patch number -> lump
    let pn_lump = W_GetNumForName(g, "PNAMES");
    let pnames = W_LumpData(g, pn_lump as u32).to_vec();
    let nummappatches = rd_i32(&pnames, 0);
    let mut patchlookup: Vec<i32> = Vec::with_capacity(nummappatches.max(0) as usize);
    for i in 0..nummappatches.max(0) as usize {
        // PNAMES entries are 8 byte, possibly unterminated names
        let raw: Vec<u8> = (0..8).map(|k| rd_u8(&pnames, 4 + i * 8 + k)).collect();
        let n = raw.iter().position(|&c| c == 0).unwrap_or(8);
        let name = String::from_utf8_lossy(&raw[..n]).into_owned();
        patchlookup.push(W_CheckNumForName(g, &name));
    }
    let l1 = W_GetNumForName(g, "TEXTURE1");
    let maptex1 = W_LumpData(g, l1 as u32).to_vec();
    let l2 = W_CheckNumForName(g, "TEXTURE2");
    let maptex2: Vec<u8> = if l2 != -1 {
        W_LumpData(g, l2 as u32).to_vec()
    } else {
        Vec::new()
    };
    let numtextures1 = rd_i32(&maptex1, 0);
    let numtextures2 = if l2 != -1 { rd_i32(&maptex2, 0) } else { 0 };
    let numtextures = numtextures1 + numtextures2;
    g.r_data.numtextures = numtextures;
    let temp1 = W_GetNumForName(g, "S_START");
    let temp2 = W_GetNumForName(g, "S_END") - 1;
    let temp3 = (temp2 - temp1 + 63) / 64 + (numtextures + 63) / 64;
    if I_ConsoleStdout() {
        host_print!(g, "[");
        for _ in 0..temp3 + 9 {
            host_print!(g, " ");
        }
        host_print!(g, "]");
        for _ in 0..temp3 + 10 {
            host_print!(g, "\x08");
        }
    }
    let mut textures: Vec<Texture> = Vec::with_capacity(numtextures.max(0) as usize);
    for i in 0..numtextures {
        if i & 63 == 0 {
            host_print!(g, ".");
        }
        let (maptex, maxoff, dir_index) = if i < numtextures1 {
            (&maptex1, maptex1.len() as i32, i)
        } else {
            (&maptex2, maptex2.len() as i32, i - numtextures1)
        };
        let offset = rd_i32(maptex, 4 + 4 * dir_index as usize);
        if offset > maxoff {
            I_Error(g, "R_InitTextures: bad texture directory");
        }
        let m = offset.max(0) as usize;
        let mut name = [0_i8; 8];
        for (k, c) in name.iter_mut().enumerate() {
            *c = rd_u8(maptex, m + k) as i8;
        }
        let width = rd_i16(maptex, m + 12);
        let height = rd_i16(maptex, m + 14);
        let patchcount = rd_i16(maptex, m + 20);
        let mut patches = Vec::new();
        for j in 0..patchcount.max(0) as usize {
            let at = m + 22 + 10 * j;
            let pn = rd_i16(maptex, at + 4);
            let patch = if pn >= 0 && (pn as usize) < patchlookup.len() {
                patchlookup[pn as usize]
            } else {
                -1
            };
            if patch == -1 {
                I_Error(
                    g,
                    &::alloc::format!(
                        "R_InitTextures: Missing patch in texture {}",
                        crate::cstr::name8(&name)
                    ),
                );
            }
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
        g.r_data.texturewidthmask.push(j - 1);
        g.r_data
            .textureheight
            .push(Fixed((height as i32) << FRACBITS));
        textures.push(Texture {
            name,
            width,
            height,
            patches,
        });
    }
    let n = numtextures.max(0) as usize;
    g.r_data.textures = textures;
    g.r_data.texturecolumnlump = vec![Vec::new(); n];
    g.r_data.texturecolumnofs = vec![Vec::new(); n];
    g.r_data.texturecomposite = vec![Vec::new(); n];
    g.r_data.texturecompositesize = vec![0; n];
    for i in 0..numtextures {
        R_GenerateLookup(g, i);
    }
    g.r_data.texturetranslation = (0..=numtextures).collect();
    // first texture with a given name wins (vanilla: hash chains in index order)
    let mut h = ::alloc::collections::BTreeMap::new();
    for (i, t) in g.r_data.textures.iter().enumerate() {
        let b: [u8; 8] = [
            t.name[0] as u8,
            t.name[1] as u8,
            t.name[2] as u8,
            t.name[3] as u8,
            t.name[4] as u8,
            t.name[5] as u8,
            t.name[6] as u8,
            t.name[7] as u8,
        ];
        h.entry(name_key(&b)).or_insert(i as i32);
    }
    g.r_data.textures_hash = h;
}

pub fn R_InitFlats(g: &mut GameState) {
    g.r_data.firstflat = W_GetNumForName(g, "F_START") + 1;
    g.r_data.lastflat = W_GetNumForName(g, "F_END") - 1;
    g.r_data.numflats = g.r_data.lastflat - g.r_data.firstflat + 1;
    g.r_data.flattranslation = (0..=g.r_data.numflats).collect();
}

pub fn R_InitSpriteLumps(g: &mut GameState) {
    g.r_data.firstspritelump = W_GetNumForName(g, "S_START") + 1;
    g.r_data.lastspritelump = W_GetNumForName(g, "S_END") - 1;
    g.r_data.numspritelumps = g.r_data.lastspritelump - g.r_data.firstspritelump + 1;
    g.r_data.spritewidth.clear();
    g.r_data.spriteoffset.clear();
    g.r_data.spritetopoffset.clear();
    for i in 0..g.r_data.numspritelumps {
        if i & 63 == 0 {
            host_print!(g, ".");
        }
        let lump = (g.r_data.firstspritelump + i) as usize;
        let d = &g.w_wad.lumps[lump].data;
        g.r_data
            .spritewidth
            .push(Fixed((rd_i16(d, 0) as i32) << FRACBITS));
        g.r_data
            .spriteoffset
            .push(Fixed((rd_i16(d, 4) as i32) << FRACBITS));
        g.r_data
            .spritetopoffset
            .push(Fixed((rd_i16(d, 6) as i32) << FRACBITS));
    }
}

pub fn R_InitColormaps(g: &mut GameState) {
    let lump = W_GetNumForName(g, "COLORMAP");
    g.r_data.colormaps = W_LumpData(g, lump as u32).to_vec();
}

pub fn R_InitData(g: &mut GameState) {
    R_InitTextures(g);
    host_print!(g, ".");
    R_InitFlats(g);
    host_print!(g, ".");
    R_InitSpriteLumps(g);
    host_print!(g, ".");
    R_InitColormaps(g);
}

pub fn R_FlatNumForName(g: &mut GameState, name: &str) -> i32 {
    let i = W_CheckNumForName(g, name);
    if i == -1 {
        let shown = &name.as_bytes()[..name.len().min(8)];
        I_Error(
            g,
            &::alloc::format!(
                "R_FlatNumForName: {} not found",
                String::from_utf8_lossy(shown)
            ),
        );
    }
    i - g.r_data.firstflat
}

pub fn R_CheckTextureNumForName(g: &mut GameState, name: &str) -> i32 {
    if name.as_bytes().first() == Some(&b'-') {
        return 0;
    }
    match g.r_data.textures_hash.get(&name_key(name.as_bytes())) {
        Some(&i) => {
            debug_assert!(lumpname_matches(
                &g.r_data.textures[i as usize].name,
                name.as_bytes()
            ));
            i
        }
        None => -1,
    }
}

pub fn R_TextureNumForName(g: &mut GameState, name: &str) -> i32 {
    let i = R_CheckTextureNumForName(g, name);
    if i == -1 {
        I_Error(
            g,
            &::alloc::format!("R_TextureNumForName: {} not found", name),
        );
    }
    i
}

pub struct RDataState {
    pub firstflat: i32,
    pub lastflat: i32,
    pub numflats: i32,
    pub firstspritelump: i32,
    pub lastspritelump: i32,
    pub numspritelumps: i32,
    pub numtextures: i32,
    pub textures: Vec<Texture>,
    pub textures_hash: ::alloc::collections::BTreeMap<[u8; 8], i32>,
    pub texturewidthmask: Vec<i32>,
    pub textureheight: Vec<Fixed>,
    pub texturecompositesize: Vec<i32>,
    pub texturecolumnlump: Vec<Vec<i16>>,
    pub texturecolumnofs: Vec<Vec<u16>>,
    pub texturecomposite: Vec<Vec<u8>>,
    pub flattranslation: Vec<i32>,
    pub texturetranslation: Vec<i32>,
    pub spritewidth: Vec<Fixed>,
    pub spriteoffset: Vec<Fixed>,
    pub spritetopoffset: Vec<Fixed>,
    pub colormaps: Vec<u8>,
}
impl RDataState {
    pub const fn new() -> Self {
        Self {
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

impl Default for RDataState {
    fn default() -> Self {
        Self::new()
    }
}
