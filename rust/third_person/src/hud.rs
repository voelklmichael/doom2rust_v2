//! Health and armor orbs, the weapon bar and the keys over the view.
use doom_gl::{Painter, Style, Vertex, vertex};
use doom_level_3d::geometry::Point;
use doom_level_3d::level::Level;
use doom_level_3d::shapes::{quad, rectangle};
use doom_level_3d::textures::{Batches, Key, Textures};
use doom_sim::player::{AmmoType, Armor, Card, Player, WeaponType};
use glam::Mat4;
use std::f32::consts::{FRAC_1_SQRT_2, PI};

/// The HUD is made for a window of this height, and is as wide as the window then is.
const HEIGHT: f32 = 1080.0;
const RADIUS: f32 = 105.0;
/// How far the middle of an orb is from the edges.
const ORB: f32 = 135.0;
const SLOTS: usize = 7;
const SLOT: Point = [96.0, 100.0];
const GAP: f32 = 4.0;
const SLOT_Y: f32 = 20.0;

/// Weapons with the names of their pictures.
type Weapons = &'static [(WeaponType, &'static str)];

/// The weapons in each slot (keys 1 to 7) with their pictures, the best one last, and what they shoot.
const WEAPONS: [(Weapons, Option<AmmoType>); SLOTS] = [
    (
        &[
            (WeaponType::Fist, "PUNGA0"),
            (WeaponType::Chainsaw, "CSAWA0"),
        ],
        None,
    ),
    (&[(WeaponType::Pistol, "PISGA0")], Some(AmmoType::Clip)),
    (
        &[
            (WeaponType::Shotgun, "SHOTA0"),
            (WeaponType::Supershotgun, "SGN2A0"),
        ],
        Some(AmmoType::Shell),
    ),
    (&[(WeaponType::Chaingun, "MGUNA0")], Some(AmmoType::Clip)),
    (&[(WeaponType::Missile, "LAUNA0")], Some(AmmoType::Misl)),
    (&[(WeaponType::Plasma, "PLASA0")], Some(AmmoType::Cell)),
    (&[(WeaponType::Bfg, "BFUGA0")], Some(AmmoType::Cell)),
];

const KEY_PICTURES: [(Card, &str); 6] = [
    (Card::Bluecard, "STKEYS0"),
    (Card::Yellowcard, "STKEYS1"),
    (Card::Redcard, "STKEYS2"),
    (Card::Blueskull, "STKEYS3"),
    (Card::Yellowskull, "STKEYS4"),
    (Card::Redskull, "STKEYS5"),
];

fn slot_x(slot: usize, width: f32) -> f32 {
    let step = SLOT[0] + GAP;
    (width - SLOTS as f32 * step + GAP) / 2.0 + slot as f32 * step
}

/// The weapon key for a click at `(x, y)`, from the top left of a window of this size, if a slot is there.
pub fn key_at((x, y): (i32, i32), (width, height): (u32, u32)) -> Option<u8> {
    let scale = HEIGHT / height as f32;
    let (x, y) = (x as f32 * scale, HEIGHT - y as f32 * scale);
    let is_in = |slot: usize| {
        let left = slot_x(slot, width as f32 * scale);
        (left..left + SLOT[0]).contains(&x) && (SLOT_Y..SLOT_Y + SLOT[1]).contains(&y)
    };
    (0..SLOTS)
        .find(|&slot| is_in(slot))
        .map(|slot| b'1' + slot as u8)
}

/// A round shape in strips, up to `top` (-1 to 1), each point in the color that `shade` gives for its place in a circle of
/// radius 1.
fn shaded(
    out: &mut Vec<Vertex>,
    centre: Point,
    radius: f32,
    top: f32,
    shade: impl Fn(f32, f32) -> [f32; 4],
) {
    const STRIPS: usize = 48;
    const PARTS: usize = 32;
    let at = |part: usize, y: f32| {
        // closer together at the edge, where the shade changes most
        let side = (part as f32 / PARTS as f32 * PI).cos();
        let x = -side * (1.0 - y * y).max(0.0).sqrt();
        let place = [centre[0] + x * radius, centre[1] + y * radius, 0.0];
        vertex(place, [0.0, 0.0], shade(x, y))
    };
    let height = |strip: usize| -(strip as f32 / STRIPS as f32 * PI).cos();
    for strip in 0..STRIPS {
        let (low, high) = (height(strip), height(strip + 1).min(top));
        if high <= low {
            break;
        }
        for part in 0..PARTS {
            quad(
                out,
                [
                    at(part, low),
                    at(part + 1, low),
                    at(part + 1, high),
                    at(part, high),
                ],
            );
        }
    }
}

/// A glass ball in a metal ring, filled with something of this color.
fn orb(out: &mut Vec<Vertex>, centre: Point, fill: f32, [r, g, b]: [f32; 3]) {
    // the ring is lit from the top left, its inner edge from the other side
    let metal = |x: f32, y: f32, bright: f32| {
        let lit = bright * (0.62 + 0.38 * (y - x) * FRAC_1_SQRT_2);
        [0.62 * lit, 0.48 * lit, 0.27 * lit, 1.0]
    };
    shaded(out, centre, RADIUS + 14.0, 1.0, |_, _| {
        [0.03, 0.02, 0.02, 1.0]
    });
    shaded(out, centre, RADIUS + 12.0, 1.0, |x, y| metal(x, y, 1.0));
    shaded(out, centre, RADIUS + 5.0, 1.0, |x, y| metal(-x, -y, 0.55));
    // what is seen through the glass: darker behind the digits, so that they stand out, and with a gleam
    let behind_glass = |x: f32, y: f32, color: [f32; 3]| {
        let plate = 1.0 - 0.6 * (1.0 - (x * x + y * y) / 0.4).max(0.0).sqrt();
        let (gx, gy) = ((x + 0.40) / 0.30, (y - 0.52) / 0.24);
        let gleam = 0.42 * (1.0 - gx * gx - gy * gy).max(0.0);
        let [r, g, b] = color.map(|c| c * plate * (1.0 - gleam) + gleam);
        [r, g, b, 1.0]
    };
    shaded(out, centre, RADIUS, 1.0, |x, y| {
        let edge = 0.05 + 0.10 * (x * x + y * y).powi(3);
        behind_glass(x, y, [edge, 0.9 * edge, edge])
    });
    let top = 2.0 * fill.clamp(0.0, 1.0) - 1.0;
    shaded(out, centre, RADIUS, top, |x, y| {
        let depth = (1.0 - x * x - y * y).max(0.0).sqrt();
        // light from the top left, and some that comes through at the bottom right
        let lit = 0.22 + 0.80 * (0.62 * depth + 0.45 * (y - x) * FRAC_1_SQRT_2).max(0.0);
        let through = 0.35 * (0.6 * x - 0.8 * y).max(0.0).powi(3);
        // brighter just below its surface
        let surface = 0.35 * (1.0 - (top - y) / 0.06).max(0.0);
        let bright = lit + through + surface;
        behind_glass(x, y, [r * bright, g * bright, b * bright])
    });
}

/// The HUD while it is put together.
struct Hud<'a> {
    painter: &'a Painter,
    textures: &'a mut Textures,
    level: &'a Level<'a>,
    shapes: Vec<Vertex>,
    pictures: Batches,
}

impl Hud<'_> {
    /// A picture from the WAD, `scale` times as large but not larger than `most`, with its middle at `at`. Nothing if the
    /// WAD lacks it.
    fn picture(&mut self, name: &str, at: Point, scale: f32, most: Point) {
        let Some(lump) = self.level.scene.wad.number_of(name) else {
            return;
        };
        let key = Key::Sprite(lump);
        let picture = self.textures.get(self.painter, self.level, key);
        let scale = scale
            .min(most[0] / picture.width)
            .min(most[1] / picture.height);
        let (w, h) = (picture.width * scale / 2.0, picture.height * scale / 2.0);
        let corner = |x: f32, y: f32, uv| vertex([at[0] + x, at[1] + y, 0.0], uv, [1.0; 4]);
        quad(
            self.pictures.entry(key).or_default(),
            [
                corner(-w, -h, [0.0, 1.0]),
                corner(w, -h, [1.0, 1.0]),
                corner(w, h, [1.0, 0.0]),
                corner(-w, h, [0.0, 0.0]),
            ],
        );
    }

    /// A number in the big red digits of the status bar, with its middle at `at`.
    fn number(&mut self, value: i32, at: Point, scale: f32) {
        let text = value.max(0).to_string();
        let step = 14.0 * scale;
        let left = at[0] - step * (text.len() as f32 - 1.0) / 2.0;
        for (i, digit) in text.chars().enumerate() {
            let at = [left + step * i as f32, at[1]];
            self.picture(&format!("STTNUM{digit}"), at, scale, [1e3, 1e3]);
        }
    }

    fn orbs(&mut self, player: &Player, width: f32) {
        let (health, armor) = ([ORB, ORB], [width - ORB, ORB]);
        let fill = player.health as f32 / 100.0;
        orb(&mut self.shapes, health, fill, [0.95, 0.05, 0.04]);
        let color = match player.armor {
            Some(Armor::Blue) => [0.12, 0.30, 1.0],
            _ => [0.14, 0.72, 0.2],
        };
        let fill = player.armor_points as f32 / 100.0;
        orb(&mut self.shapes, armor, fill, color);
        self.number(player.health, health, 3.0);
        self.number(player.armor_points, armor, 3.0);
    }

    fn weapons(&mut self, player: &Player, width: f32) {
        for (slot, (weapons, ammo)) in WEAPONS.iter().enumerate() {
            let x = slot_x(slot, width);
            let is_selected = weapons.iter().any(|w| w.0 == player.ready_weapon);
            let border = if is_selected {
                [1.0, 0.8, 0.25, 1.0]
            } else {
                [0.32, 0.27, 0.18, 1.0]
            };
            rectangle(&mut self.shapes, [x, SLOT_Y], SLOT, border);
            let inside = [SLOT[0] - 6.0, SLOT[1] - 6.0];
            let dark = [0.08, 0.07, 0.07, 0.95];
            rectangle(&mut self.shapes, [x + 3.0, SLOT_Y + 3.0], inside, dark);
            // the weapon in hand, or else the best one
            let wad = self.level.scene.wad;
            // cheats give weapons that the game does not have
            let mut owned = weapons
                .iter()
                .filter(|w| player.owned_weapons[w.0] && wad.number_of(w.1).is_some());
            let shown = owned
                .clone()
                .find(|w| w.0 == player.ready_weapon)
                .or(owned.next_back());
            let middle = x + SLOT[0] / 2.0;
            if let Some((_, picture)) = shown {
                self.picture(picture, [middle, SLOT_Y + 58.0], 2.0, [84.0, 46.0]);
                if let Some(ammo) = *ammo {
                    self.number(player.ammo[ammo], [middle, SLOT_Y + 19.0], 1.4);
                }
            }
            // the slot's key in its top left corner
            let at = [x + 12.0, SLOT_Y + SLOT[1] - 14.0];
            self.picture(&format!("STYSNUM{}", slot + 1), at, 2.0, [20.0, 20.0]);
        }
    }

    /// The cards and skulls, above the armor.
    fn keys(&mut self, player: &Player, width: f32) {
        let held = KEY_PICTURES.iter().filter(|key| player.cards[key.0]);
        for (i, (_, picture)) in held.enumerate() {
            let at = [width - 40.0 - 40.0 * i as f32, 2.0 * ORB + 20.0];
            self.picture(picture, at, 4.0, [32.0, 32.0]);
        }
    }
}

/// Draws the HUD into an area with this aspect.
pub fn draw(painter: &Painter, textures: &mut Textures, level: &Level, aspect: f32) {
    let player = level.player();
    let width = HEIGHT * aspect;
    let mut hud = Hud {
        painter,
        textures,
        level,
        shapes: Vec::new(),
        pictures: Batches::new(),
    };
    // hits turn everything red, things that are picked up a bit golden
    let (hit, bonus) = (player.damage_count as f32, player.bonus_count as f32);
    for (amount, [r, g, b]) in [
        (hit / 120.0, [0.8, 0.0, 0.0]),
        (bonus / 80.0, [0.85, 0.7, 0.2]),
    ] {
        if amount > 0.0 {
            let flash = [r, g, b, amount.min(0.6)];
            rectangle(&mut hud.shapes, [0.0, 0.0], [width, HEIGHT], flash);
        }
    }
    hud.orbs(player, width);
    hud.weapons(player, width);
    hud.keys(player, width);
    let (shapes, pictures) = (hud.shapes, hud.pictures);
    let matrix = Mat4::orthographic_rh_gl(0.0, width, 0.0, HEIGHT, -1.0, 1.0);
    painter.set_style(&Style::flat(matrix.to_cols_array()));
    textures.draw(painter, &Batches::from([(Key::White, shapes)]));
    textures.draw(painter, &pictures);
}
