//! Walls as they are: as high as the rooms, and without thickness.
use doom_gl::vertex;
use doom_level_3d::faces::Faces;
use doom_level_3d::geometry::Point;
use doom_level_3d::level::{Line, Side};
use doom_level_3d::shapes::quad;
use doom_level_3d::textures::{Batches, Key};
use doom_sim::prelude::LineFlags;

/// How far up the sky hides what is behind it.
const HIGH: f32 = 20000.0;

pub struct Walls<'a> {
    pub faces: Faces<'a>,
    /// The texture of the sky.
    pub sky: Key,
}

#[derive(Default)]
pub struct WallShapes {
    pub solid: Batches,
    /// Where walls below the sky end, nothing behind them can be seen.
    pub sky: Batches,
}

impl Walls<'_> {
    pub fn build(mut self, lines: &[Line]) -> WallShapes {
        let mut shapes = WallShapes::default();
        for line in lines {
            self.add(
                &mut shapes,
                (line.a, line.b),
                &line.front,
                line.back,
                line.flags,
            );
            if let Some(back) = line.back {
                self.add(
                    &mut shapes,
                    (line.b, line.a),
                    &back,
                    Some(line.front),
                    line.flags,
                );
            }
        }
        shapes
    }

    /// The side of a line that belongs to `near`.
    fn add(
        &mut self,
        shapes: &mut WallShapes,
        ends: (Point, Point),
        near: &Side,
        far: Option<Side>,
        flags: LineFlags,
    ) {
        let is_bottom_unpegged = flags.intersects(LineFlags::DONT_PEG_BOTTOM);
        let is_top_unpegged = flags.intersects(LineFlags::DONT_PEG_TOP);
        let out = &mut shapes.solid;
        let has_open_sky = near.has_sky && far.is_none_or(|far| !far.has_sky);
        if has_open_sky {
            let corner = |p: Point, z| vertex([p[0], p[1], z], [0.0; 2], [1.0; 4]);
            let (a, b, low) = (ends.0, ends.1, near.ceiling);
            quad(
                shapes.sky.entry(self.sky).or_default(),
                [
                    corner(a, low),
                    corner(b, low),
                    corner(b, low + HIGH),
                    corner(a, low + HIGH),
                ],
            );
        }
        let Some(far) = far else {
            let top = |picture| {
                if is_bottom_unpegged {
                    near.floor + picture
                } else {
                    near.ceiling
                }
            };
            let heights = (near.floor, near.ceiling);
            let paint = (near, near.middle);
            self.faces.add(out, ends, paint, heights, top, false);
            return;
        };
        if far.floor > near.floor {
            let top = if is_bottom_unpegged {
                near.ceiling
            } else {
                far.floor
            };
            let heights = (near.floor, far.floor.min(near.ceiling));
            let paint = (near, near.bottom);
            self.faces.add(out, ends, paint, heights, |_| top, false);
        }
        if far.ceiling < near.ceiling && !(near.has_sky && far.has_sky) {
            let top = |picture| {
                if is_top_unpegged {
                    near.ceiling
                } else {
                    far.ceiling + picture
                }
            };
            let heights = (far.ceiling.max(near.floor), near.ceiling);
            let paint = (near, near.top);
            self.faces.add(out, ends, paint, heights, top, false);
        }
        // grates and the like
        let (low, high) = (near.floor.max(far.floor), near.ceiling.min(far.ceiling));
        let top = |picture| {
            if is_bottom_unpegged {
                low + picture
            } else {
                high
            }
        };
        let paint = (near, near.middle);
        self.faces.add(out, ends, paint, (low, high), top, true);
    }
}
