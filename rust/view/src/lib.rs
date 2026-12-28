//! What a window or a canvas shows: frames of the engine, or the level in 3D with what the engine draws over it.
//! The desktop and the browser share it.
use doom_engine::{Art, Frame, LevelScene, Steer, View};
use doom_first_person_3d::FirstPerson3d;
use doom_gl::{Area, Painter};
use doom_level_3d::files::Files;
use doom_level_3d::monsters::Monsters;
use doom_third_person::{Mouse, ThirdPerson};
use doom_xbrz::{Border, Enlarger, Pixel};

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

pub struct Viewer {
    pub painter: Painter,
    pub third_person: ThirdPerson,
    first_person: FirstPerson3d,
    monsters: Monsters,
    upscaler: Upscaler,
    /// The last frame, if it was not upscaled.
    picture: Picture,
    /// The view of the level that belongs under it and is still to be shown.
    overlaid: Option<View>,
    is_upscaled: bool,
    /// Whether the level is shown from above and the mouse plays.
    pub is_mouse_used: bool,
}

impl Viewer {
    /// `files` may have finer pictures and models.
    pub fn new(painter: Painter, files: Option<Files>) -> Self {
        Self {
            monsters: Monsters::new(files.clone()),
            third_person: ThirdPerson::new(&painter, files.clone()),
            first_person: FirstPerson3d::new(&painter, files),
            painter,
            upscaler: Upscaler::new(),
            picture: Picture::default(),
            overlaid: None,
            is_upscaled: false,
            is_mouse_used: false,
        }
    }

    /// Takes a frame. True if it is all there is to see and is drawn now; else it is kept until [`Self::show_level`]
    /// draws the level under it.
    pub fn present(&mut self, frame: &Frame, size: (usize, usize)) -> bool {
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
        let is_whole = self.overlaid.is_none();
        if is_whole {
            self.clear(size);
            self.draw_picture(size, true);
        }
        is_whole
    }

    /// Draws the last frame, over what is there or as a whole picture.
    fn draw_picture(&self, size: (usize, usize), is_whole: bool) {
        let area = picture_area(size);
        let Picture { size, pixels } = if self.is_upscaled {
            &self.upscaler.large
        } else {
            &self.picture
        };
        self.painter.draw_picture(area, *size, pixels, is_whole);
    }

    /// Loads the models that the level needs, if they are shown.
    pub fn prepare(&mut self, scene: &LevelScene) {
        if self.overlaid.is_some() && scene.art == Art::Hd {
            self.monsters.prepare(&self.painter, scene);
        }
    }

    /// Draws the level, if there is a new frame that belongs over it. From above, the mouse steers the player.
    pub fn show_level(
        &mut self,
        scene: &LevelScene,
        mouse: &mut Mouse,
        size: (usize, usize),
    ) -> Option<Option<Steer>> {
        let view = self.overlaid.take()?;
        let steer = if scene.is_running && view == View::ThirdPerson {
            self.third_person.steer(scene, mouse)
        } else {
            None
        };
        mouse.pressed = None;
        self.clear(size);
        let window = [0.0, 0.0, size.0 as f32, size.1 as f32];
        let area = picture_area(size);
        let monsters = &mut self.monsters;
        if view == View::ThirdPerson {
            (self.third_person).draw(&self.painter, monsters, scene, window, area);
        } else {
            (self.first_person).draw(&self.painter, monsters, scene, window, area);
        }
        if !self.is_upscaled {
            self.draw_picture(size, false);
        }
        Some(steer)
    }

    fn clear(&self, (width, height): (usize, usize)) {
        self.painter
            .set_area([0.0, 0.0, width as f32, height as f32]);
        self.painter.clear([0.0; 3]);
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
