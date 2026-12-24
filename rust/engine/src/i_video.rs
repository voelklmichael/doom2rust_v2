//! Video backend stub: palette and framebuffer blit (C: i_video.c).
use crate::game::GameState;
use crate::i_input::get_event;
use crate::overlay::Overlay;
use crate::prelude::*;
use crate::sim::Sim;
use crate::types::*;
impl Bgra {
    pub fn b(&self) -> u32 {
        self.b_g_r_a[0] as u32
    }
    pub fn g(&self) -> u32 {
        self.b_g_r_a[1] as u32
    }
    pub fn r(&self) -> u32 {
        self.b_g_r_a[2] as u32
    }
    pub fn set_b(&mut self, v: u32) {
        self.b_g_r_a[0] = v as u8;
    }
    pub fn set_g(&mut self, v: u32) {
        self.b_g_r_a[1] = v as u8;
    }
    pub fn set_r(&mut self, v: u32) {
        self.b_g_r_a[2] = v as u8;
    }
    pub fn set_a(&mut self, v: u32) {
        self.b_g_r_a[3] = v as u8;
    }
}
/// The frame buffer the picture is scaled up into: pixels of `0x00RRGGBB`.
const BITS_PER_PIXEL: u32 = 32;
/// Whole factor by which the picture is scaled up into the frame buffer.
const FB_SCALING: i32 = {
    let x = DOOMGENERIC_RESX / SCREENWIDTH;
    let y = DOOMGENERIC_RESY / SCREENHEIGHT;
    if x < y {
        x
    } else {
        y
    }
};
/// Converts `inp` palette indices to framebuffer pixels (each repeated `FB_SCALING` times) into `out`;
/// returns the number of bytes written.
fn cmap_to_fb(g: &GameState, out: &mut [u8], inp: &[u8]) -> usize {
    let mut at = 0usize;
    for &px in inp {
        let c = g.i_video.colors[px as usize];
        let pix: u32 = (c.r() << 16) | (c.g() << 8) | c.b();
        for _ in 0..FB_SCALING {
            out[at..at + 4].copy_from_slice(&pix.to_ne_bytes());
            at += 4;
        }
    }
    at
}
pub fn init_graphics(g: &mut Overlay) {
    host_println!(
        g,
        "I_InitGraphics: DOOM screen size: w x h: {} x {}",
        SCREENWIDTH,
        SCREENHEIGHT
    );
    host_println!(g, "I_InitGraphics: Auto-scaling factor: {}", FB_SCALING);
    g.i_video.video = vec![0u8; (SCREENWIDTH * SCREENHEIGHT) as usize];
    g.i_video.screenvisible = true;
}
pub fn start_tic(g: &mut GameState) {
    get_event(g);
}
pub fn finish_update(g: &mut GameState) {
    // the picture is centred horizontally; `x_offset` and `x_offset_end` are the margins in bytes
    let bytes_per_pixel = (BITS_PER_PIXEL / 8) as usize;
    let width = (SCREENWIDTH * FB_SCALING) as usize * bytes_per_pixel;
    let margin = DOOMGENERIC_RESX as usize * bytes_per_pixel - width;
    let x_offset = margin / 2;
    let x_offset_end = margin - x_offset;
    // the frame buffer as bytes (pixels not covered by the scaled picture keep their old value)
    let mut out: Vec<u8> = g
        .doomgeneric
        .dg_screen_buffer
        .iter()
        .flat_map(|p| p.to_ne_bytes())
        .collect();
    let mut pos = 0usize;
    for y in 0..SCREENHEIGHT as usize {
        let line = &g.i_video.video[y * SCREENWIDTH as usize..(y + 1) * SCREENWIDTH as usize];
        for _ in 0..FB_SCALING {
            pos += x_offset;
            cmap_to_fb(g, &mut out[pos..], line);
            pos += width + x_offset_end;
        }
    }
    for (p, c) in g
        .doomgeneric
        .dg_screen_buffer
        .iter_mut()
        .zip(out.as_chunks::<4>().0)
    {
        *p = Pixel::from_ne_bytes(*c);
    }
    let state_hash = if g.host.wants_state_hash() {
        crate::oracle_state::oracle_state_hash(g)
    } else {
        0
    };
    let tic = g.d_loop.gametic;
    g.host.present(&crate::host::Frame {
        tic,
        pixels: &g.doomgeneric.dg_screen_buffer,
        state_hash,
    });
}
pub fn get_palette_index(g: &mut Sim, r: i32, gl: i32, b: i32) -> i32 {
    let mut color: Col = Col { r: 0, g: 0, b: 0 };
    host_println!(g, "I_GetPaletteIndex");
    let mut best: i32 = 0;
    let mut best_diff: i32 = INT_MAX;
    for i in 0..256 {
        color.r = ((0xf800_i32 & RGB565_PALETTE[i as usize] as i32) >> 11) as Byte;
        color.g = ((0x7e0_i32 & RGB565_PALETTE[i as usize] as i32) >> 5) as Byte;
        color.b = (0x1f_i32 & RGB565_PALETTE[i as usize] as i32) as Byte;
        let diff: i32 = (r - color.r as i32) * (r - color.r as i32)
            + (gl - color.g as i32) * (gl - color.g as i32)
            + (b - color.b as i32) * (b - color.b as i32);
        if diff < best_diff {
            best = i;
            best_diff = diff;
        }
        if diff == 0 {
            break;
        }
    }
    best
}
pub fn set_window_title(host: &mut dyn crate::host::Host, title: &str) {
    host.set_title(title);
}

pub struct VideoState {
    pub colors: [Bgra; 256],
    pub video: Vec<u8>,

    pub screenvisible: bool,

    pub usegamma: usize,
}
impl VideoState {
    pub const fn new() -> Self {
        Self {
            colors: [Bgra { b_g_r_a: [0; 4] }; 256],
            video: Vec::new(),

            screenvisible: false,

            usegamma: 0,
        }
    }
}

pub const USEMOUSE: i32 = 0;
pub const SCREENSAVER_MODE: bool = false;
pub const MOUSE_ACCELERATION: f32 = 2.0f32;
pub const MOUSE_THRESHOLD: i32 = 10;
pub static RGB565_PALETTE: [u16; 256] = [0; 256];

#[derive(Copy, Clone)]
pub struct Bgra {
    // bytes in memory order: b, g, r, a
    pub b_g_r_a: [u8; 4],
}
#[derive(Copy, Clone)]
pub struct Col {
    pub r: Byte,
    pub g: Byte,
    pub b: Byte,
}

impl VideoState {
    /// `palette` holds 256 RGB triples.
    pub fn set_palette(&mut self, palette: &[u8]) {
        for i in 0..256usize {
            let gamma = &crate::tables::GAMMATABLE[self.usegamma];
            let (r, gr, b) = (
                gamma[palette[i * 3] as usize] as u32,
                gamma[palette[i * 3 + 1] as usize] as u32,
                gamma[palette[i * 3 + 2] as usize] as u32,
            );
            let c = &mut self.colors[i];
            c.set_a(0);
            c.set_r(r);
            c.set_g(gr);
            c.set_b(b);
        }
    }
}
