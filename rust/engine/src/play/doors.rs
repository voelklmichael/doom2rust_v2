//! Door thinkers and door specials (C: p_doors.c).
use crate::play::floors::{Progress, move_ceiling};
use crate::play::level::Level;
use crate::play::player::KeyColor;
use crate::play::sim::Sim;
use crate::play::surroundings::{TaggedSectors, find_lowest_ceiling_surrounding};
use crate::play::thinkers::{Thinker, ThinkerState};
use crate::prelude::*;
use crate::sound::channels::{SoundOrigin, start_sound};
use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum DoorKind {
    Normal,
    CloseThenOpen,
    Close,
    Open,
    OpenIn5Minutes,
    BlazeRaise,
    BlazeOpen,
    BlazeClose,
}

/// What a door is doing.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
enum DoorStatus {
    Closing,
    Opening,
    /// It moves again when this many tics are over.
    Waiting {
        tics: i32,
    },
    /// Waiting to open for the first time.
    Shut {
        tics: i32,
    },
}

#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct Door {
    kind: DoorKind,
    pub sector: SectorRef,
    top_height: Fixed,
    speed: Fixed,
    status: DoorStatus,
    /// Tics it stays open.
    top_wait: i32,
}

const DOOR_SPEED: Fixed = Fixed(FRACUNIT.0 * 2);
const BLAZE_SPEED: Fixed = Fixed(DOOR_SPEED.0 * 4);
/// Tics a door stays open.
const DOOR_WAIT: i32 = 150;

/// Runs a door for one tic.
pub fn think_door(g: &mut Sim, r: SpecialRef) {
    let door = g.world.thinkers.door_mut(r);
    let sound = match &mut door.status {
        DoorStatus::Closing => return close(g, r),
        DoorStatus::Opening => return open(g, r),
        DoorStatus::Waiting { tics } | DoorStatus::Shut { tics } if *tics != 1 => {
            *tics -= 1;
            return;
        }
        DoorStatus::Waiting { .. } => {
            let (status, sound) = match door.kind {
                DoorKind::BlazeRaise => (DoorStatus::Closing, Sfx::Bdcls),
                DoorKind::Normal => (DoorStatus::Closing, Sfx::Dorcls),
                _ => (DoorStatus::Opening, Sfx::Doropn),
            };
            door.status = status;
            sound
        }
        DoorStatus::Shut { .. } => {
            door.status = DoorStatus::Opening;
            door.kind = DoorKind::Normal;
            Sfx::Doropn
        }
    };
    let sector = door.sector;
    start_sound(g, SoundOrigin::sector(sector), sound);
}

/// Moves a closing door down, and does what its kind does at the floor or on something in the way.
fn close(g: &mut Sim, r: SpecialRef) {
    let door = *g.world.thinkers.door(r);
    let floor = g.world.level[door.sector].floor_height;
    let progress = move_ceiling(g, door.sector, Direction::Down, door.speed, floor, false);
    match (progress, door.kind) {
        (Progress::Arrived, DoorKind::BlazeRaise | DoorKind::BlazeClose) => {
            finish(g, r);
            start_sound(g, SoundOrigin::sector(door.sector), Sfx::Bdcls);
        }
        (Progress::Arrived, DoorKind::Normal | DoorKind::Close) => finish(g, r),
        (Progress::Arrived, DoorKind::CloseThenOpen) => {
            g.world.thinkers.door_mut(r).status = DoorStatus::Waiting { tics: 30 * TICRATE };
        }
        (Progress::Arrived, _) => {}
        // these stay down on what they hit
        (Progress::Blocked, DoorKind::BlazeClose | DoorKind::Close) => {}
        (Progress::Blocked, _) => {
            g.world.thinkers.door_mut(r).status = DoorStatus::Opening;
            start_sound(g, SoundOrigin::sector(door.sector), Sfx::Doropn);
        }
        (Progress::Moved, _) => {}
    }
}

/// Moves an opening door up, and lets it wait or ends it at the top.
fn open(g: &mut Sim, r: SpecialRef) {
    let door = *g.world.thinkers.door(r);
    let progress = move_ceiling(
        g,
        door.sector,
        Direction::Up,
        door.speed,
        door.top_height,
        false,
    );
    if progress != Progress::Arrived {
        return;
    }
    match door.kind {
        DoorKind::BlazeRaise | DoorKind::Normal => {
            let tics = door.top_wait;
            g.world.thinkers.door_mut(r).status = DoorStatus::Waiting { tics };
        }
        DoorKind::CloseThenOpen | DoorKind::BlazeOpen | DoorKind::Open => finish(g, r),
        _ => {}
    }
}

/// The door is done: its sector is free for another special.
fn finish(g: &mut Sim, r: SpecialRef) {
    let sector = g.world.thinkers.door(r).sector;
    g.world.level[sector].special_data = None;
    g.world.thinkers.remove_special(r);
}

/// The key that `special` asks for.
fn lock_of(special: LineSpecial) -> Option<KeyColor> {
    match special {
        LineSpecial::DR_DOOR_BLUE_KEY
        | LineSpecial::D1_DOOR_OPEN_BLUE_KEY
        | LineSpecial::SR_BLAZE_OPEN_BLUE_KEY
        | LineSpecial::S1_BLAZE_OPEN_BLUE_KEY => Some(KeyColor::Blue),
        LineSpecial::DR_DOOR_YELLOW_KEY
        | LineSpecial::D1_DOOR_OPEN_YELLOW_KEY
        | LineSpecial::SR_BLAZE_OPEN_YELLOW_KEY
        | LineSpecial::S1_BLAZE_OPEN_YELLOW_KEY => Some(KeyColor::Yellow),
        LineSpecial::DR_DOOR_RED_KEY
        | LineSpecial::D1_DOOR_OPEN_RED_KEY
        | LineSpecial::SR_BLAZE_OPEN_RED_KEY
        | LineSpecial::S1_BLAZE_OPEN_RED_KEY => Some(KeyColor::Red),
        _ => None,
    }
}

/// Tells the player that they need a key.
fn refuse(g: &mut Sim, player: PlayerRef, message: &'static str) {
    g.world.roster[player].message = Some(message.into());
    start_sound(g, SoundOrigin::None, Sfx::Oof);
}

/// Opens the doors with the tag of a locked switch, if `thing` is a player with the key.
pub fn start_locked_doors(g: &mut Sim, line: LineRef, kind: DoorKind, thing: MobjRef) -> bool {
    let Some(player) = g.world.thinkers[thing].player else {
        return false;
    };
    if let Some(key) = lock_of(g.world.level[line].special)
        && !g.world.roster[player].has_key(key)
    {
        let message = match key {
            KeyColor::Blue => "You need a blue key to activate this object",
            KeyColor::Yellow => "You need a yellow key to activate this object",
            KeyColor::Red => "You need a red key to activate this object",
        };
        refuse(g, player, message);
        return false;
    }
    start_doors(g, g.world.level[line].tag, kind)
}

/// The height an open door stops at: a bit below the lowest ceiling around it.
fn open_height(level: &Level, sector: SectorRef) -> Fixed {
    find_lowest_ceiling_surrounding(level, sector) - 4 * FRACUNIT
}

/// Adds a door to the thinkers and to its sector.
fn add_door(g: &mut Sim, door: Door) {
    let sector = door.sector;
    g.world.level[sector].special_data = Some(g.world.thinkers.add_special(door));
}

/// Starts a door in every sector with `tag` that has no special running; false if there was
/// none.
pub fn start_doors(g: &mut Sim, tag: i32, kind: DoorKind) -> bool {
    let mut tagged = TaggedSectors::new(tag);
    let mut started = false;
    while let Some(sector) = tagged.next_idle(&g.world.level) {
        started = true;
        let ceiling = g.world.level[sector].ceiling_height;
        let open_height = open_height(&g.world.level, sector);
        // An opening door that is open already makes no sound.
        let opens = ceiling != open_height;
        let (status, top_height, sound) = match kind {
            DoorKind::BlazeClose => (DoorStatus::Closing, open_height, Some(Sfx::Bdcls)),
            DoorKind::Close => (DoorStatus::Closing, open_height, Some(Sfx::Dorcls)),
            DoorKind::CloseThenOpen => (DoorStatus::Closing, ceiling, Some(Sfx::Dorcls)),
            DoorKind::BlazeRaise | DoorKind::BlazeOpen => (
                DoorStatus::Opening,
                open_height,
                opens.then_some(Sfx::Bdopn),
            ),
            DoorKind::Normal | DoorKind::Open => (
                DoorStatus::Opening,
                open_height,
                opens.then_some(Sfx::Doropn),
            ),
            DoorKind::OpenIn5Minutes => unreachable!("made by spawn_door_raise_in5_mins"),
        };
        let blaze = matches!(
            kind,
            DoorKind::BlazeClose | DoorKind::BlazeRaise | DoorKind::BlazeOpen
        );
        add_door(
            g,
            Door {
                kind,
                sector,
                top_height,
                speed: if blaze { BLAZE_SPEED } else { DOOR_SPEED },
                status,
                top_wait: DOOR_WAIT,
            },
        );
        if let Some(sound) = sound {
            start_sound(g, SoundOrigin::sector(sector), sound);
        }
    }
    started
}

/// Opens the door behind `line` by hand, or turns it round if it is moving.
pub fn use_door(g: &mut Sim, line: LineRef, thing: MobjRef) {
    let special = g.world.level[line].special;
    if let Some(key) = lock_of(special) {
        let Some(player) = g.world.thinkers[thing].player else {
            return;
        };
        if !g.world.roster[player].has_key(key) {
            let message = match key {
                KeyColor::Blue => "You need a blue key to open this door",
                KeyColor::Yellow => "You need a yellow key to open this door",
                KeyColor::Red => "You need a red key to open this door",
            };
            refuse(g, player, message);
            return;
        }
    }
    let sector = g.world.level.sides[g.world.level[line].side(1)].sector;
    if let Some(running) = g.world.level[sector].special_data
        && matches!(
            special,
            LineSpecial::DR_DOOR
                | LineSpecial::DR_DOOR_BLUE_KEY
                | LineSpecial::DR_DOOR_YELLOW_KEY
                | LineSpecial::DR_DOOR_RED_KEY
                | LineSpecial::DR_BLAZE_DOOR
        )
    {
        turn_round(g, running, thing);
        return;
    }
    let (kind, speed, sound) = match special {
        LineSpecial::D1_DOOR_OPEN
        | LineSpecial::D1_DOOR_OPEN_BLUE_KEY
        | LineSpecial::D1_DOOR_OPEN_RED_KEY
        | LineSpecial::D1_DOOR_OPEN_YELLOW_KEY => (DoorKind::Open, DOOR_SPEED, Sfx::Doropn),
        LineSpecial::DR_BLAZE_DOOR => (DoorKind::BlazeRaise, BLAZE_SPEED, Sfx::Bdopn),
        LineSpecial::D1_BLAZE_DOOR_OPEN => (DoorKind::BlazeOpen, BLAZE_SPEED, Sfx::Bdopn),
        _ => (DoorKind::Normal, DOOR_SPEED, Sfx::Doropn),
    };
    start_sound(g, SoundOrigin::sector(sector), sound);
    if matches!(kind, DoorKind::Open | DoorKind::BlazeOpen) {
        // works only once
        g.world.level[line].special = LineSpecial::NONE;
    }
    let top_height = open_height(&g.world.level, sector);
    add_door(
        g,
        Door {
            kind,
            sector,
            top_height,
            speed,
            status: DoorStatus::Opening,
            top_wait: DOOR_WAIT,
        },
    );
}

/// `thing` uses a door whose sector already has a special running: a closing door opens again, and
/// a player can close an opening one.
///
/// The special may be of any kind, and vanilla reads and writes it as a door. The word it takes for
/// the direction is `count` of a platform and `speed` of a ceiling; in a floor it is padding.
fn turn_round(g: &mut Sim, r: SpecialRef, thing: MobjRef) {
    let is_player = g.world[thing].player.is_some();
    let Some(slot) = g.world.thinkers.special(r) else {
        return;
    };
    let is_paused = slot.state == ThinkerState::Paused;
    let opens_again = match &mut slot.kind {
        Thinker::Door(door) => {
            if door.status == DoorStatus::Closing {
                door.status = DoorStatus::Opening;
            } else if is_player {
                door.status = DoorStatus::Closing;
            }
            return;
        }
        Thinker::Platform(platform) if platform.count == -1 => {
            platform.count = 1;
            true
        }
        Thinker::Ceiling(ceiling) if ceiling.speed == Fixed(-1) => {
            ceiling.speed = Fixed(1);
            true
        }
        _ if !is_player => return,
        Thinker::Platform(platform) if is_paused => {
            platform.count = -1;
            false
        }
        Thinker::Platform(platform) => {
            platform.wait = -1;
            return;
        }
        Thinker::Ceiling(ceiling) => {
            ceiling.speed = Fixed(-1);
            false
        }
        Thinker::Floor(floor) => {
            floor.texture = usize::MAX;
            false
        }
        _ => false,
    };
    if !opens_again {
        g.requests
            .warnings
            .push("EV_VerticalDoor: Tried to close something that wasn't a door.".to_string());
    }
}

/// A door that closes 30 seconds into the level.
pub fn spawn_door_closing_in_30_seconds(g: &mut Sim, sector: SectorRef) {
    g.world.level[sector].special = SectorSpecial::NONE;
    add_door(
        g,
        Door {
            kind: DoorKind::Normal,
            sector,
            top_height: Fixed(0),
            speed: DOOR_SPEED,
            status: DoorStatus::Waiting { tics: 30 * TICRATE },
            top_wait: 0,
        },
    );
}

/// A door that opens 5 minutes into the level.
pub fn spawn_door_opening_in_5_minutes(g: &mut Sim, sector: SectorRef) {
    g.world.level[sector].special = SectorSpecial::NONE;
    let top_height = open_height(&g.world.level, sector);
    add_door(
        g,
        Door {
            kind: DoorKind::OpenIn5Minutes,
            sector,
            top_height,
            speed: DOOR_SPEED,
            status: DoorStatus::Shut {
                tics: 5 * 60 * TICRATE,
            },
            top_wait: DOOR_WAIT,
        },
    );
}
