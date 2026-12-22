#![forbid(unsafe_code)]
//! Playable Doom: SDL2 window, keyboard, sound effects and OPL music.
//!
//!     cargo run --release -p doom-sdl -- -iwad Doom1.WAD
use doom_audio::Audio;
use doom_engine::host::SoundCmd;
use doom_engine::types::*;
use doom_engine::{Engine, Frame, Host};
use sdl2::audio::{AudioCallback, AudioSpecDesired};
use sdl2::event::Event;
use sdl2::keyboard::{Keycode, Scancode};
use sdl2::pixels::PixelFormatEnum;
use sdl2::render::{Canvas, Texture};
use sdl2::video::Window;
use sdl2::EventPump;
use std::collections::VecDeque;
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::Instant;

const KEY_ENTER: u8 = 13;
const KEY_BACKSPACE: u8 = 0x7f;

struct Callback(Arc<Mutex<Audio>>);
impl AudioCallback for Callback {
    type Channel = i16;
    fn callback(&mut self, out: &mut [i16]) {
        self.0.lock().unwrap().render(out);
    }
}

/// Physical keys (layout independent, so alternative layouts such as Neo2
/// keep the classic Doom positions); letters and digits fall back to keycodes.
fn doom_key(sc: Option<Scancode>, k: Option<Keycode>) -> Option<u8> {
    let k = match sc {
        Some(Scancode::Comma) => return Some(KEY_STRAFE_L as u8),
        Some(Scancode::Period) => return Some(KEY_STRAFE_R as u8),
        Some(Scancode::Minus) => return Some(b'-'),
        Some(Scancode::Equals) => return Some(b'='),
        Some(Scancode::Space) => return Some(KEY_USE as u8),
        Some(Scancode::LCtrl | Scancode::RCtrl) => return Some(KEY_FIRE as u8),
        Some(Scancode::LShift | Scancode::RShift) => return Some(KEY_RSHIFT as u8),
        Some(Scancode::LAlt | Scancode::RAlt) => return Some(KEY_RALT as u8),
        _ => k?,
    };
    Some(match k {
        Keycode::UP => KEY_UPARROW as u8,
        Keycode::DOWN => KEY_DOWNARROW as u8,
        Keycode::LEFT => KEY_LEFTARROW as u8,
        Keycode::RIGHT => KEY_RIGHTARROW as u8,
        Keycode::LCTRL | Keycode::RCTRL => KEY_FIRE as u8,
        Keycode::LSHIFT | Keycode::RSHIFT => KEY_RSHIFT as u8,
        Keycode::LALT | Keycode::RALT => KEY_RALT as u8,
        Keycode::SPACE => KEY_USE as u8,
        Keycode::RETURN | Keycode::KP_ENTER => KEY_ENTER,
        Keycode::ESCAPE => KEY_ESCAPE as u8,
        Keycode::TAB => KEY_TAB as u8,
        Keycode::BACKSPACE => KEY_BACKSPACE,
        Keycode::COMMA => KEY_STRAFE_L as u8,
        Keycode::PERIOD => KEY_STRAFE_R as u8,
        Keycode::MINUS | Keycode::KP_MINUS => b'-',
        Keycode::EQUALS => b'=',
        Keycode::F1 => KEY_F1 as u8,
        Keycode::F2 => KEY_F2 as u8,
        Keycode::F3 => KEY_F3 as u8,
        Keycode::F4 => KEY_F4 as u8,
        Keycode::F5 => KEY_F5 as u8,
        Keycode::F6 => KEY_F6 as u8,
        Keycode::F7 => KEY_F7 as u8,
        Keycode::F8 => KEY_F8 as u8,
        Keycode::F9 => KEY_F9 as u8,
        Keycode::F10 => KEY_F10 as u8,
        Keycode::F11 => KEY_F11 as u8,
        Keycode::F12 => KEY_F12 as u8,
        k => {
            let n = k.into_i32();
            // SDL keycodes of printable keys are their ASCII codes
            if (b'a' as i32..=b'z' as i32).contains(&n) || (b'0' as i32..=b'9' as i32).contains(&n)
            {
                n as u8
            } else {
                return None;
            }
        }
    })
}

struct SdlHost {
    start: Instant,
    pump: EventPump,
    canvas: Canvas<Window>,
    texture: Texture,
    keys: VecDeque<(bool, u8)>,
    audio: Arc<Mutex<Audio>>,
    bytes: Vec<u8>,
}

impl SdlHost {
    fn pump_events(&mut self) {
        let events: Vec<Event> = self.pump.poll_iter().collect();
        for e in events {
            match e {
                Event::Quit { .. } => self.quit(),
                Event::KeyDown {
                    keycode,
                    scancode,
                    repeat: false,
                    ..
                } => {
                    if let Some(k) = doom_key(scancode, keycode) {
                        self.keys.push_back((true, k));
                    }
                }
                Event::KeyUp {
                    keycode, scancode, ..
                } => {
                    if let Some(k) = doom_key(scancode, keycode) {
                        self.keys.push_back((false, k));
                    }
                }
                _ => {}
            }
        }
    }
}

impl Host for SdlHost {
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
        std::path::Path::new(path).exists()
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
    fn fatal(&mut self, msg: &str) -> ! {
        let _ = std::io::stdout().flush();
        let _ = sdl2::messagebox::show_simple_message_box(
            sdl2::messagebox::MessageBoxFlag::ERROR,
            "Doom",
            msg,
            self.canvas.window(),
        );
        std::process::exit(1)
    }
    fn quit(&mut self) -> ! {
        let _ = std::io::stdout().flush();
        std::process::exit(0)
    }
    fn ticks_ms(&mut self) -> u32 {
        self.start.elapsed().as_millis() as u32
    }
    fn sleep_ms(&mut self, ms: u32) {
        std::thread::sleep(std::time::Duration::from_millis(ms as u64));
    }
    fn poll_key(&mut self, _make_tic: i32) -> Option<(bool, u8)> {
        self.pump_events();
        self.keys.pop_front()
    }
    fn set_title(&mut self, title: &str) {
        let _ = self.canvas.window_mut().set_title(title);
    }
    fn wants_state_hash(&self) -> bool {
        false
    }
    fn present(&mut self, frame: &Frame) {
        self.bytes.clear();
        self.bytes
            .extend(frame.pixels.iter().flat_map(|p| p.to_ne_bytes()));
        let _ = self
            .texture
            .update(None, &self.bytes, DOOMGENERIC_RESX as usize * 4);
        self.canvas.clear();
        let _ = self.canvas.copy(&self.texture, None, None);
        self.canvas.present();
    }
    fn sound(&mut self, cmd: SoundCmd) {
        self.audio.lock().unwrap().command(cmd);
    }
    fn sfx_playing(&mut self, channel: i32) -> bool {
        self.audio.lock().unwrap().sfx_playing(channel)
    }
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    let sdl = sdl2::init()?;
    let video = sdl.video()?;
    let window = video
        .window("Doom", 1280, 960)
        .position_centered()
        .resizable()
        .build()
        .map_err(|e| e.to_string())?;
    let mut canvas = window
        .into_canvas()
        .present_vsync()
        .build()
        .map_err(|e| e.to_string())?;
    // 640x400 pixels shown at the 4:3 aspect of the original 320x200 mode
    canvas
        .set_logical_size(640, 480)
        .map_err(|e| e.to_string())?;
    let creator = canvas.texture_creator();
    let texture = creator
        .create_texture_streaming(
            PixelFormatEnum::ARGB8888,
            DOOMGENERIC_RESX as u32,
            DOOMGENERIC_RESY as u32,
        )
        .map_err(|e| e.to_string())?;

    let rate = 44100;
    let audio = Arc::new(Mutex::new(Audio::new(rate)));
    let audio_sub = sdl.audio()?;
    let device = audio_sub.open_playback(
        None,
        &AudioSpecDesired {
            freq: Some(rate as i32),
            channels: Some(2),
            samples: Some(1024),
        },
        |spec| {
            assert_eq!(spec.freq, rate as i32);
            Callback(audio.clone())
        },
    )?;
    device.resume();

    let host = SdlHost {
        start: Instant::now(),
        pump: sdl.event_pump()?,
        canvas,
        texture,
        keys: VecDeque::new(),
        audio: audio.clone(),
        bytes: Vec::new(),
    };
    let config = doom_cli::parse(&args)?;
    let mut engine = Engine::new(Box::new(host), config);
    loop {
        engine.tick();
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}
