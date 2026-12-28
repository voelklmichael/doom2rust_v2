//! The level through the eyes of the player, but in real 3D, with upscaled or finer pictures. In [`Art::Hd`] monsters are models
//! and weapons have more movement, where a folder has them. It only reads the level.
mod arms;
mod eye;
mod walls;
mod weapon;

use arms::Arms;
use doom_gl::{Area, Painter, Sky, Style, vertex};
use doom_level_3d::faces::Faces;
use doom_level_3d::files::Files;
use doom_level_3d::geometry::{Point, Sight, distance};
use doom_level_3d::level::{Level, Line, Thing, radians, units};
use doom_level_3d::models::{self, Models};
use doom_level_3d::monsters::{Look, Monsters};
use doom_level_3d::overlay;
use doom_level_3d::pieces::Pieces;
use doom_level_3d::shapes::{gray, quad, rectangle};
use doom_level_3d::sprites::{bring_nearer, is_around, sprite_of, stand};
use doom_level_3d::textures::{Batches, Key, Textures};
use doom_pictures::scene::{Art, LevelScene};
use doom_sim::player::Vision;
use doom_sim::prelude::MobjFlags;
use eye::Eye;
use glam::{Mat4, Vec3};
use std::f32::consts::FRAC_PI_4;
use walls::Walls;

/// Where the light that shows the relief of walls comes from, seen from the eye: straight ahead it would not show.
const LAMP: Vec3 = Vec3::new(0.0, 0.0, 24.0);
/// Things this near are always drawn.
const CLOSE: f32 = 128.0;
/// How much of the way to a sprite is left at least when it is drawn nearer to fit under the ceiling.
const NEAREST: f32 = 0.7;
/// How much nearer sprites are than they should be. They face the eye, and so one half of them would often be in the wall that
/// they are at.
const NEARER: f32 = 16.0;
/// Half the width of the widest monsters, roughly.
const WIDE: f32 = 48.0;

pub struct FirstPerson3d {
    textures: Textures,
    models: Models,
    arms: Arms,
    pieces: Pieces,
}

impl FirstPerson3d {
    /// `folder` may hold finer pictures and models, which are used in place of those in the WAD.
    pub fn new(painter: &Painter, folder: Option<Files>) -> Self {
        Self {
            models: Models::load(folder.as_ref()),
            arms: Arms::new(folder.clone()),
            textures: Textures::new(painter, folder),
            pieces: Pieces::default(),
        }
    }

    /// Draws the level, the weapon and what is over them into a part of the window. `picture` is where the original screen would be.
    pub fn draw(
        &mut self,
        painter: &Painter,
        monsters: &mut Monsters,
        scene: &LevelScene,
        area: Area,
        picture: Area,
    ) {
        painter.set_area(area);
        painter.clear([0.0; 3]);
        self.textures.art = scene.art;
        let level = Level::lit_by_shots(scene);
        let Some(body) = level.body() else {
            return;
        };
        self.pieces.update(&level);
        let eye = Eye::new(&level, body, area[2] / area[3]);
        let matrix = eye.matrix.to_cols_array();
        let lines: Vec<Line> = level.lines().collect();

        let sky = self.sky(painter, &level, &eye);
        let far = Batches::from([(sky.0, eye.background())]);
        let surfaces = self.surfaces(painter, &level);
        let faces = Faces {
            painter,
            textures: &mut self.textures,
            level: &level,
        };
        let walls = Walls { faces, sky: sky.0 }.build(&lines);

        let solid = Style {
            depth: true,
            cull: true,
            blend: false,
            fades: true,
            lamp: Some((eye.position + LAMP).to_array()),
            ..Style::flat(matrix)
        };
        let sky = Some(sky.1);
        painter.set_inverted(level.player().vision == Some(Vision::Inverted));
        for (style, batches) in [
            (
                Style {
                    sky,
                    ..Style::flat(matrix)
                },
                &far,
            ),
            (solid, &surfaces),
            (solid, &walls.solid),
            (Style { sky, ..solid }, &walls.sky),
        ] {
            painter.set_style(&style);
            self.textures.draw(painter, batches);
        }
        self.draw_things(painter, monsters, &level, &lines, &eye);

        let pictures = (&mut self.textures, &mut self.arms);
        weapon::draw(painter, pictures, &level, body, (area, picture));
        painter.set_inverted(false);
        overlay::draw(painter, &mut self.textures, &level, (area, picture));
        if let Some(color) = eye::tint(level.player()) {
            let mut tint = Vec::new();
            rectangle(&mut tint, [0.0, 0.0], [1.0, 1.0], color);
            let flat = Mat4::orthographic_rh_gl(0.0, 1.0, 0.0, 1.0, -1.0, 1.0);
            painter.set_style(&Style::flat(flat.to_cols_array()));
            self.textures
                .draw(painter, &Batches::from([(Key::White, tint)]));
        }
    }

    fn sky(&mut self, painter: &Painter, level: &Level, eye: &Eye) -> (Key, Sky) {
        let key = Key::Wall(level.scene.sky_texture);
        let picture = self.textures.get(painter, level, key);
        let size = [picture.width, picture.height];
        let eye = eye.position.to_array();
        (key, Sky { eye, size })
    }

    /// Floors and ceilings.
    fn surfaces(&mut self, painter: &Painter, level: &Level) -> Batches {
        let mut out = Batches::new();
        let assets = level.scene.assets;
        for (number, shape) in self.pieces.shapes.iter().enumerate() {
            let sector = level.sector_of(number);
            let color = gray(level.light_of(sector));
            // the corners are clockwise seen from above, and so face down
            for (flat, height, is_floor) in [
                (sector.floor_flat, sector.floor_height, true),
                (sector.ceiling_flat, sector.ceiling_height, false),
            ] {
                if flat == assets.surfaces.sky_flat {
                    continue;
                }
                let key = Key::Flat(assets.flat_translation[flat]);
                let picture = self.textures.get(painter, level, key);
                let corner = |p: Point| {
                    let uv = [p[0] / picture.width, -p[1] / picture.height];
                    vertex([p[0], p[1], units(height)], uv, color)
                };
                let out = out.entry(key).or_default();
                for i in 2..shape.len() {
                    let (second, third) = if is_floor { (i, i - 1) } else { (i - 1, i) };
                    out.extend([shape[0], shape[second], shape[third]].map(corner));
                }
            }
        }
        out
    }

    fn draw_things(
        &mut self,
        painter: &Painter,
        monsters: &mut Monsters,
        level: &Level,
        lines: &[Line],
        eye: &Eye,
    ) {
        let from = [eye.position.x, eye.position.y];
        let shut = lines.iter().filter(|line| line.is_shut());
        let sight = Sight::new(from, shut.map(|line| (line.a, line.b)));
        // across the way they are seen
        let across = |at: Point, by: f32| {
            let far = distance(at, from).max(1.0);
            let [dx, dy] = [(at[0] - from[0]) / far, (at[1] - from[1]) / far];
            [at[0] - dy * by, at[1] + dx * by]
        };
        let is_seen = |at: Point| {
            distance(at, from) < CLOSE
                || eye.may_see(at, WIDE)
                    && [0.0, -20.0, 20.0, -WIDE, WIDE]
                        .iter()
                        .any(|&by| sight.reaches(across(at, by)))
        };
        let mut things = level.things();
        things.retain(|thing| Some(thing.id) != level.player().mo && is_seen(thing.ground()));
        // what lets others show through comes last
        things.sort_by_key(|thing| thing.mobj.has(MobjFlags::SHADOW));

        let look = Look {
            matrix: eye.matrix.to_cols_array(),
            eye: eye.position.to_array(),
            wider: eye::STRETCH,
            higher: 1.0,
            fades: true,
            brightness: 1.0,
        };
        let mut standing = Batches::new();
        let has_models = self.textures.art == Art::Hd;
        for thing in &things {
            let target = level.scene.world.thinkers.get(thing.mobj.target);
            let time = level.time();
            if !has_models || !monsters.draw(painter, &look, thing, target, time) {
                self.add_thing(&mut standing, painter, level, thing, eye);
            }
        }
        painter.set_style(&Style {
            depth: true,
            fades: true,
            ..Style::flat(look.matrix)
        });
        self.textures.draw(painter, &standing);
    }

    fn add_thing(
        &mut self,
        out: &mut Batches,
        painter: &Painter,
        level: &Level,
        thing: &Thing,
        eye: &Eye,
    ) {
        let (mobj, position) = (thing.mobj, thing.position());
        let is_model = thing.is_barrel() && self.textures.art == Art::Hd;
        if let (true, Some(mesh)) = (is_model, &self.models.barrel) {
            // turned so that they do not all look alike
            let turn = (mobj.x.0 >> 16 ^ mobj.y.0 >> 19) as f32 * FRAC_PI_4;
            models::barrel_model(out, mesh, position, turn, thing.light);
            return;
        }
        let sprite = sprite_of(level, mobj, radians(mobj.angle), eye.yaw);
        let picture = self.textures.get(painter, level, Key::Sprite(sprite.0));
        let color = if mobj.has(MobjFlags::SHADOW) {
            [0.0, 0.0, 0.0, 0.5]
        } else {
            gray(thing.light)
        };
        // an explosion at the floor stays where it is
        let floor = if is_around(picture) {
            f32::MIN
        } else {
            units(mobj.floor_z)
        };
        stand(
            out,
            sprite,
            picture,
            (position, floor),
            (eye.yaw, 1.0),
            color,
        );
        // smaller by as much as it is nearer, it looks the same
        let from = eye.position.to_array();
        let far = distance(thing.ground(), [from[0], from[1]]).max(1.0);
        let mut part = 1.0 - (NEARER / far).min(0.5);
        let corners = out.entry(Key::Sprite(sprite.0)).or_default();
        let start = corners.len().saturating_sub(6);
        // neither the floor nor the ceiling cuts off a part of an explosion
        let sector = level.sector_of(mobj.subsector.0);
        let (floor, ceiling) = (units(sector.floor_height), units(sector.ceiling_height));
        for corner in &corners[start..] {
            let height = corner[2] - from[2];
            let room = if height > 0.0 { ceiling } else { floor } - from[2];
            if height * room > 0.0 {
                part = part.min((room / height).max(NEAREST));
            }
        }
        bring_nearer(&mut corners[start..], from, part);
    }
}
