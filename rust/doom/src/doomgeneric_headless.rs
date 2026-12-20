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
fn parse_key(name: &str) -> ::core::ffi::c_int {
    const NAMES: [(&str, ::core::ffi::c_int); 28] = [
        ("up", KEY_UPARROW),
        ("down", KEY_DOWNARROW),
        ("left", KEY_LEFTARROW),
        ("right", KEY_RIGHTARROW),
        ("fire", KEY_FIRE),
        ("use", KEY_USE),
        ("strafel", KEY_STRAFE_L),
        ("strafer", KEY_STRAFE_R),
        ("enter", KEY_ENTER),
        ("escape", KEY_ESCAPE),
        ("tab", KEY_TAB),
        ("space", ' ' as i32),
        ("backspace", KEY_BACKSPACE),
        ("shift", KEY_RSHIFT),
        ("ctrl", KEY_RCTRL),
        ("alt", KEY_RALT),
        ("f1", KEY_F1),
        ("f2", KEY_F2),
        ("f3", KEY_F3),
        ("f4", KEY_F4),
        ("f5", KEY_F5),
        ("f6", KEY_F6),
        ("f7", KEY_F7),
        ("f8", KEY_F8),
        ("f9", KEY_F9),
        ("f10", KEY_F10),
        ("f11", KEY_F11),
        ("f12", KEY_F12),
    ];
    for (n, k) in NAMES.iter() {
        if *n == name {
            return *k;
        }
    }
    let b = name.as_bytes();
    if b.len() == 1 {
        return b[0] as ::core::ffi::c_int;
    }
    // strtol(name, &end, 0): optional sign, 0x hex, leading 0 octal, else decimal
    let t = name.strip_prefix('+').unwrap_or(name);
    let v = if let Some(x) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        i64::from_str_radix(x, 16).ok()
    } else if t.len() > 1 && t.starts_with('0') {
        i64::from_str_radix(&t[1..], 8).ok()
    } else {
        t.parse::<i64>().ok()
    };
    match v {
        Some(v) if (0..256).contains(&v) => v as ::core::ffi::c_int,
        _ => -(1 as ::core::ffi::c_int),
    }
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
                parse_key(key)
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
pub fn DG_SetWindowTitle(_title: &str) {}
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
unsafe fn main_0(g: &mut GameState, args: Vec<String>) -> ::core::ffi::c_int {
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
    doomgeneric_Create(g, args);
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
    let args: Vec<String> = ::std::env::args().collect();
    unsafe {
        let state = GameState::new_leaked();
        ::std::process::exit(main_0(state, args) as i32)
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
