//! Where the view is seen from.
use doom_level_3d::geometry::Point;
use glam::{Mat4, Vec3};

/// Looks at a target (so far always the player) from a direction and a distance that can be changed.
pub struct Camera {
    /// The direction it looks in, seen from above.
    pub yaw: f32,
    /// How steeply it looks down.
    pub pitch: f32,
    distance: f32,
}

/// The least and the greatest pitch in degrees. Below, there are no ceilings to see and the walls in front are only
/// stubs; above, the pictures of things are stretched too much.
const PITCH: (f32, f32) = (25.0, 70.0);
/// Degrees for each pixel the mouse is dragged.
const DRAG: f32 = 0.3;

impl Camera {
    pub fn new() -> Self {
        Self {
            yaw: 45f32.to_radians(),
            pitch: 52f32.to_radians(),
            distance: 900.0,
        }
    }

    pub fn turn(&mut self, steps: f32) {
        self.yaw += steps * 15f32.to_radians();
    }

    /// Follows the mouse: dragging to the side goes around the target, down looks more steeply.
    pub fn drag(&mut self, dx: i32, dy: i32) {
        self.yaw -= (dx as f32 * DRAG).to_radians();
        let pitch = self.pitch + (dy as f32 * DRAG).to_radians();
        self.pitch = pitch.clamp(PITCH.0.to_radians(), PITCH.1.to_radians());
    }

    pub fn zoom(&mut self, steps: i32) {
        self.distance = (self.distance - steps as f32 * 60.0).clamp(350.0, 2000.0);
    }

    /// The spot on the ground below it.
    pub fn ground(&self, target: Vec3) -> Point {
        let back = self.distance * self.pitch.cos();
        [
            target.x - self.yaw.cos() * back,
            target.y - self.yaw.sin() * back,
        ]
    }

    pub fn matrix(&self, target: Vec3, aspect: f32) -> Mat4 {
        let back = Vec3::new(
            -self.yaw.cos() * self.pitch.cos(),
            -self.yaw.sin() * self.pitch.cos(),
            self.pitch.sin(),
        );
        Mat4::perspective_rh_gl(35f32.to_radians(), aspect, 16.0, 10000.0)
            * Mat4::look_at_rh(target + back * self.distance, target, Vec3::Z)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_keeps_looking_at_its_target() {
        let target = Vec3::new(100.0, -200.0, 32.0);
        let mut camera = Camera::new();
        for (dx, dy) in [(0, 0), (300, 40), (-70, 1000), (10, -5000)] {
            camera.drag(dx, dy);
            let middle = camera.matrix(target, 1.5).project_point3(target);
            assert!(middle.x.abs() < 1e-3 && middle.y.abs() < 1e-3);
            assert!((PITCH.0..=PITCH.1).contains(&camera.pitch.to_degrees().round()));
        }
    }
}
