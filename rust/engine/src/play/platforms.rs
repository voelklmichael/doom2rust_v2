//! Platforms (lifts) (C: p_plats.c).
use crate::game::random::play_random;
use crate::play::floors::{Progress, move_floor};
use crate::play::sim::Sim;
use crate::play::surroundings::{
    TaggedSectors, find_highest_floor_surrounding, find_lowest_floor_surrounding,
    find_next_highest_floor,
};
use crate::prelude::*;
use crate::sound::channels::{SoundOrigin, start_sound};
use serde::{Deserialize, Serialize};

/// What a platform is doing.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
enum PlatStatus {
    Up,
    Down,
    Waiting,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum PlatKind {
    PerpetualRaise,
    DownWaitUpStay,
    RaiseAndChange,
    RaiseToNearestAndChange,
    BlazeDownWaitUpStay,
}

#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct Plat {
    pub sector: SectorRef,
    pub speed: Fixed,
    pub low: Fixed,
    pub high: Fixed,
    pub wait: i32,
    pub count: i32,
    status: PlatStatus,
    pub crush: bool,
    pub tag: i32,
    pub kind: PlatKind,
}

const PLAT_SPEED: Fixed = FRACUNIT;
/// Tics a lift stays where it arrived.
const PLAT_WAIT: i32 = 3 * TICRATE;
/// Vanilla limit of platforms at once.
const MAXPLATS: usize = 30;

impl PlatKind {
    /// Whether it takes over the flat in front of the line.
    fn changes_floor(self) -> bool {
        matches!(self, Self::RaiseAndChange | Self::RaiseToNearestAndChange)
    }
}

/// Runs a platform for one tic.
pub fn think_platform(g: &mut Sim, r: SpecialRef) {
    let plat = *g.world.thinkers.plat(r);
    let origin = SoundOrigin::sector(plat.sector);
    match plat.status {
        PlatStatus::Up => {
            let progress = move_floor(
                g,
                plat.sector,
                Direction::Up,
                plat.speed,
                plat.high,
                plat.crush,
            );
            if plat.kind.changes_floor() && g.world.thinkers.level_time & 7 == 0 {
                start_sound(g, origin, Sfx::Stnmov);
            }
            if progress == Progress::Blocked && !plat.crush {
                arrive(g, r, PlatStatus::Down, Sfx::Pstart);
            } else if progress == Progress::Arrived {
                arrive(g, r, PlatStatus::Waiting, Sfx::Pstop);
                if plat.kind != PlatKind::PerpetualRaise {
                    remove_active_plat(g, r);
                }
            }
        }
        PlatStatus::Down => {
            let progress = move_floor(g, plat.sector, Direction::Down, plat.speed, plat.low, false);
            if progress == Progress::Arrived {
                arrive(g, r, PlatStatus::Waiting, Sfx::Pstop);
            }
        }
        PlatStatus::Waiting => {
            let floor = g.world.level[plat.sector].floor_height;
            let plat = g.world.thinkers.plat_mut(r);
            plat.count -= 1;
            if plat.count == 0 {
                plat.status = if floor == plat.low {
                    PlatStatus::Up
                } else {
                    PlatStatus::Down
                };
                start_sound(g, origin, Sfx::Pstart);
            }
        }
    }
}

/// Ends a movement: starts the wait and goes on to `status`.
fn arrive(g: &mut Sim, r: SpecialRef, status: PlatStatus, sound: Sfx) {
    let plat = g.world.thinkers.plat_mut(r);
    plat.count = plat.wait;
    plat.status = status;
    let sector = plat.sector;
    start_sound(g, SoundOrigin::sector(sector), sound);
}

/// A platform for `sector` and the sound it starts with. The kinds that change the floor take the
/// flat in front of `line` right away. `amount` is how far `RaiseAndChange` goes, in map units.
fn new_plat(
    g: &mut Sim,
    line: LineRef,
    sector: SectorRef,
    kind: PlatKind,
    amount: i32,
) -> (Plat, Sfx) {
    if kind.changes_floor() {
        let front = g.world.level.sides[g.world.level[line].side(0)].sector;
        g.world.level[sector].floor_flat = g.world.level[front].floor_flat;
    }
    let level = &g.world.level;
    let floor = level[sector].floor_height;
    let lowest = || find_lowest_floor_surrounding(level, sector).min(floor);
    let (speed, low, high, wait, status, sound) = match kind {
        PlatKind::RaiseToNearestAndChange => (
            PLAT_SPEED / 2,
            Fixed(0),
            find_next_highest_floor(level, sector),
            0,
            PlatStatus::Up,
            Sfx::Stnmov,
        ),
        PlatKind::RaiseAndChange => (
            PLAT_SPEED / 2,
            Fixed(0),
            floor + amount * FRACUNIT,
            0,
            PlatStatus::Up,
            Sfx::Stnmov,
        ),
        PlatKind::DownWaitUpStay => (
            Fixed(PLAT_SPEED.0 * 4),
            lowest(),
            floor,
            PLAT_WAIT,
            PlatStatus::Down,
            Sfx::Pstart,
        ),
        PlatKind::BlazeDownWaitUpStay => (
            Fixed(PLAT_SPEED.0 * 8),
            lowest(),
            floor,
            PLAT_WAIT,
            PlatStatus::Down,
            Sfx::Pstart,
        ),
        PlatKind::PerpetualRaise => {
            let low = lowest();
            let high = find_highest_floor_surrounding(level, sector).max(floor);
            let status = if play_random(g) & 1 == 0 {
                PlatStatus::Up
            } else {
                PlatStatus::Down
            };
            (PLAT_SPEED, low, high, PLAT_WAIT, status, Sfx::Pstart)
        }
    };
    if kind == PlatKind::RaiseToNearestAndChange {
        g.world.level[sector].special = SectorSpecial::NONE;
    }
    let plat = Plat {
        sector,
        speed,
        low,
        high,
        wait,
        count: 0,
        status,
        crush: false,
        tag: g.world.level[line].tag,
        kind,
    };
    (plat, sound)
}

/// Starts a platform in every sector with the tag of `line` that has no special running; false
/// if there was none.
pub fn start_platforms(g: &mut Sim, line: LineRef, kind: PlatKind, amount: i32) -> bool {
    let tag = g.world.level[line].tag;
    if kind == PlatKind::PerpetualRaise {
        resume_plats(g, tag);
    }
    let mut tagged = TaggedSectors::new(tag);
    let mut started = false;
    while let Some(sector) = tagged.next_idle(&g.world.level) {
        started = true;
        let (plat, sound) = new_plat(g, line, sector, kind, amount);
        let plat = g.world.thinkers.add_special(plat);
        g.world.level[sector].special_data = Some(plat);
        start_sound(g, SoundOrigin::sector(sector), sound);
        g.world.plats.add(plat);
    }
    started
}

/// Lets the stopped platforms with `tag` go on.
fn resume_plats(g: &mut Sim, tag: i32) {
    for r in g.world.plats.slots.into_iter().flatten() {
        if g.world.thinkers.plat(r).tag == tag {
            g.world.thinkers.set_paused(r, false);
        }
    }
}

/// Stops the platforms with `tag` where they are.
pub fn stop_platforms(g: &mut Sim, tag: i32) {
    for r in g.world.plats.slots.into_iter().flatten() {
        if g.world.thinkers.plat(r).tag == tag {
            g.world.thinkers.set_paused(r, true);
        }
    }
}

/// The platform is done: its sector is free for another special.
fn remove_active_plat(g: &mut Sim, r: SpecialRef) {
    let mut slots = g.world.plats.slots.iter_mut();
    let slot = slots.find(|slot| **slot == Some(r));
    *slot.expect("P_RemoveActivePlat: can't find plat!") = None;
    let sector = g.world.thinkers.plat(r).sector;
    g.world.level[sector].special_data = None;
    g.world.thinkers.remove_special(r);
}

/// The platforms that can be stopped and resumed.
pub struct ActivePlats {
    slots: [Option<SpecialRef>; MAXPLATS],
}
impl ActivePlats {
    pub const fn new() -> Self {
        Self {
            slots: [None; MAXPLATS],
        }
    }
    /// Takes `plat` into the first free slot.
    pub fn add(&mut self, plat: SpecialRef) {
        let slot = self.slots.iter_mut().find(|slot| slot.is_none());
        *slot.expect("P_AddActivePlat: no more plats!") = Some(plat);
    }
    /// Forgets all of them.
    pub fn clear(&mut self) {
        self.slots.fill(None);
    }
}
