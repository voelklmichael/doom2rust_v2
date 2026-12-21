//! Video backend stub: palette and framebuffer blit (C: i_video.c).
use crate::game::GameState;
use crate::i_input::I_GetEvent;
use crate::i_system::I_Error;
use crate::m_argv::M_CheckParmWithArgs;
#[allow(unused_imports)]
use crate::prelude::*;
use crate::types::*;
impl color {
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
pub fn cmap_to_fb(g: &GameState, out: &mut [u8], inp: &[u8]) -> usize {
    let mut at = 0usize;
    for &px in inp {
        let c = g.i_video.colors[px as usize];
        if g.i_video.s_Fb.bits_per_pixel == 16_u32 {
            let p: u16 = (((c.r() as i32 & 0xf8) << 8)
                | ((c.g() as i32 & 0xfc) << 3)
                | (c.b() as i32 >> 3)) as u16;
            for _ in 0..g.i_video.fb_scaling {
                out[at..at + 2].copy_from_slice(&p.to_ne_bytes());
                at += 2;
            }
        } else {
            let pix: u32 = (((c.r() as i32) << g.i_video.s_Fb.red.offset)
                | ((c.g() as i32) << g.i_video.s_Fb.green.offset)
                | ((c.b() as i32) << g.i_video.s_Fb.blue.offset)) as u32;
            for _ in 0..g.i_video.fb_scaling {
                out[at..at + 4].copy_from_slice(&pix.to_ne_bytes());
                at += 4;
            }
        }
    }
    at
}
pub fn I_InitGraphics(g: &mut GameState) {
    let mut i: i32;

    g.i_video.s_Fb = FB_ScreenInfo::default();
    g.i_video.s_Fb.xres = DOOMGENERIC_RESX as u32;
    g.i_video.s_Fb.yres = DOOMGENERIC_RESY as u32;
    g.i_video.s_Fb.xres_virtual = g.i_video.s_Fb.xres;
    g.i_video.s_Fb.yres_virtual = g.i_video.s_Fb.yres;
    let gfxmodeparm: i32 = M_CheckParmWithArgs(g, "-gfxmode", 1);
    let mode: String = if gfxmodeparm != 0 {
        g.m_argv.args[(gfxmodeparm + 1) as usize].clone()
    } else {
        String::from("rgba8888")
    };
    if mode == "rgba8888" {
        g.i_video.s_Fb.bits_per_pixel = 32_u32;
        g.i_video.s_Fb.blue.length = 8_u32;
        g.i_video.s_Fb.green.length = 8_u32;
        g.i_video.s_Fb.red.length = 8_u32;
        g.i_video.s_Fb.transp.length = 8_u32;
        g.i_video.s_Fb.blue.offset = 0_u32;
        g.i_video.s_Fb.green.offset = 8_u32;
        g.i_video.s_Fb.red.offset = 16_u32;
        g.i_video.s_Fb.transp.offset = 24_u32;
    } else if mode == "rgb565" {
        g.i_video.s_Fb.bits_per_pixel = 16_u32;
        g.i_video.s_Fb.blue.length = 5_u32;
        g.i_video.s_Fb.green.length = 6_u32;
        g.i_video.s_Fb.red.length = 5_u32;
        g.i_video.s_Fb.transp.length = 0_u32;
        g.i_video.s_Fb.blue.offset = 11_u32;
        g.i_video.s_Fb.green.offset = 5_u32;
        g.i_video.s_Fb.red.offset = 0_u32;
        g.i_video.s_Fb.transp.offset = 16_u32;
    } else {
        I_Error(g, &::alloc::format!("Unknown gfxmode value: {}\n", mode));
    }
    host_println!(
        g,
        "I_InitGraphics: framebuffer: x_res: {}, y_res: {}, x_virtual: {}, y_virtual: {}, bpp: {}",
        g.i_video.s_Fb.xres,
        g.i_video.s_Fb.yres,
        g.i_video.s_Fb.xres_virtual,
        g.i_video.s_Fb.yres_virtual,
        g.i_video.s_Fb.bits_per_pixel
    );
    host_println!(g, "I_InitGraphics: framebuffer: RGBA: {}{}{}{}, red_off: {}, green_off: {}, blue_off: {}, transp_off: {}", g.i_video.s_Fb.red.length, g.i_video.s_Fb.green.length, g.i_video.s_Fb.blue.length, g.i_video.s_Fb.transp.length, g.i_video.s_Fb.red.offset, g.i_video.s_Fb.green.offset, g.i_video.s_Fb.blue.offset, g.i_video.s_Fb.transp.offset);
    host_println!(
        g,
        "I_InitGraphics: DOOM screen size: w x h: {} x {}",
        SCREENWIDTH,
        SCREENHEIGHT
    );
    i = M_CheckParmWithArgs(g, "-scaling", 1);
    if i > 0 {
        i = crate::cstr::atoi_str(&g.m_argv.args[(i + 1) as usize]);
        g.i_video.fb_scaling = i;
        host_println!(
            g,
            "I_InitGraphics: Scaling factor: {}",
            g.i_video.fb_scaling
        );
    } else {
        g.i_video.fb_scaling = g.i_video.s_Fb.xres.wrapping_div(SCREENWIDTH as u32) as i32;
        if g.i_video.s_Fb.yres.wrapping_div(SCREENHEIGHT as u32) < g.i_video.fb_scaling as u32 {
            g.i_video.fb_scaling = g.i_video.s_Fb.yres.wrapping_div(SCREENHEIGHT as u32) as i32;
        }
        host_println!(
            g,
            "I_InitGraphics: Auto-scaling factor: {}",
            g.i_video.fb_scaling
        );
    }
    g.i_video.video = vec![0u8; (SCREENWIDTH * SCREENHEIGHT) as usize];
    // legacy raw view of the same buffer for code that has not been converted yet
    // (the Vec is never resized, so the pointer stays valid)
    g.i_video.I_VideoBuffer = g.i_video.video.as_mut_ptr();
    g.i_video.screenvisible = true;
    crate::i_input::I_InitInput();
}
pub fn I_StartFrame() {}
pub fn I_StartTic(g: &mut GameState) {
    I_GetEvent(g);
}
pub fn I_UpdateNoBlit() {}
pub fn I_FinishUpdate(g: &mut GameState) {
    let bpp = g.i_video.s_Fb.bits_per_pixel;
    if bpp != 16 && bpp != 32 {
        I_Error(
            g,
            &::alloc::format!("No idea how to convert {} bpp pixels", bpp),
        );
    }
    let x_offset = g
        .i_video
        .s_Fb
        .xres
        .wrapping_sub((SCREENWIDTH * g.i_video.fb_scaling) as u32)
        .wrapping_mul(bpp)
        .wrapping_div(8_u32)
        .wrapping_div(2_u32) as usize;
    let x_offset_end = g
        .i_video
        .s_Fb
        .xres
        .wrapping_sub((SCREENWIDTH * g.i_video.fb_scaling) as u32)
        .wrapping_mul(bpp)
        .wrapping_div(8_u32)
        .wrapping_sub(x_offset as u32) as usize;
    // the frame buffer as bytes (pixels not covered by the scaled picture keep their old value)
    let mut out: Vec<u8> = g
        .doomgeneric
        .DG_ScreenBuffer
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
        .DG_ScreenBuffer
        .iter_mut()
        .zip(out.as_chunks::<4>().0)
    {
        *p = pixel_t::from_ne_bytes(*c);
    }
    let state_hash = if g.host.wants_state_hash() {
        crate::oracle_state::Oracle_StateHash(g)
    } else {
        0
    };
    let tic = g.d_loop.gametic;
    g.host.present(&crate::host::Frame {
        tic,
        pixels: &g.doomgeneric.DG_ScreenBuffer,
        state_hash,
    });
}
/// `palette` holds 256 RGB triples.
pub fn I_SetPaletteBytes(g: &mut GameState, palette: &[u8]) {
    for i in 0..256usize {
        let gamma = &g.tables.gammatable[g.i_video.usegamma as usize];
        let (r, gr, b) = (
            gamma[palette[i * 3] as usize] as u32,
            gamma[palette[i * 3 + 1] as usize] as u32,
            gamma[palette[i * 3 + 2] as usize] as u32,
        );
        let c = &mut g.i_video.colors[i];
        c.set_a(0);
        c.set_r(r);
        c.set_g(gr);
        c.set_b(b);
    }
}
pub fn I_GetPaletteIndex(g: &mut GameState, r: i32, gl: i32, b: i32) -> i32 {
    let mut best: i32;
    let mut best_diff: i32;
    let mut diff: i32;
    let mut i: i32;
    let mut color: col_t = col_t { r: 0, g: 0, b: 0 };
    host_println!(g, "I_GetPaletteIndex");
    best = 0;
    best_diff = INT_MAX;
    i = 0;
    while i < 256 {
        color.r = ((0xf800_i32 & g.i_video.rgb565_palette[i as usize] as i32) >> 11) as byte;
        color.g = ((0x7e0_i32 & g.i_video.rgb565_palette[i as usize] as i32) >> 5) as byte;
        color.b = (0x1f_i32 & g.i_video.rgb565_palette[i as usize] as i32) as byte;
        diff = (r - color.r as i32) * (r - color.r as i32)
            + (gl - color.g as i32) * (gl - color.g as i32)
            + (b - color.b as i32) * (b - color.b as i32);
        if diff < best_diff {
            best = i;
            best_diff = diff;
        }
        if diff == 0 {
            break;
        }
        i += 1;
    }
    best
}
pub fn I_BeginRead() {}
pub fn I_EndRead() {}
pub fn I_SetWindowTitle(g: &mut GameState, title: &str) {
    g.host.set_title(title);
}
pub fn I_GraphicsCheckCommandLine() {}
pub fn I_SetGrabMouseCallback(_func: grabmouse_callback_t) {}
pub fn I_EnableLoadingDisk() {}
pub fn I_DisplayFPSDots(_dots_on: bool) {}
pub fn I_CheckIsScreensaver() {}

pub struct IVideoState {
    pub s_Fb: FB_ScreenInfo,
    pub fb_scaling: i32,
    pub usemouse: i32,
    pub colors: [color; 256],
    pub video: Vec<u8>,
    pub I_VideoBuffer: *mut byte,
    pub screensaver_mode: bool,
    pub screenvisible: bool,
    pub mouse_acceleration: f32,
    pub mouse_threshold: i32,
    pub usegamma: i32,
    pub rgb565_palette: [u16; 256],
}
impl IVideoState {
    pub const fn new() -> Self {
        Self {
            s_Fb: FB_ScreenInfo {
                xres: 0,
                yres: 0,
                xres_virtual: 0,
                yres_virtual: 0,
                bits_per_pixel: 0,
                red: FB_BitField {
                    offset: 0,
                    length: 0,
                },
                green: FB_BitField {
                    offset: 0,
                    length: 0,
                },
                blue: FB_BitField {
                    offset: 0,
                    length: 0,
                },
                transp: FB_BitField {
                    offset: 0,
                    length: 0,
                },
            },
            fb_scaling: 1,
            usemouse: 0,
            colors: [color { b_g_r_a: [0; 4] }; 256],
            video: Vec::new(),
            I_VideoBuffer: ::core::ptr::null::<byte>() as *mut byte,
            screensaver_mode: false,
            screenvisible: false,
            mouse_acceleration: 2.0f32,
            mouse_threshold: 10,
            usegamma: 0,
            rgb565_palette: [0; 256],
        }
    }
}

impl Default for IVideoState {
    fn default() -> Self {
        Self::new()
    }
}
