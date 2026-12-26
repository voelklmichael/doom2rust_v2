//! Things that are more than a flat picture: barrels, and models from a folder.
use crate::shapes::{gray, quad};
use crate::textures::{Batches, Key};
use doom_gl::vertex;
use doom_sim::prelude::{Mobj, StateId};
use std::f32::consts::TAU;
use std::path::Path;

/// The models, as far as the folder has them.
#[derive(Default)]
pub struct Models {
    /// Position, texture coordinates and shade of each corner.
    pub barrel: Option<Vec<[f32; 6]>>,
    pub zombie: Option<Zombie>,
}

impl Models {
    pub fn load(folder: Option<&Path>) -> Self {
        let Some(folder) = folder.map(|folder| folder.join("props")) else {
            return Self::default();
        };
        let zombie = std::fs::read(folder.join("zombie.mesh")).ok();
        let zombie = zombie.and_then(|data| {
            let zombie = Zombie::parse(&data);
            if zombie.is_none() {
                eprintln!("zombie.mesh: not as expected, keeping the sprites");
            }
            zombie
        });
        Self {
            barrel: std::fs::read(folder.join("barrel.mesh"))
                .ok()
                .map(|data| corners(&data)),
            zombie,
        }
    }
}

/// Six numbers for each corner of a triangle.
fn corners(data: &[u8]) -> Vec<[f32; 6]> {
    let corner = |c: &[u8; 24]| {
        std::array::from_fn(|i| f32::from_le_bytes(std::array::from_fn(|k| c[4 * i + k])))
    };
    data.as_chunks::<24>().0.iter().map(corner).collect()
}

/// Where a point of a model is that stands at `position` and is turned by `angle`.
fn placed([x, y, z]: [f32; 3], position: [f32; 3], (sin, cos): (f32, f32)) -> [f32; 3] {
    [
        position[0] + x * cos - y * sin,
        position[1] + x * sin + y * cos,
        position[2] + z,
    ]
}

/// The barrel model.
pub fn barrel_model(
    out: &mut Batches,
    mesh: &[[f32; 6]],
    position: [f32; 3],
    angle: f32,
    light: f32,
) {
    let turn = angle.sin_cos();
    let light = gray(light)[0];
    out.entry(Key::Barrel)
        .or_default()
        .extend(mesh.iter().map(|&[x, y, z, u, v, shade]| {
            let c = light * shade;
            vertex(placed([x, y, z], position, turn), [u, v], [c, c, c, 1.0])
        }));
}

/// A round barrel, wrapped in the picture of the sprite.
pub fn barrel(out: &mut Batches, side: Key, position: [f32; 3], light: f32) {
    const SEGMENTS: usize = 20;
    const RADIUS: f32 = 11.0;
    const HEIGHT: f32 = 30.0;
    let light = gray(light)[0];
    let at = |i: usize, radius: f32, z: f32| {
        let turn = (i as f32 / SEGMENTS as f32 * TAU).sin_cos();
        placed([radius, 0.0, z], position, turn)
    };
    // the picture forwards around one half and backwards around the other, so there is no seam;
    // its edges and the painted lid at the top are left out
    let u = |i: usize| {
        let turn = i as f32 / SEGMENTS as f32 * 2.0;
        0.08 + 0.84 * if turn <= 1.0 { turn } else { 2.0 - turn }
    };
    for i in 0..SEGMENTS {
        // lit from one side to look round
        let turn = (i as f32 + 0.5) / SEGMENTS as f32 * TAU;
        let shade = light * (0.75 + 0.25 * (turn + 2.2).cos());
        let c = [shade, shade, shade, 1.0];
        quad(
            out.entry(side).or_default(),
            [
                vertex(at(i, RADIUS, 0.0), [u(i), 0.93], c),
                vertex(at(i + 1, RADIUS, 0.0), [u(i + 1), 0.93], c),
                vertex(at(i + 1, RADIUS, HEIGHT), [u(i + 1), 0.22], c),
                vertex(at(i, RADIUS, HEIGHT), [u(i), 0.22], c),
            ],
        );
    }
    // the lid: a metal rim around the green stuff
    for (radius, z, [r, g, b]) in [
        (RADIUS, HEIGHT, [0.55, 0.55, 0.45]),
        (RADIUS * 0.75, HEIGHT + 0.3, [0.2, 0.62, 0.12]),
    ] {
        let c = [r * light, g * light, b * light, 1.0];
        let corner = |p: [f32; 3]| vertex(p, [0.0, 0.0], c);
        let centre = corner([position[0], position[1], position[2] + z]);
        let lid = out.entry(Key::White).or_default();
        for i in 0..SEGMENTS {
            lid.extend([
                centre,
                corner(at(i, radius, z)),
                corner(at(i + 1, radius, z)),
            ]);
        }
    }
}

/// What a zombieman is doing.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
enum Clip {
    Idle,
    Walk,
    Shoot,
    Hit,
    Death,
}

/// How long the standing animation takes, in tics.
const IDLE_TICS: i32 = 70;

/// The clip that shows a zombieman, and how far through it he is (0 to 1); standing has no end and is always 0.
/// None for other things, and for the states that only the sprites can show: bursting apart, and rising again.
fn pose(mobj: &Mobj) -> Option<(Clip, f32)> {
    let state = mobj.state?;
    // the states of each clip, in order, with their lengths
    let through = |first: StateId, lengths: &[i32]| {
        let number = (state as usize).checked_sub(first as usize)?;
        let length = *lengths.get(number)?;
        let done = lengths[..number].iter().sum::<i32>() + (length - mobj.tics).clamp(0, length);
        Some(done as f32 / lengths.iter().sum::<i32>() as f32)
    };
    if matches!(state, StateId::PossStnd | StateId::PossStnd2) {
        Some((Clip::Idle, 0.0))
    } else if let Some(t) = through(StateId::PossRun1, &[4; 8]) {
        Some((Clip::Walk, t))
    } else if let Some(t) = through(StateId::PossAtk1, &[10, 8, 8]) {
        Some((Clip::Shoot, t))
    } else if let Some(t) = through(StateId::PossPain, &[3, 3]) {
        Some((Clip::Hit, t))
    } else if state == StateId::PossDie5 {
        Some((Clip::Death, 1.0))
    } else {
        through(StateId::PossDie1, &[5; 4]).map(|t| (Clip::Death, t))
    }
}

/// The zombieman's animations, baked: every frame is a list of triangle corners.
pub struct Zombie {
    /// Position in map units (facing +x, z up) and colour.
    frames: Vec<[f32; 6]>,
    corners: usize,
    /// First frame and number of frames of each [`Clip`], in its order.
    clips: [(usize, usize); 5],
}

impl Zombie {
    /// `u32` corners per frame, `u32` clips (5), the frames of each, then the corners.
    fn parse(data: &[u8]) -> Option<Self> {
        let (header, body) = data.split_at_checked(28)?;
        let word =
            |i: usize| u32::from_le_bytes(std::array::from_fn(|k| header[4 * i + k])) as usize;
        let mut first = 0;
        let clips = std::array::from_fn(|i| {
            let count = word(2 + i);
            first += count;
            (first - count, count)
        });
        let per_frame = word(0);
        let is_whole = body.len() == first * per_frame * 24;
        (word(1) == 5 && clips.iter().all(|clip| clip.1 > 0) && is_whole).then(|| Self {
            frames: corners(body),
            corners: per_frame,
            clips,
        })
    }

    /// The corners of the frame `phase` (0 to 1) of the way through `clip`.
    fn frame(&self, clip: Clip, phase: f32) -> &[[f32; 6]] {
        let (first, count) = self.clips[clip as usize];
        let number = match clip {
            // these go round
            Clip::Idle | Clip::Walk => (phase * count as f32) as usize % count,
            _ => (phase * (count - 1) as f32).round() as usize,
        };
        let start = (first + number.min(count - 1)) * self.corners;
        &self.frames[start..start + self.corners]
    }

    /// Draws a zombieman; false if the model cannot show what this thing is doing.
    pub fn draw(
        &self,
        out: &mut Batches,
        mobj: &Mobj,
        position: [f32; 3],
        angle: f32,
        light: f32,
        time: i32,
    ) -> bool {
        let Some((clip, mut phase)) = pose(mobj) else {
            return false;
        };
        if clip == Clip::Idle {
            // not all in step
            let tics = time + position[0] as i32 * 23 + position[1] as i32;
            phase = tics.rem_euclid(IDLE_TICS) as f32 / IDLE_TICS as f32;
        }
        let turn = angle.sin_cos();
        let light = gray(light)[0];
        let corners = self.frame(clip, phase).iter();
        out.entry(Key::White)
            .or_default()
            .extend(corners.map(|&[x, y, z, r, g, b]| {
                let c = [light * r, light * g, light * b, 1.0];
                vertex(placed([x, y, z], position, turn), [0.0, 0.0], c)
            }));
        true
    }
}
