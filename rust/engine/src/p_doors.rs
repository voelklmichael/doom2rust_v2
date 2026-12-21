//! Door thinkers and door specials (C: p_doors.c).
use crate::game::GameState;
use crate::p_floor::T_MovePlane;
use crate::p_spec::{P_FindLowestCeilingSurrounding, P_FindSectorFromLineTag};
use crate::p_tick::{P_AddSpecial, P_RemoveSpecial, P_SpecialKind, Sched, SpecialKind};
#[allow(unused_imports)]
use crate::prelude::*;
use crate::s_sound::{S_StartSound, SoundOrigin};
use crate::types::SectorRef;
use crate::types::SpecialRef;
use crate::types::*;
pub fn T_VerticalDoor(g: &mut GameState, door: SpecialRef) {
    let res: result_e;
    match g.p_tick.door(door).direction {
        0 => {
            g.p_tick.door_mut(door).topcountdown -= 1;
            if g.p_tick.door(door).topcountdown == 0 {
                match g.p_tick.door(door).type_0 {
                    vld_blazeRaise => {
                        g.p_tick.door_mut(door).direction = -1;
                        S_StartSound(
                            g,
                            SoundOrigin::sector(g.p_tick.door(door).sector),
                            sfx_bdcls as i32,
                        );
                    }
                    vld_normal => {
                        g.p_tick.door_mut(door).direction = -1;
                        S_StartSound(
                            g,
                            SoundOrigin::sector(g.p_tick.door(door).sector),
                            sfx_dorcls as i32,
                        );
                    }
                    vld_close30ThenOpen => {
                        g.p_tick.door_mut(door).direction = 1;
                        S_StartSound(
                            g,
                            SoundOrigin::sector(g.p_tick.door(door).sector),
                            sfx_doropn as i32,
                        );
                    }
                    _ => {}
                }
            }
        }
        2 => {
            g.p_tick.door_mut(door).topcountdown -= 1;
            if g.p_tick.door(door).topcountdown == 0
                && g.p_tick.door(door).type_0 == vld_raiseIn5Mins
            {
                g.p_tick.door_mut(door).direction = 1;
                g.p_tick.door_mut(door).type_0 = vld_normal;
                S_StartSound(
                    g,
                    SoundOrigin::sector(g.p_tick.door(door).sector),
                    sfx_doropn as i32,
                );
            }
        }
        -1 => {
            res = T_MovePlane(
                g,
                g.p_tick.door(door).sector,
                g.p_tick.door(door).speed,
                (g.p_tick.door(door).sector).get(&g.p_setup).floorheight,
                false,
                1,
                g.p_tick.door(door).direction,
            );
            if res == pastdest {
                match g.p_tick.door(door).type_0 {
                    vld_blazeRaise | vld_blazeClose => {
                        (g.p_tick.door(door).sector)
                            .get_mut(&mut g.p_setup)
                            .specialdata = SpecialRef::NONE;
                        P_RemoveSpecial(g, door);
                        S_StartSound(
                            g,
                            SoundOrigin::sector(g.p_tick.door(door).sector),
                            sfx_bdcls as i32,
                        );
                    }
                    vld_normal | vld_close => {
                        (g.p_tick.door(door).sector)
                            .get_mut(&mut g.p_setup)
                            .specialdata = SpecialRef::NONE;
                        P_RemoveSpecial(g, door);
                    }
                    vld_close30ThenOpen => {
                        g.p_tick.door_mut(door).direction = 0;
                        g.p_tick.door_mut(door).topcountdown = TICRATE * 30;
                    }
                    _ => {}
                }
            } else if res == crushed {
                match g.p_tick.door(door).type_0 {
                    vld_blazeClose | vld_close => {}
                    _ => {
                        g.p_tick.door_mut(door).direction = 1;
                        S_StartSound(
                            g,
                            SoundOrigin::sector(g.p_tick.door(door).sector),
                            sfx_doropn as i32,
                        );
                    }
                }
            }
        }
        1 => {
            res = T_MovePlane(
                g,
                g.p_tick.door(door).sector,
                g.p_tick.door(door).speed,
                g.p_tick.door(door).topheight,
                false,
                1,
                g.p_tick.door(door).direction,
            );
            if res == pastdest {
                match g.p_tick.door(door).type_0 {
                    vld_blazeRaise | vld_normal => {
                        g.p_tick.door_mut(door).direction = 0;
                        g.p_tick.door_mut(door).topcountdown = g.p_tick.door(door).topwait;
                    }
                    vld_close30ThenOpen | vld_blazeOpen | vld_open => {
                        (g.p_tick.door(door).sector)
                            .get_mut(&mut g.p_setup)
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
pub fn EV_DoLockedDoor(g: &mut GameState, line: LineRef, type_0: vldoor_e, thing: MobjRef) -> i32 {
    let p: PlayerRef = g.p_tick.mobj(thing).player;
    if p.is_none() {
        return 0;
    }
    match line.get(&g.p_setup).special as i32 {
        99 | 133 => {
            if p.is_none() {
                return 0;
            }
            if !p.get(&g.g_game).cards[it_bluecard as i32 as usize]
                && !p.get(&g.g_game).cards[it_blueskull as i32 as usize]
            {
                p.get_mut(&mut g.g_game).message =
                    Some("You need a blue key to activate this object");
                S_StartSound(g, SoundOrigin::None, sfx_oof as i32);
                return 0;
            }
        }
        134 | 135 => {
            if p.is_none() {
                return 0;
            }
            if !p.get(&g.g_game).cards[it_redcard as i32 as usize]
                && !p.get(&g.g_game).cards[it_redskull as i32 as usize]
            {
                p.get_mut(&mut g.g_game).message =
                    Some("You need a red key to activate this object");
                S_StartSound(g, SoundOrigin::None, sfx_oof as i32);
                return 0;
            }
        }
        136 | 137 => {
            if p.is_none() {
                return 0;
            }
            if !p.get(&g.g_game).cards[it_yellowcard as i32 as usize]
                && !p.get(&g.g_game).cards[it_yellowskull as i32 as usize]
            {
                p.get_mut(&mut g.g_game).message =
                    Some("You need a yellow key to activate this object");
                S_StartSound(g, SoundOrigin::None, sfx_oof as i32);
                return 0;
            }
        }
        _ => {}
    }
    EV_DoDoor(g, line, type_0)
}
pub fn EV_DoDoor(g: &mut GameState, line: LineRef, type_0: vldoor_e) -> i32 {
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
        if !sec.get(&g.p_setup).specialdata.is_none() {
            continue;
        }
        rtn = 1;
        door = P_AddSpecial::<vldoor_t>(g, PU_LEVSPEC as i32);
        sec.get_mut(&mut g.p_setup).specialdata = door;
        g.p_tick.door_mut(door).sector = sec;
        g.p_tick.door_mut(door).type_0 = type_0;
        g.p_tick.door_mut(door).topwait = VDOORWAIT;
        g.p_tick.door_mut(door).speed = FRACUNIT * 2;
        match type_0 {
            vld_blazeClose => {
                g.p_tick.door_mut(door).topheight = P_FindLowestCeilingSurrounding(g, sec);
                g.p_tick.door_mut(door).topheight -= 4 * FRACUNIT;
                g.p_tick.door_mut(door).direction = -1;
                g.p_tick.door_mut(door).speed = FRACUNIT * 2 * 4;
                S_StartSound(
                    g,
                    SoundOrigin::sector(g.p_tick.door(door).sector),
                    sfx_bdcls as i32,
                );
            }
            vld_close => {
                g.p_tick.door_mut(door).topheight = P_FindLowestCeilingSurrounding(g, sec);
                g.p_tick.door_mut(door).topheight -= 4 * FRACUNIT;
                g.p_tick.door_mut(door).direction = -1;
                S_StartSound(
                    g,
                    SoundOrigin::sector(g.p_tick.door(door).sector),
                    sfx_dorcls as i32,
                );
            }
            vld_close30ThenOpen => {
                g.p_tick.door_mut(door).topheight = sec.get(&g.p_setup).ceilingheight;
                g.p_tick.door_mut(door).direction = -1;
                S_StartSound(
                    g,
                    SoundOrigin::sector(g.p_tick.door(door).sector),
                    sfx_dorcls as i32,
                );
            }
            vld_blazeRaise | vld_blazeOpen => {
                g.p_tick.door_mut(door).direction = 1;
                g.p_tick.door_mut(door).topheight = P_FindLowestCeilingSurrounding(g, sec);
                g.p_tick.door_mut(door).topheight -= 4 * FRACUNIT;
                g.p_tick.door_mut(door).speed = FRACUNIT * 2 * 4;
                if g.p_tick.door(door).topheight != sec.get(&g.p_setup).ceilingheight {
                    S_StartSound(
                        g,
                        SoundOrigin::sector(g.p_tick.door(door).sector),
                        sfx_bdopn as i32,
                    );
                }
            }
            vld_normal | vld_open => {
                g.p_tick.door_mut(door).direction = 1;
                g.p_tick.door_mut(door).topheight = P_FindLowestCeilingSurrounding(g, sec);
                g.p_tick.door_mut(door).topheight -= 4 * FRACUNIT;
                if g.p_tick.door(door).topheight != sec.get(&g.p_setup).ceilingheight {
                    S_StartSound(
                        g,
                        SoundOrigin::sector(g.p_tick.door(door).sector),
                        sfx_doropn as i32,
                    );
                }
            }
            _ => {}
        }
    }
    rtn
}
pub fn EV_VerticalDoor(g: &mut GameState, line: LineRef, thing: MobjRef) {
    let mut door: SpecialRef;

    let side: i32 = 0;
    let player: PlayerRef = g.p_tick.mobj(thing).player;
    match line.get(&g.p_setup).special as i32 {
        26 | 32 => {
            if player.is_none() {
                return;
            }
            if !player.get(&g.g_game).cards[it_bluecard as i32 as usize]
                && !player.get(&g.g_game).cards[it_blueskull as i32 as usize]
            {
                player.get_mut(&mut g.g_game).message =
                    Some("You need a blue key to open this door");
                S_StartSound(g, SoundOrigin::None, sfx_oof as i32);
                return;
            }
        }
        27 | 34 => {
            if player.is_none() {
                return;
            }
            if !player.get(&g.g_game).cards[it_yellowcard as i32 as usize]
                && !player.get(&g.g_game).cards[it_yellowskull as i32 as usize]
            {
                player.get_mut(&mut g.g_game).message =
                    Some("You need a yellow key to open this door");
                S_StartSound(g, SoundOrigin::None, sfx_oof as i32);
                return;
            }
        }
        28 | 33 => {
            if player.is_none() {
                return;
            }
            if !player.get(&g.g_game).cards[it_redcard as i32 as usize]
                && !player.get(&g.g_game).cards[it_redskull as i32 as usize]
            {
                player.get_mut(&mut g.g_game).message =
                    Some("You need a red key to open this door");
                S_StartSound(g, SoundOrigin::None, sfx_oof as i32);
                return;
            }
        }
        _ => {}
    }
    let sec: SectorRef =
        g.p_setup.sides[(line.get(&g.p_setup).sidenum[(side ^ 1) as usize]) as usize].sector;
    if !sec.get(&g.p_setup).specialdata.is_none() {
        door = sec.get(&g.p_setup).specialdata;
        match line.get(&g.p_setup).special as i32 {
            1 | 26 | 27 | 28 | 117 => {
                // `specialdata` may be any kind of special (vanilla reads/writes it as a door).
                // The word vanilla reads as `door->direction` (C offset 48) is `direction` of a door,
                // `count` of a plat and `speed` of a ceiling; for a floor it is padding bytes.
                let (kind, sched) = P_SpecialKind(g, door);
                let dir: i32 = match kind {
                    SpecialKind::Door => g.p_tick.door(door).direction,
                    SpecialKind::Plat => g.p_tick.plat(door).count,
                    SpecialKind::Ceiling => g.p_tick.ceiling(door).speed,
                    _ => 0,
                };
                let set_dir = |g: &mut GameState, v: i32| match kind {
                    SpecialKind::Door => g.p_tick.door_mut(door).direction = v,
                    SpecialKind::Plat => g.p_tick.plat_mut(door).count = v,
                    SpecialKind::Ceiling => g.p_tick.ceiling_mut(door).speed = v,
                    SpecialKind::Floor => g.p_tick.floor_mut(door).texture = v as i16,
                    SpecialKind::Other => {}
                };
                if dir == -1 {
                    set_dir(g, 1);
                } else {
                    if g.p_tick.mobj(thing).player.is_none() {
                        return;
                    }
                    if kind == SpecialKind::Door {
                        g.p_tick.door_mut(door).direction = -1;
                    } else if kind == SpecialKind::Plat && sched != Sched::Stasis {
                        g.p_tick.plat_mut(door).wait = -1;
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
    match line.get(&g.p_setup).special as i32 {
        117 | 118 => {
            S_StartSound(g, SoundOrigin::sector(sec), sfx_bdopn as i32);
        }
        1 | 31 => {
            S_StartSound(g, SoundOrigin::sector(sec), sfx_doropn as i32);
        }
        _ => {
            S_StartSound(g, SoundOrigin::sector(sec), sfx_doropn as i32);
        }
    }
    door = P_AddSpecial::<vldoor_t>(g, PU_LEVSPEC as i32);
    sec.get_mut(&mut g.p_setup).specialdata = door;
    g.p_tick.door_mut(door).sector = sec;
    g.p_tick.door_mut(door).direction = 1;
    g.p_tick.door_mut(door).speed = FRACUNIT * 2;
    g.p_tick.door_mut(door).topwait = VDOORWAIT;
    match line.get(&g.p_setup).special as i32 {
        1 | 26 | 27 | 28 => {
            g.p_tick.door_mut(door).type_0 = vld_normal;
        }
        31..=34 => {
            g.p_tick.door_mut(door).type_0 = vld_open;
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        117 => {
            g.p_tick.door_mut(door).type_0 = vld_blazeRaise;
            g.p_tick.door_mut(door).speed = FRACUNIT * 2 * 4;
        }
        118 => {
            g.p_tick.door_mut(door).type_0 = vld_blazeOpen;
            line.get_mut(&mut g.p_setup).special = 0_i16;
            g.p_tick.door_mut(door).speed = FRACUNIT * 2 * 4;
        }
        _ => {}
    }
    g.p_tick.door_mut(door).topheight = P_FindLowestCeilingSurrounding(g, sec);
    g.p_tick.door_mut(door).topheight -= 4 * FRACUNIT;
}
pub fn P_SpawnDoorCloseIn30(g: &mut GameState, sec: SectorRef) {
    let door: SpecialRef = P_AddSpecial::<vldoor_t>(g, PU_LEVSPEC as i32);
    sec.get_mut(&mut g.p_setup).specialdata = door;
    sec.get_mut(&mut g.p_setup).special = 0_i16;
    g.p_tick.door_mut(door).sector = sec;
    g.p_tick.door_mut(door).direction = 0;
    g.p_tick.door_mut(door).type_0 = vld_normal;
    g.p_tick.door_mut(door).speed = FRACUNIT * 2;
    g.p_tick.door_mut(door).topcountdown = 30 * TICRATE;
}
pub fn P_SpawnDoorRaiseIn5Mins(g: &mut GameState, sec: SectorRef, _secnum: i32) {
    let door: SpecialRef = P_AddSpecial::<vldoor_t>(g, PU_LEVSPEC as i32);
    sec.get_mut(&mut g.p_setup).specialdata = door;
    sec.get_mut(&mut g.p_setup).special = 0_i16;
    g.p_tick.door_mut(door).sector = sec;
    g.p_tick.door_mut(door).direction = 2;
    g.p_tick.door_mut(door).type_0 = vld_raiseIn5Mins;
    g.p_tick.door_mut(door).speed = FRACUNIT * 2;
    g.p_tick.door_mut(door).topheight = P_FindLowestCeilingSurrounding(g, sec);
    g.p_tick.door_mut(door).topheight -= 4 * FRACUNIT;
    g.p_tick.door_mut(door).topwait = VDOORWAIT;
    g.p_tick.door_mut(door).topcountdown = 5 * 60 * TICRATE;
}
