//! The window, and what is shown in it: frames of the engine, or the level in 3D with what the engine draws over it.
use crate::testing::Shot;
use doom_engine::{Frame, LevelScene, Steer, View};
use doom_first_person_3d::FirstPerson3d;
use doom_gl::{Area, Painter};
use doom_third_person::{Mouse, ThirdPerson, key_at};
use sdl2::VideoSubsystem;
use sdl2::video::{GLContext, GLProfile, Window};
use std::path::PathBuf;

/// The engine's frame over the level.
struct Overlay {
    view: View,
    size: (usize, usize),
    pixels: Vec<u32>,
}

pub struct Screen {
    pub window: Window,
    painter: Painter,
    pub third_person: ThirdPerson,
    first_person: FirstPerson3d,
    /// The frame that is still to be shown, if the level belongs under it.
    overlay: Option<Overlay>,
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
            third_person: ThirdPerson::new(&painter, textures.clone()),
            first_person: FirstPerson3d::new(&painter, textures),
            window,
            painter,
            overlay: None,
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
        let size = (frame.width, frame.height);
        self.is_mouse_used = frame.overlaid == Some(View::ThirdPerson);
        if let Some(view) = frame.overlaid {
            self.overlay = Some(Overlay {
                view,
                size,
                pixels: frame.pixels.to_vec(),
            });
            return;
        }
        self.overlay = None;
        self.clear();
        let area = picture_area(self.size());
        self.painter.draw_picture(area, size, frame.pixels, true);
        self.finish(frame.tic);
    }

    /// Shows the level, if there is a new frame that belongs over it. From above, the mouse steers the player.
    pub fn show_level(&mut self, scene: &LevelScene, mouse: &mut Mouse) -> Option<Option<Steer>> {
        let overlay = self.overlay.take()?;
        let steer = if scene.is_running && overlay.view == View::ThirdPerson {
            self.third_person.steer(scene, mouse)
        } else {
            None
        };
        mouse.pressed = None;
        self.clear();
        let size = self.size();
        let window = [0.0, 0.0, size.0 as f32, size.1 as f32];
        let area = picture_area(size);
        if overlay.view == View::ThirdPerson {
            self.third_person.draw(&self.painter, scene, window);
        } else {
            self.first_person.draw(&self.painter, scene, window, area);
        }
        self.painter
            .draw_picture(area, overlay.size, &overlay.pixels, false);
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
