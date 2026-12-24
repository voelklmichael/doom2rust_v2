//! Things in the level: what they are, their states and how they fly and fall (C: p_mobj.c).
use crate::game::random::play_random;
use crate::play::blockmap::approximate_distance;
use crate::play::info::MobjInfo;
use crate::play::level::MapThing;
use crate::play::monsters::Heading;
use crate::play::movement::{check_position, slide_move, try_move};
use crate::play::player::VIEW_HEIGHT;
use crate::play::sim::Sim;
use crate::play::spawning::{
    MTF_AMBUSH, SpawnHeight, remove_mobj, spawn_at, spawn_mobj, spawn_on_floor,
};
use crate::prelude::*;
use crate::sound::channels::{SoundOrigin, start_sound};
use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct Mobj {
    /// Set by `remove_mobj`; `run_thinkers` takes it out of the thinker list.
    #[serde(skip)]
    pub removed: bool,
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    #[serde(skip)]
    pub sector_next: Option<MobjRef>,
    #[serde(skip)]
    pub sector_previous: Option<MobjRef>,
    pub angle: Angle,
    pub sprite: SpriteNum,
    pub frame: i32,
    #[serde(skip)]
    pub block_next: Option<MobjRef>,
    #[serde(skip)]
    pub block_previous: Option<MobjRef>,
    #[serde(skip)]
    pub subsector: SubsectorRef,
    pub floor_z: Fixed,
    pub ceiling_z: Fixed,
    pub radius: Fixed,
    pub height: Fixed,
    pub mom_x: Fixed,
    pub mom_y: Fixed,
    pub mom_z: Fixed,
    pub kind: MobjKind,
    pub tics: i32,
    /// None once the mobj is removed.
    pub state: Option<StateId>,
    pub flags: MobjFlags,
    pub health: i32,
    /// Where a monster walks, if it does.
    pub move_dir: Option<Heading>,
    pub move_count: i32,
    #[serde(skip)]
    pub target: Option<MobjRef>,
    pub reaction_time: i32,
    pub threshold: i32,
    /// Whose body this is.
    pub player: Option<PlayerRef>,
    pub last_look: usize,
    pub spawn_point: MapThing,
    #[serde(skip)]
    pub tracer: Option<MobjRef>,
}

bitflags::bitflags! {
    /// What a thing is and does.
    #[derive(Copy, Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
    pub struct MobjFlags: i32 {
        const SPECIAL = 1;
        const SOLID = 2;
        const SHOOTABLE = 4;
        const NO_SECTOR = 8;
        const NO_BLOCKMAP = 16;
        const AMBUSH = 32;
        const JUST_HIT = 64;
        const JUST_ATTACKED = 128;
        const SPAWN_CEILING = 256;
        const NO_GRAVITY = 512;
        const DROP_OFF = 1024;
        const PICKUP = 2048;
        const NO_CLIP = 4096;
        const FLOAT = 16384;
        const TELEPORT = 32768;
        const MISSILE = 65536;
        const DROPPED = 131072;
        const SHADOW = 262144;
        const NO_BLOOD = 524288;
        const CORPSE = 1048576;
        const IN_FLOAT = 2097152;
        const COUNT_KILL = 4194304;
        const COUNT_ITEM = 8388608;
        const SKULL_FLY = 16777216;
        const NOT_DEATHMATCH = 33554432;
        const TRANSLATION = 201326592;
    }
}

pub const TRANSLATION_SHIFT: i32 = 26;
const GRAVITY: Fixed = FRACUNIT;

/// The fastest that something moves in one tic, on either axis.
const MAX_MOVE: Fixed = Fixed::from_int(30);

/// Slower things stop.
const STOP_SPEED: Fixed = Fixed(0x1000);

/// What is left of the speed after a tic on the ground.
const FRICTION: Fixed = Fixed(0xe800);

pub const FLOAT_SPEED: Fixed = Fixed::from_int(4);

impl Mobj {
    pub fn info(&self) -> &'static MobjInfo {
        self.kind.info()
    }
    /// Whether it has any of these flags.
    pub fn has(&self, flags: MobjFlags) -> bool {
        self.flags.intersects(flags)
    }
    pub fn stop(&mut self) {
        self.mom_x = Fixed(0);
        self.mom_y = Fixed(0);
        self.mom_z = Fixed(0);
    }
    pub fn stop_sliding(&mut self) {
        self.mom_x = Fixed(0);
        self.mom_y = Fixed(0);
    }
    fn is_sliding(&self) -> bool {
        self.mom_x != Fixed(0) || self.mom_y != Fixed(0)
    }
    /// Whether it slides at least this fast along one of the axes.
    fn is_faster_than(&self, speed: Fixed) -> bool {
        self.mom_x > speed || self.mom_x < -speed || self.mom_y > speed || self.mom_y < -speed
    }
    fn is_slower_than(&self, speed: Fixed) -> bool {
        let range = Fixed(-speed.0 + 1)..speed;
        range.contains(&self.mom_x) && range.contains(&self.mom_y)
    }
    /// Sets off at `angle`, without a change of height.
    pub fn thrust_to(&mut self, angle: Angle, speed: Fixed) {
        self.mom_x = speed * angle.cos();
        self.mom_y = speed * angle.sin();
    }
    /// Adds to its momentum.
    pub fn push(&mut self, angle: Angle, thrust: Fixed) {
        self.mom_x += thrust * angle.cos();
        self.mom_y += thrust * angle.sin();
    }
    /// Shortens the current state, so that things started together do not stay in step.
    pub fn shorten_state(&mut self, tics: i32) {
        self.tics = (self.tics - tics).max(1);
    }
    fn bounce(&mut self) {
        self.mom_z = -self.mom_z;
    }
    /// A missile that flies into a floor or ceiling explodes.
    fn explodes_on_contact(&self) -> bool {
        self.has(MobjFlags::MISSILE) && !self.has(MobjFlags::NO_CLIP)
    }
}

/// Puts a thing into a state and runs its action, and goes on at once from states without a duration.
/// Without a next state the thing is removed; returns whether it is still there.
pub fn set_mobj_state(g: &mut Sim, mo: MobjRef, mut state: Option<StateId>) -> bool {
    while let Some(id) = state {
        let info = id.info();
        let thing = &mut g.world[mo];
        thing.state = state;
        thing.tics = id.tics(g.rules.fast_monsters);
        thing.sprite = info.sprite;
        thing.frame = info.frame;
        info.action.call_mobj(g, mo);
        if g.world[mo].tics != 0 {
            return true;
        }
        state = info.next;
    }
    g.world[mo].state = None;
    remove_mobj(g, mo);
    false
}

pub fn explode_missile(g: &mut Sim, mo: MobjRef) {
    let thing = &mut g.world[mo];
    thing.stop();
    let info = thing.info();
    set_mobj_state(g, mo, info.death_state);
    let tics = play_random(g) & 3;
    let thing = &mut g.world[mo];
    thing.shorten_state(tics);
    thing.flags.remove(MobjFlags::MISSILE);
    if let Some(sound) = info.death_sound {
        start_sound(g, SoundOrigin::Mobj(mo), sound);
    }
}

/// Slides a thing over the ground by its momentum.
fn xy_movement(g: &mut Sim, mo: MobjRef) {
    let thing = &mut g.world[mo];
    if !thing.is_sliding() {
        if thing.has(MobjFlags::SKULL_FLY) {
            // the skull slammed into something
            thing.flags.remove(MobjFlags::SKULL_FLY);
            thing.stop();
            let state = thing.info().spawn_state;
            set_mobj_state(g, mo, state);
        }
        return;
    }
    let player = thing.player;
    if !move_by_momentum(g, mo) {
        return;
    }
    if player.is_some_and(|p| g.world[p].cheats.intersects(CheatFlags::NO_MOMENTUM)) {
        g.world[mo].stop_sliding();
        return;
    }
    let thing = &g.world[mo];
    if thing.has(MobjFlags::MISSILE | MobjFlags::SKULL_FLY) || thing.z > thing.floor_z {
        // no friction in the air
        return;
    }
    let floor = g.world.level.sector_at(thing.subsector).floor_height;
    if thing.has(MobjFlags::CORPSE) && thing.is_faster_than(FRACUNIT / 4) && thing.floor_z != floor
    {
        // a corpse halfway off a step slides on
        return;
    }
    slow_down(g, mo);
}

/// Moves a thing as far as its momentum takes it in a tic; false if it disappears into the sky.
fn move_by_momentum(g: &mut Sim, mo: MobjRef) -> bool {
    let thing = &mut g.world[mo];
    thing.mom_x = thing.mom_x.clamp(-MAX_MOVE, MAX_MOVE);
    thing.mom_y = thing.mom_y.clamp(-MAX_MOVE, MAX_MOVE);
    let (mut xmove, mut ymove) = (thing.mom_x, thing.mom_y);
    while xmove != Fixed(0) || ymove != Fixed(0) {
        let thing = &g.world[mo];
        let (x, y);
        // vanilla bug, kept: fast moves to the west and south are not split
        if xmove > MAX_MOVE / 2 || ymove > MAX_MOVE / 2 {
            x = thing.x + xmove / 2;
            y = thing.y + ymove / 2;
            xmove >>= 1;
            ymove >>= 1;
        } else {
            x = thing.x + xmove;
            y = thing.y + ymove;
            xmove = Fixed(0);
            ymove = Fixed(0);
        }
        let attempt = try_move(g, mo, x, y);
        if !attempt.moved && !hit_wall(g, mo, attempt.clip.ceiling_line) {
            return false;
        }
    }
    true
}

/// Lets the ground slow a thing down, or stop it if it is slow already and nobody makes it walk.
fn slow_down(g: &mut Sim, mo: MobjRef) {
    let thing = &g.world[mo];
    let player = thing.player;
    let stands = player.is_none_or(|p| {
        let cmd = &g.world[p].cmd;
        cmd.forward_move == 0 && cmd.side_move == 0
    });
    if stands && thing.is_slower_than(STOP_SPEED) {
        if let Some(player) = player {
            let body = g.world[player].mobj();
            let state = g.world[body].state;
            if state.is_some_and(|state| (StateId::PlayRun1..=StateId::PlayRun4).contains(&state)) {
                set_mobj_state(g, body, Some(StateId::Play));
            }
        }
        g.world[mo].stop_sliding();
    } else {
        let thing = &mut g.world[mo];
        thing.mom_x = thing.mom_x * FRICTION;
        thing.mom_y = thing.mom_y * FRICTION;
    }
}

/// What a thing does when something is in its way; false if it disappears into the sky.
fn hit_wall(g: &mut Sim, mo: MobjRef, ceiling_line: Option<LineRef>) -> bool {
    let thing = &mut g.world[mo];
    if thing.player.is_some() {
        slide_move(g, mo);
    } else if thing.has(MobjFlags::MISSILE) {
        let level = &g.world.level;
        let behind = ceiling_line.and_then(|line| level[line].back_sector);
        if behind.is_some_and(|sector| level[sector].ceiling_flat == g.assets.sky_flat) {
            remove_mobj(g, mo);
            return false;
        }
        explode_missile(g, mo);
    } else {
        thing.stop_sliding();
    }
    true
}

/// Moves a thing up or down by its momentum, and lets it fall.
fn z_movement(g: &mut Sim, mo: MobjRef) {
    let thing = &g.world[mo];
    if let Some(player) = thing.player.filter(|_| thing.z < thing.floor_z) {
        // the view goes up a step smoothly
        let step = thing.floor_z - thing.z;
        let player = &mut g.world[player];
        player.view_height -= step;
        player.view_height_change = Fixed((VIEW_HEIGHT - player.view_height) >> 3);
    }
    let thing = &mut g.world[mo];
    thing.z += thing.mom_z;
    if thing.has(MobjFlags::FLOAT) && !thing.has(MobjFlags::SKULL_FLY | MobjFlags::IN_FLOAT) {
        float_to_target(g, mo);
    }

    let thing = &mut g.world[mo];
    if thing.z <= thing.floor_z {
        if land(g, mo) {
            return;
        }
    } else if !thing.has(MobjFlags::NO_GRAVITY) {
        thing.mom_z -= if thing.mom_z == Fixed(0) {
            GRAVITY * 2
        } else {
            GRAVITY
        };
    }

    let thing = &mut g.world[mo];
    if thing.z + thing.height > thing.ceiling_z {
        thing.mom_z = thing.mom_z.min(Fixed(0));
        thing.z = thing.ceiling_z - thing.height;
        if thing.has(MobjFlags::SKULL_FLY) {
            thing.bounce();
        }
        if thing.explodes_on_contact() {
            explode_missile(g, mo);
        }
    }
}

/// Brings a floating thing to the height of its target if that is not far.
fn float_to_target(g: &mut Sim, mo: MobjRef) {
    let thing = &g.world[mo];
    let Some(target) = g.world.thinkers.get(thing.target) else {
        return;
    };
    let distance = approximate_distance(thing.x - target.x, thing.y - target.y);
    let delta = target.z + Fixed(thing.height >> 1) - thing.z;
    if delta < Fixed(0) && distance < -(delta * 3) {
        g.world[mo].z -= FLOAT_SPEED;
    } else if delta > Fixed(0) && distance < delta * 3 {
        g.world[mo].z += FLOAT_SPEED;
    }
}

/// Stops a thing at the floor; true if it exploded there.
fn land(g: &mut Sim, mo: MobjRef) -> bool {
    let thing = &mut g.world[mo];
    // older versions turn a skull around only after the floor has stopped it
    let bounces_first = g.edition.version >= GameVersion::Ultimate;
    if bounces_first && thing.has(MobjFlags::SKULL_FLY) {
        thing.bounce();
    }
    let fall = thing.mom_z;
    if fall < Fixed(0) {
        thing.mom_z = Fixed(0);
    }
    thing.z = thing.floor_z;
    if !bounces_first && thing.has(MobjFlags::SKULL_FLY) {
        thing.bounce();
    }
    let explodes = thing.explodes_on_contact();
    if let Some(player) = thing.player.filter(|_| fall < -GRAVITY * 8) {
        // the player hits the ground hard
        g.world[player].view_height_change = Fixed(fall >> 3);
        start_sound(g, SoundOrigin::Mobj(mo), Sfx::Oof);
    }
    if explodes {
        explode_missile(g, mo);
    }
    explodes
}

/// Puts a dead monster back where it started, if there is room.
fn nightmare_respawn(g: &mut Sim, mo: MobjRef) {
    let corpse = g.world[mo];
    let start = corpse.spawn_point;
    let (x, y) = start.position();
    if !check_position(g, mo, x, y).0 {
        return;
    }
    let corpse_floor = g.world.level.sector_at(corpse.subsector).floor_height;
    let fog = spawn_mobj(g, corpse.x, corpse.y, corpse_floor, MobjKind::Tfog);
    start_sound(g, SoundOrigin::Mobj(fog), Sfx::Telept);
    let fog = spawn_on_floor(g, x, y, MobjKind::Tfog);
    start_sound(g, SoundOrigin::Mobj(fog), Sfx::Telept);

    let monster = spawn_at(g, x, y, SpawnHeight::of(corpse.kind), corpse.kind);
    let monster = &mut g.world[monster];
    monster.spawn_point = start;
    monster.angle = start.facing();
    if start.options & MTF_AMBUSH != 0 {
        monster.flags |= MobjFlags::AMBUSH;
    }
    monster.reaction_time = 18;
    remove_mobj(g, mo);
}

/// Runs a thing for one tic.
pub fn think_mobj(g: &mut Sim, mo: MobjRef) {
    let thing = &g.world[mo];
    if thing.is_sliding() || thing.has(MobjFlags::SKULL_FLY) {
        xy_movement(g, mo);
        if g.world[mo].removed {
            return;
        }
    }
    let thing = &g.world[mo];
    if thing.z != thing.floor_z || thing.mom_z != Fixed(0) {
        z_movement(g, mo);
        if g.world[mo].removed {
            return;
        }
    }
    let thing = &mut g.world[mo];
    if thing.tics != -1 {
        thing.tics -= 1;
        if thing.tics == 0 {
            let state = thing.state.expect("a mobj that thinks has a state");
            set_mobj_state(g, mo, state.info().next);
        }
        return;
    }
    // a corpse, or something that never changes
    if !thing.has(MobjFlags::COUNT_KILL) || !g.rules.respawn_monsters {
        return;
    }
    thing.move_count += 1;
    if thing.move_count >= 12 * TICRATE
        && g.world.thinkers.level_time & 31 == 0
        && play_random(g) <= 4
    {
        nightmare_respawn(g, mo);
    }
}
