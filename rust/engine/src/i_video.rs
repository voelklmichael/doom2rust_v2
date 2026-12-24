//! Video backend stub: palette and framebuffer blit (C: i_video.c).
use crate::game::GameState;
use crate::i_input::get_event;
use crate::i_system::i_error;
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
/// Converts `inp` palette indices to framebuffer pixels (each repeated `fb_scaling` times) into `out`;
/// returns the number of bytes written.
#[allow(deprecated)]
pub fn cmap_to_fb(g: &GameState, out: &mut [u8], inp: &[u8]) -> usize {
    let mut at = 0usize;
    for &px in inp {
        let c = g.i_video.colors[px as usize];
        if g.i_video.s_fb.bits_per_pixel == 16_u32 {
            let p: u16 = (((c.r() as i32 & 0xf8) << 8)
                | ((c.g() as i32 & 0xfc) << 3)
                | (c.b() as i32 >> 3)) as u16;
            for _ in 0..g.i_video.fb_scaling {
                out[at..at + 2].copy_from_slice(&p.to_ne_bytes());
                at += 2;
            }
        } else {
            let pix: u32 = (((c.r() as i32) << g.i_video.s_fb.red.offset)
                | ((c.g() as i32) << g.i_video.s_fb.green.offset)
                | ((c.b() as i32) << g.i_video.s_fb.blue.offset)) as u32;
            for _ in 0..g.i_video.fb_scaling {
                out[at..at + 4].copy_from_slice(&pix.to_ne_bytes());
                at += 4;
            }
        }
    }
    at
}
#[allow(deprecated)]
pub fn init_graphics(g: &mut Overlay) {
    g.i_video.s_fb = FBScreenInfo::default();
    g.i_video.s_fb.xres = DOOMGENERIC_RESX as u32;
    g.i_video.s_fb.yres = DOOMGENERIC_RESY as u32;
    g.i_video.s_fb.xres_virtual = g.i_video.s_fb.xres;
    g.i_video.s_fb.yres_virtual = g.i_video.s_fb.yres;
    g.i_video.s_fb.bits_per_pixel = 32_u32;
    g.i_video.s_fb.blue.length = 8_u32;
    g.i_video.s_fb.green.length = 8_u32;
    g.i_video.s_fb.red.length = 8_u32;
    g.i_video.s_fb.transp.length = 8_u32;
    g.i_video.s_fb.blue.offset = 0_u32;
    g.i_video.s_fb.green.offset = 8_u32;
    g.i_video.s_fb.red.offset = 16_u32;
    g.i_video.s_fb.transp.offset = 24_u32;
    host_println!(
        g,
        "I_InitGraphics: framebuffer: x_res: {}, y_res: {}, x_virtual: {}, y_virtual: {}, bpp: {}",
        g.i_video.s_fb.xres,
        g.i_video.s_fb.yres,
        g.i_video.s_fb.xres_virtual,
        g.i_video.s_fb.yres_virtual,
        g.i_video.s_fb.bits_per_pixel
    );
    host_println!(g, "I_InitGraphics: framebuffer: RGBA: {}{}{}{}, red_off: {}, green_off: {}, blue_off: {}, transp_off: {}", g.i_video.s_fb.red.length, g.i_video.s_fb.green.length, g.i_video.s_fb.blue.length, g.i_video.s_fb.transp.length, g.i_video.s_fb.red.offset, g.i_video.s_fb.green.offset, g.i_video.s_fb.blue.offset, g.i_video.s_fb.transp.offset);
    host_println!(
        g,
        "I_InitGraphics: DOOM screen size: w x h: {} x {}",
        SCREENWIDTH,
        SCREENHEIGHT
    );
    g.i_video.fb_scaling = g.i_video.s_fb.xres.wrapping_div(SCREENWIDTH as u32) as i32;
    if g.i_video.s_fb.yres.wrapping_div(SCREENHEIGHT as u32) < g.i_video.fb_scaling as u32 {
        g.i_video.fb_scaling = g.i_video.s_fb.yres.wrapping_div(SCREENHEIGHT as u32) as i32;
    }
    host_println!(
        g,
        "I_InitGraphics: Auto-scaling factor: {}",
        g.i_video.fb_scaling
    );
    g.i_video.video = vec![0u8; (SCREENWIDTH * SCREENHEIGHT) as usize];
    // legacy raw view of the same buffer for code that has not been converted yet
    // (the Vec is never resized, so the pointer stays valid)
    g.i_video.screenvisible = true;
    crate::i_input::init_input();
}
pub fn start_frame() {}
pub fn start_tic(g: &mut GameState) {
    get_event(g);
}
pub fn update_no_blit() {}
#[allow(deprecated)]
pub fn finish_update(g: &mut GameState) {
    let bpp = g.i_video.s_fb.bits_per_pixel;
    if bpp != 16 && bpp != 32 {
        i_error(
            g,
            &::alloc::format!("No idea how to convert {} bpp pixels", bpp),
        );
    }
    let x_offset = g
        .i_video
        .s_fb
        .xres
        .wrapping_sub((SCREENWIDTH * g.i_video.fb_scaling) as u32)
        .wrapping_mul(bpp)
        .wrapping_div(8_u32)
        .wrapping_div(2_u32) as usize;
    let x_offset_end = g
        .i_video
        .s_fb
        .xres
        .wrapping_sub((SCREENWIDTH * g.i_video.fb_scaling) as u32)
        .wrapping_mul(bpp)
        .wrapping_div(8_u32)
        .wrapping_sub(x_offset as u32) as usize;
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
        for _ in 0..g.i_video.fb_scaling {
            pos += x_offset;
            cmap_to_fb(g, &mut out[pos..], line);
            pos += ((SCREENWIDTH * g.i_video.fb_scaling) as u32).wrapping_mul(bpp / 8) as usize
                + x_offset_end;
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
pub fn graphics_check_command_line() {}
pub fn enable_loading_disk() {}
pub fn check_is_screensaver() {}

pub struct VideoState {
    #[deprecated(note = "C compatibility: describes the Linux framebuffer the C port emulated")]
    pub s_fb: FBScreenInfo,
    pub fb_scaling: i32,

    pub colors: [Bgra; 256],
    pub video: Vec<u8>,

    pub screenvisible: bool,

    pub usegamma: usize,
}
impl VideoState {
    #[allow(deprecated)]
    pub const fn new() -> Self {
        Self {
            s_fb: FBScreenInfo {
                xres: 0,
                yres: 0,
                xres_virtual: 0,
                yres_virtual: 0,
                bits_per_pixel: 0,
                red: FBBitField {
                    offset: 0,
                    length: 0,
                },
                green: FBBitField {
                    offset: 0,
                    length: 0,
                },
                blue: FBBitField {
                    offset: 0,
                    length: 0,
                },
                transp: FBBitField {
                    offset: 0,
                    length: 0,
                },
            },
            fb_scaling: 1,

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

#[derive(Copy, Clone, Default)]
pub struct FBScreenInfo {
    pub xres: u32,
    pub yres: u32,
    pub xres_virtual: u32,
    pub yres_virtual: u32,
    pub bits_per_pixel: u32,
    pub red: FBBitField,
    pub green: FBBitField,
    pub blue: FBBitField,
    pub transp: FBBitField,
}
#[derive(Copy, Clone, Default)]
pub struct FBBitField {
    pub offset: u32,
    pub length: u32,
}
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
