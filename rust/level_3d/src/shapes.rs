//! Triangles for simple shapes.
use crate::geometry::Point;
use doom_gl::{Vertex, vertex};

/// Two triangles; corners counterclockwise seen from the front.
pub fn quad(out: &mut Vec<Vertex>, v: [Vertex; 4]) {
    out.extend([v[0], v[1], v[2], v[0], v[2], v[3]]);
}

/// The colour of something in this light.
pub fn gray(light: f32) -> [f32; 4] {
    let v = 0.25 + 0.85 * light;
    [v, v, v, 1.0]
}

fn plain(p: Point, height: f32, c: [f32; 4]) -> Vertex {
    vertex([p[0], p[1], height], [0.0, 0.0], c)
}

/// A line on the ground.
pub fn stroke(out: &mut Vec<Vertex>, a: Point, b: Point, height: f32, width: f32, c: [f32; 4]) {
    let out_of = crate::geometry::outward(a, b);
    let n = [out_of[0] * width / 2.0, out_of[1] * width / 2.0];
    quad(
        out,
        [
            plain([a[0] - n[0], a[1] - n[1]], height, c),
            plain([b[0] - n[0], b[1] - n[1]], height, c),
            plain([b[0] + n[0], b[1] + n[1]], height, c),
            plain([a[0] + n[0], a[1] + n[1]], height, c),
        ],
    );
}

pub fn rectangle(out: &mut Vec<Vertex>, [x, y]: Point, [width, height]: Point, c: [f32; 4]) {
    quad(
        out,
        [
            plain([x, y], 0.0, c),
            plain([x + width, y], 0.0, c),
            plain([x + width, y + height], 0.0, c),
            plain([x, y + height], 0.0, c),
        ],
    );
}
