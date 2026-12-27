//! Monsters and other things as models, from a folder. `third_person/tools/build_models.py` makes the files of the monsters, and
//! describes them; `build_props.py` those of what does not walk.
use crate::level::{Level, Thing, radians};
use doom_gl::{Filter, Model, ModelData, Painter, Part, Pose};
use doom_pictures::scene::LevelScene;
use doom_sim::info::StateId;
use doom_sim::player::WeaponType;
use doom_sim::prelude::{Mobj, MobjFlags, SpriteNum};
use std::collections::HashMap;
use std::f32::consts::TAU;
use std::ops::Range;
use std::path::{Path, PathBuf};

/// Frames per second in the files.
const FPS: f32 = 24.0;
/// Up to which distance each but the last detail is drawn.
const DETAILS: [f32; 2] = [450.0, 1100.0];
/// How near a monster hits instead of throwing something, if it does both in the same states.
const REACH: f32 = 84.0;

/// What shows its front to the viewer from everywhere, as in the original.
const FACING: [SpriteNum; 12] = [
    SpriteNum::Soul,
    SpriteNum::Pinv,
    SpriteNum::Mega,
    SpriteNum::Pins,
    SpriteNum::Suit,
    SpriteNum::Pvis,
    SpriteNum::Pmap,
    SpriteNum::Pstr,
    SpriteNum::Bsku,
    SpriteNum::Ysku,
    SpriteNum::Rsku,
    SpriteNum::Ceye,
];

struct Monster {
    model: Model,
    /// The parts of each detail, the finest first.
    parts: Vec<Vec<Part>>,
    /// The frames of each clip.
    clips: HashMap<String, Range<usize>>,
}

/// Reads numbers from the start of a file.
struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, count: usize) -> Option<&'a [u8]> {
        let (taken, rest) = self.0.split_at_checked(count)?;
        self.0 = rest;
        Some(taken)
    }
    fn words<const N: usize>(&mut self) -> Option<[usize; N]> {
        let bytes = self.take(4 * N)?;
        let word = |i: usize| u32::from_le_bytes(std::array::from_fn(|k| bytes[4 * i + k]));
        Some(std::array::from_fn(|i| word(i) as usize))
    }
}

impl Monster {
    fn parse(painter: &Painter, data: &[u8]) -> Option<Self> {
        let mut data = Reader(data);
        if data.take(4)? != b"DM01" {
            return None;
        }
        let [textures, parts, corners, indices, joints, clips] = data.words()?;
        let mut pictures = Vec::new();
        for _ in 0..textures {
            let [width, height] = data.words()?;
            let pixels = data.take(width.checked_mul(height)?.checked_mul(4)?)?;
            pictures.push(painter.upload((width, height), pixels, Filter::Smooth));
        }
        let mut details = Vec::new();
        for _ in 0..parts {
            let [detail, texture, first, count, flags] = data.words()?;
            if detail > DETAILS.len() || first + count > indices {
                return None;
            }
            if details.len() <= detail {
                details.resize_with(detail + 1, Vec::new);
            }
            details[detail].push(Part {
                texture: *pictures.get(texture)?,
                first,
                count,
                is_two_sided: flags & 2 != 0,
                is_clear: flags & 1 != 0,
            });
        }
        let corners = data.take(corners.checked_mul(48)?)?;
        let indices = data.take(indices.checked_mul(4)?)?;
        let mut frames = 0;
        let mut named = HashMap::new();
        for _ in 0..clips {
            let name = data.take(16)?.iter().map(|&byte| char::from(byte));
            let name = name.take_while(|&letter| letter != '\0').collect();
            let [count] = data.words()?;
            named.insert(name, frames..frames + count);
            frames += count;
        }
        let poses = data.take(frames.checked_mul(joints)?.checked_mul(48)?)?;
        let is_whole = data.0.is_empty() && !details.is_empty() && joints > 0;
        let has_frames = named.values().all(|clip| !clip.is_empty());
        (is_whole && has_frames && named.contains_key("stand")).then(|| Self {
            model: painter.upload_model(&ModelData {
                corners,
                indices,
                joints,
                poses,
            }),
            parts: details,
            clips: named,
        })
    }

    /// The frames that show what a monster is doing. None if only the sprites can show it.
    /// The clips of a player are named after their weapon too, if they move differently with it.
    fn frames(
        &self,
        mobj: &Mobj,
        weapon: Option<WeaponType>,
        is_near: bool,
        time: i32,
    ) -> Option<(usize, usize, f32)> {
        let is_torn = mobj
            .state
            .is_some_and(|state| (StateId::PlayXdie1..=StateId::PlayXdie9).contains(&state));
        if is_torn && !self.clips.contains_key("gib") {
            // not much is left of this marine, so a whole body would be wrong
            return None;
        }
        if mobj.info().flags.contains(MobjFlags::MISSILE) && !mobj.has(MobjFlags::MISSILE) {
            // it explodes, which only the sprites show
            return None;
        }
        let (mut action, mut through) = Action::of(mobj)?;
        if mobj.info().see_state.is_none() && self.clips.contains_key("death") {
            // a body that has been lying there since before the level began
            let how = if is_torn { Action::Gib } else { Action::Death };
            (action, through) = (how, 1.0);
        }
        let names: &[&str] = match action {
            Action::Stand => &["stand"],
            Action::Walk => &["walk", "stand"],
            Action::Attack if is_near => &["melee", "missile", "stand"],
            Action::Attack => &["missile", "melee", "stand"],
            Action::Pain => &["pain", "stand"],
            Action::Death | Action::Raise => &["death"],
            Action::Gib => &["gib", "death"],
        };
        let clip = names.iter().find_map(|name| {
            let with_weapon = weapon.map(|weapon| format!("{name}{}", weapon as usize));
            with_weapon
                .and_then(|name| self.clips.get(&name))
                .or_else(|| self.clips.get(*name))
        })?;
        let last = (clip.len() - 1) as f32;
        let at = match action {
            // not all in step
            Action::Stand => {
                let tics = time + (mobj.x.0 >> 16) * 23 + (mobj.y.0 >> 16);
                (tics as f32 / 35.0 * FPS).rem_euclid(last.max(1.0))
            }
            Action::Raise => (1.0 - through) * last,
            _ => through * last,
        };
        let first = clip.start + at as usize;
        Some((first, (first + 1).min(clip.end - 1), at.fract()))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Action {
    Stand,
    Walk,
    Attack,
    Pain,
    Death,
    Gib,
    Raise,
}

impl Action {
    /// What a monster is doing, and how far through it is (0 to 1).
    fn of(mobj: &Mobj) -> Option<(Self, f32)> {
        let info = mobj.info();
        let state = mobj.state?;
        // a player fires in a state of their own, which comes before the one for monsters
        let shot = mobj.player.is_some().then_some(StateId::PlayAtk2);
        [
            (Self::Stand, info.spawn_state),
            (Self::Walk, info.see_state),
            (Self::Attack, shot),
            (Self::Attack, info.missile_state),
            (Self::Attack, info.melee_state),
            (Self::Pain, info.pain_state),
            (Self::Death, info.death_state),
            (Self::Gib, info.gib_state),
            (Self::Raise, info.raise_state),
        ]
        .into_iter()
        .find_map(|(action, first)| {
            // the others end with walking on
            let end = info.see_state.filter(|_| action != Self::Walk);
            Some((action, through(first?, end, state, mobj.tics)?))
        })
    }
}

/// How far `state`, which lasts another `tics`, is through the states from `first` on, until they repeat or reach `end`.
fn through(first: StateId, end: Option<StateId>, state: StateId, tics: i32) -> Option<f32> {
    let mut chain = Vec::new();
    let mut next = Some(first);
    while let Some(id) = next.filter(|id| Some(*id) != end && !chain.contains(id)) {
        chain.push(id);
        next = id.info().next;
    }
    let at = chain.iter().position(|&id| id == state)?;
    // the last state of the dead has no end
    let length = |id: &StateId| id.info().tics.max(0);
    let total: i32 = chain.iter().map(length).sum();
    let before: i32 = chain[..at].iter().map(length).sum();
    let done = before + length(&state) - tics.clamp(0, length(&state));
    Some(if total > 0 {
        done as f32 / total as f32
    } else {
        1.0
    })
}

/// From where the monsters are seen.
pub struct Look {
    /// From the level to the window, column by column.
    pub matrix: [f32; 16],
    pub eye: [f32; 3],
    /// How much wider and higher than they are those that walk have to be, to look as large as their sprites do in this view.
    pub wider: f32,
    pub higher: f32,
    /// Whether they are darker the farther away they are.
    pub fades: bool,
    /// How bright they are, compared with how they would be in this light.
    pub brightness: f32,
}

/// The models, which both views share. They are loaded when a level begins, or when they are first needed.
pub struct Monsters {
    folder: Option<PathBuf>,
    loaded: HashMap<&'static str, Option<Monster>>,
}

impl Monsters {
    pub fn new(folder: Option<&Path>) -> Self {
        Self {
            folder: folder.map(|folder| folder.join("models")),
            loaded: HashMap::new(),
        }
    }

    /// Loads the models of all that is in the level, so that nothing stutters when it comes into sight.
    pub fn prepare(&mut self, painter: &Painter, scene: &LevelScene) {
        for thing in Level::new(scene).things() {
            self.of(painter, thing.mobj);
        }
    }

    fn of(&mut self, painter: &Painter, mobj: &Mobj) -> Option<&Monster> {
        let (folder, state) = (self.folder.as_ref()?, mobj.info().spawn_state?);
        let name = SpriteNum::NAMES[state.info().sprite as usize];
        self.loaded
            .entry(name)
            .or_insert_with(|| load(painter, folder, name))
            .as_ref()
    }

    /// Draws a monster; false if there is no model for what it is or does. `target` is where its enemy stands.
    pub fn draw(
        &mut self,
        painter: &Painter,
        look: &Look,
        thing: &Thing,
        target: Option<&Mobj>,
        time: i32,
    ) -> bool {
        let Some(monster) = self.of(painter, thing.mobj) else {
            return false;
        };
        let position = thing.position();
        let [x, y, z] = position;
        let is_near = target.is_some_and(|target| {
            let [tx, ty] = crate::level::ground_of(target);
            (tx - x).hypot(ty - y) < REACH
        });
        let Some(frames) = monster.frames(thing.mobj, thing.weapon, is_near, time) else {
            return false;
        };
        let away = [look.eye[0] - x, look.eye[1] - y];
        let distance = away[0].hypot(away[1]).max(1.0);
        let detail = DETAILS.iter().filter(|&&far| distance > far).count();
        let (sin, cos) = if FACING.contains(&thing.mobj.sprite) {
            (away[1] / distance, away[0] / distance)
        } else {
            radians(thing.mobj.angle).sin_cos()
        };
        // what does not walk is as wide as its sprite
        let is_alive = thing.mobj.info().see_state.is_some();
        let (wider, higher) = if is_alive {
            (look.wider, look.higher)
        } else {
            (1.0, 1.0)
        };
        let (sin, cos) = (sin * wider, cos * wider);
        // from above and a bit from where it is seen, so that no visible side is all dark
        let lit_from = [away[0] / distance * 0.6, away[1] / distance * 0.6, 0.8];
        let pose = Pose {
            matrix: look.matrix,
            place: [
                cos, sin, 0.0, 0.0, -sin, cos, 0.0, 0.0, 0.0, 0.0, higher, 0.0, x, y, z, 1.0,
            ],
            frames,
            light: thing.light,
            fades: look.fades,
            lit_from,
            color: if thing.mobj.has(MobjFlags::SHADOW) {
                // a spectre, which flickers
                [
                    0.12,
                    0.12,
                    0.14,
                    0.4 + 0.12 * (time as f32 / 9.0 * TAU).sin(),
                ]
            } else {
                [look.brightness, look.brightness, look.brightness, 1.0]
            },
        };
        let parts = &monster.parts[detail.min(monster.parts.len() - 1)];
        painter.draw_model(&monster.model, parts, &pose);
        true
    }
}

fn load(painter: &Painter, folder: &Path, name: &str) -> Option<Monster> {
    let path = folder.join(format!("{}.model", name.to_ascii_uppercase()));
    let data = std::fs::read(&path).ok()?;
    let monster = Monster::parse(painter, &data);
    if monster.is_none() {
        eprintln!("{}: not as expected, keeping the sprites", path.display());
    }
    monster
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states_become_parts_of_an_action() {
        let death = |state, tics| through(StateId::PossDie1, Some(StateId::PossRun1), state, tics);
        assert_eq!(death(StateId::PossDie1, 5), Some(0.0));
        assert_eq!(death(StateId::PossDie3, 5), Some(0.5));
        assert_eq!(death(StateId::PossDie5, -1), Some(1.0));
        assert_eq!(death(StateId::PossRun1, 4), None);
        // walking starts over after the eighth step
        let walk = |state, tics| through(StateId::PossRun1, None, state, tics);
        assert_eq!(walk(StateId::PossRun1, 4), Some(0.0));
        assert_eq!(walk(StateId::PossRun8, 0), Some(1.0));
    }
}
