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
    pub ceilingline: LineRef,
    /// Special lines touched.
    pub spechit: [LineRef; 20],
    pub numspechit: i32,
}
impl Clip {
    /// The box of `thing` moved to `(x, y)`, with the heights of the sector there.
    fn new(g: &mut Sim, thing: MobjRef, x: Fixed, y: Fixed) -> Clip {
        let mo = g.world.thinkers.mobj(thing);
        let (flags, radius) = (mo.flags, mo.radius);
        let mut bbox = [Fixed(0); 4];
        bbox[BOXTOP] = y + radius;
        bbox[BOXBOTTOM] = y - radius;
        bbox[BOXRIGHT] = x + radius;
        bbox[BOXLEFT] = x - radius;
        let subsector: SubsectorRef = g.world.level.point_in_subsector(x, y);
        let sector = subsector.get(&g.world.level).sector.get(&g.world.level);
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
            ceilingline: LineRef::NONE,
            spechit: [LineRef::NONE; 20],
            numspechit: 0,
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
    if !g
        .world
        .thinkers
        .mobj(thing)
        .flags
        .intersects(MobjFlags::SHOOTABLE)
    {
        return true;
    }
    let blockdist: Fixed =
        g.world.thinkers.mobj(thing).radius + g.world.thinkers.mobj(clip.thing).radius;
    if (g.world.thinkers.mobj(thing).x - clip.x).wrapping_abs() >= blockdist
        || (g.world.thinkers.mobj(thing).y - clip.y).wrapping_abs() >= blockdist
    {
        return true;
    }
    if thing == clip.thing {
        return true;
    }
    if g.world.thinkers.mobj(clip.thing).player.is_none() && g.rules.gamemap != 30 {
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
    unset_thing_position(g, thing);
    g.world.thinkers.mobj_mut(thing).floorz = clip.floorz;
    g.world.thinkers.mobj_mut(thing).ceilingz = clip.ceilingz;
    g.world.thinkers.mobj_mut(thing).x = x;
    g.world.thinkers.mobj_mut(thing).y = y;
    set_thing_position(g, thing);
    true
}
fn check_line(g: &mut Sim, clip: &mut Clip, ld: LineRef) -> bool {
    if clip.bbox[BOXRIGHT] <= ld.get(&g.world.level).bbox[BOXLEFT]
        || clip.bbox[BOXLEFT] >= ld.get(&g.world.level).bbox[BOXRIGHT]
        || clip.bbox[BOXTOP] <= ld.get(&g.world.level).bbox[BOXBOTTOM]
        || clip.bbox[BOXBOTTOM] >= ld.get(&g.world.level).bbox[BOXTOP]
    {
        return true;
    }
    if g.world.level.box_on_line_side(&clip.bbox, ld) != -1 {
        return true;
    }
    if ld.get(&g.world.level).backsector.is_none() {
        return false;
    }
    if !g
        .world
        .thinkers
        .mobj(clip.thing)
        .flags
        .intersects(MobjFlags::MISSILE)
    {
        if ld.get(&g.world.level).flags.intersects(LineFlags::BLOCKING) {
            return false;
        }
        if g.world.thinkers.mobj(clip.thing).player.is_none()
            && ld
                .get(&g.world.level)
                .flags
                .intersects(LineFlags::BLOCKMONSTERS)
        {
            return false;
        }
    }
    let open = g.world.level.line_opening(&mut g.world.traversal, ld);
    if open.top < clip.ceilingz {
        clip.ceilingz = open.top;
        clip.ceilingline = ld;
    }
    if open.bottom > clip.floorz {
        clip.floorz = open.bottom;
    }
    if open.lowfloor < clip.dropoffz {
        clip.dropoffz = open.lowfloor;
    }
    if ld.get(&g.world.level).special != LineSpecial::NONE {
        clip.spechit[clip.numspechit as usize] = ld;
        clip.numspechit += 1;
        if clip.numspechit > MAXSPECIALCROSS_ORIGINAL {
            spechit_overrun(g, clip, ld);
        }
    }
    true
}
fn check_thing(g: &mut Sim, clip: &Clip, thing: MobjRef) -> bool {
    let damage: i32;
    if !g
        .world
        .thinkers
        .mobj(thing)
        .flags
        .intersects(MobjFlags::SOLID | MobjFlags::SPECIAL | MobjFlags::SHOOTABLE)
    {
        return true;
    }
    let blockdist: Fixed =
        g.world.thinkers.mobj(thing).radius + g.world.thinkers.mobj(clip.thing).radius;
    if (g.world.thinkers.mobj(thing).x - clip.x).wrapping_abs() >= blockdist
        || (g.world.thinkers.mobj(thing).y - clip.y).wrapping_abs() >= blockdist
    {
        return true;
    }
    if thing == clip.thing {
        return true;
    }
    if g.world
        .thinkers
        .mobj(clip.thing)
        .flags
        .intersects(MobjFlags::SKULLFLY)
    {
        damage = (p_random(g) % 8 + 1) * g.world.thinkers.mobj(clip.thing).info.get(g.info).damage;
        damage_mobj(g, thing, clip.thing, clip.thing, damage);
        g.world
            .thinkers
            .mobj_mut(clip.thing)
            .flags
            .remove(MobjFlags::SKULLFLY);
        g.world.thinkers.mobj_mut(clip.thing).momz = Fixed(0);
        g.world.thinkers.mobj_mut(clip.thing).momy = g.world.thinkers.mobj(clip.thing).momz;
        g.world.thinkers.mobj_mut(clip.thing).momx = g.world.thinkers.mobj(clip.thing).momy;
        set_mobj_state(
            g,
            clip.thing,
            g.world
                .thinkers
                .mobj(clip.thing)
                .info
                .get(g.info)
                .spawnstate,
        );
        return false;
    }
    if g.world
        .thinkers
        .mobj(clip.thing)
        .flags
        .intersects(MobjFlags::MISSILE)
    {
        if g.world.thinkers.mobj(clip.thing).z
            > g.world.thinkers.mobj(thing).z + g.world.thinkers.mobj(thing).height
        {
            return true;
        }
        if g.world.thinkers.mobj(clip.thing).z + g.world.thinkers.mobj(clip.thing).height
            < g.world.thinkers.mobj(thing).z
        {
            return true;
        }
        if !!g
            .world
            .thinkers
            .alive(g.world.thinkers.mobj(clip.thing).target)
            && (g
                .world
                .thinkers
                .mobj(g.world.thinkers.mobj(clip.thing).target)
                .type_0
                == g.world.thinkers.mobj(thing).type_0
                || g.world
                    .thinkers
                    .mobj(g.world.thinkers.mobj(clip.thing).target)
                    .type_0
                    == MobjKind::Knight
                    && g.world.thinkers.mobj(thing).type_0 == MobjKind::Bruiser
                || g.world
                    .thinkers
                    .mobj(g.world.thinkers.mobj(clip.thing).target)
                    .type_0
                    == MobjKind::Bruiser
                    && g.world.thinkers.mobj(thing).type_0 == MobjKind::Knight)
        {
            if thing == g.world.thinkers.mobj(clip.thing).target {
                return true;
            }
            if g.world.thinkers.mobj(thing).type_0 != MobjKind::Player
                && DEH_SPECIES_INFIGHTING == 0
            {
                return false;
            }
        }
        if !g
            .world
            .thinkers
            .mobj(thing)
            .flags
            .intersects(MobjFlags::SHOOTABLE)
        {
            return !g
                .world
                .thinkers
                .mobj(thing)
                .flags
                .intersects(MobjFlags::SOLID);
        }
        damage = (p_random(g) % 8 + 1) * g.world.thinkers.mobj(clip.thing).info.get(g.info).damage;
        damage_mobj(
            g,
            thing,
            clip.thing,
            g.world.thinkers.mobj(clip.thing).target,
            damage,
        );
        return false;
    }
    if g.world
        .thinkers
        .mobj(thing)
        .flags
        .intersects(MobjFlags::SPECIAL)
    {
        let solid: bool = g
            .world
            .thinkers
            .mobj(thing)
            .flags
            .intersects(MobjFlags::SOLID);
        if clip.flags.intersects(MobjFlags::PICKUP) {
            touch_special_thing(g, thing, clip.thing);
        }
        return !solid;
    }
    !g.world
        .thinkers
        .mobj(thing)
        .flags
        .intersects(MobjFlags::SOLID)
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
    if !g
        .world
        .thinkers
        .mobj(thing)
        .flags
        .intersects(MobjFlags::NOCLIP)
    {
        if clip.ceilingz - clip.floorz < g.world.thinkers.mobj(thing).height {
            stop!(false);
        }
        floatok = true;
        if !g
            .world
            .thinkers
            .mobj(thing)
            .flags
            .intersects(MobjFlags::TELEPORT)
            && clip.ceilingz - g.world.thinkers.mobj(thing).z < g.world.thinkers.mobj(thing).height
        {
            stop!(false);
        }
        if !g
            .world
            .thinkers
            .mobj(thing)
            .flags
            .intersects(MobjFlags::TELEPORT)
            && clip.floorz - g.world.thinkers.mobj(thing).z > 24 * FRACUNIT
        {
            stop!(false);
        }
        if !g
            .world
            .thinkers
            .mobj(thing)
            .flags
            .intersects(MobjFlags::DROPOFF | MobjFlags::FLOAT)
            && clip.floorz - clip.dropoffz > 24 * FRACUNIT
        {
            stop!(false);
        }
    }
    unset_thing_position(g, thing);
    let oldx: Fixed = g.world.thinkers.mobj(thing).x;
    let oldy: Fixed = g.world.thinkers.mobj(thing).y;
    g.world.thinkers.mobj_mut(thing).floorz = clip.floorz;
    g.world.thinkers.mobj_mut(thing).ceilingz = clip.ceilingz;
    g.world.thinkers.mobj_mut(thing).x = x;
    g.world.thinkers.mobj_mut(thing).y = y;
    set_thing_position(g, thing);
    if !g
        .world
        .thinkers
        .mobj(thing)
        .flags
        .intersects(MobjFlags::TELEPORT | MobjFlags::NOCLIP)
    {
        let teleports = g.world.movement.teleports;
        // a teleport on the way ends the crossing
        while clip.numspechit != 0 && g.world.movement.teleports == teleports {
            clip.numspechit -= 1;
            let ld: LineRef = clip.spechit[clip.numspechit as usize];
            let side: i32 = g.world.level.point_on_line_side(
                g.world.thinkers.mobj(thing).x,
                g.world.thinkers.mobj(thing).y,
                ld,
            );
            let oldside: i32 = g.world.level.point_on_line_side(oldx, oldy, ld);
            if side != oldside && ld.get(&g.world.level).special != LineSpecial::NONE {
                cross_special_line(g, ld.0 as i32, oldside, thing);
            }
        }
    }
    stop!(true)
}
pub fn thing_height_clip(g: &mut Sim, thing: MobjRef) -> bool {
    let onfloor: bool = g.world.thinkers.mobj(thing).z == g.world.thinkers.mobj(thing).floorz;
    let (_, clip) = check_position(
        g,
        thing,
        g.world.thinkers.mobj(thing).x,
        g.world.thinkers.mobj(thing).y,
    );
    g.world.thinkers.mobj_mut(thing).floorz = clip.floorz;
    g.world.thinkers.mobj_mut(thing).ceilingz = clip.ceilingz;
    if onfloor {
        g.world.thinkers.mobj_mut(thing).z = g.world.thinkers.mobj(thing).floorz;
    } else if g.world.thinkers.mobj(thing).z + g.world.thinkers.mobj(thing).height
        > g.world.thinkers.mobj(thing).ceilingz
    {
        g.world.thinkers.mobj_mut(thing).z =
            g.world.thinkers.mobj(thing).ceilingz - g.world.thinkers.mobj(thing).height;
    }
    g.world.thinkers.mobj(thing).ceilingz - g.world.thinkers.mobj(thing).floorz
        >= g.world.thinkers.mobj(thing).height
}
/// One attempt to slide a blocked mobj along the wall it hit.
struct SlideMove {
    mo: MobjRef,
    /// Fraction of the move before the closest blocking line.
    best_frac: Fixed,
    best_line: LineRef,
    move_x: Fixed,
    move_y: Fixed,
}
impl SlideMove {
    /// Turns the rest of the move along `best_line`.
    fn hit_slide_line(&mut self, g: &mut Sim) {
        let ld = self.best_line;

        if ld.get(&g.world.level).slopetype == Slopetype::Horizontal {
            self.move_y = Fixed(0);
            return;
        }
        if ld.get(&g.world.level).slopetype == Slopetype::Vertical {
            self.move_x = Fixed(0);
            return;
        }
        let side: i32 = g.world.level.point_on_line_side(
            g.world.thinkers.mobj(self.mo).x,
            g.world.thinkers.mobj(self.mo).y,
            ld,
        );
        let mut lineangle: Angle = point_to_angle2(
            Fixed(0),
            Fixed(0),
            ld.get(&g.world.level).dx,
            ld.get(&g.world.level).dy,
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
        if !in_0.isaline {
            panic!("PTR_SlideTraverse: not a line?");
        }
        let li: LineRef = in_0.d.line;
        if !li.get(&g.world.level).flags.intersects(LineFlags::TWOSIDED) {
            if g.world.level.point_on_line_side(
                g.world.thinkers.mobj(self.mo).x,
                g.world.thinkers.mobj(self.mo).y,
                li,
            ) != 0
            {
                return true;
            }
        } else {
            let open = g.world.level.line_opening(&mut g.world.traversal, li);
            if (open.range >= g.world.thinkers.mobj(self.mo).height)
                && (open.top - g.world.thinkers.mobj(self.mo).z
                    >= g.world.thinkers.mobj(self.mo).height)
                && (open.bottom - g.world.thinkers.mobj(self.mo).z <= 24 * FRACUNIT)
            {
                return true;
            }
        }
        if in_0.frac < self.best_frac {
            self.best_frac = in_0.frac;
            self.best_line = li;
        }
        false
    }
}
pub fn slide_move(g: &mut Sim, mo: MobjRef) {
    let mut slide = SlideMove {
        mo,
        best_frac: Fixed(0),
        best_line: LineRef::NONE,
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
        if g.world.thinkers.mobj(mo).momx > Fixed(0) {
            leadx = g.world.thinkers.mobj(mo).x + g.world.thinkers.mobj(mo).radius;
            trailx = g.world.thinkers.mobj(mo).x - g.world.thinkers.mobj(mo).radius;
        } else {
            leadx = g.world.thinkers.mobj(mo).x - g.world.thinkers.mobj(mo).radius;
            trailx = g.world.thinkers.mobj(mo).x + g.world.thinkers.mobj(mo).radius;
        }
        if g.world.thinkers.mobj(mo).momy > Fixed(0) {
            leady = g.world.thinkers.mobj(mo).y + g.world.thinkers.mobj(mo).radius;
            traily = g.world.thinkers.mobj(mo).y - g.world.thinkers.mobj(mo).radius;
        } else {
            leady = g.world.thinkers.mobj(mo).y - g.world.thinkers.mobj(mo).radius;
            traily = g.world.thinkers.mobj(mo).y + g.world.thinkers.mobj(mo).radius;
        }
        slide.best_frac = FRACUNIT + Fixed(1);
        path_traverse(
            g,
            leadx,
            leady,
            leadx + g.world.thinkers.mobj(mo).momx,
            leady + g.world.thinkers.mobj(mo).momy,
            PathFlags::ADDLINES,
            |g, ic| slide.traverse(g, ic),
        );
        path_traverse(
            g,
            trailx,
            leady,
            trailx + g.world.thinkers.mobj(mo).momx,
            leady + g.world.thinkers.mobj(mo).momy,
            PathFlags::ADDLINES,
            |g, ic| slide.traverse(g, ic),
        );
        path_traverse(
            g,
            leadx,
            traily,
            leadx + g.world.thinkers.mobj(mo).momx,
            traily + g.world.thinkers.mobj(mo).momy,
            PathFlags::ADDLINES,
            |g, ic| slide.traverse(g, ic),
        );
        if slide.best_frac == FRACUNIT + Fixed(1) {
            break;
        }
        slide.best_frac -= Fixed(0x800_i32);
        if slide.best_frac > Fixed(0) {
            let newx: Fixed = g.world.thinkers.mobj(mo).momx * slide.best_frac;
            let newy: Fixed = g.world.thinkers.mobj(mo).momy * slide.best_frac;
            if !try_move(
                g,
                mo,
                g.world.thinkers.mobj(mo).x + newx,
                g.world.thinkers.mobj(mo).y + newy,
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
        slide.move_x = g.world.thinkers.mobj(mo).momx * slide.best_frac;
        slide.move_y = g.world.thinkers.mobj(mo).momy * slide.best_frac;
        slide.hit_slide_line(g);
        g.world.thinkers.mobj_mut(mo).momx = slide.move_x;
        g.world.thinkers.mobj_mut(mo).momy = slide.move_y;
        let (new_x, new_y) = (
            g.world.thinkers.mobj(mo).x + slide.move_x,
            g.world.thinkers.mobj(mo).y + slide.move_y,
        );
        if !try_move(g, mo, new_x, new_y).moved {
            continue;
        }
        return;
    }
    if !try_move(
        g,
        mo,
        g.world.thinkers.mobj(mo).x,
        g.world.thinkers.mobj(mo).y + g.world.thinkers.mobj(mo).momy,
    )
    .moved
    {
        try_move(
            g,
            mo,
            g.world.thinkers.mobj(mo).x + g.world.thinkers.mobj(mo).momx,
            g.world.thinkers.mobj(mo).y,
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
        if in_0.isaline {
            let li = in_0.d.line;
            if !li.get(&g.world.level).flags.intersects(LineFlags::TWOSIDED) {
                return false;
            }
            let open = g.world.level.line_opening(&mut g.world.traversal, li);
            if open.bottom >= open.top {
                return false;
            }
            let dist = self.range * in_0.frac;
            let line = li.get(&g.world.level);
            let sectors = (!line.backsector.is_none()).then(|| {
                (
                    line.frontsector.get(&g.world.level),
                    line.backsector.get(&g.world.level),
                )
            });
            if sectors.is_none_or(|(front, back)| front.floorheight != back.floorheight) {
                self.bottom_slope = self.bottom_slope.max((open.bottom - self.z) / dist);
            }
            if sectors.is_none_or(|(front, back)| front.ceilingheight != back.ceilingheight) {
                self.top_slope = self.top_slope.min((open.top - self.z) / dist);
            }
            return self.top_slope > self.bottom_slope;
        }
        let th = in_0.d.thing;
        if th == self.shooter {
            return true;
        }
        let thing = g.world.thinkers.mobj(th);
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
        let line = li.get(&g.world.level);
        let sectors = (!line.backsector.is_none()).then(|| {
            (
                line.frontsector.get(&g.world.level),
                line.backsector.get(&g.world.level),
            )
        });
        sectors.is_none_or(|(front, back)| front.floorheight != back.floorheight)
            && (open.bottom - self.z) / dist > self.slope
            || sectors.is_none_or(|(front, back)| front.ceilingheight != back.ceilingheight)
                && (open.top - self.z) / dist < self.slope
    }

    /// False once the shot has hit a wall or a thing.
    fn traverse(&mut self, g: &mut Sim, in_0: Intercept) -> bool {
        if in_0.isaline {
            let li = in_0.d.line;
            if li.get(&g.world.level).special != LineSpecial::NONE {
                shoot_special_line(g, self.shooter, li);
            }
            if li.get(&g.world.level).flags.intersects(LineFlags::TWOSIDED)
                && !self.blocked_by(g, li, in_0.frac)
            {
                return true;
            }
            let frac = in_0.frac - ((Fixed(4) * FRACUNIT.0) / self.range);
            let (x, y, z) = self.point(g, frac);
            let line = li.get(&g.world.level);
            let front = line.frontsector.get(&g.world.level);
            if front.ceilingpic == g.sky.skyflatnum {
                // no puffs on the sky
                if z > front.ceilingheight {
                    return false;
                }
                if !line.backsector.is_none()
                    && line.backsector.get(&g.world.level).ceilingpic == g.sky.skyflatnum
                {
                    return false;
                }
            }
            spawn_puff(g, x, y, z);
            return false;
        }
        let th = in_0.d.thing;
        if th == self.shooter {
            return true;
        }
        let thing = g.world.thinkers.mobj(th);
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
    let mo = g.world.thinkers.mobj(t1);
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
    let mo = g.world.thinkers.mobj(t1);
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
    if in_0.d.line.get(&g.world.level).special == LineSpecial::NONE {
        let open = g
            .world
            .level
            .line_opening(&mut g.world.traversal, in_0.d.line);
        if open.range <= Fixed(0) {
            s_start_sound(g, SoundOrigin::mobj(usething), SFX_NOWAY);
            return false;
        }
        return true;
    }
    let mut side: i32 = 0;
    if g.world.level.point_on_line_side(
        g.world.thinkers.mobj(usething).x,
        g.world.thinkers.mobj(usething).y,
        in_0.d.line,
    ) == 1
    {
        side = 1;
    }
    use_special_line(g, usething, in_0.d.line, side);
    false
}
pub fn use_lines(g: &mut Sim, player: PlayerRef) {
    let usething = player.get(&g.world.roster).mo;
    let angle: Angle = g.world.thinkers.mobj(player.get(&g.world.roster).mo).angle;
    let x1: Fixed = g.world.thinkers.mobj(player.get(&g.world.roster).mo).x;
    let y1: Fixed = g.world.thinkers.mobj(player.get(&g.world.roster).mo).y;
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
    if !g
        .world
        .thinkers
        .mobj(thing)
        .flags
        .intersects(MobjFlags::SHOOTABLE)
    {
        return true;
    }
    if g.world.thinkers.mobj(thing).type_0 == MobjKind::Cyborg
        || g.world.thinkers.mobj(thing).type_0 == MobjKind::Spider
    {
        return true;
    }
    let dx: Fixed = (g.world.thinkers.mobj(thing).x - g.world.thinkers.mobj(spot).x).wrapping_abs();
    let dy: Fixed = (g.world.thinkers.mobj(thing).y - g.world.thinkers.mobj(spot).y).wrapping_abs();
    let mut dist: Fixed = if dx > dy { dx } else { dy };
    dist = Fixed((dist - g.world.thinkers.mobj(thing).radius) >> FRACBITS);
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
    let yh: i32 = (g.world.thinkers.mobj(spot).y + dist - g.world.level.bmaporgy) >> MAPBLOCKSHIFT;
    let yl: i32 = (g.world.thinkers.mobj(spot).y - dist - g.world.level.bmaporgy) >> MAPBLOCKSHIFT;
    let xh: i32 = (g.world.thinkers.mobj(spot).x + dist - g.world.level.bmaporgx) >> MAPBLOCKSHIFT;
    let xl: i32 = (g.world.thinkers.mobj(spot).x - dist - g.world.level.bmaporgx) >> MAPBLOCKSHIFT;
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
    if g.world.thinkers.mobj(thing).health <= 0 {
        set_mobj_state(g, thing, S_GIBS);
        g.world
            .thinkers
            .mobj_mut(thing)
            .flags
            .remove(MobjFlags::SOLID);
        g.world.thinkers.mobj_mut(thing).height = Fixed(0);
        g.world.thinkers.mobj_mut(thing).radius = Fixed(0);
        return true;
    }
    if g.world
        .thinkers
        .mobj(thing)
        .flags
        .intersects(MobjFlags::DROPPED)
    {
        remove_mobj(g, thing);
        return true;
    }
    if !g
        .world
        .thinkers
        .mobj(thing)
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
            g.world.thinkers.mobj(thing).x,
            g.world.thinkers.mobj(thing).y,
            g.world.thinkers.mobj(thing).z + g.world.thinkers.mobj(thing).height / 2,
            MobjKind::Blood,
        );
        g.world.thinkers.mobj_mut(mo).momx = Fixed((p_random(g) - p_random(g)) << 12);
        g.world.thinkers.mobj_mut(mo).momy = Fixed((p_random(g) - p_random(g)) << 12);
    }
    true
}
pub fn p_change_sector(g: &mut Sim, sector: SectorRef, crunch: bool) -> bool {
    g.world.movement.nofit = false;
    g.world.movement.crushchange = crunch;
    for x in
        sector.get(&g.world.level).blockbox[BOXLEFT]..=sector.get(&g.world.level).blockbox[BOXRIGHT]
    {
        for y in sector.get(&g.world.level).blockbox[BOXBOTTOM]
            ..=sector.get(&g.world.level).blockbox[BOXTOP]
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
    match clip.numspechit {
        9..=12 => {
            clip.bbox[(clip.numspechit - 9) as usize] = Fixed((addr) as i32);
        }
        13 => {
            g.world.movement.crushchange = (addr) != 0;
        }
        14 => {
            g.world.movement.nofit = (addr) != 0;
        }
        _ => {
            host_eprintln!(
                g,
                "SpechitOverrun: Warning: unable to emulatean overrun where numspechit={}",
                clip.numspechit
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
pub const MAXSPECIALCROSS_ORIGINAL: i32 = 8;
pub const DEFAULT_SPECHIT_MAGIC: i32 = 0x1c09c98_i32;
