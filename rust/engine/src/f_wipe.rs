//! Screen wipe (melt) transition effect (C: f_wipe.c).
use crate::m_random::random_2;
use crate::overlay::Overlay;
use crate::prelude::*;
use crate::types::*;
use crate::v_video::draw_block;
/// Packs a screen (row major bytes) into column-major 16 bit units (`width` units per row), like
/// vanilla's `wipe_shitty_col_major_xform` (which treated pixel pairs as shorts).
fn wipe_shitty_col_major_xform(bytes: &[u8], width: usize, height: usize) -> Vec<u16> {
    let mut out = vec![0u16; width * height];
    for y in 0..height {
        for x in 0..width {
            let at = (y * width + x) * 2;
            out[x * height + y] = u16::from_ne_bytes([bytes[at], bytes[at + 1]]);
        }
    }
    out
}
pub fn wipe_init_color_x_form(g: &mut Overlay, width: i32, height: i32, _ticks: i32) -> i32 {
    let n = (width * height) as usize;
    g.i_video.video[..n].copy_from_slice(&g.ui.wipe.wipe_scr_start[..n]);
    0
}
pub fn wipe_do_color_x_form(g: &mut Overlay, width: i32, height: i32, ticks: i32) -> i32 {
    let mut changed = false;
    let n = (width * height) as usize;
    for (w, &e) in g.i_video.video[..n]
        .iter_mut()
        .zip(g.ui.wipe.wipe_scr_end[..n].iter())
    {
        let (wv, ev) = (*w as i32, e as i32);
        if wv > ev {
            let newval = wv - ticks;
            *w = if newval < ev { e } else { newval as Byte };
            changed = true;
        } else if wv < ev {
            let newval = wv + ticks;
            *w = if newval > ev { e } else { newval as Byte };
            changed = true;
        }
    }
    (!changed) as i32
}
pub fn wipe_exit_color_x_form(_g: &mut Overlay, _width: i32, _height: i32, _ticks: i32) -> i32 {
    0
}
pub fn wipe_init_melt(g: &mut Overlay, width: i32, height: i32, _ticks: i32) -> i32 {
    let n = (width * height) as usize;
    g.i_video.video[..n].copy_from_slice(&g.ui.wipe.wipe_scr_start[..n]);
    let (hw, h) = ((width / 2) as usize, height as usize);
    g.ui.wipe.start_s = wipe_shitty_col_major_xform(&g.ui.wipe.wipe_scr_start, hw, h);
    g.ui.wipe.end_s = wipe_shitty_col_major_xform(&g.ui.wipe.wipe_scr_end, hw, h);
    let mut y = vec![0i32; width as usize];
    y[0] = -(random_2(&mut g.m_random) % 16);
    for i in 1..width as usize {
        let r = random_2(&mut g.m_random) % 3 - 1;
        y[i] = y[i - 1] + r;
        if y[i] > 0 {
            y[i] = 0;
        } else if y[i] == -16 {
            y[i] = -15;
        }
    }
    g.ui.wipe.y = y;
    0
}
pub fn wipe_do_melt(g: &mut Overlay, width: i32, height: i32, ticks: i32) -> i32 {
    let mut done = true;
    let width = (width / 2) as usize;
    let height_i = height;
    let height = height as usize;
    for _ in 0..ticks.max(0) {
        for i in 0..width {
            let yi = g.ui.wipe.y[i];
            if yi < 0 {
                g.ui.wipe.y[i] += 1;
                done = false;
            } else if yi < height_i {
                let mut dy = if yi < 16 { yi + 1 } else { 8 };
                if yi + dy >= height_i {
                    dy = height_i - yi;
                }
                let video = &mut g.i_video.video;
                // 16 bit units of the video buffer
                let put = |video: &mut Vec<u8>, unit: usize, v: u16| {
                    let b = v.to_ne_bytes();
                    video[unit * 2] = b[0];
                    video[unit * 2 + 1] = b[1];
                };
                let s0 = i * height + yi as usize;
                let mut d = yi as usize * width + i;
                for n in 0..dy as usize {
                    put(video, d, g.ui.wipe.end_s[s0 + n]);
                    d += width;
                }
                g.ui.wipe.y[i] += dy;
                let yi = g.ui.wipe.y[i];
                let s0 = i * height;
                let mut d = yi as usize * width + i;
                for n in 0..(height_i - yi) as usize {
                    put(video, d, g.ui.wipe.start_s[s0 + n]);
                    d += width;
                }
                done = false;
            }
        }
    }
    done as i32
}
pub fn wipe_exit_melt(g: &mut Overlay, _width: i32, _height: i32, _ticks: i32) -> i32 {
    g.ui.wipe.y = Vec::new();
    g.ui.wipe.start_s = Vec::new();
    g.ui.wipe.end_s = Vec::new();
    g.ui.wipe.wipe_scr_start = Vec::new();
    g.ui.wipe.wipe_scr_end = Vec::new();
    0
}
pub fn wipe_start_screen(g: &mut Overlay) -> i32 {
    let n = (SCREENWIDTH * SCREENHEIGHT) as usize;
    g.ui.wipe.wipe_scr_start = g.i_video.video[..n].to_vec();
    0
}
pub fn wipe_end_screen(g: &mut Overlay, x: i32, y: i32, width: i32, height: i32) -> i32 {
    let n = (SCREENWIDTH * SCREENHEIGHT) as usize;
    g.ui.wipe.wipe_scr_end = g.i_video.video[..n].to_vec();
    let start = g.ui.wipe.wipe_scr_start.clone();
    draw_block(g, x, y, width, height, &start);
    0
}
pub fn wipe_screen_wipe(g: &mut Overlay, wipeno: i32, width: i32, height: i32, ticks: i32) -> i32 {
    let init = [wipe_init_color_x_form, wipe_init_melt];
    let doit = [wipe_do_color_x_form, wipe_do_melt];
    let exit = [wipe_exit_color_x_form, wipe_exit_melt];
    let w = wipeno as usize;
    if !g.ui.wipe.go {
        g.ui.wipe.go = true;
        init[w](g, width, height, ticks);
    }
    let rc = doit[w](g, width, height, ticks);
    if rc != 0 {
        g.ui.wipe.go = false;
        exit[w](g, width, height, ticks);
    }
    (!g.ui.wipe.go) as i32
}

pub struct FWipeState {
    go: bool,
    wipe_scr_start: Vec<u8>,
    wipe_scr_end: Vec<u8>,
    start_s: Vec<u16>,
    end_s: Vec<u16>,
    y: Vec<i32>,
}
impl FWipeState {
    pub const fn new() -> Self {
        Self {
            go: false,
            wipe_scr_start: Vec::new(),
            wipe_scr_end: Vec::new(),
            start_s: Vec::new(),
            end_s: Vec::new(),
            y: Vec::new(),
        }
    }
}
