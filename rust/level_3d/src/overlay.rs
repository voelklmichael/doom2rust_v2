//! What is drawn over a level: the status bar, messages and the menu.
use crate::level::Level;
use crate::shapes::quad;
use crate::textures::{Key, Textures};
use doom_gl::{Area, Painter, Style, vertex};

/// Column by column, from the original screen of 320 by 200 pixels, whose row 0 is at the top, to `area`. That screen is shown
/// in `picture`.
pub fn screen_matrix(area: Area, picture: Area) -> [f32; 16] {
    let (across, down) = (picture[2] / 320.0, picture[3] / 200.0);
    let (left, top) = (picture[0] - area[0], picture[1] + picture[3] - area[1]);
    let mut matrix = [0.0; 16];
    matrix[0] = 2.0 * across / area[2];
    matrix[5] = -2.0 * down / area[3];
    matrix[10] = -1.0;
    matrix[12] = 2.0 * left / area[2] - 1.0;
    matrix[13] = 2.0 * top / area[3] - 1.0;
    matrix[15] = 1.0;
    matrix
}

/// Draws all of it into `area`; `picture` is where the original screen would be.
pub fn draw(
    painter: &Painter,
    textures: &mut Textures,
    level: &Level,
    (area, picture): (Area, Area),
) {
    painter.set_style(&Style::flat(screen_matrix(area, picture)));
    for drawn in level.scene.overlay {
        let key = Key::Sprite(drawn.lump);
        let picture = textures.get(painter, level, key);
        let left = drawn.left as f32 - picture.margin;
        let top = drawn.top as f32 - picture.margin;
        let corner = |u: f32, v: f32| {
            let at = [left + u * picture.width, top + v * picture.height, 0.0];
            let u = if drawn.is_flipped { 1.0 - u } else { u };
            vertex(at, [u, v], [1.0; 4])
        };
        let mut corners = Vec::new();
        quad(
            &mut corners,
            [
                corner(0.0, 1.0),
                corner(1.0, 1.0),
                corner(1.0, 0.0),
                corner(0.0, 0.0),
            ],
        );
        painter.draw(picture.texture, &corners);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_screen_is_where_the_picture_is() {
        let matrix = screen_matrix([0.0, 0.0, 200.0, 100.0], [50.0, 0.0, 100.0, 75.0]);
        let at = |x: f32, y: f32| (matrix[0] * x + matrix[12], matrix[5] * y + matrix[13]);
        assert_eq!(at(0.0, 0.0), (-0.5, 0.5));
        assert_eq!(at(320.0, 200.0), (0.5, -1.0));
    }
}
