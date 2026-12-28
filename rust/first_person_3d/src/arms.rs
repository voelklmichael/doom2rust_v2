//! Finer pictures of the weapons in the hands, from a folder: rendered from models, with a movement for every shot.
//!
//! `NAME_ready_TIC.rgba` is the weapon in rest, `NAME_attack_TIC.rgba` a shot, and `NAME_flash_TIC.rgba` the light of the shot,
//! on top of the other. Each is shown from that tic on, until the next one.
use doom_gl::{Filter, Painter, Texture};
use doom_level_3d::files::Files;
use doom_sim::info::StateId;
use doom_sim::player::WeaponType;
use std::collections::{BTreeMap, HashMap};
#[cfg(not(target_arch = "wasm32"))]
use std::time::Duration;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;

/// After how long no further picture is loaded ahead before the next frame.
#[cfg(not(target_arch = "wasm32"))]
const AT_ONCE: Duration = Duration::from_millis(4);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Phase {
    Ready,
    Attack,
    Flash,
}

/// What a weapon does, and for how many tics it has done so.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Moment {
    pub phase: Phase,
    pub tic: i32,
}

/// A picture and where it lies on a screen of 320 by 200 pixels, whose middle row is that of the horizon.
#[derive(Clone, Copy)]
pub struct ArmPicture {
    pub texture: Texture,
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

/// The pictures of one movement, by the tic from which they are shown.
type Movement = BTreeMap<i32, Shot>;

struct Shot {
    /// The file in the folder of the weapons.
    file: String,
    /// Loaded when it is first needed; none if the file is broken.
    picture: Option<Option<ArmPicture>>,
}

impl Shot {
    fn picture(&mut self, painter: &Painter, files: Option<&Files>) -> Option<ArmPicture> {
        *self.picture.get_or_insert_with(|| {
            let picture = files
                .and_then(|files| files.read("weapons", &self.file))
                .and_then(|data| load(painter, &data));
            if picture.is_none() {
                eprintln!("weapons/{}: cannot be read", self.file);
            }
            picture
        })
    }
}

pub struct Arms {
    movements: HashMap<(&'static str, Phase), Movement>,
    files: Option<Files>,
}

impl Moment {
    /// The states of a weapon follow each other in the table: rest, down, up, attack, flash.
    pub fn of(weapon: WeaponType, state: StateId, tics_left: i32) -> Self {
        let info = weapon.info();
        let since = |phase, first: StateId| {
            let before = state as usize - first as usize;
            let before: i32 = (0..before).map(|n| first.plus(n).info().tics).sum();
            let tic = before + (state.info().tics - tics_left).max(0);
            Self { phase, tic }
        };
        match info.flash_state {
            Some(flash) if state >= flash => since(Phase::Flash, flash),
            _ if state >= info.attack_state => since(Phase::Attack, info.attack_state),
            _ if state >= info.ready_state && state < info.down_state => {
                since(Phase::Ready, info.ready_state)
            }
            _ => Self {
                phase: Phase::Ready,
                tic: 0,
            },
        }
    }
}

impl Arms {
    pub fn new(files: Option<Files>) -> Self {
        let mut movements: HashMap<_, Movement> = HashMap::new();
        let names = files.iter().flat_map(|files| files.names("weapons"));
        for file in names {
            if let Some(stem) = file.strip_suffix(".rgba")
                && let Some((name, moment)) = parse(stem)
            {
                let picture = None;
                let movement = movements.entry((name, moment.phase)).or_default();
                movement.insert(moment.tic, Shot { file, picture });
            }
        }
        Self { movements, files }
    }

    /// Whether there are pictures of this weapon; else it is shown as in the original.
    pub fn has(&self, weapon: WeaponType) -> bool {
        self.movements.contains_key(&(name(weapon), Phase::Ready))
    }

    /// The moment whose picture is shown: the last one until now. A weapon rests until the first picture of its shot.
    fn shown(&self, weapon: &'static str, moment: Moment) -> Option<Moment> {
        let last = |phase, until| {
            let movement = self.movements.get(&(weapon, phase))?;
            let (&tic, _) = movement.range(..=until).next_back()?;
            Some(Moment { phase, tic })
        };
        let shown = last(moment.phase, moment.tic);
        if moment.phase == Phase::Attack {
            shown.or_else(|| last(Phase::Ready, 0))
        } else {
            shown
        }
    }

    pub fn get(
        &mut self,
        painter: &Painter,
        weapon: WeaponType,
        moment: Moment,
    ) -> Option<ArmPicture> {
        let shown = self.shown(name(weapon), moment)?;
        let movement = self.movements.get_mut(&(name(weapon), shown.phase))?;
        movement
            .get_mut(&shown.tic)?
            .picture(painter, self.files.as_ref())
    }

    /// Loads pictures of a weapon that will be needed soon, but not all at once: together they would take too long.
    pub fn prepare(&mut self, painter: &Painter, weapon: WeaponType) {
        // the browser has no clock of this kind, and so loads one at a time there
        #[cfg(not(target_arch = "wasm32"))]
        let start = Instant::now();
        for phase in [Phase::Ready, Phase::Attack, Phase::Flash] {
            let movement = self.movements.get_mut(&(name(weapon), phase));
            let shots = movement.into_iter().flat_map(BTreeMap::values_mut);
            for shot in shots.filter(|shot| shot.picture.is_none()) {
                shot.picture(painter, self.files.as_ref());
                #[cfg(target_arch = "wasm32")]
                let is_late = true;
                #[cfg(not(target_arch = "wasm32"))]
                let is_late = start.elapsed() > AT_ONCE;
                if is_late {
                    return;
                }
            }
        }
    }
}

const NAMES: [(WeaponType, &str); 9] = [
    (WeaponType::Fist, "fist"),
    (WeaponType::Pistol, "pistol"),
    (WeaponType::Shotgun, "shotgun"),
    (WeaponType::Chaingun, "chaingun"),
    (WeaponType::Missile, "rocket"),
    (WeaponType::Plasma, "plasma"),
    (WeaponType::Bfg, "bfg"),
    (WeaponType::Chainsaw, "chainsaw"),
    (WeaponType::Supershotgun, "supershotgun"),
];

fn name(weapon: WeaponType) -> &'static str {
    NAMES[weapon as usize].1
}

/// Takes the name of a file apart.
fn parse(file: &str) -> Option<(&'static str, Moment)> {
    let mut parts = file.split('_');
    let weapon = parts.next()?;
    let (_, name) = NAMES.into_iter().find(|&(_, name)| name == weapon)?;
    let phase = match parts.next()? {
        "ready" => Phase::Ready,
        "attack" => Phase::Attack,
        "flash" => Phase::Flash,
        _ => return None,
    };
    let tic = parts.next()?.parse().ok()?;
    Some((name, Moment { phase, tic }))
}

/// The file has six numbers as `u32`: the width and height of the picture, how far it is from the left and the top of the whole
/// view, and the width and height of that view. Then come the pixels.
fn load(painter: &Painter, data: &[u8]) -> Option<ArmPicture> {
    let (header, pixels) = data.split_at_checked(24)?;
    let word = |i: usize| u32::from_le_bytes(std::array::from_fn(|k| header[4 * i + k]));
    let [width, height, left, top, whole_width, whole_height] = std::array::from_fn(word);
    if pixels.len() != width as usize * height as usize * 4 || whole_height == 0 {
        return None;
    }
    // the pixels of the original are higher than wide
    let (across, down) = (240.0 / whole_height as f32, 200.0 / whole_height as f32);
    Some(ArmPicture {
        texture: painter.upload((width as usize, height as usize), pixels, Filter::Smooth),
        left: 160.0 + (left as f32 - whole_width as f32 / 2.0) * across,
        top: top as f32 * down,
        width: width as f32 * across,
        height: height as f32 * down,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_in_the_order_of_the_weapons() {
        for (number, (weapon, _)) in NAMES.into_iter().enumerate() {
            assert_eq!(weapon as usize, number);
        }
    }

    #[test]
    fn a_file_name_says_the_weapon_and_the_moment() {
        let moment = Moment {
            phase: Phase::Attack,
            tic: 17,
        };
        assert_eq!(parse("shotgun_attack_017"), Some(("shotgun", moment)));
        assert_eq!(parse("shotgun_attack"), None);
        assert_eq!(parse("spoon_attack_017"), None);
    }

    #[test]
    fn a_weapon_is_always_shown() {
        let mut arms = Arms::new(None);
        for (phase, tic) in [(Phase::Ready, 0), (Phase::Attack, 4), (Phase::Flash, 2)] {
            let shot = Shot {
                file: String::new(),
                picture: None,
            };
            let movement = arms.movements.entry(("pistol", phase)).or_default();
            movement.insert(tic, shot);
        }
        let shown = |phase, tic| {
            let shown = arms.shown("pistol", Moment { phase, tic });
            shown.map(|moment| (moment.phase, moment.tic))
        };
        assert_eq!(shown(Phase::Attack, 3), Some((Phase::Ready, 0)));
        assert_eq!(shown(Phase::Attack, 9), Some((Phase::Attack, 4)));
        assert_eq!(shown(Phase::Flash, 1), None);
    }

    #[test]
    fn a_shot_goes_on_from_state_to_state() {
        let of = |state, left| {
            let moment = Moment::of(WeaponType::Shotgun, state, left);
            (moment.phase, moment.tic)
        };
        assert_eq!(of(StateId::Sgun, 1), (Phase::Ready, 0));
        assert_eq!(of(StateId::Sgunup, 1), (Phase::Ready, 0));
        assert_eq!(of(StateId::Sgun1, 3), (Phase::Attack, 0));
        assert_eq!(of(StateId::Sgun2, 7), (Phase::Attack, 3));
        assert_eq!(of(StateId::Sgun3, 1), (Phase::Attack, 14));
        assert_eq!(of(StateId::Sgunflash2, 3), (Phase::Flash, 4));
        let saw = Moment::of(WeaponType::Chainsaw, StateId::Sawb, 2);
        assert_eq!((saw.phase, saw.tic), (Phase::Ready, 6));
    }
}
