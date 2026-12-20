use crate::types::*;
use crate::src::d_loop::{D_GetMakeTic};
use crate::src::d_main::{doomgeneric_Tick};
use crate::src::doomgeneric::{doomgeneric_Create};
use crate::src::oracle_state::{Oracle_StateHash};
use crate::src::game::GameState;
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
    if g.doomgeneric_headless.s_trace.is_some() {
        let tic = g.d_loop.gametic;
        let fh = hash_screen(g) as ::core::ffi::c_ulonglong;
        let sh = Oracle_StateHash(g) as ::core::ffi::c_ulonglong;
        let line = ::std::format!("{} {:016x} {:016x}\n", tic, fh, sh);
        if let Some(t) = g.doomgeneric_headless.s_trace.as_mut() {
            use ::std::io::Write;
            let _ = t.write_all(line.as_bytes());
        }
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
        if crate::src::cstr::strcmp(name, names[i as usize].name) == 0 as ::core::ffi::c_int {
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
    let mut v: ::core::ffi::c_long = crate::src::cstr::strtol(name, &raw mut end, 0 as ::core::ffi::c_int);
    if *end as ::core::ffi::c_int == 0 as ::core::ffi::c_int
        && v >= 0 as ::core::ffi::c_long
        && v < 256 as ::core::ffi::c_long
    {
        return v as ::core::ffi::c_int;
    }
    return -(1 as ::core::ffi::c_int);
}
unsafe extern "C" fn load_pending(g: &mut GameState) {
    use ::std::io::BufRead;
    g.doomgeneric_headless.s_have_pending = 0 as ::core::ffi::c_int;
    loop {
        let mut raw: Vec<u8> = Vec::new();
        match g.doomgeneric_headless.s_script.as_mut() {
            Some(r) => match r.read_until(b'\n', &mut raw) {
                Ok(n) if n > 0 => {}
                _ => break,
            },
            None => break,
        }
        let line_full = raw.clone();
        if let Some(p) = raw.iter().position(|&c| c == b'#') {
            raw.truncate(p);
        }
        let text = String::from_utf8_lossy(&raw).into_owned();
        let mut toks = text.split_ascii_whitespace();
        let tic: ::core::ffi::c_long = match toks.next().and_then(|t| t.parse().ok()) {
            Some(v) => v,
            None => continue,
        };
        let dir: Option<String> = toks.next().map(|t| t.chars().take(15).collect());
        let key: Option<String> = toks.next().map(|t| t.chars().take(63).collect());
        let k: ::core::ffi::c_int = match (&dir, &key) {
            (Some(_), Some(key)) => {
                let mut kb = [0 as ::core::ffi::c_char; 64];
                for (i, c) in key.bytes().enumerate() {
                    kb[i] = c as ::core::ffi::c_char;
                }
                parse_key(kb.as_ptr())
            }
            _ => -(1 as ::core::ffi::c_int),
        };
        let dir_s = dir.as_deref().unwrap_or("");
        if k < 0 as ::core::ffi::c_int || (dir_s != "down" && dir_s != "up") {
            ::std::eprint!("DG_INPUT: bad line: {}\n", String::from_utf8_lossy(&line_full[..line_full.iter().position(|&c| c == b'#').unwrap_or(line_full.len())]));
            ::std::process::exit(1);
        }
        g.doomgeneric_headless.s_pending_tic = tic;
        g.doomgeneric_headless.s_pending_pressed = (dir_s == "down") as ::core::ffi::c_int;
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
unsafe fn dump_screen(g: &mut GameState, path: &::std::path::Path) {
    use ::std::io::Write;
    let mut out: Vec<u8> = ::std::format!("P6\n{} {}\n255\n", DOOMGENERIC_RESX, DOOMGENERIC_RESY).into_bytes();
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < DOOMGENERIC_RESX * DOOMGENERIC_RESY {
        let p: pixel_t = *g.doomgeneric.DG_ScreenBuffer.offset(i as isize);
        out.push((p >> 16 as ::core::ffi::c_int & 0xff as pixel_t) as u8);
        out.push((p >> 8 as ::core::ffi::c_int & 0xff as pixel_t) as u8);
        out.push((p & 0xff as pixel_t) as u8);
        i += 1;
    }
    let res = ::std::fs::File::create(path).and_then(|mut f| f.write_all(&out));
    if let Err(e) = res {
        ::std::eprintln!("{}: {}", path.display(), e);
        ::std::process::exit(1);
    }
}
unsafe fn main_0(
    g: &mut GameState,
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let max_tics: ::core::ffi::c_int = match ::std::env::var("DG_TICS") {
        Ok(v) => crate::src::cstr::atoi(::std::ffi::CString::new(v).unwrap_or_default().as_ptr()),
        Err(_) => 350 as ::core::ffi::c_int,
    };
    if let Some(script) = ::std::env::var_os("DG_INPUT") {
        match ::std::fs::File::open(&script) {
            Ok(f) => g.doomgeneric_headless.s_script = Some(::std::io::BufReader::new(f)),
            Err(e) => {
                ::std::eprintln!("{}: {}", script.to_string_lossy(), e);
                return 1 as ::core::ffi::c_int;
            }
        }
        load_pending(g);
    }
    if let Some(trace) = ::std::env::var_os("DG_TRACE") {
        match ::std::fs::File::create(&trace) {
            Ok(f) => g.doomgeneric_headless.s_trace = Some(::std::io::LineWriter::new(f)),
            Err(e) => {
                ::std::eprintln!("{}: {}", trace.to_string_lossy(), e);
                return 1 as ::core::ffi::c_int;
            }
        }
    }
    doomgeneric_Create(g, argc, argv);
    while g.d_loop.gametic < max_tics {
        doomgeneric_Tick(g);
    }
    g.doomgeneric_headless.s_trace = None;
    if let Some(dump) = ::std::env::var_os("DG_DUMP") {
        dump_screen(g, ::std::path::Path::new(&dump));
    }
    let final_hash = hash_screen(g) as ::core::ffi::c_ulonglong;
    ::std::print!("tics={} frames={} hash={:016x}\n", g.d_loop.gametic, (g.doomgeneric_headless.s_frames) as u64, final_hash);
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
    pub s_trace: Option<::std::io::LineWriter<::std::fs::File>>,
    pub s_script: Option<::std::io::BufReader<::std::fs::File>>,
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
            s_trace: None,
            s_script: None,
            s_have_pending: 0 as ::core::ffi::c_int,
            s_pending_tic: 0,
            s_pending_pressed: 0,
            s_pending_key: 0,
        }
    }
}
