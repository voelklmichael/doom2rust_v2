//! The level from above, as in Diablo: a camera that can be turned, tilted and moved away, a HUD, and a mouse that walks
//! and shoots. It only reads the level; what the mouse wants is handed to the engine as a [`Steer`].
mod camera;
mod discovery;
mod hud;
mod map;
mod pilot;
mod walls;

pub use camera::Camera;
pub use hud::key_at;

use discovery::Discovery;
use doom_gl::{Area, Painter, Style, vertex};
use doom_level_3d::faces::Faces;
use doom_level_3d::files::Files;
use doom_level_3d::geometry::{Point, Sight, distance, is_inside};
use doom_level_3d::level::{Level, Line, Thing, ground_of, radians, units};
use doom_level_3d::models::{self, Models};
use doom_level_3d::monsters::{Look, Monsters};
use doom_level_3d::overlay;
use doom_level_3d::shapes::{gray, stroke};
use doom_level_3d::sprites::{bring_nearer, is_around, sprite_of, stand};
use doom_level_3d::textures::{Batches, Key, Textures};
use doom_pictures::scene::{Art, LevelScene};
use doom_sim::prelude::{MobjFlags, MobjRef, PlayerState};
use doom_sim::steering::{Steer, SteerPace};
use glam::{Mat4, Vec3};
use pilot::{Goal, Pilot};
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_4, TAU};
use walls::Walls;

/// How much nearer an explosion is than it should be, so that the wall that was hit does not cut it.
const NEARER: f32 = 40.0;
/// Monsters this near are noticed even if they cannot be seen.
const CLOSE: f32 = 192.0;
/// Where the light that shows the relief of walls and floors comes from, seen from the middle of the player.
const LAMP: Vec3 = Vec3::new(0.0, 0.0, 48.0);
/// How bright what is out of sight is; the same as in the shader for the level.
const UNSEEN: f32 = 0.35;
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
    pub fn new(painter: &Painter, folder: Option<Files>) -> Self {
        Self {
            camera: Camera::new(),
            models: Models::load(folder.as_ref()),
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
        let level = Level::new(scene);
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

    /// Draws the level, the HUD, the map and what is over them into a part of the window. `picture` is where the original
    /// screen would be.
    pub fn draw(
        &mut self,
        painter: &Painter,
        monsters: &mut Monsters,
        scene: &LevelScene,
        area: Area,
        picture: Area,
    ) {
        painter.set_area(area);
        painter.clear(BACKGROUND);
        self.textures.art = scene.art;
        let level = Level::new(scene);
        let Some(body) = level.body() else {
            return;
        };
        let aspect = area[2] / area[3];
        let player = ground_of(body);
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
            (painter, monsters),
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
        overlay::draw(painter, &mut self.textures, &level, (area, picture));
    }

    fn draw_level(
        &mut self,
        (painter, monsters): (&Painter, &mut Monsters),
        level: &Level,
        lines: &[Line],
        things: &[Thing],
        sight: &Sight,
        (target, matrix, area): (Vec3, Mat4, Area),
    ) {
        let floors = self.floors(painter, level);
        let faces = Faces {
            painter,
            textures: &mut self.textures,
            level,
        };
        let walls = Walls {
            faces,
            eye: self.camera.ground(target),
        }
        .build(lines, &self.discovery.walls, sight.from);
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
            depth: true,
            blend: false,
            sight_from: Some(sight.from),
            lamp: Some((target + LAMP).to_array()),
            ..Style::flat(matrix.to_cols_array())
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
        ] {
            painter.set_style(&style);
            self.textures.draw(painter, batches);
        }

        let look = Look {
            matrix: matrix.to_cols_array(),
            eye: self.camera.position(target).to_array(),
            // sprites stand upright, while a body is foreshortened from above
            wider: 1.12,
            higher: 1.3,
            fades: false,
            brightness: 1.0,
        };
        let has_models = self.textures.art == Art::Hd;
        let mut standing = Batches::new();
        for thing in things {
            let look = Look {
                // as dark as the floor there
                brightness: if sight.reaches(thing.ground()) {
                    1.0
                } else {
                    UNSEEN
                },
                ..look
            };
            let enemy = level.scene.world.thinkers.get(thing.mobj.target);
            if !has_models || !monsters.draw(painter, &look, thing, enemy, level.time()) {
                self.add_thing(&mut standing, painter, level, (thing, &look));
            }
        }
        if let Some(at) = self.pilot.destination() {
            let ring = standing.entry(Key::White).or_default();
            add_marker(ring, at, target.z - 31.0);
        }
        painter.set_style(&thing);
        self.textures.draw(painter, &standing);
    }

    fn floors(&mut self, painter: &Painter, level: &Level) -> Batches {
        let mut floors = Batches::new();
        let pieces = self
            .discovery
            .pieces
            .shapes
            .iter()
            .zip(&self.discovery.floors);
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

    fn add_thing(
        &mut self,
        out: &mut Batches,
        painter: &Painter,
        level: &Level,
        (thing, seen): (&Thing, &Look),
    ) {
        let (mobj, position) = (thing.mobj, thing.position());
        let facing = radians(mobj.angle);
        let has_models = self.textures.art == Art::Hd;
        if let (true, Some(mesh)) = (has_models && thing.is_barrel(), &self.models.barrel) {
            // turned so that they do not all look alike
            let turn = (mobj.x.0 >> 16 ^ mobj.y.0 >> 19) as f32 * FRAC_PI_4;
            models::barrel_model(out, mesh, position, turn, thing.light);
            return;
        }
        let sprite = sprite_of(level, mobj, facing, self.camera.yaw);
        let key = Key::Sprite(sprite.0);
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
        // stretched to make up for looking down on it
        let look = (self.camera.yaw, 1.0 / self.camera.pitch.cos());
        let floor = units(mobj.floor_z);
        stand(out, sprite, picture, (position, floor), look, color);
        if is_around(picture) {
            let corners = out.entry(key).or_default();
            let start = corners.len().saturating_sub(6);
            let far = Vec3::from(position).distance(Vec3::from(seen.eye));
            bring_nearer(
                &mut corners[start..],
                seen.eye,
                1.0 - NEARER / far.max(NEARER),
            );
        }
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
        let shapes = self.discovery.pieces.shapes.iter();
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
