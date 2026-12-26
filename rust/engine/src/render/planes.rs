//! Floors and ceilings: collected while the walls are drawn, and then filled (C: r_plane.c).
use crate::prelude::*;
use crate::render::draw::{FlatPath, Light, Span};
use crate::render::scene::Scene;
use crate::render::view::{ViewWindow, Viewpoint};
use crate::render::walls::Walls;

/// The rows of a plane that are seen in a column, from `top` to `bottom`.
#[derive(Clone, Copy)]
pub struct Rows {
    pub top: u16,
    pub bottom: u16,
}

impl Rows {
    const NONE: Rows = Rows {
        top: u16::MAX,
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
pub struct VisiblePlane {
    surface: Surface,
    /// The range of columns that has parts.
    first: i32,
    last: i32,
    rows: Vec<Rows>,
}

impl VisiblePlane {
    fn new(surface: Surface, columns: i32, first: i32, last: i32) -> Self {
        Self {
            surface,
            first,
            last,
            rows: vec![Rows::NONE; columns as usize],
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
pub struct Planes {
    planes: Vec<VisiblePlane>,
    /// How many columns the view has.
    columns: i32,
    max: usize,
}

impl Planes {
    /// How many planes vanilla has room for.
    pub const MAX: usize = 128;

    pub fn clear(&mut self, columns: i32, max: usize) {
        self.planes.clear();
        self.columns = columns;
        self.max = max;
    }

    /// The first plane of a surface.
    fn find(&mut self, surface: Surface) -> usize {
        if let Some(found) = self
            .planes
            .iter()
            .position(|plane| plane.surface == surface)
        {
            return found;
        }
        if self.planes.len() == self.max {
            panic!("R_FindPlane: no more visplanes");
        }
        self.planes
            .push(VisiblePlane::new(surface, self.columns, self.columns, -1));
        self.planes.len() - 1
    }

    /// Makes room for parts in these columns: in `plane`, or in a new one of the same surface if it has
    /// parts there already. Returns the plane that got it.
    pub fn reserve(&mut self, plane: usize, first: i32, last: i32) -> usize {
        let old = &mut self.planes[plane];
        if old.is_free(first.max(old.first), last.min(old.last)) {
            old.first = first.min(old.first);
            old.last = last.max(old.last);
            return plane;
        }
        let surface = old.surface;
        if self.planes.len() == self.max {
            panic!("R_CheckPlane: no more visplanes");
        }
        self.planes
            .push(VisiblePlane::new(surface, self.columns, first, last));
        self.planes.len() - 1
    }

    pub fn set_rows(&mut self, plane: usize, x: usize, top: i32, bottom: i32) {
        if top <= bottom {
            self.planes[plane].rows[x] = Rows {
                top: top as u16,
                bottom: bottom as u16,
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

/// The path through a flat in a row that is `distance` away in the middle of the view, from column `x1`
/// on. Vanilla's steps are too coarse for a finer picture: at the end of a row they are off by some pixels
/// of the flat.
fn exact_path(window: &ViewWindow, pov: &Viewpoint, distance: Fixed, x1: i32) -> FlatPath {
    let along = |direction: Fixed| distance.0 as i64 * direction.0 as i64;
    let (sin, cos) = (along(pov.angle.sin()), along(pov.angle.cos()));
    // the middle column looks straight ahead, and `middle` columns beside it are 45 degrees
    let middle = window.columns as i64 / 2;
    let from_middle = x1 as i64 - middle;
    // the y axis of flats points down
    FlatPath::exact(
        [
            ((pov.x.0 as i64) << FRACBITS) + cos + sin * from_middle / middle,
            -((pov.y.0 as i64) << FRACBITS) - sin + cos * from_middle / middle,
        ],
        [sin / middle, cos / middle],
    )
}

impl Scene<'_> {
    /// The plane that gets the visible parts of a surface.
    pub fn find_plane(&mut self, mut surface: Surface) -> usize {
        if surface.flat == self.assets.surfaces.sky_flat {
            // the sky looks the same everywhere
            surface.height = Fixed(0);
            surface.sector_light = 0;
        }
        self.view.planes.find(surface)
    }

    pub fn draw_planes(&mut self) {
        let openings = self.view.walls.openings.len();
        if openings > self.view.limit(Walls::MAX_OPENINGS) {
            panic!("R_DrawPlanes: opening overflow ({openings})");
        }
        let planes = core::mem::take(&mut self.view.planes);
        for plane in &planes.planes {
            if plane.surface.flat == self.assets.surfaces.sky_flat {
                self.draw_sky(plane);
            } else {
                self.draw_plane(plane);
            }
        }
        // keeps its memory for the next frame
        self.view.planes = planes;
    }

    /// Fills a plane row by row, as all of a row is at the same distance.
    fn draw_plane(&mut self, plane: &VisiblePlane) {
        let pov = &self.view.pov;
        let right = pov.angle - ANG90;
        let scale = self.view.window.center_x;
        let style = FlatStyle {
            lump: self.assets.flat_lump(plane.surface.flat),
            height: (plane.surface.height - pov.z).abs(),
            light_level: pov.light_level(plane.surface.sector_light, 0),
            step: (right.cos() / scale, -(right.sin() / scale)),
        };
        // the column where each row that goes on began
        let mut starts = vec![0; self.view.window.rows as usize];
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
        if x2 < x1 || x1 < 0 || x2 >= window.columns || y as i32 > window.rows {
            panic!("R_MapPlane: {x1}, {x2} at {y}");
        }
        let distance = style.height * window.row_distance[y];
        let path = if window.scale == 1 {
            let start_distance = distance * window.column_stretch[x1 as usize];
            let angle = pov.angle + window.x_to_angle[x1 as usize];
            FlatPath::packed(
                (
                    pov.x + angle.cos() * start_distance,
                    -pov.y - angle.sin() * start_distance,
                ),
                (distance * style.step.0, distance * style.step.1),
            )
        } else {
            exact_path(window, pov, distance, x1)
        };
        self.draw_span(&Span {
            y: y as i32,
            x1,
            x2,
            flat: style.lump,
            path,
            light: pov
                .fixed_light
                .unwrap_or_else(|| Light::at_distance(style.light_level, distance)),
        });
    }
}
