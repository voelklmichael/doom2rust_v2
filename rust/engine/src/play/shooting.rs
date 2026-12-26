//! What lies ahead of a thing: aiming, shooting, using lines, and explosions (C: p_map.c).
use crate::play::blockmap::{
    Intercept, InterceptTarget, LineOpening, PathTargets, block_things_iterator, path_traverse,
};
use crate::play::damage::damage_mobj;
use crate::play::level::Sector;
use crate::play::sight::check_sight;
use crate::play::sim::Sim;
use crate::play::spawning::{spawn_blood, spawn_puff};
use crate::play::specials::shoot_special_line;
use crate::play::switches::use_special_line;
use crate::play::world::World;
use crate::prelude::*;
use crate::sound::channels::{SoundOrigin, start_sound};

pub const MELEE_RANGE: Fixed = Fixed::from_int(64);
pub const MISSILE_RANGE: Fixed = Fixed::from_int(32 * 64);

/// How far a player reaches to use something.
const USE_RANGE: Fixed = Fixed::from_int(64);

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
                if !g.world[line].flags.intersects(LineFlags::TWO_SIDED) {
                    return false;
                }
                let opening = g.world.level.line_opening(line);
                let Some(open) = opening.filter(|open| open.bottom < open.top) else {
                    return false;
                };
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
    fn blocked_by(&self, g: &Sim, line: LineRef, frac: Fixed) -> bool {
        let Some(open) = g.world.level.line_opening(line) else {
            return true;
        };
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
        if g.world[line].flags.intersects(LineFlags::TWO_SIDED) && !self.blocked_by(g, line, frac) {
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
            spawn_puff(g, x, y, z, self.range == MELEE_RANGE);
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
        let bleeds = !thing.has(MobjFlags::NO_BLOOD);
        let (x, y, z) = self.point_before(g, frac, 10);
        if bleeds {
            spawn_blood(g, x, y, z, self.damage);
        } else {
            spawn_puff(g, x, y, z, self.range == MELEE_RANGE);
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
    let targets = PathTargets::LinesAndThings;
    traverse_ahead(g, shooter, angle, range, targets, |g, hit| {
        aim.traverse(g, hit)
    });
    aim.found
}

/// Fires a hitscan attack from `shooter`; does `damage` to the first thing hit.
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
    let targets = PathTargets::LinesAndThings;
    traverse_ahead(g, shooter, angle, range, targets, |g, hit| {
        shot.traverse(g, hit)
    });
}

/// Uses the first special line in front of the player, if nothing is in between.
pub fn use_lines(g: &mut Sim, player: PlayerRef) {
    let user = g.world[player].mobj();
    let angle = g.world[user].angle;
    traverse_ahead(g, user, angle, USE_RANGE, PathTargets::Lines, |g, hit| {
        let line = hit.line();
        if g.world[line].special != LineSpecial::NONE {
            let Mobj { x, y, .. } = g.world[user];
            let is_behind = g.world.level.is_behind_line(x, y, line);
            use_special_line(g, user, line, is_behind);
            return false;
        }
        let opening = g.world.level.line_opening(line);
        let is_open = opening.is_some_and(|open| open.range > Fixed(0));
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
    let dx = (thing.x - center.x).abs();
    let dy = (thing.y - center.y).abs();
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
