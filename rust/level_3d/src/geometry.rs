//! Points, lines and polygons on the ground, in map units.
use std::f32::consts::{PI, TAU};

pub type Point = [f32; 2];

pub fn distance(a: Point, b: Point) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

pub fn right_of(a: Point, b: Point, p: Point) -> bool {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]) < 0.0
}

/// Unit vector to the left of the way from `a` to `b`: out of the back of a wall.
pub fn outward(a: Point, b: Point) -> Point {
    let length = distance(a, b).max(0.001);
    [(a[1] - b[1]) / length, (b[0] - a[0]) / length]
}

pub fn distance_to_line(p: Point, a: Point, b: Point) -> f32 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let square = d[0] * d[0] + d[1] * d[1];
    let along = (p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1];
    let t = if square > 0.0 {
        (along / square).clamp(0.0, 1.0)
    } else {
        0.0
    };
    distance(p, [a[0] + d[0] * t, a[1] + d[1] * t])
}

/// Keeps the part of a polygon on one side of the line through `p` in the direction `d`.
pub fn clip(polygon: &[Point], p: Point, d: Point, keep_right: bool) -> Vec<Point> {
    let side = |v: Point| {
        let right = d[1] * (v[0] - p[0]) - d[0] * (v[1] - p[1]);
        if keep_right { right } else { -right }
    };
    let mut kept = Vec::with_capacity(polygon.len() + 1);
    for (i, &a) in polygon.iter().enumerate() {
        let b = polygon[(i + 1) % polygon.len()];
        let (side_a, side_b) = (side(a), side(b));
        if side_a >= 0.0 {
            kept.push(a);
        }
        if (side_a >= 0.0) != (side_b >= 0.0) {
            let t = side_a / (side_a - side_b);
            kept.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        }
    }
    kept
}

/// Is `q` in this convex polygon? Corners may be repeated.
pub fn is_inside(polygon: &[Point], q: Point) -> bool {
    let (mut left, mut right) = (false, false);
    for (i, &a) in polygon.iter().enumerate() {
        let b = polygon[(i + 1) % polygon.len()];
        let d = [b[0] - a[0], b[1] - a[1]];
        let length = d[0].hypot(d[1]);
        if length < 0.01 {
            continue;
        }
        let off = (d[0] * (q[1] - a[1]) - d[1] * (q[0] - a[0])) / length;
        left |= off > 0.01;
        right |= off < -0.01;
    }
    polygon.len() > 2 && !(left && right)
}

/// How far one can see from a spot in all directions.
pub struct Sight {
    pub from: Point,
    /// Counterclockwise from east.
    pub distances: Vec<f32>,
}

impl Sight {
    const RAYS: usize = 2048;
    /// Where nothing is in the way.
    const FAR: f32 = 1.0e6;
    /// What the rays may miss at the edge of a wall.
    const MARGIN: f32 = 2.0;

    pub fn new(from: Point, walls: impl Iterator<Item = (Point, Point)>) -> Self {
        let cross = |a: Point, b: Point| a[0] * b[1] - a[1] * b[0];
        let mut distances = vec![Self::FAR; Self::RAYS];
        let step = TAU / Self::RAYS as f32;
        for (a, b) in walls {
            // the wall as its start seen from here, and its direction
            let a = [a[0] - from[0], a[1] - from[1]];
            let b = [b[0] - from[0], b[1] - from[1]];
            let along = [b[0] - a[0], b[1] - a[1]];
            let start = a[1].atan2(a[0]);
            let mut turn = b[1].atan2(b[0]) - start;
            if turn > PI {
                turn -= TAU;
            } else if turn < -PI {
                turn += TAU;
            }
            let first = ((start + turn.min(0.0)) / step).floor() as i32 - 1;
            let rays = (turn.abs() / step).ceil() as i32 + 3;
            for ray in first..first + rays {
                let ray = ray.rem_euclid(Self::RAYS as i32) as usize;
                let (sin, cos) = ((ray as f32 + 0.5) * step).sin_cos();
                let slant = cross([cos, sin], along);
                if slant.abs() < 1.0e-6 {
                    continue;
                }
                let (far, at) = (cross(a, along) / slant, cross(a, [cos, sin]) / slant);
                if far >= 0.0 && (0.0..=1.0).contains(&at) {
                    distances[ray] = distances[ray].min(far);
                }
            }
        }
        Self { from, distances }
    }

    /// Whether no wall is in the way to `q`.
    pub fn reaches(&self, q: Point) -> bool {
        let turn = (q[1] - self.from[1]).atan2(q[0] - self.from[0]) / TAU;
        let ray = (turn.rem_euclid(1.0) * Self::RAYS as f32) as usize % Self::RAYS;
        distance(self.from, q) <= self.distances[ray] + Self::MARGIN
    }

    /// Whether any part of this convex piece of floor can be seen.
    pub fn reaches_piece(&self, polygon: &[Point]) -> bool {
        let count = polygon.len();
        if count == 0 {
            return false;
        }
        let middle = |i| polygon.iter().map(|v| v[i]).sum::<f32>() / count as f32;
        let centre = [middle(0), middle(1)];
        // the corners and the middles of the edges, pulled in so as not to sit on a wall
        let pulled_in = |q: Point| {
            let d = [centre[0] - q[0], centre[1] - q[1]];
            let t = 4.0 / d[0].hypot(d[1]).max(4.0);
            [q[0] + d[0] * t, q[1] + d[1] * t]
        };
        let edges = (0..count).map(|i| {
            let (a, b) = (polygon[i], polygon[(i + 1) % count]);
            [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
        });
        self.reaches(centre)
            || polygon
                .iter()
                .copied()
                .chain(edges)
                .any(|q| self.reaches(pulled_in(q)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walls_block_sight() {
        let wall = ([0.0, -10.0], [0.0, 10.0]);
        let sight = Sight::new([-5.0, 0.0], [wall].into_iter());
        assert!(!sight.reaches([5.0, 0.0]));
        // past the end of the wall
        assert!(Sight::new([-5.0, 20.0], [wall].into_iter()).reaches([5.0, 20.0]));
        // east (the first ray) meets the wall 5 units away, west (the middle one) nothing
        assert!((sight.distances[0] - 5.0).abs() < 0.01);
        assert_eq!(sight.distances[Sight::RAYS / 2], Sight::FAR);
        // floor behind the wall stays hidden, floor beside it does not
        let behind = [[8.0, -4.0], [8.0, 4.0], [18.0, 4.0], [18.0, -4.0]];
        assert!(!sight.reaches_piece(&behind));
        assert!(sight.reaches_piece(&behind.map(|v| [v[0], v[1] + 60.0])));
    }

    #[test]
    fn a_corner_belongs_to_the_polygon_once() {
        let square = [
            [0.0, 0.0],
            [0.0, 64.0],
            [64.0, 64.0],
            [64.0, 64.0],
            [64.0, 0.0],
        ];
        assert!(is_inside(&square, [1.0, 1.0]));
        assert!(!is_inside(&square, [80.0, 1.0]));
    }
}
