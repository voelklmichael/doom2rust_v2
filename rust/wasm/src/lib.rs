//! Doom in the browser: the engine and audio compiled to WebAssembly (`wasm-bindgen`).
//! The page (`web/index.html`) feeds in the WAD, keyboard events and time, and draws the frame.
use doom_audio::Audio;
use doom_engine::host::SoundCmd;
use doom_engine::*;
use doom_engine::{Art, Engine, Frame, Host, View};
use doom_gl::Painter;
use doom_level_3d::files::{Files, Source};
use doom_third_person::{Button, Mouse, key_at};
use doom_view::Viewer;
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

    /// The HD pack that the player gave the page.
    pub type Pack;
    #[wasm_bindgen(method)]
    fn read(this: &Pack, folder: &str, name: &str) -> Option<Vec<u8>>;
    #[wasm_bindgen(method)]
    fn names(this: &Pack, folder: &str) -> Vec<String>;
}

impl Source for Pack {
    fn read(&self, folder: &str, name: &str) -> Option<Vec<u8>> {
        Pack::read(self, folder, name)
    }
    fn names(&self, folder: &str) -> Vec<String> {
        Pack::names(self, folder)
    }
}

/// How long the key of a weapon that was clicked is held: the game looks at keys only once per tic.
const CLICK_TIME: f64 = 120.0;

#[derive(Default)]
struct Shared {
    /// in-memory file system: the WAD, config and savegames
    files: BTreeMap<String, Vec<u8>>,
    keys: VecDeque<(bool, u8)>,
    /// monotonic clock in ms: real time at the start of each frame, advanced by the engine's sleeps
    clock: f64,
    /// The size of the canvas.
    size: (usize, usize),
    title: String,
}

struct WebHost {
    viewer: Rc<RefCell<Viewer>>,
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
        let size = self.shared.borrow().size;
        self.viewer.borrow_mut().present(frame, size);
    }
    fn sound(&mut self, cmd: SoundCmd) {
        self.audio.borrow_mut().command(cmd);
    }
    fn sfx_playing(&mut self, channel: usize) -> bool {
        self.audio.borrow().sfx_playing(channel)
    }
}

fn doom_key(code: &str) -> Option<u8> {
    Some(match code {
        "ArrowUp" => KEY_UP_ARROW,
        "ArrowDown" => KEY_DOWN_ARROW,
        "ArrowLeft" => KEY_LEFT_ARROW,
        "ArrowRight" => KEY_RIGHT_ARROW,
        "ControlLeft" | "ControlRight" => KEY_FIRE,
        "ShiftLeft" | "ShiftRight" => KEY_SHIFT,
        "AltLeft" | "AltRight" => KEY_ALT,
        "Space" => KEY_USE,
        "Enter" | "NumpadEnter" => 13,
        "Escape" => KEY_ESCAPE,
        "Tab" => KEY_TAB,
        "Backspace" => 0x7f,
        "Comma" => KEY_STRAFE_L,
        "Period" => KEY_STRAFE_R,
        "Minus" | "NumpadSubtract" => b'-',
        "Equal" => b'=',
        "F1" => KEY_F1,
        "F2" => KEY_F2,
        "F3" => KEY_F3,
        "F4" => KEY_F4,
        "F5" => KEY_F5,
        "F6" => KEY_F6,
        "F7" => KEY_F7,
        "F8" => KEY_F8,
        "F9" => KEY_F9,
        "F10" => KEY_F10,
        "F11" => KEY_F11,
        "F12" => KEY_F12,
        c => {
            if let Some(l) = c.strip_prefix("Key").filter(|l| l.len() == 1) {
                l.as_bytes()[0].to_ascii_lowercase()
            } else {
                c.strip_prefix("Digit").filter(|d| d.len() == 1)?.as_bytes()[0]
            }
        }
    })
}

#[wasm_bindgen]
pub struct Game {
    engine: Engine,
    shared: Rc<RefCell<Shared>>,
    viewer: Rc<RefCell<Viewer>>,
    audio: Rc<RefCell<Audio>>,
    mouse: Mouse,
    /// The keys of the game that each key of the keyboard holds down.
    held: BTreeMap<String, Vec<u8>>,
    /// The key of a weapon that was clicked, and when.
    clicked: Option<(f64, u8)>,
    last_tick_ms: f64,
}

#[wasm_bindgen]
impl Game {
    /// `wad`: the IWAD file; `sample_rate`: the AudioContext's rate; `now_ms`: `performance.now()`;
    /// `scale`: how much finer the original picture of the level is drawn, from 1 to 4; `gl`: what to draw on;
    /// `pack`: finer pictures and models, if the player has them; `is_third`: start with the view from above.
    #[wasm_bindgen(constructor)]
    pub fn new(
        wad: Vec<u8>,
        sample_rate: u32,
        now_ms: f64,
        scale: usize,
        gl: web_sys::WebGl2RenderingContext,
        pack: Option<Pack>,
        is_third: bool,
    ) -> Result<Game, String> {
        let shared = Rc::new(RefCell::new(Shared {
            clock: now_ms,
            ..Default::default()
        }));
        let audio = Rc::new(RefCell::new(Audio::new(sample_rate)));
        let painter = Painter::from_webgl2(gl)?;
        let art = if pack.is_some() {
            Art::Hd
        } else {
            Art::Original
        };
        let viewer = Rc::new(RefCell::new(Viewer::new(painter, pack.map(Files::new))));
        let host = WebHost {
            viewer: viewer.clone(),
            shared: shared.clone(),
            audio: audio.clone(),
            line: String::new(),
        };
        let mut config = Config::new(WadFile {
            name: "doom.wad".into(),
            data: wad,
        });
        config.scale = scale;
        config.view = if is_third {
            View::ThirdPerson
        } else {
            View::FirstPerson
        };
        config.art = art;
        config.has_host_views = true;
        let engine = Engine::new(Box::new(host), config);
        Ok(Game {
            engine,
            shared,
            viewer,
            audio,
            mouse: Mouse::default(),
            held: BTreeMap::new(),
            clicked: None,
            last_tick_ms: now_ms,
        })
    }

    /// Call from `requestAnimationFrame` with the size of the canvas; runs the game when a 1/35 s tic is due, and draws.
    pub fn frame(&mut self, now_ms: f64, width: usize, height: usize) {
        {
            let mut s = self.shared.borrow_mut();
            s.size = (width, height);
            if now_ms > s.clock {
                s.clock = now_ms;
            }
        }
        if let Some((_, key)) = self.clicked.take_if(|(at, _)| now_ms - *at >= CLICK_TIME) {
            self.shared.borrow_mut().keys.push_back((false, key));
        }
        if now_ms - self.last_tick_ms < 1000.0 / 35.0 {
            return;
        }
        self.last_tick_ms = now_ms;
        self.engine.tick();
        let steer = self.engine.level().and_then(|scene| {
            let mut viewer = self.viewer.borrow_mut();
            viewer.prepare(&scene);
            viewer.show_level(&scene, &mut self.mouse, (width, height))
        });
        if let Some(steer) = steer {
            self.engine.steer(steer);
        }
    }

    pub fn gametic(&self) -> i32 {
        self.engine.gametic()
    }

    /// The mouse is at this pixel of the canvas, counted from the top left.
    pub fn mouse_move(&mut self, x: i32, y: i32, dx: i32, dy: i32, is_middle: bool) {
        let height = self.shared.borrow().size.1;
        self.mouse.at = [x as f32, height as f32 - y as f32];
        let mut viewer = self.viewer.borrow_mut();
        if viewer.is_mouse_used && is_middle {
            viewer.third_person.camera.drag(dx, dy);
        }
    }

    /// A button of the mouse (0: left, 1: middle, 2: right) went down or up.
    pub fn mouse_button(&mut self, button: u8, x: i32, y: i32, pressed: bool, now_ms: f64) {
        if !pressed {
            match button {
                0 => self.mouse.left = false,
                2 => self.mouse.right = false,
                _ => {}
            }
            return;
        }
        if !self.viewer.borrow().is_mouse_used {
            return;
        }
        self.mouse_move(x, y, 0, 0, false);
        let (width, height) = self.shared.borrow().size;
        match button {
            0 => {
                if let Some(key) = key_at((x, y), (width as u32, height as u32)) {
                    let keys = &mut self.shared.borrow_mut().keys;
                    keys.push_back((true, key));
                    if let Some((_, last)) = self.clicked.replace((now_ms, key)) {
                        keys.push_front((false, last));
                    }
                    return;
                }
                self.mouse.left = true;
                self.mouse.pressed = Some(Button::Left);
            }
            2 => {
                self.mouse.right = true;
                self.mouse.pressed = Some(Button::Right);
            }
            _ => {}
        }
    }

    /// The wheel moves the camera nearer (positive) or farther.
    pub fn wheel(&mut self, steps: i32) {
        let mut viewer = self.viewer.borrow_mut();
        if viewer.is_mouse_used {
            viewer.third_person.camera.zoom(steps);
        }
    }

    /// `KeyboardEvent.code` of a key press/release, which names the key by its place, whatever the layout is.
    pub fn key(&mut self, code: &str, pressed: bool) {
        if !pressed {
            // what went down, even if the menu or the view has changed since
            let keys = self.held.remove(code).unwrap_or_default();
            let events = keys.into_iter().map(|key| (false, key));
            self.shared.borrow_mut().keys.extend(events);
            return;
        }
        let mut viewer = self.viewer.borrow_mut();
        let is_third = viewer.is_mouse_used;
        if is_third {
            match code {
                "KeyQ" => viewer.third_person.camera.turn(1.0),
                "KeyE" => viewer.third_person.camera.turn(-1.0),
                _ => {}
            }
        }
        // in the menu these are letters only, e.g. for the name of a savegame
        let walk = match code {
            _ if self.engine.is_menu_open() => None,
            "KeyW" => Some(KEY_UP_ARROW),
            "KeyS" => Some(KEY_DOWN_ARROW),
            "KeyA" => Some(KEY_STRAFE_L),
            "KeyD" => Some(KEY_STRAFE_R),
            "KeyQ" if !is_third => Some(KEY_LEFT_ARROW),
            "KeyE" if !is_third => Some(KEY_RIGHT_ARROW),
            _ => None,
        };
        // the letter goes along, for the cheats
        let keys: Vec<u8> = walk.into_iter().chain(doom_key(code)).collect();
        // as in `sdl/src/keys.rs`: walking with the keys ends what the mouse began
        let is_movement = [
            KEY_UP_ARROW,
            KEY_DOWN_ARROW,
            KEY_LEFT_ARROW,
            KEY_RIGHT_ARROW,
            KEY_STRAFE_L,
            KEY_STRAFE_R,
        ];
        if keys.iter().any(|key| is_movement.contains(key)) {
            viewer.third_person.stop();
        }
        let events = keys.iter().map(|&key| (true, key));
        self.shared.borrow_mut().keys.extend(events);
        self.held.insert(code.to_string(), keys);
    }

    /// The sound of this game, for the audio output.
    pub fn sound(&self) -> Sound {
        Sound(self.audio.clone())
    }
}

/// Apart from [`Game`], which cannot be used after the player has quit (the throw leaves it borrowed)
/// while the quit sound has yet to be played.
#[wasm_bindgen]
pub struct Sound(Rc<RefCell<Audio>>);

#[wasm_bindgen]
impl Sound {
    /// `frames` interleaved stereo samples.
    pub fn render(&mut self, frames: usize) -> Vec<i16> {
        self.0.borrow_mut().render_vec(frames)
    }
}

#[wasm_bindgen(start)]
pub fn start() {
    std::panic::set_hook(Box::new(|info| console_error(&info.to_string())));
}
