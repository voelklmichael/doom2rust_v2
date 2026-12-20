use crate::types::*;
use crate::src::d_loop::{D_GetMakeTic};
use crate::src::d_main::{doomgeneric_Tick};
use crate::src::doomgeneric::{doomgeneric_Create};
use crate::src::oracle_state::{Oracle_StateHash};
use crate::src::game::GameState;
extern "C" {
    static mut stderr: *mut FILE;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn sscanf(
        __s: *const ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn fputc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn fgets(
        __s: *mut ::core::ffi::c_char,
        __n: ::core::ffi::c_int,
        __stream: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn perror(__s: *const ::core::ffi::c_char);
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn getenv(__name: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
}
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
pub const KEY_ENTER: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const KEY_BACKSPACE: ::core::ffi::c_int = 0x7f as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn DG_Init() {}
unsafe extern "C" fn hash_screen(g: &mut GameState) -> uint64_t {
    let mut h: uint64_t = 1469598103934665603 as uint64_t;
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < DOOMGENERIC_RESX * DOOMGENERIC_RESY {
        h ^= *g.doomgeneric.DG_ScreenBuffer.offset(i as isize) as uint64_t;
        h = h.wrapping_mul(1099511628211 as uint64_t);
        i += 1;
    }
    return h;
}
#[no_mangle]
pub unsafe extern "C" fn DG_DrawFrame(g: &mut GameState) {
    g.doomgeneric_headless.s_frames = g.doomgeneric_headless.s_frames.wrapping_add(1);
    if !g.doomgeneric_headless.s_trace.is_null() {
        fprintf(
            g.doomgeneric_headless.s_trace,
            b"%d %016llx %016llx\n\0" as *const u8 as *const ::core::ffi::c_char,
            g.d_loop.gametic,
            hash_screen(g) as ::core::ffi::c_ulonglong,
            Oracle_StateHash(g) as ::core::ffi::c_ulonglong,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn DG_SleepMs(g: &mut GameState, mut ms: uint32_t) {
    g.doomgeneric_headless.s_now_ms = g.doomgeneric_headless.s_now_ms.wrapping_add(ms);
}
#[no_mangle]
pub unsafe extern "C" fn DG_GetTicksMs(g: &mut GameState) -> uint32_t {
    return g.doomgeneric_headless.s_now_ms;
}
unsafe extern "C" fn parse_key(mut name: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    static mut names: [C2RustUnnamed_c8b2ca9f; 28] = [
        C2RustUnnamed_c8b2ca9f {
            name: b"up\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_UPARROW,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"down\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_DOWNARROW,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"left\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_LEFTARROW,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"right\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_RIGHTARROW,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"fire\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_FIRE,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"use\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_USE,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"strafel\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_STRAFE_L,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"strafer\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_STRAFE_R,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"enter\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_ENTER,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"escape\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_ESCAPE,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"tab\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_TAB,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"space\0" as *const u8 as *const ::core::ffi::c_char,
            key: ' ' as i32,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"backspace\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_BACKSPACE,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"shift\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_RSHIFT,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"ctrl\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_RCTRL,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"alt\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_RALT,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"f1\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_F1,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"f2\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_F2,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"f3\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_F3,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"f4\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_F4,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"f5\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_F5,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"f6\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_F6,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"f7\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_F7,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"f8\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_F8,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"f9\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_F9,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"f10\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_F10,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"f11\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_F11,
        },
        C2RustUnnamed_c8b2ca9f {
            name: b"f12\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_F12,
        },
    ];
    let mut i: size_t = 0 as size_t;
    while i
        < (::core::mem::size_of::<[C2RustUnnamed_c8b2ca9f; 28]>() as usize)
            .wrapping_div(::core::mem::size_of::<C2RustUnnamed_c8b2ca9f>() as usize)
    {
        if strcmp(name, names[i as usize].name) == 0 as ::core::ffi::c_int {
            return names[i as usize].key;
        }
        i = i.wrapping_add(1);
    }
    if *name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != 0
        && *name.offset(1 as ::core::ffi::c_int as isize) == 0
    {
        return *name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_uchar
            as ::core::ffi::c_int;
    }
    let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut v: ::core::ffi::c_long = strtol(name, &raw mut end, 0 as ::core::ffi::c_int);
    if *end as ::core::ffi::c_int == 0 as ::core::ffi::c_int
        && v >= 0 as ::core::ffi::c_long
        && v < 256 as ::core::ffi::c_long
    {
        return v as ::core::ffi::c_int;
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn load_pending(g: &mut GameState) {
    let mut line: [::core::ffi::c_char; 256] = [0; 256];
    g.doomgeneric_headless.s_have_pending = 0 as ::core::ffi::c_int;
    while !g.doomgeneric_headless.s_script.is_null()
        && !fgets(
            &raw mut line as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as ::core::ffi::c_int,
            g.doomgeneric_headless.s_script,
        )
        .is_null()
    {
        let mut hash: *mut ::core::ffi::c_char =
            strchr(&raw mut line as *mut ::core::ffi::c_char, '#' as i32);
        if !hash.is_null() {
            *hash = 0 as ::core::ffi::c_char;
        }
        let mut tic: ::core::ffi::c_long = 0;
        let mut dir: [::core::ffi::c_char; 16] = [0; 16];
        let mut key: [::core::ffi::c_char; 64] = [0; 64];
        let mut n: ::core::ffi::c_int = sscanf(
            &raw mut line as *mut ::core::ffi::c_char,
            b"%ld %15s %63s\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut tic,
            &raw mut dir as *mut ::core::ffi::c_char,
            &raw mut key as *mut ::core::ffi::c_char,
        );
        if n == 0 as ::core::ffi::c_int || n == EOF {
            continue;
        }
        let mut k: ::core::ffi::c_int = if n == 3 as ::core::ffi::c_int {
            parse_key(&raw mut key as *mut ::core::ffi::c_char)
        } else {
            -(1 as ::core::ffi::c_int)
        };
        if k < 0 as ::core::ffi::c_int
            || strcmp(
                &raw mut dir as *mut ::core::ffi::c_char,
                b"down\0" as *const u8 as *const ::core::ffi::c_char,
            ) != 0
                && strcmp(
                    &raw mut dir as *mut ::core::ffi::c_char,
                    b"up\0" as *const u8 as *const ::core::ffi::c_char,
                ) != 0
        {
            fprintf(
                stderr,
                b"DG_INPUT: bad line: %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut line as *mut ::core::ffi::c_char,
            );
            exit(1 as ::core::ffi::c_int);
        }
        g.doomgeneric_headless.s_pending_tic = tic;
        g.doomgeneric_headless.s_pending_pressed = (strcmp(
            &raw mut dir as *mut ::core::ffi::c_char,
            b"down\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
        g.doomgeneric_headless.s_pending_key = k as ::core::ffi::c_uchar;
        g.doomgeneric_headless.s_have_pending = 1 as ::core::ffi::c_int;
        return;
    }
}
#[no_mangle]
pub unsafe extern "C" fn DG_GetKey(g: &mut GameState, 
    mut pressed: *mut ::core::ffi::c_int,
    mut key: *mut ::core::ffi::c_uchar,
) -> ::core::ffi::c_int {
    let mut now_tic: ::core::ffi::c_long = D_GetMakeTic(g) as ::core::ffi::c_long;
    if g.doomgeneric_headless.s_have_pending == 0 || g.doomgeneric_headless.s_pending_tic > now_tic {
        return 0 as ::core::ffi::c_int;
    }
    *pressed = g.doomgeneric_headless.s_pending_pressed;
    *key = g.doomgeneric_headless.s_pending_key;
    load_pending(g);
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn DG_SetWindowTitle(mut title: *const ::core::ffi::c_char) {}
unsafe extern "C" fn dump_screen(g: &mut GameState, mut path: *const ::core::ffi::c_char) {
    let mut f: *mut FILE =
        fopen(path, b"wb\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    if f.is_null() {
        perror(path);
        exit(1 as ::core::ffi::c_int);
    }
    fprintf(
        f,
        b"P6\n%d %d\n255\n\0" as *const u8 as *const ::core::ffi::c_char,
        DOOMGENERIC_RESX,
        DOOMGENERIC_RESY,
    );
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < DOOMGENERIC_RESX * DOOMGENERIC_RESY {
        let mut p: pixel_t = *g.doomgeneric.DG_ScreenBuffer.offset(i as isize);
        fputc(
            (p >> 16 as ::core::ffi::c_int & 0xff as pixel_t) as ::core::ffi::c_int,
            f,
        );
        fputc(
            (p >> 8 as ::core::ffi::c_int & 0xff as pixel_t) as ::core::ffi::c_int,
            f,
        );
        fputc((p & 0xff as pixel_t) as ::core::ffi::c_int, f);
        i += 1;
    }
    fclose(f);
}
unsafe fn main_0(
    g: &mut GameState,
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut env: *const ::core::ffi::c_char =
        getenv(b"DG_TICS\0" as *const u8 as *const ::core::ffi::c_char);
    let mut max_tics: ::core::ffi::c_int = if !env.is_null() {
        atoi(env)
    } else {
        350 as ::core::ffi::c_int
    };
    let mut script: *const ::core::ffi::c_char =
        getenv(b"DG_INPUT\0" as *const u8 as *const ::core::ffi::c_char);
    if !script.is_null() {
        g.doomgeneric_headless.s_script = fopen(script, b"r\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
        if g.doomgeneric_headless.s_script.is_null() {
            perror(script);
            return 1 as ::core::ffi::c_int;
        }
        load_pending(g);
    }
    let mut trace: *const ::core::ffi::c_char =
        getenv(b"DG_TRACE\0" as *const u8 as *const ::core::ffi::c_char);
    if !trace.is_null() {
        g.doomgeneric_headless.s_trace = fopen(trace, b"w\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
        if g.doomgeneric_headless.s_trace.is_null() {
            perror(trace);
            return 1 as ::core::ffi::c_int;
        }
    }
    doomgeneric_Create(g, argc, argv);
    while g.d_loop.gametic < max_tics {
        doomgeneric_Tick(g);
    }
    if !g.doomgeneric_headless.s_trace.is_null() {
        fclose(g.doomgeneric_headless.s_trace);
    }
    let mut dump: *const ::core::ffi::c_char =
        getenv(b"DG_DUMP\0" as *const u8 as *const ::core::ffi::c_char);
    if !dump.is_null() {
        dump_screen(g, dump);
    }
    printf(
        b"tics=%d frames=%lu hash=%016llx\n\0" as *const u8 as *const ::core::ffi::c_char,
        g.d_loop.gametic,
        g.doomgeneric_headless.s_frames,
        hash_screen(g) as ::core::ffi::c_ulonglong,
    );
    return 0 as ::core::ffi::c_int;
}
pub fn main() {
    let mut args_strings: Vec<Vec<u8>> = ::std::env::args()
        .map(|arg| {
            ::std::ffi::CString::new(arg)
                .expect("Failed to convert argument into CString.")
                .into_bytes_with_nul()
        })
        .collect();
    let mut args_ptrs: Vec<*mut ::core::ffi::c_char> = args_strings
        .iter_mut()
        .map(|arg| arg.as_mut_ptr() as *mut ::core::ffi::c_char)
        .chain(::core::iter::once(::core::ptr::null_mut()))
        .collect();
    unsafe {
        let state = GameState::new_leaked();
        ::std::process::exit(main_0(
            state,
            (args_ptrs.len() - 1) as ::core::ffi::c_int,
            args_ptrs.as_mut_ptr() as *mut *mut ::core::ffi::c_char,
        ) as i32)
    }
}

pub struct DoomgenericHeadlessState {
    pub s_now_ms: uint32_t,
    pub s_frames: ::core::ffi::c_ulong,
    pub s_trace: *mut FILE,
    pub s_script: *mut FILE,
    pub s_have_pending: ::core::ffi::c_int,
    pub s_pending_tic: ::core::ffi::c_long,
    pub s_pending_pressed: ::core::ffi::c_int,
    pub s_pending_key: ::core::ffi::c_uchar,
}
impl DoomgenericHeadlessState {
    pub const fn new() -> Self {
        Self {
            s_now_ms: 1000 as uint32_t,
            s_frames: 0 as ::core::ffi::c_ulong,
            s_trace: ::core::ptr::null::<FILE>() as *mut FILE,
            s_script: ::core::ptr::null::<FILE>() as *mut FILE,
            s_have_pending: 0 as ::core::ffi::c_int,
            s_pending_tic: 0,
            s_pending_pressed: 0,
            s_pending_key: 0,
        }
    }
}
