//! Platforms (lifts) (C: p_plats.c).
use crate::game::random::play_random;
use crate::play::floors::think_move_plane;
use crate::play::sim::Sim;
use crate::play::surroundings::{
    TaggedSectors, find_highest_floor_surrounding, find_lowest_floor_surrounding,
    find_next_highest_floor,
};
use crate::prelude::*;
use crate::sound::channels::{SoundOrigin, start_sound};
use serde::{Deserialize, Serialize};

#[derive(
    Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Serialize, Deserialize,
)]
pub enum PlatKind {
    #[default]
    Up,
    Down,
    Waiting,
    InStasis,
}

#[derive(
    Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Serialize, Deserialize,
)]
pub enum PlatAction {
    #[default]
    PerpetualRaise,
    DownWaitUpStay,
    RaiseAndChange,
    RaiseToNearestAndChange,
    BlazeDwus,
}

#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct Plat {
    pub sector: SectorRef,
    pub speed: Fixed,
    pub low: Fixed,
    pub high: Fixed,
    pub wait: i32,
    pub count: i32,
    pub status: PlatKind,
    pub old_status: PlatKind,
    pub crush: bool,
    pub tag: i32,
    pub kind: PlatAction,
}

const PLAT_SPEED: Fixed = FRACUNIT;
/// Tics a lift stays where it arrived.
const PLAT_WAIT: i32 = 3 * TICRATE;
/// Vanilla limit of platforms at once.
const MAXPLATS: usize = 30;

/// Runs a platform for one tic.
pub fn think_plat_raise(g: &mut Sim, r: SpecialRef) {
    let plat = *g.world.thinkers.plat(r);
    let origin = SoundOrigin::sector(plat.sector);
    match plat.status {
        PlatKind::Up => {
            let moved = think_move_plane(
                g,
                plat.sector,
                plat.speed,
                plat.high,
                plat.crush,
                Plane::Floor,
                Direction::Up,
            );
            let changes = matches!(
                plat.kind,
                PlatAction::RaiseAndChange | PlatAction::RaiseToNearestAndChange
            );
            if changes && g.world.thinkers.level_time & 7 == 0 {
                start_sound(g, origin, Sfx::Stnmov);
            }
            if moved == ResultKind::Crushed && !plat.crush {
                arrive(g, r, PlatKind::Down, Sfx::Pstart);
            } else if moved == ResultKind::Pastdest {
                arrive(g, r, PlatKind::Waiting, Sfx::Pstop);
                if plat.kind != PlatAction::PerpetualRaise {
                    remove_active_plat(g, r);
                }
            }
        }
        PlatKind::Down => {
            let moved = think_move_plane(
                g,
                plat.sector,
                plat.speed,
                plat.low,
                false,
                Plane::Floor,
                Direction::Down,
            );
            if moved == ResultKind::Pastdest {
                arrive(g, r, PlatKind::Waiting, Sfx::Pstop);
            }
        }
        PlatKind::Waiting => {
            let floor = g.world.level[plat.sector].floor_height;
            let plat = g.world.thinkers.plat_mut(r);
            plat.count -= 1;
            if plat.count == 0 {
                plat.status = if floor == plat.low {
                    PlatKind::Up
                } else {
                    PlatKind::Down
                };
                start_sound(g, origin, Sfx::Pstart);
            }
        }
        PlatKind::InStasis => {}
    }
}

/// Ends a movement: starts the wait and goes on to `status`.
fn arrive(g: &mut Sim, r: SpecialRef, status: PlatKind, sound: Sfx) {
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
    kind: PlatAction,
    amount: i32,
) -> (Plat, Sfx) {
    if matches!(
        kind,
        PlatAction::RaiseAndChange | PlatAction::RaiseToNearestAndChange
    ) {
        let front = g.world.level.sides[g.world.level[line].side(0)].sector;
        g.world.level[sector].floor_flat = g.world.level[front].floor_flat;
    }
    let level = &g.world.level;
    let floor = level[sector].floor_height;
    let lowest = || find_lowest_floor_surrounding(level, sector).min(floor);
    let (speed, low, high, wait, status, sound) = match kind {
        PlatAction::RaiseToNearestAndChange => (
            PLAT_SPEED / 2,
            Fixed(0),
            find_next_highest_floor(level, sector),
            0,
            PlatKind::Up,
            Sfx::Stnmov,
        ),
        PlatAction::RaiseAndChange => (
            PLAT_SPEED / 2,
            Fixed(0),
            floor + amount * FRACUNIT,
            0,
            PlatKind::Up,
            Sfx::Stnmov,
        ),
        PlatAction::DownWaitUpStay => (
            Fixed(PLAT_SPEED.0 * 4),
            lowest(),
            floor,
            PLAT_WAIT,
            PlatKind::Down,
            Sfx::Pstart,
        ),
        PlatAction::BlazeDwus => (
            Fixed(PLAT_SPEED.0 * 8),
            lowest(),
            floor,
            PLAT_WAIT,
            PlatKind::Down,
            Sfx::Pstart,
        ),
        PlatAction::PerpetualRaise => {
            let low = lowest();
            let high = find_highest_floor_surrounding(level, sector).max(floor);
            let status = if play_random(g) & 1 == 0 {
                PlatKind::Up
            } else {
                PlatKind::Down
            };
            (PLAT_SPEED, low, high, PLAT_WAIT, status, Sfx::Pstart)
        }
    };
    if kind == PlatAction::RaiseToNearestAndChange {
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
        old_status: PlatKind::Up,
        crush: false,
        tag: g.world.level[line].tag,
        kind,
    };
    (plat, sound)
}

/// Starts a platform in every sector with the tag of `line` that has no special running; false
/// if there was none.
pub fn start_platforms(g: &mut Sim, line: LineRef, kind: PlatAction, amount: i32) -> bool {
    let tag = g.world.level[line].tag;
    if kind == PlatAction::PerpetualRaise {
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
        let plat = g.world.thinkers.plat_mut(r);
        if plat.tag == tag && plat.status == PlatKind::InStasis {
            plat.status = plat.old_status;
            g.world.thinkers.set_stasis(r, false);
        }
    }
}

/// Stops the platforms with `tag` where they are.
pub fn stop_platforms(g: &mut Sim, tag: i32) {
    for r in g.world.plats.slots.into_iter().flatten() {
        let plat = g.world.thinkers.plat_mut(r);
        if plat.status != PlatKind::InStasis && plat.tag == tag {
            plat.old_status = plat.status;
            plat.status = PlatKind::InStasis;
            g.world.thinkers.set_stasis(r, true);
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
