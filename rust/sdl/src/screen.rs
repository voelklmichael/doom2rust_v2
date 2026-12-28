//! The window, and what is shown in it.
use crate::testing::Shot;
use doom_engine::{Frame, LevelScene, Steer};
use doom_gl::Painter;
use doom_level_3d::files::Files;
use doom_third_person::{Mouse, key_at};
use doom_view::Viewer;
use sdl2::VideoSubsystem;
use sdl2::video::{GLContext, GLProfile, Window};
use std::path::PathBuf;
use std::time::{Duration, Instant};

pub struct Screen {
    pub window: Window,
    pub viewer: Viewer,
    /// The time it took to load models, which the clock of the game leaves out.
    pub loading: Duration,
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
            viewer: Viewer::new(painter, textures.map(Files::folder)),
            window,
            loading: Duration::ZERO,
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
        let size = self.size();
        if self.viewer.present(frame, size) {
            self.finish(frame.tic);
        }
    }

    /// Shows the level, if there is a new frame that belongs over it. From above, the mouse steers the player.
    pub fn show_level(&mut self, scene: &LevelScene, mouse: &mut Mouse) -> Option<Option<Steer>> {
        let start = Instant::now();
        self.viewer.prepare(scene);
        self.loading += start.elapsed();
        let size = self.size();
        let steer = self.viewer.show_level(scene, mouse, size)?;
        self.finish(scene.world.gametic);
        Some(steer)
    }

    /// The weapon key for a click at a spot in the window (from the top left), if the HUD has a weapon there.
    pub fn key_at(&self, x: i32, y: i32) -> Option<u8> {
        key_at((x, y), self.window.size())
    }

    fn finish(&mut self, tic: i32) {
        if let Some(shot) = &self.shot {
            let size = self.size();
            shot.take(tic, size, || self.viewer.painter.read(size));
        }
        self.window.gl_swap_window();
    }
}

/// The painter for the context that was just created.
#[expect(unsafe_code, reason = "only here it is known that there is a context")]
fn new_painter(video: &VideoSubsystem) -> Result<Painter, String> {
    // SAFETY: the context of the window was made current when it was created; `Screen` keeps it, and there is no other
    unsafe { Painter::new(|name| video.gl_get_proc_address(name).cast()) }
}
