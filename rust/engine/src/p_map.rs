//! Movement clipping, collision, line attacks and radius damage (C: p_map.c).
use crate::i_system::I_Error;
use crate::m_random::P_Random;
use crate::p_inter::{P_DamageMobj, P_TouchSpecialThing};
use crate::p_maputl::{
    P_AproxDistance, P_BlockLinesIterator, P_BlockThingsIterator, P_BoxOnLineSide, P_LineOpening,
    P_PathTraverse, P_PointOnLineSide, P_SetThingPosition, P_UnsetThingPosition,
};
use crate::p_mobj::{
    P_RemoveMobj, P_SetMobjState, P_SpawnBlood, P_SpawnMobj, P_SpawnPuff, P_SubstNullMobj,
};
use crate::types::LineRef;
use crate::types::MobjRef;
use crate::types::SubsectorRef;
use crate::types::*;

use crate::game::GameState;
use crate::p_sight::P_CheckSight;
use crate::p_spec::{P_CrossSpecialLine, P_ShootSpecialLine};
use crate::p_switch::P_UseSpecialLine;
use crate::r_main::{R_PointInSubsector, R_PointToAngle2};
use crate::s_sound::{S_StartSound, SoundOrigin};
/// A position check: the box tested, and what was found there.
pub struct Clip {
    thing: MobjRef,
    flags: i32,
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
    fn new(g: &mut GameState, thing: MobjRef, x: Fixed, y: Fixed) -> Clip {
        let mo = g.world.thinkers.mobj(thing);
        let (flags, radius) = (mo.flags, mo.radius);
        let mut bbox = [Fixed(0); 4];
        bbox[BOXTOP] = y + radius;
        bbox[BOXBOTTOM] = y - radius;
        bbox[BOXRIGHT] = x + radius;
        bbox[BOXLEFT] = x - radius;
        let subsector: SubsectorRef = R_PointInSubsector(&g.world.level, x, y);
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

/// The outcome of `P_TryMove`.
pub struct Move {
    pub moved: bool,
    /// The thing would fit there at another height.
    pub floatok: bool,
    pub clip: Clip,
}

fn stomp_thing(g: &mut GameState, clip: &Clip, thing: MobjRef) -> bool {
    if g.world.thinkers.mobj(thing).flags & MF_SHOOTABLE == 0 {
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
    if g.world.thinkers.mobj(clip.thing).player.is_none() && g.g_game.gamemap != 30 {
        return false;
    }
    {
        let __a1 = clip.thing;
        let __a2 = clip.thing;
        P_DamageMobj(g, thing, __a1, __a2, 10000);
    };
    true
}
pub fn P_TeleportMove(g: &mut GameState, thing: MobjRef, x: Fixed, y: Fixed) -> bool {
    let mut bx: i32;
    let mut by: i32;

    let clip = Clip::new(g, thing, x, y);
    g.world.movement.teleports += 1;
    let xl: i32 = (clip.bbox[BOXLEFT] - g.world.level.bmaporgx - 32 * FRACUNIT) >> MAPBLOCKSHIFT;
    let xh: i32 = (clip.bbox[BOXRIGHT] - g.world.level.bmaporgx + 32 * FRACUNIT) >> MAPBLOCKSHIFT;
    let yl: i32 = (clip.bbox[BOXBOTTOM] - g.world.level.bmaporgy - 32 * FRACUNIT) >> MAPBLOCKSHIFT;
    let yh: i32 = (clip.bbox[BOXTOP] - g.world.level.bmaporgy + 32 * FRACUNIT) >> MAPBLOCKSHIFT;
    bx = xl;
    while bx <= xh {
        by = yl;
        while by <= yh {
            if !P_BlockThingsIterator(g, bx, by, |g, th| stomp_thing(g, &clip, th)) {
                return false;
            }
            by += 1;
        }
        bx += 1;
    }
    P_UnsetThingPosition(g, thing);
    g.world.thinkers.mobj_mut(thing).floorz = clip.floorz;
    g.world.thinkers.mobj_mut(thing).ceilingz = clip.ceilingz;
    g.world.thinkers.mobj_mut(thing).x = x;
    g.world.thinkers.mobj_mut(thing).y = y;
    P_SetThingPosition(g, thing);
    true
}
fn check_line(g: &mut GameState, clip: &mut Clip, ld: LineRef) -> bool {
    if clip.bbox[BOXRIGHT] <= ld.get(&g.world.level).bbox[BOXLEFT]
        || clip.bbox[BOXLEFT] >= ld.get(&g.world.level).bbox[BOXRIGHT]
        || clip.bbox[BOXTOP] <= ld.get(&g.world.level).bbox[BOXBOTTOM]
        || clip.bbox[BOXBOTTOM] >= ld.get(&g.world.level).bbox[BOXTOP]
    {
        return true;
    }
    if P_BoxOnLineSide(&g.world.level, &clip.bbox, ld) != -1 {
        return true;
    }
    if ld.get(&g.world.level).backsector.is_none() {
        return false;
    }
    if g.world.thinkers.mobj(clip.thing).flags & MF_MISSILE == 0 {
        if ld.get(&g.world.level).flags as i32 & ML_BLOCKING != 0 {
            return false;
        }
        if g.world.thinkers.mobj(clip.thing).player.is_none()
            && ld.get(&g.world.level).flags as i32 & ML_BLOCKMONSTERS != 0
        {
            return false;
        }
    }
    let open = P_LineOpening(&g.world.level, &mut g.world.traversal, ld);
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
    if ld.get(&g.world.level).special != 0 {
        clip.spechit[clip.numspechit as usize] = ld;
        clip.numspechit += 1;
        if clip.numspechit > MAXSPECIALCROSS_ORIGINAL {
            SpechitOverrun(g, clip, ld);
        }
    }
    true
}
fn check_thing(g: &mut GameState, clip: &Clip, thing: MobjRef) -> bool {
    let solid: bool;
    let damage: i32;
    if g.world.thinkers.mobj(thing).flags & (MF_SOLID | MF_SPECIAL | MF_SHOOTABLE) == 0 {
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
    if g.world.thinkers.mobj(clip.thing).flags & MF_SKULLFLY != 0 {
        damage = (P_Random(g) % 8 + 1) * g.world.thinkers.mobj(clip.thing).info.get(&g.info).damage;
        {
            let __a1 = clip.thing;
            let __a2 = clip.thing;
            P_DamageMobj(g, thing, __a1, __a2, damage);
        };
        g.world.thinkers.mobj_mut(clip.thing).flags &= !(MF_SKULLFLY);
        g.world.thinkers.mobj_mut(clip.thing).momz = Fixed(0);
        g.world.thinkers.mobj_mut(clip.thing).momy = g.world.thinkers.mobj(clip.thing).momz;
        g.world.thinkers.mobj_mut(clip.thing).momx = g.world.thinkers.mobj(clip.thing).momy;
        {
            let __a0 = clip.thing;
            let __a1 = g
                .world
                .thinkers
                .mobj(clip.thing)
                .info
                .get(&g.info)
                .spawnstate;
            P_SetMobjState(g, __a0, __a1);
        };
        return false;
    }
    if g.world.thinkers.mobj(clip.thing).flags & MF_MISSILE != 0 {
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
                    == MT_KNIGHT as i32 as u32
                    && g.world.thinkers.mobj(thing).type_0 == MT_BRUISER as i32 as u32
                || g.world
                    .thinkers
                    .mobj(g.world.thinkers.mobj(clip.thing).target)
                    .type_0
                    == MT_BRUISER as i32 as u32
                    && g.world.thinkers.mobj(thing).type_0 == MT_KNIGHT as i32 as u32)
        {
            if thing == g.world.thinkers.mobj(clip.thing).target {
                return true;
            }
            if g.world.thinkers.mobj(thing).type_0 != MT_PLAYER as i32 as u32
                && deh_species_infighting == 0
            {
                return false;
            }
        }
        if g.world.thinkers.mobj(thing).flags & MF_SHOOTABLE == 0 {
            return g.world.thinkers.mobj(thing).flags & MF_SOLID == 0;
        }
        damage = (P_Random(g) % 8 + 1) * g.world.thinkers.mobj(clip.thing).info.get(&g.info).damage;
        {
            let __a1 = clip.thing;
            let __a2 = g.world.thinkers.mobj(clip.thing).target;
            P_DamageMobj(g, thing, __a1, __a2, damage);
        };
        return false;
    }
    if g.world.thinkers.mobj(thing).flags & MF_SPECIAL != 0 {
        solid = (g.world.thinkers.mobj(thing).flags & MF_SOLID) != 0;
        if clip.flags & MF_PICKUP != 0 {
            {
                let __a1 = clip.thing;
                P_TouchSpecialThing(g, thing, __a1);
            };
        }
        return !solid;
    }
    g.world.thinkers.mobj(thing).flags & MF_SOLID == 0
}
/// Whether `thing` fits at `(x, y)`, and what it would stand on and touch there.
pub fn P_CheckPosition(g: &mut GameState, thing: MobjRef, x: Fixed, y: Fixed) -> (bool, Clip) {
    let mut xl: i32;
    let mut xh: i32;
    let mut yl: i32;
    let mut yh: i32;
    let mut bx: i32;
    let mut by: i32;

    let mut clip = Clip::new(g, thing, x, y);
    if clip.flags & MF_NOCLIP != 0 {
        return (true, clip);
    }
    xl = (clip.bbox[BOXLEFT] - g.world.level.bmaporgx - 32 * FRACUNIT) >> MAPBLOCKSHIFT;
    xh = (clip.bbox[BOXRIGHT] - g.world.level.bmaporgx + 32 * FRACUNIT) >> MAPBLOCKSHIFT;
    yl = (clip.bbox[BOXBOTTOM] - g.world.level.bmaporgy - 32 * FRACUNIT) >> MAPBLOCKSHIFT;
    yh = (clip.bbox[BOXTOP] - g.world.level.bmaporgy + 32 * FRACUNIT) >> MAPBLOCKSHIFT;
    bx = xl;
    while bx <= xh {
        by = yl;
        while by <= yh {
            if !P_BlockThingsIterator(g, bx, by, |g, th| check_thing(g, &clip, th)) {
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
            if !P_BlockLinesIterator(g, bx, by, |g, ld| check_line(g, &mut clip, ld)) {
                return (false, clip);
            }
            by += 1;
        }
        bx += 1;
    }
    (true, clip)
}
/// Moves `thing` to `(x, y)` if it can get there, crossing any special lines on the way.
pub fn P_TryMove(g: &mut GameState, thing: MobjRef, x: Fixed, y: Fixed) -> Move {
    let mut side: i32;
    let mut oldside: i32;
    let mut ld: LineRef;
    let (fits, mut clip) = P_CheckPosition(g, thing, x, y);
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
    if g.world.thinkers.mobj(thing).flags & MF_NOCLIP == 0 {
        if clip.ceilingz - clip.floorz < g.world.thinkers.mobj(thing).height {
            stop!(false);
        }
        floatok = true;
        if g.world.thinkers.mobj(thing).flags & MF_TELEPORT == 0
            && clip.ceilingz - g.world.thinkers.mobj(thing).z < g.world.thinkers.mobj(thing).height
        {
            stop!(false);
        }
        if g.world.thinkers.mobj(thing).flags & MF_TELEPORT == 0
            && clip.floorz - g.world.thinkers.mobj(thing).z > 24 * FRACUNIT
        {
            stop!(false);
        }
        if g.world.thinkers.mobj(thing).flags & (MF_DROPOFF | MF_FLOAT) == 0
            && clip.floorz - clip.dropoffz > 24 * FRACUNIT
        {
            stop!(false);
        }
    }
    P_UnsetThingPosition(g, thing);
    let oldx: Fixed = g.world.thinkers.mobj(thing).x;
    let oldy: Fixed = g.world.thinkers.mobj(thing).y;
    g.world.thinkers.mobj_mut(thing).floorz = clip.floorz;
    g.world.thinkers.mobj_mut(thing).ceilingz = clip.ceilingz;
    g.world.thinkers.mobj_mut(thing).x = x;
    g.world.thinkers.mobj_mut(thing).y = y;
    P_SetThingPosition(g, thing);
    if g.world.thinkers.mobj(thing).flags & (MF_TELEPORT | MF_NOCLIP) == 0 {
        let teleports = g.world.movement.teleports;
        // a teleport on the way ends the crossing
        while clip.numspechit != 0 && g.world.movement.teleports == teleports {
            clip.numspechit -= 1;
            ld = clip.spechit[clip.numspechit as usize];
            side = P_PointOnLineSide(
                &g.world.level,
                g.world.thinkers.mobj(thing).x,
                g.world.thinkers.mobj(thing).y,
                ld,
            );
            oldside = P_PointOnLineSide(&g.world.level, oldx, oldy, ld);
            if side != oldside && ld.get(&g.world.level).special != 0 {
                {
                    let __a0 = ld.0 as i32;
                    P_CrossSpecialLine(g, __a0, oldside, thing);
                };
            }
        }
    }
    stop!(true)
}
pub fn P_ThingHeightClip(g: &mut GameState, thing: MobjRef) -> bool {
    let onfloor: bool = g.world.thinkers.mobj(thing).z == g.world.thinkers.mobj(thing).floorz;
    let (_, clip) = P_CheckPosition(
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
    fn hit_slide_line(&mut self, g: &mut GameState) {
        let ld = self.best_line;
        let mut lineangle: Angle;

        let mut deltaangle: Angle;

        if ld.get(&g.world.level).slopetype == ST_HORIZONTAL {
            self.move_y = Fixed(0);
            return;
        }
        if ld.get(&g.world.level).slopetype == ST_VERTICAL {
            self.move_x = Fixed(0);
            return;
        }
        let side: i32 = {
            let __a0 = g.world.thinkers.mobj(self.mo).x;
            let __a1 = g.world.thinkers.mobj(self.mo).y;
            P_PointOnLineSide(&g.world.level, __a0, __a1, ld)
        };
        lineangle = R_PointToAngle2(
            Fixed(0),
            Fixed(0),
            ld.get(&g.world.level).dx,
            ld.get(&g.world.level).dy,
        );
        if side == 1 {
            lineangle = lineangle.wrapping_add(ANG180);
        }
        let moveangle: Angle = {
            let __a2 = self.move_x;
            let __a3 = self.move_y;
            R_PointToAngle2(Fixed(0), Fixed(0), __a2, __a3)
        };
        deltaangle = moveangle.wrapping_sub(lineangle);
        if deltaangle > ANG180 {
            deltaangle = deltaangle.wrapping_add(ANG180);
        }
        let movelen: Fixed = P_AproxDistance(self.move_x, self.move_y);
        let newlen: Fixed = movelen * deltaangle.cos();
        self.move_x = newlen * lineangle.cos();
        self.move_y = newlen * lineangle.sin();
    }
    /// Records the closest line that blocks the move.
    fn traverse(&mut self, g: &mut GameState, in_0: intercept_t) -> bool {
        if !in_0.isaline {
            I_Error(g, "PTR_SlideTraverse: not a line?");
        }
        let li: LineRef = in_0.d.line;
        if li.get(&g.world.level).flags as i32 & ML_TWOSIDED == 0 {
            if P_PointOnLineSide(
                &g.world.level,
                g.world.thinkers.mobj(self.mo).x,
                g.world.thinkers.mobj(self.mo).y,
                li,
            ) != 0
            {
                return true;
            }
        } else {
            let open = P_LineOpening(&g.world.level, &mut g.world.traversal, li);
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
pub fn P_SlideMove(g: &mut GameState, mo: MobjRef) {
    let mut leadx: Fixed;
    let mut leady: Fixed;
    let mut trailx: Fixed;
    let mut traily: Fixed;
    let mut newx: Fixed;
    let mut newy: Fixed;
    let mut hitcount: i32;
    let mut slide = SlideMove {
        mo,
        best_frac: Fixed(0),
        best_line: LineRef::NONE,
        move_x: Fixed(0),
        move_y: Fixed(0),
    };
    hitcount = 0;
    loop {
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
        P_PathTraverse(
            g,
            leadx,
            leady,
            leadx + g.world.thinkers.mobj(mo).momx,
            leady + g.world.thinkers.mobj(mo).momy,
            PT_ADDLINES,
            |g, ic| slide.traverse(g, ic),
        );
        P_PathTraverse(
            g,
            trailx,
            leady,
            trailx + g.world.thinkers.mobj(mo).momx,
            leady + g.world.thinkers.mobj(mo).momy,
            PT_ADDLINES,
            |g, ic| slide.traverse(g, ic),
        );
        P_PathTraverse(
            g,
            leadx,
            traily,
            leadx + g.world.thinkers.mobj(mo).momx,
            traily + g.world.thinkers.mobj(mo).momy,
            PT_ADDLINES,
            |g, ic| slide.traverse(g, ic),
        );
        if slide.best_frac == FRACUNIT + Fixed(1) {
            break;
        }
        slide.best_frac -= Fixed(0x800_i32);
        if slide.best_frac > Fixed(0) {
            newx = g.world.thinkers.mobj(mo).momx * slide.best_frac;
            newy = g.world.thinkers.mobj(mo).momy * slide.best_frac;
            if !P_TryMove(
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
        let (__nx, __ny) = (
            g.world.thinkers.mobj(mo).x + slide.move_x,
            g.world.thinkers.mobj(mo).y + slide.move_y,
        );
        if !P_TryMove(g, mo, __nx, __ny).moved {
            continue;
        }
        return;
    }
    if !P_TryMove(
        g,
        mo,
        g.world.thinkers.mobj(mo).x,
        g.world.thinkers.mobj(mo).y + g.world.thinkers.mobj(mo).momy,
    )
    .moved
    {
        P_TryMove(
            g,
            mo,
            g.world.thinkers.mobj(mo).x + g.world.thinkers.mobj(mo).momx,
            g.world.thinkers.mobj(mo).y,
        )
        .moved;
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
    fn traverse(&mut self, g: &mut GameState, in_0: intercept_t) -> bool {
        if in_0.isaline {
            let li = in_0.d.line;
            if li.get(&g.world.level).flags as i32 & ML_TWOSIDED == 0 {
                return false;
            }
            let open = P_LineOpening(&g.world.level, &mut g.world.traversal, li);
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
        if thing.flags & MF_SHOOTABLE == 0 {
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
    fn point(&self, g: &GameState, frac: Fixed) -> (Fixed, Fixed, Fixed) {
        let trace = g.world.traversal.trace;
        (
            trace.x + (trace.dx * frac),
            trace.y + (trace.dy * frac),
            self.z + (self.slope * (frac * self.range)),
        )
    }

    /// Whether the shot hits the edge of line `li`, `frac` along it.
    fn blocked_by(&self, g: &mut GameState, li: LineRef, frac: Fixed) -> bool {
        let open = P_LineOpening(&g.world.level, &mut g.world.traversal, li);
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
    fn traverse(&mut self, g: &mut GameState, in_0: intercept_t) -> bool {
        if in_0.isaline {
            let li = in_0.d.line;
            if li.get(&g.world.level).special != 0 {
                P_ShootSpecialLine(g, self.shooter, li);
            }
            if li.get(&g.world.level).flags as i32 & ML_TWOSIDED != 0
                && !self.blocked_by(g, li, in_0.frac)
            {
                return true;
            }
            let frac = in_0.frac - ((Fixed(4) * FRACUNIT.0) / self.range);
            let (x, y, z) = self.point(g, frac);
            let line = li.get(&g.world.level);
            let front = line.frontsector.get(&g.world.level);
            if front.ceilingpic as i32 == g.renderer.sky.skyflatnum {
                // no puffs on the sky
                if z > front.ceilingheight {
                    return false;
                }
                if !line.backsector.is_none()
                    && line.backsector.get(&g.world.level).ceilingpic as i32
                        == g.renderer.sky.skyflatnum
                {
                    return false;
                }
            }
            P_SpawnPuff(g, x, y, z);
            return false;
        }
        let th = in_0.d.thing;
        if th == self.shooter {
            return true;
        }
        let thing = g.world.thinkers.mobj(th);
        if thing.flags & MF_SHOOTABLE == 0 {
            return true;
        }
        let dist = self.range * in_0.frac;
        if (thing.z + thing.height - self.z) / dist < self.slope {
            return true;
        }
        if (thing.z - self.z) / dist > self.slope {
            return true;
        }
        let bleeds = thing.flags & MF_NOBLOOD == 0;
        let frac = in_0.frac - ((Fixed(10) * FRACUNIT.0) / self.range);
        let (x, y, z) = self.point(g, frac);
        if bleeds {
            P_SpawnBlood(g, x, y, z, self.damage);
        } else {
            P_SpawnPuff(g, x, y, z);
        }
        if self.damage != 0 {
            P_DamageMobj(g, th, self.shooter, self.shooter, self.damage);
        }
        false
    }
}

/// Finds what an attack from `t1` in direction `angle` would autoaim at.
#[allow(deprecated)]
pub fn P_AimLineAttack(g: &mut GameState, t1: MobjRef, angle: Angle, distance: Fixed) -> AimTarget {
    let t1 = P_SubstNullMobj(g, t1);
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
    P_PathTraverse(g, x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, |g, ic| {
        aim.traverse(g, ic)
    });
    if !g.world.thinkers.alive(aim.found.target) {
        aim.found.slope = Fixed(0);
    }
    aim.found
}

/// Fires a hitscan attack from `t1`; does `damage` to the first thing hit.
#[allow(deprecated)]
pub fn P_LineAttack(
    g: &mut GameState,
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
    P_PathTraverse(g, x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, |g, ic| {
        shot.traverse(g, ic)
    });
}
fn use_traverse(g: &mut GameState, usething: MobjRef, in_0: intercept_t) -> bool {
    let mut side: i32;
    if in_0.d.line.get(&g.world.level).special == 0 {
        let open = P_LineOpening(&g.world.level, &mut g.world.traversal, in_0.d.line);
        if open.range <= Fixed(0) {
            {
                let __a0 = SoundOrigin::mobj(usething);
                S_StartSound(g, __a0, sfx_noway);
            };
            return false;
        }
        return true;
    }
    side = 0;
    if P_PointOnLineSide(
        &g.world.level,
        g.world.thinkers.mobj(usething).x,
        g.world.thinkers.mobj(usething).y,
        in_0.d.line,
    ) == 1
    {
        side = 1;
    }
    P_UseSpecialLine(g, usething, in_0.d.line, side);
    false
}
pub fn P_UseLines(g: &mut GameState, player: PlayerRef) {
    let usething = player.get(&g.g_game).mo;
    let angle: Angle = g.world.thinkers.mobj(player.get(&g.g_game).mo).angle;
    let x1: Fixed = g.world.thinkers.mobj(player.get(&g.g_game).mo).x;
    let y1: Fixed = g.world.thinkers.mobj(player.get(&g.g_game).mo).y;
    let x2: Fixed = x1 + (USERANGE >> FRACBITS) * angle.cos();
    let y2: Fixed = y1 + (USERANGE >> FRACBITS) * angle.sin();
    P_PathTraverse(g, x1, y1, x2, y2, PT_ADDLINES, |g, ic| {
        use_traverse(g, usething, ic)
    });
}
/// Damages `thing` if the explosion at `spot` reaches it.
fn radius_attack_thing(
    g: &mut GameState,
    thing: MobjRef,
    spot: MobjRef,
    source: MobjRef,
    damage: i32,
) -> bool {
    let mut dist: Fixed;
    if g.world.thinkers.mobj(thing).flags & MF_SHOOTABLE == 0 {
        return true;
    }
    if g.world.thinkers.mobj(thing).type_0 == MT_CYBORG as i32 as u32
        || g.world.thinkers.mobj(thing).type_0 == MT_SPIDER as i32 as u32
    {
        return true;
    }
    let dx: Fixed = (g.world.thinkers.mobj(thing).x - g.world.thinkers.mobj(spot).x).wrapping_abs();
    let dy: Fixed = (g.world.thinkers.mobj(thing).y - g.world.thinkers.mobj(spot).y).wrapping_abs();
    dist = if dx > dy { dx } else { dy };
    dist = Fixed((dist - g.world.thinkers.mobj(thing).radius) >> FRACBITS);
    if dist < Fixed(0) {
        dist = Fixed(0);
    }
    if dist >= Fixed(damage) {
        return true;
    }
    if P_CheckSight(g, thing, spot) {
        P_DamageMobj(g, thing, spot, source, damage - dist.0);
    }
    true
}
pub fn P_RadiusAttack(g: &mut GameState, spot: MobjRef, source: MobjRef, damage: i32) {
    let mut x: i32;
    let mut y: i32;

    let dist: Fixed = Fixed((damage + 32 * FRACUNIT.0) << FRACBITS);
    let yh: i32 = (g.world.thinkers.mobj(spot).y + dist - g.world.level.bmaporgy) >> MAPBLOCKSHIFT;
    let yl: i32 = (g.world.thinkers.mobj(spot).y - dist - g.world.level.bmaporgy) >> MAPBLOCKSHIFT;
    let xh: i32 = (g.world.thinkers.mobj(spot).x + dist - g.world.level.bmaporgx) >> MAPBLOCKSHIFT;
    let xl: i32 = (g.world.thinkers.mobj(spot).x - dist - g.world.level.bmaporgx) >> MAPBLOCKSHIFT;
    y = yl;
    while y <= yh {
        x = xl;
        while x <= xh {
            P_BlockThingsIterator(g, x, y, |g, thing| {
                radius_attack_thing(g, thing, spot, source, damage)
            });
            x += 1;
        }
        y += 1;
    }
}
pub fn PIT_ChangeSector(g: &mut GameState, thing: MobjRef) -> bool {
    let mo: MobjRef;
    if P_ThingHeightClip(g, thing) {
        return true;
    }
    if g.world.thinkers.mobj(thing).health <= 0 {
        P_SetMobjState(g, thing, S_GIBS);
        g.world.thinkers.mobj_mut(thing).flags &= !(MF_SOLID);
        g.world.thinkers.mobj_mut(thing).height = Fixed(0);
        g.world.thinkers.mobj_mut(thing).radius = Fixed(0);
        return true;
    }
    if g.world.thinkers.mobj(thing).flags & MF_DROPPED != 0 {
        P_RemoveMobj(g, thing);
        return true;
    }
    if g.world.thinkers.mobj(thing).flags & MF_SHOOTABLE == 0 {
        return true;
    }
    g.world.movement.nofit = true;
    if g.world.movement.crushchange && g.world.thinkers.leveltime & 3 == 0 {
        P_DamageMobj(g, thing, MobjRef::NONE, MobjRef::NONE, 10);
        mo = P_SpawnMobj(
            g,
            g.world.thinkers.mobj(thing).x,
            g.world.thinkers.mobj(thing).y,
            g.world.thinkers.mobj(thing).z + g.world.thinkers.mobj(thing).height / 2,
            MT_BLOOD,
        );
        g.world.thinkers.mobj_mut(mo).momx = Fixed((P_Random(g) - P_Random(g)) << 12);
        g.world.thinkers.mobj_mut(mo).momy = Fixed((P_Random(g) - P_Random(g)) << 12);
    }
    true
}
pub fn P_ChangeSector(g: &mut GameState, sector: SectorRef, crunch: bool) -> bool {
    let mut x: i32;
    let mut y: i32;
    g.world.movement.nofit = false;
    g.world.movement.crushchange = crunch;
    x = sector.get(&g.world.level).blockbox[BOXLEFT];
    while x <= sector.get(&g.world.level).blockbox[BOXRIGHT] {
        y = sector.get(&g.world.level).blockbox[BOXBOTTOM];
        while y <= sector.get(&g.world.level).blockbox[BOXTOP] {
            P_BlockThingsIterator(g, x, y, PIT_ChangeSector);
            y += 1;
        }
        x += 1;
    }
    g.world.movement.nofit
}
#[allow(deprecated)]
fn SpechitOverrun(g: &mut GameState, clip: &mut Clip, ld: LineRef) {
    if g.world.movement.baseaddr == 0_u32 {
        g.world.movement.baseaddr = DEFAULT_SPECHIT_MAGIC as u32;
    }
    let addr: u32 = (g.world.movement.baseaddr as i64 + ld.0 * 0x3e_i64) as u32;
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

pub struct PMapState {
    #[deprecated(
        note = "C compatibility: emulates the address vanilla wrote to on a spechit overrun"
    )]
    pub baseaddr: u32,
    /// Range of the last attack.
    #[deprecated(
        note = "C compatibility: A_Tracer's smoke puffs depend on the range of whatever attacked last"
    )]
    pub attackrange: Fixed,
    /// Teleports so far; `P_TryMove` stops crossing lines after one.
    pub teleports: u32,
    pub crushchange: bool,
    pub nofit: bool,
}
impl PMapState {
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
