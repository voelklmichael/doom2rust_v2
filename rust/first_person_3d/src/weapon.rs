//! The weapon in the hands of the player: finer pictures if there are any, else those of the original, where it shows them.
use crate::arms::{Arms, Moment};
use crate::eye::middle_row;
use doom_gl::{Area, Painter, Style, Texture, Vertex, vertex};
use doom_level_3d::level::{Level, units};
use doom_level_3d::shapes::quad;
use doom_level_3d::textures::{Key, Textures};
use doom_pictures::scene::Art;
use doom_sim::info::BRIGHT;
use doom_sim::player::PowerType;
use doom_sim::prelude::Mobj;
use glam::Mat4;

/// Where the original holds a weapon that rests.
const REST: [f32; 2] = [1.0, 32.0];

/// How bright something very near is.
fn brightness(light: f32) -> f32 {
    let darker = (15.0 - light * 255.0 / 16.0) * 4.0 - 24.0;
    1.0 - darker.clamp(0.0, 31.0) / 32.0
}

/// Draws into `area`; `picture` is where the original screen would be.
pub fn draw(
    painter: &Painter,
    (textures, arms): (&mut Textures, &mut Arms),
    level: &Level,
    body: &Mobj,
    (area, picture): (Area, Area),
) {
    let player = level.player();
    let light = level.light_of(level.sector_of(body.subsector.0));
    let first = level.scene.assets.first_sprite_lump;
    let middle = middle_row(level.scene.has_status_bar);
    let weapon = player.ready_weapon;
    let has_arms = textures.art == Art::Hd && arms.has(weapon);
    let mut pictures: Vec<(Texture, Vec<Vertex>)> = Vec::new();
    for sprite in &player.sprites {
        let Some(id) = sprite.state else {
            continue;
        };
        let state = id.info();
        let (x, y) = (units(sprite.sx), units(sprite.sy));
        // on a screen of 320 by 200 pixels
        let (texture, left, top, width, height) = if has_arms {
            let moment = Moment::of(weapon, id, sprite.tics);
            let Some(picture) = arms.get(painter, weapon, moment) else {
                continue;
            };
            let (left, top) = (x - REST[0] + picture.left, y - REST[1] + picture.top);
            (picture.texture, left, top, picture.width, picture.height)
        } else {
            let lump = level.scene.assets.sprite_frame(state.sprite, state.frame);
            let picture = textures.get(painter, level, Key::Sprite(first + lump.lump[0]));
            let (left, top) = (x - picture.left, y - 0.5 - picture.top);
            (picture.texture, left, top, picture.width, picture.height)
        };
        let color = if player.shows_power(PowerType::Invisibility) {
            [0.0, 0.0, 0.0, 0.4]
        } else {
            let light = if state.frame & BRIGHT != 0 {
                1.0
            } else {
                light
            };
            let light = brightness(light);
            [light, light, light, 1.0]
        };
        let corner = |u: f32, v: f32| {
            let at = [left + u * width, middle - 100.0 + top + v * height, 0.0];
            vertex(at, [u, v], color)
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
        pictures.push((texture, corners));
    }
    // the edges of the window on that screen
    let across = |x: f32| (x - picture[0]) / picture[2] * 320.0;
    let down = |y: f32| 200.0 - (y - picture[1]) / picture[3] * 200.0;
    let (left, right) = (across(area[0]), across(area[0] + area[2]));
    let (bottom, top) = (down(area[1]), down(area[1] + area[3]));
    let matrix = Mat4::orthographic_rh_gl(left, right, bottom, top, -1.0, 1.0);
    painter.set_style(&Style::flat(matrix.to_cols_array()));
    for (texture, corners) in &pictures {
        painter.draw(*texture, corners);
    }
}
