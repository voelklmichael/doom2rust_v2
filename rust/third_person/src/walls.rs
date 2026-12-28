//! Walls with a thickness: blocks for solid ones, and slabs over openings.
use doom_gl::vertex;
use doom_level_3d::faces::{Faces, Paint};
use doom_level_3d::geometry::{Point, distance, outward, right_of};
use doom_level_3d::level::{Line, Side};
use doom_level_3d::shapes::quad;
use doom_level_3d::textures::{Batches, Key};
use doom_sim::prelude::LineFlags;
use std::collections::HashMap;

const THICKNESS: f32 = 24.0;
/// What is left of a wall when the camera is behind it.
const STUB: f32 = 24.0;
/// Half the thickness of a door.
const DOOR_HALF: f32 = 8.0;
/// No wall is drawn taller.
const TALL: f32 = 128.0;
/// Nor lower, if it is solid: door frames have no height of their own while the door is shut.
const LOW: f32 = 72.0;
/// The tops of walls, if there is no picture for them.
const CAP: [f32; 3] = [0.52, 0.47, 0.40];
/// How much of the hue of their wall they have. They stay about as bright as `CAP`, so that one sees where the walls are.
const HUE: f32 = 0.65;
/// The top of walls of red and blue fire. Their mean color is a purple that is nowhere in them.
const FIRE_CAP: [f32; 3] = [0.42, 0.08, 0.06];

/// The top of a wall that has the mean color `tone`.
fn cap_color(tone: [f32; 3]) -> [f32; 3] {
    let [red, green, blue] = tone;
    if red.min(blue) > 2.0 * green {
        return FIRE_CAP;
    }
    let brightness = |[r, g, b]: [f32; 3]| 0.3 * r + 0.59 * g + 0.11 * b;
    let scale = brightness(CAP) / brightness(tone).max(0.08);
    [0, 1, 2].map(|i| CAP[i] * (1.0 - HUE) + (tone[i] * scale).min(0.8) * HUE)
}

/// Builds the walls of a level, for a camera above the spot `eye`.
pub struct Walls<'a> {
    pub faces: Faces<'a>,
    pub eye: Point,
}

/// Where the solid walls that meet at a corner go.
#[derive(Default)]
struct Corners {
    starting: HashMap<(u32, u32), Point>,
    ending: HashMap<(u32, u32), Point>,
}

fn bits(p: Point) -> (u32, u32) {
    (p[0].to_bits(), p[1].to_bits())
}

impl Corners {
    fn new(lines: &[Line]) -> Self {
        let mut corners = Self::default();
        for line in lines.iter().filter(|line| line.back.is_none()) {
            let out = outward(line.a, line.b);
            corners.starting.insert(bits(line.a), out);
            corners.ending.insert(bits(line.b), out);
        }
        corners
    }

    /// The outer ends of a wall along `line`, so that walls which meet join up.
    fn outer(&self, line: &Line) -> (Point, Point) {
        // no deeper than half the wall is long, so that pillars are not overfilled
        let thickness = THICKNESS.min(distance(line.a, line.b) / 2.0);
        let out = outward(line.a, line.b);
        let end = |p: Point, neighbour: Option<&Point>| {
            let other = neighbour.copied().unwrap_or(out);
            let d = 1.0 + out[0] * other[0] + out[1] * other[1];
            let miter = |i: usize| {
                if d < 0.5 {
                    out[i]
                } else {
                    (out[i] + other[i]) / d
                }
            };
            [p[0] + miter(0) * thickness, p[1] + miter(1) * thickness]
        };
        (
            end(line.a, self.ending.get(&bits(line.a))),
            end(line.b, self.starting.get(&bits(line.b))),
        )
    }
}

/// The walls of a level, ready to be drawn.
pub struct WallShapes {
    pub open: Batches,
    /// Those that stand between the camera and the player, who has to show through.
    pub blocking: Batches,
}

impl Walls<'_> {
    /// All `lines` that were `seen`, for a player at `player`.
    pub fn build(&mut self, lines: &[Line], seen: &[bool], player: Point) -> WallShapes {
        let corners = Corners::new(lines);
        let (mut open, mut blocking) = (Batches::new(), Batches::new());
        for (line, _) in lines.iter().zip(seen).filter(|(_, is_seen)| **is_seen) {
            let mut shapes = Batches::new();
            self.add(&mut shapes, line, &corners);
            for (key, triangles) in shapes {
                for quad in triangles.as_chunks::<6>().0 {
                    // The first edge of a quad has the front on its right: a wall can only hide the player if they are
                    // behind it. The tops of solid walls stay whole.
                    let a = [quad[0][0], quad[0][1]];
                    let b = [quad[1][0], quad[1][1]];
                    let is_open = key == Key::Cap || (key != Key::Lintel && right_of(a, b, player));
                    let batches = if is_open { &mut open } else { &mut blocking };
                    batches.entry(key).or_default().extend(quad);
                }
            }
        }
        WallShapes { open, blocking }
    }

    fn add(&mut self, out: &mut Batches, line: &Line, corners: &Corners) {
        let Some(back) = line.back else {
            self.solid(out, line, corners);
            return;
        };
        let front = line.front;
        let is_bottom_unpegged = line.flags.intersects(LineFlags::DONT_PEG_BOTTOM);
        for (ends, near, far) in [
            ((line.a, line.b), front, back),
            ((line.b, line.a), back, front),
        ] {
            let top = if is_bottom_unpegged {
                near.ceiling
            } else {
                far.floor
            };
            let step = (near.floor, far.floor);
            self.faces
                .add(out, ends, (&near, near.bottom), step, |_| top, false);
            if far.ceiling < near.ceiling && !(near.has_sky && far.has_sky) {
                self.arch(out, ends, &near, &far, line.flags);
            }
            // grates and the like
            let (low, high) = (near.floor.max(far.floor), near.ceiling.min(far.ceiling));
            let top = |height| {
                if is_bottom_unpegged {
                    low + height
                } else {
                    high
                }
            };
            self.faces
                .add(out, ends, (&near, near.middle), (low, high), top, true);
        }
    }

    /// A wall with nothing behind it: a block, cut down to a stub when the camera is behind it.
    fn solid(&mut self, out: &mut Batches, line: &Line, corners: &Corners) {
        let Line { a, b, front, .. } = *line;
        let height = if right_of(a, b, self.eye) {
            (front.ceiling - front.floor).clamp(LOW, TALL)
        } else {
            STUB
        };
        let (outer_a, outer_b) = corners.outer(line);
        let is_unpegged = line.flags.intersects(LineFlags::DONT_PEG_BOTTOM);
        let top = |picture| {
            if is_unpegged {
                front.floor + picture
            } else {
                front.ceiling
            }
        };
        let heights = (front.floor, front.floor + height);
        let around = [a, b, outer_b, outer_a];
        self.block(out, Key::Cap, around, (&front, front.middle), heights, top);
    }

    /// The wall above an opening, from the lower ceiling up: a slab reaching over the lower side.
    fn arch(
        &mut self,
        out: &mut Batches,
        (a, b): (Point, Point),
        near: &Side,
        far: &Side,
        flags: LineFlags,
    ) {
        let low = far.ceiling;
        let high = near.ceiling.min(near.floor.max(far.floor) + TALL);
        if near.top == 0 || high <= low {
            return;
        }
        // a shut door gets a slab from each side, which have to share its depth
        let depth = if far.ceiling <= far.floor {
            DOOR_HALF
        } else {
            THICKNESS
        };
        let n = outward(a, b);
        let over = |p: Point| [p[0] + n[0] * depth, p[1] + n[1] * depth];
        let is_unpegged = flags.intersects(LineFlags::DONT_PEG_TOP);
        let top = |picture| {
            if is_unpegged {
                near.ceiling
            } else {
                low + picture
            }
        };
        let around = [a, b, over(b), over(a)];
        self.block(out, Key::Lintel, around, (near, near.top), (low, high), top);
    }

    /// Four faces and the top. `around` starts with the front.
    fn block(
        &mut self,
        out: &mut Batches,
        cap: Key,
        around: [Point; 4],
        paint: Paint,
        (low, high): (f32, f32),
        top: impl Fn(f32) -> f32,
    ) {
        let [a, b, c, d] = around;
        for ends in [(a, b), (c, d), (d, a), (b, c)] {
            self.faces.add(out, ends, paint, (low, high), &top, false);
        }
        // the picture on top runs along the wall
        let length = distance(a, b) / 128.0;
        let light = 0.6 + 0.4 * paint.0.light;
        let color = if self.faces.textures.has_cap() {
            [light, light, light, 1.0]
        } else {
            let tone = self.faces.textures.tone(self.faces.level, paint.1);
            let [r, g, b] = cap_color(tone);
            [r * light, g * light, b * light, 1.0]
        };
        let corner = |p: Point, uv| vertex([p[0], p[1], high], uv, color);
        quad(
            out.entry(cap).or_default(),
            [
                corner(a, [0.0, 0.0]),
                corner(b, [length, 0.0]),
                corner(c, [length, 1.0]),
                corner(d, [0.0, 1.0]),
            ],
        );
    }
}
