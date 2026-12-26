//! The map over the view: north up, the player in the middle, and only what was seen.
use doom_gl::Vertex;
use doom_level_3d::level::{Level, Line, radians, units};
use doom_level_3d::shapes::stroke;
use doom_sim::prelude::{LineFlags, PowerType};
use glam::Mat4;
use std::f32::consts::PI;

/// Map units from the middle of the screen to its top.
const REACH: f32 = 1700.0;

/// The map, and the matrix that puts it on a screen with this aspect.
pub fn map(level: &Level, lines: &[Line], seen: &[bool], aspect: f32) -> (Vec<Vertex>, Mat4) {
    let mut out = Vec::new();
    let Some(body) = level.body() else {
        return (out, Mat4::IDENTITY);
    };
    let (x, y) = (units(body.x), units(body.y));
    let has_whole_map = level.player().powers[PowerType::Allmap] != 0;
    for (line, &is_seen) in lines.iter().zip(seen) {
        if line.flags.intersects(LineFlags::DONT_DRAW) || !(is_seen || has_whole_map) {
            continue;
        }
        let color = match line.back {
            _ if !is_seen => [0.45, 0.45, 0.5, 0.7],
            None => [0.95, 0.25, 0.15, 0.8],
            Some(_) if line.is_secret() => [0.95, 0.25, 0.15, 0.8],
            Some(back) if back.floor != line.front.floor => [0.75, 0.55, 0.3, 0.7],
            Some(back) if back.ceiling != line.front.ceiling => [0.95, 0.9, 0.3, 0.7],
            Some(_) => continue,
        };
        stroke(&mut out, line.a, line.b, 0.0, 6.0, color);
    }
    let at = |turn: f32, far: f32| {
        let angle = radians(body.angle) + turn;
        [x + angle.cos() * far, y + angle.sin() * far]
    };
    let tip = at(0.0, 60.0);
    for end in [at(2.5, 60.0), at(-2.5, 60.0), at(PI, 48.0)] {
        stroke(&mut out, tip, end, 0.0, 8.0, [1.0; 4]);
    }
    let across = REACH * aspect;
    let matrix = Mat4::orthographic_rh_gl(x - across, x + across, y - REACH, y + REACH, -1.0, 1.0);
    (out, matrix)
}
