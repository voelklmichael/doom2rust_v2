//! Door thinkers and door specials (C: p_doors.c).
use crate::p_floor::think_move_plane;
use crate::p_setup::Level;
use crate::p_spec::{find_lowest_ceiling_surrounding, find_sector_from_line_tag};
use crate::p_tick::{remove_special, special_kind, Sched, SpecialKind};
use crate::s_sound::{s_start_sound, SoundOrigin};
use crate::sim::Sim;
use crate::types::*;

const DOOR_SPEED: Fixed = Fixed(FRACUNIT.0 * 2);
const BLAZE_SPEED: Fixed = Fixed(DOOR_SPEED.0 * 4);
/// Tics a door stays open.
const DOOR_WAIT: i32 = 150;

/// Runs a door for one tic.
pub fn think_vertical_door(g: &mut Sim, r: SpecialRef) {
    let door = g.world.thinkers.door_mut(r);
    match door.direction {
        Direction::Still => {
            door.topcountdown -= 1;
            if door.topcountdown != 0 {
                return;
            }
            let (direction, sound) = match door.type_0 {
                DoorKind::BlazeRaise => (Direction::Down, SFX_BDCLS),
                DoorKind::Normal => (Direction::Down, SFX_DORCLS),
                DoorKind::Close30thenOpen => (Direction::Up, SFX_DOROPN),
                _ => return,
            };
            door.direction = direction;
            let sector = door.sector;
            s_start_sound(g, SoundOrigin::sector(sector), sound);
        }
        Direction::InitialWait => {
            door.topcountdown -= 1;
            if door.topcountdown == 0 && door.type_0 == DoorKind::RaiseIn5mins {
                door.direction = Direction::Up;
                door.type_0 = DoorKind::Normal;
                let sector = door.sector;
                s_start_sound(g, SoundOrigin::sector(sector), SFX_DOROPN);
            }
        }
        Direction::Down => close(g, r),
        Direction::Up => open(g, r),
    }
}

/// Moves a closing door down, and does what its kind does at the floor or on something in the way.
fn close(g: &mut Sim, r: SpecialRef) {
    let door = *g.world.thinkers.door(r);
    let floor = g.world.level[door.sector].floorheight;
    let moved = think_move_plane(
        g,
        door.sector,
        door.speed,
        floor,
        false,
        Plane::Ceiling,
        Direction::Down,
    );
    match (moved, door.type_0) {
        (ResultKind::Pastdest, DoorKind::BlazeRaise | DoorKind::BlazeClose) => {
            finish(g, r);
            s_start_sound(g, SoundOrigin::sector(door.sector), SFX_BDCLS);
        }
        (ResultKind::Pastdest, DoorKind::Normal | DoorKind::Close) => finish(g, r),
        (ResultKind::Pastdest, DoorKind::Close30thenOpen) => {
            let door = g.world.thinkers.door_mut(r);
            door.direction = Direction::Still;
            door.topcountdown = TICRATE * 30;
        }
        (ResultKind::Pastdest, _) => {}
        // these stay down on what they hit
        (ResultKind::Crushed, DoorKind::BlazeClose | DoorKind::Close) => {}
        (ResultKind::Crushed, _) => {
            g.world.thinkers.door_mut(r).direction = Direction::Up;
            s_start_sound(g, SoundOrigin::sector(door.sector), SFX_DOROPN);
        }
        (ResultKind::Moved, _) => {}
    }
}

/// Moves an opening door up, and lets it wait or ends it at the top.
fn open(g: &mut Sim, r: SpecialRef) {
    let door = *g.world.thinkers.door(r);
    let moved = think_move_plane(
        g,
        door.sector,
        door.speed,
        door.topheight,
        false,
        Plane::Ceiling,
        Direction::Up,
    );
    if moved != ResultKind::Pastdest {
        return;
    }
    match door.type_0 {
        DoorKind::BlazeRaise | DoorKind::Normal => {
            let door = g.world.thinkers.door_mut(r);
            door.direction = Direction::Still;
            door.topcountdown = door.topwait;
        }
        DoorKind::Close30thenOpen | DoorKind::BlazeOpen | DoorKind::Open => finish(g, r),
        _ => {}
    }
}

/// The door is done: its sector is free for another special.
fn finish(g: &mut Sim, r: SpecialRef) {
    let sector = g.world.thinkers.door(r).sector;
    g.world.level[sector].specialdata = SpecialRef::NONE;
    remove_special(g, r);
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
    g.world.roster[player].message = Some(message);
    s_start_sound(g, SoundOrigin::None, SFX_OOF);
}

/// Opens the doors with the tag of a locked switch, if `thing` is a player with the key.
pub fn ev_do_locked_door(g: &mut Sim, line: LineRef, kind: DoorKind, thing: MobjRef) -> bool {
    let player = g.world.thinkers[thing].player;
    if player.is_none() {
        return false;
    }
    if let Some(key) = lock_of(g.world.level[line].special) {
        if !g.world.roster[player].has_key(key) {
            let message = match key {
                KeyColor::Blue => "You need a blue key to activate this object",
                KeyColor::Yellow => "You need a yellow key to activate this object",
                KeyColor::Red => "You need a red key to activate this object",
            };
            refuse(g, player, message);
            return false;
        }
    }
    ev_do_door(g, line, kind)
}

/// The height an open door stops at: a bit below the lowest ceiling around it.
fn open_height(level: &Level, sector: SectorRef) -> Fixed {
    find_lowest_ceiling_surrounding(level, sector) - 4 * FRACUNIT
}

/// Adds a door to the thinkers and to its sector.
fn add_door(g: &mut Sim, door: Door) {
    let sector = door.sector;
    g.world.level[sector].specialdata = g.world.thinkers.add_special(door);
}

/// Starts a door in every sector with the tag of `line` that has no special running; false if
/// there was none.
pub fn ev_do_door(g: &mut Sim, line: LineRef, kind: DoorKind) -> bool {
    let mut started = false;
    let mut after = None;
    while let Some(sector) = find_sector_from_line_tag(g, line, after) {
        after = Some(sector);
        if !g.world.level[sector].specialdata.is_none() {
            continue;
        }
        started = true;
        let ceiling = g.world.level[sector].ceilingheight;
        let open_height = open_height(&g.world.level, sector);
        // An opening door that is open already makes no sound.
        let opens = ceiling != open_height;
        let (direction, topheight, sound) = match kind {
            DoorKind::BlazeClose => (Direction::Down, open_height, Some(SFX_BDCLS)),
            DoorKind::Close => (Direction::Down, open_height, Some(SFX_DORCLS)),
            DoorKind::Close30thenOpen => (Direction::Down, ceiling, Some(SFX_DORCLS)),
            DoorKind::BlazeRaise | DoorKind::BlazeOpen => {
                (Direction::Up, open_height, opens.then_some(SFX_BDOPN))
            }
            DoorKind::Normal | DoorKind::Open => {
                (Direction::Up, open_height, opens.then_some(SFX_DOROPN))
            }
            DoorKind::RaiseIn5mins => (Direction::Still, Fixed(0), None),
        };
        let blaze = matches!(
            kind,
            DoorKind::BlazeClose | DoorKind::BlazeRaise | DoorKind::BlazeOpen
        );
        add_door(
            g,
            Door {
                type_0: kind,
                sector,
                topheight,
                speed: if blaze { BLAZE_SPEED } else { DOOR_SPEED },
                direction,
                topwait: DOOR_WAIT,
                topcountdown: 0,
            },
        );
        if let Some(sound) = sound {
            s_start_sound(g, SoundOrigin::sector(sector), sound);
        }
    }
    started
}

/// Opens the door behind `line` by hand, or turns it round if it is moving.
pub fn ev_vertical_door(g: &mut Sim, line: LineRef, thing: MobjRef) {
    let special = g.world.level[line].special;
    if let Some(key) = lock_of(special) {
        let player = g.world.thinkers[thing].player;
        if player.is_none() {
            return;
        }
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
    let running = g.world.level[sector].specialdata;
    if !running.is_none()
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
        | LineSpecial::D1_DOOR_OPEN_YELLOW_KEY => (DoorKind::Open, DOOR_SPEED, SFX_DOROPN),
        LineSpecial::DR_BLAZE_DOOR => (DoorKind::BlazeRaise, BLAZE_SPEED, SFX_BDOPN),
        LineSpecial::D1_BLAZE_DOOR_OPEN => (DoorKind::BlazeOpen, BLAZE_SPEED, SFX_BDOPN),
        _ => (DoorKind::Normal, DOOR_SPEED, SFX_DOROPN),
    };
    s_start_sound(g, SoundOrigin::sector(sector), sound);
    if matches!(kind, DoorKind::Open | DoorKind::BlazeOpen) {
        // works only once
        g.world.level[line].special = LineSpecial::NONE;
    }
    let topheight = open_height(&g.world.level, sector);
    add_door(
        g,
        Door {
            type_0: kind,
            sector,
            topheight,
            speed,
            direction: Direction::Up,
            topwait: DOOR_WAIT,
            topcountdown: 0,
        },
    );
}

/// `thing` uses a door whose sector already has a special running: a closing door opens again, and
/// a player can close an opening one.
///
/// The special may be of any kind, and vanilla reads and writes it as a door. The word it takes for
/// the direction is `count` of a plat and `speed` of a ceiling; in a floor it is padding.
fn turn_round(g: &mut Sim, r: SpecialRef, thing: MobjRef) {
    let (kind, sched) = special_kind(&mut g.world.thinkers, r);
    let thinkers = &mut g.world.thinkers;
    let closing = match kind {
        SpecialKind::Door => thinkers.door(r).direction == Direction::Down,
        SpecialKind::Plat => thinkers.plat(r).count == -1,
        SpecialKind::Ceiling => thinkers.ceiling(r).speed.0 == -1,
        SpecialKind::Floor | SpecialKind::Other => false,
    };
    if !closing && thinkers[thing].player.is_none() {
        return;
    }
    match kind {
        SpecialKind::Door => {
            thinkers.door_mut(r).direction = if closing {
                Direction::Up
            } else {
                Direction::Down
            };
            return;
        }
        SpecialKind::Plat if closing => thinkers.plat_mut(r).count = 1,
        SpecialKind::Plat if sched != Sched::Stasis => {
            thinkers.plat_mut(r).wait = -1;
            return;
        }
        SpecialKind::Plat => thinkers.plat_mut(r).count = -1,
        SpecialKind::Ceiling => {
            thinkers.ceiling_mut(r).speed = Fixed(if closing { 1 } else { -1 });
        }
        SpecialKind::Floor => thinkers.floor_mut(r).texture = -1_i32 as usize,
        SpecialKind::Other => {}
    }
    if !closing {
        host_eprintln!(
            g,
            "EV_VerticalDoor: Tried to close something that wasn't a door."
        );
    }
}

/// A door that closes 30 seconds into the level.
pub fn spawn_door_close_in30(g: &mut Sim, sector: SectorRef) {
    g.world.level[sector].special = SectorSpecial::NONE;
    add_door(
        g,
        Door {
            type_0: DoorKind::Normal,
            sector,
            topheight: Fixed(0),
            speed: DOOR_SPEED,
            direction: Direction::Still,
            topwait: 0,
            topcountdown: 30 * TICRATE,
        },
    );
}

/// A door that opens 5 minutes into the level.
pub fn spawn_door_raise_in5_mins(g: &mut Sim, sector: SectorRef) {
    g.world.level[sector].special = SectorSpecial::NONE;
    let topheight = open_height(&g.world.level, sector);
    add_door(
        g,
        Door {
            type_0: DoorKind::RaiseIn5mins,
            sector,
            topheight,
            speed: DOOR_SPEED,
            direction: Direction::InitialWait,
            topwait: DOOR_WAIT,
            topcountdown: 5 * 60 * TICRATE,
        },
    );
}

pub const SFX_BDCLS: SfxId = 89;
pub const SFX_BDOPN: SfxId = 88;
pub const SFX_DORCLS: SfxId = 21;
pub const SFX_DOROPN: SfxId = 20;
