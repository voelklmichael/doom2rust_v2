//! The level from above, as in Diablo: a camera that can be turned, tilted and moved away, a HUD, and a mouse that walks
//! and shoots. It only reads the level; what the mouse wants is handed to the engine as a [`Steer`].
mod camera;
mod discovery;
mod geometry;
mod hud;
mod level;
mod map;
mod models;
mod pilot;
mod shapes;
mod textures;
mod walls;

pub use camera::Camera;
pub use hud::key_at;

use discovery::Discovery;
use doom_gl::{Area, Painter, Style, vertex};
use doom_pictures::scene::LevelScene;
use doom_sim::prelude::{Mobj, MobjFlags, MobjRef, PlayerState};
use doom_sim::steering::{Steer, SteerPace};
use geometry::{Point, Sight, distance, is_inside};
use glam::{Mat4, Vec3};
use level::{Level, Line, Thing, radians, units};
use models::Models;
use pilot::{Goal, Pilot};
use shapes::{gray, quad, stroke};
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_4, PI, TAU};
use std::path::PathBuf;
use textures::{Batches, Key, Textures};
use walls::Walls;

/// Monsters this near are noticed even if they cannot be seen.
const CLOSE: f32 = 192.0;
const BACKGROUND: [f32; 3] = [0.02, 0.02, 0.03];

/// What the mouse does.
#[derive(Clone, Copy, Default, Debug)]
pub struct Mouse {
    /// Where it is in the window, in pixels from the bottom left.
    pub at: Point,
    /// Which buttons are down.
    pub left: bool,
    pub right: bool,
    /// The button that was pressed since the last time, even if it is up again.
    pub pressed: Option<Button>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Button {
    Left,
    Right,
}

/// What was drawn last, for finding out what is under the mouse.
struct Shown {
    matrix: Mat4,
    area: Area,
    targets: Vec<(MobjRef, [f32; 3])>,
}

pub struct ThirdPerson {
    pub camera: Camera,
    textures: Textures,
    models: Models,
    discovery: Discovery,
    /// Height of the wall textures without holes, as far as it was asked for.
    solid: HashMap<usize, Option<f32>>,
    pilot: Pilot,
    /// The player is dead, and there was a click since.
    wants_restart: bool,
    shown: Option<Shown>,
}

impl ThirdPerson {
    /// `folder` may hold finer pictures and models, which are used in place of those in the WAD.
    pub fn new(painter: &Painter, folder: Option<PathBuf>) -> Self {
        Self {
            camera: Camera::new(),
            models: Models::load(folder.as_deref()),
            textures: Textures::new(painter, folder),
            discovery: Discovery::default(),
            solid: HashMap::new(),
            pilot: Pilot::default(),
            wants_restart: false,
            shown: None,
        }
    }

    /// The player uses the keyboard: that ends what the mouse began.
    pub fn stop(&mut self) {
        self.pilot.stop();
    }

    /// What the mouse makes the player do next.
    pub fn steer(&mut self, scene: &LevelScene, mouse: &Mouse) -> Option<Steer> {
        let level = Level { scene: *scene };
        if level.player().player_state == PlayerState::Dead {
            // any click starts the level again; not every picture gets a command, so keep asking
            self.pilot.stop();
            self.wants_restart |= mouse.pressed.is_some();
            let heading = level.body()?.angle;
            return self.wants_restart.then_some(Steer {
                heading,
                pace: SteerPace::Stand,
                attack: false,
                open: true,
            });
        }
        self.wants_restart = false;
        let is_new = mouse.pressed == Some(Button::Left);
        if mouse.right || mouse.pressed == Some(Button::Right) {
            let enemy = self.enemy_at(mouse.at).map(|enemy| enemy.1);
            if let Some(at) = enemy.or_else(|| self.floor_at(&level, mouse.at)) {
                self.pilot.set(Goal::Shoot(at));
            }
        } else if mouse.left || is_new {
            let enemy = self.enemy_at(mouse.at).filter(|_| is_new);
            if let Some((enemy, _)) = enemy {
                self.pilot.set(Goal::Attack(enemy));
            } else if (is_new || !self.pilot.is_attacking())
                && let Some(at) = self.floor_at(&level, mouse.at)
            {
                self.pilot.set(Goal::Walk(at));
            }
        }
        if !mouse.left && !mouse.right {
            self.pilot.release();
        }
        self.pilot.steer(&level)
    }

    /// Draws the level, the HUD and the map into a part of the window.
    pub fn draw(&mut self, painter: &Painter, scene: &LevelScene, area: Area) {
        painter.set_area(area);
        painter.clear(BACKGROUND);
        let level = Level { scene: *scene };
        let Some(body) = level.body() else {
            return;
        };
        let aspect = area[2] / area[3];
        let player = level::ground_of(body);
        let lines = self.lines_from(&level, player);
        let opaque = lines.iter().filter(|line| line.is_opaque());
        let sight = Sight::new(player, opaque.map(|line| (line.a, line.b)));
        self.discovery.update(&level, &lines, &sight);

        // a monster can be seen as long as nothing is in the way; the rest stays once it was discovered
        let mut things = level.things();
        things.retain(|thing| {
            let at = thing.ground();
            let is_near = || sight.reaches(at) || distance(at, player) < CLOSE;
            thing.mobj.player.is_some()
                || self.discovery.floors[thing.mobj.subsector.0]
                    && (!thing.is_hostile() || is_near())
        });

        let target = Vec3::new(player[0], player[1], units(body.z) + 32.0);
        let matrix = self.camera.matrix(target, aspect);
        self.draw_level(
            painter,
            &level,
            &lines,
            &things,
            &sight,
            (target, matrix, area),
        );
        self.shown = Some(Shown {
            matrix,
            area,
            targets: things
                .iter()
                .filter(|thing| thing.is_target() && thing.mobj.player.is_none())
                .map(|thing| (thing.id, thing.position()))
                .collect(),
        });

        if scene.is_map_open {
            let (map, matrix) = map::map(&level, &lines, &self.discovery.walls, aspect);
            painter.set_style(&Style::flat(matrix.to_cols_array()));
            let map = Batches::from([(Key::White, map)]);
            self.textures.draw(painter, &map);
        }
        hud::draw(painter, &mut self.textures, &level, aspect);
    }

    fn draw_level(
        &mut self,
        painter: &Painter,
        level: &Level,
        lines: &[Line],
        things: &[Thing],
        sight: &Sight,
        (target, matrix, area): (Vec3, Mat4, Area),
    ) {
        let floors = self.floors(painter, level);
        let walls = Walls {
            painter,
            textures: &mut self.textures,
            level,
            eye: self.camera.ground(target),
        }
        .build(lines, &self.discovery.walls, sight.from);
        let mut standing = Batches::new();
        for thing in things {
            self.add_thing(&mut standing, painter, level, thing);
        }
        if let Some(at) = self.pilot.destination() {
            let ring = standing.entry(Key::White).or_default();
            add_marker(ring, at, target.z - 31.0);
        }

        // the player has to show through the walls in front of them
        let middle = matrix.project_point3(target);
        let hole = [
            area[0] + (middle.x + 1.0) / 2.0 * area[2],
            area[1] + (middle.y + 1.0) / 2.0 * area[3],
            (middle.z + 1.0) / 2.0 - 0.0005,
            area[3] * 0.11,
        ];
        painter.set_sight(&sight.distances);
        let ground = Style {
            matrix: matrix.to_cols_array(),
            depth: true,
            cull: false,
            blend: false,
            hole: None,
            sight_from: Some(sight.from),
        };
        // walls seen from behind are left out, which opens up the rooms towards the camera
        let wall = Style {
            cull: true,
            ..ground
        };
        let wall_with_hole = Style {
            hole: Some(hole),
            ..wall
        };
        let thing = Style {
            blend: true,
            ..ground
        };
        for (style, batches) in [
            (ground, &floors),
            (wall, &walls.open),
            (wall_with_hole, &walls.blocking),
            (thing, &standing),
        ] {
            painter.set_style(&style);
            self.textures.draw(painter, batches);
        }
    }

    fn floors(&mut self, painter: &Painter, level: &Level) -> Batches {
        let mut floors = Batches::new();
        let pieces = self.discovery.shapes.iter().zip(&self.discovery.floors);
        for (number, (shape, _)) in pieces.enumerate().filter(|(_, (_, is_seen))| **is_seen) {
            let sector = level.sector_of(number);
            let flat = level.scene.assets.flat_translation[sector.floor_flat];
            let picture = self.textures.get(painter, level, Key::Flat(flat));
            let (height, light) = (units(sector.floor_height), gray(level.light_of(sector)));
            let corner = |p: Point| {
                let uv = [p[0] / picture.width, -p[1] / picture.height];
                vertex([p[0], p[1], height], uv, light)
            };
            let out = floors.entry(Key::Flat(flat)).or_default();
            for i in 2..shape.len() {
                out.extend([shape[0], shape[i - 1], shape[i]].map(corner));
            }
        }
        floors
    }

    fn add_thing(&mut self, out: &mut Batches, painter: &Painter, level: &Level, thing: &Thing) {
        let (mobj, position) = (thing.mobj, thing.position());
        let facing = radians(mobj.angle);
        if let (true, Some(mesh)) = (thing.is_barrel(), &self.models.barrel) {
            // turned so that they do not all look alike
            let turn = (mobj.x.0 >> 16 ^ mobj.y.0 >> 19) as f32 * FRAC_PI_4;
            models::barrel_model(out, mesh, position, turn, thing.light);
            return;
        }
        if mobj.sprite == doom_sim::prelude::SpriteNum::Poss
            && let Some(zombie) = &self.models.zombie
            && zombie.draw(out, mobj, position, facing, thing.light, level.time())
        {
            return;
        }
        let Some((lump, is_mirrored)) = self.sprite_of(level, mobj, facing) else {
            return;
        };
        let key = Key::Sprite(lump);
        let picture = self.textures.get(painter, level, key);
        if thing.is_barrel() {
            models::barrel(out, key, position, thing.light);
            return;
        }
        let color = if mobj.flags.intersects(MobjFlags::SHADOW) {
            [0.1, 0.1, 0.1, 0.5]
        } else {
            gray(thing.light)
        };
        // an upright picture facing the camera, stretched to make up for looking down on it
        let right = [self.camera.yaw.sin(), -self.camera.yaw.cos()];
        let (x0, x1) = (-picture.left, picture.width - picture.left);
        let z0 = position[2] + (picture.top - picture.height).max(0.0);
        let z1 = z0 + picture.height / self.camera.pitch.cos();
        let (u0, u1) = if is_mirrored { (1.0, 0.0) } else { (0.0, 1.0) };
        let corner = |x: f32, z: f32, uv| {
            let at = [position[0] + right[0] * x, position[1] + right[1] * x, z];
            vertex(at, uv, color)
        };
        quad(
            out.entry(key).or_default(),
            [
                corner(x0, z0, [u0, 1.0]),
                corner(x1, z0, [u1, 1.0]),
                corner(x1, z1, [u1, 0.0]),
                corner(x0, z1, [u0, 0.0]),
            ],
        );
    }

    /// The lump that shows a thing from the camera, and whether it is mirrored.
    fn sprite_of(&self, level: &Level, mobj: &Mobj, facing: f32) -> Option<(usize, bool)> {
        let assets = level.scene.assets;
        let frame = assets.sprite_frame(mobj.sprite, mobj.frame);
        let rotation = if frame.rotate {
            // 0 faces the camera, then counterclockwise in steps of 45 degrees
            let turns = (self.camera.yaw + PI - facing) / TAU;
            ((turns.rem_euclid(1.0) * 8.0 + 0.5) as usize) % 8
        } else {
            0
        };
        let lump = assets.first_sprite_lump + frame.lump[rotation];
        Some((lump, frame.flip[rotation]))
    }

    /// The lines as they appear to someone standing at `p`.
    fn lines_from(&mut self, level: &Level, p: Point) -> Vec<Line> {
        let (assets, wad) = (level.scene.assets, level.scene.wad);
        let mut solid = |texture| {
            *self.solid.entry(texture).or_insert_with(|| {
                let image = doom_pictures::image::Image::of_texture(assets, wad, texture);
                (!image.has_holes()).then_some(image.height as f32)
            })
        };
        level
            .lines()
            .map(|line| line.as_seen_from(p, &mut solid))
            .collect()
    }

    /// The enemy (or barrel) under the mouse, and where it stands.
    fn enemy_at(&self, mouse: Point) -> Option<(MobjRef, Point)> {
        let Shown {
            matrix,
            area,
            targets,
        } = self.shown.as_ref()?;
        let off = |position: [f32; 3]| {
            let middle = matrix.project_point3(Vec3::from(position) + Vec3::Z * 28.0);
            let x = area[0] + (middle.x + 1.0) / 2.0 * area[2];
            let y = area[1] + (middle.y + 1.0) / 2.0 * area[3];
            distance([x, y], mouse)
        };
        targets
            .iter()
            .map(|&(id, position)| (off(position), id, position))
            .filter(|target| target.0 < area[3] * 0.035)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, id, [x, y, _])| (id, [x, y]))
    }

    /// The spot under the mouse: on the nearest discovered floor, or else at the player's height.
    fn floor_at(&self, level: &Level, mouse: Point) -> Option<Point> {
        let Shown { matrix, area, .. } = self.shown.as_ref()?;
        let across = |i: usize| (mouse[i] - area[i]) / area[i + 2] * 2.0 - 1.0;
        let back = matrix.inverse();
        let near = back.project_point3(Vec3::new(across(0), across(1), -1.0));
        let ray = back.project_point3(Vec3::new(across(0), across(1), 1.0)) - near;
        let down_to = |height: f32| {
            let t = (height - near.z) / ray.z;
            let p = near + ray * t;
            (t > 0.0).then_some((t, [p.x, p.y]))
        };
        let shapes = self.discovery.shapes.iter();
        let floor = shapes
            .zip(&self.discovery.floors)
            .enumerate()
            .filter(|(_, (_, is_seen))| **is_seen)
            .filter_map(|(number, (shape, _))| {
                down_to(level.floor_height(number)).filter(|(_, p)| is_inside(shape, *p))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let at_feet = || down_to(units(level.body()?.z));
        floor.or_else(at_feet).map(|(_, p)| p)
    }
}

/// A ring on the ground.
fn add_marker(out: &mut Vec<doom_gl::Vertex>, centre: Point, height: f32) {
    const PARTS: usize = 24;
    let at = |i: usize| {
        let (sin, cos) = (i as f32 / PARTS as f32 * TAU).sin_cos();
        [centre[0] + cos * 14.0, centre[1] + sin * 14.0]
    };
    for i in 0..PARTS {
        stroke(out, at(i), at(i + 1), height, 3.0, [1.0, 0.85, 0.3, 1.0]);
    }
}
