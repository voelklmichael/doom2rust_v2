//! The window, and what is shown in it: frames of the engine, or the level in 3D with what the engine draws over it.
use crate::testing::Shot;
use doom_engine::{Art, Frame, LevelScene, Steer, View};
use doom_first_person_3d::FirstPerson3d;
use doom_gl::{Area, Painter};
use doom_level_3d::monsters::Monsters;
use doom_third_person::{Mouse, ThirdPerson, key_at};
use doom_xbrz::{Border, Enlarger, Pixel};
use sdl2::VideoSubsystem;
use sdl2::video::{GLContext, GLProfile, Window};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// The width of the original screen in pixels.
const WIDTH: usize = 320;
/// How many times larger its pictures are in both directions when they are upscaled.
const UPSCALED: usize = 4;

/// A frame of the engine.
#[derive(Default)]
struct Picture {
    size: (usize, usize),
    pixels: Vec<u32>,
}

/// Makes whole frames of the engine larger, with smooth edges.
struct Upscaler {
    enlarger: Enlarger,
    /// The pixels of the original screen in the last frame, and what became of them.
    last: Vec<Pixel>,
    large: Picture,
}

impl Upscaler {
    fn new() -> Self {
        Self {
            enlarger: Enlarger::new(UPSCALED),
            last: Vec::new(),
            large: Picture::default(),
        }
    }

    fn enlarge(&mut self, frame: &Frame) {
        let step = frame.width / WIDTH;
        let rows = frame.pixels.chunks(frame.width).step_by(step);
        let pixels = rows.flat_map(|row| row.iter().step_by(step));
        let pixels = pixels.map(|pixel| {
            let [b, g, r, _] = pixel.to_le_bytes();
            [r, g, b, 0xff]
        });
        let pixels: Vec<Pixel> = pixels.collect();
        // many are the same for a while
        if pixels != self.last {
            let large = self.enlarger.enlarge(&pixels, WIDTH, Border::Ends);
            let shown = |[r, g, b, opacity]: Pixel| u32::from_le_bytes([b, g, r, opacity]);
            self.large = Picture {
                size: (WIDTH * UPSCALED, pixels.len() / WIDTH * UPSCALED),
                pixels: large.into_iter().map(shown).collect(),
            };
            self.last = pixels;
        }
    }
}

pub struct Screen {
    pub window: Window,
    painter: Painter,
    pub third_person: ThirdPerson,
    first_person: FirstPerson3d,
    monsters: Monsters,
    /// The time it took to load models, which the clock of the game leaves out.
    pub loading: Duration,
    upscaler: Upscaler,
    /// The last frame, if it was not upscaled.
    picture: Picture,
    /// The view of the level that belongs under it and is still to be shown.
    overlaid: Option<View>,
    is_upscaled: bool,
    /// Whether the level is shown from above and the mouse plays.
    pub is_mouse_used: bool,
    shot: Option<Shot>,
    /// It has to live as long as the painter.
    _context: GLContext,
}

impl Screen {
    pub fn new(video: &VideoSubsystem, textures: Option<PathBuf>) -> Result<Self, String> {
        let attributes = video.gl_attr();
        attributes.set_context_profile(GLProfile::Core);
        attributes.set_context_version(3, 3);
        attributes.set_depth_size(24);
        let window = video
            .window("Doom", 1280, 960)
            .opengl()
            .position_centered()
            .resizable()
            .build()
            .map_err(|e| e.to_string())?;
        let context = window.gl_create_context()?;
        // without it the game runs as well
        let _ = video.gl_set_swap_interval(1);
        let painter = new_painter(video)?;
        Ok(Self {
            monsters: Monsters::new(textures.as_deref()),
            loading: Duration::ZERO,
            third_person: ThirdPerson::new(&painter, textures.clone()),
            first_person: FirstPerson3d::new(&painter, textures),
            window,
            painter,
            upscaler: Upscaler::new(),
            picture: Picture::default(),
            overlaid: None,
            is_upscaled: false,
            is_mouse_used: false,
            shot: Shot::from_environment()?,
            _context: context,
        })
    }

    fn size(&self) -> (usize, usize) {
        let (width, height) = self.window.drawable_size();
        (width as usize, height as usize)
    }

    /// Shows a frame, or keeps it until [`Self::show_level`] has drawn the level under it.
    pub fn present(&mut self, frame: &Frame) {
        self.is_mouse_used = frame.overlaid == Some(View::ThirdPerson);
        self.overlaid = frame.overlaid;
        self.is_upscaled = frame.art != Art::Original;
        if self.is_upscaled {
            // over a level the view draws everything
            if self.overlaid.is_none() {
                self.upscaler.enlarge(frame);
            }
        } else {
            self.picture.size = (frame.width, frame.height);
            self.picture.pixels.clear();
            self.picture.pixels.extend_from_slice(frame.pixels);
        }
        if self.overlaid.is_none() {
            self.clear();
            self.draw_picture(true);
            self.finish(frame.tic);
        }
    }

    /// Draws the last frame, over what is there or as a whole picture.
    fn draw_picture(&self, is_whole: bool) {
        let Picture { size, pixels } = if self.is_upscaled {
            &self.upscaler.large
        } else {
            &self.picture
        };
        let area = picture_area(self.size());
        self.painter.draw_picture(area, *size, pixels, is_whole);
    }

    /// Shows the level, if there is a new frame that belongs over it. From above, the mouse steers the player.
    pub fn show_level(&mut self, scene: &LevelScene, mouse: &mut Mouse) -> Option<Option<Steer>> {
        let view = self.overlaid.take()?;
        let steer = if scene.is_running && view == View::ThirdPerson {
            self.third_person.steer(scene, mouse)
        } else {
            None
        };
        mouse.pressed = None;
        self.clear();
        let size = self.size();
        let window = [0.0, 0.0, size.0 as f32, size.1 as f32];
        let area = picture_area(size);
        let monsters = &mut self.monsters;
        if scene.art == Art::Hd {
            let start = Instant::now();
            monsters.prepare(&self.painter, scene);
            self.loading += start.elapsed();
        }
        if view == View::ThirdPerson {
            (self.third_person).draw(&self.painter, monsters, scene, window, area);
        } else {
            (self.first_person).draw(&self.painter, monsters, scene, window, area);
        }
        if !self.is_upscaled {
            self.draw_picture(false);
        }
        self.finish(scene.world.gametic);
        Some(steer)
    }

    /// The weapon key for a click at a spot in the window (from the top left), if the HUD has a weapon there.
    pub fn key_at(&self, x: i32, y: i32) -> Option<u8> {
        key_at((x, y), self.window.size())
    }

    fn clear(&self) {
        let (width, height) = self.size();
        self.painter
            .set_area([0.0, 0.0, width as f32, height as f32]);
        self.painter.clear([0.0; 3]);
    }

    fn finish(&mut self, tic: i32) {
        if let Some(shot) = &self.shot {
            let size = self.size();
            shot.take(tic, size, || self.painter.read(size));
        }
        self.window.gl_swap_window();
    }
}

/// The largest area with the 4:3 aspect of the original screen in the middle of a window of this size.
fn picture_area((width, height): (usize, usize)) -> Area {
    let (width, height) = (width as f32, height as f32);
    let picture_width = width.min(height * 4.0 / 3.0).floor().max(1.0);
    let picture_height = height.min(width * 3.0 / 4.0).floor().max(1.0);
    [
        ((width - picture_width) / 2.0).floor(),
        ((height - picture_height) / 2.0).floor(),
        picture_width,
        picture_height,
    ]
}

/// The painter for the context that was just created.
#[expect(unsafe_code, reason = "only here it is known that there is a context")]
fn new_painter(video: &VideoSubsystem) -> Result<Painter, String> {
    // SAFETY: the context of the window was made current when it was created; `Screen` keeps it, and there is no other
    unsafe { Painter::new(|name| video.gl_get_proc_address(name).cast()) }
}
