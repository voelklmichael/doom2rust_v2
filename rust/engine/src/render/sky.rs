//! The sky (C: r_sky.c).
use crate::prelude::Fixed;
use crate::render::draw::{Column, ColumnStyle, Light};
use crate::render::planes::VisiblePlane;
use crate::render::scene::Scene;

impl Scene<'_> {
    /// Draws the sky in the visible parts of a plane.
    pub fn draw_sky(&mut self, plane: &VisiblePlane) {
        let window = &self.view.window;
        let step = window.weapon_step().sar(window.detail_shift);
        for (x, rows) in plane.columns() {
            // 1024 columns make a full circle
            let angle = self.view.pov.angle + self.view.window.x_to_angle[x as usize];
            let column = (angle >> 22) as i32;
            let (source, start) =
                self.assets
                    .texture_column(self.lumps, self.view.sky_texture, column);
            self.draw_column(Column {
                x,
                top: rows.top as i32,
                bottom: rows.bottom as i32,
                source,
                start,
                texture_mid: Fixed::from_int(100),
                step,
                // as in vanilla, not even invulnerability changes its colors
                style: ColumnStyle::Lit(Light::FULL),
            });
        }
    }
}
