use crate::src::i_system::{I_Error};
use crate::src::v_video::{V_DrawPatch, V_MarkRect, V_RestoreBuffer, V_UseBuffer};
use crate::src::w_wad::{W_CacheLumpName, W_LumpData, W_GetNumForName};
use crate::types::{
    FRACBITS,
    FUZZOFF,
    FUZZTABLE,
    GameMode_t,
    SBARHEIGHT,
    SCREENHEIGHT,
    SCREENWIDTH,
    byte,
    commercial,
    fixed_t,
    patch_t,
};
use crate::src::game::{GameState};
use crate::src::w_wad::Lump;

/// Where the column drawers read their source bytes from.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Src {
    None,
    /// a lump of the lump store
    Lump(usize),
    /// the composite buffer of a texture
    Composite(usize),
}
/// The bytes behind a `Src` (empty for `Src::None`).
pub fn src_bytes<'a>(lumps: &'a [Lump], composites: &'a [Vec<u8>], s: Src) -> &'a [u8] {
    match s {
        Src::None => &[],
        Src::Lump(i) => &lumps[i].data,
        Src::Composite(t) => &composites[t],
    }
}
/// Colormap offset meaning "no colormap" (vanilla NULL pointer).
pub const CM_NULL: usize = usize::MAX;

fn column_error(g: &mut GameState, name: &str, x: i32) -> ! {
    I_Error(g, &::std::format!("{}: {} to {} at {}", name, g.r_draw.dc_yl, g.r_draw.dc_yh, x))
}

/// Common body of the wall/sprite column drawers: `xs` are the screen columns (2 for the low
/// detail variants), `translated` selects the translation table lookup.
fn draw_column(g: &mut GameState, xs: [i32; 2], n: usize, translated: bool) {
    let count = g.r_draw.dc_yh - g.r_draw.dc_yl;
    if count < 0 {
        return;
    }
    for &x in &xs[..n] {
        if x as u32 >= SCREENWIDTH as u32 || g.r_draw.dc_yl < 0 || g.r_draw.dc_yh >= SCREENHEIGHT {
            column_error(g, "R_DrawColumn", x);
        }
    }
    let yl = g.r_draw.dc_yl as usize;
    let mut dest = [0usize; 2];
    for k in 0..n {
        dest[k] = g.r_draw.ylookup[yl] + g.r_draw.columnofs[xs[k] as usize] as usize;
    }
    let fracstep = g.r_draw.dc_iscale;
    let mut frac = g.r_draw.dc_texturemid.wrapping_add((g.r_draw.dc_yl as fixed_t - g.r_main.centery as fixed_t).wrapping_mul(fracstep));
    let src = src_bytes(&g.w_wad.lumps, &g.r_data.texturecomposite, g.r_draw.dc_source);
    let sofs = g.r_draw.dc_source_ofs;
    let cm = &g.r_data.colormaps;
    let dcm = g.r_draw.dc_colormap;
    let tr = &g.r_draw.translationtables;
    let trofs = g.r_draw.dc_translation;
    let video = &mut g.i_video.video;
    let mut c = count;
    loop {
        // reads past the end of the source buffer read as 0
        let idx = if translated { (frac >> FRACBITS) as usize } else { ((frac >> FRACBITS) & 127) as usize };
        let mut s = src.get(sofs.wrapping_add(idx)).copied().unwrap_or(0);
        if translated {
            s = tr[trofs + s as usize];
        }
        let v = cm[dcm + s as usize];
        for k in 0..n {
            video[dest[k]] = v;
            dest[k] += SCREENWIDTH as usize;
        }
        frac = frac.wrapping_add(fracstep);
        let f = c;
        c -= 1;
        if f == 0 {
            break;
        }
    }
}
pub fn R_DrawColumn(g: &mut GameState) {
    let x = g.r_draw.dc_x;
    draw_column(g, [x, 0], 1, false);
}
pub fn R_DrawColumnLow(g: &mut GameState) {
    let x = g.r_draw.dc_x << 1;
    draw_column(g, [x, x + 1], 2, false);
}
pub fn R_DrawTranslatedColumn(g: &mut GameState) {
    let x = g.r_draw.dc_x;
    draw_column(g, [x, 0], 1, true);
}
pub fn R_DrawTranslatedColumnLow(g: &mut GameState) {
    let x = g.r_draw.dc_x << 1;
    draw_column(g, [x, x + 1], 2, true);
}
fn draw_fuzz_column(g: &mut GameState, xs: [i32; 2], n: usize) {
    if g.r_draw.dc_yl == 0 {
        g.r_draw.dc_yl = 1;
    }
    if g.r_draw.dc_yh == g.r_draw.viewheight - 1 {
        g.r_draw.dc_yh = g.r_draw.viewheight - 2;
    }
    let count = g.r_draw.dc_yh - g.r_draw.dc_yl;
    if count < 0 {
        return;
    }
    for &x in &xs[..n] {
        if x as u32 >= SCREENWIDTH as u32 || g.r_draw.dc_yl < 0 || g.r_draw.dc_yh >= SCREENHEIGHT {
            column_error(g, "R_DrawFuzzColumn", x);
        }
    }
    let yl = g.r_draw.dc_yl as usize;
    let mut dest = [0usize; 2];
    for k in 0..n {
        dest[k] = g.r_draw.ylookup[yl] + g.r_draw.columnofs[xs[k] as usize] as usize;
    }
    let cm = &g.r_data.colormaps;
    let video = &mut g.i_video.video;
    let mut c = count;
    loop {
        let off = g.r_draw.fuzzoffset[g.r_draw.fuzzpos as usize] as isize;
        for k in 0..n {
            let nb = video[(dest[k] as isize + off) as usize];
            video[dest[k]] = cm[6 * 256 + nb as usize];
        }
        g.r_draw.fuzzpos += 1;
        if g.r_draw.fuzzpos == FUZZTABLE {
            g.r_draw.fuzzpos = 0;
        }
        for k in 0..n {
            dest[k] += SCREENWIDTH as usize;
        }
        let f = c;
        c -= 1;
        if f == 0 {
            break;
        }
    }
}
pub fn R_DrawFuzzColumn(g: &mut GameState) {
    let x = g.r_draw.dc_x;
    draw_fuzz_column(g, [x, 0], 1);
}
pub fn R_DrawFuzzColumnLow(g: &mut GameState) {
    let x = g.r_draw.dc_x << 1;
    draw_fuzz_column(g, [x, x + 1], 2);
}
pub fn R_InitTranslationTables(g: &mut GameState) {
    let mut t = vec![0u8; 256 * 3];
    for i in 0..256usize {
        if i >= 0x70 && i <= 0x7f {
            t[i] = (0x60 + (i & 0xf)) as byte;
            t[i + 256] = (0x40 + (i & 0xf)) as byte;
            t[i + 512] = (0x20 + (i & 0xf)) as byte;
        } else {
            t[i] = i as byte;
            t[i + 256] = i as byte;
            t[i + 512] = i as byte;
        }
    }
    g.r_draw.translationtables = t;
}
fn draw_span(g: &mut GameState, low: bool) {
    if g.r_draw.ds_x2 < g.r_draw.ds_x1
        || g.r_draw.ds_x1 < 0
        || g.r_draw.ds_x2 >= SCREENWIDTH
        || g.r_draw.ds_y as u32 > SCREENHEIGHT as u32
    {
        I_Error(g, &::std::format!("R_DrawSpan: {} to {} at {}", g.r_draw.ds_x1, g.r_draw.ds_x2, g.r_draw.ds_y));
    }
    let mut position: u32 = (g.r_draw.ds_xfrac << 10) as u32 & 0xffff0000 | (g.r_draw.ds_yfrac >> 6 & 0xffff) as u32;
    let step: u32 = (g.r_draw.ds_xstep << 10) as u32 & 0xffff0000 | (g.r_draw.ds_ystep >> 6 & 0xffff) as u32;
    let mut count = g.r_draw.ds_x2 - g.r_draw.ds_x1;
    let x1 = if low {
        g.r_draw.ds_x1 <<= 1;
        g.r_draw.ds_x2 <<= 1;
        g.r_draw.ds_x1
    } else {
        g.r_draw.ds_x1
    };
    let mut dest = g.r_draw.ylookup[g.r_draw.ds_y as usize] + g.r_draw.columnofs[x1 as usize] as usize;
    let src = &g.w_wad.lumps[g.r_draw.ds_source].data;
    let cm = &g.r_data.colormaps;
    let dcm = g.r_draw.ds_colormap;
    let video = &mut g.i_video.video;
    loop {
        let ytemp = position >> 4 & 0xfc0;
        let xtemp = position >> 26;
        let spot = (xtemp | ytemp) as usize;
        let v = cm[dcm + src.get(spot).copied().unwrap_or(0) as usize];
        video[dest] = v;
        dest += 1;
        if low {
            video[dest] = v;
            dest += 1;
        }
        position = position.wrapping_add(step);
        let f = count;
        count -= 1;
        if f == 0 {
            break;
        }
    }
}
pub fn R_DrawSpan(g: &mut GameState) {
    draw_span(g, false);
}
pub fn R_DrawSpanLow(g: &mut GameState) {
    draw_span(g, true);
}
pub fn R_InitBuffer(g: &mut GameState, width: ::core::ffi::c_int, height: ::core::ffi::c_int) {
    g.r_draw.viewwindowx = SCREENWIDTH - width >> 1;
    for i in 0..width {
        g.r_draw.columnofs[i as usize] = g.r_draw.viewwindowx + i;
    }
    if width == SCREENWIDTH {
        g.r_draw.viewwindowy = 0;
    } else {
        g.r_draw.viewwindowy = SCREENHEIGHT - SBARHEIGHT - height >> 1;
    }
    for i in 0..height {
        g.r_draw.ylookup[i as usize] = ((i + g.r_draw.viewwindowy) * SCREENWIDTH) as usize;
    }
}
pub unsafe fn R_FillBackScreen(g: &mut GameState) {
    let name1: &str = "FLOOR7_2";
    let name2: &str = "GRNROCK";
    if g.r_draw.scaledviewwidth == SCREENWIDTH {
        g.r_draw.background_buffer = Vec::new();
        return;
    }
    if g.r_draw.background_buffer.is_empty() {
        g.r_draw.background_buffer = vec![0u8; (SCREENWIDTH * (SCREENHEIGHT - SBARHEIGHT)) as usize];
    }
    let name = if g.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint { name2 } else { name1 };
    let lump = W_GetNumForName(g, name);
    let flat = &g.w_wad.lumps[lump as usize].data;
    let bg = &mut g.r_draw.background_buffer;
    let mut dest = 0usize;
    for y in 0..(SCREENHEIGHT - SBARHEIGHT) {
        let row = ((y & 63) << 6) as usize;
        for _ in 0..SCREENWIDTH / 64 {
            for k in 0..64 {
                bg[dest + k] = flat.get(row + k).copied().unwrap_or(0);
            }
            dest += 64;
        }
        let rem = (SCREENWIDTH & 63) as usize;
        for k in 0..rem {
            bg[dest + k] = flat.get(row + k).copied().unwrap_or(0);
        }
        dest += rem;
    }
    let bgp = g.r_draw.background_buffer.as_mut_ptr();
    V_UseBuffer(g, bgp);
    let mut patch = W_CacheLumpName(g, "brdr_t", 0) as *mut patch_t;
    let mut x = 0;
    while x < g.r_draw.scaledviewwidth {
        V_DrawPatch(g, g.r_draw.viewwindowx + x, g.r_draw.viewwindowy - 8, patch);
        x += 8;
    }
    patch = W_CacheLumpName(g, "brdr_b", 0) as *mut patch_t;
    x = 0;
    while x < g.r_draw.scaledviewwidth {
        V_DrawPatch(g, g.r_draw.viewwindowx + x, g.r_draw.viewwindowy + g.r_draw.viewheight, patch);
        x += 8;
    }
    patch = W_CacheLumpName(g, "brdr_l", 0) as *mut patch_t;
    let mut y = 0;
    while y < g.r_draw.viewheight {
        V_DrawPatch(g, g.r_draw.viewwindowx - 8, g.r_draw.viewwindowy + y, patch);
        y += 8;
    }
    patch = W_CacheLumpName(g, "brdr_r", 0) as *mut patch_t;
    y = 0;
    while y < g.r_draw.viewheight {
        V_DrawPatch(g, g.r_draw.viewwindowx + g.r_draw.scaledviewwidth, g.r_draw.viewwindowy + y, patch);
        y += 8;
    }
    let p = W_CacheLumpName(g, "brdr_tl", 0) as *mut patch_t;
    V_DrawPatch(g, g.r_draw.viewwindowx - 8, g.r_draw.viewwindowy - 8, p);
    let p = W_CacheLumpName(g, "brdr_tr", 0) as *mut patch_t;
    V_DrawPatch(g, g.r_draw.viewwindowx + g.r_draw.scaledviewwidth, g.r_draw.viewwindowy - 8, p);
    let p = W_CacheLumpName(g, "brdr_bl", 0) as *mut patch_t;
    V_DrawPatch(g, g.r_draw.viewwindowx - 8, g.r_draw.viewwindowy + g.r_draw.viewheight, p);
    let p = W_CacheLumpName(g, "brdr_br", 0) as *mut patch_t;
    V_DrawPatch(g, g.r_draw.viewwindowx + g.r_draw.scaledviewwidth, g.r_draw.viewwindowy + g.r_draw.viewheight, p);
    V_RestoreBuffer(g);
}
pub fn R_VideoErase(g: &mut GameState, ofs: ::core::ffi::c_uint, count: ::core::ffi::c_int) {
    if !g.r_draw.background_buffer.is_empty() {
        let (o, c) = (ofs as usize, count as usize);
        g.i_video.video[o..o + c].copy_from_slice(&g.r_draw.background_buffer[o..o + c]);
    }
}
pub fn R_DrawViewBorder(g: &mut GameState) {
    let mut top: ::core::ffi::c_int = 0;
    let mut side: ::core::ffi::c_int = 0;
    let mut ofs: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    if g.r_draw.scaledviewwidth == SCREENWIDTH {
        return;
    }
    top = (SCREENHEIGHT - SBARHEIGHT - g.r_draw.viewheight) / 2 as ::core::ffi::c_int;
    side = (SCREENWIDTH - g.r_draw.scaledviewwidth) / 2 as ::core::ffi::c_int;
    R_VideoErase(g, 0 as ::core::ffi::c_uint, top * SCREENWIDTH + side);
    ofs = (g.r_draw.viewheight + top) * SCREENWIDTH - side;
    R_VideoErase(g, ofs as ::core::ffi::c_uint, top * SCREENWIDTH + side);
    ofs = top * SCREENWIDTH + SCREENWIDTH - side;
    side <<= 1 as ::core::ffi::c_int;
    i = 1 as ::core::ffi::c_int;
    while i < g.r_draw.viewheight {
        R_VideoErase(g, ofs as ::core::ffi::c_uint, side);
        ofs += SCREENWIDTH;
        i += 1;
    }
    unsafe { V_MarkRect(g, 0, 0, SCREENWIDTH, SCREENHEIGHT - SBARHEIGHT) };
}

pub struct RDrawState {
    pub viewimage: usize,
    pub viewwidth: ::core::ffi::c_int,
    pub scaledviewwidth: ::core::ffi::c_int,
    pub viewheight: ::core::ffi::c_int,
    pub viewwindowx: ::core::ffi::c_int,
    pub viewwindowy: ::core::ffi::c_int,
    pub ylookup: [usize; 832],
    pub columnofs: [::core::ffi::c_int; 1120],
    pub translations: [[byte; 256]; 3],
    pub background_buffer: Vec<u8>,
    pub dc_colormap: usize,
    pub dc_x: ::core::ffi::c_int,
    pub dc_yl: ::core::ffi::c_int,
    pub dc_yh: ::core::ffi::c_int,
    pub dc_iscale: fixed_t,
    pub dc_texturemid: fixed_t,
    pub dc_source: Src,
    pub dc_source_ofs: usize,
    pub dccount: ::core::ffi::c_int,
    pub fuzzoffset: [::core::ffi::c_int; 50],
    pub fuzzpos: ::core::ffi::c_int,
    pub dc_translation: usize,
    pub translationtables: Vec<u8>,
    pub ds_y: ::core::ffi::c_int,
    pub ds_x1: ::core::ffi::c_int,
    pub ds_x2: ::core::ffi::c_int,
    pub ds_colormap: usize,
    pub ds_xfrac: fixed_t,
    pub ds_yfrac: fixed_t,
    pub ds_xstep: fixed_t,
    pub ds_ystep: fixed_t,
    pub ds_source: usize,
    pub dscount: ::core::ffi::c_int,
}
impl RDrawState {
    pub const fn new() -> Self {
        Self {
            viewimage: 0,
            viewwidth: 0,
            scaledviewwidth: 0,
            viewheight: 0,
            viewwindowx: 0,
            viewwindowy: 0,
            ylookup: [0; 832],
            columnofs: [0; 1120],
            translations: [[0; 256]; 3],
            background_buffer: Vec::new(),
            dc_colormap: CM_NULL,
            dc_x: 0,
            dc_yl: 0,
            dc_yh: 0,
            dc_iscale: 0,
            dc_texturemid: 0,
            dc_source: Src::None,
            dc_source_ofs: 0,
            dccount: 0,
            fuzzoffset: [
    FUZZOFF, -FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF,
    FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, -FUZZOFF, -FUZZOFF,
    -FUZZOFF, FUZZOFF, -FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF,
    -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, -FUZZOFF, -FUZZOFF,
    -FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF,
],
            fuzzpos: 0 as ::core::ffi::c_int,
            dc_translation: 0,
            translationtables: Vec::new(),
            ds_y: 0,
            ds_x1: 0,
            ds_x2: 0,
            ds_colormap: CM_NULL,
            ds_xfrac: 0,
            ds_yfrac: 0,
            ds_xstep: 0,
            ds_ystep: 0,
            ds_source: 0,
            dscount: 0,
        }
    }
}
