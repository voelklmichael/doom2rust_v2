//! The level in numbers that are easy to draw with: floats, and only what can be seen.
use crate::geometry::{Point, clip, right_of};
use doom_pictures::scene::LevelScene;
use doom_sim::info::BRIGHT;
use doom_sim::level::{Sector, Vertex};
use doom_sim::player::WeaponType;
use doom_sim::prelude::{
    Angle, Fixed, LineFlags, Mobj, MobjFlags, MobjKind, MobjRef, NF_SUBSECTOR, Player, SpriteNum,
};
use std::f32::consts::TAU;

pub fn units(f: Fixed) -> f32 {
    f.0 as f32 / 65536.0
}

/// Radians counterclockwise from east.
pub fn radians(angle: Angle) -> f32 {
    angle.0 as f32 / 4294967296.0 * TAU
}

pub fn angle(radians: f32) -> Angle {
    Angle((radians / TAU * 4294967296.0) as i64 as u32)
}

/// One side of a line and the sector on it.
#[derive(Copy, Clone, Default)]
pub struct Side {
    pub floor: f32,
    pub ceiling: f32,
    pub light: f32,
    pub has_sky: bool,
    /// Numbers of textures, 0 for none.
    pub top: usize,
    pub middle: usize,
    pub bottom: usize,
    pub x_offset: f32,
    pub y_offset: f32,
}

#[derive(Copy, Clone)]
pub struct Line {
    pub a: Point,
    pub b: Point,
    pub front: Side,
    pub back: Option<Side>,
    pub flags: LineFlags,
}

impl Line {
    /// A wall, a shut door, or a secret passage that is made to look like a wall.
    pub fn is_opaque(&self) -> bool {
        let has_middle = |back: Side| self.front.middle > 0 || back.middle > 0;
        self.is_shut() || self.is_secret() && self.back.is_some_and(has_middle)
    }

    pub fn is_secret(&self) -> bool {
        self.flags.intersects(LineFlags::SECRET)
    }

    /// Nothing can be seen past it.
    pub fn is_shut(&self) -> bool {
        self.back.is_none_or(|back| {
            self.front.floor.max(back.floor) >= self.front.ceiling.min(back.ceiling)
        })
    }

    /// A door that is still shut and is not a secret one (those are for the player to find).
    pub fn is_shut_door(&self) -> bool {
        let is_shut = |side: &Side| side.ceiling <= side.floor;
        !self.is_secret()
            && self
                .back
                .is_some_and(|b| is_shut(&b) || is_shut(&self.front))
    }

    /// Some openings only pretend to be walls, and have to be taken for one, that is one-sided:
    /// a secret door that is still shut shows what would be the texture above the door, and a fake wall
    /// is a picture without holes hung over the whole opening. `solid` gives the height of such a
    /// picture. A fake wall is only there for who looks at its face, here from `p`.
    pub fn as_seen_from(mut self, p: Point, solid: impl FnOnce(usize) -> Option<f32>) -> Self {
        let Some(back) = self.back else {
            return self;
        };
        if self.is_secret() && back.ceiling <= back.floor {
            self.back = None;
            self.front.middle = self.front.top;
            let is_bottom = !self.flags.intersects(LineFlags::DONT_PEG_TOP);
            self.flags.set(LineFlags::DONT_PEG_BOTTOM, is_bottom);
        } else if self.front.middle > 0 && right_of(self.a, self.b, p) {
            let front = self.front;
            let opening = front.ceiling.min(back.ceiling) - front.floor.max(back.floor);
            if solid(front.middle).is_some_and(|height| height >= opening) {
                self.back = None;
                // hung like the walls beside it
                self.flags.remove(LineFlags::DONT_PEG_BOTTOM);
            }
        }
        self
    }
}

/// A thing in the level.
#[derive(Copy, Clone)]
pub struct Thing<'a> {
    pub id: MobjRef,
    pub mobj: &'a Mobj,
    pub light: f32,
    /// What a player has in their hands.
    pub weapon: Option<WeaponType>,
}

impl Thing<'_> {
    pub fn position(&self) -> [f32; 3] {
        [units(self.mobj.x), units(self.mobj.y), units(self.mobj.z)]
    }
    pub fn ground(&self) -> Point {
        ground_of(self.mobj)
    }
    /// A monster (alive or dead) or something flying at somebody.
    pub fn is_hostile(&self) -> bool {
        let hostile = MobjFlags::COUNT_KILL | MobjFlags::MISSILE;
        self.mobj.flags.intersects(hostile) || self.mobj.kind == MobjKind::Skull
    }
    /// Can be shot and is not dead.
    pub fn is_target(&self) -> bool {
        self.mobj.flags.intersects(MobjFlags::SHOOTABLE) && self.mobj.health > 0
    }
    pub fn is_barrel(&self) -> bool {
        self.mobj.sprite == SpriteNum::Bar1
    }
}

/// A level that can be asked for its parts.
#[derive(Copy, Clone)]
pub struct Level<'a> {
    pub scene: LevelScene<'a>,
    /// How much lighter everything is than its sector, from 0 to 1.
    pub extra_light: f32,
}

impl<'a> Level<'a> {
    pub fn new(scene: &LevelScene<'a>) -> Self {
        Self {
            scene: *scene,
            extra_light: 0.0,
        }
    }

    /// With the light of the player's shots.
    pub fn lit_by_shots(scene: &LevelScene<'a>) -> Self {
        let mut level = Self::new(scene);
        level.extra_light = level.player().extra_light as f32 * 16.0 / 255.0;
        level
    }

    pub fn player(&self) -> &'a Player {
        &self.scene.world.roster.players[self.scene.rules.console_player]
    }

    /// The body of the player at the screen, if it is there yet.
    pub fn body(&self) -> Option<&'a Mobj> {
        self.scene.world.thinkers.get(self.player().mo)
    }

    /// Tics since the start of the level.
    pub fn time(&self) -> i32 {
        self.scene.world.thinkers.level_time
    }

    fn side(&self, number: usize) -> Side {
        let side = &self.scene.world.level.sides[number];
        let sector = &self.scene.world.level[side.sector];
        let shown = |texture: usize| self.scene.assets.texture_translation[texture];
        Side {
            floor: units(sector.floor_height),
            ceiling: units(sector.ceiling_height),
            light: self.light_of(sector),
            has_sky: sector.ceiling_flat == self.scene.assets.surfaces.sky_flat,
            top: shown(side.top_texture),
            middle: shown(side.middle_texture),
            bottom: shown(side.bottom_texture),
            x_offset: units(side.column_offset),
            y_offset: units(side.row_offset),
        }
    }

    pub fn lines(&self) -> impl Iterator<Item = Line> + 'a {
        let level = *self;
        let geometry = &self.scene.world.level;
        geometry.lines.iter().map(move |line| Line {
            a: point(&geometry[line.v1]),
            b: point(&geometry[line.v2]),
            front: level.side(line.side(0)),
            back: line.sides[1].map(|side| level.side(side)),
            flags: line.flags,
        })
    }

    /// The shape of each subsector: a big square clipped by the lines down the BSP tree and by its own.
    pub fn floor_shapes(&self) -> Vec<Vec<Point>> {
        const BIG: f32 = 32768.0;
        let level = &self.scene.world.level;
        let mut shapes = vec![Vec::new(); level.subsectors.len()];
        let square = vec![[-BIG, -BIG], [-BIG, BIG], [BIG, BIG], [BIG, -BIG]];
        // a map with a single subsector has no nodes
        let root = level.nodes.len().checked_sub(1).unwrap_or(NF_SUBSECTOR);
        let mut stack = vec![(root, square)];
        while let Some((number, mut polygon)) = stack.pop() {
            if number & NF_SUBSECTOR != 0 {
                let number = number & !NF_SUBSECTOR;
                let subsector = &level.subsectors[number];
                let first = subsector.first_line as usize;
                for seg in &level.segs[first..first + subsector.line_count as usize] {
                    let (a, b) = (point(&level[seg.v1]), point(&level[seg.v2]));
                    polygon = clip(&polygon, a, [b[0] - a[0], b[1] - a[1]], true);
                }
                shapes[number] = polygon;
                continue;
            }
            let node = &level.nodes[number];
            let start = [units(node.line.x), units(node.line.y)];
            let along = [units(node.line.dx), units(node.line.dy)];
            stack.push((node.children[0], clip(&polygon, start, along, true)));
            stack.push((node.children[1], clip(&polygon, start, along, false)));
        }
        shapes
    }

    /// How light it is in a sector, from 0 to 1, for the eyes of the player.
    pub fn light_of(&self, sector: &Sector) -> f32 {
        if self.player().vision.is_some() {
            1.0
        } else {
            sector.light_level as f32 / 255.0 + self.extra_light
        }
    }

    pub fn sector_of(&self, subsector: usize) -> &'a Sector {
        let level = &self.scene.world.level;
        &level[level.subsectors[subsector].sector]
    }

    pub fn floor_height(&self, subsector: usize) -> f32 {
        units(self.sector_of(subsector).floor_height)
    }

    pub fn subsector_at(&self, [x, y]: Point) -> usize {
        let fixed = |units: f32| Fixed((units * 65536.0) as i32);
        self.scene
            .world
            .level
            .point_in_subsector(fixed(x), fixed(y))
            .0
    }

    pub fn things(&self) -> Vec<Thing<'a>> {
        let world = self.scene.world;
        let mut things = Vec::new();
        for sector in &world.level.sectors {
            let mut next = sector.things;
            while let Some(id) = next {
                let mobj = &world.thinkers[id];
                things.push(Thing {
                    id,
                    mobj,
                    light: if mobj.frame & BRIGHT != 0 {
                        1.0
                    } else {
                        self.light_of(sector)
                    },
                    weapon: (mobj.player).map(|player| world.roster.players[player.0].ready_weapon),
                });
                next = mobj.sector_next;
            }
        }
        things
    }
}

fn point(vertex: &Vertex) -> Point {
    [units(vertex.x), units(vertex.y)]
}

/// Where a thing stands.
pub fn ground_of(mobj: &Mobj) -> Point {
    [units(mobj.x), units(mobj.y)]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(a: Point, b: Point, back_ceiling: Option<f32>) -> Line {
        let side = |ceiling| Side {
            ceiling,
            ..Side::default()
        };
        Line {
            a,
            b,
            front: side(128.0),
            back: back_ceiling.map(side),
            flags: LineFlags::MAPPED,
        }
    }

    #[test]
    fn a_shut_secret_door_passes_for_a_wall() {
        let mut door = line([0.0, 0.0], [0.0, 64.0], Some(0.0));
        door.flags |= LineFlags::SECRET;
        door.front.top = 7;
        let wall = door.as_seen_from([1.0, 1.0], |_| None);
        assert!(wall.back.is_none());
        assert_eq!(wall.front.middle, 7);
        // once it is open it is a doorway like any other
        door.back.as_mut().expect("two-sided").ceiling = 72.0;
        assert!(door.as_seen_from([1.0, 1.0], |_| None).back.is_some());
    }

    #[test]
    fn a_fake_wall_hides_only_from_its_face() {
        let mut window = line([0.0, 0.0], [0.0, 64.0], Some(72.0));
        window.front.middle = 3;
        // the right of a line running north is east
        let (front, behind) = ([1.0, 1.0], [-1.0, 1.0]);
        assert!(window.as_seen_from(front, |_| Some(128.0)).back.is_none());
        assert!(window.as_seen_from(behind, |_| Some(128.0)).back.is_some());
        // a grate can be seen through
        assert!(window.as_seen_from(front, |_| None).back.is_some());
    }

    #[test]
    fn shut_doors_are_opaque() {
        let (a, b) = ([0.0, -10.0], [0.0, 10.0]);
        assert!(line(a, b, None).is_opaque());
        assert!(line(a, b, Some(0.0)).is_opaque());
        assert!(!line(a, b, Some(128.0)).is_opaque());
    }
}
