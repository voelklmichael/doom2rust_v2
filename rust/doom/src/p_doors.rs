use crate::types::SectorRef;
use crate::types::SpecialRef;
use crate::types::*;
use crate::src::p_floor::{T_MovePlane};
use crate::src::p_spec::{P_FindLowestCeilingSurrounding, P_FindSectorFromLineTag};
use crate::src::p_tick::{P_AddSpecial, P_RemoveSpecial, P_SpecialKind, SpecialKind, Sched};
use crate::src::s_sound::{SoundOrigin, S_StartSound};
use crate::src::game::{GameState};
#[no_mangle]
pub unsafe extern "C" fn T_VerticalDoor(g: &mut GameState, mut door: *mut vldoor_t) {
    let mut res: result_e = ok;
    match (*door).direction {
        0 => {
            (*door).topcountdown -= 1;
            if (*door).topcountdown == 0 {
                match (*door).type_0 as ::core::ffi::c_uint {
                    5 => {
                        (*door).direction = -(1 as ::core::ffi::c_int);
                        S_StartSound(g, SoundOrigin::sector(g, (*door).sector.ptr(&g.p_setup)),
                            sfx_bdcls as ::core::ffi::c_int,
                        );
                    }
                    0 => {
                        (*door).direction = -(1 as ::core::ffi::c_int);
                        S_StartSound(g, SoundOrigin::sector(g, (*door).sector.ptr(&g.p_setup)),
                            sfx_dorcls as ::core::ffi::c_int,
                        );
                    }
                    1 => {
                        (*door).direction = 1 as ::core::ffi::c_int;
                        S_StartSound(g, SoundOrigin::sector(g, (*door).sector.ptr(&g.p_setup)),
                            sfx_doropn as ::core::ffi::c_int,
                        );
                    }
                    _ => {}
                }
            }
        }
        2 => {
            (*door).topcountdown -= 1;
            if (*door).topcountdown == 0 {
                match (*door).type_0 as ::core::ffi::c_uint {
                    4 => {
                        (*door).direction = 1 as ::core::ffi::c_int;
                        (*door).type_0 = vld_normal;
                        S_StartSound(g, SoundOrigin::sector(g, (*door).sector.ptr(&g.p_setup)),
                            sfx_doropn as ::core::ffi::c_int,
                        );
                    }
                    _ => {}
                }
            }
        }
        -1 => {
            res = T_MovePlane(g, 
                (*door).sector,
                (*door).speed,
                ((*door).sector).get(&g.p_setup).floorheight,
                false_0 as boolean,
                1 as ::core::ffi::c_int,
                (*door).direction,
            );
            if res as ::core::ffi::c_uint == pastdest as ::core::ffi::c_int as ::core::ffi::c_uint {
                match (*door).type_0 as ::core::ffi::c_uint {
                    5 | 7 => {
                        ((*door).sector).get_mut(&mut g.p_setup).specialdata = SpecialRef::NONE;
                        P_RemoveSpecial(g, door as *const ::core::ffi::c_void);
                        S_StartSound(g, SoundOrigin::sector(g, (*door).sector.ptr(&g.p_setup)),
                            sfx_bdcls as ::core::ffi::c_int,
                        );
                    }
                    0 | 2 => {
                        ((*door).sector).get_mut(&mut g.p_setup).specialdata = SpecialRef::NONE;
                        P_RemoveSpecial(g, door as *const ::core::ffi::c_void);
                    }
                    1 => {
                        (*door).direction = 0 as ::core::ffi::c_int;
                        (*door).topcountdown = TICRATE * 30 as ::core::ffi::c_int;
                    }
                    _ => {}
                }
            } else if res as ::core::ffi::c_uint
                == crushed as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                match (*door).type_0 as ::core::ffi::c_uint {
                    7 | 2 => {}
                    _ => {
                        (*door).direction = 1 as ::core::ffi::c_int;
                        S_StartSound(g, SoundOrigin::sector(g, (*door).sector.ptr(&g.p_setup)),
                            sfx_doropn as ::core::ffi::c_int,
                        );
                    }
                }
            }
        }
        1 => {
            res = T_MovePlane(g, 
                (*door).sector,
                (*door).speed,
                (*door).topheight,
                false_0 as boolean,
                1 as ::core::ffi::c_int,
                (*door).direction,
            );
            if res as ::core::ffi::c_uint == pastdest as ::core::ffi::c_int as ::core::ffi::c_uint {
                match (*door).type_0 as ::core::ffi::c_uint {
                    5 | 0 => {
                        (*door).direction = 0 as ::core::ffi::c_int;
                        (*door).topcountdown = (*door).topwait;
                    }
                    1 | 6 | 3 => {
                        ((*door).sector).get_mut(&mut g.p_setup).specialdata = SpecialRef::NONE;
                        P_RemoveSpecial(g, door as *const ::core::ffi::c_void);
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn EV_DoLockedDoor(g: &mut GameState, 
    mut line: *mut line_t,
    mut type_0: vldoor_e,
    thing: MobjRef,
) -> ::core::ffi::c_int {
    let mut p: PlayerRef = PlayerRef::NONE;
    p = g.p_tick.mobj(thing).player;
    if p.is_none() {
        return 0 as ::core::ffi::c_int;
    }
    match (*line).special as ::core::ffi::c_int {
        99 | 133 => {
            if p.is_none() {
                return 0 as ::core::ffi::c_int;
            }
            if p.get(&g.g_game).cards[it_bluecard as ::core::ffi::c_int as usize] == 0
                && p.get(&g.g_game).cards[it_blueskull as ::core::ffi::c_int as usize] == 0
            {
                p.get_mut(&mut g.g_game).message = Some("You need a blue key to activate this object");
                S_StartSound(g, SoundOrigin::None, sfx_oof as ::core::ffi::c_int);
                return 0 as ::core::ffi::c_int;
            }
        }
        134 | 135 => {
            if p.is_none() {
                return 0 as ::core::ffi::c_int;
            }
            if p.get(&g.g_game).cards[it_redcard as ::core::ffi::c_int as usize] == 0
                && p.get(&g.g_game).cards[it_redskull as ::core::ffi::c_int as usize] == 0
            {
                p.get_mut(&mut g.g_game).message = Some("You need a red key to activate this object");
                S_StartSound(g, SoundOrigin::None, sfx_oof as ::core::ffi::c_int);
                return 0 as ::core::ffi::c_int;
            }
        }
        136 | 137 => {
            if p.is_none() {
                return 0 as ::core::ffi::c_int;
            }
            if p.get(&g.g_game).cards[it_yellowcard as ::core::ffi::c_int as usize] == 0
                && p.get(&g.g_game).cards[it_yellowskull as ::core::ffi::c_int as usize] == 0
            {
                p.get_mut(&mut g.g_game).message = Some("You need a yellow key to activate this object");
                S_StartSound(g, SoundOrigin::None, sfx_oof as ::core::ffi::c_int);
                return 0 as ::core::ffi::c_int;
            }
        }
        _ => {}
    }
    return EV_DoDoor(g, line, type_0);
}
#[no_mangle]
pub unsafe extern "C" fn EV_DoDoor(g: &mut GameState, 
    mut line: *mut line_t,
    mut type_0: vldoor_e,
) -> ::core::ffi::c_int {
    let mut secnum: ::core::ffi::c_int = 0;
    let mut rtn: ::core::ffi::c_int = 0;
    let mut sec: SectorRef = SectorRef::NONE;
    let mut door: *mut vldoor_t = ::core::ptr::null_mut::<vldoor_t>();
    secnum = -(1 as ::core::ffi::c_int);
    rtn = 0 as ::core::ffi::c_int;
    loop {
        secnum = P_FindSectorFromLineTag(g, line, secnum);
        if !(secnum >= 0 as ::core::ffi::c_int) {
            break;
        }
        sec = SectorRef(secnum as i64);
        if !sec.get(&g.p_setup).specialdata.is_none() {
            continue;
        }
        rtn = 1 as ::core::ffi::c_int;
        door = P_AddSpecial::<vldoor_t>(g, PU_LEVSPEC as ::core::ffi::c_int);
        sec.get_mut(&mut g.p_setup).specialdata = g.p_tick.special_ref(door as *const ::core::ffi::c_void);
        (*door).sector = sec;
        (*door).type_0 = type_0;
        (*door).topwait = VDOORWAIT;
        (*door).speed = (FRACUNIT * 2 as ::core::ffi::c_int) as fixed_t;
        match type_0 as ::core::ffi::c_uint {
            7 => {
                (*door).topheight = P_FindLowestCeilingSurrounding(g, sec);
                (*door).topheight -= 4 as ::core::ffi::c_int * FRACUNIT;
                (*door).direction = -(1 as ::core::ffi::c_int);
                (*door).speed =
                    (FRACUNIT * 2 as ::core::ffi::c_int * 4 as ::core::ffi::c_int) as fixed_t;
                S_StartSound(g, SoundOrigin::sector(g, (*door).sector.ptr(&g.p_setup)),
                    sfx_bdcls as ::core::ffi::c_int,
                );
            }
            2 => {
                (*door).topheight = P_FindLowestCeilingSurrounding(g, sec);
                (*door).topheight -= 4 as ::core::ffi::c_int * FRACUNIT;
                (*door).direction = -(1 as ::core::ffi::c_int);
                S_StartSound(g, SoundOrigin::sector(g, (*door).sector.ptr(&g.p_setup)),
                    sfx_dorcls as ::core::ffi::c_int,
                );
            }
            1 => {
                (*door).topheight = sec.get(&g.p_setup).ceilingheight;
                (*door).direction = -(1 as ::core::ffi::c_int);
                S_StartSound(g, SoundOrigin::sector(g, (*door).sector.ptr(&g.p_setup)),
                    sfx_dorcls as ::core::ffi::c_int,
                );
            }
            5 | 6 => {
                (*door).direction = 1 as ::core::ffi::c_int;
                (*door).topheight = P_FindLowestCeilingSurrounding(g, sec);
                (*door).topheight -= 4 as ::core::ffi::c_int * FRACUNIT;
                (*door).speed =
                    (FRACUNIT * 2 as ::core::ffi::c_int * 4 as ::core::ffi::c_int) as fixed_t;
                if (*door).topheight != sec.get(&g.p_setup).ceilingheight {
                    S_StartSound(g, SoundOrigin::sector(g, (*door).sector.ptr(&g.p_setup)),
                        sfx_bdopn as ::core::ffi::c_int,
                    );
                }
            }
            0 | 3 => {
                (*door).direction = 1 as ::core::ffi::c_int;
                (*door).topheight = P_FindLowestCeilingSurrounding(g, sec);
                (*door).topheight -= 4 as ::core::ffi::c_int * FRACUNIT;
                if (*door).topheight != sec.get(&g.p_setup).ceilingheight {
                    S_StartSound(g, SoundOrigin::sector(g, (*door).sector.ptr(&g.p_setup)),
                        sfx_doropn as ::core::ffi::c_int,
                    );
                }
            }
            _ => {}
        }
    }
    return rtn;
}
#[no_mangle]
pub unsafe extern "C" fn EV_VerticalDoor(g: &mut GameState, mut line: *mut line_t, thing: MobjRef) {
    let mut player: PlayerRef = PlayerRef::NONE;
    let mut sec: SectorRef = SectorRef::NONE;
    let mut door: *mut vldoor_t = ::core::ptr::null_mut::<vldoor_t>();
    let mut side: ::core::ffi::c_int = 0;
    side = 0 as ::core::ffi::c_int;
    player = g.p_tick.mobj(thing).player;
    match (*line).special as ::core::ffi::c_int {
        26 | 32 => {
            if player.is_none() {
                return;
            }
            if player.get(&g.g_game).cards[it_bluecard as ::core::ffi::c_int as usize] == 0
                && player.get(&g.g_game).cards[it_blueskull as ::core::ffi::c_int as usize] == 0
            {
                player.get_mut(&mut g.g_game).message = Some("You need a blue key to open this door");
                S_StartSound(g, SoundOrigin::None, sfx_oof as ::core::ffi::c_int);
                return;
            }
        }
        27 | 34 => {
            if player.is_none() {
                return;
            }
            if player.get(&g.g_game).cards[it_yellowcard as ::core::ffi::c_int as usize] == 0
                && player.get(&g.g_game).cards[it_yellowskull as ::core::ffi::c_int as usize] == 0
            {
                player.get_mut(&mut g.g_game).message = Some("You need a yellow key to open this door");
                S_StartSound(g, SoundOrigin::None, sfx_oof as ::core::ffi::c_int);
                return;
            }
        }
        28 | 33 => {
            if player.is_none() {
                return;
            }
            if player.get(&g.g_game).cards[it_redcard as ::core::ffi::c_int as usize] == 0
                && player.get(&g.g_game).cards[it_redskull as ::core::ffi::c_int as usize] == 0
            {
                player.get_mut(&mut g.g_game).message = Some("You need a red key to open this door");
                S_StartSound(g, SoundOrigin::None, sfx_oof as ::core::ffi::c_int);
                return;
            }
        }
        _ => {}
    }
    sec =
        (*(g.p_setup.sides.as_ptr() as *mut side_t).offset((*line).sidenum[(side ^ 1 as ::core::ffi::c_int) as usize] as isize)).sector;
    if !sec.get(&g.p_setup).specialdata.is_none() {
        door = g.p_tick.special_ptr(sec.get(&g.p_setup).specialdata) as *mut vldoor_t;
        match (*line).special as ::core::ffi::c_int {
            1 | 26 | 27 | 28 | 117 => {
                // `specialdata` may be any kind of special (vanilla reads/writes it as a door).
                // The word vanilla reads as `door->direction` (C offset 48) is `direction` of a door,
                // `count` of a plat and `speed` of a ceiling; for a floor it is padding bytes.
                let (kind, sched) = P_SpecialKind(g, door as *const ::core::ffi::c_void);
                let dir: ::core::ffi::c_int = match kind {
                    SpecialKind::Door => (*door).direction,
                    SpecialKind::Plat => (*(door as *mut plat_t)).count,
                    SpecialKind::Ceiling => (*(door as *mut ceiling_t)).speed,
                    _ => 0,
                };
                let set_dir = |v: ::core::ffi::c_int| match kind {
                    SpecialKind::Door => (*door).direction = v,
                    SpecialKind::Plat => (*(door as *mut plat_t)).count = v,
                    SpecialKind::Ceiling => (*(door as *mut ceiling_t)).speed = v,
                    SpecialKind::Floor => (*(door as *mut floormove_t)).texture = v as ::core::ffi::c_short,
                    SpecialKind::Other => {}
                };
                if dir == -(1 as ::core::ffi::c_int) {
                    set_dir(1);
                } else {
                    if g.p_tick.mobj(thing).player.is_none() {
                        return;
                    }
                    if kind == SpecialKind::Door {
                        (*door).direction = -(1 as ::core::ffi::c_int);
                    } else if kind == SpecialKind::Plat && sched != Sched::Stasis {
                        let plat = door as *mut plat_t;
                        (*plat).wait = -(1 as ::core::ffi::c_int);
                    } else {
                        ::std::eprint!("EV_VerticalDoor: Tried to close something that wasn't a door.\n");
                        set_dir(-(1 as ::core::ffi::c_int));
                    }
                }
                return;
            }
            _ => {}
        }
    }
    match (*line).special as ::core::ffi::c_int {
        117 | 118 => {
            S_StartSound(g, SoundOrigin::sector(g, sec.ptr(&g.p_setup)),
                sfx_bdopn as ::core::ffi::c_int,
            );
        }
        1 | 31 => {
            S_StartSound(g, SoundOrigin::sector(g, sec.ptr(&g.p_setup)),
                sfx_doropn as ::core::ffi::c_int,
            );
        }
        _ => {
            S_StartSound(g, SoundOrigin::sector(g, sec.ptr(&g.p_setup)),
                sfx_doropn as ::core::ffi::c_int,
            );
        }
    }
    door = P_AddSpecial::<vldoor_t>(g, PU_LEVSPEC as ::core::ffi::c_int);
    sec.get_mut(&mut g.p_setup).specialdata = g.p_tick.special_ref(door as *const ::core::ffi::c_void);
    (*door).sector = sec;
    (*door).direction = 1 as ::core::ffi::c_int;
    (*door).speed = (FRACUNIT * 2 as ::core::ffi::c_int) as fixed_t;
    (*door).topwait = VDOORWAIT;
    match (*line).special as ::core::ffi::c_int {
        1 | 26 | 27 | 28 => {
            (*door).type_0 = vld_normal;
        }
        31 | 32 | 33 | 34 => {
            (*door).type_0 = vld_open;
            (*line).special = 0 as ::core::ffi::c_short;
        }
        117 => {
            (*door).type_0 = vld_blazeRaise;
            (*door).speed =
                (FRACUNIT * 2 as ::core::ffi::c_int * 4 as ::core::ffi::c_int) as fixed_t;
        }
        118 => {
            (*door).type_0 = vld_blazeOpen;
            (*line).special = 0 as ::core::ffi::c_short;
            (*door).speed =
                (FRACUNIT * 2 as ::core::ffi::c_int * 4 as ::core::ffi::c_int) as fixed_t;
        }
        _ => {}
    }
    (*door).topheight = P_FindLowestCeilingSurrounding(g, sec);
    (*door).topheight -= 4 as ::core::ffi::c_int * FRACUNIT;
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnDoorCloseIn30(g: &mut GameState, sec: SectorRef) {
    let mut door: *mut vldoor_t = ::core::ptr::null_mut::<vldoor_t>();
    door = P_AddSpecial::<vldoor_t>(g, PU_LEVSPEC as ::core::ffi::c_int);
    sec.get_mut(&mut g.p_setup).specialdata = g.p_tick.special_ref(door as *const ::core::ffi::c_void);
    sec.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
    (*door).sector = sec;
    (*door).direction = 0 as ::core::ffi::c_int;
    (*door).type_0 = vld_normal;
    (*door).speed = (FRACUNIT * 2 as ::core::ffi::c_int) as fixed_t;
    (*door).topcountdown = 30 as ::core::ffi::c_int * TICRATE;
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnDoorRaiseIn5Mins(g: &mut GameState, 
    sec: SectorRef,
    mut secnum: ::core::ffi::c_int,
) {
    let mut door: *mut vldoor_t = ::core::ptr::null_mut::<vldoor_t>();
    door = P_AddSpecial::<vldoor_t>(g, PU_LEVSPEC as ::core::ffi::c_int);
    sec.get_mut(&mut g.p_setup).specialdata = g.p_tick.special_ref(door as *const ::core::ffi::c_void);
    sec.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
    (*door).sector = sec;
    (*door).direction = 2 as ::core::ffi::c_int;
    (*door).type_0 = vld_raiseIn5Mins;
    (*door).speed = (FRACUNIT * 2 as ::core::ffi::c_int) as fixed_t;
    (*door).topheight = P_FindLowestCeilingSurrounding(g, sec);
    (*door).topheight -= 4 as ::core::ffi::c_int * FRACUNIT;
    (*door).topwait = VDOORWAIT;
    (*door).topcountdown = 5 as ::core::ffi::c_int * 60 as ::core::ffi::c_int * TICRATE;
}
