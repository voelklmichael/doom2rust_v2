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
enum PlatformStatus {
    Up,
    Down,
    Waiting,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum PlatformKind {
    PerpetualRaise,
    DownWaitUpStay,
    RaiseAndChange,
    RaiseToNearestAndChange,
    BlazeDownWaitUpStay,
}

#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct Platform {
    pub sector: SectorRef,
    pub speed: Fixed,
    pub low: Fixed,
    pub high: Fixed,
    pub wait: i32,
    pub count: i32,
    status: PlatformStatus,
    pub crush: bool,
    pub tag: i32,
    pub kind: PlatformKind,
}

const PLATFORM_SPEED: Fixed = FRACUNIT;
/// Tics a lift stays where it arrived.
const PLATFORM_WAIT: i32 = 3 * TICRATE;
/// Vanilla limit of platforms at once.
const MAX_PLATFORMS: usize = 30;

impl PlatformKind {
    /// Whether it takes over the flat in front of the line.
    fn changes_floor(self) -> bool {
        matches!(self, Self::RaiseAndChange | Self::RaiseToNearestAndChange)
    }
}

/// Runs a platform for one tic.
pub fn think_platform(g: &mut Sim, r: SpecialRef) {
    let platform = *g.world.thinkers.platform(r);
    let origin = SoundOrigin::sector(platform.sector);
    match platform.status {
        PlatformStatus::Up => {
            let progress = move_floor(
                g,
                platform.sector,
                Direction::Up,
                platform.speed,
                platform.high,
                platform.crush,
            );
            if platform.kind.changes_floor() && g.world.thinkers.level_time & 7 == 0 {
                start_sound(g, origin, Sfx::Stnmov);
            }
            if progress == Progress::Blocked && !platform.crush {
                arrive(g, r, PlatformStatus::Down, Sfx::Pstart);
            } else if progress == Progress::Arrived {
                arrive(g, r, PlatformStatus::Waiting, Sfx::Pstop);
                if platform.kind != PlatformKind::PerpetualRaise {
                    remove_active_platform(g, r);
                }
            }
        }
        PlatformStatus::Down => {
            let progress = move_floor(
                g,
                platform.sector,
                Direction::Down,
                platform.speed,
                platform.low,
                false,
            );
            if progress == Progress::Arrived {
                arrive(g, r, PlatformStatus::Waiting, Sfx::Pstop);
            }
        }
        PlatformStatus::Waiting => {
            let floor = g.world.level[platform.sector].floor_height;
            let platform = g.world.thinkers.platform_mut(r);
            platform.count -= 1;
            if platform.count == 0 {
                platform.status = if floor == platform.low {
                    PlatformStatus::Up
                } else {
                    PlatformStatus::Down
                };
                start_sound(g, origin, Sfx::Pstart);
            }
        }
    }
}

/// Ends a movement: starts the wait and goes on to `status`.
fn arrive(g: &mut Sim, r: SpecialRef, status: PlatformStatus, sound: Sfx) {
    let platform = g.world.thinkers.platform_mut(r);
    platform.count = platform.wait;
    platform.status = status;
    let sector = platform.sector;
    start_sound(g, SoundOrigin::sector(sector), sound);
}

/// A platform for `sector` and the sound it starts with. The kinds that change the floor take the
/// flat in front of `line` right away. `amount` is how far `RaiseAndChange` goes, in map units.
fn new_platform(
    g: &mut Sim,
    line: LineRef,
    sector: SectorRef,
    kind: PlatformKind,
    amount: i32,
) -> (Platform, Sfx) {
    if kind.changes_floor() {
        let front = g.world.level.sides[g.world.level[line].side(0)].sector;
        g.world.level[sector].floor_flat = g.world.level[front].floor_flat;
    }
    let level = &g.world.level;
    let floor = level[sector].floor_height;
    let lowest = || find_lowest_floor_surrounding(level, sector).min(floor);
    let (speed, low, high, wait, status, sound) = match kind {
        PlatformKind::RaiseToNearestAndChange => (
            PLATFORM_SPEED / 2,
            Fixed(0),
            find_next_highest_floor(level, sector),
            0,
            PlatformStatus::Up,
            Sfx::Stnmov,
        ),
        PlatformKind::RaiseAndChange => (
            PLATFORM_SPEED / 2,
            Fixed(0),
            floor + amount * FRACUNIT,
            0,
            PlatformStatus::Up,
            Sfx::Stnmov,
        ),
        PlatformKind::DownWaitUpStay => (
            Fixed(PLATFORM_SPEED.0 * 4),
            lowest(),
            floor,
            PLATFORM_WAIT,
            PlatformStatus::Down,
            Sfx::Pstart,
        ),
        PlatformKind::BlazeDownWaitUpStay => (
            Fixed(PLATFORM_SPEED.0 * 8),
            lowest(),
            floor,
            PLATFORM_WAIT,
            PlatformStatus::Down,
            Sfx::Pstart,
        ),
        PlatformKind::PerpetualRaise => {
            let low = lowest();
            let high = find_highest_floor_surrounding(level, sector).max(floor);
            let status = if play_random(g) & 1 == 0 {
                PlatformStatus::Up
            } else {
                PlatformStatus::Down
            };
            (
                PLATFORM_SPEED,
                low,
                high,
                PLATFORM_WAIT,
                status,
                Sfx::Pstart,
            )
        }
    };
    if kind == PlatformKind::RaiseToNearestAndChange {
        g.world.level[sector].special = SectorSpecial::NONE;
    }
    let platform = Platform {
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
    (platform, sound)
}

/// Starts a platform in every sector with the tag of `line` that has no special running; false
/// if there was none.
pub fn start_platforms(g: &mut Sim, line: LineRef, kind: PlatformKind, amount: i32) -> bool {
    let tag = g.world.level[line].tag;
    if kind == PlatformKind::PerpetualRaise {
        resume_platforms(g, tag);
    }
    let mut tagged = TaggedSectors::new(tag);
    let mut started = false;
    while let Some(sector) = tagged.next_idle(&g.world.level) {
        started = true;
        let (platform, sound) = new_platform(g, line, sector, kind, amount);
        let platform = g.world.thinkers.add_special(platform);
        g.world.level[sector].special_data = Some(platform);
        start_sound(g, SoundOrigin::sector(sector), sound);
        g.world.platforms.add(platform);
    }
    started
}

/// Lets the stopped platforms with `tag` go on.
fn resume_platforms(g: &mut Sim, tag: i32) {
    for r in g.world.platforms.slots.into_iter().flatten() {
        if g.world.thinkers.platform(r).tag == tag {
            g.world.thinkers.set_paused(r, false);
        }
    }
}

/// Stops the platforms with `tag` where they are.
pub fn stop_platforms(g: &mut Sim, tag: i32) {
    for r in g.world.platforms.slots.into_iter().flatten() {
        if g.world.thinkers.platform(r).tag == tag {
            g.world.thinkers.set_paused(r, true);
        }
    }
}

/// The platform is done: its sector is free for another special.
fn remove_active_platform(g: &mut Sim, r: SpecialRef) {
    let mut slots = g.world.platforms.slots.iter_mut();
    let slot = slots.find(|slot| **slot == Some(r));
    *slot.expect("an active platform has a slot") = None;
    let sector = g.world.thinkers.platform(r).sector;
    g.world.level[sector].special_data = None;
    g.world.thinkers.remove_special(r);
}

/// The platforms that can be stopped and resumed.
pub struct ActivePlatforms {
    slots: [Option<SpecialRef>; MAX_PLATFORMS],
}
impl ActivePlatforms {
    pub const fn new() -> Self {
        Self {
            slots: [None; MAX_PLATFORMS],
        }
    }
    /// Takes `platform` into the first free slot.
    pub fn add(&mut self, platform: SpecialRef) {
        let slot = self.slots.iter_mut().find(|slot| slot.is_none());
        *slot.expect("no more platforms!") = Some(platform);
    }
    /// Forgets all of them.
    pub fn clear(&mut self) {
        self.slots.fill(None);
    }
}
