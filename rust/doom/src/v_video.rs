#![forbid(unsafe_code)]
//! Video helpers: patch drawing, blocks, screen buffers (C: v_video.c).
use crate::src::game::GameState;
use crate::src::i_system::I_Error;
use crate::src::i_video::I_GetPaletteIndex;
use crate::src::m_misc::M_FileExists;
use crate::src::r_data::{rd_i16, rd_i32};
use crate::src::w_wad::{PatchH, W_GetNumForName, W_LumpData, W_LumpOfAddr};
use crate::types::*;

/// The buffer the V_Draw* functions write to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Video,
    Background,
    /// The status bar background (`GameState.st_stuff.st_backing_screen`).
    StBacking,
}
fn dest_at<'a>(
    video: &'a mut Vec<u8>,
    bg: &'a mut Vec<u8>,
    st: &'a mut Vec<u8>,
    s: Screen,
) -> Option<&'a mut [u8]> {
    match s {
        Screen::Video => Some(&mut video[..]),
        Screen::Background => Some(&mut bg[..]),
        Screen::StBacking => Some(&mut st[..]),
    }
}
fn byte_at(d: &[u8], i: usize) -> u8 {
    d.get(i).copied().unwrap_or(0)
}
/// Vanilla tracked a dirty rectangle that nothing ever read; kept as a no-op for the callers.
pub fn V_MarkRect(_g: &mut GameState, _x: i32, _y: i32, _width: i32, _height: i32) {}
/// Copies a `width` x `height` rectangle from the screen-sized buffer at address `source` to the current destination buffer.
pub fn V_CopyRect(
    g: &mut GameState,
    srcx: i32,
    srcy: i32,
    source: Screen,
    width: i32,
    height: i32,
    destx: i32,
    desty: i32,
) {
    if srcx < 0
        || srcx + width > SCREENWIDTH
        || srcy < 0
        || srcy + height > SCREENHEIGHT
        || destx < 0
        || destx + width > SCREENWIDTH
        || desty < 0
        || desty + height > SCREENHEIGHT
    {
        I_Error(g, "Bad V_CopyRect");
    }
    let mut rows: Vec<Vec<u8>> = Vec::with_capacity(height as usize);
    {
        let src = dest_at(
            &mut g.i_video.video,
            &mut g.r_draw.background_buffer,
            &mut g.st_stuff.st_backing_screen,
            source,
        );
        for r in 0..height {
            let o = ((srcy + r) * SCREENWIDTH + srcx) as usize;
            rows.push(
                (0..width as usize)
                    .map(|k| src.as_deref().map_or(0, |s| byte_at(s, o + k)))
                    .collect(),
            );
        }
    }
    let dp = g.v_video.dest_screen;
    if let Some(dest) = dest_at(
        &mut g.i_video.video,
        &mut g.r_draw.background_buffer,
        &mut g.st_stuff.st_backing_screen,
        dp,
    ) {
        for (r, row) in rows.iter().enumerate() {
            let o = ((desty + r as i32) * SCREENWIDTH + destx) as usize;
            for (k, &b) in row.iter().enumerate() {
                if let Some(px) = dest.get_mut(o + k) {
                    *px = b;
                }
            }
        }
    }
}
/// Patch header: (width, height, leftoffset, topoffset).
fn patch_header(d: &[u8]) -> (i32, i32, i32, i32) {
    (
        rd_i16(d, 0) as i32,
        rd_i16(d, 2) as i32,
        rd_i16(d, 4) as i32,
        rd_i16(d, 6) as i32,
    )
}
/// Draws a patch (a lump's data, addressed by pointer) at the current destination buffer.
/// A pointer that is not the start of a lump draws nothing.
/// Temporary: a patch given either as a handle or (legacy callers) as a pointer into lump memory.
pub trait PatchArg {
    fn lump(self, g: &mut GameState) -> Option<usize>;
}
impl PatchArg for PatchH {
    fn lump(self, _g: &mut GameState) -> Option<usize> {
        if self.0 < 0 {
            None
        } else {
            Some(self.0 as usize)
        }
    }
}
impl PatchArg for *mut patch_t {
    fn lump(self, g: &mut GameState) -> Option<usize> {
        W_LumpOfAddr(g, self as usize)
    }
}
fn draw_patch<P: PatchArg>(g: &mut GameState, mut x: i32, mut y: i32, patch: P, flipped: bool) {
    let lump = match patch.lump(g) {
        Some(l) => l,
        None => return,
    };
    let (w, h, lo, to) = patch_header(&g.w_wad.lumps[lump].data);
    y -= to;
    x -= lo;
    if x < 0 || x + w > SCREENWIDTH || y < 0 || y + h > SCREENHEIGHT {
        if flipped {
            I_Error(g, "Bad V_DrawPatchFlipped");
        }
        I_Error(g, &::std::format!("Bad V_DrawPatch x={} y={} patch.width={} patch.height={} topoffset={} leftoffset={}", x, y, w, h, to, lo));
    }
    let data = &g.w_wad.lumps[lump].data;
    let dp = g.v_video.dest_screen;
    let dest = match dest_at(
        &mut g.i_video.video,
        &mut g.r_draw.background_buffer,
        &mut g.st_stuff.st_backing_screen,
        dp,
    ) {
        Some(d) => d,
        None => return,
    };
    for col in 0..w {
        let src_col = if flipped { w - 1 - col } else { col };
        let mut p = rd_i32(data, 8 + 4 * src_col as usize) as usize;
        loop {
            let topdelta = match data.get(p) {
                Some(&0xff) | None => break,
                Some(&t) => t as i32,
            };
            let length = byte_at(data, p + 1) as i32;
            for k in 0..length {
                let idx = ((y + topdelta + k) * SCREENWIDTH + x + col) as usize;
                if let Some(px) = dest.get_mut(idx) {
                    *px = byte_at(data, p + 3 + k as usize);
                }
            }
            p += length as usize + 4;
        }
    }
}
pub fn V_DrawPatch<P: PatchArg>(g: &mut GameState, x: i32, y: i32, patch: P) {
    draw_patch(g, x, y, patch, false);
}
pub fn V_DrawPatchFlipped<P: PatchArg>(g: &mut GameState, x: i32, y: i32, patch: P) {
    draw_patch(g, x, y, patch, true);
}
pub fn V_DrawPatchDirect<P: PatchArg>(g: &mut GameState, x: i32, y: i32, patch: P) {
    V_DrawPatch(g, x, y, patch);
}
/// Copies a `width` x `height` block (tightly packed, at address `src`) to the current destination buffer.
pub fn V_DrawBlock(g: &mut GameState, x: i32, y: i32, width: i32, height: i32, src: &[u8]) {
    if x < 0 || x + width > SCREENWIDTH || y < 0 || y + height > SCREENHEIGHT {
        I_Error(g, "Bad V_DrawBlock");
    }
    let n = (width * height).max(0) as usize;
    let block: Vec<u8> = (0..n).map(|i| byte_at(src, i)).collect();
    let dp = g.v_video.dest_screen;
    if let Some(dest) = dest_at(
        &mut g.i_video.video,
        &mut g.r_draw.background_buffer,
        &mut g.st_stuff.st_backing_screen,
        dp,
    ) {
        for r in 0..height {
            for k in 0..width {
                if let Some(px) = dest.get_mut(((y + r) * SCREENWIDTH + x + k) as usize) {
                    *px = block[(r * width + k) as usize];
                }
            }
        }
    }
}
pub fn V_DrawFilledBox(g: &mut GameState, x: i32, y: i32, w: i32, h: i32, c: i32) {
    for y1 in 0..h {
        for x1 in 0..w {
            if let Some(px) = g
                .i_video
                .video
                .get_mut(((y + y1) * SCREENWIDTH + x + x1) as usize)
            {
                *px = c as u8;
            }
        }
    }
}
pub fn V_DrawHorizLine(g: &mut GameState, x: i32, y: i32, w: i32, c: i32) {
    for x1 in 0..w {
        if let Some(px) = g.i_video.video.get_mut((SCREENWIDTH * y + x + x1) as usize) {
            *px = c as u8;
        }
    }
}
pub fn V_DrawVertLine(g: &mut GameState, x: i32, y: i32, h: i32, c: i32) {
    for y1 in 0..h {
        if let Some(px) = g
            .i_video
            .video
            .get_mut((SCREENWIDTH * (y + y1) + x) as usize)
        {
            *px = c as u8;
        }
    }
}
pub fn V_DrawBox(g: &mut GameState, x: i32, y: i32, w: i32, h: i32, c: i32) {
    V_DrawHorizLine(g, x, y, w, c);
    V_DrawHorizLine(g, x, y + h - 1, w, c);
    V_DrawVertLine(g, x, y, h, c);
    V_DrawVertLine(g, x + w - 1, y, h, c);
}
pub fn V_Init() {}
/// Selects the buffer the V_Draw* functions write to.
pub fn V_UseScreen(g: &mut GameState, screen: Screen) {
    g.v_video.dest_screen = screen;
}
pub fn V_RestoreBuffer(g: &mut GameState) {
    g.v_video.dest_screen = Screen::Video;
}
fn WritePCXfile(filename: &str, data: &[u8], width: i32, height: i32, palette: &[u8]) {
    let mut out = vec![0u8; 128];
    out[0] = 0xa;
    out[1] = 5;
    out[2] = 1;
    out[3] = 8;
    out[8..10].copy_from_slice(&((width - 1) as i16 as u16).to_le_bytes());
    out[10..12].copy_from_slice(&((height - 1) as i16 as u16).to_le_bytes());
    out[12..14].copy_from_slice(&(width as i16 as u16).to_le_bytes());
    out[14..16].copy_from_slice(&(height as i16 as u16).to_le_bytes());
    out[65] = 1;
    out[66..68].copy_from_slice(&(width as i16 as u16).to_le_bytes());
    out[68..70].copy_from_slice(&2u16.to_le_bytes());
    for i in 0..(width * height) as usize {
        let b = data[i];
        if b & 0xc0 != 0xc0 {
            out.push(b);
        } else {
            out.push(0xc1);
            out.push(b);
        }
    }
    out.push(0xc);
    out.extend_from_slice(&palette[..768]);
    let _ = ::std::fs::write(filename, out);
}
pub fn V_ScreenShot(g: &mut GameState) {
    let mut i: i32 = 0;
    let mut lbmname = String::new();
    while i <= 99 {
        lbmname = ::std::format!("DOOM{:02}.pcx", i);
        if !M_FileExists(&lbmname) {
            break;
        }
        i += 1;
    }
    if i == 100 {
        I_Error(g, "V_ScreenShot: Couldn't create a PCX");
    }
    let pl = W_GetNumForName(g, "PLAYPAL");
    let palette = W_LumpData(g, pl as u32).to_vec();
    WritePCXfile(
        &lbmname,
        &g.i_video.video,
        SCREENWIDTH,
        SCREENHEIGHT,
        &palette,
    );
}
pub fn V_DrawMouseSpeedBox(g: &mut GameState, speed: i32) {
    let mut bgcolor: i32 = 0;
    let mut bordercolor: i32 = 0;
    let mut red: i32 = 0;
    let mut black: i32 = 0;
    let mut white: i32 = 0;
    let mut yellow: i32 = 0;
    let mut box_x: i32 = 0;
    let mut box_y: i32 = 0;
    let mut original_speed: i32 = 0;
    let mut redline_x: i32 = 0;
    let mut linelen: i32 = 0;
    bgcolor = I_GetPaletteIndex(g, 0x77_i32, 0x77_i32, 0x77_i32);
    bordercolor = I_GetPaletteIndex(g, 0x55_i32, 0x55_i32, 0x55_i32);
    red = I_GetPaletteIndex(g, 0xff_i32, 0, 0);
    black = I_GetPaletteIndex(g, 0, 0, 0);
    yellow = I_GetPaletteIndex(g, 0xff_i32, 0xff_i32, 0);
    white = I_GetPaletteIndex(g, 0xff_i32, 0xff_i32, 0xff_i32);
    if g.i_video.usemouse == 0 || ((g.i_video.mouse_acceleration - 1_f32) as f64).abs() < 0.01f64 {
        return;
    }
    box_x = SCREENWIDTH - MOUSE_SPEED_BOX_WIDTH - 10;
    box_y = 15;
    V_DrawFilledBox(
        g,
        box_x,
        box_y,
        MOUSE_SPEED_BOX_WIDTH,
        MOUSE_SPEED_BOX_HEIGHT,
        bgcolor,
    );
    V_DrawBox(
        g,
        box_x,
        box_y,
        MOUSE_SPEED_BOX_WIDTH,
        MOUSE_SPEED_BOX_HEIGHT,
        bordercolor,
    );
    redline_x = MOUSE_SPEED_BOX_WIDTH / 3;
    if speed < g.i_video.mouse_threshold {
        original_speed = speed;
    } else {
        original_speed = speed - g.i_video.mouse_threshold;
        original_speed = (original_speed as f32 / g.i_video.mouse_acceleration) as i32;
        original_speed += g.i_video.mouse_threshold;
    }
    linelen = original_speed * redline_x / g.i_video.mouse_threshold;
    if linelen > MOUSE_SPEED_BOX_WIDTH - 1 {
        linelen = MOUSE_SPEED_BOX_WIDTH - 1;
    }
    V_DrawHorizLine(g, box_x + 1, box_y + 4, MOUSE_SPEED_BOX_WIDTH - 2, black);
    if linelen < redline_x {
        V_DrawHorizLine(
            g,
            box_x + 1,
            box_y + MOUSE_SPEED_BOX_HEIGHT / 2,
            linelen,
            white,
        );
    } else {
        V_DrawHorizLine(
            g,
            box_x + 1,
            box_y + MOUSE_SPEED_BOX_HEIGHT / 2,
            redline_x,
            white,
        );
        V_DrawHorizLine(
            g,
            box_x + redline_x,
            box_y + MOUSE_SPEED_BOX_HEIGHT / 2,
            linelen - redline_x,
            yellow,
        );
    }
    V_DrawVertLine(
        g,
        box_x + redline_x,
        box_y + 1,
        MOUSE_SPEED_BOX_HEIGHT - 2,
        red,
    );
}

pub struct VVideoState {
    pub dest_screen: Screen,
}
impl VVideoState {
    pub const fn new() -> Self {
        Self {
            dest_screen: Screen::Video,
        }
    }
}
