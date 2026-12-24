//! Movement clipping, collision, line attacks and radius damage (C: p_map.c).
use crate::m_random::p_random;
use crate::p_inter::{damage_mobj, touch_special_thing};
use crate::p_maputl::{
    aprox_distance, block_lines_iterator, block_things_iterator, path_traverse, set_thing_position,
    unset_thing_position,
};
use crate::p_mobj::{
    remove_mobj, set_mobj_state, spawn_blood, spawn_mobj, spawn_puff, subst_null_mobj,
};
use crate::prelude::*;
use crate::sim::Sim;
use crate::types::LineRef;
use crate::types::MobjRef;
use crate::types::SubsectorRef;
use crate::types::*;

use crate::p_sight::check_sight;
use crate::p_spec::{cross_special_line, shoot_special_line};
use crate::p_switch::use_special_line;
use crate::r_main::point_to_angle2;
use crate::s_sound::{s_start_sound, SoundOrigin};
/// A position check: the box tested, and what was found there.
pub struct Clip {
    thing: MobjRef,
    flags: MobjFlags,
    x: Fixed,
    y: Fixed,
    bbox: [Fixed; 4],
    /// Highest floor and lowest ceiling under the box, and the lowest floor touched.
    pub floorz: Fixed,
    pub ceilingz: Fixed,
    dropoffz: Fixed,
    /// The line that lowered `ceilingz`.
    pub ceilingline: Option<LineRef>,
    /// Special lines touched.
    pub spechit: Vec<LineRef>,
}
impl Clip {
    /// The box of `thing` moved to `(x, y)`, with the heights of the sector there.
    fn new(g: &mut Sim, thing: MobjRef, x: Fixed, y: Fixed) -> Clip {
        let mo = &g.world.thinkers[thing];
        let (flags, radius) = (mo.flags, mo.radius);
        let mut bbox = [Fixed(0); 4];
        bbox[BOXTOP] = y + radius;
        bbox[BOXBOTTOM] = y - radius;
        bbox[BOXRIGHT] = x + radius;
        bbox[BOXLEFT] = x - radius;
        let subsector: SubsectorRef = g.world.level.point_in_subsector(x, y);
        let sector = &g.world.level[g.world.level[subsector].sector];
        let (floorz, ceilingz) = (sector.floorheight, sector.ceilingheight);
        g.world.level.validcount += 1;
        Clip {
            thing,
            flags,
            x,
            y,
            bbox,
            floorz,
            ceilingz,
            dropoffz: floorz,
            ceilingline: None,
            spechit: Vec::new(),
        }
    }
}

/// The outcome of `try_move`.
pub struct Move {
    pub moved: bool,
    /// The thing would fit there at another height.
    pub floatok: bool,
    pub clip: Clip,
}

fn stomp_thing(g: &mut Sim, clip: &Clip, thing: MobjRef) -> bool {
    if !g.world.thinkers[thing]
        .flags
        .intersects(MobjFlags::SHOOTABLE)
    {
        return true;
    }
    let blockdist: Fixed = g.world.thinkers[thing].radius + g.world.thinkers[clip.thing].radius;
    if (g.world.thinkers[thing].x - clip.x).wrapping_abs() >= blockdist
        || (g.world.thinkers[thing].y - clip.y).wrapping_abs() >= blockdist
    {
        return true;
    }
    if thing == clip.thing {
        return true;
    }
    if g.world.thinkers[clip.thing].player.is_none() && g.rules.gamemap != 30 {
        return false;
    }
    damage_mobj(g, thing, clip.thing, clip.thing, 10000);
    true
}
pub fn teleport_move(g: &mut Sim, thing: MobjRef, x: Fixed, y: Fixed) -> bool {
    let clip = Clip::new(g, thing, x, y);
    g.world.movement.teleports += 1;
    let xl: i32 = (clip.bbox[BOXLEFT] - g.world.level.bmaporgx - 32 * FRACUNIT) >> MAPBLOCKSHIFT;
    let xh: i32 = (clip.bbox[BOXRIGHT] - g.world.level.bmaporgx + 32 * FRACUNIT) >> MAPBLOCKSHIFT;
    let yl: i32 = (clip.bbox[BOXBOTTOM] - g.world.level.bmaporgy - 32 * FRACUNIT) >> MAPBLOCKSHIFT;
    let yh: i32 = (clip.bbox[BOXTOP] - g.world.level.bmaporgy + 32 * FRACUNIT) >> MAPBLOCKSHIFT;
    for bx in xl..=xh {
        for by in yl..=yh {
            if !block_things_iterator(g, bx, by, |g, th| stomp_thing(g, &clip, th)) {
                return false;
            }
        }
    }
    unset_thing_position(&mut g.world.thinkers, &mut g.world.level, thing);
    g.world.thinkers[thing].floorz = clip.floorz;
    g.world.thinkers[thing].ceilingz = clip.ceilingz;
    g.world.thinkers[thing].x = x;
    g.world.thinkers[thing].y = y;
    set_thing_position(g, thing);
    true
}
fn check_line(g: &mut Sim, clip: &mut Clip, ld: LineRef) -> bool {
    if clip.bbox[BOXRIGHT] <= g.world.level[ld].bbox[BOXLEFT]
        || clip.bbox[BOXLEFT] >= g.world.level[ld].bbox[BOXRIGHT]
        || clip.bbox[BOXTOP] <= g.world.level[ld].bbox[BOXBOTTOM]
        || clip.bbox[BOXBOTTOM] >= g.world.level[ld].bbox[BOXTOP]
    {
        return true;
    }
    if g.world.level.box_on_line_side(&clip.bbox, ld) != -1 {
        return true;
    }
    if g.world.level[ld].backsector.is_none() {
        return false;
    }
    if !g.world.thinkers[clip.thing]
        .flags
        .intersects(MobjFlags::MISSILE)
    {
        if g.world.level[ld].flags.intersects(LineFlags::BLOCKING) {
            return false;
        }
        if g.world.thinkers[clip.thing].player.is_none()
            && g.world.level[ld].flags.intersects(LineFlags::BLOCKMONSTERS)
        {
            return false;
        }
    }
    let open = g.world.level.line_opening(&mut g.world.traversal, ld);
    if open.top < clip.ceilingz {
        clip.ceilingz = open.top;
        clip.ceilingline = Some(ld);
    }
    if open.bottom > clip.floorz {
        clip.floorz = open.bottom;
    }
    if open.lowfloor < clip.dropoffz {
        clip.dropoffz = open.lowfloor;
    }
    if g.world.level[ld].special != LineSpecial::NONE {
        clip.spechit.push(ld);
        if clip.spechit.len() > MAXSPECIALCROSS_ORIGINAL {
            spechit_overrun(g, clip, ld);
        }
    }
    true
}
fn check_thing(g: &mut Sim, clip: &Clip, thing: MobjRef) -> bool {
    let damage: i32;
    if !g.world.thinkers[thing]
        .flags
        .intersects(MobjFlags::SOLID | MobjFlags::SPECIAL | MobjFlags::SHOOTABLE)
    {
        return true;
    }
    let blockdist: Fixed = g.world.thinkers[thing].radius + g.world.thinkers[clip.thing].radius;
    if (g.world.thinkers[thing].x - clip.x).wrapping_abs() >= blockdist
        || (g.world.thinkers[thing].y - clip.y).wrapping_abs() >= blockdist
    {
        return true;
    }
    if thing == clip.thing {
        return true;
    }
    if g.world.thinkers[clip.thing]
        .flags
        .intersects(MobjFlags::SKULLFLY)
    {
        damage = (p_random(g) % 8 + 1) * g.info[g.world.thinkers[clip.thing].info].damage;
        damage_mobj(g, thing, clip.thing, clip.thing, damage);
        g.world.thinkers[clip.thing]
            .flags
            .remove(MobjFlags::SKULLFLY);
        g.world.thinkers[clip.thing].momz = Fixed(0);
        g.world.thinkers[clip.thing].momy = g.world.thinkers[clip.thing].momz;
        g.world.thinkers[clip.thing].momx = g.world.thinkers[clip.thing].momy;
        set_mobj_state(
            g,
            clip.thing,
            g.info[g.world.thinkers[clip.thing].info].spawnstate,
        );
        return false;
    }
    if g.world.thinkers[clip.thing]
        .flags
        .intersects(MobjFlags::MISSILE)
    {
        if g.world.thinkers[clip.thing].z
            > g.world.thinkers[thing].z + g.world.thinkers[thing].height
        {
            return true;
        }
        if g.world.thinkers[clip.thing].z + g.world.thinkers[clip.thing].height
            < g.world.thinkers[thing].z
        {
            return true;
        }
        if !!g.world.thinkers.alive(g.world.thinkers[clip.thing].target)
            && (g.world.thinkers[g.world.thinkers[clip.thing].target].type_0
                == g.world.thinkers[thing].type_0
                || g.world.thinkers[g.world.thinkers[clip.thing].target].type_0 == MobjKind::Knight
                    && g.world.thinkers[thing].type_0 == MobjKind::Bruiser
                || g.world.thinkers[g.world.thinkers[clip.thing].target].type_0
                    == MobjKind::Bruiser
                    && g.world.thinkers[thing].type_0 == MobjKind::Knight)
        {
            if thing == g.world.thinkers[clip.thing].target {
                return true;
            }
            if g.world.thinkers[thing].type_0 != MobjKind::Player && DEH_SPECIES_INFIGHTING == 0 {
                return false;
            }
        }
        if !g.world.thinkers[thing]
            .flags
            .intersects(MobjFlags::SHOOTABLE)
        {
            return !g.world.thinkers[thing].flags.intersects(MobjFlags::SOLID);
        }
        damage = (p_random(g) % 8 + 1) * g.info[g.world.thinkers[clip.thing].info].damage;
        damage_mobj(
            g,
            thing,
            clip.thing,
            g.world.thinkers[clip.thing].target,
            damage,
        );
        return false;
    }
    if g.world.thinkers[thing].flags.intersects(MobjFlags::SPECIAL) {
        let solid: bool = g.world.thinkers[thing].flags.intersects(MobjFlags::SOLID);
        if clip.flags.intersects(MobjFlags::PICKUP) {
            touch_special_thing(g, thing, clip.thing);
        }
        return !solid;
    }
    !g.world.thinkers[thing].flags.intersects(MobjFlags::SOLID)
}
/// Whether `thing` fits at `(x, y)`, and what it would stand on and touch there.
pub fn check_position(g: &mut Sim, thing: MobjRef, x: Fixed, y: Fixed) -> (bool, Clip) {
    let mut by: i32;

    let mut clip = Clip::new(g, thing, x, y);
    if clip.flags.intersects(MobjFlags::NOCLIP) {
        return (true, clip);
    }
    let mut xl: i32 =
        (clip.bbox[BOXLEFT] - g.world.level.bmaporgx - 32 * FRACUNIT) >> MAPBLOCKSHIFT;
    let mut xh: i32 =
        (clip.bbox[BOXRIGHT] - g.world.level.bmaporgx + 32 * FRACUNIT) >> MAPBLOCKSHIFT;
    let mut yl: i32 =
        (clip.bbox[BOXBOTTOM] - g.world.level.bmaporgy - 32 * FRACUNIT) >> MAPBLOCKSHIFT;
    let mut yh: i32 = (clip.bbox[BOXTOP] - g.world.level.bmaporgy + 32 * FRACUNIT) >> MAPBLOCKSHIFT;
    let mut bx: i32 = xl;
    while bx <= xh {
        by = yl;
        while by <= yh {
            if !block_things_iterator(g, bx, by, |g, th| check_thing(g, &clip, th)) {
                return (false, clip);
            }
            by += 1;
        }
        bx += 1;
    }
    xl = (clip.bbox[BOXLEFT] - g.world.level.bmaporgx) >> MAPBLOCKSHIFT;
    xh = (clip.bbox[BOXRIGHT] - g.world.level.bmaporgx) >> MAPBLOCKSHIFT;
    yl = (clip.bbox[BOXBOTTOM] - g.world.level.bmaporgy) >> MAPBLOCKSHIFT;
    yh = (clip.bbox[BOXTOP] - g.world.level.bmaporgy) >> MAPBLOCKSHIFT;
    bx = xl;
    while bx <= xh {
        by = yl;
        while by <= yh {
            if !block_lines_iterator(g, bx, by, |g, ld| check_line(g, &mut clip, ld)) {
                return (false, clip);
            }
            by += 1;
        }
        bx += 1;
    }
    (true, clip)
}
/// Moves `thing` to `(x, y)` if it can get there, crossing any special lines on the way.
pub fn try_move(g: &mut Sim, thing: MobjRef, x: Fixed, y: Fixed) -> Move {
    let (fits, mut clip) = check_position(g, thing, x, y);
    let mut floatok = false;
    macro_rules! stop {
        ($moved:expr) => {
            return Move {
                moved: $moved,
                floatok,
                clip,
            }
        };
    }
    if !fits {
        stop!(false);
    }
    if !g.world.thinkers[thing].flags.intersects(MobjFlags::NOCLIP) {
        if clip.ceilingz - clip.floorz < g.world.thinkers[thing].height {
            stop!(false);
        }
        floatok = true;
        if !g.world.thinkers[thing]
            .flags
            .intersects(MobjFlags::TELEPORT)
            && clip.ceilingz - g.world.thinkers[thing].z < g.world.thinkers[thing].height
        {
            stop!(false);
        }
        if !g.world.thinkers[thing]
            .flags
            .intersects(MobjFlags::TELEPORT)
            && clip.floorz - g.world.thinkers[thing].z > 24 * FRACUNIT
        {
            stop!(false);
        }
        if !g.world.thinkers[thing]
            .flags
            .intersects(MobjFlags::DROPOFF | MobjFlags::FLOAT)
            && clip.floorz - clip.dropoffz > 24 * FRACUNIT
        {
            stop!(false);
        }
    }
    unset_thing_position(&mut g.world.thinkers, &mut g.world.level, thing);
    let oldx: Fixed = g.world.thinkers[thing].x;
    let oldy: Fixed = g.world.thinkers[thing].y;
    g.world.thinkers[thing].floorz = clip.floorz;
    g.world.thinkers[thing].ceilingz = clip.ceilingz;
    g.world.thinkers[thing].x = x;
    g.world.thinkers[thing].y = y;
    set_thing_position(g, thing);
    if !g.world.thinkers[thing]
        .flags
        .intersects(MobjFlags::TELEPORT | MobjFlags::NOCLIP)
    {
        let teleports = g.world.movement.teleports;
        // a teleport on the way ends the crossing
        while g.world.movement.teleports == teleports {
            let Some(ld) = clip.spechit.pop() else {
                break;
            };
            let side: i32 = g.world.level.point_on_line_side(
                g.world.thinkers[thing].x,
                g.world.thinkers[thing].y,
                ld,
            );
            let oldside: i32 = g.world.level.point_on_line_side(oldx, oldy, ld);
            if side != oldside && g.world.level[ld].special != LineSpecial::NONE {
                cross_special_line(g, ld.0 as i32, oldside, thing);
            }
        }
    }
    stop!(true)
}
pub fn thing_height_clip(g: &mut Sim, thing: MobjRef) -> bool {
    let onfloor: bool = g.world.thinkers[thing].z == g.world.thinkers[thing].floorz;
    let (_, clip) = check_position(
        g,
        thing,
        g.world.thinkers[thing].x,
        g.world.thinkers[thing].y,
    );
    g.world.thinkers[thing].floorz = clip.floorz;
    g.world.thinkers[thing].ceilingz = clip.ceilingz;
    if onfloor {
        g.world.thinkers[thing].z = g.world.thinkers[thing].floorz;
    } else if g.world.thinkers[thing].z + g.world.thinkers[thing].height
        > g.world.thinkers[thing].ceilingz
    {
        g.world.thinkers[thing].z =
            g.world.thinkers[thing].ceilingz - g.world.thinkers[thing].height;
    }
    g.world.thinkers[thing].ceilingz - g.world.thinkers[thing].floorz
        >= g.world.thinkers[thing].height
}
/// One attempt to slide a blocked mobj along the wall it hit.
struct SlideMove {
    mo: MobjRef,
    /// Fraction of the move before the closest blocking line.
    best_frac: Fixed,
    best_line: Option<LineRef>,
    move_x: Fixed,
    move_y: Fixed,
}
impl SlideMove {
    /// Turns the rest of the move along `ld`.
    fn hit_slide_line(&mut self, g: &mut Sim, ld: LineRef) {
        if g.world.level[ld].slopetype == Slopetype::Horizontal {
            self.move_y = Fixed(0);
            return;
        }
        if g.world.level[ld].slopetype == Slopetype::Vertical {
            self.move_x = Fixed(0);
            return;
        }
        let side: i32 = g.world.level.point_on_line_side(
            g.world.thinkers[self.mo].x,
            g.world.thinkers[self.mo].y,
            ld,
        );
        let mut lineangle: Angle = point_to_angle2(
            Fixed(0),
            Fixed(0),
            g.world.level[ld].dx,
            g.world.level[ld].dy,
        );
        if side == 1 {
            lineangle = lineangle.wrapping_add(ANG180);
        }
        let moveangle: Angle = point_to_angle2(Fixed(0), Fixed(0), self.move_x, self.move_y);
        let mut deltaangle: Angle = moveangle.wrapping_sub(lineangle);
        if deltaangle > ANG180 {
            deltaangle = deltaangle.wrapping_add(ANG180);
        }
        let movelen: Fixed = aprox_distance(self.move_x, self.move_y);
        let newlen: Fixed = movelen * deltaangle.cos();
        self.move_x = newlen * lineangle.cos();
        self.move_y = newlen * lineangle.sin();
    }
    /// Records the closest line that blocks the move.
    fn traverse(&mut self, g: &mut Sim, in_0: Intercept) -> bool {
        let InterceptTarget::Line(li) = in_0.target else {
            panic!("PTR_SlideTraverse: not a line?");
        };
        if !g.world.level[li].flags.intersects(LineFlags::TWOSIDED) {
            if g.world.level.point_on_line_side(
                g.world.thinkers[self.mo].x,
                g.world.thinkers[self.mo].y,
                li,
            ) != 0
            {
                return true;
            }
        } else {
            let open = g.world.level.line_opening(&mut g.world.traversal, li);
            if (open.range >= g.world.thinkers[self.mo].height)
                && (open.top - g.world.thinkers[self.mo].z >= g.world.thinkers[self.mo].height)
                && (open.bottom - g.world.thinkers[self.mo].z <= 24 * FRACUNIT)
            {
                return true;
            }
        }
        if in_0.frac < self.best_frac {
            self.best_frac = in_0.frac;
            self.best_line = Some(li);
        }
        false
    }
}
pub fn slide_move(g: &mut Sim, mo: MobjRef) {
    let mut slide = SlideMove {
        mo,
        best_frac: Fixed(0),
        best_line: None,
        move_x: Fixed(0),
        move_y: Fixed(0),
    };
    let mut hitcount: i32 = 0;
    loop {
        let traily: Fixed;
        let trailx: Fixed;
        let leady: Fixed;
        let leadx: Fixed;
        hitcount += 1;
        if hitcount == 3 {
            break;
        }
        if g.world.thinkers[mo].momx > Fixed(0) {
            leadx = g.world.thinkers[mo].x + g.world.thinkers[mo].radius;
            trailx = g.world.thinkers[mo].x - g.world.thinkers[mo].radius;
        } else {
            leadx = g.world.thinkers[mo].x - g.world.thinkers[mo].radius;
            trailx = g.world.thinkers[mo].x + g.world.thinkers[mo].radius;
        }
        if g.world.thinkers[mo].momy > Fixed(0) {
            leady = g.world.thinkers[mo].y + g.world.thinkers[mo].radius;
            traily = g.world.thinkers[mo].y - g.world.thinkers[mo].radius;
        } else {
            leady = g.world.thinkers[mo].y - g.world.thinkers[mo].radius;
            traily = g.world.thinkers[mo].y + g.world.thinkers[mo].radius;
        }
        slide.best_frac = FRACUNIT + Fixed(1);
        slide.best_line = None;
        path_traverse(
            g,
            leadx,
            leady,
            leadx + g.world.thinkers[mo].momx,
            leady + g.world.thinkers[mo].momy,
            PathFlags::ADDLINES,
            |g, ic| slide.traverse(g, ic),
        );
        path_traverse(
            g,
            trailx,
            leady,
            trailx + g.world.thinkers[mo].momx,
            leady + g.world.thinkers[mo].momy,
            PathFlags::ADDLINES,
            |g, ic| slide.traverse(g, ic),
        );
        path_traverse(
            g,
            leadx,
            traily,
            leadx + g.world.thinkers[mo].momx,
            traily + g.world.thinkers[mo].momy,
            PathFlags::ADDLINES,
            |g, ic| slide.traverse(g, ic),
        );
        let Some(line) = slide.best_line else {
            break;
        };
        slide.best_frac -= Fixed(0x800_i32);
        if slide.best_frac > Fixed(0) {
            let newx: Fixed = g.world.thinkers[mo].momx * slide.best_frac;
            let newy: Fixed = g.world.thinkers[mo].momy * slide.best_frac;
            if !try_move(
                g,
                mo,
                g.world.thinkers[mo].x + newx,
                g.world.thinkers[mo].y + newy,
            )
            .moved
            {
                break;
            }
        }
        slide.best_frac = FRACUNIT - (slide.best_frac + Fixed(0x800_i32));
        if slide.best_frac > FRACUNIT {
            slide.best_frac = FRACUNIT;
        }
        if slide.best_frac <= Fixed(0) {
            return;
        }
        slide.move_x = g.world.thinkers[mo].momx * slide.best_frac;
        slide.move_y = g.world.thinkers[mo].momy * slide.best_frac;
        slide.hit_slide_line(g, line);
        g.world.thinkers[mo].momx = slide.move_x;
        g.world.thinkers[mo].momy = slide.move_y;
        let (new_x, new_y) = (
            g.world.thinkers[mo].x + slide.move_x,
            g.world.thinkers[mo].y + slide.move_y,
        );
        if !try_move(g, mo, new_x, new_y).moved {
            continue;
        }
        return;
    }
    if !try_move(
        g,
        mo,
        g.world.thinkers[mo].x,
        g.world.thinkers[mo].y + g.world.thinkers[mo].momy,
    )
    .moved
    {
        try_move(
            g,
            mo,
            g.world.thinkers[mo].x + g.world.thinkers[mo].momx,
            g.world.thinkers[mo].y,
        );
    }
}
/// What an autoaim found: the thing and the slope to it (no thing and 0 if nothing is in reach).
#[derive(Copy, Clone)]
pub struct AimTarget {
    pub target: MobjRef,
    pub slope: Fixed,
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
    fn traverse(&mut self, g: &mut Sim, in_0: Intercept) -> bool {
        let th = match in_0.target {
            InterceptTarget::Thing(th) => th,
            InterceptTarget::Line(li) => {
                if !g.world.level[li].flags.intersects(LineFlags::TWOSIDED) {
                    return false;
                }
                let open = g.world.level.line_opening(&mut g.world.traversal, li);
                if open.bottom >= open.top {
                    return false;
                }
                let dist = self.range * in_0.frac;
                let line = &g.world.level[li];
                let sectors = line
                    .backsector
                    .map(|back| (&g.world.level[line.frontsector], &g.world.level[back]));
                if sectors.is_none_or(|(front, back)| front.floorheight != back.floorheight) {
                    self.bottom_slope = self.bottom_slope.max((open.bottom - self.z) / dist);
                }
                if sectors.is_none_or(|(front, back)| front.ceilingheight != back.ceilingheight) {
                    self.top_slope = self.top_slope.min((open.top - self.z) / dist);
                }
                return self.top_slope > self.bottom_slope;
            }
        };
        if th == self.shooter {
            return true;
        }
        let thing = &g.world.thinkers[th];
        if !thing.flags.intersects(MobjFlags::SHOOTABLE) {
            return true;
        }
        let dist = self.range * in_0.frac;
        let thing_top = (thing.z + thing.height - self.z) / dist;
        if thing_top < self.bottom_slope {
            return true;
        }
        let thing_bottom = (thing.z - self.z) / dist;
        if thing_bottom > self.top_slope {
            return true;
        }
        self.found = AimTarget {
            target: th,
            slope: (thing_top.min(self.top_slope) + thing_bottom.max(self.bottom_slope)) / 2,
        };
        false
    }
}

/// A hitscan attack in progress.
struct Shot {
    shooter: MobjRef,
    z: Fixed,
    range: Fixed,
    slope: Fixed,
    damage: i32,
}
impl Shot {
    /// Point on the shot's path at `frac` of its range.
    fn point(&self, g: &Sim, frac: Fixed) -> (Fixed, Fixed, Fixed) {
        let trace = g.world.traversal.trace;
        (
            trace.x + (trace.dx * frac),
            trace.y + (trace.dy * frac),
            self.z + (self.slope * (frac * self.range)),
        )
    }

    /// Whether the shot hits the edge of line `li`, `frac` along it.
    fn blocked_by(&self, g: &mut Sim, li: LineRef, frac: Fixed) -> bool {
        let open = g.world.level.line_opening(&mut g.world.traversal, li);
        let dist = self.range * frac;
        let line = &g.world.level[li];
        let sectors = line
            .backsector
            .map(|back| (&g.world.level[line.frontsector], &g.world.level[back]));
        sectors.is_none_or(|(front, back)| front.floorheight != back.floorheight)
            && (open.bottom - self.z) / dist > self.slope
            || sectors.is_none_or(|(front, back)| front.ceilingheight != back.ceilingheight)
                && (open.top - self.z) / dist < self.slope
    }

    /// False once the shot has hit a wall or a thing.
    fn traverse(&mut self, g: &mut Sim, in_0: Intercept) -> bool {
        let th = match in_0.target {
            InterceptTarget::Thing(th) => th,
            InterceptTarget::Line(li) => {
                if g.world.level[li].special != LineSpecial::NONE {
                    shoot_special_line(g, self.shooter, li);
                }
                if g.world.level[li].flags.intersects(LineFlags::TWOSIDED)
                    && !self.blocked_by(g, li, in_0.frac)
                {
                    return true;
                }
                let frac = in_0.frac - ((Fixed(4) * FRACUNIT.0) / self.range);
                let (x, y, z) = self.point(g, frac);
                let line = &g.world.level[li];
                let front = &g.world.level[line.frontsector];
                if front.ceilingpic == g.sky.skyflatnum {
                    // no puffs on the sky
                    if z > front.ceilingheight {
                        return false;
                    }
                    if line
                        .backsector
                        .is_some_and(|back| g.world.level[back].ceilingpic == g.sky.skyflatnum)
                    {
                        return false;
                    }
                }
                spawn_puff(g, x, y, z);
                return false;
            }
        };
        if th == self.shooter {
            return true;
        }
        let thing = &g.world.thinkers[th];
        if !thing.flags.intersects(MobjFlags::SHOOTABLE) {
            return true;
        }
        let dist = self.range * in_0.frac;
        if (thing.z + thing.height - self.z) / dist < self.slope {
            return true;
        }
        if (thing.z - self.z) / dist > self.slope {
            return true;
        }
        let bleeds = !thing.flags.intersects(MobjFlags::NOBLOOD);
        let frac = in_0.frac - ((Fixed(10) * FRACUNIT.0) / self.range);
        let (x, y, z) = self.point(g, frac);
        if bleeds {
            spawn_blood(g, x, y, z, self.damage);
        } else {
            spawn_puff(g, x, y, z);
        }
        if self.damage != 0 {
            damage_mobj(g, th, self.shooter, self.shooter, self.damage);
        }
        false
    }
}

/// Finds what an attack from `t1` in direction `angle` would autoaim at.
#[allow(deprecated)]
pub fn aim_line_attack(g: &mut Sim, t1: MobjRef, angle: Angle, distance: Fixed) -> AimTarget {
    let t1 = subst_null_mobj(g, t1);
    let mo = &g.world.thinkers[t1];
    let (x, y) = (mo.x, mo.y);
    let mut aim = Aim {
        shooter: t1,
        z: mo.z + Fixed(mo.height >> 1) + 8 * FRACUNIT,
        range: distance,
        top_slope: 100 * FRACUNIT / 160,
        bottom_slope: -100 * FRACUNIT / 160,
        found: AimTarget {
            target: MobjRef::NONE,
            slope: Fixed(0),
        },
    };
    let x2 = x + (distance >> FRACBITS) * angle.cos();
    let y2 = y + (distance >> FRACBITS) * angle.sin();
    g.world.movement.attackrange = distance;
    path_traverse(
        g,
        x,
        y,
        x2,
        y2,
        PathFlags::ADDLINES | PathFlags::ADDTHINGS,
        |g, ic| aim.traverse(g, ic),
    );
    if !g.world.thinkers.alive(aim.found.target) {
        aim.found.slope = Fixed(0);
    }
    aim.found
}

/// Fires a hitscan attack from `t1`; does `damage` to the first thing hit.
#[allow(deprecated)]
pub fn line_attack(
    g: &mut Sim,
    t1: MobjRef,
    angle: Angle,
    distance: Fixed,
    slope: Fixed,
    damage: i32,
) {
    let mo = &g.world.thinkers[t1];
    let (x, y) = (mo.x, mo.y);
    let mut shot = Shot {
        shooter: t1,
        z: mo.z + Fixed(mo.height >> 1) + 8 * FRACUNIT,
        range: distance,
        slope,
        damage,
    };
    let x2 = x + (distance >> FRACBITS) * angle.cos();
    let y2 = y + (distance >> FRACBITS) * angle.sin();
    g.world.movement.attackrange = distance;
    path_traverse(
        g,
        x,
        y,
        x2,
        y2,
        PathFlags::ADDLINES | PathFlags::ADDTHINGS,
        |g, ic| shot.traverse(g, ic),
    );
}
fn use_traverse(g: &mut Sim, usething: MobjRef, in_0: Intercept) -> bool {
    let InterceptTarget::Line(line) = in_0.target else {
        unreachable!("only lines are asked for");
    };
    if g.world.level[line].special == LineSpecial::NONE {
        let open = g.world.level.line_opening(&mut g.world.traversal, line);
        if open.range <= Fixed(0) {
            s_start_sound(g, SoundOrigin::mobj(usething), SFX_NOWAY);
            return false;
        }
        return true;
    }
    let mut side: i32 = 0;
    if g.world.level.point_on_line_side(
        g.world.thinkers[usething].x,
        g.world.thinkers[usething].y,
        line,
    ) == 1
    {
        side = 1;
    }
    use_special_line(g, usething, line, side);
    false
}
pub fn use_lines(g: &mut Sim, player: PlayerRef) {
    let usething = g.world.roster[player].mo;
    let angle: Angle = g.world.player_mobj(player).angle;
    let x1: Fixed = g.world.player_mobj(player).x;
    let y1: Fixed = g.world.player_mobj(player).y;
    let x2: Fixed = x1 + (USERANGE >> FRACBITS) * angle.cos();
    let y2: Fixed = y1 + (USERANGE >> FRACBITS) * angle.sin();
    path_traverse(g, x1, y1, x2, y2, PathFlags::ADDLINES, |g, ic| {
        use_traverse(g, usething, ic)
    });
}
/// Damages `thing` if the explosion at `spot` reaches it.
fn radius_attack_thing(
    g: &mut Sim,
    thing: MobjRef,
    spot: MobjRef,
    source: MobjRef,
    damage: i32,
) -> bool {
    if !g.world.thinkers[thing]
        .flags
        .intersects(MobjFlags::SHOOTABLE)
    {
        return true;
    }
    if g.world.thinkers[thing].type_0 == MobjKind::Cyborg
        || g.world.thinkers[thing].type_0 == MobjKind::Spider
    {
        return true;
    }
    let dx: Fixed = (g.world.thinkers[thing].x - g.world.thinkers[spot].x).wrapping_abs();
    let dy: Fixed = (g.world.thinkers[thing].y - g.world.thinkers[spot].y).wrapping_abs();
    let mut dist: Fixed = if dx > dy { dx } else { dy };
    dist = Fixed((dist - g.world.thinkers[thing].radius) >> FRACBITS);
    if dist < Fixed(0) {
        dist = Fixed(0);
    }
    if dist >= Fixed(damage) {
        return true;
    }
    if check_sight(g, thing, spot) {
        damage_mobj(g, thing, spot, source, damage - dist.0);
    }
    true
}
pub fn radius_attack(g: &mut Sim, spot: MobjRef, source: MobjRef, damage: i32) {
    let dist: Fixed = Fixed((damage + 32 * FRACUNIT.0) << FRACBITS);
    let yh: i32 = (g.world.thinkers[spot].y + dist - g.world.level.bmaporgy) >> MAPBLOCKSHIFT;
    let yl: i32 = (g.world.thinkers[spot].y - dist - g.world.level.bmaporgy) >> MAPBLOCKSHIFT;
    let xh: i32 = (g.world.thinkers[spot].x + dist - g.world.level.bmaporgx) >> MAPBLOCKSHIFT;
    let xl: i32 = (g.world.thinkers[spot].x - dist - g.world.level.bmaporgx) >> MAPBLOCKSHIFT;
    for y in yl..=yh {
        for x in xl..=xh {
            block_things_iterator(g, x, y, |g, thing| {
                radius_attack_thing(g, thing, spot, source, damage)
            });
        }
    }
}
pub fn visit_change_sector(g: &mut Sim, thing: MobjRef) -> bool {
    if thing_height_clip(g, thing) {
        return true;
    }
    if g.world.thinkers[thing].health <= 0 {
        set_mobj_state(g, thing, S_GIBS);
        g.world.thinkers[thing].flags.remove(MobjFlags::SOLID);
        g.world.thinkers[thing].height = Fixed(0);
        g.world.thinkers[thing].radius = Fixed(0);
        return true;
    }
    if g.world.thinkers[thing].flags.intersects(MobjFlags::DROPPED) {
        remove_mobj(g, thing);
        return true;
    }
    if !g.world.thinkers[thing]
        .flags
        .intersects(MobjFlags::SHOOTABLE)
    {
        return true;
    }
    g.world.movement.nofit = true;
    if g.world.movement.crushchange && g.world.thinkers.leveltime & 3 == 0 {
        damage_mobj(g, thing, MobjRef::NONE, MobjRef::NONE, 10);
        let mo: MobjRef = spawn_mobj(
            g,
            g.world.thinkers[thing].x,
            g.world.thinkers[thing].y,
            g.world.thinkers[thing].z + g.world.thinkers[thing].height / 2,
            MobjKind::Blood,
        );
        g.world.thinkers[mo].momx = Fixed((p_random(g) - p_random(g)) << 12);
        g.world.thinkers[mo].momy = Fixed((p_random(g) - p_random(g)) << 12);
    }
    true
}
pub fn p_change_sector(g: &mut Sim, sector: SectorRef, crunch: bool) -> bool {
    g.world.movement.nofit = false;
    g.world.movement.crushchange = crunch;
    for x in g.world.level[sector].blockbox[BOXLEFT]..=g.world.level[sector].blockbox[BOXRIGHT] {
        for y in g.world.level[sector].blockbox[BOXBOTTOM]..=g.world.level[sector].blockbox[BOXTOP]
        {
            block_things_iterator(g, x, y, visit_change_sector);
        }
    }
    g.world.movement.nofit
}
#[allow(deprecated)]
fn spechit_overrun(g: &mut Sim, clip: &mut Clip, ld: LineRef) {
    if g.world.movement.baseaddr == 0_u32 {
        g.world.movement.baseaddr = DEFAULT_SPECHIT_MAGIC as u32;
    }
    let addr: u32 = (g.world.movement.baseaddr as i64 + ld.0 as i64 * 0x3e) as u32;
    match clip.spechit.len() {
        count @ 9..=12 => {
            clip.bbox[count - 9] = Fixed((addr) as i32);
        }
        13 => {
            g.world.movement.crushchange = (addr) != 0;
        }
        14 => {
            g.world.movement.nofit = (addr) != 0;
        }
        count => {
            host_eprintln!(
                g,
                "SpechitOverrun: Warning: unable to emulatean overrun where numspechit={}",
                count
            );
        }
    };
}

pub struct Movement {
    #[deprecated(
        note = "C compatibility: emulates the address vanilla wrote to on a spechit overrun"
    )]
    pub baseaddr: u32,
    /// Range of the last attack.
    #[deprecated(
        note = "C compatibility: A_Tracer's smoke puffs depend on the range of whatever attacked last"
    )]
    pub attackrange: Fixed,
    /// Teleports so far; `try_move` stops crossing lines after one.
    pub teleports: u32,
    pub crushchange: bool,
    pub nofit: bool,
}
impl Movement {
    #[allow(deprecated)]
    pub const fn new() -> Self {
        Self {
            baseaddr: 0_u32,
            attackrange: Fixed(0),
            teleports: 0,
            crushchange: false,
            nofit: false,
        }
    }
}

pub const SFX_NOWAY: SfxId = 81;
pub const DEH_DEFAULT_SPECIES_INFIGHTING: i32 = 0;
pub const DEH_SPECIES_INFIGHTING: i32 = DEH_DEFAULT_SPECIES_INFIGHTING;
pub const USERANGE: Fixed = Fixed::from_int(64);
pub const MAXSPECIALCROSS_ORIGINAL: usize = 8;
pub const DEFAULT_SPECHIT_MAGIC: i32 = 0x1c09c98_i32;
