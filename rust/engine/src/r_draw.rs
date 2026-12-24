//! Low-level column and span drawing routines (C: r_draw.c).
use crate::game::GameState;
use crate::prelude::*;
use crate::renderer::Scene;
use crate::types::{Byte, Fixed, GameMode, FRACBITS, SCREENHEIGHT, SCREENWIDTH};
use crate::v_video::{restore_buffer, use_screen, v_draw_patch, Screen};
use crate::w_wad::Lump;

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

fn column_error(s: &mut Scene, name: &str, x: i32) -> ! {
    panic!(
        "{}: {} to {} at {}",
        name, s.view.draw.dc_yl, s.view.draw.dc_yh, x
    )
}

/// Common body of the wall/sprite column drawers: `xs` are the screen columns (2 for the low
/// detail variants), `translated` selects the translation table lookup.
fn draw_column(s: &mut Scene, xs: [i32; 2], n: usize, translated: bool) {
    let count = s.view.draw.dc_yh - s.view.draw.dc_yl;
    if count < 0 {
        return;
    }
    for &x in &xs[..n] {
        if x as u32 >= SCREENWIDTH as u32
            || s.view.draw.dc_yl < 0
            || s.view.draw.dc_yh >= SCREENHEIGHT
        {
            column_error(s, "R_DrawColumn", x);
        }
    }
    let yl = s.view.draw.dc_yl as usize;
    let mut dest = [0usize; 2];
    for k in 0..n {
        dest[k] = s.view.draw.ylookup[yl] + s.view.draw.columnofs[xs[k] as usize] as usize;
    }
    let fracstep = s.view.draw.dc_iscale;
    let mut frac = s.view.draw.dc_texturemid.wrapping_add(Fixed(
        (s.view.draw.dc_yl - s.view.main.centery).wrapping_mul(fracstep.0),
    ));
    let src = src_bytes(s.lumps, &s.assets.texturecomposite, s.view.draw.dc_source);
    let sofs = s.view.draw.dc_source_ofs;
    let cm = &s.assets.colormaps;
    let dcm = s.view.draw.dc_colormap;
    let tr = &s.view.draw.translationtables;
    let trofs = s.view.draw.dc_translation;
    let video = &mut s.video;
    let mut c = count;
    loop {
        // reads past the end of the source buffer read as 0
        let idx = if translated {
            (frac >> FRACBITS) as usize
        } else {
            ((frac >> FRACBITS) & 127) as usize
        };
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
fn draw_fuzz_column(s: &mut Scene, xs: [i32; 2], n: usize) {
    if s.view.draw.dc_yl == 0 {
        s.view.draw.dc_yl = 1;
    }
    if s.view.draw.dc_yh == s.view.draw.viewheight - 1 {
        s.view.draw.dc_yh = s.view.draw.viewheight - 2;
    }
    let count = s.view.draw.dc_yh - s.view.draw.dc_yl;
    if count < 0 {
        return;
    }
    for &x in &xs[..n] {
        if x as u32 >= SCREENWIDTH as u32
            || s.view.draw.dc_yl < 0
            || s.view.draw.dc_yh >= SCREENHEIGHT
        {
            column_error(s, "R_DrawFuzzColumn", x);
        }
    }
    let yl = s.view.draw.dc_yl as usize;
    let mut dest = [0usize; 2];
    for k in 0..n {
        dest[k] = s.view.draw.ylookup[yl] + s.view.draw.columnofs[xs[k] as usize] as usize;
    }
    let cm = &s.assets.colormaps;
    let video = &mut s.video;
    let mut c = count;
    loop {
        let off = FUZZOFFSET[s.view.draw.fuzzpos as usize] as isize;
        for k in 0..n {
            let nb = video[(dest[k] as isize + off) as usize];
            video[dest[k]] = cm[6 * 256 + nb as usize];
        }
        s.view.draw.fuzzpos += 1;
        if s.view.draw.fuzzpos == FUZZTABLE {
            s.view.draw.fuzzpos = 0;
        }
        for d in dest.iter_mut().take(n) {
            *d += SCREENWIDTH as usize;
        }
        let f = c;
        c -= 1;
        if f == 0 {
            break;
        }
    }
}
/// How wall and sprite columns are drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ColumnStyle {
    Normal,
    /// The shimmering partial invisibility.
    Fuzz,
    /// Player colours remapped through a translation table.
    Translated,
}
/// Draws the column set up in `dc_*`, two pixels wide in low detail.
pub fn r_column(s: &mut Scene) {
    let low = s.view.main.detailshift != 0;
    let x = s.view.draw.dc_x << low as i32;
    let (xs, n) = ([x, x + 1], if low { 2 } else { 1 });
    match s.view.main.column_style {
        ColumnStyle::Normal => draw_column(s, xs, n, false),
        ColumnStyle::Translated => draw_column(s, xs, n, true),
        ColumnStyle::Fuzz => draw_fuzz_column(s, xs, n),
    }
}
pub fn init_translation_tables(draw: &mut crate::r_draw::DrawState) {
    let mut t = vec![0u8; 256 * 3];
    for i in 0..256usize {
        if (0x70..=0x7f).contains(&i) {
            t[i] = (0x60 + (i & 0xf)) as Byte;
            t[i + 256] = (0x40 + (i & 0xf)) as Byte;
            t[i + 512] = (0x20 + (i & 0xf)) as Byte;
        } else {
            t[i] = i as Byte;
            t[i + 256] = i as Byte;
            t[i + 512] = i as Byte;
        }
    }
    draw.translationtables = t;
}
fn draw_span(s: &mut Scene, low: bool) {
    if s.view.draw.ds_x2 < s.view.draw.ds_x1
        || s.view.draw.ds_x1 < 0
        || s.view.draw.ds_x2 >= SCREENWIDTH
        || s.view.draw.ds_y as u32 > SCREENHEIGHT as u32
    {
        panic!(
            "R_DrawSpan: {} to {} at {}",
            s.view.draw.ds_x1, s.view.draw.ds_x2, s.view.draw.ds_y
        );
    }
    let mut position: u32 = (s.view.draw.ds_xfrac << 10).0 as u32 & 0xffff0000
        | (s.view.draw.ds_yfrac >> 6 & 0xffff) as u32;
    let step: u32 = (s.view.draw.ds_xstep << 10).0 as u32 & 0xffff0000
        | (s.view.draw.ds_ystep >> 6 & 0xffff) as u32;
    let mut count = s.view.draw.ds_x2 - s.view.draw.ds_x1;
    let x1 = if low {
        s.view.draw.ds_x1 <<= 1;
        s.view.draw.ds_x2 <<= 1;
        s.view.draw.ds_x1
    } else {
        s.view.draw.ds_x1
    };
    let mut dest = s.view.draw.ylookup[s.view.draw.ds_y as usize]
        + s.view.draw.columnofs[x1 as usize] as usize;
    let src = &s.lumps[s.view.draw.ds_source].data;
    let cm = &s.assets.colormaps;
    let dcm = s.view.draw.ds_colormap;
    let video = &mut s.video;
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
/// Draws the floor or ceiling span set up in `ds_*`, two pixels wide in low detail.
pub fn r_span(s: &mut Scene) {
    draw_span(s, s.view.main.detailshift != 0);
}
pub fn init_buffer(g: &mut GameState, width: i32, height: i32) {
    g.renderer.draw.viewwindowx = (SCREENWIDTH - width) >> 1;
    for i in 0..width {
        g.renderer.draw.columnofs[i as usize] = g.renderer.draw.viewwindowx + i;
    }
    if width == SCREENWIDTH {
        g.renderer.draw.viewwindowy = 0;
    } else {
        g.renderer.draw.viewwindowy = (SCREENHEIGHT - SBARHEIGHT - height) >> 1;
    }
    for i in 0..height {
        g.renderer.draw.ylookup[i as usize] =
            ((i + g.renderer.draw.viewwindowy) * SCREENWIDTH) as usize;
    }
}
pub fn fill_back_screen(g: &mut GameState) {
    let name1: &str = "FLOOR7_2";
    let name2: &str = "GRNROCK";
    if g.renderer.draw.scaledviewwidth == SCREENWIDTH {
        g.v_video.background = Vec::new();
        return;
    }
    if g.v_video.background.is_empty() {
        g.v_video.background = vec![0u8; (SCREENWIDTH * (SCREENHEIGHT - SBARHEIGHT)) as usize];
    }
    let name = if g.doomstat.gamemode == GameMode::Commercial {
        name2
    } else {
        name1
    };
    let lump = g.w_wad.get_num_for_name(name);
    let flat = &g.w_wad.lumps[lump].data;
    let bg = &mut g.v_video.background;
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
    use_screen(g, Screen::Background);
    let mut patch = g.w_wad.patch("brdr_t");
    let mut x = 0;
    while x < g.renderer.draw.scaledviewwidth {
        v_draw_patch(
            g,
            g.renderer.draw.viewwindowx + x,
            g.renderer.draw.viewwindowy - 8,
            patch,
        );
        x += 8;
    }
    patch = g.w_wad.patch("brdr_b");
    x = 0;
    while x < g.renderer.draw.scaledviewwidth {
        v_draw_patch(
            g,
            g.renderer.draw.viewwindowx + x,
            g.renderer.draw.viewwindowy + g.renderer.draw.viewheight,
            patch,
        );
        x += 8;
    }
    patch = g.w_wad.patch("brdr_l");
    let mut y = 0;
    while y < g.renderer.draw.viewheight {
        v_draw_patch(
            g,
            g.renderer.draw.viewwindowx - 8,
            g.renderer.draw.viewwindowy + y,
            patch,
        );
        y += 8;
    }
    patch = g.w_wad.patch("brdr_r");
    y = 0;
    while y < g.renderer.draw.viewheight {
        v_draw_patch(
            g,
            g.renderer.draw.viewwindowx + g.renderer.draw.scaledviewwidth,
            g.renderer.draw.viewwindowy + y,
            patch,
        );
        y += 8;
    }
    let p = g.w_wad.patch("brdr_tl");
    v_draw_patch(
        g,
        g.renderer.draw.viewwindowx - 8,
        g.renderer.draw.viewwindowy - 8,
        p,
    );
    let p = g.w_wad.patch("brdr_tr");
    v_draw_patch(
        g,
        g.renderer.draw.viewwindowx + g.renderer.draw.scaledviewwidth,
        g.renderer.draw.viewwindowy - 8,
        p,
    );
    let p = g.w_wad.patch("brdr_bl");
    v_draw_patch(
        g,
        g.renderer.draw.viewwindowx - 8,
        g.renderer.draw.viewwindowy + g.renderer.draw.viewheight,
        p,
    );
    let p = g.w_wad.patch("brdr_br");
    v_draw_patch(
        g,
        g.renderer.draw.viewwindowx + g.renderer.draw.scaledviewwidth,
        g.renderer.draw.viewwindowy + g.renderer.draw.viewheight,
        p,
    );
    restore_buffer(g);
}
pub fn video_erase(
    v_video: &mut crate::v_video::ScreenState,
    i_video: &mut crate::i_video::VideoState,
    ofs: u32,
    count: i32,
) {
    if !v_video.background.is_empty() {
        let (o, c) = (ofs as usize, count as usize);
        i_video.video[o..o + c].copy_from_slice(&v_video.background[o..o + c]);
    }
}
pub fn draw_view_border(g: &mut GameState) {
    if g.renderer.draw.scaledviewwidth == SCREENWIDTH {
        return;
    }
    let top: i32 = (SCREENHEIGHT - SBARHEIGHT - g.renderer.draw.viewheight) / 2;
    let mut side: i32 = (SCREENWIDTH - g.renderer.draw.scaledviewwidth) / 2;
    video_erase(
        &mut g.v_video,
        &mut g.i_video,
        0_u32,
        top * SCREENWIDTH + side,
    );
    let mut ofs: i32 = (g.renderer.draw.viewheight + top) * SCREENWIDTH - side;
    video_erase(
        &mut g.v_video,
        &mut g.i_video,
        ofs as u32,
        top * SCREENWIDTH + side,
    );
    ofs = top * SCREENWIDTH + SCREENWIDTH - side;
    side <<= 1;
    for _ in 1..g.renderer.draw.viewheight {
        video_erase(&mut g.v_video, &mut g.i_video, ofs as u32, side);
        ofs += SCREENWIDTH;
    }
}

pub struct DrawState {
    pub viewwidth: i32,
    pub scaledviewwidth: i32,
    pub viewheight: i32,
    pub viewwindowx: i32,
    pub viewwindowy: i32,
    pub ylookup: [usize; 832],
    pub columnofs: [i32; 1120],
    pub dc_colormap: usize,
    pub dc_x: i32,
    pub dc_yl: i32,
    pub dc_yh: i32,
    pub dc_iscale: Fixed,
    pub dc_texturemid: Fixed,
    pub dc_source: Src,
    pub dc_source_ofs: usize,

    pub fuzzpos: i32,
    pub dc_translation: usize,
    pub translationtables: Vec<u8>,
    pub ds_y: i32,
    pub ds_x1: i32,
    pub ds_x2: i32,
    pub ds_colormap: usize,
    pub ds_xfrac: Fixed,
    pub ds_yfrac: Fixed,
    pub ds_xstep: Fixed,
    pub ds_ystep: Fixed,
    pub ds_source: usize,
}
impl DrawState {
    pub const fn new() -> Self {
        Self {
            viewwidth: 0,
            scaledviewwidth: 0,
            viewheight: 0,
            viewwindowx: 0,
            viewwindowy: 0,
            ylookup: [0; 832],
            columnofs: [0; 1120],
            dc_colormap: CM_NULL,
            dc_x: 0,
            dc_yl: 0,
            dc_yh: 0,
            dc_iscale: Fixed(0),
            dc_texturemid: Fixed(0),
            dc_source: Src::None,
            dc_source_ofs: 0,

            fuzzpos: 0,
            dc_translation: 0,
            translationtables: Vec::new(),
            ds_y: 0,
            ds_x1: 0,
            ds_x2: 0,
            ds_colormap: CM_NULL,
            ds_xfrac: Fixed(0),
            ds_yfrac: Fixed(0),
            ds_xstep: Fixed(0),
            ds_ystep: Fixed(0),
            ds_source: 0,
        }
    }
}

pub static FUZZOFFSET: [i32; 50] = [
    FUZZOFF, -FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF,
    FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, -FUZZOFF, -FUZZOFF,
    -FUZZOFF, FUZZOFF, -FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF,
    -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, -FUZZOFF, -FUZZOFF,
    -FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF,
];

pub const SBARHEIGHT: i32 = 32;
pub const FUZZTABLE: i32 = 50;
pub const FUZZOFF: i32 = 320;
