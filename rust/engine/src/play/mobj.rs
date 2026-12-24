//! Things in the level: spawning, removal, state changes and movement (C: p_mobj.c).
use crate::error::DoomError;
use crate::game::GameState;
use crate::game::random::{play_random, random_difference};
use crate::play::blockmap::aprox_distance;
use crate::play::info::MobjInfo;
use crate::play::level::MapThing;
use crate::play::monsters::Heading;
use crate::play::movement::{aim_line_attack, check_position, slide_move, try_move};
use crate::play::player::VIEWHEIGHT;
use crate::play::sim::{AsSim, Sim};
use crate::play::weapons::setup_psprites;
use crate::prelude::*;
use crate::render::view::point_to_angle2;
use crate::sound::channels::{SoundOrigin, start_sound};
use crate::ui;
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
    pub snext: Option<MobjRef>,
    #[serde(skip)]
    pub sprev: Option<MobjRef>,
    pub angle: Angle,
    pub sprite: SpriteNum,
    pub frame: i32,
    #[serde(skip)]
    pub bnext: Option<MobjRef>,
    #[serde(skip)]
    pub bprev: Option<MobjRef>,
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
        const NOSECTOR = 8;
        const NOBLOCKMAP = 16;
        const AMBUSH = 32;
        const JUSTHIT = 64;
        const JUSTATTACKED = 128;
        const SPAWNCEILING = 256;
        const NOGRAVITY = 512;
        const DROPOFF = 1024;
        const PICKUP = 2048;
        const NOCLIP = 4096;
        const FLOAT = 16384;
        const TELEPORT = 32768;
        const MISSILE = 65536;
        const DROPPED = 131072;
        const SHADOW = 262144;
        const NOBLOOD = 524288;
        const CORPSE = 1048576;
        const INFLOAT = 2097152;
        const COUNTKILL = 4194304;
        const COUNTITEM = 8388608;
        const SKULLFLY = 16777216;
        const NOTDMATCH = 33554432;
        const TRANSLATION = 201326592;
    }
}

pub const MF_TRANSSHIFT: i32 = 26;

const GRAVITY: Fixed = FRACUNIT;
/// The fastest that something moves in one tic, on either axis.
const MAXMOVE: Fixed = Fixed::from_int(30);
/// Slower things stop.
const STOPSPEED: Fixed = Fixed(0x1000);
/// What is left of the speed after a tic on the ground.
const FRICTION: Fixed = Fixed(0xe800);
pub const FLOATSPEED: Fixed = Fixed::from_int(4);
/// How far a player's missile looks for a target.
pub const AIM_RANGE: Fixed = Fixed::from_int(16 * 64);
/// How far to the side it looks if there is none straight ahead.
const AIM_SIDE: Angle = Angle(1 << 26);

/// Vanilla has room for no more.
const MAX_DEATHMATCH_STARTS: usize = 10;

/// Options of a thing in a map.
const MTF_AMBUSH: i32 = 8;
const MTF_MULTIPLAYER: i32 = 16;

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
        self.has(MobjFlags::MISSILE) && !self.has(MobjFlags::NOCLIP)
    }
}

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
        if thing.has(MobjFlags::SKULLFLY) {
            // the skull slammed into something
            thing.flags.remove(MobjFlags::SKULLFLY);
            thing.stop();
            let state = thing.info().spawn_state;
            set_mobj_state(g, mo, state);
        }
        return;
    }
    thing.mom_x = thing.mom_x.clamp(-MAXMOVE, MAXMOVE);
    thing.mom_y = thing.mom_y.clamp(-MAXMOVE, MAXMOVE);
    let player = thing.player;
    let (mut xmove, mut ymove) = (thing.mom_x, thing.mom_y);
    while xmove != Fixed(0) || ymove != Fixed(0) {
        let thing = &g.world[mo];
        let (x, y);
        // vanilla bug, kept: fast moves to the west and south are not split
        if xmove > MAXMOVE / 2 || ymove > MAXMOVE / 2 {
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
            return;
        }
    }
    if player.is_some_and(|p| g.world[p].cheats.intersects(CheatFlags::NOMOMENTUM)) {
        g.world[mo].stop_sliding();
        return;
    }
    let thing = &g.world[mo];
    if thing.has(MobjFlags::MISSILE | MobjFlags::SKULLFLY) || thing.z > thing.floor_z {
        // no friction in the air
        return;
    }
    let floor = g.world.level.sector_at(thing.subsector).floor_height;
    if thing.has(MobjFlags::CORPSE) && thing.is_faster_than(FRACUNIT / 4) && thing.floor_z != floor
    {
        // a corpse halfway off a step slides on
        return;
    }
    let stands = player.is_none_or(|p| {
        let cmd = &g.world[p].cmd;
        cmd.forward_move == 0 && cmd.side_move == 0
    });
    if stands && thing.is_slower_than(STOPSPEED) {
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
        player.view_height_change = Fixed((VIEWHEIGHT - player.view_height) >> 3);
    }
    let thing = &mut g.world[mo];
    thing.z += thing.mom_z;
    let (target, thing) = (thing.target, *thing);
    if thing.has(MobjFlags::FLOAT)
        && !thing.has(MobjFlags::SKULLFLY | MobjFlags::INFLOAT)
        && let Some(target) = g.world.thinkers.get(target)
    {
        // floats to the height of its target if that is not far
        let distance = aprox_distance(thing.x - target.x, thing.y - target.y);
        let delta = target.z + Fixed(thing.height >> 1) - thing.z;
        if delta < Fixed(0) && distance < -(delta * 3) {
            g.world[mo].z -= FLOATSPEED;
        } else if delta > Fixed(0) && distance < delta * 3 {
            g.world[mo].z += FLOATSPEED;
        }
    }

    let thing = &mut g.world[mo];
    if thing.z <= thing.floor_z {
        // older versions turn a skull around only after the floor has stopped it
        let bounces_first = g.edition.version >= GameVersion::Ultimate;
        if bounces_first && thing.has(MobjFlags::SKULLFLY) {
            thing.bounce();
        }
        let fall = thing.mom_z;
        if fall < Fixed(0) {
            thing.mom_z = Fixed(0);
        }
        thing.z = thing.floor_z;
        if !bounces_first && thing.has(MobjFlags::SKULLFLY) {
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
            return;
        }
    } else if !thing.has(MobjFlags::NOGRAVITY) {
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
        if thing.has(MobjFlags::SKULLFLY) {
            thing.bounce();
        }
        if thing.explodes_on_contact() {
            explode_missile(g, mo);
        }
    }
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
pub fn mobj_thinker(g: &mut Sim, mo: MobjRef) {
    let thing = &g.world[mo];
    if thing.is_sliding() || thing.has(MobjFlags::SKULLFLY) {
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
    if !thing.has(MobjFlags::COUNTKILL) || !g.rules.respawn_monsters {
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

/// The height at which a thing appears.
#[derive(Copy, Clone)]
pub enum SpawnHeight {
    At(Fixed),
    OnFloor,
    OnCeiling,
}
impl SpawnHeight {
    /// Where things of this kind belong.
    fn of(kind: MobjKind) -> Self {
        if kind.info().flags.intersects(MobjFlags::SPAWNCEILING) {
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
fn spawn_at(g: &mut Sim, x: Fixed, y: Fixed, height: SpawnHeight, kind: MobjKind) -> MobjRef {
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
        last_look: g.random.play_random() as usize % MAXPLAYERS,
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
    body.flags |= MobjFlags::from_bits_retain((number as i32) << MF_TRANSSHIFT);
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
    player.view_height = VIEWHEIGHT;
    setup_psprites(&mut g.sim(), p);
    if g.rules.deathmatch != 0 {
        g.world[p].cards.fill(true);
    }
    if number == g.rules.console_player {
        ui::start_level(g);
    }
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
    let skill_option = match g.rules.skill {
        Skill::Baby => 1,
        Skill::Nightmare => 4,
        skill => 1 << (skill as i32 - 1),
    };
    if start.options & skill_option == 0 || !g.rules.netgame && start.options & MTF_MULTIPLAYER != 0
    {
        return Ok(());
    }
    let kind = MobjKind::from_doomednum(start.kind).ok_or(DoomError::UnknownThing {
        number: start.kind,
        x: start.x,
        y: start.y,
    })?;
    let flags = kind.info().flags;
    if g.rules.deathmatch != 0 && flags.intersects(MobjFlags::NOTDMATCH) {
        return Ok(());
    }
    if g.rules.no_monsters && (kind == MobjKind::Skull || flags.intersects(MobjFlags::COUNTKILL)) {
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
    let roster = &mut g.world.roster;
    if flags.intersects(MobjFlags::COUNTKILL) {
        roster.total_kills += 1;
    }
    if flags.intersects(MobjFlags::COUNTITEM) {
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
    if g.world.movement.attack_range == MELEERANGE {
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

/// Moves a new missile a bit forward, so that it explodes if it starts in something.
pub fn check_missile_spawn(g: &mut Sim, mo: MobjRef) {
    let tics = play_random(g) & 3;
    let missile = &mut g.world[mo];
    missile.shorten_state(tics);
    missile.x += missile.mom_x.sar(1);
    missile.y += missile.mom_y.sar(1);
    missile.z += missile.mom_z.sar(1);
    let (x, y) = (missile.x, missile.y);
    if !try_move(g, mo, x, y).moved {
        explode_missile(g, mo);
    }
}

/// A mobj to stand in for a missing target (position 0/0/0, no flags), like vanilla's static `dummy_mobj`.
#[allow(deprecated)]
pub fn subst_null_mobj(g: &mut Sim, mo: Option<MobjRef>) -> MobjRef {
    if let Some(mo) = g.world.thinkers.current(mo) {
        return mo;
    }
    let dummy = g.world.thinkers.current(g.world.thinkers.dummy_mobj);
    let dummy = dummy.unwrap_or_else(|| g.world.thinkers.store_mobj(Mobj::default()));
    g.world.thinkers.dummy_mobj = Some(dummy);
    let thing = &mut g.world[dummy];
    thing.x = Fixed(0);
    thing.y = Fixed(0);
    thing.z = Fixed(0);
    thing.flags = MobjFlags::empty();
    dummy
}

/// A missile that leaves `source` at the height of its hands, with its sound.
fn launch(g: &mut Sim, source: MobjRef, kind: MobjKind) -> MobjRef {
    let Mobj { x, y, z, .. } = g.world[source];
    let mo = spawn_mobj(g, x, y, z + 32 * FRACUNIT, kind);
    if let Some(sound) = kind.info().see_sound {
        start_sound(g, SoundOrigin::Mobj(mo), sound);
    }
    g.world[mo].target = Some(source);
    mo
}

/// A monster fires at `dest`.
pub fn spawn_missile(g: &mut Sim, source: MobjRef, dest: MobjRef, kind: MobjKind) -> MobjRef {
    let mo = launch(g, source, kind);
    let (from, to) = (g.world[source], g.world[dest]);
    let mut angle = point_to_angle2(from.x, from.y, to.x, to.y);
    if to.has(MobjFlags::SHADOW) {
        // hard to see, hard to hit
        angle = angle.wrapping_add(Angle((random_difference(g) << 20) as u32));
    }
    let speed = kind.missile_speed(g.rules.fast_monsters);
    let distance = aprox_distance(to.x - from.x, to.y - from.y);
    let tics = (distance.0 / speed.0).max(1);
    let missile = &mut g.world[mo];
    missile.angle = angle;
    missile.thrust_to(angle, speed);
    missile.mom_z = (to.z - from.z) / tics;
    check_missile_spawn(g, mo);
    mo
}

/// Where a player's shot looks for a target: ahead, and a bit to either side.
pub fn aim_angles(ahead: Angle) -> [Angle; 3] {
    [ahead, ahead + AIM_SIDE, ahead - AIM_SIDE]
}
/// A player fires ahead, or at something a bit to the side of that.
pub fn spawn_player_missile(g: &mut Sim, source: MobjRef, kind: MobjKind) {
    let ahead = g.world[source].angle;
    let mut aimed = None;
    for angle in aim_angles(ahead) {
        let aim = aim_line_attack(g, source, angle, AIM_RANGE);
        if aim.target.is_some() {
            aimed = Some((angle, aim.slope));
            break;
        }
    }
    let (angle, slope) = aimed.unwrap_or((ahead, Fixed(0)));

    let mo = launch(g, source, kind);
    let speed = Fixed(kind.info().speed);
    let missile = &mut g.world[mo];
    missile.angle = angle;
    missile.thrust_to(angle, speed);
    missile.mom_z = speed * slope;
    check_missile_spawn(g, mo);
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
