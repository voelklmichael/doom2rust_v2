use crate::types::*;
use crate::src::i_system::{I_Error};
use crate::src::i_video::{I_GetPaletteIndex};
use crate::src::m_misc::{M_FileExists};
use crate::src::r_data::{rd_i16, rd_i32};
use crate::src::w_wad::{W_GetNumForName, W_LumpData, W_LumpOfAddr, PatchH};
use crate::src::z_zone::ZZoneState;
use crate::src::game::{GameState};

/// Resolves a buffer address (the video buffer, the border background or a zone block) to its bytes.
fn buf_at<'a>(video: &'a mut Vec<u8>, bg: &'a mut Vec<u8>, z: &'a mut ZZoneState, p: usize) -> Option<&'a mut [u8]> {
    let vs = video.as_ptr() as usize;
    if p >= vs && p < vs + video.len() {
        return Some(&mut video[p - vs..]);
    }
    let bs = bg.as_ptr() as usize;
    if p >= bs && p < bs + bg.len() {
        return Some(&mut bg[p - bs..]);
    }
    z.block_bytes(p)
}
/// The buffer the V_Draw* functions write to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Video,
    Background,
    /// Legacy: a buffer addressed by pointer (zone memory), until its owners are converted.
    Raw(usize),
}
fn dest_at<'a>(video: &'a mut Vec<u8>, bg: &'a mut Vec<u8>, z: &'a mut ZZoneState, s: Screen) -> Option<&'a mut [u8]> {
    match s {
        Screen::Video => Some(&mut video[..]),
        Screen::Background => Some(&mut bg[..]),
        Screen::Raw(p) => buf_at(video, bg, z, p),
    }
}
fn byte_at(d: &[u8], i: usize) -> u8 {
    d.get(i).copied().unwrap_or(0)
}
/// Vanilla tracked a dirty rectangle that nothing ever read; kept as a no-op for the callers.
pub fn V_MarkRect(_g: &mut GameState, _x: ::core::ffi::c_int, _y: ::core::ffi::c_int, _width: ::core::ffi::c_int, _height: ::core::ffi::c_int) {}
/// Copies a `width` x `height` rectangle from the screen-sized buffer at address `source` to the current destination buffer.
pub fn V_CopyRect(g: &mut GameState,
    srcx: ::core::ffi::c_int,
    srcy: ::core::ffi::c_int,
    source: *mut byte,
    width: ::core::ffi::c_int,
    height: ::core::ffi::c_int,
    destx: ::core::ffi::c_int,
    desty: ::core::ffi::c_int,
) {
    if srcx < 0 || srcx + width > SCREENWIDTH || srcy < 0 || srcy + height > SCREENHEIGHT
        || destx < 0 || destx + width > SCREENWIDTH || desty < 0 || desty + height > SCREENHEIGHT
    {
        I_Error(g, "Bad V_CopyRect");
    }
    let mut rows: Vec<Vec<u8>> = Vec::with_capacity(height as usize);
    {
        let src = buf_at(&mut g.i_video.video, &mut g.r_draw.background_buffer, &mut g.z_zone, source as usize);
        for r in 0..height {
            let o = ((srcy + r) * SCREENWIDTH + srcx) as usize;
            rows.push((0..width as usize).map(|k| src.as_deref().map_or(0, |s| byte_at(s, o + k))).collect());
        }
    }
    let dp = g.v_video.dest_screen;
    if let Some(dest) = dest_at(&mut g.i_video.video, &mut g.r_draw.background_buffer, &mut g.z_zone, dp) {
        for (r, row) in rows.iter().enumerate() {
            let o = ((desty + r as ::core::ffi::c_int) * SCREENWIDTH + destx) as usize;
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
    (rd_i16(d, 0) as i32, rd_i16(d, 2) as i32, rd_i16(d, 4) as i32, rd_i16(d, 6) as i32)
}
/// Draws a patch (a lump's data, addressed by pointer) at the current destination buffer.
/// A pointer that is not the start of a lump draws nothing.
/// Temporary: a patch given either as a handle or (legacy callers) as a pointer into lump memory.
pub trait PatchArg {
    fn lump(self, g: &mut GameState) -> Option<usize>;
}
impl PatchArg for PatchH {
    fn lump(self, _g: &mut GameState) -> Option<usize> {
        if self.0 < 0 { None } else { Some(self.0 as usize) }
    }
}
impl PatchArg for *mut patch_t {
    fn lump(self, g: &mut GameState) -> Option<usize> {
        W_LumpOfAddr(g, self as usize)
    }
}
fn draw_patch<P: PatchArg>(g: &mut GameState, mut x: ::core::ffi::c_int, mut y: ::core::ffi::c_int, patch: P, flipped: bool) {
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
    let dest = match dest_at(&mut g.i_video.video, &mut g.r_draw.background_buffer, &mut g.z_zone, dp) {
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
pub fn V_DrawPatch<P: PatchArg>(g: &mut GameState, x: ::core::ffi::c_int, y: ::core::ffi::c_int, patch: P) {
    draw_patch(g, x, y, patch, false);
}
pub fn V_DrawPatchFlipped<P: PatchArg>(g: &mut GameState, x: ::core::ffi::c_int, y: ::core::ffi::c_int, patch: P) {
    draw_patch(g, x, y, patch, true);
}
pub fn V_DrawPatchDirect<P: PatchArg>(g: &mut GameState, x: ::core::ffi::c_int, y: ::core::ffi::c_int, patch: P) {
    V_DrawPatch(g, x, y, patch);
}
/// Copies a `width` x `height` block (tightly packed, at address `src`) to the current destination buffer.
pub fn V_DrawBlock(g: &mut GameState, x: ::core::ffi::c_int, y: ::core::ffi::c_int, width: ::core::ffi::c_int, height: ::core::ffi::c_int, src: &[u8]) {
    if x < 0 || x + width > SCREENWIDTH || y < 0 || y + height > SCREENHEIGHT {
        I_Error(g, "Bad V_DrawBlock");
    }
    let n = (width * height).max(0) as usize;
    let block: Vec<u8> = (0..n).map(|i| byte_at(src, i)).collect();
    let dp = g.v_video.dest_screen;
    if let Some(dest) = dest_at(&mut g.i_video.video, &mut g.r_draw.background_buffer, &mut g.z_zone, dp) {
        for r in 0..height {
            for k in 0..width {
                if let Some(px) = dest.get_mut(((y + r) * SCREENWIDTH + x + k) as usize) {
                    *px = block[(r * width + k) as usize];
                }
            }
        }
    }
}
pub fn V_DrawFilledBox(g: &mut GameState, x: ::core::ffi::c_int, y: ::core::ffi::c_int, w: ::core::ffi::c_int, h: ::core::ffi::c_int, c: ::core::ffi::c_int) {
    for y1 in 0..h {
        for x1 in 0..w {
            if let Some(px) = g.i_video.video.get_mut(((y + y1) * SCREENWIDTH + x + x1) as usize) {
                *px = c as uint8_t;
            }
        }
    }
}
pub fn V_DrawHorizLine(g: &mut GameState, x: ::core::ffi::c_int, y: ::core::ffi::c_int, w: ::core::ffi::c_int, c: ::core::ffi::c_int) {
    for x1 in 0..w {
        if let Some(px) = g.i_video.video.get_mut((SCREENWIDTH * y + x + x1) as usize) {
            *px = c as uint8_t;
        }
    }
}
pub fn V_DrawVertLine(g: &mut GameState, x: ::core::ffi::c_int, y: ::core::ffi::c_int, h: ::core::ffi::c_int, c: ::core::ffi::c_int) {
    for y1 in 0..h {
        if let Some(px) = g.i_video.video.get_mut((SCREENWIDTH * (y + y1) + x) as usize) {
            *px = c as uint8_t;
        }
    }
}
pub fn V_DrawBox(g: &mut GameState, x: ::core::ffi::c_int, y: ::core::ffi::c_int, w: ::core::ffi::c_int, h: ::core::ffi::c_int, c: ::core::ffi::c_int) {
    V_DrawHorizLine(g, x, y, w, c);
    V_DrawHorizLine(g, x, y + h - 1, w, c);
    V_DrawVertLine(g, x, y, h, c);
    V_DrawVertLine(g, x + w - 1, y, h, c);
}
pub fn V_Init() {}
/// Selects the buffer (by address: the video buffer, the border background or a zone block) the V_Draw* functions write to.
pub fn V_UseBuffer(g: &mut GameState, buffer: *mut byte) {
    g.v_video.dest_screen = Screen::Raw(buffer as usize);
}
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
    let mut i: ::core::ffi::c_int = 0;
    let mut lbmname = String::new();
    while i <= 99 {
        lbmname = ::std::format!("DOOM{:02}.pcx", i);
        if M_FileExists(&lbmname) == 0 {
            break;
        }
        i += 1;
    }
    if i == 100 {
        I_Error(g, "V_ScreenShot: Couldn't create a PCX");
    }
    let pl = W_GetNumForName(g, "PLAYPAL");
    let palette = W_LumpData(g, pl as ::core::ffi::c_uint).to_vec();
    WritePCXfile(&lbmname, &g.i_video.video, SCREENWIDTH, SCREENHEIGHT, &palette);
}
pub fn V_DrawMouseSpeedBox(g: &mut GameState, mut speed: ::core::ffi::c_int) {
    let mut bgcolor: ::core::ffi::c_int = 0;
    let mut bordercolor: ::core::ffi::c_int = 0;
    let mut red: ::core::ffi::c_int = 0;
    let mut black: ::core::ffi::c_int = 0;
    let mut white: ::core::ffi::c_int = 0;
    let mut yellow: ::core::ffi::c_int = 0;
    let mut box_x: ::core::ffi::c_int = 0;
    let mut box_y: ::core::ffi::c_int = 0;
    let mut original_speed: ::core::ffi::c_int = 0;
    let mut redline_x: ::core::ffi::c_int = 0;
    let mut linelen: ::core::ffi::c_int = 0;
    bgcolor = I_GetPaletteIndex(g,
        0x77 as ::core::ffi::c_int,
        0x77 as ::core::ffi::c_int,
        0x77 as ::core::ffi::c_int,
    );
    bordercolor = I_GetPaletteIndex(g,
        0x55 as ::core::ffi::c_int,
        0x55 as ::core::ffi::c_int,
        0x55 as ::core::ffi::c_int,
    );
    red = I_GetPaletteIndex(g,
        0xff as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    black = I_GetPaletteIndex(g,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    yellow = I_GetPaletteIndex(g,
        0xff as ::core::ffi::c_int,
        0xff as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    white = I_GetPaletteIndex(g,
        0xff as ::core::ffi::c_int,
        0xff as ::core::ffi::c_int,
        0xff as ::core::ffi::c_int,
    );
    if g.i_video.usemouse == 0
        || ((g.i_video.mouse_acceleration - 1 as ::core::ffi::c_int as ::core::ffi::c_float)
            as ::core::ffi::c_double)
            .abs()
            < 0.01f64
    {
        return;
    }
    box_x = SCREENWIDTH - MOUSE_SPEED_BOX_WIDTH - 10 as ::core::ffi::c_int;
    box_y = 15 as ::core::ffi::c_int;
    V_DrawFilledBox(g, 
        box_x,
        box_y,
        MOUSE_SPEED_BOX_WIDTH,
        MOUSE_SPEED_BOX_HEIGHT,
        bgcolor,
    );
    V_DrawBox(g, 
        box_x,
        box_y,
        MOUSE_SPEED_BOX_WIDTH,
        MOUSE_SPEED_BOX_HEIGHT,
        bordercolor,
    );
    redline_x = MOUSE_SPEED_BOX_WIDTH / 3 as ::core::ffi::c_int;
    if speed < g.i_video.mouse_threshold {
        original_speed = speed;
    } else {
        original_speed = speed - g.i_video.mouse_threshold;
        original_speed =
            (original_speed as ::core::ffi::c_float / g.i_video.mouse_acceleration) as ::core::ffi::c_int;
        original_speed += g.i_video.mouse_threshold;
    }
    linelen = original_speed * redline_x / g.i_video.mouse_threshold;
    if linelen > MOUSE_SPEED_BOX_WIDTH - 1 as ::core::ffi::c_int {
        linelen = MOUSE_SPEED_BOX_WIDTH - 1 as ::core::ffi::c_int;
    }
    V_DrawHorizLine(g, 
        box_x + 1 as ::core::ffi::c_int,
        box_y + 4 as ::core::ffi::c_int,
        MOUSE_SPEED_BOX_WIDTH - 2 as ::core::ffi::c_int,
        black,
    );
    if linelen < redline_x {
        V_DrawHorizLine(g, 
            box_x + 1 as ::core::ffi::c_int,
            box_y + MOUSE_SPEED_BOX_HEIGHT / 2 as ::core::ffi::c_int,
            linelen,
            white,
        );
    } else {
        V_DrawHorizLine(g, 
            box_x + 1 as ::core::ffi::c_int,
            box_y + MOUSE_SPEED_BOX_HEIGHT / 2 as ::core::ffi::c_int,
            redline_x,
            white,
        );
        V_DrawHorizLine(g, 
            box_x + redline_x,
            box_y + MOUSE_SPEED_BOX_HEIGHT / 2 as ::core::ffi::c_int,
            linelen - redline_x,
            yellow,
        );
    }
    V_DrawVertLine(g, 
        box_x + redline_x,
        box_y + 1 as ::core::ffi::c_int,
        MOUSE_SPEED_BOX_HEIGHT - 2 as ::core::ffi::c_int,
        red,
    );
}


pub struct VVideoState {
    pub dest_screen: Screen,
}
impl VVideoState {
    pub const fn new() -> Self {
        Self { dest_screen: Screen::Video }
    }
}
