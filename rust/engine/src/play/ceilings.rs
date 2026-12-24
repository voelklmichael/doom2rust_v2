//! Ceiling movers: crushers and raising/lowering ceilings (C: p_ceilng.c).
use crate::play::floors::{Progress, move_ceiling};
use crate::play::level::{Level, Sector};
use crate::play::sim::Sim;
use crate::play::surroundings::{TaggedSectors, find_highest_ceiling_surrounding};
use crate::prelude::*;
use crate::sound::channels::{SoundOrigin, start_sound};
use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum CeilingKind {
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
    bottom_height: Fixed,
    pub top_height: Fixed,
    pub speed: Fixed,
    pub crush: bool,
    pub direction: Direction,
    pub tag: i32,
}

const CEILING_SPEED: Fixed = FRACUNIT;
/// How far above the floor a crusher turns round.
const CRUSH_GAP: Fixed = Fixed(FRACUNIT.0 * 8);
/// Vanilla limit of ceilings that can be stopped at once.
const MAX_CEILINGS: usize = 30;

impl CeilingKind {
    /// Whether it goes up and down until it is stopped.
    fn is_crusher(self) -> bool {
        matches!(
            self,
            Self::CrushAndRaise | Self::FastCrushAndRaise | Self::SilentCrushAndRaise
        )
    }
}

/// Runs a ceiling for one tic.
pub fn think_ceiling(g: &mut Sim, r: SpecialRef) {
    let Ceiling {
        kind,
        sector,
        direction,
        speed,
        ..
    } = *g.world.thinkers.ceiling(r);
    let ceiling = g.world.thinkers.ceiling(r);
    let (dest, crush) = match direction {
        Direction::Up => (ceiling.top_height, false),
        Direction::Down => (ceiling.bottom_height, ceiling.crush),
    };
    let progress = move_ceiling(g, sector, direction, speed, dest, crush);
    let origin = SoundOrigin::sector(sector);
    let silent = kind == CeilingKind::SilentCrushAndRaise;
    if g.world.thinkers.level_time & 7 == 0 && !silent {
        start_sound(g, origin, Sfx::Stnmov);
    }
    match (progress, direction) {
        (Progress::Arrived, _) if kind.is_crusher() => {
            if silent {
                start_sound(g, origin, Sfx::Pstop);
            }
            let ceiling = g.world.thinkers.ceiling_mut(r);
            if direction == Direction::Up {
                ceiling.direction = Direction::Down;
            } else {
                ceiling.direction = Direction::Up;
                if kind != CeilingKind::FastCrushAndRaise {
                    ceiling.speed = CEILING_SPEED;
                }
            }
        }
        (Progress::Arrived, Direction::Up) if kind == CeilingKind::RaiseToHighest => {
            remove_active_ceiling(g, r);
        }
        (Progress::Arrived, Direction::Down) if kind != CeilingKind::RaiseToHighest => {
            remove_active_ceiling(g, r);
        }
        // these slow down on what they crush
        (Progress::Blocked, Direction::Down)
            if matches!(
                kind,
                CeilingKind::SilentCrushAndRaise
                    | CeilingKind::CrushAndRaise
                    | CeilingKind::LowerAndCrush
            ) =>
        {
            g.world.thinkers.ceiling_mut(r).speed = CEILING_SPEED / 8;
        }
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
            Fixed(CEILING_SPEED.0 * 2),
        ),
        CeilingKind::SilentCrushAndRaise | CeilingKind::CrushAndRaise => (
            true,
            ceiling_height,
            floor_height + CRUSH_GAP,
            Direction::Down,
            CEILING_SPEED,
        ),
        CeilingKind::LowerAndCrush => (
            false,
            Fixed(0),
            floor_height + CRUSH_GAP,
            Direction::Down,
            CEILING_SPEED,
        ),
        CeilingKind::LowerToFloor => (
            false,
            Fixed(0),
            floor_height,
            Direction::Down,
            CEILING_SPEED,
        ),
        CeilingKind::RaiseToHighest => (
            false,
            find_highest_ceiling_surrounding(level, sector),
            Fixed(0),
            Direction::Up,
            CEILING_SPEED,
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
    }
}

/// Starts a ceiling in every sector with `tag` that has no special running; false if there was
/// none.
pub fn start_ceilings(g: &mut Sim, tag: i32, kind: CeilingKind) -> bool {
    if kind.is_crusher() {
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
        if g.world.thinkers.ceiling(r).tag == tag {
            g.world.thinkers.set_paused(r, false);
        }
    }
}

/// Stops the crushers with `tag` where they are; false if none was moving.
pub fn stop_crushers(g: &mut Sim, tag: i32) -> bool {
    let mut stopped = false;
    for r in g.world.ceilings.slots.into_iter().flatten() {
        if g.world.thinkers.ceiling(r).tag == tag {
            stopped |= g.world.thinkers.set_paused(r, true);
        }
    }
    stopped
}

/// The ceilings that can be stopped and resumed.
pub struct ActiveCeilings {
    slots: [Option<SpecialRef>; MAX_CEILINGS],
}
impl ActiveCeilings {
    pub const fn new() -> Self {
        Self {
            slots: [None; MAX_CEILINGS],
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
