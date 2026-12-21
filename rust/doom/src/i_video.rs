use crate::types::*;
use crate::src::doomgeneric_headless::{DG_DrawFrame, DG_SetWindowTitle};
use crate::src::i_input::{I_GetEvent};
use crate::src::i_system::{I_Error};
use crate::src::m_argv::{M_CheckParmWithArgs};
use crate::src::z_zone::{Z_Free, Z_Malloc};
use crate::src::game::GameState;
impl color {
    pub fn b(&self) -> uint32_t {
        self.b_g_r_a[0] as uint32_t
    }
    pub fn g(&self) -> uint32_t {
        self.b_g_r_a[1] as uint32_t
    }
    pub fn r(&self) -> uint32_t {
        self.b_g_r_a[2] as uint32_t
    }
    pub fn set_b(&mut self, v: uint32_t) {
        self.b_g_r_a[0] = v as u8;
    }
    pub fn set_g(&mut self, v: uint32_t) {
        self.b_g_r_a[1] = v as u8;
    }
    pub fn set_r(&mut self, v: uint32_t) {
        self.b_g_r_a[2] = v as u8;
    }
    pub fn set_a(&mut self, v: uint32_t) {
        self.b_g_r_a[3] = v as u8;
    }
}
/// Converts `inp` palette indices to framebuffer pixels (each repeated `fb_scaling` times) into `out`;
/// returns the number of bytes written.
pub fn cmap_to_fb(g: &GameState, out: &mut [u8], inp: &[u8]) -> usize {
    let mut at = 0usize;
    for &px in inp {
        let c = g.i_video.colors[px as usize];
        if g.i_video.s_Fb.bits_per_pixel == 16 as uint32_t {
            let p: uint16_t = (((c.r() as ::core::ffi::c_int & 0xf8) << 8) | ((c.g() as ::core::ffi::c_int & 0xfc) << 3) | (c.b() as ::core::ffi::c_int >> 3)) as uint16_t;
            for _ in 0..g.i_video.fb_scaling {
                out[at..at + 2].copy_from_slice(&p.to_ne_bytes());
                at += 2;
            }
        } else {
            let pix: uint32_t = (((c.r() as ::core::ffi::c_int) << g.i_video.s_Fb.red.offset)
                | ((c.g() as ::core::ffi::c_int) << g.i_video.s_Fb.green.offset)
                | ((c.b() as ::core::ffi::c_int) << g.i_video.s_Fb.blue.offset)) as uint32_t;
            for _ in 0..g.i_video.fb_scaling {
                out[at..at + 4].copy_from_slice(&pix.to_ne_bytes());
                at += 4;
            }
        }
    }
    at
}
pub fn I_InitGraphics(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    let mut gfxmodeparm: ::core::ffi::c_int = 0;
    let mode: String;
    g.i_video.s_Fb = FB_ScreenInfo::default();
    g.i_video.s_Fb.xres = DOOMGENERIC_RESX as uint32_t;
    g.i_video.s_Fb.yres = DOOMGENERIC_RESY as uint32_t;
    g.i_video.s_Fb.xres_virtual = g.i_video.s_Fb.xres;
    g.i_video.s_Fb.yres_virtual = g.i_video.s_Fb.yres;
    gfxmodeparm = M_CheckParmWithArgs(g, "-gfxmode", 1 as ::core::ffi::c_int);
    if gfxmodeparm != 0 {
        mode = g.m_argv.args[(gfxmodeparm + 1) as usize].clone();
    } else {
        mode = String::from("rgba8888");
    }
    if mode == "rgba8888" {
        g.i_video.s_Fb.bits_per_pixel = 32 as uint32_t;
        g.i_video.s_Fb.blue.length = 8 as uint32_t;
        g.i_video.s_Fb.green.length = 8 as uint32_t;
        g.i_video.s_Fb.red.length = 8 as uint32_t;
        g.i_video.s_Fb.transp.length = 8 as uint32_t;
        g.i_video.s_Fb.blue.offset = 0 as uint32_t;
        g.i_video.s_Fb.green.offset = 8 as uint32_t;
        g.i_video.s_Fb.red.offset = 16 as uint32_t;
        g.i_video.s_Fb.transp.offset = 24 as uint32_t;
    } else if mode == "rgb565" {
        g.i_video.s_Fb.bits_per_pixel = 16 as uint32_t;
        g.i_video.s_Fb.blue.length = 5 as uint32_t;
        g.i_video.s_Fb.green.length = 6 as uint32_t;
        g.i_video.s_Fb.red.length = 5 as uint32_t;
        g.i_video.s_Fb.transp.length = 0 as uint32_t;
        g.i_video.s_Fb.blue.offset = 11 as uint32_t;
        g.i_video.s_Fb.green.offset = 5 as uint32_t;
        g.i_video.s_Fb.red.offset = 0 as uint32_t;
        g.i_video.s_Fb.transp.offset = 16 as uint32_t;
    } else {
        I_Error(g, &::std::format!("Unknown gfxmode value: {}\n", mode));
    }
    ::std::print!("I_InitGraphics: framebuffer: x_res: {}, y_res: {}, x_virtual: {}, y_virtual: {}, bpp: {}\n", g.i_video.s_Fb.xres, g.i_video.s_Fb.yres, g.i_video.s_Fb.xres_virtual, g.i_video.s_Fb.yres_virtual, g.i_video.s_Fb.bits_per_pixel);
    ::std::print!("I_InitGraphics: framebuffer: RGBA: {}{}{}{}, red_off: {}, green_off: {}, blue_off: {}, transp_off: {}\n", g.i_video.s_Fb.red.length, g.i_video.s_Fb.green.length, g.i_video.s_Fb.blue.length, g.i_video.s_Fb.transp.length, g.i_video.s_Fb.red.offset, g.i_video.s_Fb.green.offset, g.i_video.s_Fb.blue.offset, g.i_video.s_Fb.transp.offset);
    ::std::print!("I_InitGraphics: DOOM screen size: w x h: {} x {}\n", SCREENWIDTH, SCREENHEIGHT);
    i = M_CheckParmWithArgs(g, "-scaling", 1 as ::core::ffi::c_int);
    if i > 0 as ::core::ffi::c_int {
        i = crate::src::cstr::atoi_str(&g.m_argv.args[(i + 1 as ::core::ffi::c_int) as usize]);
        g.i_video.fb_scaling = i;
        ::std::print!("I_InitGraphics: Scaling factor: {}\n", g.i_video.fb_scaling);
    } else {
        g.i_video.fb_scaling = g.i_video.s_Fb.xres.wrapping_div(SCREENWIDTH as uint32_t) as ::core::ffi::c_int;
        if g.i_video.s_Fb.yres.wrapping_div(SCREENHEIGHT as uint32_t) < g.i_video.fb_scaling as uint32_t {
            g.i_video.fb_scaling = g.i_video.s_Fb.yres.wrapping_div(SCREENHEIGHT as uint32_t) as ::core::ffi::c_int;
        }
        ::std::print!("I_InitGraphics: Auto-scaling factor: {}\n", g.i_video.fb_scaling);
    }
    g.i_video.video = vec![0u8; (SCREENWIDTH * SCREENHEIGHT) as usize];
    // legacy raw view of the same buffer for code that has not been converted yet
    // (the Vec is never resized, so the pointer stays valid)
    g.i_video.I_VideoBuffer = g.i_video.video.as_mut_ptr();
    g.i_video.screenvisible = true_0 as boolean;
    crate::src::i_input::I_InitInput();
}
pub fn I_StartFrame() {}
pub fn I_StartTic(g: &mut GameState) {
    I_GetEvent(g);
}
pub fn I_UpdateNoBlit() {}
pub unsafe fn I_FinishUpdate(g: &mut GameState) {
    let bpp = g.i_video.s_Fb.bits_per_pixel;
    if bpp != 16 && bpp != 32 {
        I_Error(g, &::std::format!("No idea how to convert {} bpp pixels", bpp));
    }
    let x_offset = g.i_video.s_Fb
        .xres
        .wrapping_sub((SCREENWIDTH * g.i_video.fb_scaling) as uint32_t)
        .wrapping_mul(bpp)
        .wrapping_div(8 as uint32_t)
        .wrapping_div(2 as uint32_t) as usize;
    let x_offset_end = g.i_video.s_Fb
        .xres
        .wrapping_sub((SCREENWIDTH * g.i_video.fb_scaling) as uint32_t)
        .wrapping_mul(bpp)
        .wrapping_div(8 as uint32_t)
        .wrapping_sub(x_offset as uint32_t) as usize;
    // the frame buffer as bytes (pixels not covered by the scaled picture keep their old value)
    let mut out: Vec<u8> = g.doomgeneric.DG_ScreenBuffer.iter().flat_map(|p| p.to_ne_bytes()).collect();
    let mut pos = 0usize;
    for y in 0..SCREENHEIGHT as usize {
        let line = &g.i_video.video[y * SCREENWIDTH as usize..(y + 1) * SCREENWIDTH as usize];
        for _ in 0..g.i_video.fb_scaling {
            pos += x_offset;
            cmap_to_fb(g, &mut out[pos..], line);
            pos += ((SCREENWIDTH * g.i_video.fb_scaling) as uint32_t).wrapping_mul(bpp / 8) as usize + x_offset_end;
        }
    }
    for (p, c) in g.doomgeneric.DG_ScreenBuffer.iter_mut().zip(out.chunks_exact(4)) {
        *p = pixel_t::from_ne_bytes([c[0], c[1], c[2], c[3]]);
    }
    DG_DrawFrame(g);
}
/// `palette` holds 256 RGB triples.
pub fn I_SetPaletteBytes(g: &mut GameState, palette: &[u8]) {
    for i in 0..256usize {
        let gamma = &g.tables.gammatable[g.i_video.usegamma as usize];
        let (r, gr, b) = (gamma[palette[i * 3] as usize] as uint32_t, gamma[palette[i * 3 + 1] as usize] as uint32_t, gamma[palette[i * 3 + 2] as usize] as uint32_t);
        let c = &mut g.i_video.colors[i];
        c.set_a(0);
        c.set_r(r);
        c.set_g(gr);
        c.set_b(b);
    }
}
/// Legacy raw-pointer entry (callers not converted yet).
pub unsafe fn I_SetPalette(g: &mut GameState, palette: *mut byte) {
    let p = ::core::slice::from_raw_parts(palette as *const u8, 768).to_vec();
    I_SetPaletteBytes(g, &p);
}
pub fn I_GetPaletteIndex(
    g: &mut GameState,
    mut r: ::core::ffi::c_int,
    mut gl: ::core::ffi::c_int,
    mut b: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut best: ::core::ffi::c_int = 0;
    let mut best_diff: ::core::ffi::c_int = 0;
    let mut diff: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut color: col_t = col_t { r: 0, g: 0, b: 0 };
    ::std::print!("I_GetPaletteIndex\n");
    best = 0 as ::core::ffi::c_int;
    best_diff = INT_MAX;
    i = 0 as ::core::ffi::c_int;
    while i < 256 as ::core::ffi::c_int {
        color.r = ((0xf800 as ::core::ffi::c_int
            & g.i_video.rgb565_palette[i as usize] as ::core::ffi::c_int)
            >> 11 as ::core::ffi::c_int) as byte;
        color.g = ((0x7e0 as ::core::ffi::c_int & g.i_video.rgb565_palette[i as usize] as ::core::ffi::c_int)
            >> 5 as ::core::ffi::c_int) as byte;
        color.b =
            (0x1f as ::core::ffi::c_int & g.i_video.rgb565_palette[i as usize] as ::core::ffi::c_int) as byte;
        diff = (r - color.r as ::core::ffi::c_int) * (r - color.r as ::core::ffi::c_int)
            + (gl - color.g as ::core::ffi::c_int) * (gl - color.g as ::core::ffi::c_int)
            + (b - color.b as ::core::ffi::c_int) * (b - color.b as ::core::ffi::c_int);
        if diff < best_diff {
            best = i;
            best_diff = diff;
        }
        if diff == 0 as ::core::ffi::c_int {
            break;
        }
        i += 1;
    }
    return best;
}
pub fn I_BeginRead() {}
pub fn I_EndRead() {}
pub fn I_SetWindowTitle(title: &str) {
    DG_SetWindowTitle(title);
}
pub fn I_GraphicsCheckCommandLine() {}
pub fn I_SetGrabMouseCallback(mut func: grabmouse_callback_t) {}
pub fn I_EnableLoadingDisk() {}
pub fn I_DisplayFPSDots(mut dots_on: boolean) {}
pub fn I_CheckIsScreensaver() {}

pub struct IVideoState {
    pub s_Fb: FB_ScreenInfo,
    pub fb_scaling: ::core::ffi::c_int,
    pub usemouse: ::core::ffi::c_int,
    pub colors: [color; 256],
    pub video: Vec<u8>,
    pub I_VideoBuffer: *mut byte,
    pub screensaver_mode: boolean,
    pub screenvisible: boolean,
    pub mouse_acceleration: ::core::ffi::c_float,
    pub mouse_threshold: ::core::ffi::c_int,
    pub usegamma: ::core::ffi::c_int,
    pub rgb565_palette: [uint16_t; 256],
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
            fb_scaling: 1 as ::core::ffi::c_int,
            usemouse: 0 as ::core::ffi::c_int,
            colors: [color { b_g_r_a: [0; 4] }; 256],
            video: Vec::new(),
            I_VideoBuffer: ::core::ptr::null::<byte>() as *mut byte,
            screensaver_mode: false_0 as boolean,
            screenvisible: 0,
            mouse_acceleration: 2.0f32,
            mouse_threshold: 10 as ::core::ffi::c_int,
            usegamma: 0 as ::core::ffi::c_int,
            rgb565_palette: [0; 256],
        }
    }
}
