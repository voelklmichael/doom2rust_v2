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
        0 => {
            g.world.thinkers.door_mut(door).topcountdown -= 1;
            if g.world.thinkers.door(door).topcountdown == 0 {
                match g.world.thinkers.door(door).type_0 {
                    vld_blazeRaise => {
                        g.world.thinkers.door_mut(door).direction = -1;
                        s_start_sound(
                            g,
                            SoundOrigin::sector(g.world.thinkers.door(door).sector),
                            sfx_bdcls,
                        );
                    }
                    vld_normal => {
                        g.world.thinkers.door_mut(door).direction = -1;
                        s_start_sound(
                            g,
                            SoundOrigin::sector(g.world.thinkers.door(door).sector),
                            sfx_dorcls,
                        );
                    }
                    vld_close30ThenOpen => {
                        g.world.thinkers.door_mut(door).direction = 1;
                        s_start_sound(
                            g,
                            SoundOrigin::sector(g.world.thinkers.door(door).sector),
                            sfx_doropn,
                        );
                    }
                    _ => {}
                }
            }
        }
        2 => {
            g.world.thinkers.door_mut(door).topcountdown -= 1;
            if g.world.thinkers.door(door).topcountdown == 0
                && g.world.thinkers.door(door).type_0 == vld_raiseIn5Mins
            {
                g.world.thinkers.door_mut(door).direction = 1;
                g.world.thinkers.door_mut(door).type_0 = vld_normal;
                s_start_sound(
                    g,
                    SoundOrigin::sector(g.world.thinkers.door(door).sector),
                    sfx_doropn,
                );
            }
        }
        -1 => {
            res = think_move_plane(
                g,
                g.world.thinkers.door(door).sector,
                g.world.thinkers.door(door).speed,
                (g.world.thinkers.door(door).sector)
                    .get(&g.world.level)
                    .floorheight,
                false,
                1,
                g.world.thinkers.door(door).direction,
            );
            if res == pastdest {
                match g.world.thinkers.door(door).type_0 {
                    vld_blazeRaise | vld_blazeClose => {
                        (g.world.thinkers.door(door).sector)
                            .get_mut(&mut g.world.level)
                            .specialdata = SpecialRef::NONE;
                        remove_special(g, door);
                        s_start_sound(
                            g,
                            SoundOrigin::sector(g.world.thinkers.door(door).sector),
                            sfx_bdcls,
                        );
                    }
                    vld_normal | vld_close => {
                        (g.world.thinkers.door(door).sector)
                            .get_mut(&mut g.world.level)
                            .specialdata = SpecialRef::NONE;
                        remove_special(g, door);
                    }
                    vld_close30ThenOpen => {
                        g.world.thinkers.door_mut(door).direction = 0;
                        g.world.thinkers.door_mut(door).topcountdown = TICRATE * 30;
                    }
                    _ => {}
                }
            } else if res == crushed {
                match g.world.thinkers.door(door).type_0 {
                    vld_blazeClose | vld_close => {}
                    _ => {
                        g.world.thinkers.door_mut(door).direction = 1;
                        s_start_sound(
                            g,
                            SoundOrigin::sector(g.world.thinkers.door(door).sector),
                            sfx_doropn,
                        );
                    }
                }
            }
        }
        1 => {
            res = think_move_plane(
                g,
                g.world.thinkers.door(door).sector,
                g.world.thinkers.door(door).speed,
                g.world.thinkers.door(door).topheight,
                false,
                1,
                g.world.thinkers.door(door).direction,
            );
            if res == pastdest {
                match g.world.thinkers.door(door).type_0 {
                    vld_blazeRaise | vld_normal => {
                        g.world.thinkers.door_mut(door).direction = 0;
                        g.world.thinkers.door_mut(door).topcountdown =
                            g.world.thinkers.door(door).topwait;
                    }
                    vld_close30ThenOpen | vld_blazeOpen | vld_open => {
                        (g.world.thinkers.door(door).sector)
                            .get_mut(&mut g.world.level)
                            .specialdata = SpecialRef::NONE;
                        remove_special(g, door);
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    };
}
pub fn ev_do_locked_door(g: &mut Sim, line: LineRef, type_0: Vldoor, thing: MobjRef) -> i32 {
    let p: PlayerRef = g.world.thinkers.mobj(thing).player;
    if p.is_none() {
        return 0;
    }
    match line.get(&g.world.level).special {
        99 | 133 => {
            if p.is_none() {
                return 0;
            }
            if !p.get(&g.world.roster).cards[it_bluecard]
                && !p.get(&g.world.roster).cards[it_blueskull]
            {
                p.get_mut(&mut g.world.roster).message =
                    Some("You need a blue key to activate this object");
                s_start_sound(g, SoundOrigin::None, sfx_oof);
                return 0;
            }
        }
        134 | 135 => {
            if p.is_none() {
                return 0;
            }
            if !p.get(&g.world.roster).cards[it_redcard]
                && !p.get(&g.world.roster).cards[it_redskull]
            {
                p.get_mut(&mut g.world.roster).message =
                    Some("You need a red key to activate this object");
                s_start_sound(g, SoundOrigin::None, sfx_oof);
                return 0;
            }
        }
        136 | 137 => {
            if p.is_none() {
                return 0;
            }
            if !p.get(&g.world.roster).cards[it_yellowcard]
                && !p.get(&g.world.roster).cards[it_yellowskull]
            {
                p.get_mut(&mut g.world.roster).message =
                    Some("You need a yellow key to activate this object");
                s_start_sound(g, SoundOrigin::None, sfx_oof);
                return 0;
            }
        }
        _ => {}
    }
    ev_do_door(g, line, type_0)
}
pub fn ev_do_door(g: &mut Sim, line: LineRef, type_0: Vldoor) -> i32 {
    let mut secnum: Option<SectorRef> = None;
    let mut rtn: i32 = 0;
    loop {
        secnum = find_sector_from_line_tag(g, line, secnum);
        let Some(found) = secnum else {
            break;
        };
        let sec: SectorRef = found;
        if !sec.get(&g.world.level).specialdata.is_none() {
            continue;
        }
        rtn = 1;
        let door: SpecialRef = add_special::<VldoorType>(g);
        sec.get_mut(&mut g.world.level).specialdata = door;
        g.world.thinkers.door_mut(door).sector = sec;
        g.world.thinkers.door_mut(door).type_0 = type_0;
        g.world.thinkers.door_mut(door).topwait = VDOORWAIT;
        g.world.thinkers.door_mut(door).speed = FRACUNIT * 2;
        match type_0 {
            vld_blazeClose => {
                g.world.thinkers.door_mut(door).topheight = find_lowest_ceiling_surrounding(g, sec);
                g.world.thinkers.door_mut(door).topheight -= 4 * FRACUNIT;
                g.world.thinkers.door_mut(door).direction = -1;
                g.world.thinkers.door_mut(door).speed = FRACUNIT * 2 * 4;
                s_start_sound(
                    g,
                    SoundOrigin::sector(g.world.thinkers.door(door).sector),
                    sfx_bdcls,
                );
            }
            vld_close => {
                g.world.thinkers.door_mut(door).topheight = find_lowest_ceiling_surrounding(g, sec);
                g.world.thinkers.door_mut(door).topheight -= 4 * FRACUNIT;
                g.world.thinkers.door_mut(door).direction = -1;
                s_start_sound(
                    g,
                    SoundOrigin::sector(g.world.thinkers.door(door).sector),
                    sfx_dorcls,
                );
            }
            vld_close30ThenOpen => {
                g.world.thinkers.door_mut(door).topheight = sec.get(&g.world.level).ceilingheight;
                g.world.thinkers.door_mut(door).direction = -1;
                s_start_sound(
                    g,
                    SoundOrigin::sector(g.world.thinkers.door(door).sector),
                    sfx_dorcls,
                );
            }
            vld_blazeRaise | vld_blazeOpen => {
                g.world.thinkers.door_mut(door).direction = 1;
                g.world.thinkers.door_mut(door).topheight = find_lowest_ceiling_surrounding(g, sec);
                g.world.thinkers.door_mut(door).topheight -= 4 * FRACUNIT;
                g.world.thinkers.door_mut(door).speed = FRACUNIT * 2 * 4;
                if g.world.thinkers.door(door).topheight != sec.get(&g.world.level).ceilingheight {
                    s_start_sound(
                        g,
                        SoundOrigin::sector(g.world.thinkers.door(door).sector),
                        sfx_bdopn,
                    );
                }
            }
            vld_normal | vld_open => {
                g.world.thinkers.door_mut(door).direction = 1;
                g.world.thinkers.door_mut(door).topheight = find_lowest_ceiling_surrounding(g, sec);
                g.world.thinkers.door_mut(door).topheight -= 4 * FRACUNIT;
                if g.world.thinkers.door(door).topheight != sec.get(&g.world.level).ceilingheight {
                    s_start_sound(
                        g,
                        SoundOrigin::sector(g.world.thinkers.door(door).sector),
                        sfx_doropn,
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
        26 | 32 => {
            if player.is_none() {
                return;
            }
            if !player.get(&g.world.roster).cards[it_bluecard]
                && !player.get(&g.world.roster).cards[it_blueskull]
            {
                player.get_mut(&mut g.world.roster).message =
                    Some("You need a blue key to open this door");
                s_start_sound(g, SoundOrigin::None, sfx_oof);
                return;
            }
        }
        27 | 34 => {
            if player.is_none() {
                return;
            }
            if !player.get(&g.world.roster).cards[it_yellowcard]
                && !player.get(&g.world.roster).cards[it_yellowskull]
            {
                player.get_mut(&mut g.world.roster).message =
                    Some("You need a yellow key to open this door");
                s_start_sound(g, SoundOrigin::None, sfx_oof);
                return;
            }
        }
        28 | 33 => {
            if player.is_none() {
                return;
            }
            if !player.get(&g.world.roster).cards[it_redcard]
                && !player.get(&g.world.roster).cards[it_redskull]
            {
                player.get_mut(&mut g.world.roster).message =
                    Some("You need a red key to open this door");
                s_start_sound(g, SoundOrigin::None, sfx_oof);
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
            1 | 26 | 27 | 28 | 117 => {
                // `specialdata` may be any kind of special (vanilla reads/writes it as a door).
                // The word vanilla reads as `door->direction` (C offset 48) is `direction` of a door,
                // `count` of a plat and `speed` of a ceiling; for a floor it is padding bytes.
                let (kind, sched) = special_kind(g, door);
                let dir: i32 = match kind {
                    SpecialKind::Door => g.world.thinkers.door(door).direction,
                    SpecialKind::Plat => g.world.thinkers.plat(door).count,
                    SpecialKind::Ceiling => g.world.thinkers.ceiling(door).speed.0,
                    _ => 0,
                };
                let set_dir = |g: &mut Sim, v: i32| match kind {
                    SpecialKind::Door => g.world.thinkers.door_mut(door).direction = v,
                    SpecialKind::Plat => g.world.thinkers.plat_mut(door).count = v,
                    SpecialKind::Ceiling => g.world.thinkers.ceiling_mut(door).speed = Fixed(v),
                    SpecialKind::Floor => {
                        g.world.thinkers.floor_mut(door).texture = i32::from(v as i16)
                    }
                    SpecialKind::Other => {}
                };
                if dir == -1 {
                    set_dir(g, 1);
                } else {
                    if g.world.thinkers.mobj(thing).player.is_none() {
                        return;
                    }
                    if kind == SpecialKind::Door {
                        g.world.thinkers.door_mut(door).direction = -1;
                    } else if kind == SpecialKind::Plat && sched != Sched::Stasis {
                        g.world.thinkers.plat_mut(door).wait = -1;
                    } else {
                        host_eprintln!(
                            g,
                            "EV_VerticalDoor: Tried to close something that wasn't a door."
                        );
                        set_dir(g, -1);
                    }
                }
                return;
            }
            _ => {}
        }
    }
    match line.get(&g.world.level).special {
        117 | 118 => {
            s_start_sound(g, SoundOrigin::sector(sec), sfx_bdopn);
        }
        1 | 31 => {
            s_start_sound(g, SoundOrigin::sector(sec), sfx_doropn);
        }
        _ => {
            s_start_sound(g, SoundOrigin::sector(sec), sfx_doropn);
        }
    }
    door = add_special::<VldoorType>(g);
    sec.get_mut(&mut g.world.level).specialdata = door;
    g.world.thinkers.door_mut(door).sector = sec;
    g.world.thinkers.door_mut(door).direction = 1;
    g.world.thinkers.door_mut(door).speed = FRACUNIT * 2;
    g.world.thinkers.door_mut(door).topwait = VDOORWAIT;
    match line.get(&g.world.level).special {
        1 | 26 | 27 | 28 => {
            g.world.thinkers.door_mut(door).type_0 = vld_normal;
        }
        31..=34 => {
            g.world.thinkers.door_mut(door).type_0 = vld_open;
            line.get_mut(&mut g.world.level).special = 0;
        }
        117 => {
            g.world.thinkers.door_mut(door).type_0 = vld_blazeRaise;
            g.world.thinkers.door_mut(door).speed = FRACUNIT * 2 * 4;
        }
        118 => {
            g.world.thinkers.door_mut(door).type_0 = vld_blazeOpen;
            line.get_mut(&mut g.world.level).special = 0;
            g.world.thinkers.door_mut(door).speed = FRACUNIT * 2 * 4;
        }
        _ => {}
    }
    g.world.thinkers.door_mut(door).topheight = find_lowest_ceiling_surrounding(g, sec);
    g.world.thinkers.door_mut(door).topheight -= 4 * FRACUNIT;
}
pub fn spawn_door_close_in30(g: &mut Sim, sec: SectorRef) {
    let door: SpecialRef = add_special::<VldoorType>(g);
    sec.get_mut(&mut g.world.level).specialdata = door;
    sec.get_mut(&mut g.world.level).special = 0;
    g.world.thinkers.door_mut(door).sector = sec;
    g.world.thinkers.door_mut(door).direction = 0;
    g.world.thinkers.door_mut(door).type_0 = vld_normal;
    g.world.thinkers.door_mut(door).speed = FRACUNIT * 2;
    g.world.thinkers.door_mut(door).topcountdown = 30 * TICRATE;
}
pub fn spawn_door_raise_in5_mins(g: &mut Sim, sec: SectorRef) {
    let door: SpecialRef = add_special::<VldoorType>(g);
    sec.get_mut(&mut g.world.level).specialdata = door;
    sec.get_mut(&mut g.world.level).special = 0;
    g.world.thinkers.door_mut(door).sector = sec;
    g.world.thinkers.door_mut(door).direction = 2;
    g.world.thinkers.door_mut(door).type_0 = vld_raiseIn5Mins;
    g.world.thinkers.door_mut(door).speed = FRACUNIT * 2;
    g.world.thinkers.door_mut(door).topheight = find_lowest_ceiling_surrounding(g, sec);
    g.world.thinkers.door_mut(door).topheight -= 4 * FRACUNIT;
    g.world.thinkers.door_mut(door).topwait = VDOORWAIT;
    g.world.thinkers.door_mut(door).topcountdown = 5 * 60 * TICRATE;
}
