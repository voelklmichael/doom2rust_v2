//! Video helpers: patch drawing, blocks, screen buffers (C: v_video.c).
use crate::sim::AsSim;
use crate::game::GameState;
use crate::i_system::i_error;
use crate::i_video::get_palette_index;
use crate::m_misc::m_file_exists;
use crate::prelude::*;
use crate::r_data::{rd_i16, rd_i32};
use crate::types::*;
use crate::w_wad::{PatchH, Wad};

/// The buffer the V_Draw* functions write to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Video,
    Background,
    /// The status bar background.
    StBacking,
}
/// What 2D drawing works on.
pub trait Canvas {
    /// The frame, the other screen buffers with the current target, and the lumps.
    fn parts(&mut self) -> (&mut [u8], &mut ScreenState, &Wad);
}
impl Canvas for GameState {
    fn parts(&mut self) -> (&mut [u8], &mut ScreenState, &Wad) {
        (&mut self.i_video.video, &mut self.v_video, &self.w_wad)
    }
}
fn dest_at<'a>(
    video: &'a mut [u8],
    bg: &'a mut [u8],
    st: &'a mut [u8],
    s: Screen,
) -> Option<&'a mut [u8]> {
    match s {
        Screen::Video => Some(video),
        Screen::Background => Some(bg),
        Screen::StBacking => Some(st),
    }
}
fn byte_at(d: &[u8], i: usize) -> u8 {
    d.get(i).copied().unwrap_or(0)
}
/// Copies a `width` x `height` rectangle from the screen-sized buffer at address `source` to the current destination buffer.
pub fn copy_rect<G: Canvas>(
    cv: &mut G,
    srcx: i32,
    srcy: i32,
    source: Screen,
    size: (i32, i32),
    destx: i32,
    desty: i32,
) {
    let (video, screens, _) = cv.parts();
    let (width, height) = size;
    if srcx < 0
        || srcx + width > SCREENWIDTH
        || srcy < 0
        || srcy + height > SCREENHEIGHT
        || destx < 0
        || destx + width > SCREENWIDTH
        || desty < 0
        || desty + height > SCREENHEIGHT
    {
        panic!("Bad V_CopyRect");
    }
    let mut rows: Vec<Vec<u8>> = Vec::with_capacity(height as usize);
    {
        let src = dest_at(
            &mut *video,
            &mut screens.background,
            &mut screens.status_bar_backing,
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
    let dp = screens.dest_screen;
    if let Some(dest) = dest_at(
        &mut *video,
        &mut screens.background,
        &mut screens.status_bar_backing,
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
fn draw_patch<G: Canvas>(cv: &mut G, mut x: i32, mut y: i32, patch: PatchH, flipped: bool) {
    let (video, screens, wad) = cv.parts();
    if patch == PatchH::NONE {
        return;
    }
    let lump = patch.0;
    let (w, h, lo, to) = patch_header(&wad.lumps[lump].data);
    y -= to;
    x -= lo;
    if x < 0 || x + w > SCREENWIDTH || y < 0 || y + h > SCREENHEIGHT {
        if flipped {
            panic!("Bad V_DrawPatchFlipped");
        }
        panic!(
            "Bad V_DrawPatch x={} y={} patch.width={} patch.height={} topoffset={} leftoffset={}",
            x, y, w, h, to, lo
        );
    }
    let data = &wad.lumps[lump].data;
    let dp = screens.dest_screen;
    let dest = match dest_at(
        &mut *video,
        &mut screens.background,
        &mut screens.status_bar_backing,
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
pub fn v_draw_patch<G: Canvas>(cv: &mut G, x: i32, y: i32, patch: PatchH) {
    draw_patch(cv, x, y, patch, false);
}
pub fn draw_patch_flipped<G: Canvas>(cv: &mut G, x: i32, y: i32, patch: PatchH) {
    draw_patch(cv, x, y, patch, true);
}
pub fn draw_patch_direct<G: Canvas>(cv: &mut G, x: i32, y: i32, patch: PatchH) {
    v_draw_patch(cv, x, y, patch);
}
/// Copies a `width` x `height` block (tightly packed, at address `src`) to the current destination buffer.
pub fn draw_block<G: Canvas>(cv: &mut G, x: i32, y: i32, width: i32, height: i32, src: &[u8]) {
    let (video, screens, _) = cv.parts();
    if x < 0 || x + width > SCREENWIDTH || y < 0 || y + height > SCREENHEIGHT {
        panic!("Bad V_DrawBlock");
    }
    let n = (width * height).max(0) as usize;
    let block: Vec<u8> = (0..n).map(|i| byte_at(src, i)).collect();
    let dp = screens.dest_screen;
    if let Some(dest) = dest_at(
        &mut *video,
        &mut screens.background,
        &mut screens.status_bar_backing,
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
pub fn draw_filled_box<G: Canvas>(cv: &mut G, x: i32, y: i32, w: i32, h: i32, c: i32) {
    let (video, _, _) = cv.parts();
    for y1 in 0..h {
        for x1 in 0..w {
            if let Some(px) = video.get_mut(((y + y1) * SCREENWIDTH + x + x1) as usize) {
                *px = c as u8;
            }
        }
    }
}
pub fn draw_horiz_line<G: Canvas>(cv: &mut G, x: i32, y: i32, w: i32, c: i32) {
    let (video, _, _) = cv.parts();
    for x1 in 0..w {
        if let Some(px) = video.get_mut((SCREENWIDTH * y + x + x1) as usize) {
            *px = c as u8;
        }
    }
}
pub fn draw_vert_line<G: Canvas>(cv: &mut G, x: i32, y: i32, h: i32, c: i32) {
    let (video, _, _) = cv.parts();
    for y1 in 0..h {
        if let Some(px) = video.get_mut((SCREENWIDTH * (y + y1) + x) as usize) {
            *px = c as u8;
        }
    }
}
pub fn draw_box<G: Canvas>(cv: &mut G, x: i32, y: i32, w: i32, h: i32, c: i32) {
    draw_horiz_line(cv, x, y, w, c);
    draw_horiz_line(cv, x, y + h - 1, w, c);
    draw_vert_line(cv, x, y, h, c);
    draw_vert_line(cv, x + w - 1, y, h, c);
}
pub fn v_init() {}
/// Selects the buffer the V_Draw* functions write to.
pub fn use_screen<G: Canvas>(cv: &mut G, screen: Screen) {
    let (_, screens, _) = cv.parts();
    screens.dest_screen = screen;
}
pub fn restore_buffer<G: Canvas>(cv: &mut G) {
    let (_, screens, _) = cv.parts();
    screens.dest_screen = Screen::Video;
}
fn write_pc_xfile(
    host: &mut dyn crate::host::Host,
    filename: &str,
    data: &[u8],
    width: i32,
    height: i32,
    palette: &[u8],
) {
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
    for &b in data.iter().take((width * height) as usize) {
        if b & 0xc0 != 0xc0 {
            out.push(b);
        } else {
            out.push(0xc1);
            out.push(b);
        }
    }
    out.push(0xc);
    out.extend_from_slice(&palette[..768]);
    host.write_file(filename, &out);
}
pub fn v_screen_shot(g: &mut GameState) {
    let mut i: i32 = 0;
    let mut lbmname = String::new();
    while i <= 99 {
        lbmname = ::alloc::format!("DOOM{:02}.pcx", i);
        if !m_file_exists(&mut *g.host, &lbmname) {
            break;
        }
        i += 1;
    }
    if i == 100 {
        i_error(g, "V_ScreenShot: Couldn't create a PCX");
    }
    let pl = g.w_wad.get_num_for_name("PLAYPAL");
    let palette = g.w_wad.lump_data(pl).to_vec();
    let video = g.i_video.video.clone();
    write_pc_xfile(
        &mut *g.host,
        &lbmname,
        &video,
        SCREENWIDTH,
        SCREENHEIGHT,
        &palette,
    );
}
pub fn draw_mouse_speed_box(g: &mut GameState, speed: i32) {
    let mut original_speed: i32;

    let bgcolor: i32 = get_palette_index(&mut g.sim(), 0x77_i32, 0x77_i32, 0x77_i32);
    let bordercolor: i32 = get_palette_index(&mut g.sim(), 0x55_i32, 0x55_i32, 0x55_i32);
    let red: i32 = get_palette_index(&mut g.sim(), 0xff_i32, 0, 0);
    let black: i32 = get_palette_index(&mut g.sim(), 0, 0, 0);
    let yellow: i32 = get_palette_index(&mut g.sim(), 0xff_i32, 0xff_i32, 0);
    let white: i32 = get_palette_index(&mut g.sim(), 0xff_i32, 0xff_i32, 0xff_i32);
    if crate::i_video::USEMOUSE == 0
        || ((crate::i_video::MOUSE_ACCELERATION - 1_f32) as f64).abs() < 0.01f64
    {
        return;
    }
    let box_x: i32 = SCREENWIDTH - MOUSE_SPEED_BOX_WIDTH - 10;
    let box_y: i32 = 15;
    draw_filled_box(
        g,
        box_x,
        box_y,
        MOUSE_SPEED_BOX_WIDTH,
        MOUSE_SPEED_BOX_HEIGHT,
        bgcolor,
    );
    draw_box(
        g,
        box_x,
        box_y,
        MOUSE_SPEED_BOX_WIDTH,
        MOUSE_SPEED_BOX_HEIGHT,
        bordercolor,
    );
    let redline_x: i32 = MOUSE_SPEED_BOX_WIDTH / 3;
    if speed < crate::i_video::MOUSE_THRESHOLD {
        original_speed = speed;
    } else {
        original_speed = speed - crate::i_video::MOUSE_THRESHOLD;
        original_speed = (original_speed as f32 / crate::i_video::MOUSE_ACCELERATION) as i32;
        original_speed += crate::i_video::MOUSE_THRESHOLD;
    }
    let mut linelen: i32 = original_speed * redline_x / crate::i_video::MOUSE_THRESHOLD;
    if linelen > MOUSE_SPEED_BOX_WIDTH - 1 {
        linelen = MOUSE_SPEED_BOX_WIDTH - 1;
    }
    draw_horiz_line(g, box_x + 1, box_y + 4, MOUSE_SPEED_BOX_WIDTH - 2, black);
    if linelen < redline_x {
        draw_horiz_line(
            g,
            box_x + 1,
            box_y + MOUSE_SPEED_BOX_HEIGHT / 2,
            linelen,
            white,
        );
    } else {
        draw_horiz_line(
            g,
            box_x + 1,
            box_y + MOUSE_SPEED_BOX_HEIGHT / 2,
            redline_x,
            white,
        );
        draw_horiz_line(
            g,
            box_x + redline_x,
            box_y + MOUSE_SPEED_BOX_HEIGHT / 2,
            linelen - redline_x,
            yellow,
        );
    }
    draw_vert_line(
        g,
        box_x + redline_x,
        box_y + 1,
        MOUSE_SPEED_BOX_HEIGHT - 2,
        red,
    );
}

pub struct ScreenState {
    pub dest_screen: Screen,
    /// The border around a shrunken view.
    pub background: Vec<u8>,
    /// The status bar without its numbers and icons.
    pub status_bar_backing: Vec<u8>,
}
impl ScreenState {
    pub const fn new() -> Self {
        Self {
            dest_screen: Screen::Video,
            background: Vec::new(),
            status_bar_backing: Vec::new(),
        }
    }
}

pub const MOUSE_SPEED_BOX_WIDTH: i32 = 120;
pub const MOUSE_SPEED_BOX_HEIGHT: i32 = 9;
