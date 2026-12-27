//! Barrels, which are more than a flat picture.
use crate::shapes::{gray, quad};
use crate::textures::{Batches, Key};
use doom_gl::vertex;
use std::f32::consts::TAU;
use std::path::Path;

/// The models, as far as the folder has them.
#[derive(Default)]
pub struct Models {
    /// Position, texture coordinates and shade of each corner.
    pub barrel: Option<Vec<[f32; 6]>>,
}

impl Models {
    pub fn load(folder: Option<&Path>) -> Self {
        let Some(folder) = folder.map(|folder| folder.join("props")) else {
            return Self::default();
        };
        Self {
            barrel: std::fs::read(folder.join("barrel.mesh"))
                .ok()
                .map(|data| corners(&data)),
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
