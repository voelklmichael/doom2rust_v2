//! Floors and ceilings: collected while the walls are drawn, and then filled (C: r_plane.c).
use crate::prelude::*;
use crate::r_draw::{Light, Span};
use crate::renderer::Scene;
use crate::types::*;

/// The rows of a plane that are seen in a column, from `top` to `bottom`.
#[derive(Clone, Copy)]
pub struct Rows {
    pub top: u8,
    pub bottom: u8,
}

impl Rows {
    const NONE: Rows = Rows {
        top: 0xff,
        bottom: 0,
    };

    fn is_empty(self) -> bool {
        self.top > self.bottom
    }

    /// Those that are not among `others`.
    fn without(self, others: Rows) -> impl Iterator<Item = usize> {
        let (top, end) = (self.top as usize, self.bottom as usize + 1);
        let above = end.min(others.top as usize);
        let below = top.max(above).max(others.bottom as usize + 1);
        (top..above).chain(below..end)
    }
}

/// What all parts of a floor or ceiling have in common. Even far apart they are drawn as one.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Surface {
    pub height: Fixed,
    pub flat: usize,
    pub sector_light: i32,
}

/// The visible parts of a floor or ceiling, at most one in each column.
pub struct Visplane {
    pub surface: Surface,
    /// The range of columns that has parts.
    first: i32,
    last: i32,
    rows: [Rows; SCREENWIDTH as usize],
}

impl Visplane {
    fn new(surface: Surface, first: i32, last: i32) -> Self {
        Self {
            surface,
            first,
            last,
            rows: [Rows::NONE; SCREENWIDTH as usize],
        }
    }

    /// Whether none of these columns has a part yet.
    fn is_free(&self, first: i32, last: i32) -> bool {
        first > last
            || self.rows[first as usize..=last as usize]
                .iter()
                .all(|rows| rows.is_empty())
    }

    /// The columns from the first to the last one that has a part.
    pub fn columns(&self) -> impl Iterator<Item = (i32, Rows)> {
        (self.first..=self.last).map(|x| (x, self.rows[x as usize]))
    }
}

/// The planes seen in a frame.
#[derive(Default)]
pub struct Planes(Vec<Visplane>);

impl Planes {
    /// How many planes vanilla has room for.
    const MAX: usize = 128;

    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// The first plane of a surface.
    fn find(&mut self, surface: Surface) -> usize {
        if let Some(found) = self.0.iter().position(|plane| plane.surface == surface) {
            return found;
        }
        if self.0.len() == Self::MAX {
            panic!("R_FindPlane: no more visplanes");
        }
        self.0.push(Visplane::new(surface, SCREENWIDTH, -1));
        self.0.len() - 1
    }

    /// Makes room for parts in these columns: in `plane`, or in a new one of the same surface if it has
    /// parts there already. Returns the plane that got it.
    pub fn reserve(&mut self, plane: usize, first: i32, last: i32) -> usize {
        let old = &mut self.0[plane];
        if old.is_free(first.max(old.first), last.min(old.last)) {
            old.first = first.min(old.first);
            old.last = last.max(old.last);
            return plane;
        }
        let surface = old.surface;
        if self.0.len() == Self::MAX {
            panic!("R_CheckPlane: no more visplanes");
        }
        self.0.push(Visplane::new(surface, first, last));
        self.0.len() - 1
    }

    pub fn set_rows(&mut self, plane: usize, x: usize, top: i32, bottom: i32) {
        if top <= bottom {
            self.0[plane].rows[x] = Rows {
                top: top as u8,
                bottom: bottom as u8,
            };
        }
    }
}

/// How the flat of a plane is drawn.
struct FlatStyle {
    lump: usize,
    /// How far above or below the eye it is.
    height: Fixed,
    light_level: i32,
    /// How far to go in the flat for each column, at a distance of one unit.
    step: (Fixed, Fixed),
}

impl Scene<'_> {
    /// The plane that gets the visible parts of a surface.
    pub fn find_plane(&mut self, mut surface: Surface) -> usize {
        if surface.flat == self.assets.sky_flat {
            // the sky looks the same everywhere
            surface.height = Fixed(0);
            surface.sector_light = 0;
        }
        self.view.planes.find(surface)
    }

    pub fn draw_planes(&mut self) {
        if self.view.plane.lastopening > (SCREENWIDTH * 64) as isize {
            panic!(
                "R_DrawPlanes: opening overflow ({})",
                self.view.plane.lastopening
            );
        }
        let planes = core::mem::take(&mut self.view.planes);
        for plane in &planes.0 {
            if plane.surface.flat == self.assets.sky_flat {
                self.draw_sky(plane);
            } else {
                self.draw_plane(plane);
            }
        }
        // keeps its memory for the next frame
        self.view.planes = planes;
    }

    /// Fills a plane row by row, as all of a row is at the same distance.
    fn draw_plane(&mut self, plane: &Visplane) {
        let pov = &self.view.pov;
        let right = pov.angle - ANG90;
        let scale = self.view.window.center_x;
        let style = FlatStyle {
            lump: self.assets.flat_lump(plane.surface.flat),
            height: (plane.surface.height - pov.z).wrapping_abs(),
            light_level: pov.light_level(plane.surface.sector_light, 0),
            step: (right.cos() / scale, -(right.sin() / scale)),
        };
        // the column where each row that goes on began
        let mut starts = [0; SCREENHEIGHT as usize];
        let mut previous = Rows::NONE;
        for (x, rows) in plane.columns().chain([(plane.last + 1, Rows::NONE)]) {
            for y in previous.without(rows) {
                self.draw_flat_row(&style, y, starts[y], x - 1);
            }
            for y in rows.without(previous) {
                starts[y] = x;
            }
            previous = rows;
        }
    }

    fn draw_flat_row(&mut self, style: &FlatStyle, y: usize, x1: i32, x2: i32) {
        let window = &self.view.window;
        let pov = &self.view.pov;
        if x2 < x1 || x1 < 0 || x2 >= window.columns || y as i32 > window.height {
            panic!("R_MapPlane: {x1}, {x2} at {y}");
        }
        let distance = style.height * window.row_distance[y];
        let start_distance = distance * window.column_stretch[x1 as usize];
        let angle = pov.angle + window.x_to_angle[x1 as usize];
        self.draw_span(&Span {
            y: y as i32,
            x1,
            x2,
            flat: style.lump,
            start: (
                pov.x + angle.cos() * start_distance,
                -pov.y - angle.sin() * start_distance,
            ),
            step: (distance * style.step.0, distance * style.step.1),
            light: pov
                .fixed_light
                .unwrap_or_else(|| Light::at_distance(style.light_level, distance)),
        });
    }
}

/// Resets what the walls of the last frame left open.
pub fn clear_clips(s: &mut Scene) {
    let height = s.view.window.height as i16;
    let plane = &mut s.view.plane;
    plane.floorclip.fill(height);
    plane.ceilingclip.fill(-1);
    plane.clipmem[CLIP_NEGONE as usize..CLIP_SCREENH as usize].fill(-1);
    plane.clipmem[CLIP_SCREENH as usize..CLIP_BOT as usize].fill(height);
    plane.lastopening = CLIP_OPENINGS;
}

/// Stands for "no clip array".
pub const CLIP_NULL: isize = isize::MIN;
/// Layout of `PlaneState::clipmem`: openings, then the fixed clip arrays of r_things.
pub const CLIP_OPENINGS: isize = 0;
pub const CLIP_NEGONE: isize = 20480;
pub const CLIP_SCREENH: isize = CLIP_NEGONE + 320;
pub const CLIP_BOT: isize = CLIP_SCREENH + 320;
pub const CLIP_TOP: isize = CLIP_BOT + 320;
pub const CLIP_LEN: usize = (CLIP_TOP + 320) as usize;

pub struct PlaneState {
    /// openings (`CLIP_OPENINGS..`) followed by negonearray, screenheightarray, clipbot, cliptop
    pub clipmem: [i16; CLIP_LEN],
    pub lastopening: isize,
    pub floorclip: [i16; 320],
    pub ceilingclip: [i16; 320],
}
impl PlaneState {
    pub const fn new() -> Self {
        Self {
            clipmem: [0; CLIP_LEN],
            lastopening: 0,
            floorclip: [0; 320],
            ceilingclip: [0; 320],
        }
    }
}
