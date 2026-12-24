//! Door thinkers and door specials (C: p_doors.c).
use crate::p_floor::think_move_plane;
use crate::p_spec::{find_lowest_ceiling_surrounding, find_sector_from_line_tag};
use crate::p_tick::{add_special, remove_special, special_kind, Sched, SpecialKind};
use crate::s_sound::{s_start_sound, SoundOrigin};
use crate::sim::Sim;
use crate::types::SectorRef;
use crate::types::SpecialRef;
use crate::types::*;
pub fn think_vertical_door(g: &mut Sim, door: SpecialRef) {
    let res: ResultKind;
    match g.world.thinkers.door(door).direction {
        Direction::Still => {
            g.world.thinkers.door_mut(door).topcountdown -= 1;
            if g.world.thinkers.door(door).topcountdown == 0 {
                match g.world.thinkers.door(door).type_0 {
                    DoorKind::BlazeRaise => {
                        g.world.thinkers.door_mut(door).direction = Direction::Down;
                        s_start_sound(
                            g,
                            SoundOrigin::sector(g.world.thinkers.door(door).sector),
                            SFX_BDCLS,
                        );
                    }
                    DoorKind::Normal => {
                        g.world.thinkers.door_mut(door).direction = Direction::Down;
                        s_start_sound(
                            g,
                            SoundOrigin::sector(g.world.thinkers.door(door).sector),
                            SFX_DORCLS,
                        );
                    }
                    DoorKind::Close30thenOpen => {
                        g.world.thinkers.door_mut(door).direction = Direction::Up;
                        s_start_sound(
                            g,
                            SoundOrigin::sector(g.world.thinkers.door(door).sector),
                            SFX_DOROPN,
                        );
                    }
                    _ => {}
                }
            }
        }
        Direction::InitialWait => {
            g.world.thinkers.door_mut(door).topcountdown -= 1;
            if g.world.thinkers.door(door).topcountdown == 0
                && g.world.thinkers.door(door).type_0 == DoorKind::RaiseIn5mins
            {
                g.world.thinkers.door_mut(door).direction = Direction::Up;
                g.world.thinkers.door_mut(door).type_0 = DoorKind::Normal;
                s_start_sound(
                    g,
                    SoundOrigin::sector(g.world.thinkers.door(door).sector),
                    SFX_DOROPN,
                );
            }
        }
        Direction::Down => {
            res = think_move_plane(
                g,
                g.world.thinkers.door(door).sector,
                g.world.thinkers.door(door).speed,
                (g.world.thinkers.door(door).sector)
                    .get(&g.world.level)
                    .floorheight,
                false,
                Plane::Ceiling,
                g.world.thinkers.door(door).direction,
            );
            if res == ResultKind::Pastdest {
                match g.world.thinkers.door(door).type_0 {
                    DoorKind::BlazeRaise | DoorKind::BlazeClose => {
                        (g.world.thinkers.door(door).sector)
                            .get_mut(&mut g.world.level)
                            .specialdata = SpecialRef::NONE;
                        remove_special(g, door);
                        s_start_sound(
                            g,
                            SoundOrigin::sector(g.world.thinkers.door(door).sector),
                            SFX_BDCLS,
                        );
                    }
                    DoorKind::Normal | DoorKind::Close => {
                        (g.world.thinkers.door(door).sector)
                            .get_mut(&mut g.world.level)
                            .specialdata = SpecialRef::NONE;
                        remove_special(g, door);
                    }
                    DoorKind::Close30thenOpen => {
                        g.world.thinkers.door_mut(door).direction = Direction::Still;
                        g.world.thinkers.door_mut(door).topcountdown = TICRATE * 30;
                    }
                    _ => {}
                }
            } else if res == ResultKind::Crushed {
                match g.world.thinkers.door(door).type_0 {
                    DoorKind::BlazeClose | DoorKind::Close => {}
                    _ => {
                        g.world.thinkers.door_mut(door).direction = Direction::Up;
                        s_start_sound(
                            g,
                            SoundOrigin::sector(g.world.thinkers.door(door).sector),
                            SFX_DOROPN,
                        );
                    }
                }
            }
        }
        Direction::Up => {
            res = think_move_plane(
                g,
                g.world.thinkers.door(door).sector,
                g.world.thinkers.door(door).speed,
                g.world.thinkers.door(door).topheight,
                false,
                Plane::Ceiling,
                g.world.thinkers.door(door).direction,
            );
            if res == ResultKind::Pastdest {
                match g.world.thinkers.door(door).type_0 {
                    DoorKind::BlazeRaise | DoorKind::Normal => {
                        g.world.thinkers.door_mut(door).direction = Direction::Still;
                        g.world.thinkers.door_mut(door).topcountdown =
                            g.world.thinkers.door(door).topwait;
                    }
                    DoorKind::Close30thenOpen | DoorKind::BlazeOpen | DoorKind::Open => {
                        (g.world.thinkers.door(door).sector)
                            .get_mut(&mut g.world.level)
                            .specialdata = SpecialRef::NONE;
                        remove_special(g, door);
                    }
                    _ => {}
                }
            }
        }
    };
}
pub fn ev_do_locked_door(g: &mut Sim, line: LineRef, type_0: DoorKind, thing: MobjRef) -> bool {
    let p: PlayerRef = g.world.thinkers.mobj(thing).player;
    if p.is_none() {
        return false;
    }
    match line.get(&g.world.level).special {
        LineSpecial::SR_BLAZE_OPEN_BLUE_KEY | LineSpecial::S1_BLAZE_OPEN_BLUE_KEY => {
            if p.is_none() {
                return false;
            }
            if !p.get(&g.world.roster).cards[Card::Bluecard]
                && !p.get(&g.world.roster).cards[Card::Blueskull]
            {
                p.get_mut(&mut g.world.roster).message =
                    Some("You need a blue key to activate this object");
                s_start_sound(g, SoundOrigin::None, SFX_OOF);
                return false;
            }
        }
        LineSpecial::SR_BLAZE_OPEN_RED_KEY | LineSpecial::S1_BLAZE_OPEN_RED_KEY => {
            if p.is_none() {
                return false;
            }
            if !p.get(&g.world.roster).cards[Card::Redcard]
                && !p.get(&g.world.roster).cards[Card::Redskull]
            {
                p.get_mut(&mut g.world.roster).message =
                    Some("You need a red key to activate this object");
                s_start_sound(g, SoundOrigin::None, SFX_OOF);
                return false;
            }
        }
        LineSpecial::SR_BLAZE_OPEN_YELLOW_KEY | LineSpecial::S1_BLAZE_OPEN_YELLOW_KEY => {
            if p.is_none() {
                return false;
            }
            if !p.get(&g.world.roster).cards[Card::Yellowcard]
                && !p.get(&g.world.roster).cards[Card::Yellowskull]
            {
                p.get_mut(&mut g.world.roster).message =
                    Some("You need a yellow key to activate this object");
                s_start_sound(g, SoundOrigin::None, SFX_OOF);
                return false;
            }
        }
        _ => {}
    }
    ev_do_door(g, line, type_0)
}
pub fn ev_do_door(g: &mut Sim, line: LineRef, type_0: DoorKind) -> bool {
    let mut secnum: Option<SectorRef> = None;
    let mut rtn = false;
    loop {
        secnum = find_sector_from_line_tag(g, line, secnum);
        let Some(found) = secnum else {
            break;
        };
        let sec: SectorRef = found;
        if !sec.get(&g.world.level).specialdata.is_none() {
            continue;
        }
        rtn = true;
        let door: SpecialRef = add_special::<Door>(g);
        sec.get_mut(&mut g.world.level).specialdata = door;
        g.world.thinkers.door_mut(door).sector = sec;
        g.world.thinkers.door_mut(door).type_0 = type_0;
        g.world.thinkers.door_mut(door).topwait = VDOORWAIT;
        g.world.thinkers.door_mut(door).speed = FRACUNIT * 2;
        match type_0 {
            DoorKind::BlazeClose => {
                g.world.thinkers.door_mut(door).topheight =
                    find_lowest_ceiling_surrounding(&g.world.level, sec);
                g.world.thinkers.door_mut(door).topheight -= 4 * FRACUNIT;
                g.world.thinkers.door_mut(door).direction = Direction::Down;
                g.world.thinkers.door_mut(door).speed = FRACUNIT * 2 * 4;
                s_start_sound(
                    g,
                    SoundOrigin::sector(g.world.thinkers.door(door).sector),
                    SFX_BDCLS,
                );
            }
            DoorKind::Close => {
                g.world.thinkers.door_mut(door).topheight =
                    find_lowest_ceiling_surrounding(&g.world.level, sec);
                g.world.thinkers.door_mut(door).topheight -= 4 * FRACUNIT;
                g.world.thinkers.door_mut(door).direction = Direction::Down;
                s_start_sound(
                    g,
                    SoundOrigin::sector(g.world.thinkers.door(door).sector),
                    SFX_DORCLS,
                );
            }
            DoorKind::Close30thenOpen => {
                g.world.thinkers.door_mut(door).topheight = sec.get(&g.world.level).ceilingheight;
                g.world.thinkers.door_mut(door).direction = Direction::Down;
                s_start_sound(
                    g,
                    SoundOrigin::sector(g.world.thinkers.door(door).sector),
                    SFX_DORCLS,
                );
            }
            DoorKind::BlazeRaise | DoorKind::BlazeOpen => {
                g.world.thinkers.door_mut(door).direction = Direction::Up;
                g.world.thinkers.door_mut(door).topheight =
                    find_lowest_ceiling_surrounding(&g.world.level, sec);
                g.world.thinkers.door_mut(door).topheight -= 4 * FRACUNIT;
                g.world.thinkers.door_mut(door).speed = FRACUNIT * 2 * 4;
                if g.world.thinkers.door(door).topheight != sec.get(&g.world.level).ceilingheight {
                    s_start_sound(
                        g,
                        SoundOrigin::sector(g.world.thinkers.door(door).sector),
                        SFX_BDOPN,
                    );
                }
            }
            DoorKind::Normal | DoorKind::Open => {
                g.world.thinkers.door_mut(door).direction = Direction::Up;
                g.world.thinkers.door_mut(door).topheight =
                    find_lowest_ceiling_surrounding(&g.world.level, sec);
                g.world.thinkers.door_mut(door).topheight -= 4 * FRACUNIT;
                if g.world.thinkers.door(door).topheight != sec.get(&g.world.level).ceilingheight {
                    s_start_sound(
                        g,
                        SoundOrigin::sector(g.world.thinkers.door(door).sector),
                        SFX_DOROPN,
                    );
                }
            }
            _ => {}
        }
    }
    rtn
}
pub fn ev_vertical_door(g: &mut Sim, line: LineRef, thing: MobjRef) {
    let mut door: SpecialRef;

    let side: i32 = 0;
    let player: PlayerRef = g.world.thinkers.mobj(thing).player;
    match line.get(&g.world.level).special {
        LineSpecial::DR_DOOR_BLUE_KEY | LineSpecial::D1_DOOR_OPEN_BLUE_KEY => {
            if player.is_none() {
                return;
            }
            if !player.get(&g.world.roster).cards[Card::Bluecard]
                && !player.get(&g.world.roster).cards[Card::Blueskull]
            {
                player.get_mut(&mut g.world.roster).message =
                    Some("You need a blue key to open this door");
                s_start_sound(g, SoundOrigin::None, SFX_OOF);
                return;
            }
        }
        LineSpecial::DR_DOOR_YELLOW_KEY | LineSpecial::D1_DOOR_OPEN_YELLOW_KEY => {
            if player.is_none() {
                return;
            }
            if !player.get(&g.world.roster).cards[Card::Yellowcard]
                && !player.get(&g.world.roster).cards[Card::Yellowskull]
            {
                player.get_mut(&mut g.world.roster).message =
                    Some("You need a yellow key to open this door");
                s_start_sound(g, SoundOrigin::None, SFX_OOF);
                return;
            }
        }
        LineSpecial::DR_DOOR_RED_KEY | LineSpecial::D1_DOOR_OPEN_RED_KEY => {
            if player.is_none() {
                return;
            }
            if !player.get(&g.world.roster).cards[Card::Redcard]
                && !player.get(&g.world.roster).cards[Card::Redskull]
            {
                player.get_mut(&mut g.world.roster).message =
                    Some("You need a red key to open this door");
                s_start_sound(g, SoundOrigin::None, SFX_OOF);
                return;
            }
        }
        _ => {}
    }
    let sec: SectorRef =
        g.world.level.sides[line.get(&g.world.level).side((side ^ 1) as usize)].sector;
    if !sec.get(&g.world.level).specialdata.is_none() {
        door = sec.get(&g.world.level).specialdata;
        match line.get(&g.world.level).special {
            LineSpecial::DR_DOOR
            | LineSpecial::DR_DOOR_BLUE_KEY
            | LineSpecial::DR_DOOR_YELLOW_KEY
            | LineSpecial::DR_DOOR_RED_KEY
            | LineSpecial::DR_BLAZE_DOOR => {
                // `specialdata` may be any kind of special (vanilla reads/writes it as a door).
                // The word vanilla reads as `door->direction` (C offset 48) is `direction` of a door,
                // `count` of a plat and `speed` of a ceiling; for a floor it is padding bytes.
                let (kind, sched) = special_kind(&mut g.world.thinkers, door);
                let closing = match kind {
                    SpecialKind::Door => g.world.thinkers.door(door).direction == Direction::Down,
                    SpecialKind::Plat => g.world.thinkers.plat(door).count == -1,
                    SpecialKind::Ceiling => g.world.thinkers.ceiling(door).speed.0 == -1,
                    _ => false,
                };
                // Writes `direction` as the word it is in a door.
                let set_dir = |g: &mut Sim, direction: Direction| {
                    let word: i32 = if direction == Direction::Up { 1 } else { -1 };
                    match kind {
                        SpecialKind::Door => g.world.thinkers.door_mut(door).direction = direction,
                        SpecialKind::Plat => g.world.thinkers.plat_mut(door).count = word,
                        SpecialKind::Ceiling => {
                            g.world.thinkers.ceiling_mut(door).speed = Fixed(word)
                        }
                        SpecialKind::Floor => {
                            g.world.thinkers.floor_mut(door).texture = word as usize
                        }
                        SpecialKind::Other => {}
                    }
                };
                if closing {
                    set_dir(g, Direction::Up);
                } else {
                    if g.world.thinkers.mobj(thing).player.is_none() {
                        return;
                    }
                    if kind == SpecialKind::Door {
                        g.world.thinkers.door_mut(door).direction = Direction::Down;
                    } else if kind == SpecialKind::Plat && sched != Sched::Stasis {
                        g.world.thinkers.plat_mut(door).wait = -1;
                    } else {
                        host_eprintln!(
                            g,
                            "EV_VerticalDoor: Tried to close something that wasn't a door."
                        );
                        set_dir(g, Direction::Down);
                    }
                }
                return;
            }
            _ => {}
        }
    }
    match line.get(&g.world.level).special {
        LineSpecial::DR_BLAZE_DOOR | LineSpecial::D1_BLAZE_DOOR_OPEN => {
            s_start_sound(g, SoundOrigin::sector(sec), SFX_BDOPN);
        }
        LineSpecial::DR_DOOR | LineSpecial::D1_DOOR_OPEN => {
            s_start_sound(g, SoundOrigin::sector(sec), SFX_DOROPN);
        }
        _ => {
            s_start_sound(g, SoundOrigin::sector(sec), SFX_DOROPN);
        }
    }
    door = add_special::<Door>(g);
    sec.get_mut(&mut g.world.level).specialdata = door;
    g.world.thinkers.door_mut(door).sector = sec;
    g.world.thinkers.door_mut(door).direction = Direction::Up;
    g.world.thinkers.door_mut(door).speed = FRACUNIT * 2;
    g.world.thinkers.door_mut(door).topwait = VDOORWAIT;
    match line.get(&g.world.level).special {
        LineSpecial::DR_DOOR
        | LineSpecial::DR_DOOR_BLUE_KEY
        | LineSpecial::DR_DOOR_YELLOW_KEY
        | LineSpecial::DR_DOOR_RED_KEY => {
            g.world.thinkers.door_mut(door).type_0 = DoorKind::Normal;
        }
        LineSpecial::D1_DOOR_OPEN
        | LineSpecial::D1_DOOR_OPEN_BLUE_KEY
        | LineSpecial::D1_DOOR_OPEN_RED_KEY
        | LineSpecial::D1_DOOR_OPEN_YELLOW_KEY => {
            g.world.thinkers.door_mut(door).type_0 = DoorKind::Open;
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::DR_BLAZE_DOOR => {
            g.world.thinkers.door_mut(door).type_0 = DoorKind::BlazeRaise;
            g.world.thinkers.door_mut(door).speed = FRACUNIT * 2 * 4;
        }
        LineSpecial::D1_BLAZE_DOOR_OPEN => {
            g.world.thinkers.door_mut(door).type_0 = DoorKind::BlazeOpen;
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
            g.world.thinkers.door_mut(door).speed = FRACUNIT * 2 * 4;
        }
        _ => {}
    }
    g.world.thinkers.door_mut(door).topheight =
        find_lowest_ceiling_surrounding(&g.world.level, sec);
    g.world.thinkers.door_mut(door).topheight -= 4 * FRACUNIT;
}
pub fn spawn_door_close_in30(g: &mut Sim, sec: SectorRef) {
    let door: SpecialRef = add_special::<Door>(g);
    sec.get_mut(&mut g.world.level).specialdata = door;
    sec.get_mut(&mut g.world.level).special = SectorSpecial::NONE;
    g.world.thinkers.door_mut(door).sector = sec;
    g.world.thinkers.door_mut(door).direction = Direction::Still;
    g.world.thinkers.door_mut(door).type_0 = DoorKind::Normal;
    g.world.thinkers.door_mut(door).speed = FRACUNIT * 2;
    g.world.thinkers.door_mut(door).topcountdown = 30 * TICRATE;
}
pub fn spawn_door_raise_in5_mins(g: &mut Sim, sec: SectorRef) {
    let door: SpecialRef = add_special::<Door>(g);
    sec.get_mut(&mut g.world.level).specialdata = door;
    sec.get_mut(&mut g.world.level).special = SectorSpecial::NONE;
    g.world.thinkers.door_mut(door).sector = sec;
    g.world.thinkers.door_mut(door).direction = Direction::InitialWait;
    g.world.thinkers.door_mut(door).type_0 = DoorKind::RaiseIn5mins;
    g.world.thinkers.door_mut(door).speed = FRACUNIT * 2;
    g.world.thinkers.door_mut(door).topheight =
        find_lowest_ceiling_surrounding(&g.world.level, sec);
    g.world.thinkers.door_mut(door).topheight -= 4 * FRACUNIT;
    g.world.thinkers.door_mut(door).topwait = VDOORWAIT;
    g.world.thinkers.door_mut(door).topcountdown = 5 * 60 * TICRATE;
}

pub const SFX_BDCLS: SfxId = 89;
pub const SFX_BDOPN: SfxId = 88;
pub const SFX_DORCLS: SfxId = 21;
pub const SFX_DOROPN: SfxId = 20;
pub const VDOORWAIT: i32 = 150;
