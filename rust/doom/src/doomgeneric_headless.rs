extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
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
    static mut DG_ScreenBuffer: *mut pixel_t;
    fn doomgeneric_Create(argc: ::core::ffi::c_int, argv: *mut *mut ::core::ffi::c_char);
    fn doomgeneric_Tick();
    static mut gametic: ::core::ffi::c_int;
    fn D_GetMakeTic() -> ::core::ffi::c_int;
    fn Oracle_StateHash() -> uint64_t;
}
pub type size_t = usize;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: ::core::ffi::c_int,
    pub _IO_read_ptr: *mut ::core::ffi::c_char,
    pub _IO_read_end: *mut ::core::ffi::c_char,
    pub _IO_read_base: *mut ::core::ffi::c_char,
    pub _IO_write_base: *mut ::core::ffi::c_char,
    pub _IO_write_ptr: *mut ::core::ffi::c_char,
    pub _IO_write_end: *mut ::core::ffi::c_char,
    pub _IO_buf_base: *mut ::core::ffi::c_char,
    pub _IO_buf_end: *mut ::core::ffi::c_char,
    pub _IO_save_base: *mut ::core::ffi::c_char,
    pub _IO_backup_base: *mut ::core::ffi::c_char,
    pub _IO_save_end: *mut ::core::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: ::core::ffi::c_int,
    pub _flags2: ::core::ffi::c_int,
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [::core::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub __pad5: size_t,
    pub _mode: ::core::ffi::c_int,
    pub _unused2: [::core::ffi::c_char; 20],
}
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type pixel_t = uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed {
    pub name: *const ::core::ffi::c_char,
    pub key: ::core::ffi::c_int,
}
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
pub const KEY_RIGHTARROW: ::core::ffi::c_int = 0xae as ::core::ffi::c_int;
pub const KEY_LEFTARROW: ::core::ffi::c_int = 0xac as ::core::ffi::c_int;
pub const KEY_UPARROW: ::core::ffi::c_int = 0xad as ::core::ffi::c_int;
pub const KEY_DOWNARROW: ::core::ffi::c_int = 0xaf as ::core::ffi::c_int;
pub const KEY_STRAFE_L: ::core::ffi::c_int = 0xa0 as ::core::ffi::c_int;
pub const KEY_STRAFE_R: ::core::ffi::c_int = 0xa1 as ::core::ffi::c_int;
pub const KEY_USE: ::core::ffi::c_int = 0xa2 as ::core::ffi::c_int;
pub const KEY_FIRE: ::core::ffi::c_int = 0xa3 as ::core::ffi::c_int;
pub const KEY_ESCAPE: ::core::ffi::c_int = 27 as ::core::ffi::c_int;
pub const KEY_ENTER: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const KEY_TAB: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const KEY_F1: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x3b as ::core::ffi::c_int;
pub const KEY_F2: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x3c as ::core::ffi::c_int;
pub const KEY_F3: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x3d as ::core::ffi::c_int;
pub const KEY_F4: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x3e as ::core::ffi::c_int;
pub const KEY_F5: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x3f as ::core::ffi::c_int;
pub const KEY_F6: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x40 as ::core::ffi::c_int;
pub const KEY_F7: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x41 as ::core::ffi::c_int;
pub const KEY_F8: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x42 as ::core::ffi::c_int;
pub const KEY_F9: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x43 as ::core::ffi::c_int;
pub const KEY_F10: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x44 as ::core::ffi::c_int;
pub const KEY_F11: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x57 as ::core::ffi::c_int;
pub const KEY_F12: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x58 as ::core::ffi::c_int;
pub const KEY_BACKSPACE: ::core::ffi::c_int = 0x7f as ::core::ffi::c_int;
pub const KEY_RSHIFT: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x36 as ::core::ffi::c_int;
pub const KEY_RCTRL: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x1d as ::core::ffi::c_int;
pub const KEY_RALT: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int + 0x38 as ::core::ffi::c_int;
pub const DOOMGENERIC_RESX: ::core::ffi::c_int = 640 as ::core::ffi::c_int;
pub const DOOMGENERIC_RESY: ::core::ffi::c_int = 400 as ::core::ffi::c_int;
static mut s_now_ms: uint32_t = 1000 as uint32_t;
static mut s_frames: ::core::ffi::c_ulong = 0 as ::core::ffi::c_ulong;
#[no_mangle]
pub unsafe extern "C" fn DG_Init() {}
unsafe extern "C" fn hash_screen() -> uint64_t {
    let mut h: uint64_t = 1469598103934665603 as uint64_t;
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < DOOMGENERIC_RESX * DOOMGENERIC_RESY {
        let mut p: pixel_t = *DG_ScreenBuffer.offset(i as isize);
        let mut b: size_t = 0 as size_t;
        while b < ::core::mem::size_of::<pixel_t>() as usize {
            h ^= (p >> (8 as size_t).wrapping_mul(b) & 0xff as pixel_t) as uint64_t;
            h = (h as ::core::ffi::c_ulonglong)
                .wrapping_mul(1099511628211 as ::core::ffi::c_ulonglong) as uint64_t
                as uint64_t;
            b = b.wrapping_add(1);
        }
        i += 1;
    }
    return h;
}
static mut s_trace: *mut FILE = ::core::ptr::null::<FILE>() as *mut FILE;
#[no_mangle]
pub unsafe extern "C" fn DG_DrawFrame() {
    s_frames = s_frames.wrapping_add(1);
    if !s_trace.is_null() {
        fprintf(
            s_trace,
            b"%d %016llx %016llx\n\0" as *const u8 as *const ::core::ffi::c_char,
            gametic,
            hash_screen() as ::core::ffi::c_ulonglong,
            Oracle_StateHash() as ::core::ffi::c_ulonglong,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn DG_SleepMs(mut ms: uint32_t) {
    s_now_ms = s_now_ms.wrapping_add(ms);
}
#[no_mangle]
pub unsafe extern "C" fn DG_GetTicksMs() -> uint32_t {
    return s_now_ms;
}
static mut s_script: *mut FILE = ::core::ptr::null::<FILE>() as *mut FILE;
static mut s_have_pending: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut s_pending_tic: ::core::ffi::c_long = 0;
static mut s_pending_pressed: ::core::ffi::c_int = 0;
static mut s_pending_key: ::core::ffi::c_uchar = 0;
unsafe extern "C" fn parse_key(mut name: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    static mut names: [C2RustUnnamed; 28] = [
        C2RustUnnamed {
            name: b"up\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_UPARROW,
        },
        C2RustUnnamed {
            name: b"down\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_DOWNARROW,
        },
        C2RustUnnamed {
            name: b"left\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_LEFTARROW,
        },
        C2RustUnnamed {
            name: b"right\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_RIGHTARROW,
        },
        C2RustUnnamed {
            name: b"fire\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_FIRE,
        },
        C2RustUnnamed {
            name: b"use\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_USE,
        },
        C2RustUnnamed {
            name: b"strafel\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_STRAFE_L,
        },
        C2RustUnnamed {
            name: b"strafer\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_STRAFE_R,
        },
        C2RustUnnamed {
            name: b"enter\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_ENTER,
        },
        C2RustUnnamed {
            name: b"escape\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_ESCAPE,
        },
        C2RustUnnamed {
            name: b"tab\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_TAB,
        },
        C2RustUnnamed {
            name: b"space\0" as *const u8 as *const ::core::ffi::c_char,
            key: ' ' as i32,
        },
        C2RustUnnamed {
            name: b"backspace\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_BACKSPACE,
        },
        C2RustUnnamed {
            name: b"shift\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_RSHIFT,
        },
        C2RustUnnamed {
            name: b"ctrl\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_RCTRL,
        },
        C2RustUnnamed {
            name: b"alt\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_RALT,
        },
        C2RustUnnamed {
            name: b"f1\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_F1,
        },
        C2RustUnnamed {
            name: b"f2\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_F2,
        },
        C2RustUnnamed {
            name: b"f3\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_F3,
        },
        C2RustUnnamed {
            name: b"f4\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_F4,
        },
        C2RustUnnamed {
            name: b"f5\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_F5,
        },
        C2RustUnnamed {
            name: b"f6\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_F6,
        },
        C2RustUnnamed {
            name: b"f7\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_F7,
        },
        C2RustUnnamed {
            name: b"f8\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_F8,
        },
        C2RustUnnamed {
            name: b"f9\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_F9,
        },
        C2RustUnnamed {
            name: b"f10\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_F10,
        },
        C2RustUnnamed {
            name: b"f11\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_F11,
        },
        C2RustUnnamed {
            name: b"f12\0" as *const u8 as *const ::core::ffi::c_char,
            key: KEY_F12,
        },
    ];
    let mut i: size_t = 0 as size_t;
    while i
        < (::core::mem::size_of::<[C2RustUnnamed; 28]>() as usize)
            .wrapping_div(::core::mem::size_of::<C2RustUnnamed>() as usize)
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
unsafe extern "C" fn load_pending() {
    let mut line: [::core::ffi::c_char; 256] = [0; 256];
    s_have_pending = 0 as ::core::ffi::c_int;
    while !s_script.is_null()
        && !fgets(
            &raw mut line as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as ::core::ffi::c_int,
            s_script,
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
        s_pending_tic = tic;
        s_pending_pressed = (strcmp(
            &raw mut dir as *mut ::core::ffi::c_char,
            b"down\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
        s_pending_key = k as ::core::ffi::c_uchar;
        s_have_pending = 1 as ::core::ffi::c_int;
        return;
    }
}
#[no_mangle]
pub unsafe extern "C" fn DG_GetKey(
    mut pressed: *mut ::core::ffi::c_int,
    mut key: *mut ::core::ffi::c_uchar,
) -> ::core::ffi::c_int {
    let mut now_tic: ::core::ffi::c_long = D_GetMakeTic() as ::core::ffi::c_long;
    if s_have_pending == 0 || s_pending_tic > now_tic {
        return 0 as ::core::ffi::c_int;
    }
    *pressed = s_pending_pressed;
    *key = s_pending_key;
    load_pending();
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn DG_SetWindowTitle(mut title: *const ::core::ffi::c_char) {}
unsafe extern "C" fn dump_screen(mut path: *const ::core::ffi::c_char) {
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
        let mut p: pixel_t = *DG_ScreenBuffer.offset(i as isize);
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
        s_script = fopen(script, b"r\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
        if s_script.is_null() {
            perror(script);
            return 1 as ::core::ffi::c_int;
        }
        load_pending();
    }
    let mut trace: *const ::core::ffi::c_char =
        getenv(b"DG_TRACE\0" as *const u8 as *const ::core::ffi::c_char);
    if !trace.is_null() {
        s_trace = fopen(trace, b"w\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
        if s_trace.is_null() {
            perror(trace);
            return 1 as ::core::ffi::c_int;
        }
    }
    doomgeneric_Create(argc, argv);
    while gametic < max_tics {
        doomgeneric_Tick();
    }
    if !s_trace.is_null() {
        fclose(s_trace);
    }
    let mut dump: *const ::core::ffi::c_char =
        getenv(b"DG_DUMP\0" as *const u8 as *const ::core::ffi::c_char);
    if !dump.is_null() {
        dump_screen(dump);
    }
    printf(
        b"tics=%d frames=%lu hash=%016llx\n\0" as *const u8 as *const ::core::ffi::c_char,
        gametic,
        s_frames,
        hash_screen() as ::core::ffi::c_ulonglong,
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
        ::std::process::exit(main_0(
            (args_ptrs.len() - 1) as ::core::ffi::c_int,
            args_ptrs.as_mut_ptr() as *mut *mut ::core::ffi::c_char,
        ) as i32)
    }
}
