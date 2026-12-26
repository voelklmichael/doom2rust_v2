//! The eyes of the player.
use crate::quad;
use doom_gl::{Vertex, vertex};
use doom_level_3d::geometry::Point;
use doom_level_3d::level::{Level, radians, units};
use doom_sim::player::{Player, PowerType};
use doom_sim::prelude::Mobj;
use glam::{Mat4, Vec3, Vec4};

/// The original shows everything a bit higher than it is: its pixels are.
pub const STRETCH: f32 = 1.2;
/// Half the height of the view, one unit ahead: 100 of 160 pixels.
const HALF_HEIGHT: f32 = 100.0 / 160.0;
const NEAR: f32 = 2.0;
const FAR: f32 = 40000.0;

/// The row of the original screen that is as high as the eyes.
pub fn middle_row(has_status_bar: bool) -> f32 {
    if has_status_bar { 84.0 } else { 100.0 }
}

pub struct Eye {
    pub position: Vec3,
    pub yaw: f32,
    pub matrix: Mat4,
    ahead: Vec3,
    /// Half the width of the view, one unit ahead.
    half_width: f32,
}

impl Eye {
    /// For a window with this aspect. It shows as much of the height as the original, and what fits to the sides.
    pub fn new(level: &Level, body: &Mobj, aspect: f32) -> Self {
        let yaw = radians(body.angle);
        let position = Vec3::new(units(body.x), units(body.y), units(level.player().view_z));
        let ahead = Vec3::new(yaw.cos(), yaw.sin(), 0.0);
        let half_width = HALF_HEIGHT * STRETCH * aspect;
        // how far the middle is moved up to make room for the status bar
        let up = 1.0 - middle_row(level.scene.has_status_bar) / 100.0;
        let projection = Mat4::from_cols(
            Vec4::new(1.0 / half_width, 0.0, 0.0, 0.0),
            Vec4::new(0.0, 1.0 / HALF_HEIGHT, 0.0, 0.0),
            Vec4::new(0.0, -up, (FAR + NEAR) / (NEAR - FAR), -1.0),
            Vec4::new(0.0, 0.0, 2.0 * FAR * NEAR / (NEAR - FAR), 0.0),
        );
        Self {
            position,
            yaw,
            matrix: projection * Mat4::look_at_rh(position, position + ahead, Vec3::Z),
            ahead,
            half_width,
        }
    }

    /// Whether something at this spot and as wide as `radius` to each side may be in the view.
    pub fn may_see(&self, at: Point, radius: f32) -> bool {
        let (dx, dy) = (at[0] - self.position.x, at[1] - self.position.y);
        let ahead = dx * self.ahead.x + dy * self.ahead.y;
        let aside = (dy * self.ahead.x - dx * self.ahead.y).abs();
        ahead > -radius && aside < ahead.max(0.0) * self.half_width + radius * 2.0
    }

    /// A square ahead that fills the view.
    pub fn background(&self) -> Vec<Vertex> {
        const AWAY: f32 = 1000.0;
        let right = Vec3::new(self.ahead.y, -self.ahead.x, 0.0) * AWAY * self.half_width * 1.1;
        let up = Vec3::Z * AWAY;
        let middle = self.position + self.ahead * AWAY;
        let corner = |x: f32, y: f32| {
            let at = middle + right * x + up * y;
            vertex(at.to_array(), [0.0; 2], [1.0; 4])
        };
        let mut out = Vec::new();
        quad(
            &mut out,
            [
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
            ],
        );
        out
    }
}

/// The colour over everything when the player is hit, picks something up or wears a suit, as in the original palettes.
pub fn tint(player: &Player) -> Option<[f32; 4]> {
    let strength = player.powers[PowerType::Strength];
    let berserk = if strength != 0 {
        12 - (strength >> 6)
    } else {
        0
    };
    let red = player.damage_count.max(berserk);
    let suit = player.powers[PowerType::Ironfeet];
    if red > 0 {
        let step = ((red + 7) >> 3).min(7) + 1;
        Some([1.0, 0.0, 0.0, step as f32 / 9.0])
    } else if player.bonus_count > 0 {
        let step = ((player.bonus_count + 7) >> 3).min(3) + 1;
        Some([0.84, 0.73, 0.27, step as f32 / 8.0])
    } else if suit > 4 * 32 || suit & 8 != 0 {
        Some([0.0, 1.0, 0.0, 0.125])
    } else {
        None
    }
}
