//! Status bar: numbers, icons, the face and the palette (C: st_stuff.c).
use crate::game::GameState;
use crate::game::edition::Edition;
use crate::play::player::WEAPON_COUNT;
use crate::play::rules::GameRules;
use crate::play::world::World;
use crate::prelude::*;
use crate::render::view::point_to_angle2;
use crate::ui::canvas::Canvas;
use crate::ui::status_parts::{Background, Digits, Icon};
use crate::ui::video::VideoState;
use crate::wad::{Patch, Wad};

pub const ST_HEIGHT: i32 = 32;
pub const ST_Y: i32 = SCREENHEIGHT - ST_HEIGHT;

/// Where the parts of the status bar are. The numbers end there.
const AMMO_AT: (i32, i32) = (44, 171);
const HEALTH_AT: (i32, i32) = (90, 171);
const FRAGS_AT: (i32, i32) = (138, 171);
const ARMOR_AT: (i32, i32) = (221, 171);
const FACE_AT: (i32, i32) = (143, 168);
const KEYS_AT: [(i32, i32); 3] = [(239, 171), (239, 181), (239, 191)];
const ARMS_BACKGROUND_AT: (i32, i32) = (104, 168);
const ARMS_AT: [(i32, i32); 6] = [
    (111, 172),
    (123, 172),
    (135, 172),
    (111, 182),
    (123, 182),
    (135, 182),
];
/// The rows of the table with the ammo of all kinds.
const AMMO_TABLE_Y: [i32; 4] = [173, 179, 191, 185];
const AMMO_TABLE_X: i32 = 288;
const MAX_AMMO_X: i32 = 314;

struct Pictures {
    background: Patch,
    /// Behind the face in net games, in the color of the player.
    face_background: Patch,
    arms_background: Patch,
    large_digits: Digits,
    small_digits: Digits,
    percent: Patch,
    keys: [Patch; 6],
    /// The numbers of the weapons 2 to 7: gray, and yellow for the ones the player has.
    arms: [[Patch; 2]; 6],
    /// See [`Expression`].
    faces: Vec<Patch>,
}
impl Pictures {
    fn load(wad: &Wad, player: usize) -> Self {
        let numbered = |name: &str, n: usize| wad.patch(&format!("{name}{n}"));
        let minus = wad.patch("STTMINUS");
        let small_digits = core::array::from_fn(|i| numbered("STYSNUM", i));
        let mut faces = Vec::new();
        for pain in 0..PAIN_LEVELS {
            faces.extend((0..3).map(|look| wad.patch(&format!("STFST{pain}{look}"))));
            faces.push(wad.patch(&format!("STFTR{pain}0")));
            faces.push(wad.patch(&format!("STFTL{pain}0")));
            faces.extend(["STFOUCH", "STFEVL", "STFKILL"].map(|name| numbered(name, pain)));
        }
        faces.extend(["STFGOD0", "STFDEAD0"].map(|name| wad.patch(name)));
        Self {
            background: wad.patch("STBAR"),
            face_background: numbered("STFB", player),
            arms_background: wad.patch("STARMS"),
            large_digits: Digits {
                digits: core::array::from_fn(|i| numbered("STTNUM", i)),
                minus,
            },
            percent: wad.patch("STTPRCNT"),
            keys: core::array::from_fn(|i| numbered("STKEYS", i)),
            arms: core::array::from_fn(|i| [numbered("STGNUM", i + 2), small_digits[i + 2]]),
            small_digits: Digits {
                digits: small_digits,
                minus,
            },
            faces,
        }
    }
}

const PAIN_LEVELS: usize = 5;
/// The first eight have one face for each level of pain.
#[derive(Copy, Clone)]
enum Expression {
    /// Three looks that change at random.
    Calm(usize),
    TurnedRight,
    TurnedLeft,
    Ouch,
    EvilGrin,
    Rampage,
    God,
    Dead,
}
impl Expression {
    const PER_PAIN_LEVEL: usize = 8;

    /// Index of the face in [`Pictures::faces`].
    fn face(self, health: i32) -> usize {
        let pain = (100 - health.min(100)) as usize * PAIN_LEVELS / 101;
        let with_pain = |expression: usize| pain * Self::PER_PAIN_LEVEL + expression;
        match self {
            Expression::Calm(look) => with_pain(look),
            Expression::TurnedRight => with_pain(3),
            Expression::TurnedLeft => with_pain(4),
            Expression::Ouch => with_pain(5),
            Expression::EvilGrin => with_pain(6),
            Expression::Rampage => with_pain(7),
            Expression::God => PAIN_LEVELS * Self::PER_PAIN_LEVEL,
            Expression::Dead => PAIN_LEVELS * Self::PER_PAIN_LEVEL + 1,
        }
    }
}

/// What the face shows, and why.
struct Face {
    /// Index of the picture.
    face: usize,
    /// How long it stays, unless something more important happens.
    tics: i32,
    priority: i32,
    /// Tics until holding the trigger makes the face angry.
    rampage_tics: Option<i32>,
    old_health: i32,
    old_weapons: [bool; WEAPON_COUNT],
}
impl Face {
    const CALM_TICS: i32 = TICRATE / 2;
    const TURN_TICS: i32 = TICRATE;
    const GRIN_TICS: i32 = 2 * TICRATE;
    const RAMPAGE_DELAY: i32 = 2 * TICRATE;
    const MUCH_PAIN: i32 = 20;

    const fn new() -> Self {
        Self {
            face: 0,
            tics: 0,
            priority: 0,
            rampage_tics: None,
            old_health: -1,
            old_weapons: [false; WEAPON_COUNT],
        }
    }

    /// A new level, or a new life. The priority and the tics go on.
    fn restart(&mut self, player: &Player) {
        self.face = 0;
        self.old_health = -1;
        self.old_weapons = player.owned_weapons;
    }

    fn show(&mut self, expression: Expression, health: i32, tics: i32, priority: i32) {
        self.face = expression.face(health);
        self.tics = tics;
        self.priority = priority;
    }

    /// Decides what to show; `random` picks one of the calm faces.
    fn tick(&mut self, world: &World, player: &Player, random: i32) {
        let health = player.health;
        // Vanilla has it the wrong way round: the face says "ouch" when the health goes up.
        let much_pain = health - self.old_health > Self::MUCH_PAIN;
        if self.priority < 10 && health == 0 {
            self.show(Expression::Dead, health, 1, 9);
        }
        if self.priority < 9 && player.bonus_count != 0 && self.old_weapons != player.owned_weapons
        {
            self.old_weapons = player.owned_weapons;
            self.show(Expression::EvilGrin, health, Self::GRIN_TICS, 8);
        }
        if self.priority < 8
            && player.damage_count != 0
            && let Some(attacker) = world.thinkers.current(player.attacker)
            && Some(attacker) != player.mo
        {
            let expression = if much_pain {
                Expression::Ouch
            } else {
                look_at(&world.thinkers[player.mobj()], &world.thinkers[attacker])
            };
            self.show(expression, health, Self::TURN_TICS, 7);
        }
        if self.priority < 7 && player.damage_count != 0 {
            let (expression, priority) = if much_pain {
                (Expression::Ouch, 7)
            } else {
                (Expression::Rampage, 6)
            };
            self.show(expression, health, Self::TURN_TICS, priority);
        }
        if self.priority < 6 {
            self.rampage_tics = player.attack_down.then(|| {
                self.rampage_tics
                    .map_or(Self::RAMPAGE_DELAY, |tics| tics - 1)
            });
            if self.rampage_tics == Some(0) {
                self.show(Expression::Rampage, health, 1, 5);
                self.rampage_tics = Some(1);
            }
        }
        if self.priority < 5
            && (player.cheats.intersects(CheatFlags::GODMODE)
                || player.powers[PowerType::Invulnerability] != 0)
        {
            self.show(Expression::God, health, 1, 4);
        }
        if self.tics == 0 {
            let look = Expression::Calm((random % 3) as usize);
            self.show(look, health, Self::CALM_TICS, 0);
        }
        self.tics -= 1;
        self.old_health = health;
    }
}

/// The face for damage by `attacker`: turned towards it, or angry if it is in front.
fn look_at(body: &Mobj, attacker: &Mobj) -> Expression {
    let direction = point_to_angle2(body.x, body.y, attacker.x, attacker.y);
    let (difference, right) = if direction > body.angle {
        let difference = direction.wrapping_sub(body.angle);
        (difference, difference > ANG180)
    } else {
        let difference = body.angle.wrapping_sub(direction);
        (difference, difference <= ANG180)
    };
    if difference < ANG45 {
        Expression::Rampage
    } else if right {
        Expression::TurnedRight
    } else {
        Expression::TurnedLeft
    }
}

pub struct StatusBar {
    pictures: Option<Pictures>,
    background: Background,
    /// All of it has to be drawn in the next frame, not only what changed.
    needs_redraw: bool,
    /// Which of the palettes is set.
    palette: Option<usize>,

    face: Face,
    face_icon: Icon,
    arms_icons: [Icon; 6],
    key_icons: [Icon; 3],

    /// As of the last tic:
    /// index of the ammo of the weapon in the hands of the player, if it needs any
    ammo_kind: Option<usize>,
    /// the pictures of the keys that the player has
    keys: [Option<usize>; 3],
    /// the kills of other players less the own deaths by accident
    frags: i32,
}

impl StatusBar {
    pub const fn new() -> Self {
        let mut arms_icons = [Icon::new((0, 0)); 6];
        let mut i = 0;
        while i < 6 {
            arms_icons[i] = Icon::new(ARMS_AT[i]);
            i += 1;
        }
        Self {
            pictures: None,
            background: Background::new(),
            needs_redraw: false,
            palette: None,
            face: Face::new(),
            face_icon: Icon::new(FACE_AT),
            arms_icons,
            key_icons: [
                Icon::new(KEYS_AT[0]),
                Icon::new(KEYS_AT[1]),
                Icon::new(KEYS_AT[2]),
            ],
            ammo_kind: None,
            keys: [None; 3],
            frags: 0,
        }
    }

    /// Looks up the pictures for the player with the number `player`.
    pub fn load(&mut self, wad: &Wad, player: usize) {
        self.pictures = Some(Pictures::load(wad, player));
    }

    /// Draws all of the status bar again in the next frame, not only what changed.
    pub fn redraw(&mut self) {
        self.needs_redraw = true;
    }

    /// Starts over for a player that was just spawned.
    pub fn start(&mut self, player: &Player) {
        self.needs_redraw = true;
        self.palette = None;
        self.face.restart(player);
        self.face_icon.reset();
        self.arms_icons.iter_mut().for_each(Icon::reset);
        self.key_icons.iter_mut().for_each(Icon::reset);
        self.keys = [None; 3];
        self.ammo_kind = ammo_kind(player);
    }

    pub fn tick(&mut self, world: &World, rules: &GameRules, random: i32) {
        let player = &world.roster.players[rules.console_player];
        self.ammo_kind = ammo_kind(player);
        // A skull key hides the card of the same color.
        self.keys = core::array::from_fn(|color| {
            [color + 3, color]
                .into_iter()
                .find(|&key| player.cards[key])
        });
        self.face.tick(world, player, random);
        let frags: i32 = player.frags.iter().sum();
        self.frags = frags - 2 * player.frags[rules.console_player];
    }

    fn draw(&mut self, canvas: &mut Canvas, player: &Player, rules: &GameRules, refresh: bool) {
        let pictures = self.pictures.as_ref().expect("the status bar is loaded");
        let background = &mut self.background;
        if refresh {
            background.paint(canvas.wad, |canvas| {
                canvas.draw(0, 0, pictures.background);
                if rules.netgame {
                    canvas.draw(FACE_AT.0, 0, pictures.face_background);
                }
            });
            background.restore(canvas, (0, ST_Y), (SCREENWIDTH, ST_HEIGHT));
        }
        let background = &self.background;
        let (large, small) = (&pictures.large_digits, &pictures.small_digits);

        let ammo = self.ammo_kind.map(|kind| player.ammo[kind]);
        large.draw(canvas, background, AMMO_AT, 3, ammo);
        for (kind, y) in AMMO_TABLE_Y.into_iter().enumerate() {
            let (ammo, max) = (player.ammo[kind], player.max_ammo[kind]);
            small.draw(canvas, background, (AMMO_TABLE_X, y), 3, Some(ammo));
            small.draw(canvas, background, (MAX_AMMO_X, y), 3, Some(max));
        }
        for (at, value) in [(HEALTH_AT, player.health), (ARMOR_AT, player.armor_points)] {
            if refresh {
                canvas.draw(at.0, at.1, pictures.percent);
            }
            large.draw(canvas, background, at, 3, Some(value));
        }
        if rules.deathmatch == 0 {
            if refresh {
                let (x, y) = ARMS_BACKGROUND_AT;
                canvas.draw(x, y, pictures.arms_background);
            }
            for (i, icon) in self.arms_icons.iter_mut().enumerate() {
                let owned = player.owned_weapons[i + 1];
                let patch = pictures.arms[i][usize::from(owned)];
                icon.draw(canvas, background, Some(patch), refresh);
            }
        }
        let face = pictures.faces[self.face.face];
        self.face_icon.draw(canvas, background, Some(face), refresh);
        for (icon, key) in self.key_icons.iter_mut().zip(self.keys) {
            let patch = key.map(|key| pictures.keys[key]);
            icon.draw(canvas, background, patch, refresh);
        }
        if rules.deathmatch != 0 {
            large.draw(canvas, background, FRAGS_AT, 2, Some(self.frags));
        }
    }

    /// Sets the palette for damage, bonuses and the radiation suit.
    fn update_palette(
        &mut self,
        player: &Player,
        edition: &Edition,
        wad: &Wad,
        video: &mut VideoState,
    ) {
        let palette = palette_for(player, edition.version == GameVersion::Chex);
        if self.palette != Some(palette) {
            self.palette = Some(palette);
            let palettes = wad.data_of("PLAYPAL");
            video.set_palette(&palettes[palette * 768..][..768]);
        }
    }
}

/// Index of the ammo of the weapon in the hands of the player, if it needs any.
fn ammo_kind(player: &Player) -> Option<usize> {
    player.ready_weapon.info().ammo.map(|kind| kind as usize)
}

/// Which of the palettes in the WAD shows the state of the player: 0 is the normal one.
fn palette_for(player: &Player, chex: bool) -> usize {
    // Eight shades of red, four of yellow, and a green one.
    const RED: i32 = 1;
    const REDS: i32 = 8;
    const YELLOW: i32 = 9;
    const YELLOWS: i32 = 4;
    const GREEN: i32 = 13;

    let strength = player.powers[PowerType::Strength];
    // The red of a berserk pack fades away.
    let berserk = if strength != 0 {
        12 - (strength >> 6)
    } else {
        0
    };
    let red = player.damage_count.max(berserk);
    let suit = player.powers[PowerType::Ironfeet];
    let palette = if red != 0 {
        if chex {
            GREEN
        } else {
            RED + ((red + 7) >> 3).min(REDS - 1)
        }
    } else if player.bonus_count != 0 {
        YELLOW + ((player.bonus_count + 7) >> 3).min(YELLOWS - 1)
    } else if suit > 4 * 32 || suit & 8 != 0 {
        GREEN
    } else {
        0
    };
    palette as usize
}

/// Draws the status bar, or what changed of it. In a `fullscreen` view it is only shown with the automap.
pub fn draw_status_bar(g: &mut GameState, fullscreen: bool, refresh: bool) {
    let bar = &mut g.ui.status_bar;
    let player = &g.world.roster.players[g.rules.console_player];
    bar.update_palette(player, &g.edition, &g.wad, &mut g.video);
    let refresh = core::mem::take(&mut bar.needs_redraw) || refresh;
    if fullscreen && !g.ui.automap.is_active() {
        return;
    }
    let mut canvas = Canvas {
        pixels: &mut g.video.pixels,
        wad: &g.wad,
    };
    bar.draw(&mut canvas, player, &g.rules, refresh);
}
