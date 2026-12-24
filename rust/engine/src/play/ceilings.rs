//! Ceiling movers: crushers and raising/lowering ceilings (C: p_ceilng.c).
use crate::play::floors::think_move_plane;
use crate::play::level::{Level, Sector};
use crate::play::sim::Sim;
use crate::play::surroundings::{TaggedSectors, find_highest_ceiling_surrounding};
use crate::prelude::*;
use crate::sound::channels::{SoundOrigin, start_sound};
use serde::{Deserialize, Serialize};

#[derive(
    Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Serialize, Deserialize,
)]
pub enum CeilingKind {
    #[default]
    LowerToFloor,
    RaiseToHighest,
    LowerAndCrush,
    CrushAndRaise,
    FastCrushAndRaise,
    SilentCrushAndRaise,
}

#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct Ceiling {
    pub kind: CeilingKind,
    pub sector: SectorRef,
    pub bottom_height: Fixed,
    pub top_height: Fixed,
    pub speed: Fixed,
    pub crush: bool,
    pub direction: Direction,
    pub tag: i32,
    pub old_direction: Direction,
}

const CEIL_SPEED: Fixed = FRACUNIT;
/// How far above the floor a crusher turns round.
const CRUSH_GAP: Fixed = Fixed(FRACUNIT.0 * 8);
/// Vanilla limit of ceilings that can be stopped at once.
const MAXCEILINGS: usize = 30;

/// Runs a ceiling for one tic.
pub fn think_move_ceiling(g: &mut Sim, r: SpecialRef) {
    let ceiling = *g.world.thinkers.ceiling(r);
    let (dest, crush) = match ceiling.direction {
        Direction::Up => (ceiling.top_height, false),
        Direction::Down => (ceiling.bottom_height, ceiling.crush),
        Direction::Still | Direction::InitialWait => return,
    };
    let moved = think_move_plane(
        g,
        ceiling.sector,
        ceiling.speed,
        dest,
        crush,
        Plane::Ceiling,
        ceiling.direction,
    );
    let origin = SoundOrigin::sector(ceiling.sector);
    let silent = ceiling.kind == CeilingKind::SilentCrushAndRaise;
    if g.world.thinkers.level_time & 7 == 0 && !silent {
        start_sound(g, origin, Sfx::Stnmov);
    }
    match (ceiling.direction, moved, ceiling.kind) {
        (Direction::Up, ResultKind::Pastdest, CeilingKind::RaiseToHighest) => {
            remove_active_ceiling(g, r);
        }
        (
            Direction::Up,
            ResultKind::Pastdest,
            CeilingKind::SilentCrushAndRaise
            | CeilingKind::FastCrushAndRaise
            | CeilingKind::CrushAndRaise,
        ) => {
            if silent {
                start_sound(g, origin, Sfx::Pstop);
            }
            g.world.thinkers.ceiling_mut(r).direction = Direction::Down;
        }
        (
            Direction::Down,
            ResultKind::Pastdest,
            CeilingKind::SilentCrushAndRaise
            | CeilingKind::CrushAndRaise
            | CeilingKind::FastCrushAndRaise,
        ) => {
            if silent {
                start_sound(g, origin, Sfx::Pstop);
            }
            let kind = ceiling.kind;
            let ceiling = g.world.thinkers.ceiling_mut(r);
            if kind != CeilingKind::FastCrushAndRaise {
                ceiling.speed = CEIL_SPEED;
            }
            ceiling.direction = Direction::Up;
        }
        (
            Direction::Down,
            ResultKind::Pastdest,
            CeilingKind::LowerAndCrush | CeilingKind::LowerToFloor,
        ) => remove_active_ceiling(g, r),
        // these slow down on what they crush
        (
            Direction::Down,
            ResultKind::Crushed,
            CeilingKind::SilentCrushAndRaise
            | CeilingKind::CrushAndRaise
            | CeilingKind::LowerAndCrush,
        ) => g.world.thinkers.ceiling_mut(r).speed = CEIL_SPEED / 8,
        _ => {}
    }
}

/// A ceiling mover of this kind for `sector`.
fn new_ceiling(level: &Level, sector: SectorRef, kind: CeilingKind) -> Ceiling {
    let Sector {
        floor_height,
        ceiling_height,
        tag,
        ..
    } = level[sector];
    let (crush, top_height, bottom_height, direction, speed) = match kind {
        CeilingKind::FastCrushAndRaise => (
            true,
            ceiling_height,
            floor_height + CRUSH_GAP,
            Direction::Down,
            Fixed(CEIL_SPEED.0 * 2),
        ),
        CeilingKind::SilentCrushAndRaise | CeilingKind::CrushAndRaise => (
            true,
            ceiling_height,
            floor_height + CRUSH_GAP,
            Direction::Down,
            CEIL_SPEED,
        ),
        CeilingKind::LowerAndCrush => (
            false,
            Fixed(0),
            floor_height + CRUSH_GAP,
            Direction::Down,
            CEIL_SPEED,
        ),
        CeilingKind::LowerToFloor => (false, Fixed(0), floor_height, Direction::Down, CEIL_SPEED),
        CeilingKind::RaiseToHighest => (
            false,
            find_highest_ceiling_surrounding(level, sector),
            Fixed(0),
            Direction::Up,
            CEIL_SPEED,
        ),
    };
    Ceiling {
        kind,
        sector,
        bottom_height,
        top_height,
        speed,
        crush,
        direction,
        tag,
        old_direction: Direction::Still,
    }
}

/// Starts a ceiling in every sector with `tag` that has no special running; false if there was
/// none.
pub fn start_ceilings(g: &mut Sim, tag: i32, kind: CeilingKind) -> bool {
    if matches!(
        kind,
        CeilingKind::CrushAndRaise
            | CeilingKind::FastCrushAndRaise
            | CeilingKind::SilentCrushAndRaise
    ) {
        resume_ceilings(g, tag);
    }
    let mut tagged = TaggedSectors::new(tag);
    let mut started = false;
    while let Some(sector) = tagged.next_idle(&g.world.level) {
        started = true;
        let ceiling = new_ceiling(&g.world.level, sector, kind);
        let ceiling = g.world.thinkers.add_special(ceiling);
        g.world.level[sector].special_data = Some(ceiling);
        g.world.ceilings.add(ceiling);
    }
    started
}

/// The ceiling is done: its sector is free for another special. Ceilings that did not get a slot
/// stay (vanilla bug, kept).
fn remove_active_ceiling(g: &mut Sim, r: SpecialRef) {
    let mut slots = g.world.ceilings.slots.iter_mut();
    if let Some(slot) = slots.find(|slot| **slot == Some(r)) {
        *slot = None;
        let sector = g.world.thinkers.ceiling(r).sector;
        g.world.level[sector].special_data = None;
        g.world.thinkers.remove_special(r);
    }
}

/// Lets the stopped crushers with `tag` go on.
fn resume_ceilings(g: &mut Sim, tag: i32) {
    for r in g.world.ceilings.slots.into_iter().flatten() {
        let ceiling = g.world.thinkers.ceiling_mut(r);
        if ceiling.tag == tag && ceiling.direction == Direction::Still {
            ceiling.direction = ceiling.old_direction;
            g.world.thinkers.set_stasis(r, false);
        }
    }
}

/// Stops the crushers with `tag` where they are; false if none was moving.
pub fn stop_crushers(g: &mut Sim, tag: i32) -> bool {
    let mut stopped = false;
    for r in g.world.ceilings.slots.into_iter().flatten() {
        let ceiling = g.world.thinkers.ceiling_mut(r);
        if ceiling.tag == tag && ceiling.direction != Direction::Still {
            ceiling.old_direction = ceiling.direction;
            ceiling.direction = Direction::Still;
            g.world.thinkers.set_stasis(r, true);
            stopped = true;
        }
    }
    stopped
}

/// The ceilings that can be stopped and resumed.
pub struct ActiveCeilings {
    slots: [Option<SpecialRef>; MAXCEILINGS],
}
impl ActiveCeilings {
    pub const fn new() -> Self {
        Self {
            slots: [None; MAXCEILINGS],
        }
    }
    /// Takes `ceiling` into the first free slot, if there is one.
    pub fn add(&mut self, ceiling: SpecialRef) {
        if let Some(slot) = self.slots.iter_mut().find(|slot| slot.is_none()) {
            *slot = Some(ceiling);
        }
    }
    /// Forgets all of them.
    pub fn clear(&mut self) {
        self.slots.fill(None);
    }
}
