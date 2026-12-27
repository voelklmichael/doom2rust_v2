//! Things as upright pictures.
use crate::level::Level;
use crate::shapes::quad;
use crate::textures::{Batches, Key, Picture};
use doom_gl::{Vertex, vertex};
use doom_sim::prelude::Mobj;
use std::f32::consts::{PI, TAU};

/// The lump that shows a thing facing the direction `facing` to who looks in the direction `yaw`, and whether it is
/// mirrored.
pub fn sprite_of(level: &Level, mobj: &Mobj, facing: f32, yaw: f32) -> (usize, bool) {
    let assets = level.scene.assets;
    let frame = assets.sprite_frame(mobj.sprite, mobj.frame);
    let rotation = if frame.rotate {
        // 0 faces the camera, then counterclockwise in steps of 45 degrees
        let turns = (yaw + PI - facing) / TAU;
        ((turns.rem_euclid(1.0) * 8.0 + 0.5) as usize) % 8
    } else {
        0
    };
    let lump = assets.first_sprite_lump + frame.lump[rotation];
    (lump, frame.flip[rotation])
}

/// How far the feet of what stands may be below the floor.
const FEET: f32 = 10.0;

/// Whether a sprite is one of an explosion or the like, which goes far below where the thing is.
pub fn is_around(picture: Picture) -> bool {
    picture.height - picture.top > FEET
}

/// Moves the corners of a sprite to an eye until only a `part` of the way is left. It looks the same, but is in front of more.
pub fn bring_nearer(corners: &mut [Vertex], eye: [f32; 3], part: f32) {
    for corner in corners {
        for (at, eye) in corner.iter_mut().zip(eye) {
            *at = eye + (*at - eye) * part;
        }
    }
}

/// A sprite standing or flying at `position` over a `floor` and facing a camera that looks in the direction `yaw`, `stretch` times as high as it is.
pub fn stand(
    out: &mut Batches,
    (lump, is_mirrored): (usize, bool),
    picture: Picture,
    (position, floor): ([f32; 3], f32),
    (yaw, stretch): (f32, f32),
    color: [f32; 4],
) {
    let right = [yaw.sin(), -yaw.cos()];
    let (x0, x1) = (-picture.left, picture.width - picture.left);
    // the feet of some are below the floor, where they could not be seen
    let z0 = position[2] + (picture.top - picture.height) * stretch;
    let z0 = z0.max(floor - picture.margin * stretch);
    let z1 = z0 + picture.height * stretch;
    let (u0, u1) = if is_mirrored { (1.0, 0.0) } else { (0.0, 1.0) };
    let corner = |x: f32, z: f32, uv| {
        let at = [position[0] + right[0] * x, position[1] + right[1] * x, z];
        vertex(at, uv, color)
    };
    quad(
        out.entry(Key::Sprite(lump)).or_default(),
        [
            corner(x0, z0, [u0, 1.0]),
            corner(x1, z0, [u1, 1.0]),
            corner(x1, z1, [u1, 0.0]),
            corner(x0, z1, [u0, 0.0]),
        ],
    );
}
