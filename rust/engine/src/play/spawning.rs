//! Putting things into the level and taking them out again (C: p_mobj.c).
use crate::error::DoomError;
use crate::game::GameState;
use crate::game::random::{play_random, random_difference};
use crate::play::level::MapThing;
use crate::play::mobj::{Mobj, MobjFlags, TRANSLATION_SHIFT, set_mobj_state};
use crate::play::monsters::Heading;
use crate::play::player::VIEW_HEIGHT;
use crate::play::rules::GameRules;
use crate::play::sim::{AsSim, Sim};
use crate::play::weapons::set_up_weapon_sprites;
use crate::prelude::*;
use crate::sound::channels::{SoundOrigin, start_sound};
use crate::ui;

/// Vanilla has room for no more.
const MAX_DEATHMATCH_STARTS: usize = 10;

/// Options of a thing in a map.
pub const MTF_AMBUSH: i32 = 8;

const MTF_MULTIPLAYER: i32 = 16;

impl MapThing {
    pub fn position(&self) -> (Fixed, Fixed) {
        (Fixed::from_map(self.x), Fixed::from_map(self.y))
    }
    /// The same start, but for this player.
    pub fn of_player(self, player: usize) -> Self {
        Self {
            kind: player as i32 + 1,
            ..self
        }
    }
    /// The direction it looks in, one of eight.
    pub fn facing(&self) -> Angle {
        ANG45 * ((self.angle / 45) as u32)
    }
}

/// The height at which a thing appears.
#[derive(Copy, Clone)]
pub enum SpawnHeight {
    At(Fixed),
    OnFloor,
    OnCeiling,
}

impl SpawnHeight {
    /// Where things of this kind belong.
    pub fn of(kind: MobjKind) -> Self {
        if kind.info().flags.intersects(MobjFlags::SPAWN_CEILING) {
            Self::OnCeiling
        } else {
            Self::OnFloor
        }
    }
}

/// Adds a thing to the level at height `z`.
pub fn spawn_mobj(g: &mut Sim, x: Fixed, y: Fixed, z: Fixed, kind: MobjKind) -> MobjRef {
    spawn_at(g, x, y, SpawnHeight::At(z), kind)
}

pub fn spawn_on_floor(g: &mut Sim, x: Fixed, y: Fixed, kind: MobjKind) -> MobjRef {
    spawn_at(g, x, y, SpawnHeight::OnFloor, kind)
}

pub fn spawn_at(g: &mut Sim, x: Fixed, y: Fixed, height: SpawnHeight, kind: MobjKind) -> MobjRef {
    let info = kind.info();
    let state = info.spawn_state;
    let mo = g.world.thinkers.add_mobj(Mobj {
        kind,
        x,
        y,
        radius: info.radius,
        height: info.height,
        flags: info.flags,
        health: info.spawn_health,
        reaction_time: if g.rules.skill == Skill::Nightmare {
            0
        } else {
            info.reaction_time
        },
        last_look: g.random.play_random() as usize % MAX_PLAYERS,
        move_dir: Some(Heading::East),
        state,
        tics: state.map_or(-1, |state| state.tics(g.rules.fast_monsters)),
        sprite: state.map_or(SpriteNum::default(), |state| state.info().sprite),
        frame: state.map_or(0, |state| state.info().frame),
        ..Mobj::default()
    });
    g.world.link_mobj(mo);
    let sector = g.world.level.sector_at(g.world[mo].subsector);
    let (floor_z, ceiling_z) = (sector.floor_height, sector.ceiling_height);
    let thing = &mut g.world[mo];
    thing.floor_z = floor_z;
    thing.ceiling_z = ceiling_z;
    thing.z = match height {
        SpawnHeight::At(z) => z,
        SpawnHeight::OnFloor => floor_z,
        SpawnHeight::OnCeiling => ceiling_z - info.height,
    };
    mo
}

/// Takes a thing out of the level. It stays readable until the level ends.
pub fn remove_mobj(g: &mut Sim, mo: MobjRef) {
    let thing = &g.world[mo];
    if thing.has(MobjFlags::SPECIAL)
        && !thing.has(MobjFlags::DROPPED)
        && !matches!(thing.kind, MobjKind::Inv | MobjKind::Ins)
    {
        let item = RemovedItem {
            thing: thing.spawn_point,
            time: g.world.thinkers.level_time,
        };
        g.world.respawn.add(item);
    }
    g.world.unlink_mobj(mo);
    g.cues.stop(SoundOrigin::Mobj(mo));
    g.world[mo].removed = true;
}

/// Brings back the item that has been gone the longest, after 30 seconds ("altdeath" only).
pub fn respawn_specials(g: &mut Sim) {
    if g.rules.deathmatch != 2 {
        return;
    }
    let level_time = g.world.thinkers.level_time;
    let Some(item) = g.world.respawn.take_after(30 * TICRATE, level_time) else {
        return;
    };
    let (x, y) = item.position();
    let fog = spawn_on_floor(g, x, y, MobjKind::Ifog);
    start_sound(g, SoundOrigin::Mobj(fog), Sfx::Itmbk);
    let kind = MobjKind::from_doomednum(item.kind).expect("the item was in the level before");
    let mo = spawn_at(g, x, y, SpawnHeight::of(kind), kind);
    let thing = &mut g.world[mo];
    thing.spawn_point = item;
    thing.angle = item.facing();
}

/// Puts the player that `start` belongs to into the level.
pub fn spawn_player(g: &mut GameState, start: MapThing) {
    if start.kind == 0 {
        return;
    }
    let number = start.kind as usize - 1;
    if !g.world.roster.in_game[number] {
        return;
    }
    let p = PlayerRef(number);
    if g.world[p].player_state == PlayerState::Reborn {
        g.world[p].start_new_life();
    }
    let (x, y) = start.position();
    let mo = spawn_on_floor(&mut g.sim(), x, y, MobjKind::Player);
    let health = g.world[p].health;
    let body = &mut g.world[mo];
    // the color of the suit
    body.flags |= MobjFlags::from_bits_retain((number as i32) << TRANSLATION_SHIFT);
    body.angle = start.facing();
    body.player = Some(p);
    body.health = health;

    let player = &mut g.world[p];
    player.mo = Some(mo);
    player.player_state = PlayerState::Live;
    player.refire = 0;
    player.message = None;
    player.damage_count = 0;
    player.bonus_count = 0;
    player.extra_light = 0;
    player.fixed_light = None;
    player.view_height = VIEW_HEIGHT;
    set_up_weapon_sprites(&mut g.sim(), p);
    if g.rules.deathmatch != 0 {
        g.world[p].cards.fill(true);
    }
    if number == g.rules.console_player {
        ui::start_level(g);
    }
}

/// Whether a thing with these options of the map is there at this skill and number of players.
fn has_options_for(rules: &GameRules, options: i32) -> bool {
    let skill_option = match rules.skill {
        Skill::Baby => 1,
        Skill::Nightmare => 4,
        skill => 1 << (skill as i32 - 1),
    };
    options & skill_option != 0 && (rules.netgame || options & MTF_MULTIPLAYER == 0)
}

/// Whether the kind of game has things of this kind.
fn is_kind_wanted(rules: &GameRules, kind: MobjKind) -> bool {
    let flags = kind.info().flags;
    let is_monster = kind == MobjKind::Skull || flags.intersects(MobjFlags::COUNT_KILL);
    !(rules.deathmatch != 0 && flags.intersects(MobjFlags::NOT_DEATHMATCH)
        || rules.no_monsters && is_monster)
}

/// Adds a thing of the map to the level, if it belongs into this kind of game.
pub fn spawn_map_thing(g: &mut GameState, start: MapThing) -> Result<(), DoomError> {
    let level = &mut g.world.level;
    match start.kind {
        ..=0 => return Ok(()),
        1..=4 => {
            level.player_starts[start.kind as usize - 1] = start;
            if g.rules.deathmatch == 0 {
                spawn_player(g, start);
            }
            return Ok(());
        }
        11 => {
            if level.deathmatch_starts.len() < MAX_DEATHMATCH_STARTS {
                level.deathmatch_starts.push(start);
            }
            return Ok(());
        }
        _ => {}
    }
    if !has_options_for(&g.rules, start.options) {
        return Ok(());
    }
    let kind = MobjKind::from_doomednum(start.kind).ok_or(DoomError::UnknownThing {
        number: start.kind,
        x: start.x,
        y: start.y,
    })?;
    if !is_kind_wanted(&g.rules, kind) {
        return Ok(());
    }

    let g = &mut g.sim();
    let (x, y) = start.position();
    let mo = spawn_at(g, x, y, SpawnHeight::of(kind), kind);
    let tics = g.world[mo].tics;
    if tics > 0 {
        // things of a kind do not move in step
        g.world[mo].tics = 1 + play_random(g) % tics;
    }
    let thing = &mut g.world[mo];
    thing.spawn_point = start;
    thing.angle = start.facing();
    if start.options & MTF_AMBUSH != 0 {
        thing.flags |= MobjFlags::AMBUSH;
    }
    let flags = kind.info().flags;
    let roster = &mut g.world.roster;
    if flags.intersects(MobjFlags::COUNT_KILL) {
        roster.total_kills += 1;
    }
    if flags.intersects(MobjFlags::COUNT_ITEM) {
        roster.total_items += 1;
    }
    Ok(())
}

/// Something that rises from the place of a hit, at about the height `z`.
fn spawn_hit(g: &mut Sim, x: Fixed, y: Fixed, z: Fixed, kind: MobjKind, rise: Fixed) -> MobjRef {
    let z = z + Fixed(random_difference(g) << 10);
    let mo = spawn_mobj(g, x, y, z, kind);
    let tics = play_random(g) & 3;
    let thing = &mut g.world[mo];
    thing.mom_z = rise;
    thing.shorten_state(tics);
    mo
}

/// The smoke of a bullet that hit a wall.
#[allow(deprecated)]
pub fn spawn_puff(g: &mut Sim, x: Fixed, y: Fixed, z: Fixed) {
    let mo = spawn_hit(g, x, y, z, MobjKind::Puff, FRACUNIT);
    if g.world.movement.attack_range == MELEE_RANGE {
        // a punch makes no sparks
        set_mobj_state(g, mo, Some(StateId::Puff3));
    }
}

pub fn spawn_blood(g: &mut Sim, x: Fixed, y: Fixed, z: Fixed, damage: i32) {
    let mo = spawn_hit(g, x, y, z, MobjKind::Blood, FRACUNIT * 2);
    match damage {
        ..9 => set_mobj_state(g, mo, Some(StateId::Blood3)),
        9..=12 => set_mobj_state(g, mo, Some(StateId::Blood2)),
        _ => true,
    };
}

/// The items that players took, oldest first; "altdeath" brings them back.
pub struct Respawn {
    items: VecDeque<RemovedItem>,
}

struct RemovedItem {
    thing: MapThing,
    /// The time in the level at which it was taken.
    time: i32,
}

impl Respawn {
    const MAX_ITEMS: usize = 127;

    pub const fn new() -> Self {
        Self {
            items: VecDeque::new(),
        }
    }
    pub fn clear(&mut self) {
        self.items.clear();
    }
    fn add(&mut self, item: RemovedItem) {
        self.items.push_back(item);
        if self.items.len() > Self::MAX_ITEMS {
            self.items.pop_front();
        }
    }
    /// Takes the oldest item if it has been gone for this long.
    fn take_after(&mut self, tics: i32, now: i32) -> Option<MapThing> {
        self.items
            .pop_front_if(|item| now - item.time >= tics)
            .map(|item| item.thing)
    }
}
