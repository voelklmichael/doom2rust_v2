//! Playable Doom: SDL2 window, keyboard, sound effects and OPL music.
//!
//!     cargo run --release -p doom-sdl -- -iwad Doom1.WAD
use doom_audio::Audio;
use doom_engine::host::SoundCmd;
use doom_engine::*;
use doom_engine::{Engine, Frame, Host};
use sdl2::EventPump;
use sdl2::audio::{AudioCallback, AudioSpecDesired};
use sdl2::event::Event;
use sdl2::keyboard::{Keycode, Scancode};
use sdl2::pixels::PixelFormatEnum;
use sdl2::rect::Rect;
use sdl2::render::{Canvas, Texture, TextureCreator};
use sdl2::video::{Window, WindowContext};
use std::collections::VecDeque;
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::Instant;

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
        Some(Scancode::Comma) => return Some(KEY_STRAFE_L),
        Some(Scancode::Period) => return Some(KEY_STRAFE_R),
        Some(Scancode::Minus) => return Some(b'-'),
        Some(Scancode::Equals) => return Some(b'='),
        Some(Scancode::Space) => return Some(KEY_USE),
        Some(Scancode::LCtrl | Scancode::RCtrl) => return Some(KEY_FIRE),
        Some(Scancode::LShift | Scancode::RShift) => return Some(KEY_SHIFT),
        Some(Scancode::LAlt | Scancode::RAlt) => return Some(KEY_ALT),
        _ => k?,
    };
    Some(match k {
        Keycode::UP => KEY_UP_ARROW,
        Keycode::DOWN => KEY_DOWN_ARROW,
        Keycode::LEFT => KEY_LEFT_ARROW,
        Keycode::RIGHT => KEY_RIGHT_ARROW,
        Keycode::LCTRL | Keycode::RCTRL => KEY_FIRE,
        Keycode::LSHIFT | Keycode::RSHIFT => KEY_SHIFT,
        Keycode::LALT | Keycode::RALT => KEY_ALT,
        Keycode::SPACE => KEY_USE,
        Keycode::RETURN | Keycode::KP_ENTER => KEY_ENTER,
        Keycode::ESCAPE => KEY_ESCAPE,
        Keycode::TAB => KEY_TAB,
        Keycode::BACKSPACE => KEY_BACKSPACE,
        Keycode::COMMA => KEY_STRAFE_L,
        Keycode::PERIOD => KEY_STRAFE_R,
        Keycode::MINUS | Keycode::KP_MINUS => b'-',
        Keycode::EQUALS => b'=',
        Keycode::F1 => KEY_F1,
        Keycode::F2 => KEY_F2,
        Keycode::F3 => KEY_F3,
        Keycode::F4 => KEY_F4,
        Keycode::F5 => KEY_F5,
        Keycode::F6 => KEY_F6,
        Keycode::F7 => KEY_F7,
        Keycode::F8 => KEY_F8,
        Keycode::F9 => KEY_F9,
        Keycode::F10 => KEY_F10,
        Keycode::F11 => KEY_F11,
        Keycode::F12 => KEY_F12,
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
    creator: &'static TextureCreator<WindowContext>,
    /// The frame.
    texture: Texture<'static>,
    /// The frame with each pixel repeated, to be shown a bit smaller.
    enlarged: Option<Texture<'static>>,
    keys: VecDeque<(bool, u8)>,
    audio: Arc<Mutex<Audio>>,
    bytes: Vec<u8>,
}

impl SdlHost {
    /// Shows the frame as large as the window allows, at the 4:3 aspect of the original 320x200 mode. As
    /// that is no whole multiple of its rows, each pixel is repeated until the frame is too large, and
    /// then it is smoothly made smaller: rows and columns look equally large, and keep their edges.
    fn show_texture(&mut self, (width, height): (u32, u32)) -> Result<(), String> {
        let place = picture_place(self.canvas.output_size()?);
        self.canvas.clear();
        let enlarged = (
            place.width().div_ceil(width) * width,
            place.height().div_ceil(height) * height,
        );
        if enlarged == (place.width(), place.height()) {
            self.canvas.copy(&self.texture, None, place)?;
        } else {
            if self.enlarged.as_ref().map(size_of) != Some(enlarged) {
                self.enlarged = Some(enlarged_texture(self.creator, enlarged)?);
            }
            let target = self.enlarged.as_mut().expect("it was just made");
            let frame = &self.texture;
            let mut result = Ok(());
            self.canvas
                .with_texture_canvas(target, |canvas| result = canvas.copy(frame, None, None))
                .map_err(|e| e.to_string())?;
            result?;
            self.canvas.copy(target, None, place)?;
        }
        self.canvas.present();
        Ok(())
    }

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
        let size = (frame.width as u32, frame.height as u32);
        if size_of(&self.texture) != size {
            self.texture = frame_texture(self.creator, size).expect("a texture");
        }
        self.bytes.clear();
        self.bytes
            .extend(frame.pixels.iter().flat_map(|p| p.to_ne_bytes()));
        let _ = self.texture.update(None, &self.bytes, frame.width * 4);
        if let Err(e) = self.show_texture(size) {
            eprintln!("{e}");
        }
    }
    fn sound(&mut self, cmd: SoundCmd) {
        self.audio.lock().unwrap().command(cmd);
    }
    fn sfx_playing(&mut self, channel: usize) -> bool {
        self.audio.lock().unwrap().sfx_playing(channel)
    }
}

fn size_of(texture: &Texture) -> (u32, u32) {
    let query = texture.query();
    (query.width, query.height)
}

/// The largest rectangle with an aspect of 4:3 in the middle of a window of this size.
fn picture_place((width, height): (u32, u32)) -> Rect {
    let picture_width = width.min(height * 4 / 3).max(1);
    let picture_height = height.min(width * 3 / 4).max(1);
    let left = width.saturating_sub(picture_width) / 2;
    let top = height.saturating_sub(picture_height) / 2;
    Rect::new(left as i32, top as i32, picture_width, picture_height)
}

/// Whether textures that are made from now on are smoothed when their size changes.
fn set_smooth(is_smooth: bool) {
    sdl2::hint::set(
        "SDL_RENDER_SCALE_QUALITY",
        if is_smooth { "1" } else { "0" },
    );
}

/// A texture to draw enlarged frames on.
fn enlarged_texture(
    creator: &TextureCreator<WindowContext>,
    (width, height): (u32, u32),
) -> Result<Texture<'_>, String> {
    set_smooth(true);
    creator
        .create_texture_target(PixelFormatEnum::ARGB8888, width, height)
        .map_err(|e| e.to_string())
}

/// A texture for frames of this size.
fn frame_texture(
    creator: &TextureCreator<WindowContext>,
    (width, height): (u32, u32),
) -> Result<Texture<'_>, String> {
    set_smooth(false);
    creator
        .create_texture_streaming(PixelFormatEnum::ARGB8888, width, height)
        .map_err(|e| e.to_string())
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
    let canvas = window
        .into_canvas()
        .present_vsync()
        .build()
        .map_err(|e| e.to_string())?;
    // it is needed as long as the program runs
    let creator = Box::leak(Box::new(canvas.texture_creator()));
    let texture = frame_texture(creator, (640, 400))?;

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
        creator,
        texture,
        enlarged: None,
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
