//! Headless platform layer: scripted input, frame hashing and state dumps for the oracle (replaces doomgeneric_*.c platform files).
use crate::src::d_loop::D_GetMakeTic;
use crate::src::d_main::doomgeneric_Tick;
use crate::src::doomgeneric::doomgeneric_Create;
use crate::src::game::GameState;
use crate::src::oracle_state::Oracle_StateHash;
use crate::types::*;
pub const KEY_ENTER: i32 = 13;
pub const KEY_BACKSPACE: i32 = 0x7f_i32;
pub fn DG_Init() {}
fn hash_screen(g: &mut GameState) -> u64 {
    let mut h: u64 = 1469598103934665603_u64;
    let mut i: i32 = 0;
    while i < DOOMGENERIC_RESX * DOOMGENERIC_RESY {
        h ^= g.doomgeneric.DG_ScreenBuffer[i as usize] as u64;
        h = h.wrapping_mul(1099511628211_u64);
        i += 1;
    }
    h
}
pub fn DG_DrawFrame(g: &mut GameState) {
    g.doomgeneric_headless.s_frames = g.doomgeneric_headless.s_frames.wrapping_add(1);
    if g.doomgeneric_headless.s_trace.is_some() {
        let tic = g.d_loop.gametic;
        let fh = hash_screen(g);
        let sh = Oracle_StateHash(g);
        let line = ::std::format!("{} {:016x} {:016x}\n", tic, fh, sh);
        if let Some(t) = g.doomgeneric_headless.s_trace.as_mut() {
            use ::std::io::Write;
            let _ = t.write_all(line.as_bytes());
        }
    }
}
pub fn DG_SleepMs(g: &mut GameState, ms: u32) {
    g.doomgeneric_headless.s_now_ms = g.doomgeneric_headless.s_now_ms.wrapping_add(ms);
}
pub fn DG_GetTicksMs(g: &mut GameState) -> u32 {
    g.doomgeneric_headless.s_now_ms
}
fn parse_key(name: &str) -> i32 {
    const NAMES: [(&str, i32); 28] = [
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
        return b[0] as i32;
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
        Some(v) if (0..256).contains(&v) => v as i32,
        _ => -1,
    }
}
fn load_pending(g: &mut GameState) {
    use ::std::io::BufRead;
    g.doomgeneric_headless.s_have_pending = 0;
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
        let tic: i64 = match toks.next().and_then(|t| t.parse().ok()) {
            Some(v) => v,
            None => continue,
        };
        let dir: Option<String> = toks.next().map(|t| t.chars().take(15).collect());
        let key: Option<String> = toks.next().map(|t| t.chars().take(63).collect());
        let k: i32 = match (&dir, &key) {
            (Some(_), Some(key)) => parse_key(key),
            _ => -1,
        };
        let dir_s = dir.as_deref().unwrap_or("");
        if k < 0 || (dir_s != "down" && dir_s != "up") {
            eprintln!(
                "DG_INPUT: bad line: {}",
                String::from_utf8_lossy(
                    &line_full[..line_full
                        .iter()
                        .position(|&c| c == b'#')
                        .unwrap_or(line_full.len())]
                )
            );
            ::std::process::exit(1);
        }
        g.doomgeneric_headless.s_pending_tic = tic;
        g.doomgeneric_headless.s_pending_pressed = (dir_s == "down") as i32;
        g.doomgeneric_headless.s_pending_key = k as u8;
        g.doomgeneric_headless.s_have_pending = 1;
        return;
    }
}
/// Next pending key event `(pressed, key)` that is due, if any.
pub fn DG_GetKey(g: &mut GameState) -> Option<(i32, u8)> {
    let now_tic: i64 = D_GetMakeTic(g) as i64;
    if g.doomgeneric_headless.s_have_pending == 0 || g.doomgeneric_headless.s_pending_tic > now_tic
    {
        return None;
    }
    let r = (
        g.doomgeneric_headless.s_pending_pressed,
        g.doomgeneric_headless.s_pending_key,
    );
    load_pending(g);
    Some(r)
}
pub fn DG_SetWindowTitle(_title: &str) {}
fn dump_screen(g: &mut GameState, path: &::std::path::Path) {
    use ::std::io::Write;
    let mut out: Vec<u8> =
        ::std::format!("P6\n{} {}\n255\n", DOOMGENERIC_RESX, DOOMGENERIC_RESY).into_bytes();
    let mut i: i32 = 0;
    while i < DOOMGENERIC_RESX * DOOMGENERIC_RESY {
        let p: pixel_t = g.doomgeneric.DG_ScreenBuffer[i as usize];
        out.push((p >> 16 & 0xff) as u8);
        out.push((p >> 8 & 0xff) as u8);
        out.push((p & 0xff) as u8);
        i += 1;
    }
    let res = ::std::fs::File::create(path).and_then(|mut f| f.write_all(&out));
    if let Err(e) = res {
        ::std::eprintln!("{}: {}", path.display(), e);
        ::std::process::exit(1);
    }
}
fn main_0(g: &mut GameState, args: Vec<String>) -> i32 {
    let max_tics: i32 = match ::std::env::var("DG_TICS") {
        Ok(v) => crate::src::cstr::atoi_str(&v),
        Err(_) => 350,
    };
    if let Some(script) = ::std::env::var_os("DG_INPUT") {
        match ::std::fs::File::open(&script) {
            Ok(f) => g.doomgeneric_headless.s_script = Some(::std::io::BufReader::new(f)),
            Err(e) => {
                ::std::eprintln!("{}: {}", script.to_string_lossy(), e);
                return 1;
            }
        }
        load_pending(g);
    }
    if let Some(trace) = ::std::env::var_os("DG_TRACE") {
        match ::std::fs::File::create(&trace) {
            Ok(f) => g.doomgeneric_headless.s_trace = Some(::std::io::LineWriter::new(f)),
            Err(e) => {
                ::std::eprintln!("{}: {}", trace.to_string_lossy(), e);
                return 1;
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
    let final_hash = hash_screen(g);
    println!(
        "tics={} frames={} hash={:016x}",
        g.d_loop.gametic,
        { g.doomgeneric_headless.s_frames },
        final_hash
    );
    0
}
pub fn main() {
    let args: Vec<String> = ::std::env::args().collect();
    let state = GameState::new_leaked();
    ::std::process::exit(main_0(state, args))
}

pub struct DoomgenericHeadlessState {
    pub s_now_ms: u32,
    pub s_frames: u64,
    pub s_trace: Option<::std::io::LineWriter<::std::fs::File>>,
    pub s_script: Option<::std::io::BufReader<::std::fs::File>>,
    pub s_have_pending: i32,
    pub s_pending_tic: i64,
    pub s_pending_pressed: i32,
    pub s_pending_key: u8,
}
impl DoomgenericHeadlessState {
    pub const fn new() -> Self {
        Self {
            s_now_ms: 1000_u32,
            s_frames: 0_u64,
            s_trace: None,
            s_script: None,
            s_have_pending: 0,
            s_pending_tic: 0,
            s_pending_pressed: 0,
            s_pending_key: 0,
        }
    }
}

impl Default for DoomgenericHeadlessState {
    fn default() -> Self {
        Self::new()
    }
}
