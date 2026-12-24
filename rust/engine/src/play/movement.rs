//! Movement clipping, collision, line attacks and radius damage (C: p_map.c).
use crate::game::random::{play_random, random_difference};
use crate::play::blockmap::Intercept;
use crate::play::blockmap::InterceptTarget;
use crate::play::blockmap::{
    LineOpening, PathTargets, aprox_distance, block_lines_iterator, block_things_iterator,
    path_traverse,
};
use crate::play::interaction::{damage_mobj, touch_special_thing};
use crate::play::level::Slope;
use crate::play::level::{Level, Sector};
use crate::play::mobj::{remove_mobj, set_mobj_state, spawn_blood, spawn_mobj, spawn_puff};
use crate::play::sight::check_sight;
use crate::play::sim::Sim;
use crate::play::specials::{cross_special_line, shoot_special_line};
use crate::play::switches::use_special_line;
use crate::play::world::World;
use crate::prelude::*;
use crate::render::view::point_to_angle2;
use crate::sound::channels::{SoundOrigin, start_sound};

pub const MELEERANGE: Fixed = Fixed::from_int(64);
pub const MISSILERANGE: Fixed = Fixed::from_int(32 * 64);

/// The largest radius of a thing. Things in a neighbouring block may reach this far.
pub const MAXRADIUS: Fixed = Fixed::from_int(32);
/// How far a player reaches to use something.
const USERANGE: Fixed = Fixed::from_int(64);
/// The highest step that things walk up, and that monsters walk down.
const MAX_STEP: Fixed = Fixed::from_int(24);
/// How many special lines fit into vanilla's array.
const MAXSPECIALCROSS_ORIGINAL: usize = 8;

/// A position check: the box tested, and what was found there.
pub struct Clip {
    thing: MobjRef,
    flags: MobjFlags,
    x: Fixed,
    y: Fixed,
    radius: Fixed,
    bounds: Bounds,
    /// Highest floor and lowest ceiling under the box, and the lowest floor touched.
    pub floor_z: Fixed,
    pub ceiling_z: Fixed,
    dropoff_z: Fixed,
    /// The line that lowered `ceiling_z`.
    pub ceiling_line: Option<LineRef>,
    /// Special lines touched.
    pub special_lines: Vec<LineRef>,
}
impl Clip {
    /// The box of `thing` moved to `(x, y)`, with the heights of the sector there.
    fn new(g: &mut Sim, thing: MobjRef, x: Fixed, y: Fixed) -> Clip {
        let Mobj { flags, radius, .. } = g.world[thing];
        let level = &mut g.world.level;
        level.valid_count += 1;
        let sector = level.sector_at(level.point_in_subsector(x, y));
        Clip {
            thing,
            flags,
            x,
            y,
            radius,
            bounds: Bounds::around(x, y, radius),
            floor_z: sector.floor_height,
            ceiling_z: sector.ceiling_height,
            dropoff_z: sector.floor_height,
            ceiling_line: None,
            special_lines: Vec::new(),
        }
    }
    /// Whether the boxes overlap.
    fn touches(&self, thing: &Mobj) -> bool {
        let distance = thing.radius + self.radius;
        (thing.x - self.x).wrapping_abs() < distance && (thing.y - self.y).wrapping_abs() < distance
    }
    fn touches_line(&self, level: &Level, line: LineRef) -> bool {
        self.bounds.overlaps(&level[line].bounds) && level.box_crosses_line(&self.bounds, line)
    }
}

/// The outcome of `try_move`.
pub struct Move {
    pub moved: bool,
    /// The thing would fit there at another height.
    pub can_float: bool,
    pub clip: Clip,
}

/// Kills what is in the way of something that teleports; false if it must not.
fn stomp_thing(g: &mut Sim, clip: &Clip, other: MobjRef) -> bool {
    let thing = &g.world[other];
    if !thing.has(MobjFlags::SHOOTABLE) || !clip.touches(thing) || other == clip.thing {
        return true;
    }
    // monsters do it only on the level of the last boss
    if g.world[clip.thing].player.is_none() && g.rules.map != 30 {
        return false;
    }
    damage_mobj(g, other, Some(clip.thing), Some(clip.thing), 10000);
    true
}
/// Puts `mo` at `(x, y)`, and kills what is there. False if that is not possible.
pub fn teleport_move(g: &mut Sim, mo: MobjRef, x: Fixed, y: Fixed) -> bool {
    let clip = Clip::new(g, mo, x, y);
    g.world.movement.teleports += 1;
    let (columns, rows) = g.world.level.blocks_around(&clip.bounds, MAXRADIUS);
    for column in columns {
        for row in rows.clone() {
            if !block_things_iterator(g, column, row, |g, other| stomp_thing(g, &clip, other)) {
                return false;
            }
        }
    }
    place(g.world, mo, &clip);
    true
}
/// Moves `mo` to the position that was checked.
fn place(world: &mut World, mo: MobjRef, clip: &Clip) {
    world.unlink_mobj(mo);
    let thing = &mut world[mo];
    thing.floor_z = clip.floor_z;
    thing.ceiling_z = clip.ceiling_z;
    thing.x = clip.x;
    thing.y = clip.y;
    world.link_mobj(mo);
}

/// Whether the line lets the thing through; narrows the gap it has to fit into.
fn check_line(g: &mut Sim, clip: &mut Clip, ld: LineRef) -> bool {
    if !clip.touches_line(&g.world.level, ld) {
        return true;
    }
    let line = &g.world[ld];
    if line.back_sector.is_none() {
        return false;
    }
    let thing = &g.world[clip.thing];
    if !thing.has(MobjFlags::MISSILE) {
        let mut blocking = LineFlags::BLOCKING;
        if thing.player.is_none() {
            blocking |= LineFlags::BLOCKMONSTERS;
        }
        if line.flags.intersects(blocking) {
            return false;
        }
    }
    let is_special = line.special != LineSpecial::NONE;
    let open = g.world.line_opening(ld);
    if open.top < clip.ceiling_z {
        clip.ceiling_z = open.top;
        clip.ceiling_line = Some(ld);
    }
    clip.floor_z = clip.floor_z.max(open.bottom);
    clip.dropoff_z = clip.dropoff_z.min(open.low_floor);
    if is_special {
        clip.special_lines.push(ld);
        if clip.special_lines.len() > MAXSPECIALCROSS_ORIGINAL {
            spechit_overrun(g, clip, ld);
        }
    }
    true
}

/// Monsters of the same species do not hurt each other with missiles.
fn is_same_species(a: MobjKind, b: MobjKind) -> bool {
    a == b
        || matches!(
            (a, b),
            (MobjKind::Knight, MobjKind::Bruiser) | (MobjKind::Bruiser, MobjKind::Knight)
        )
}
/// The damage of a missile or a flying skull.
fn impact_damage(g: &mut Sim, mo: MobjRef) -> i32 {
    (play_random(g) % 8 + 1) * g.world[mo].info().damage
}
/// Whether the other thing lets this one through; hits it or picks it up.
fn check_thing(g: &mut Sim, clip: &Clip, other: MobjRef) -> bool {
    let mo = clip.thing;
    let (thing, obstacle) = (&g.world[mo], &g.world[other]);
    if !obstacle.has(MobjFlags::SOLID | MobjFlags::SPECIAL | MobjFlags::SHOOTABLE)
        || !clip.touches(obstacle)
        || other == mo
    {
        return true;
    }
    let solid = obstacle.has(MobjFlags::SOLID);
    if thing.has(MobjFlags::SKULLFLY) {
        let damage = impact_damage(g, mo);
        damage_mobj(g, other, Some(mo), Some(mo), damage);
        let skull = &mut g.world[mo];
        skull.flags.remove(MobjFlags::SKULLFLY);
        skull.stop();
        let state = skull.info().spawn_state;
        set_mobj_state(g, mo, state);
        return false;
    }
    if thing.has(MobjFlags::MISSILE) {
        let is_over = thing.z > obstacle.z + obstacle.height;
        let is_under = thing.z + thing.height < obstacle.z;
        if is_over || is_under {
            return true;
        }
        if let Some(shooter) = g.world.thinkers.target_of(mo)
            && is_same_species(g.world[shooter].kind, obstacle.kind)
        {
            if other == shooter {
                return true;
            }
            if obstacle.kind != MobjKind::Player {
                // explodes, but does no damage
                return false;
            }
        }
        if !obstacle.has(MobjFlags::SHOOTABLE) {
            return !solid;
        }
        let shooter = thing.target;
        let damage = impact_damage(g, mo);
        damage_mobj(g, other, Some(mo), shooter, damage);
        return false;
    }
    if obstacle.has(MobjFlags::SPECIAL) && clip.flags.intersects(MobjFlags::PICKUP) {
        touch_special_thing(g, other, mo);
    }
    !solid
}

/// Whether `thing` fits at `(x, y)`, and what it would stand on and touch there.
pub fn check_position(g: &mut Sim, thing: MobjRef, x: Fixed, y: Fixed) -> (bool, Clip) {
    let mut clip = Clip::new(g, thing, x, y);
    if clip.flags.intersects(MobjFlags::NOCLIP) {
        return (true, clip);
    }
    let (columns, rows) = g.world.level.blocks_around(&clip.bounds, MAXRADIUS);
    for column in columns {
        for row in rows.clone() {
            if !block_things_iterator(g, column, row, |g, other| check_thing(g, &clip, other)) {
                return (false, clip);
            }
        }
    }
    let (columns, rows) = g.world.level.blocks_around(&clip.bounds, Fixed(0));
    for column in columns {
        for row in rows.clone() {
            if !block_lines_iterator(g, column, row, |g, line| check_line(g, &mut clip, line)) {
                return (false, clip);
            }
        }
    }
    (true, clip)
}
/// Moves `mo` to `(x, y)` if it can get there, crossing any special lines on the way.
pub fn try_move(g: &mut Sim, mo: MobjRef, x: Fixed, y: Fixed) -> Move {
    let (fits, clip) = check_position(g, mo, x, y);
    let mut attempt = Move {
        moved: false,
        can_float: false,
        clip,
    };
    if !fits {
        return attempt;
    }
    let clip = &mut attempt.clip;
    let thing = &g.world[mo];
    if !thing.has(MobjFlags::NOCLIP) {
        if clip.ceiling_z - clip.floor_z < thing.height {
            return attempt;
        }
        attempt.can_float = true;
        let hits_step = !thing.has(MobjFlags::TELEPORT)
            && (clip.ceiling_z - thing.z < thing.height || clip.floor_z - thing.z > MAX_STEP);
        let hangs_over = !thing.has(MobjFlags::DROPOFF | MobjFlags::FLOAT)
            && clip.floor_z - clip.dropoff_z > MAX_STEP;
        if hits_step || hangs_over {
            return attempt;
        }
    }
    let (old_x, old_y) = (thing.x, thing.y);
    place(g.world, mo, clip);
    attempt.moved = true;
    if g.world[mo].has(MobjFlags::TELEPORT | MobjFlags::NOCLIP) {
        return attempt;
    }
    let teleports = g.world.movement.teleports;
    // a teleport on the way ends the crossing
    while g.world.movement.teleports == teleports
        && let Some(line) = clip.special_lines.pop()
    {
        let Mobj { x, y, .. } = g.world[mo];
        let level = &g.world.level;
        let from_behind = level.is_behind_line(old_x, old_y, line);
        if level.is_behind_line(x, y, line) != from_behind
            && level[line].special != LineSpecial::NONE
        {
            cross_special_line(g, line, from_behind, mo);
        }
    }
    attempt
}
/// Fits a thing between floor and ceiling after one of them has moved; false if there is no room.
fn thing_height_clip(g: &mut Sim, mo: MobjRef) -> bool {
    let Mobj {
        x, y, z, floor_z, ..
    } = g.world[mo];
    let (_, clip) = check_position(g, mo, x, y);
    let thing = &mut g.world[mo];
    thing.floor_z = clip.floor_z;
    thing.ceiling_z = clip.ceiling_z;
    if z == floor_z {
        // moves with the floor
        thing.z = thing.floor_z;
    } else if thing.z + thing.height > thing.ceiling_z {
        thing.z = thing.ceiling_z - thing.height;
    }
    thing.ceiling_z - thing.floor_z >= thing.height
}

/// Finds the wall that a blocked thing slides along.
struct SlideMove {
    mo: MobjRef,
    /// The closest line that blocks the move, and the fraction of the move before it.
    wall: Option<(Fixed, LineRef)>,
}
impl SlideMove {
    /// Records the first line that blocks the move, if it is the closest so far.
    fn traverse(&mut self, g: &mut Sim, hit: Intercept) -> bool {
        let line = hit.line();
        let thing = g.world[self.mo];
        let is_open = if g.world[line].flags.intersects(LineFlags::TWOSIDED) {
            let open = g.world.line_opening(line);
            open.range >= thing.height
                && open.top - thing.z >= thing.height
                && open.bottom - thing.z <= MAX_STEP
        } else {
            // walls do not block from behind
            g.world.level.is_behind_line(thing.x, thing.y, line)
        };
        if !is_open && self.wall.is_none_or(|(frac, _)| hit.frac < frac) {
            self.wall = Some((hit.frac, line));
        }
        is_open
    }
}
/// The part of a move that goes along `line`.
fn along_wall(g: &Sim, mo: MobjRef, line: LineRef, dx: Fixed, dy: Fixed) -> (Fixed, Fixed) {
    let level = &g.world.level;
    let wall = &level[line];
    match wall.slope {
        Slope::Horizontal => return (dx, Fixed(0)),
        Slope::Vertical => return (Fixed(0), dy),
        Slope::Positive | Slope::Negative => {}
    }
    let thing = &g.world[mo];
    let mut wall_angle = point_to_angle2(Fixed(0), Fixed(0), wall.dx, wall.dy);
    if level.is_behind_line(thing.x, thing.y, line) {
        wall_angle = wall_angle.wrapping_add(ANG180);
    }
    let move_angle = point_to_angle2(Fixed(0), Fixed(0), dx, dy);
    let mut delta = move_angle.wrapping_sub(wall_angle);
    if delta > ANG180 {
        delta = delta.wrapping_add(ANG180);
    }
    let length = aprox_distance(dx, dy) * delta.cos();
    (length * wall_angle.cos(), length * wall_angle.sin())
}
/// Moves a player whose way is blocked along the wall.
pub fn slide_move(g: &mut Sim, mo: MobjRef) {
    /// How far a thing stays away from the wall, as a fraction of the move.
    const MARGIN: Fixed = Fixed(0x800);
    for _ in 0..2 {
        let thing = g.world[mo];
        let (mom_x, mom_y) = (thing.mom_x, thing.mom_y);
        // from the middle to the corner that is ahead
        let ahead = |momentum: Fixed| {
            if momentum > Fixed(0) {
                thing.radius
            } else {
                -thing.radius
            }
        };
        let (dx, dy) = (ahead(mom_x), ahead(mom_y));
        let mut slide = SlideMove { mo, wall: None };
        for (x, y) in [
            (thing.x + dx, thing.y + dy),
            (thing.x - dx, thing.y + dy),
            (thing.x + dx, thing.y - dy),
        ] {
            let to = (x + mom_x, y + mom_y);
            path_traverse(g, (x, y), to, PathTargets::Lines, |g, hit| {
                slide.traverse(g, hit)
            });
        }
        let Some((frac, wall)) = slide.wall else {
            break;
        };
        let before = frac - MARGIN;
        if before > Fixed(0) {
            let (x, y) = (thing.x + mom_x * before, thing.y + mom_y * before);
            if !try_move(g, mo, x, y).moved {
                break;
            }
        }
        let rest = (FRACUNIT - frac).min(FRACUNIT);
        if rest <= Fixed(0) {
            return;
        }
        let Mobj { mom_x, mom_y, .. } = g.world[mo];
        let (dx, dy) = along_wall(g, mo, wall, mom_x * rest, mom_y * rest);
        let thing = &mut g.world[mo];
        thing.mom_x = dx;
        thing.mom_y = dy;
        let (x, y) = (thing.x + dx, thing.y + dy);
        if try_move(g, mo, x, y).moved {
            return;
        }
    }
    // no way along the wall: tries each axis alone
    let thing = g.world[mo];
    if !try_move(g, mo, thing.x, thing.y + thing.mom_y).moved {
        let thing = g.world[mo];
        try_move(g, mo, thing.x + thing.mom_x, thing.y);
    }
}

/// What an autoaim found: the thing and the slope to it (0 if nothing is in reach).
#[derive(Copy, Clone)]
pub struct AimTarget {
    pub target: Option<MobjRef>,
    pub slope: Fixed,
}

/// The heights at which a two-sided line stops shots, where its floors or its ceilings differ.
struct Edges {
    bottom: Option<Fixed>,
    top: Option<Fixed>,
}
impl Edges {
    fn new(world: &World, line: LineRef, open: LineOpening) -> Self {
        let line = &world[line];
        let sectors = line
            .back_sector
            .map(|back| (&world[line.front_sector], &world[back]));
        let floors_differ =
            sectors.is_none_or(|(front, back)| front.floor_height != back.floor_height);
        let ceilings_differ =
            sectors.is_none_or(|(front, back)| front.ceiling_height != back.ceiling_height);
        Self {
            bottom: floors_differ.then_some(open.bottom),
            top: ceilings_differ.then_some(open.top),
        }
    }
}

/// An autoaim in progress.
struct Aim {
    shooter: MobjRef,
    /// Height the shot leaves from.
    z: Fixed,
    range: Fixed,
    /// Highest and lowest slope still open.
    top_slope: Fixed,
    bottom_slope: Fixed,
    found: AimTarget,
}
impl Aim {
    /// Narrows the slopes at each line; false stops at a wall or the first thing in them.
    fn traverse(&mut self, g: &mut Sim, hit: Intercept) -> bool {
        let distance = self.range * hit.frac;
        let mo = match hit.target {
            InterceptTarget::Thing(mo) => mo,
            InterceptTarget::Line(line) => {
                if !g.world[line].flags.intersects(LineFlags::TWOSIDED) {
                    return false;
                }
                let open = g.world.line_opening(line);
                if open.bottom >= open.top {
                    return false;
                }
                let edges = Edges::new(g.world, line, open);
                if let Some(bottom) = edges.bottom {
                    self.bottom_slope = self.bottom_slope.max((bottom - self.z) / distance);
                }
                if let Some(top) = edges.top {
                    self.top_slope = self.top_slope.min((top - self.z) / distance);
                }
                return self.top_slope > self.bottom_slope;
            }
        };
        let thing = &g.world[mo];
        if mo == self.shooter || !thing.has(MobjFlags::SHOOTABLE) {
            return true;
        }
        let top = (thing.z + thing.height - self.z) / distance;
        let bottom = (thing.z - self.z) / distance;
        if top < self.bottom_slope || bottom > self.top_slope {
            return true;
        }
        self.found = AimTarget {
            target: Some(mo),
            slope: (top.min(self.top_slope) + bottom.max(self.bottom_slope)) / 2,
        };
        false
    }
}

/// A hitscan attack in progress.
struct Shot {
    shooter: MobjRef,
    /// Height the shot leaves from.
    z: Fixed,
    range: Fixed,
    slope: Fixed,
    damage: i32,
}
impl Shot {
    /// The point on the shot's path that is `back` units before `frac` of its range.
    fn point_before(&self, g: &Sim, frac: Fixed, back: i32) -> (Fixed, Fixed, Fixed) {
        let frac = frac - Fixed::from_int(back) / self.range;
        let trace = g.world.traversal.trace;
        (
            trace.x + trace.dx * frac,
            trace.y + trace.dy * frac,
            self.z + self.slope * (frac * self.range),
        )
    }

    /// Whether the shot hits the edge of a two-sided line, `frac` along it.
    fn blocked_by(&self, g: &mut Sim, line: LineRef, frac: Fixed) -> bool {
        let open = g.world.line_opening(line);
        let distance = self.range * frac;
        let slope_to = |z: Fixed| (z - self.z) / distance;
        let edges = Edges::new(g.world, line, open);
        edges.bottom.is_some_and(|z| slope_to(z) > self.slope)
            || edges.top.is_some_and(|z| slope_to(z) < self.slope)
    }

    /// False once the shot has hit a wall or a thing.
    fn traverse(&self, g: &mut Sim, hit: Intercept) -> bool {
        match hit.target {
            InterceptTarget::Line(line) => self.passes_line(g, line, hit.frac),
            InterceptTarget::Thing(mo) => self.passes_thing(g, mo, hit.frac),
        }
    }
    fn passes_line(&self, g: &mut Sim, line: LineRef, frac: Fixed) -> bool {
        if g.world[line].special != LineSpecial::NONE {
            shoot_special_line(g, self.shooter, line);
        }
        if g.world[line].flags.intersects(LineFlags::TWOSIDED) && !self.blocked_by(g, line, frac) {
            return true;
        }
        let (x, y, z) = self.point_before(g, frac, 4);
        let line = &g.world[line];
        let front = &g.world[line.front_sector];
        let is_sky = |sector: &Sector| sector.ceiling_flat == g.assets.sky_flat;
        let hits_sky = is_sky(front)
            && (z > front.ceiling_height
                || line.back_sector.is_some_and(|back| is_sky(&g.world[back])));
        if !hits_sky {
            spawn_puff(g, x, y, z);
        }
        false
    }
    fn passes_thing(&self, g: &mut Sim, mo: MobjRef, frac: Fixed) -> bool {
        let thing = &g.world[mo];
        if mo == self.shooter || !thing.has(MobjFlags::SHOOTABLE) {
            return true;
        }
        let distance = self.range * frac;
        if (thing.z + thing.height - self.z) / distance < self.slope
            || (thing.z - self.z) / distance > self.slope
        {
            return true;
        }
        let bleeds = !thing.has(MobjFlags::NOBLOOD);
        let (x, y, z) = self.point_before(g, frac, 10);
        if bleeds {
            spawn_blood(g, x, y, z, self.damage);
        } else {
            spawn_puff(g, x, y, z);
        }
        if self.damage != 0 {
            damage_mobj(g, mo, Some(self.shooter), Some(self.shooter), self.damage);
        }
        false
    }
}

/// Follows a path from the middle of `mo` in direction `angle`.
fn traverse_ahead(
    g: &mut Sim,
    mo: MobjRef,
    angle: Angle,
    range: Fixed,
    targets: PathTargets,
    func: impl FnMut(&mut Sim, Intercept) -> bool,
) {
    let Mobj { x, y, .. } = g.world[mo];
    let units = range >> FRACBITS;
    let to = (x + units * angle.cos(), y + units * angle.sin());
    path_traverse(g, (x, y), to, targets, func);
}
/// The height that attacks of this thing leave from.
fn attack_height(thing: &Mobj) -> Fixed {
    thing.z + thing.height.sar(1) + Fixed::from_int(8)
}
/// Finds what an attack from `shooter` in direction `angle` would autoaim at.
#[allow(deprecated)]
pub fn aim_line_attack(g: &mut Sim, shooter: MobjRef, angle: Angle, range: Fixed) -> AimTarget {
    // the top and the bottom of the screen
    const VIEW_SLOPE: Fixed = Fixed(100 * FRACUNIT.0 / 160);
    let mut aim = Aim {
        shooter,
        z: attack_height(&g.world[shooter]),
        range,
        top_slope: VIEW_SLOPE,
        bottom_slope: -VIEW_SLOPE,
        found: AimTarget {
            target: None,
            slope: Fixed(0),
        },
    };
    g.world.movement.attack_range = range;
    let targets = PathTargets::LinesAndThings;
    traverse_ahead(g, shooter, angle, range, targets, |g, hit| {
        aim.traverse(g, hit)
    });
    aim.found
}
/// Fires a hitscan attack from `shooter`; does `damage` to the first thing hit.
#[allow(deprecated)]
pub fn line_attack(
    g: &mut Sim,
    shooter: MobjRef,
    angle: Angle,
    range: Fixed,
    slope: Fixed,
    damage: i32,
) {
    let shot = Shot {
        shooter,
        z: attack_height(&g.world[shooter]),
        range,
        slope,
        damage,
    };
    g.world.movement.attack_range = range;
    let targets = PathTargets::LinesAndThings;
    traverse_ahead(g, shooter, angle, range, targets, |g, hit| {
        shot.traverse(g, hit)
    });
}

/// Uses the first special line in front of the player, if nothing is in between.
pub fn use_lines(g: &mut Sim, player: PlayerRef) {
    let user = g.world[player].mobj();
    let angle = g.world[user].angle;
    traverse_ahead(g, user, angle, USERANGE, PathTargets::Lines, |g, hit| {
        let line = hit.line();
        if g.world[line].special != LineSpecial::NONE {
            let Mobj { x, y, .. } = g.world[user];
            let is_behind = g.world.level.is_behind_line(x, y, line);
            use_special_line(g, user, line, is_behind);
            return false;
        }
        let is_open = g.world.line_opening(line).range > Fixed(0);
        if !is_open {
            start_sound(g, SoundOrigin::Mobj(user), Sfx::Noway);
        }
        is_open
    });
}

/// Damages `mo` if the explosion at `spot` reaches it.
fn radius_attack_thing(
    g: &mut Sim,
    mo: MobjRef,
    spot: MobjRef,
    source: Option<MobjRef>,
    damage: i32,
) {
    let (thing, center) = (&g.world[mo], &g.world[spot]);
    if !thing.has(MobjFlags::SHOOTABLE) || matches!(thing.kind, MobjKind::Cyborg | MobjKind::Spider)
    {
        return;
    }
    let dx = (thing.x - center.x).wrapping_abs();
    let dy = (thing.y - center.y).wrapping_abs();
    let distance = ((dx.max(dy) - thing.radius) >> FRACBITS).max(0);
    if distance < damage && check_sight(g, mo, spot) {
        damage_mobj(g, mo, Some(spot), source, damage - distance);
    }
}
/// An explosion at `spot`, which does less damage farther away. `source` is to blame.
pub fn radius_attack(g: &mut Sim, spot: MobjRef, source: Option<MobjRef>, damage: i32) {
    // vanilla bug, kept: no margin for large things whose middle is in the next block
    let range = Fixed::from_int(damage);
    let Mobj { x, y, .. } = g.world[spot];
    let level = &g.world.level;
    let columns = level.block_column(x - range)..=level.block_column(x + range);
    for row in level.block_row(y - range)..=level.block_row(y + range) {
        for column in columns.clone() {
            block_things_iterator(g, column, row, |g, mo| {
                radius_attack_thing(g, mo, spot, source, damage);
                true
            });
        }
    }
}

/// Fits a thing into a sector that has moved: crushes it if there is no room.
fn change_thing(g: &mut Sim, mo: MobjRef) {
    if thing_height_clip(g, mo) {
        return;
    }
    let thing = &g.world[mo];
    if thing.health <= 0 {
        set_mobj_state(g, mo, Some(StateId::Gibs));
        let thing = &mut g.world[mo];
        thing.flags.remove(MobjFlags::SOLID);
        thing.height = Fixed(0);
        thing.radius = Fixed(0);
        return;
    }
    if thing.has(MobjFlags::DROPPED) {
        remove_mobj(g, mo);
        return;
    }
    if !thing.has(MobjFlags::SHOOTABLE) {
        return;
    }
    g.world.movement.nofit = true;
    if g.world.movement.crushes && g.world.thinkers.level_time & 3 == 0 {
        damage_mobj(g, mo, None, None, 10);
        let thing = g.world[mo];
        let z = thing.z + thing.height / 2;
        let blood = spawn_mobj(g, thing.x, thing.y, z, MobjKind::Blood);
        let mom_x = Fixed(random_difference(g) << 12);
        let mom_y = Fixed(random_difference(g) << 12);
        let blood = &mut g.world[blood];
        blood.mom_x = mom_x;
        blood.mom_y = mom_y;
    }
}
/// Fits the things in and around a sector into its new height, and hurts them if `crunch` is set.
/// Returns whether something does not fit.
pub fn change_sector(g: &mut Sim, sector: SectorRef, crunch: bool) -> bool {
    g.world.movement.nofit = false;
    g.world.movement.crushes = crunch;
    let blocks = g.world[sector].blocks;
    for column in blocks.left..=blocks.right {
        for row in blocks.bottom..=blocks.top {
            block_things_iterator(g, column, row, |g, mo| {
                change_thing(g, mo);
                true
            });
        }
    }
    g.world.movement.nofit
}

/// Does what vanilla does when it writes a special line behind the end of its array.
fn spechit_overrun(g: &mut Sim, clip: &mut Clip, line: LineRef) {
    /// Where the lines are in vanilla's memory, and the size of one.
    const LINES_ADDRESS: u32 = 0x1c09c98;
    const LINE_SIZE: u32 = 0x3e;
    let address = LINES_ADDRESS.wrapping_add(line.0 as u32 * LINE_SIZE);
    let edge = Fixed(address as i32);
    match clip.special_lines.len() {
        9 => clip.bounds.top = edge,
        10 => clip.bounds.bottom = edge,
        11 => clip.bounds.left = edge,
        12 => clip.bounds.right = edge,
        13 => g.world.movement.crushes = address != 0,
        14 => g.world.movement.nofit = address != 0,
        count => g.requests.warnings.push(format!(
            "SpechitOverrun: Warning: unable to emulatean overrun where numspechit={count}"
        )),
    }
}

pub struct Movement {
    /// Range of the last attack.
    #[deprecated(
        note = "C compatibility: A_Tracer's smoke puffs depend on the range of whatever attacked last"
    )]
    pub attack_range: Fixed,
    /// Teleports so far; `try_move` stops crossing lines after one.
    teleports: u32,
    /// Whether the sector that moves hurts what does not fit, and whether there was something.
    crushes: bool,
    nofit: bool,
}
impl Movement {
    #[allow(deprecated)]
    pub const fn new() -> Self {
        Self {
            attack_range: Fixed(0),
            teleports: 0,
            crushes: false,
            nofit: false,
        }
    }
}
