//! Door thinkers and door specials (C: p_doors.c).
use crate::p_floor::T_MovePlane;
use crate::p_spec::{P_FindLowestCeilingSurrounding, P_FindSectorFromLineTag};
use crate::p_tick::{P_AddSpecial, P_RemoveSpecial, P_SpecialKind, Sched, SpecialKind};
use crate::s_sound::{S_StartSound, SoundOrigin};
use crate::sim::Sim;
use crate::types::SectorRef;
use crate::types::SpecialRef;
use crate::types::*;
pub fn T_VerticalDoor(g: &mut Sim, door: SpecialRef) {
    let res: result_e;
    match g.world.thinkers.door(door).direction {
        0 => {
            g.world.thinkers.door_mut(door).topcountdown -= 1;
            if g.world.thinkers.door(door).topcountdown == 0 {
                match g.world.thinkers.door(door).type_0 {
                    vld_blazeRaise => {
                        g.world.thinkers.door_mut(door).direction = -1;
                        S_StartSound(
                            g,
                            SoundOrigin::sector(g.world.thinkers.door(door).sector),
                            sfx_bdcls,
                        );
                    }
                    vld_normal => {
                        g.world.thinkers.door_mut(door).direction = -1;
                        S_StartSound(
                            g,
                            SoundOrigin::sector(g.world.thinkers.door(door).sector),
                            sfx_dorcls,
                        );
                    }
                    vld_close30ThenOpen => {
                        g.world.thinkers.door_mut(door).direction = 1;
                        S_StartSound(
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
                S_StartSound(
                    g,
                    SoundOrigin::sector(g.world.thinkers.door(door).sector),
                    sfx_doropn,
                );
            }
        }
        -1 => {
            res = T_MovePlane(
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
                        P_RemoveSpecial(g, door);
                        S_StartSound(
                            g,
                            SoundOrigin::sector(g.world.thinkers.door(door).sector),
                            sfx_bdcls,
                        );
                    }
                    vld_normal | vld_close => {
                        (g.world.thinkers.door(door).sector)
                            .get_mut(&mut g.world.level)
                            .specialdata = SpecialRef::NONE;
                        P_RemoveSpecial(g, door);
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
                        S_StartSound(
                            g,
                            SoundOrigin::sector(g.world.thinkers.door(door).sector),
                            sfx_doropn,
                        );
                    }
                }
            }
        }
        1 => {
            res = T_MovePlane(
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
                        P_RemoveSpecial(g, door);
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    };
}
pub fn EV_DoLockedDoor(g: &mut Sim, line: LineRef, type_0: vldoor_e, thing: MobjRef) -> i32 {
    let p: PlayerRef = g.world.thinkers.mobj(thing).player;
    if p.is_none() {
        return 0;
    }
    match line.get(&g.world.level).special as i32 {
        99 | 133 => {
            if p.is_none() {
                return 0;
            }
            if !p.get(&g.world.roster).cards[it_bluecard]
                && !p.get(&g.world.roster).cards[it_blueskull]
            {
                p.get_mut(&mut g.world.roster).message =
                    Some("You need a blue key to activate this object");
                S_StartSound(g, SoundOrigin::None, sfx_oof);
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
                S_StartSound(g, SoundOrigin::None, sfx_oof);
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
                S_StartSound(g, SoundOrigin::None, sfx_oof);
                return 0;
            }
        }
        _ => {}
    }
    EV_DoDoor(g, line, type_0)
}
pub fn EV_DoDoor(g: &mut Sim, line: LineRef, type_0: vldoor_e) -> i32 {
    let mut secnum: i32;
    let mut rtn: i32;
    let mut sec: SectorRef;
    let mut door: SpecialRef;
    secnum = -1;
    rtn = 0;
    loop {
        secnum = P_FindSectorFromLineTag(g, line, secnum);
        if secnum < 0 {
            break;
        }
        sec = SectorRef(secnum as i64);
        if !sec.get(&g.world.level).specialdata.is_none() {
            continue;
        }
        rtn = 1;
        door = P_AddSpecial::<vldoor_t>(g);
        sec.get_mut(&mut g.world.level).specialdata = door;
        g.world.thinkers.door_mut(door).sector = sec;
        g.world.thinkers.door_mut(door).type_0 = type_0;
        g.world.thinkers.door_mut(door).topwait = VDOORWAIT;
        g.world.thinkers.door_mut(door).speed = FRACUNIT * 2;
        match type_0 {
            vld_blazeClose => {
                g.world.thinkers.door_mut(door).topheight = P_FindLowestCeilingSurrounding(g, sec);
                g.world.thinkers.door_mut(door).topheight -= 4 * FRACUNIT;
                g.world.thinkers.door_mut(door).direction = -1;
                g.world.thinkers.door_mut(door).speed = FRACUNIT * 2 * 4;
                S_StartSound(
                    g,
                    SoundOrigin::sector(g.world.thinkers.door(door).sector),
                    sfx_bdcls,
                );
            }
            vld_close => {
                g.world.thinkers.door_mut(door).topheight = P_FindLowestCeilingSurrounding(g, sec);
                g.world.thinkers.door_mut(door).topheight -= 4 * FRACUNIT;
                g.world.thinkers.door_mut(door).direction = -1;
                S_StartSound(
                    g,
                    SoundOrigin::sector(g.world.thinkers.door(door).sector),
                    sfx_dorcls,
                );
            }
            vld_close30ThenOpen => {
                g.world.thinkers.door_mut(door).topheight = sec.get(&g.world.level).ceilingheight;
                g.world.thinkers.door_mut(door).direction = -1;
                S_StartSound(
                    g,
                    SoundOrigin::sector(g.world.thinkers.door(door).sector),
                    sfx_dorcls,
                );
            }
            vld_blazeRaise | vld_blazeOpen => {
                g.world.thinkers.door_mut(door).direction = 1;
                g.world.thinkers.door_mut(door).topheight = P_FindLowestCeilingSurrounding(g, sec);
                g.world.thinkers.door_mut(door).topheight -= 4 * FRACUNIT;
                g.world.thinkers.door_mut(door).speed = FRACUNIT * 2 * 4;
                if g.world.thinkers.door(door).topheight != sec.get(&g.world.level).ceilingheight {
                    S_StartSound(
                        g,
                        SoundOrigin::sector(g.world.thinkers.door(door).sector),
                        sfx_bdopn,
                    );
                }
            }
            vld_normal | vld_open => {
                g.world.thinkers.door_mut(door).direction = 1;
                g.world.thinkers.door_mut(door).topheight = P_FindLowestCeilingSurrounding(g, sec);
                g.world.thinkers.door_mut(door).topheight -= 4 * FRACUNIT;
                if g.world.thinkers.door(door).topheight != sec.get(&g.world.level).ceilingheight {
                    S_StartSound(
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
pub fn EV_VerticalDoor(g: &mut Sim, line: LineRef, thing: MobjRef) {
    let mut door: SpecialRef;

    let side: i32 = 0;
    let player: PlayerRef = g.world.thinkers.mobj(thing).player;
    match line.get(&g.world.level).special as i32 {
        26 | 32 => {
            if player.is_none() {
                return;
            }
            if !player.get(&g.world.roster).cards[it_bluecard]
                && !player.get(&g.world.roster).cards[it_blueskull]
            {
                player.get_mut(&mut g.world.roster).message =
                    Some("You need a blue key to open this door");
                S_StartSound(g, SoundOrigin::None, sfx_oof);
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
                S_StartSound(g, SoundOrigin::None, sfx_oof);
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
                S_StartSound(g, SoundOrigin::None, sfx_oof);
                return;
            }
        }
        _ => {}
    }
    let sec: SectorRef = g.world.level.sides
        [(line.get(&g.world.level).sidenum[(side ^ 1) as usize]) as usize]
        .sector;
    if !sec.get(&g.world.level).specialdata.is_none() {
        door = sec.get(&g.world.level).specialdata;
        match line.get(&g.world.level).special as i32 {
            1 | 26 | 27 | 28 | 117 => {
                // `specialdata` may be any kind of special (vanilla reads/writes it as a door).
                // The word vanilla reads as `door->direction` (C offset 48) is `direction` of a door,
                // `count` of a plat and `speed` of a ceiling; for a floor it is padding bytes.
                let (kind, sched) = P_SpecialKind(g, door);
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
                    SpecialKind::Floor => g.world.thinkers.floor_mut(door).texture = v as i16,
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
    match line.get(&g.world.level).special as i32 {
        117 | 118 => {
            S_StartSound(g, SoundOrigin::sector(sec), sfx_bdopn);
        }
        1 | 31 => {
            S_StartSound(g, SoundOrigin::sector(sec), sfx_doropn);
        }
        _ => {
            S_StartSound(g, SoundOrigin::sector(sec), sfx_doropn);
        }
    }
    door = P_AddSpecial::<vldoor_t>(g);
    sec.get_mut(&mut g.world.level).specialdata = door;
    g.world.thinkers.door_mut(door).sector = sec;
    g.world.thinkers.door_mut(door).direction = 1;
    g.world.thinkers.door_mut(door).speed = FRACUNIT * 2;
    g.world.thinkers.door_mut(door).topwait = VDOORWAIT;
    match line.get(&g.world.level).special as i32 {
        1 | 26 | 27 | 28 => {
            g.world.thinkers.door_mut(door).type_0 = vld_normal;
        }
        31..=34 => {
            g.world.thinkers.door_mut(door).type_0 = vld_open;
            line.get_mut(&mut g.world.level).special = 0_i16;
        }
        117 => {
            g.world.thinkers.door_mut(door).type_0 = vld_blazeRaise;
            g.world.thinkers.door_mut(door).speed = FRACUNIT * 2 * 4;
        }
        118 => {
            g.world.thinkers.door_mut(door).type_0 = vld_blazeOpen;
            line.get_mut(&mut g.world.level).special = 0_i16;
            g.world.thinkers.door_mut(door).speed = FRACUNIT * 2 * 4;
        }
        _ => {}
    }
    g.world.thinkers.door_mut(door).topheight = P_FindLowestCeilingSurrounding(g, sec);
    g.world.thinkers.door_mut(door).topheight -= 4 * FRACUNIT;
}
pub fn P_SpawnDoorCloseIn30(g: &mut Sim, sec: SectorRef) {
    let door: SpecialRef = P_AddSpecial::<vldoor_t>(g);
    sec.get_mut(&mut g.world.level).specialdata = door;
    sec.get_mut(&mut g.world.level).special = 0_i16;
    g.world.thinkers.door_mut(door).sector = sec;
    g.world.thinkers.door_mut(door).direction = 0;
    g.world.thinkers.door_mut(door).type_0 = vld_normal;
    g.world.thinkers.door_mut(door).speed = FRACUNIT * 2;
    g.world.thinkers.door_mut(door).topcountdown = 30 * TICRATE;
}
pub fn P_SpawnDoorRaiseIn5Mins(g: &mut Sim, sec: SectorRef) {
    let door: SpecialRef = P_AddSpecial::<vldoor_t>(g);
    sec.get_mut(&mut g.world.level).specialdata = door;
    sec.get_mut(&mut g.world.level).special = 0_i16;
    g.world.thinkers.door_mut(door).sector = sec;
    g.world.thinkers.door_mut(door).direction = 2;
    g.world.thinkers.door_mut(door).type_0 = vld_raiseIn5Mins;
    g.world.thinkers.door_mut(door).speed = FRACUNIT * 2;
    g.world.thinkers.door_mut(door).topheight = P_FindLowestCeilingSurrounding(g, sec);
    g.world.thinkers.door_mut(door).topheight -= 4 * FRACUNIT;
    g.world.thinkers.door_mut(door).topwait = VDOORWAIT;
    g.world.thinkers.door_mut(door).topcountdown = 5 * 60 * TICRATE;
}
