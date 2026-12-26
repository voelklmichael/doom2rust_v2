//! Pieces of walls with their pictures.
use crate::geometry::{Point, distance};
use crate::level::{Level, Side};
use crate::shapes::{gray, quad};
use crate::textures::{Batches, Key, Textures};
use doom_gl::{Painter, vertex};

/// A picture on a wall: whose side it belongs to, and which texture.
pub type Paint<'a> = (&'a Side, usize);

/// Makes pieces of walls.
pub struct Faces<'a> {
    pub painter: &'a Painter,
    pub textures: &'a mut Textures,
    pub level: &'a Level<'a>,
}

impl Faces<'_> {
    /// An upright piece of wall between two heights, facing the right of the way from `a` to `b`. `top` tells for the
    /// height of the picture where its first row is. The picture is repeated unless it `hangs` there only once.
    pub fn add(
        &mut self,
        out: &mut Batches,
        (a, b): (Point, Point),
        (side, texture): Paint,
        (mut low, mut high): (f32, f32),
        top: impl Fn(f32) -> f32,
        hangs: bool,
    ) {
        if texture == 0 || high <= low {
            return;
        }
        let key = Key::Wall(texture);
        let picture = self.textures.get(self.painter, self.level, key);
        let top = top(picture.height) + side.y_offset;
        if hangs {
            (low, high) = (low.max(top - picture.height), high.min(top));
            if high <= low {
                return;
            }
        }
        let u0 = side.x_offset / picture.width;
        let u1 = u0 + distance(a, b) / picture.width;
        let (v0, v1) = ((top - low) / picture.height, (top - high) / picture.height);
        // walls running north-south are a bit brighter, as in the original
        let shade = if a[0] == b[0] {
            0.06
        } else if a[1] == b[1] {
            -0.06
        } else {
            0.0
        };
        let color = gray((side.light + shade).clamp(0.0, 1.0));
        let corner = |p: Point, z, uv| vertex([p[0], p[1], z], uv, color);
        quad(
            out.entry(key).or_default(),
            [
                corner(a, low, [u0, v0]),
                corner(b, low, [u1, v0]),
                corner(b, high, [u1, v1]),
                corner(a, high, [u0, v1]),
            ],
        );
    }
}
