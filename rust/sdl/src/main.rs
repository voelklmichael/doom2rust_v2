//! Playable Doom: a window, keyboard and mouse, sound effects and OPL music.
//!
//!     cargo run --release -p doom-sdl -- -iwad Doom1.WAD [-third | -3d] [-textures <folder>] [-fullscreen]
//!
//! V switches between the original view, the one from above and the one with models. In the one from above, the mouse plays too:
//! - left button: walk to a spot (held: follow the mouse), attack an enemy, or select a weapon in the HUD
//! - right button: turn to the mouse and shoot
//! - middle button: drag to turn and tilt the camera; Q and E turn it too, and the wheel moves it nearer or farther
mod keys;
mod screen;
mod testing;

use doom_audio::Audio;
use doom_engine::host::SoundCmd;
use doom_engine::{Engine, Frame, Host, View};
use doom_third_person::{Button, Mouse};
use screen::Screen;
use sdl2::EventPump;
use sdl2::audio::{AudioCallback, AudioDevice, AudioSpecDesired};
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::mouse::MouseButton;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::io::Write;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use testing::{Input, Script};

struct Callback(Arc<Mutex<Audio>>);
impl AudioCallback for Callback {
    type Channel = i16;
    fn callback(&mut self, out: &mut [i16]) {
        self.0.lock().unwrap().render(out);
    }
}

/// What the main loop needs of the host while the engine owns it.
struct Shared {
    screen: Screen,
    mouse: Mouse,
}

/// How long the key of a weapon that was clicked is held: the game looks at keys only once per tic.
const CLICK_TIME: Duration = Duration::from_millis(120);

struct SdlHost {
    start: Instant,
    pump: EventPump,
    shared: Rc<RefCell<Shared>>,
    keys: VecDeque<(bool, u8)>,
    /// The key of a weapon that was clicked, and when.
    clicked: Option<(Instant, u8)>,
    audio: Arc<Mutex<Audio>>,
    script: Option<Script>,
    /// Takes the place of the real clock while a script runs.
    clock: u32,
}

impl SdlHost {
    fn pump_events(&mut self) {
        let events: Vec<Event> = self.pump.poll_iter().collect();
        for event in events {
            match event {
                Event::Quit { .. } => self.quit(),
                Event::KeyDown {
                    keycode,
                    scancode,
                    repeat,
                    ..
                } => {
                    self.turn_camera(keycode);
                    if !repeat && let Some(key) = keys::doom_key(scancode, keycode) {
                        self.press(key);
                    }
                }
                Event::KeyUp {
                    keycode, scancode, ..
                } => {
                    if let Some(key) = keys::doom_key(scancode, keycode) {
                        self.keys.push_back((false, key));
                    }
                }
                Event::MouseButtonDown {
                    mouse_btn, x, y, ..
                } => self.click(mouse_btn, x, y),
                Event::MouseButtonUp { mouse_btn, .. } => {
                    let mouse = &mut self.shared.borrow_mut().mouse;
                    match mouse_btn {
                        MouseButton::Left => mouse.left = false,
                        MouseButton::Right => mouse.right = false,
                        _ => {}
                    }
                }
                Event::MouseMotion {
                    x,
                    y,
                    xrel,
                    yrel,
                    mousestate,
                    ..
                } => {
                    let shared = &mut *self.shared.borrow_mut();
                    shared.move_mouse(x, y);
                    if shared.screen.is_mouse_used && mousestate.middle() {
                        shared.screen.third_person.camera.drag(xrel, yrel);
                    }
                }
                Event::MouseWheel { y, .. } => {
                    let screen = &mut self.shared.borrow_mut().screen;
                    if screen.is_mouse_used {
                        screen.third_person.camera.zoom(y);
                    }
                }
                _ => {}
            }
        }
        if let Some((_, key)) = self.clicked.take_if(|(at, _)| at.elapsed() >= CLICK_TIME) {
            self.keys.push_back((false, key));
        }
    }

    fn press(&mut self, key: u8) {
        if keys::is_movement(key) {
            self.shared.borrow_mut().screen.third_person.stop();
        }
        self.keys.push_back((true, key));
    }

    fn turn_camera(&mut self, key: Option<Keycode>) {
        let screen = &mut self.shared.borrow_mut().screen;
        let camera = &mut screen.third_person.camera;
        match key {
            _ if !screen.is_mouse_used => {}
            Some(Keycode::Q) => camera.turn(1.0),
            Some(Keycode::E) => camera.turn(-1.0),
            _ => {}
        }
    }

    fn click(&mut self, button: MouseButton, x: i32, y: i32) {
        let shared = &mut *self.shared.borrow_mut();
        if !shared.screen.is_mouse_used {
            return;
        }
        shared.move_mouse(x, y);
        match button {
            MouseButton::Left => {
                if let Some(key) = shared.screen.key_at(x, y) {
                    self.keys.push_back((true, key));
                    if let Some((_, last)) = self.clicked.replace((Instant::now(), key)) {
                        self.keys.push_front((false, last));
                    }
                    return;
                }
                shared.mouse.left = true;
                shared.mouse.pressed = Some(Button::Left);
            }
            MouseButton::Right => {
                shared.mouse.right = true;
                shared.mouse.pressed = Some(Button::Right);
            }
            _ => {}
        }
    }

    /// Carries out what the script has for this tic.
    fn follow_script(&mut self, tic: i32) {
        while let Some(script) = &mut self.script
            && let Some((_, input)) = script.pop_front_if(|(at, _)| *at <= tic)
        {
            match input {
                Input::Key { is_down: true, key } => {
                    self.press(key);
                    return;
                }
                Input::Key { key, .. } => {
                    self.keys.push_back((false, key));
                    return;
                }
                Input::Click { is_right, x, y } => {
                    let button = if is_right {
                        MouseButton::Right
                    } else {
                        MouseButton::Left
                    };
                    self.click(button, x, y);
                    let mouse = &mut self.shared.borrow_mut().mouse;
                    (mouse.left, mouse.right) = (false, false);
                }
            }
        }
    }
}

impl Shared {
    fn move_mouse(&mut self, x: i32, y: i32) {
        let height = self.screen.window.size().1;
        self.mouse.at = [x as f32, height as f32 - y as f32];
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
            &self.shared.borrow().screen.window,
        );
        std::process::exit(1)
    }
    fn quit(&mut self) -> ! {
        let _ = std::io::stdout().flush();
        std::process::exit(0)
    }
    fn ticks_ms(&mut self) -> u32 {
        if self.script.is_some() {
            self.clock
        } else {
            self.start.elapsed().as_millis() as u32
        }
    }
    fn sleep_ms(&mut self, ms: u32) {
        if self.script.is_some() {
            self.clock += ms;
        } else {
            std::thread::sleep(Duration::from_millis(ms as u64));
        }
    }
    fn poll_key(&mut self, make_tic: i32) -> Option<(bool, u8)> {
        self.pump_events();
        self.follow_script(make_tic);
        self.keys.pop_front()
    }
    fn set_title(&mut self, title: &str) {
        let _ = self.shared.borrow_mut().screen.window.set_title(title);
    }
    fn wants_state_hash(&self) -> bool {
        false
    }
    fn present(&mut self, frame: &Frame) {
        self.shared.borrow_mut().screen.present(frame);
    }
    fn sound(&mut self, cmd: SoundCmd) {
        self.audio.lock().unwrap().command(cmd);
    }
    fn sfx_playing(&mut self, channel: usize) -> bool {
        self.audio.lock().unwrap().sfx_playing(channel)
    }
}

/// The options of the window; the others are left for the engine.
struct Options {
    view: View,
    is_fullscreen: bool,
    /// Finer pictures and models for the views in 3D.
    textures: Option<PathBuf>,
}

impl Options {
    fn take(args: &mut Vec<String>) -> Result<Self, String> {
        let mut take = |name: &str| {
            let at = args.iter().position(|arg| arg.eq_ignore_ascii_case(name));
            at.map(|at| (at, args.remove(at)).0)
        };
        let mut view = View::FirstPerson;
        for (name, other) in [("-third", View::ThirdPerson), ("-3d", View::FirstPerson3d)] {
            if take(name).is_some() {
                view = other;
            }
        }
        let is_fullscreen = take("-fullscreen").is_some();
        let textures = match take("-textures") {
            None => None,
            Some(at) if at < args.len() => Some(PathBuf::from(args.remove(at))),
            Some(_) => return Err("-textures: which folder?".into()),
        };
        if let Some(folder) = textures.as_ref().filter(|folder| !folder.is_dir()) {
            return Err(format!("-textures: no folder {}", folder.display()));
        }
        Ok(Self {
            view,
            is_fullscreen,
            textures,
        })
    }
}

fn start_audio(sdl: &sdl2::Sdl) -> Result<(AudioDevice<Callback>, Arc<Mutex<Audio>>), String> {
    let rate = 44100;
    let audio = Arc::new(Mutex::new(Audio::new(rate)));
    let device = sdl.audio()?.open_playback(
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
    Ok((device, audio))
}

fn main() -> Result<(), String> {
    let mut args: Vec<String> = std::env::args().collect();
    let options = Options::take(&mut args)?;
    let mut config = doom_cli::parse(&args)?;
    config.view = options.view;
    config.host_views = vec![View::ThirdPerson, View::FirstPerson3d];

    let sdl = sdl2::init()?;
    let mut screen = Screen::new(&sdl.video()?, options.textures)?;
    if options.is_fullscreen {
        screen
            .window
            .set_fullscreen(sdl2::video::FullscreenType::Desktop)?;
    }
    let (_device, audio) = start_audio(&sdl)?;
    let shared = Rc::new(RefCell::new(Shared {
        screen,
        mouse: Mouse::default(),
    }));
    let host = SdlHost {
        start: Instant::now(),
        pump: sdl.event_pump()?,
        shared: shared.clone(),
        keys: VecDeque::new(),
        clicked: None,
        audio,
        script: testing::script_from_environment()?,
        clock: 0,
    };
    let is_scripted = host.script.is_some();
    let mut engine = Engine::new(Box::new(host), config);
    loop {
        engine.tick();
        let steer = engine.level().and_then(|scene| {
            let Shared { screen, mouse } = &mut *shared.borrow_mut();
            screen.show_level(&scene, mouse)
        });
        if let Some(steer) = steer {
            engine.steer(steer);
        }
        if !is_scripted {
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}
