#![forbid(unsafe_code)]
use crate::types::*;
use crate::src::m_random::{M_Random};
use crate::src::v_video::{V_DrawBlock, V_MarkRect};
use crate::src::game::{GameState};
/// Packs a screen (row major bytes) into column-major 16 bit units (`width` units per row), like
/// vanilla's `wipe_shittyColMajorXform` (which treated pixel pairs as shorts).
fn wipe_shittyColMajorXform(bytes: &[u8], width: usize, height: usize) -> Vec<u16> {
    let mut out = vec![0u16; width * height];
    for y in 0..height {
        for x in 0..width {
            let at = (y * width + x) * 2;
            out[x * height + y] = u16::from_ne_bytes([bytes[at], bytes[at + 1]]);
        }
    }
    out
}
pub fn wipe_initColorXForm(g: &mut GameState, width: ::core::ffi::c_int, height: ::core::ffi::c_int, _ticks: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let n = (width * height) as usize;
    g.i_video.video[..n].copy_from_slice(&g.f_wipe.wipe_scr_start[..n]);
    0
}
pub fn wipe_doColorXForm(g: &mut GameState, width: ::core::ffi::c_int, height: ::core::ffi::c_int, ticks: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut changed = false;
    let n = (width * height) as usize;
    for (w, &e) in g.i_video.video[..n].iter_mut().zip(g.f_wipe.wipe_scr_end[..n].iter()) {
        let (wv, ev) = (*w as ::core::ffi::c_int, e as ::core::ffi::c_int);
        if wv > ev {
            let newval = wv - ticks;
            *w = if newval < ev { e } else { newval as byte };
            changed = true;
        } else if wv < ev {
            let newval = wv + ticks;
            *w = if newval > ev { e } else { newval as byte };
            changed = true;
        }
    }
    (!changed) as ::core::ffi::c_int
}
pub fn wipe_exitColorXForm(_g: &mut GameState, _width: ::core::ffi::c_int, _height: ::core::ffi::c_int, _ticks: ::core::ffi::c_int) -> ::core::ffi::c_int {
    0
}
pub fn wipe_initMelt(g: &mut GameState, width: ::core::ffi::c_int, height: ::core::ffi::c_int, _ticks: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let n = (width * height) as usize;
    g.i_video.video[..n].copy_from_slice(&g.f_wipe.wipe_scr_start[..n]);
    let (hw, h) = ((width / 2) as usize, height as usize);
    g.f_wipe.start_s = wipe_shittyColMajorXform(&g.f_wipe.wipe_scr_start, hw, h);
    g.f_wipe.end_s = wipe_shittyColMajorXform(&g.f_wipe.wipe_scr_end, hw, h);
    let mut y = vec![0i32; width as usize];
    y[0] = -(M_Random(g) % 16);
    for i in 1..width as usize {
        let r = M_Random(g) % 3 - 1;
        y[i] = y[i - 1] + r;
        if y[i] > 0 {
            y[i] = 0;
        } else if y[i] == -16 {
            y[i] = -15;
        }
    }
    g.f_wipe.y = y;
    0
}
pub fn wipe_doMelt(g: &mut GameState, width: ::core::ffi::c_int, height: ::core::ffi::c_int, ticks: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut done = true;
    let width = (width / 2) as usize;
    let height_i = height;
    let height = height as usize;
    for _ in 0..ticks.max(0) {
        for i in 0..width {
            let yi = g.f_wipe.y[i];
            if yi < 0 {
                g.f_wipe.y[i] += 1;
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
                let mut s = i * height + yi as usize;
                let mut d = yi as usize * width + i;
                for _ in 0..dy {
                    put(video, d, g.f_wipe.end_s[s]);
                    s += 1;
                    d += width;
                }
                g.f_wipe.y[i] += dy;
                let yi = g.f_wipe.y[i];
                let mut s = i * height;
                let mut d = yi as usize * width + i;
                for _ in 0..(height_i - yi) {
                    put(video, d, g.f_wipe.start_s[s]);
                    s += 1;
                    d += width;
                }
                done = false;
            }
        }
    }
    done as ::core::ffi::c_int
}
pub fn wipe_exitMelt(g: &mut GameState, _width: ::core::ffi::c_int, _height: ::core::ffi::c_int, _ticks: ::core::ffi::c_int) -> ::core::ffi::c_int {
    g.f_wipe.y = Vec::new();
    g.f_wipe.start_s = Vec::new();
    g.f_wipe.end_s = Vec::new();
    g.f_wipe.wipe_scr_start = Vec::new();
    g.f_wipe.wipe_scr_end = Vec::new();
    0
}
pub fn wipe_StartScreen(g: &mut GameState, _x: ::core::ffi::c_int, _y: ::core::ffi::c_int, _width: ::core::ffi::c_int, _height: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let n = (SCREENWIDTH * SCREENHEIGHT) as usize;
    g.f_wipe.wipe_scr_start = g.i_video.video[..n].to_vec();
    0
}
pub fn wipe_EndScreen(g: &mut GameState, x: ::core::ffi::c_int, y: ::core::ffi::c_int, width: ::core::ffi::c_int, height: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let n = (SCREENWIDTH * SCREENHEIGHT) as usize;
    g.f_wipe.wipe_scr_end = g.i_video.video[..n].to_vec();
    let start = g.f_wipe.wipe_scr_start.clone();
    V_DrawBlock(g, x, y, width, height, &start);
    0
}
pub fn wipe_ScreenWipe(g: &mut GameState, wipeno: ::core::ffi::c_int, _x: ::core::ffi::c_int, _y: ::core::ffi::c_int, width: ::core::ffi::c_int, height: ::core::ffi::c_int, ticks: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let init = [wipe_initColorXForm, wipe_initMelt];
    let doit = [wipe_doColorXForm, wipe_doMelt];
    let exit = [wipe_exitColorXForm, wipe_exitMelt];
    let w = wipeno as usize;
    if g.f_wipe.go == 0 {
        g.f_wipe.go = 1 as boolean;
        init[w](g, width, height, ticks);
    }
    V_MarkRect(g, 0, 0, width, height);
    let rc = doit[w](g, width, height, ticks);
    if rc != 0 {
        g.f_wipe.go = 0 as boolean;
        exit[w](g, width, height, ticks);
    }
    (g.f_wipe.go == 0) as ::core::ffi::c_int
}

pub struct FWipeState {
    pub go: boolean,
    pub wipe_scr_start: Vec<u8>,
    pub wipe_scr_end: Vec<u8>,
    pub start_s: Vec<u16>,
    pub end_s: Vec<u16>,
    pub y: Vec<::core::ffi::c_int>,
}
impl FWipeState {
    pub const fn new() -> Self {
        Self {
            go: 0 as boolean,
            wipe_scr_start: Vec::new(),
            wipe_scr_end: Vec::new(),
            start_s: Vec::new(),
            end_s: Vec::new(),
            y: Vec::new(),
        }
    }
}
