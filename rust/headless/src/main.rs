//! Headless Doom runner: scripted input, frame hashing and per-frame state hashes for the oracle.
//!
//! Environment: `DG_TICS` tics to run (default 350),
//! `DG_INPUT` key script, `DG_TRACE` per-frame trace file, `DG_DUMP` final frame as PPM,
//! `DG_WARP` start on this Doom II map at once (medium skill), `DG_START_HEALTH` health at that start.
//! `DG_SOUND` trace file of the sound and music commands, `DG_NORENDER` leaves out the 3D view: the trace has 0 for
//! the hash of the picture and is made many times faster. `DG_THIRD` starts in the view of the third person, whose
//! frames only have what is drawn over it; `DG_SWITCH` lets the key V switch to it.
//!
//! At the end it prints the hash of the last frame and, in a level, where the player is.
use doom_engine::host::SoundCmd;
use doom_engine::*;
use doom_engine::{Engine, Frame, Host};
use std::cell::Cell;
use std::io::Write;
use std::rc::Rc;

struct Headless {
    now_ms: u32,
    no_view: bool,
    frames: Rc<Cell<u64>>,
    trace: Option<std::io::LineWriter<std::fs::File>>,
    sound_trace: Option<std::io::LineWriter<std::fs::File>>,
    /// When the sound on each channel ends.
    sfx_end: [u32; 8],
    script: Option<std::io::BufReader<std::fs::File>>,
    have_pending: bool,
    pending_tic: i64,
    pending_pressed: bool,
    pending_key: u8,
}

fn parse_key(name: &str) -> Option<u8> {
    const NAMES: [(&str, u8); 28] = [
        ("up", KEY_UP_ARROW),
        ("down", KEY_DOWN_ARROW),
        ("left", KEY_LEFT_ARROW),
        ("right", KEY_RIGHT_ARROW),
        ("fire", KEY_FIRE),
        ("use", KEY_USE),
        ("strafel", KEY_STRAFE_L),
        ("strafer", KEY_STRAFE_R),
        ("enter", KEY_ENTER),
        ("escape", KEY_ESCAPE),
        ("tab", KEY_TAB),
        ("space", b' '),
        ("backspace", KEY_BACKSPACE),
        ("shift", KEY_SHIFT),
        ("ctrl", KEY_CTRL),
        ("alt", KEY_ALT),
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
    for (n, k) in &NAMES {
        if *n == name {
            return Some(*k);
        }
    }
    let b = name.as_bytes();
    if b.len() == 1 {
        return Some(b[0]);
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
    v.and_then(|v| u8::try_from(v).ok())
}
fn load_pending(h: &mut Headless) {
    use ::std::io::BufRead;
    h.have_pending = false;
    loop {
        let mut raw: Vec<u8> = Vec::new();
        match h.script.as_mut() {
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
        let k = match (&dir, &key) {
            (Some(_), Some(key)) => parse_key(key),
            _ => None,
        };
        let dir_s = dir.as_deref().unwrap_or("");
        let Some(k) = k.filter(|_| dir_s == "down" || dir_s == "up") else {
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
        };
        h.pending_tic = tic;
        h.pending_pressed = dir_s == "down";
        h.pending_key = k;
        h.have_pending = true;
        return;
    }
}

fn hash_bytes(p: &[u8]) -> u64 {
    let mut h: u64 = 1469598103934665603;
    for &v in p {
        h ^= v as u64;
        h = h.wrapping_mul(1099511628211);
    }
    h
}
fn hash_pixels(p: &[u32]) -> u64 {
    let mut h: u64 = 1469598103934665603;
    for &v in p {
        h ^= v as u64;
        h = h.wrapping_mul(1099511628211);
    }
    h
}

impl Host for Headless {
    fn read_file(&mut self, path: &str) -> Option<Vec<u8>> {
        std::fs::read(path).ok()
    }
    fn write_file(&mut self, path: &str, data: &[u8]) -> bool {
        std::fs::write(path, data).is_ok()
    }
    fn remove_file(&mut self, path: &str) {
        let _ = std::fs::remove_file(path);
    }
    fn rename_file(&mut self, from: &str, to: &str) {
        let _ = std::fs::rename(from, to);
    }
    fn file_exists(&mut self, path: &str) -> bool {
        let p = std::path::Path::new(path);
        std::fs::File::open(p).is_ok() || p.is_dir()
    }
    fn create_dir(&mut self, path: &str) {
        let _ = std::fs::create_dir(path);
    }
    fn print(&mut self, text: &str) {
        print!("{text}");
    }
    fn eprint(&mut self, text: &str) {
        eprint!("{text}");
    }
    fn fatal(&mut self, _msg: &str) -> ! {
        let _ = std::io::stderr().flush();
        let _ = std::io::stdout().flush();
        std::process::exit(-1)
    }
    fn quit(&mut self) -> ! {
        let _ = std::io::stdout().flush();
        std::process::exit(0)
    }
    fn ticks_ms(&mut self) -> u32 {
        self.now_ms
    }
    fn sleep_ms(&mut self, ms: u32) {
        self.now_ms = self.now_ms.wrapping_add(ms);
    }
    fn poll_key(&mut self, make_tic: i32) -> Option<(bool, u8)> {
        if !self.have_pending || self.pending_tic > make_tic as i64 {
            return None;
        }
        let r = (self.pending_pressed, self.pending_key);
        load_pending(self);
        Some(r)
    }
    fn sound(&mut self, cmd: SoundCmd) {
        let Some(t) = self.sound_trace.as_mut() else {
            return;
        };
        let line = match cmd {
            SoundCmd::InitMusic { genmidi } => format!("init {:016x}", hash_bytes(genmidi)),
            SoundCmd::StartSfx {
                channel,
                lump,
                data,
                vol,
                sep,
            } => {
                // 11025 samples a second
                let ms = (data.len() as u64 * 1000 / 11025) as u32;
                self.sfx_end[channel] = self.now_ms.wrapping_add(ms);
                format!("start {channel} {lump} {vol} {sep}")
            }
            SoundCmd::UpdateSfx { channel, vol, sep } => format!("update {channel} {vol} {sep}"),
            SoundCmd::StopSfx { channel } => {
                self.sfx_end[channel] = 0;
                format!("stop {channel}")
            }
            SoundCmd::PlaySong { data, looping } => {
                format!("song {:016x} {looping}", hash_bytes(data))
            }
            SoundCmd::StopSong => "stopsong".into(),
            SoundCmd::PauseSong => "pausesong".into(),
            SoundCmd::ResumeSong => "resumesong".into(),
            SoundCmd::SetMusicVolume(vol) => format!("musicvolume {vol}"),
        };
        let _ = writeln!(t, "{} {line}", self.now_ms);
    }
    /// With a sound trace, sounds last as long as they would with a real sound card.
    fn sfx_playing(&mut self, channel: usize) -> bool {
        self.sound_trace.is_some() && self.now_ms < self.sfx_end[channel]
    }
    fn set_title(&mut self, _title: &str) {}
    fn present(&mut self, frame: &Frame) {
        self.frames.set(self.frames.get() + 1);
        if let Some(t) = self.trace.as_mut() {
            let line = format!(
                "{} {:016x} {:016x}\n",
                frame.tic,
                if self.no_view {
                    0
                } else {
                    hash_pixels(frame.pixels)
                },
                frame.state_hash
            );
            let _ = t.write_all(line.as_bytes());
        }
    }
    fn wants_state_hash(&self) -> bool {
        self.trace.is_some()
    }
}

fn dump_screen(frame: &Frame, path: &std::ffi::OsStr) {
    let mut out = format!("P6\n{} {}\n255\n", frame.width, frame.height).into_bytes();
    for &p in frame.pixels {
        out.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, p as u8]);
    }
    if let Err(e) = std::fs::write(path, &out) {
        eprintln!("{}: {}", path.to_string_lossy(), e);
        std::process::exit(1);
    }
}

/// Where the player is, in units of the map, and where they look, as a part of 2^32.
fn player_position(engine: &Engine) -> Option<(f64, f64, u32)> {
    let level = engine.level()?;
    let player = &level.world.roster.players[level.rules.console_player];
    let body = level.world.thinkers.get(player.mo)?;
    let units = |at: i32| at as f64 / 65536.0;
    Some((units(body.x.0), units(body.y.0), body.angle.0))
}

fn main() {
    let mut args: Vec<String> = std::env::args().collect();
    let warp = std::env::var("DG_WARP").ok();
    if let Some(map) = &warp {
        args.extend(["-warp", map, "-skill", "3"].map(String::from));
    }
    let max_tics: i32 = match std::env::var("DG_TICS") {
        Ok(v) => v.trim().parse().unwrap_or(0),
        Err(_) => 350,
    };
    let frames = Rc::new(Cell::new(0u64));
    let mut h = Headless {
        now_ms: 1000,
        frames: frames.clone(),
        no_view: std::env::var_os("DG_NORENDER").is_some(),
        trace: None,
        sound_trace: None,
        sfx_end: [0; 8],
        script: None,
        have_pending: false,
        pending_tic: 0,
        pending_pressed: false,
        pending_key: 0,
    };
    if let Some(script) = std::env::var_os("DG_INPUT") {
        match std::fs::File::open(&script) {
            Ok(f) => h.script = Some(std::io::BufReader::new(f)),
            Err(e) => {
                eprintln!("{}: {}", script.to_string_lossy(), e);
                std::process::exit(1);
            }
        }
        load_pending(&mut h);
    }
    if let Some(trace) = std::env::var_os("DG_TRACE") {
        match std::fs::File::create(&trace) {
            Ok(f) => h.trace = Some(std::io::LineWriter::new(f)),
            Err(e) => {
                eprintln!("{}: {}", trace.to_string_lossy(), e);
                std::process::exit(1);
            }
        }
    }
    if let Some(trace) = std::env::var_os("DG_SOUND") {
        match std::fs::File::create(&trace) {
            Ok(f) => h.sound_trace = Some(std::io::LineWriter::new(f)),
            Err(e) => {
                eprintln!("{}: {}", trace.to_string_lossy(), e);
                std::process::exit(1);
            }
        }
    }
    let mut config = doom_cli::parse(&args).unwrap_or_else(|e| {
        eprintln!("{}", e);
        std::process::exit(1);
    });
    config.no_view = h.no_view;
    if std::env::var_os("DG_SWITCH").is_some() {
        config.host_views = vec![View::ThirdPerson];
    }
    if std::env::var_os("DG_THIRD").is_some() {
        config.view = View::ThirdPerson;
        config.host_views = vec![View::ThirdPerson];
    }
    let mut engine = Engine::new(Box::new(h), config);
    if let (Some(_), Ok(health)) = (warp, std::env::var("DG_START_HEALTH"))
        && !engine.set_health(health.trim().parse().unwrap_or(0))
    {
        eprintln!("DG_START_HEALTH: no player yet");
        std::process::exit(1);
    }
    while engine.gametic() < max_tics {
        engine.tick();
    }
    if let Some(dump) = std::env::var_os("DG_DUMP") {
        dump_screen(&engine.screen(), &dump);
    }
    println!(
        "tics={} frames={} hash={:016x}",
        engine.gametic(),
        frames.get(),
        hash_pixels(engine.screen().pixels)
    );
    if let Some((x, y, angle)) = player_position(&engine) {
        println!("x={x} y={y} angle={angle}");
    }
}
