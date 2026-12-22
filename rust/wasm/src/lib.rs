//! Doom in the browser: the engine and audio compiled to WebAssembly (`wasm-bindgen`).
//! The page (`web/index.html`) feeds in the WAD, keyboard events and time, and draws the frame.
use doom_audio::Audio;
use doom_engine::host::SoundCmd;
use doom_engine::types::*;
use doom_engine::{Engine, Frame, Host};
use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console, js_name = log)]
    fn console_log(s: &str);
    #[wasm_bindgen(js_namespace = console, js_name = error)]
    fn console_error(s: &str);
}

#[derive(Default)]
struct Shared {
    /// in-memory file system: the WAD, config and savegames
    files: BTreeMap<String, Vec<u8>>,
    keys: VecDeque<(bool, u8)>,
    /// monotonic clock in ms: real time at the start of each frame, advanced by the engine's sleeps
    clock: f64,
    rgba: Vec<u8>,
    title: String,
}

struct WebHost {
    shared: Rc<RefCell<Shared>>,
    audio: Rc<RefCell<Audio>>,
    line: String,
}

impl WebHost {
    /// Console output arrives in pieces; log it line by line.
    fn log(&mut self, text: &str) {
        self.line.push_str(text);
        while let Some(i) = self.line.find('\n') {
            console_log(&self.line[..i]);
            self.line.drain(..=i);
        }
    }
}

impl Host for WebHost {
    fn read_file(&mut self, path: &str) -> Option<Vec<u8>> {
        self.shared.borrow().files.get(path).cloned()
    }
    fn write_file(&mut self, path: &str, data: &[u8]) -> bool {
        self.shared
            .borrow_mut()
            .files
            .insert(path.to_string(), data.to_vec());
        true
    }
    fn remove_file(&mut self, path: &str) {
        self.shared.borrow_mut().files.remove(path);
    }
    fn rename_file(&mut self, from: &str, to: &str) {
        let mut s = self.shared.borrow_mut();
        if let Some(d) = s.files.remove(from) {
            s.files.insert(to.to_string(), d);
        }
    }
    fn file_exists(&mut self, path: &str) -> bool {
        path == "." || self.shared.borrow().files.contains_key(path)
    }
    fn create_dir(&mut self, _path: &str) {}
    fn print(&mut self, text: &str) {
        self.log(text);
    }
    fn eprint(&mut self, text: &str) {
        console_error(text.trim_end());
    }
    fn fatal(&mut self, msg: &str) -> ! {
        wasm_bindgen::throw_str(msg)
    }
    fn quit(&mut self) -> ! {
        wasm_bindgen::throw_str("quit")
    }
    fn ticks_ms(&mut self) -> u32 {
        self.shared.borrow().clock as u32
    }
    fn sleep_ms(&mut self, ms: u32) {
        self.shared.borrow_mut().clock += ms as f64;
    }
    fn poll_key(&mut self, _make_tic: i32) -> Option<(bool, u8)> {
        self.shared.borrow_mut().keys.pop_front()
    }
    fn set_title(&mut self, title: &str) {
        self.shared.borrow_mut().title = title.to_string();
    }
    fn wants_state_hash(&self) -> bool {
        false
    }
    fn present(&mut self, frame: &Frame) {
        let mut s = self.shared.borrow_mut();
        s.rgba.clear();
        for &p in frame.pixels {
            s.rgba
                .extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, p as u8, 255]);
        }
    }
    fn sound(&mut self, cmd: SoundCmd) {
        self.audio.borrow_mut().command(cmd);
    }
    fn sfx_playing(&mut self, channel: i32) -> bool {
        self.audio.borrow().sfx_playing(channel)
    }
}

fn doom_key(code: &str) -> Option<u8> {
    Some(match code {
        "ArrowUp" => KEY_UPARROW as u8,
        "ArrowDown" => KEY_DOWNARROW as u8,
        "ArrowLeft" => KEY_LEFTARROW as u8,
        "ArrowRight" => KEY_RIGHTARROW as u8,
        "ControlLeft" | "ControlRight" => KEY_RCTRL as u8,
        "ShiftLeft" | "ShiftRight" => KEY_RSHIFT as u8,
        "AltLeft" | "AltRight" => KEY_RALT as u8,
        "Space" => b' ',
        "Enter" | "NumpadEnter" => 13,
        "Escape" => KEY_ESCAPE as u8,
        "Tab" => KEY_TAB as u8,
        "Backspace" => 0x7f,
        "Comma" => KEY_STRAFE_L as u8,
        "Period" => KEY_STRAFE_R as u8,
        "Minus" | "NumpadSubtract" => b'-',
        "Equal" => b'=',
        "F1" => KEY_F1 as u8,
        "F2" => KEY_F2 as u8,
        "F3" => KEY_F3 as u8,
        "F4" => KEY_F4 as u8,
        "F5" => KEY_F5 as u8,
        "F6" => KEY_F6 as u8,
        "F7" => KEY_F7 as u8,
        "F8" => KEY_F8 as u8,
        "F9" => KEY_F9 as u8,
        "F10" => KEY_F10 as u8,
        "F11" => KEY_F11 as u8,
        "F12" => KEY_F12 as u8,
        c => {
            if let Some(l) = c.strip_prefix("Key").filter(|l| l.len() == 1) {
                l.as_bytes()[0].to_ascii_lowercase()
            } else if let Some(d) = c.strip_prefix("Digit").filter(|d| d.len() == 1) {
                d.as_bytes()[0]
            } else {
                return None;
            }
        }
    })
}

#[wasm_bindgen]
pub struct Game {
    engine: Engine,
    shared: Rc<RefCell<Shared>>,
    audio: Rc<RefCell<Audio>>,
    last_tick_ms: f64,
}

#[wasm_bindgen]
impl Game {
    /// `wad`: the IWAD file; `sample_rate`: the AudioContext's rate; `now_ms`: `performance.now()`.
    #[wasm_bindgen(constructor)]
    pub fn new(wad: Vec<u8>, sample_rate: u32, now_ms: f64) -> Game {
        let shared = Rc::new(RefCell::new(Shared {
            clock: now_ms,
            ..Default::default()
        }));
        let audio = Rc::new(RefCell::new(Audio::new(sample_rate)));
        let host = WebHost {
            shared: shared.clone(),
            audio: audio.clone(),
            line: String::new(),
        };
        let config = doom_engine::Config::new(doom_engine::WadFile {
            name: "doom.wad".into(),
            data: wad,
        });
        let engine = Engine::new(Box::new(host), config);
        Game {
            engine,
            shared,
            audio,
            last_tick_ms: now_ms,
        }
    }

    /// Call from `requestAnimationFrame`; runs the game when a 1/35 s tic is due.
    /// Returns true if a new frame is available from [`Game::frame`].
    pub fn frame(&mut self, now_ms: f64) -> bool {
        {
            let mut s = self.shared.borrow_mut();
            if now_ms > s.clock {
                s.clock = now_ms;
            }
        }
        if now_ms - self.last_tick_ms < 1000.0 / 35.0 {
            return false;
        }
        self.last_tick_ms = now_ms;
        self.engine.tick();
        true
    }

    /// The last frame as 640x400 RGBA bytes.
    pub fn frame_rgba(&self) -> Vec<u8> {
        self.shared.borrow().rgba.clone()
    }

    pub fn gametic(&self) -> i32 {
        self.engine.gametic()
    }
    pub fn width(&self) -> u32 {
        DOOMGENERIC_RESX as u32
    }
    pub fn height(&self) -> u32 {
        DOOMGENERIC_RESY as u32
    }

    /// `KeyboardEvent.code` of a key press/release.
    pub fn key(&mut self, code: &str, pressed: bool) {
        if let Some(k) = doom_key(code) {
            self.shared.borrow_mut().keys.push_back((pressed, k));
        }
    }

    /// `frames` interleaved stereo samples for the audio output.
    pub fn render_audio(&mut self, frames: usize) -> Vec<i16> {
        self.audio.borrow_mut().render_vec(frames)
    }
}

#[wasm_bindgen(start)]
pub fn start() {
    std::panic::set_hook(Box::new(|info| console_error(&info.to_string())));
}
