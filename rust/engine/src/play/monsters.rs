//! What monsters notice, where they walk and when they attack (C: p_enemy.c).
//! The attacks themselves are in `play/attacks.rs` and `play/bosses.rs`.
use crate::game::random::{play_random, random_difference};
use crate::play::blockmap::approximate_distance;
use crate::play::mobj::{FLOAT_SPEED, set_mobj_state};
use crate::play::movement::try_move;
use crate::play::sight::check_sight;
use crate::play::sim::Sim;
use crate::play::switches::use_special_line;
use crate::prelude::*;
use crate::render::view::point_to_angle2;
use crate::sound::channels::{SoundOrigin, mobj_sound, start_sound};
use serde::{Deserialize, Serialize};

/// How far apart two things are when a monster does not care about the difference.
const SAME_POSITION: Fixed = Fixed::from_int(10);

/// Where a walking monster is heading; the numbers count eighths of a turn.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Heading {
    East,
    Northeast,
    North,
    Northwest,
    West,
    Southwest,
    South,
    Southeast,
}
impl Heading {
    /// All of them, counterclockwise.
    const ALL: [Heading; 8] = [
        Heading::East,
        Heading::Northeast,
        Heading::North,
        Heading::Northwest,
        Heading::West,
        Heading::Southwest,
        Heading::South,
        Heading::Southeast,
    ];
    fn opposite(self) -> Self {
        Self::ALL[(self as usize + 4) % 8]
    }
    fn angle(self) -> Angle {
        ANG45 * self as u32
    }
    /// How far something moves in a step with this speed.
    pub fn step(self, speed: i32) -> (Fixed, Fixed) {
        const ZERO: Fixed = Fixed(0);
        const ONE: Fixed = FRACUNIT;
        /// About the square root of 1/2.
        const DIAGONAL: Fixed = Fixed(47000);
        let (x, y) = match self {
            Heading::East => (ONE, ZERO),
            Heading::Northeast => (DIAGONAL, DIAGONAL),
            Heading::North => (ZERO, ONE),
            Heading::Northwest => (-DIAGONAL, DIAGONAL),
            Heading::West => (-ONE, ZERO),
            Heading::Southwest => (-DIAGONAL, -DIAGONAL),
            Heading::South => (ZERO, -ONE),
            Heading::Southeast => (DIAGONAL, -DIAGONAL),
        };
        (speed * x, speed * y)
    }
}

/// Lets the monsters in a sector and in those it is open to hear `target`.
/// The sound gets through one line that blocks sounds, but not through two; `blocks` counts them.
fn spread_sound(g: &mut Sim, target: MobjRef, sector: SectorRef, blocks: i32) {
    let valid_count = g.world.level.valid_count;
    let here = &mut g.world[sector];
    if here.valid_count == valid_count && here.sound_traversed <= blocks + 1 {
        return;
    }
    here.valid_count = valid_count;
    here.sound_traversed = blocks + 1;
    here.sound_target = Some(target);
    for i in 0..g.world.level.lines_of(sector).len() {
        let r = g.world.level.lines_of(sector)[i];
        let line = &g.world[r];
        if !line.flags.intersects(LineFlags::TWO_SIDED) {
            continue;
        }
        let blocks_sound = line.flags.intersects(LineFlags::SOUND_BLOCK);
        let Some(back) = line.back_sector else {
            continue;
        };
        let other = if line.front_sector == sector {
            back
        } else {
            line.front_sector
        };
        let opening = g.world.level.line_opening(r);
        if opening.is_none_or(|open| open.range <= Fixed(0)) {
            continue;
        }
        if !blocks_sound {
            spread_sound(g, target, other, blocks);
        } else if blocks == 0 {
            spread_sound(g, target, other, 1);
        }
    }
}
/// `target` makes a noise where `emitter` is, which wakes up monsters.
pub fn noise_alert(g: &mut Sim, target: MobjRef, emitter: MobjRef) {
    g.world.level.valid_count += 1;
    let sector = g.world[g.world[emitter].subsector].sector;
    spread_sound(g, target, sector, 0);
}

/// Whether the target of `mo` is close enough to bite or hit it.
pub fn is_in_melee_range(g: &mut Sim, mo: MobjRef) -> bool {
    let Some(target) = g.world.thinkers.target_of(mo) else {
        return false;
    };
    let (thing, other) = (&g.world[mo], &g.world[target]);
    let distance = approximate_distance(other.x - thing.x, other.y - thing.y);
    distance < MELEE_RANGE - Fixed::from_int(20) + other.info().radius && check_sight(g, mo, target)
}
/// Whether a monster decides to shoot now: more likely if it is near, or was just hit.
fn wants_to_shoot(g: &mut Sim, mo: MobjRef, target: MobjRef) -> bool {
    if !check_sight(g, mo, target) {
        return false;
    }
    let thing = &mut g.world[mo];
    if thing.has(MobjFlags::JUST_HIT) {
        thing.flags.remove(MobjFlags::JUST_HIT);
        return true;
    }
    if thing.reaction_time != 0 {
        return false;
    }
    let (thing, other) = (&g.world[mo], &g.world[target]);
    let mut distance =
        approximate_distance(thing.x - other.x, thing.y - other.y) - Fixed::from_int(64);
    if thing.info().melee_state.is_none() {
        // shoots more if it can do nothing else
        distance -= Fixed::from_int(128);
    }
    let distance = distance >> FRACBITS;
    let reluctance = match thing.kind {
        MobjKind::Vile if distance > 14 * 64 => return false,
        // too near: hits instead
        MobjKind::Undead if distance < 196 => return false,
        MobjKind::Cyborg => (distance >> 1).min(160),
        MobjKind::Undead | MobjKind::Spider | MobjKind::Skull => distance >> 1,
        _ => distance,
    };
    play_random(g) >= reluctance.min(200)
}

/// Takes a step; false if the way is blocked. Opening a door on the way counts as a step.
fn walk(g: &mut Sim, mo: MobjRef) -> bool {
    let thing = &g.world[mo];
    let Some(direction) = thing.move_dir else {
        return false;
    };
    let (dx, dy) = direction.step(thing.info().speed);
    let (x, y) = (thing.x + dx, thing.y + dy);
    let mut attempt = try_move(g, mo, x, y);
    let thing = &mut g.world[mo];
    if attempt.moved {
        thing.flags.remove(MobjFlags::IN_FLOAT);
        if !thing.has(MobjFlags::FLOAT) {
            thing.z = thing.floor_z;
        }
        return true;
    }
    if thing.has(MobjFlags::FLOAT) && attempt.can_float {
        // fits there at another height
        if thing.z < attempt.clip.floor_z {
            thing.z += FLOAT_SPEED;
        } else {
            thing.z -= FLOAT_SPEED;
        }
        thing.flags |= MobjFlags::IN_FLOAT;
        return true;
    }
    if attempt.clip.special_lines.is_empty() {
        return false;
    }
    thing.move_dir = None;
    let mut opened = false;
    while let Some(line) = attempt.clip.special_lines.pop() {
        opened |= use_special_line(g, mo, line, false);
    }
    opened
}
/// Turns to a direction and takes a step, and goes on that way for some time if that works.
fn try_walk(g: &mut Sim, mo: MobjRef, direction: Heading) -> bool {
    g.world[mo].move_dir = Some(direction);
    let walks = walk(g, mo);
    if walks {
        g.world[mo].move_count = play_random(g) & 15;
    }
    walks
}
/// Turns towards the target, or to where there is a way at all.
fn new_chase_dir(g: &mut Sim, mo: MobjRef) {
    let target = g.world.thinkers.target_of(mo);
    let target = &g.world[target.expect("a monster that chases has a target")];
    let thing = &g.world[mo];
    let old = thing.move_dir;
    let turnaround = old.map(Heading::opposite);
    let (dx, dy) = (target.x - thing.x, target.y - thing.y);
    let towards = |delta: Fixed, positive, negative| {
        if delta > SAME_POSITION {
            Some(positive)
        } else if delta < -SAME_POSITION {
            Some(negative)
        } else {
            None
        }
    };
    let mut first = towards(dx, Heading::East, Heading::West);
    let mut second = towards(dy, Heading::North, Heading::South);
    if first.is_some() && second.is_some() {
        let diagonal = match (dy < Fixed(0), dx > Fixed(0)) {
            (false, false) => Heading::Northwest,
            (false, true) => Heading::Northeast,
            (true, false) => Heading::Southwest,
            (true, true) => Heading::Southeast,
        };
        if Some(diagonal) != turnaround && try_walk(g, mo, diagonal) {
            return;
        }
    }
    if play_random(g) > 200 || dy.abs() > dx.abs() {
        core::mem::swap(&mut first, &mut second);
    }
    for direction in [first, second, old].into_iter().flatten() {
        if Some(direction) != turnaround && try_walk(g, mo, direction) {
            return;
        }
    }
    let mut all = Heading::ALL;
    if play_random(g) & 1 == 0 {
        all.reverse();
    }
    for direction in all {
        if Some(direction) != turnaround && try_walk(g, mo, direction) {
            return;
        }
    }
    if turnaround.is_some_and(|direction| try_walk(g, mo, direction)) {
        return;
    }
    g.world[mo].move_dir = None;
}

/// Makes a player that the monster sees its target. Unless it looks `all_around`, it notices players
/// behind it only when they are very close.
pub fn look_for_players(g: &mut Sim, mo: MobjRef, all_around: bool) -> bool {
    let stop = (g.world[mo].last_look + MAX_PLAYERS - 1) % MAX_PLAYERS;
    let mut checked = 0;
    loop {
        let number = g.world[mo].last_look;
        if g.world.roster.in_game[number] {
            // two players for each look are enough
            if checked == 2 || number == stop {
                return false;
            }
            checked += 1;
            let player = &g.world[PlayerRef(number)];
            if player.health > 0 {
                let body = player.mobj();
                if check_sight(g, mo, body) && (all_around || !is_behind(g, mo, body)) {
                    g.world[mo].target = Some(body);
                    return true;
                }
            }
        }
        g.world[mo].last_look = (number + 1) % MAX_PLAYERS;
    }
}
/// Whether `other` is behind the monster, and not very close.
fn is_behind(g: &Sim, mo: MobjRef, other: MobjRef) -> bool {
    let (thing, other) = (&g.world[mo], &g.world[other]);
    let angle = point_to_angle2(thing.x, thing.y, other.x, other.y) - thing.angle;
    angle > ANG90
        && angle < ANG270
        && approximate_distance(other.x - thing.x, other.y - thing.y) > MELEE_RANGE
}

/// The voice of a monster: one of several sounds for some kinds, and heard everywhere for the last bosses.
fn voice(g: &mut Sim, mo: MobjRef, sound: Sfx) {
    let variants: &[Sfx] = match sound {
        Sfx::Posit1 | Sfx::Posit2 | Sfx::Posit3 => &[Sfx::Posit1, Sfx::Posit2, Sfx::Posit3],
        Sfx::Bgsit1 | Sfx::Bgsit2 => &[Sfx::Bgsit1, Sfx::Bgsit2],
        Sfx::Podth1 | Sfx::Podth2 | Sfx::Podth3 => &[Sfx::Podth1, Sfx::Podth2, Sfx::Podth3],
        Sfx::Bgdth1 | Sfx::Bgdth2 => &[Sfx::Bgdth1, Sfx::Bgdth2],
        _ => &[],
    };
    let sound = if variants.is_empty() {
        sound
    } else {
        variants[play_random(g) as usize % variants.len()]
    };
    let origin = match g.world[mo].kind {
        MobjKind::Spider | MobjKind::Cyborg => SoundOrigin::None,
        _ => SoundOrigin::Mobj(mo),
    };
    start_sound(g, origin, sound);
}

/// Waits until it hears or sees a player.
pub fn look(g: &mut Sim, mo: MobjRef) {
    let thing = &mut g.world[mo];
    thing.threshold = 0;
    let is_waiting = thing.has(MobjFlags::AMBUSH);
    let subsector = thing.subsector;
    let heard = g.world.level.sector_at(subsector).sound_target;
    let mut noticed = false;
    if let Some(target) = heard.filter(|&target| g.world[target].has(MobjFlags::SHOOTABLE)) {
        g.world[mo].target = Some(target);
        // a monster waiting in ambush only reacts to a sound if it also sees who made it
        noticed = !is_waiting || check_sight(g, mo, target);
    }
    if !noticed && !look_for_players(g, mo, false) {
        return;
    }
    let info = g.world[mo].info();
    if let Some(sound) = info.see_sound {
        voice(g, mo, sound);
    }
    set_mobj_state(g, mo, info.see_state);
}
/// Turns a monster by an eighth towards where it walks.
fn turn_to_heading(thing: &mut Mobj) {
    let Some(direction) = thing.move_dir else {
        return;
    };
    thing.angle &= 7 << 29;
    let delta = (thing.angle - direction.angle()).signed();
    if delta > 0 {
        thing.angle = thing.angle - ANG45;
    } else if delta < 0 {
        thing.angle += ANG45;
    }
}

/// Starts to hit or to shoot `target`; false if the monster cannot or does not want to.
fn attack(g: &mut Sim, mo: MobjRef, target: MobjRef) -> bool {
    let info = g.world[mo].info();
    if info.melee_state.is_some() && is_in_melee_range(g, mo) {
        if let Some(sound) = info.attack_sound {
            mobj_sound(g, mo, sound);
        }
        set_mobj_state(g, mo, info.melee_state);
        return true;
    }
    if info.missile_state.is_some()
        && (g.rules.fast_monsters || g.world[mo].move_count == 0)
        && wants_to_shoot(g, mo, target)
    {
        set_mobj_state(g, mo, info.missile_state);
        g.world[mo].flags |= MobjFlags::JUST_ATTACKED;
        return true;
    }
    false
}

/// Walks towards its target, and attacks if it can.
pub fn chase(g: &mut Sim, mo: MobjRef) {
    let target = g.world.thinkers.target_of(mo);
    let target_lives = target.is_some_and(|target| g.world[target].health > 0);
    let thing = &mut g.world[mo];
    let info = thing.info();
    if thing.reaction_time != 0 {
        thing.reaction_time -= 1;
    }
    if thing.threshold != 0 {
        thing.threshold = if target_lives { thing.threshold - 1 } else { 0 };
    }
    turn_to_heading(thing);
    let Some(target) = target.filter(|&target| g.world[target].has(MobjFlags::SHOOTABLE)) else {
        if !look_for_players(g, mo, true) {
            set_mobj_state(g, mo, info.spawn_state);
        }
        return;
    };
    let thing = &mut g.world[mo];
    if thing.has(MobjFlags::JUST_ATTACKED) {
        // no two attacks in a row
        thing.flags.remove(MobjFlags::JUST_ATTACKED);
        if !g.rules.fast_monsters {
            new_chase_dir(g, mo);
        }
        return;
    }
    if attack(g, mo, target) {
        return;
    }
    if g.rules.netgame
        && g.world[mo].threshold == 0
        && !check_sight(g, mo, target)
        && look_for_players(g, mo, true)
    {
        return;
    }
    let thing = &mut g.world[mo];
    thing.move_count -= 1;
    if thing.move_count < 0 || !walk(g, mo) {
        new_chase_dir(g, mo);
    }
    if let Some(sound) = info.active_sound
        && play_random(g) < 3
    {
        mobj_sound(g, mo, sound);
    }
}
/// Chases with a step that can be heard.
pub fn stomp(g: &mut Sim, mo: MobjRef, sound: Sfx) {
    mobj_sound(g, mo, sound);
    chase(g, mo);
}

/// Turns to its target.
pub fn face_target(g: &mut Sim, mo: MobjRef) {
    if let Some(target) = g.world.thinkers.target_of(mo) {
        face(g, mo, target);
    }
}
/// Turns to `other`, not quite exactly if that is hard to see.
pub fn face(g: &mut Sim, mo: MobjRef, other: MobjRef) {
    let (thing, other) = (&g.world[mo], &g.world[other]);
    let mut angle = point_to_angle2(thing.x, thing.y, other.x, other.y);
    if other.has(MobjFlags::SHADOW) {
        angle += Angle((random_difference(g) << 21) as u32);
    }
    let thing = &mut g.world[mo];
    thing.flags.remove(MobjFlags::AMBUSH);
    thing.angle = angle;
}

pub fn pain(g: &mut Sim, mo: MobjRef) {
    if let Some(sound) = g.world[mo].info().pain_sound {
        mobj_sound(g, mo, sound);
    }
}
/// The cry of a dying monster.
pub fn scream(g: &mut Sim, mo: MobjRef) {
    if let Some(sound) = g.world[mo].info().death_sound {
        voice(g, mo, sound);
    }
}
pub fn player_scream(g: &mut Sim, mo: MobjRef) {
    let is_gibbed = g.world[mo].health < -50;
    let sound = if is_gibbed && g.edition.mode == GameMode::Commercial {
        Sfx::Pdiehi
    } else {
        Sfx::Pldeth
    };
    mobj_sound(g, mo, sound);
}
/// The body has fallen, others can walk over it.
pub fn fall(g: &mut Sim, mo: MobjRef) {
    g.world[mo].flags.remove(MobjFlags::SOLID);
}
