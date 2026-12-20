use crate::types::*;
use crate::src::doomgeneric_headless::{DG_DrawFrame, DG_SetWindowTitle};
use crate::src::i_input::{I_GetEvent};
use crate::src::i_system::{I_Error};
use crate::src::m_argv::{M_CheckParmWithArgs};
use crate::src::z_zone::{Z_Free, Z_Malloc};
use crate::src::game::GAME;
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
}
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
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn cmap_to_rgb565(
    mut out: *mut uint16_t,
    mut in_0: *mut uint8_t,
    mut in_pixels: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut c: color = color { b_g_r_a: [0; 4] };
    let mut r: uint16_t = 0;
    let mut g: uint16_t = 0;
    let mut b: uint16_t = 0;
    i = 0 as ::core::ffi::c_int;
    while i < in_pixels {
        c = GAME.i_video.colors[*in_0 as usize];
        r = (((c.r() as ::core::ffi::c_int >> 3 as ::core::ffi::c_int) as uint16_t
            as ::core::ffi::c_int)
            << 11 as ::core::ffi::c_int) as uint16_t;
        g = (((c.g() as ::core::ffi::c_int >> 2 as ::core::ffi::c_int) as uint16_t
            as ::core::ffi::c_int)
            << 5 as ::core::ffi::c_int) as uint16_t;
        b = (((c.b() as ::core::ffi::c_int >> 3 as ::core::ffi::c_int) as uint16_t
            as ::core::ffi::c_int)
            << 0 as ::core::ffi::c_int) as uint16_t;
        *out = (r as ::core::ffi::c_int | g as ::core::ffi::c_int | b as ::core::ffi::c_int)
            as uint16_t;
        in_0 = in_0.offset(1);
        j = 0 as ::core::ffi::c_int;
        while j < GAME.i_video.fb_scaling {
            out = out.offset(1);
            j += 1;
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn cmap_to_fb(
    mut out: *mut uint8_t,
    mut in_0: *mut uint8_t,
    mut in_pixels: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut c: color = color { b_g_r_a: [0; 4] };
    let mut pix: uint32_t = 0;
    i = 0 as ::core::ffi::c_int;
    while i < in_pixels {
        c = GAME.i_video.colors[*in_0 as usize];
        if GAME.i_video.s_Fb.bits_per_pixel == 16 as uint32_t {
            let mut p: uint16_t = ((c.r() as ::core::ffi::c_int & 0xf8 as ::core::ffi::c_int)
                << 8 as ::core::ffi::c_int
                | (c.g() as ::core::ffi::c_int & 0xfc as ::core::ffi::c_int)
                    << 3 as ::core::ffi::c_int
                | c.b() as ::core::ffi::c_int >> 3 as ::core::ffi::c_int)
                as uint16_t;
            k = 0 as ::core::ffi::c_int;
            while k < GAME.i_video.fb_scaling {
                *(out as *mut uint16_t) = p;
                out = out.offset(2 as ::core::ffi::c_int as isize);
                k += 1;
            }
        } else if GAME.i_video.s_Fb.bits_per_pixel == 32 as uint32_t {
            pix = ((c.r() as ::core::ffi::c_int) << GAME.i_video.s_Fb.red.offset
                | (c.g() as ::core::ffi::c_int) << GAME.i_video.s_Fb.green.offset
                | (c.b() as ::core::ffi::c_int) << GAME.i_video.s_Fb.blue.offset) as uint32_t;
            k = 0 as ::core::ffi::c_int;
            while k < GAME.i_video.fb_scaling {
                *(out as *mut uint32_t) = pix;
                out = out.offset(4 as ::core::ffi::c_int as isize);
                k += 1;
            }
        } else {
            I_Error(
                b"No idea how to convert %d bpp pixels\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                GAME.i_video.s_Fb.bits_per_pixel,
            );
        }
        in_0 = in_0.offset(1);
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn I_InitGraphics() {
    let mut i: ::core::ffi::c_int = 0;
    let mut gfxmodeparm: ::core::ffi::c_int = 0;
    let mut mode: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    memset(
        &raw mut GAME.i_video.s_Fb as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<FB_ScreenInfo>() as size_t,
    );
    GAME.i_video.s_Fb.xres = DOOMGENERIC_RESX as uint32_t;
    GAME.i_video.s_Fb.yres = DOOMGENERIC_RESY as uint32_t;
    GAME.i_video.s_Fb.xres_virtual = GAME.i_video.s_Fb.xres;
    GAME.i_video.s_Fb.yres_virtual = GAME.i_video.s_Fb.yres;
    gfxmodeparm = M_CheckParmWithArgs(&mut GAME, 
        b"-gfxmode\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    );
    if gfxmodeparm != 0 {
        mode = *GAME.m_argv.myargv.offset((gfxmodeparm + 1 as ::core::ffi::c_int) as isize);
    } else {
        mode = b"rgba8888\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    }
    if strcmp(
        mode,
        b"rgba8888\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        GAME.i_video.s_Fb.bits_per_pixel = 32 as uint32_t;
        GAME.i_video.s_Fb.blue.length = 8 as uint32_t;
        GAME.i_video.s_Fb.green.length = 8 as uint32_t;
        GAME.i_video.s_Fb.red.length = 8 as uint32_t;
        GAME.i_video.s_Fb.transp.length = 8 as uint32_t;
        GAME.i_video.s_Fb.blue.offset = 0 as uint32_t;
        GAME.i_video.s_Fb.green.offset = 8 as uint32_t;
        GAME.i_video.s_Fb.red.offset = 16 as uint32_t;
        GAME.i_video.s_Fb.transp.offset = 24 as uint32_t;
    } else if strcmp(mode, b"rgb565\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        GAME.i_video.s_Fb.bits_per_pixel = 16 as uint32_t;
        GAME.i_video.s_Fb.blue.length = 5 as uint32_t;
        GAME.i_video.s_Fb.green.length = 6 as uint32_t;
        GAME.i_video.s_Fb.red.length = 5 as uint32_t;
        GAME.i_video.s_Fb.transp.length = 0 as uint32_t;
        GAME.i_video.s_Fb.blue.offset = 11 as uint32_t;
        GAME.i_video.s_Fb.green.offset = 5 as uint32_t;
        GAME.i_video.s_Fb.red.offset = 0 as uint32_t;
        GAME.i_video.s_Fb.transp.offset = 16 as uint32_t;
    } else {
        I_Error(
            b"Unknown gfxmode value: %s\n\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            mode,
        );
    }
    printf(
        b"I_InitGraphics: framebuffer: x_res: %d, y_res: %d, x_virtual: %d, y_virtual: %d, bpp: %d\n\0"
            as *const u8 as *const ::core::ffi::c_char,
        GAME.i_video.s_Fb.xres,
        GAME.i_video.s_Fb.yres,
        GAME.i_video.s_Fb.xres_virtual,
        GAME.i_video.s_Fb.yres_virtual,
        GAME.i_video.s_Fb.bits_per_pixel,
    );
    printf(
        b"I_InitGraphics: framebuffer: RGBA: %d%d%d%d, red_off: %d, green_off: %d, blue_off: %d, transp_off: %d\n\0"
            as *const u8 as *const ::core::ffi::c_char,
        GAME.i_video.s_Fb.red.length,
        GAME.i_video.s_Fb.green.length,
        GAME.i_video.s_Fb.blue.length,
        GAME.i_video.s_Fb.transp.length,
        GAME.i_video.s_Fb.red.offset,
        GAME.i_video.s_Fb.green.offset,
        GAME.i_video.s_Fb.blue.offset,
        GAME.i_video.s_Fb.transp.offset,
    );
    printf(
        b"I_InitGraphics: DOOM screen size: w x h: %d x %d\n\0" as *const u8
            as *const ::core::ffi::c_char,
        SCREENWIDTH,
        SCREENHEIGHT,
    );
    i = M_CheckParmWithArgs(&mut GAME, 
        b"-scaling\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    );
    if i > 0 as ::core::ffi::c_int {
        i = atoi(*GAME.m_argv.myargv.offset((i + 1 as ::core::ffi::c_int) as isize));
        GAME.i_video.fb_scaling = i;
        printf(
            b"I_InitGraphics: Scaling factor: %d\n\0" as *const u8 as *const ::core::ffi::c_char,
            GAME.i_video.fb_scaling,
        );
    } else {
        GAME.i_video.fb_scaling = GAME.i_video.s_Fb.xres.wrapping_div(SCREENWIDTH as uint32_t) as ::core::ffi::c_int;
        if GAME.i_video.s_Fb.yres.wrapping_div(SCREENHEIGHT as uint32_t) < GAME.i_video.fb_scaling as uint32_t {
            GAME.i_video.fb_scaling = GAME.i_video.s_Fb.yres.wrapping_div(SCREENHEIGHT as uint32_t) as ::core::ffi::c_int;
        }
        printf(
            b"I_InitGraphics: Auto-scaling factor: %d\n\0" as *const u8
                as *const ::core::ffi::c_char,
            GAME.i_video.fb_scaling,
        );
    }
    GAME.i_video.I_VideoBuffer = Z_Malloc(&mut GAME, 
        SCREENWIDTH * SCREENHEIGHT,
        PU_STATIC as ::core::ffi::c_int,
        NULL,
    ) as *mut byte;
    GAME.i_video.screenvisible = true_0 as boolean;
    extern "C" {
        #[link_name = "I_InitInput"]
        fn I_InitInput_0();
    }
    I_InitInput_0();
}
#[no_mangle]
pub unsafe extern "C" fn I_ShutdownGraphics() {
    Z_Free(GAME.alias(), GAME.i_video.I_VideoBuffer as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn I_StartFrame() {}
#[no_mangle]
pub unsafe extern "C" fn I_StartTic() {
    I_GetEvent();
}
#[no_mangle]
pub unsafe extern "C" fn I_UpdateNoBlit() {}
#[no_mangle]
pub unsafe extern "C" fn I_FinishUpdate() {
    let mut y: ::core::ffi::c_int = 0;
    let mut x_offset: ::core::ffi::c_int = 0;
    let mut y_offset: ::core::ffi::c_int = 0;
    let mut x_offset_end: ::core::ffi::c_int = 0;
    let mut line_in: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    let mut line_out: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    y_offset = GAME.i_video.s_Fb
        .yres
        .wrapping_sub((SCREENHEIGHT * GAME.i_video.fb_scaling) as uint32_t)
        .wrapping_mul(GAME.i_video.s_Fb.bits_per_pixel)
        .wrapping_div(8 as uint32_t)
        .wrapping_div(2 as uint32_t) as ::core::ffi::c_int;
    x_offset = GAME.i_video.s_Fb
        .xres
        .wrapping_sub((SCREENWIDTH * GAME.i_video.fb_scaling) as uint32_t)
        .wrapping_mul(GAME.i_video.s_Fb.bits_per_pixel)
        .wrapping_div(8 as uint32_t)
        .wrapping_div(2 as uint32_t) as ::core::ffi::c_int;
    x_offset_end = GAME.i_video.s_Fb
        .xres
        .wrapping_sub((SCREENWIDTH * GAME.i_video.fb_scaling) as uint32_t)
        .wrapping_mul(GAME.i_video.s_Fb.bits_per_pixel)
        .wrapping_div(8 as uint32_t)
        .wrapping_sub(x_offset as uint32_t) as ::core::ffi::c_int;
    line_in = GAME.i_video.I_VideoBuffer as *mut ::core::ffi::c_uchar;
    line_out = GAME.doomgeneric.DG_ScreenBuffer as *mut ::core::ffi::c_uchar;
    y = SCREENHEIGHT;
    loop {
        let fresh3 = y;
        y = y - 1;
        if !(fresh3 != 0) {
            break;
        }
        let mut i: ::core::ffi::c_int = 0;
        i = 0 as ::core::ffi::c_int;
        while i < GAME.i_video.fb_scaling {
            line_out = line_out.offset(x_offset as isize);
            cmap_to_fb(
                line_out as *mut ::core::ffi::c_void as *mut uint8_t,
                line_in as *mut ::core::ffi::c_void as *mut uint8_t,
                SCREENWIDTH,
            );
            line_out = line_out.offset(
                ((SCREENWIDTH * GAME.i_video.fb_scaling) as uint32_t)
                    .wrapping_mul(GAME.i_video.s_Fb.bits_per_pixel.wrapping_div(8 as uint32_t))
                    .wrapping_add(x_offset_end as uint32_t) as isize,
            );
            i += 1;
        }
        line_in = line_in.offset(SCREENWIDTH as isize);
    }
    DG_DrawFrame();
}
#[no_mangle]
pub unsafe extern "C" fn I_ReadScreen(mut scr: *mut byte) {
    memcpy(
        scr as *mut ::core::ffi::c_void,
        GAME.i_video.I_VideoBuffer as *const ::core::ffi::c_void,
        (SCREENWIDTH * SCREENHEIGHT) as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn I_SetPalette(mut palette: *mut byte) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < 256 as ::core::ffi::c_int {
        GAME.i_video.colors[i as usize].set_a(0 as uint32_t as uint32_t);
        let mut rhs = {
            let fresh0 = palette;
            palette = palette.offset(1);
            GAME.tables.gammatable[GAME.i_video.usegamma as usize][*fresh0 as usize] as uint32_t
        } as uint32_t;
        GAME.i_video.colors[i as usize].set_r(rhs);
        let mut rhs_0 = {
            let fresh1 = palette;
            palette = palette.offset(1);
            GAME.tables.gammatable[GAME.i_video.usegamma as usize][*fresh1 as usize] as uint32_t
        } as uint32_t;
        GAME.i_video.colors[i as usize].set_g(rhs_0);
        let mut rhs_1 = {
            let fresh2 = palette;
            palette = palette.offset(1);
            GAME.tables.gammatable[GAME.i_video.usegamma as usize][*fresh2 as usize] as uint32_t
        } as uint32_t;
        GAME.i_video.colors[i as usize].set_b(rhs_1);
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn I_GetPaletteIndex(
    mut r: ::core::ffi::c_int,
    mut g: ::core::ffi::c_int,
    mut b: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut best: ::core::ffi::c_int = 0;
    let mut best_diff: ::core::ffi::c_int = 0;
    let mut diff: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut color: col_t = col_t { r: 0, g: 0, b: 0 };
    printf(b"I_GetPaletteIndex\n\0" as *const u8 as *const ::core::ffi::c_char);
    best = 0 as ::core::ffi::c_int;
    best_diff = INT_MAX;
    i = 0 as ::core::ffi::c_int;
    while i < 256 as ::core::ffi::c_int {
        color.r = ((0xf800 as ::core::ffi::c_int
            & GAME.i_video.rgb565_palette[i as usize] as ::core::ffi::c_int)
            >> 11 as ::core::ffi::c_int) as byte;
        color.g = ((0x7e0 as ::core::ffi::c_int & GAME.i_video.rgb565_palette[i as usize] as ::core::ffi::c_int)
            >> 5 as ::core::ffi::c_int) as byte;
        color.b =
            (0x1f as ::core::ffi::c_int & GAME.i_video.rgb565_palette[i as usize] as ::core::ffi::c_int) as byte;
        diff = (r - color.r as ::core::ffi::c_int) * (r - color.r as ::core::ffi::c_int)
            + (g - color.g as ::core::ffi::c_int) * (g - color.g as ::core::ffi::c_int)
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
#[no_mangle]
pub unsafe extern "C" fn I_BeginRead() {}
#[no_mangle]
pub unsafe extern "C" fn I_EndRead() {}
#[no_mangle]
pub unsafe extern "C" fn I_SetWindowTitle(mut title: *mut ::core::ffi::c_char) {
    DG_SetWindowTitle(title);
}
#[no_mangle]
pub unsafe extern "C" fn I_GraphicsCheckCommandLine() {}
#[no_mangle]
pub unsafe extern "C" fn I_SetGrabMouseCallback(mut func: grabmouse_callback_t) {}
#[no_mangle]
pub unsafe extern "C" fn I_EnableLoadingDisk() {}
#[no_mangle]
pub unsafe extern "C" fn I_BindVideoVariables() {}
#[no_mangle]
pub unsafe extern "C" fn I_DisplayFPSDots(mut dots_on: boolean) {}
#[no_mangle]
pub unsafe extern "C" fn I_CheckIsScreensaver() {}

pub struct IVideoState {
    pub s_Fb: FB_ScreenInfo,
    pub fb_scaling: ::core::ffi::c_int,
    pub usemouse: ::core::ffi::c_int,
    pub colors: [color; 256],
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
