use crate::types::*;
extern "C" {
    static mut stderr: *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn Z_Malloc(
        size: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
        ptr: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    static mut sectors: *mut sector_t;
    static mut sides: *mut side_t;
    fn P_AddThinker(thinker: *mut thinker_t);
    fn P_RemoveThinker(thinker: *mut thinker_t);
    fn P_FindLowestCeilingSurrounding(sec: *mut sector_t) -> fixed_t;
    fn P_FindSectorFromLineTag(line: *mut line_t, start: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn T_PlatRaise(plat: *mut plat_t);
    fn T_MovePlane(
        sector: *mut sector_t,
        speed: fixed_t,
        dest: fixed_t,
        crush: boolean,
        floorOrCeiling: ::core::ffi::c_int,
        direction: ::core::ffi::c_int,
    ) -> result_e;
    fn S_StartSound(origin: *mut ::core::ffi::c_void, sound_id: ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn T_VerticalDoor(mut door: *mut vldoor_t) {
    let mut res: result_e = ok;
    match (*door).direction {
        0 => {
            (*door).topcountdown -= 1;
            if (*door).topcountdown == 0 {
                match (*door).type_0 as ::core::ffi::c_uint {
                    5 => {
                        (*door).direction = -(1 as ::core::ffi::c_int);
                        S_StartSound(
                            &raw mut (*(*door).sector).soundorg as *mut ::core::ffi::c_void,
                            sfx_bdcls as ::core::ffi::c_int,
                        );
                    }
                    0 => {
                        (*door).direction = -(1 as ::core::ffi::c_int);
                        S_StartSound(
                            &raw mut (*(*door).sector).soundorg as *mut ::core::ffi::c_void,
                            sfx_dorcls as ::core::ffi::c_int,
                        );
                    }
                    1 => {
                        (*door).direction = 1 as ::core::ffi::c_int;
                        S_StartSound(
                            &raw mut (*(*door).sector).soundorg as *mut ::core::ffi::c_void,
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
                        S_StartSound(
                            &raw mut (*(*door).sector).soundorg as *mut ::core::ffi::c_void,
                            sfx_doropn as ::core::ffi::c_int,
                        );
                    }
                    _ => {}
                }
            }
        }
        -1 => {
            res = T_MovePlane(
                (*door).sector,
                (*door).speed,
                (*(*door).sector).floorheight,
                false_0 as boolean,
                1 as ::core::ffi::c_int,
                (*door).direction,
            );
            if res as ::core::ffi::c_uint == pastdest as ::core::ffi::c_int as ::core::ffi::c_uint {
                match (*door).type_0 as ::core::ffi::c_uint {
                    5 | 7 => {
                        (*(*door).sector).specialdata = NULL;
                        P_RemoveThinker(&raw mut (*door).thinker);
                        S_StartSound(
                            &raw mut (*(*door).sector).soundorg as *mut ::core::ffi::c_void,
                            sfx_bdcls as ::core::ffi::c_int,
                        );
                    }
                    0 | 2 => {
                        (*(*door).sector).specialdata = NULL;
                        P_RemoveThinker(&raw mut (*door).thinker);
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
                        S_StartSound(
                            &raw mut (*(*door).sector).soundorg as *mut ::core::ffi::c_void,
                            sfx_doropn as ::core::ffi::c_int,
                        );
                    }
                }
            }
        }
        1 => {
            res = T_MovePlane(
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
                        (*(*door).sector).specialdata = NULL;
                        P_RemoveThinker(&raw mut (*door).thinker);
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn EV_DoLockedDoor(
    mut line: *mut line_t,
    mut type_0: vldoor_e,
    mut thing: *mut mobj_t,
) -> ::core::ffi::c_int {
    let mut p: *mut player_t = ::core::ptr::null_mut::<player_t>();
    p = (*thing).player as *mut player_t;
    if p.is_null() {
        return 0 as ::core::ffi::c_int;
    }
    match (*line).special as ::core::ffi::c_int {
        99 | 133 => {
            if p.is_null() {
                return 0 as ::core::ffi::c_int;
            }
            if (*p).cards[it_bluecard as ::core::ffi::c_int as usize] == 0
                && (*p).cards[it_blueskull as ::core::ffi::c_int as usize] == 0
            {
                (*p).message = b"You need a blue key to activate this object\0" as *const u8
                    as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                S_StartSound(NULL, sfx_oof as ::core::ffi::c_int);
                return 0 as ::core::ffi::c_int;
            }
        }
        134 | 135 => {
            if p.is_null() {
                return 0 as ::core::ffi::c_int;
            }
            if (*p).cards[it_redcard as ::core::ffi::c_int as usize] == 0
                && (*p).cards[it_redskull as ::core::ffi::c_int as usize] == 0
            {
                (*p).message = b"You need a red key to activate this object\0" as *const u8
                    as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                S_StartSound(NULL, sfx_oof as ::core::ffi::c_int);
                return 0 as ::core::ffi::c_int;
            }
        }
        136 | 137 => {
            if p.is_null() {
                return 0 as ::core::ffi::c_int;
            }
            if (*p).cards[it_yellowcard as ::core::ffi::c_int as usize] == 0
                && (*p).cards[it_yellowskull as ::core::ffi::c_int as usize] == 0
            {
                (*p).message = b"You need a yellow key to activate this object\0" as *const u8
                    as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                S_StartSound(NULL, sfx_oof as ::core::ffi::c_int);
                return 0 as ::core::ffi::c_int;
            }
        }
        _ => {}
    }
    return EV_DoDoor(line, type_0);
}
#[no_mangle]
pub unsafe extern "C" fn EV_DoDoor(
    mut line: *mut line_t,
    mut type_0: vldoor_e,
) -> ::core::ffi::c_int {
    let mut secnum: ::core::ffi::c_int = 0;
    let mut rtn: ::core::ffi::c_int = 0;
    let mut sec: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut door: *mut vldoor_t = ::core::ptr::null_mut::<vldoor_t>();
    secnum = -(1 as ::core::ffi::c_int);
    rtn = 0 as ::core::ffi::c_int;
    loop {
        secnum = P_FindSectorFromLineTag(line, secnum);
        if !(secnum >= 0 as ::core::ffi::c_int) {
            break;
        }
        sec = sectors.offset(secnum as isize) as *mut sector_t;
        if !(*sec).specialdata.is_null() {
            continue;
        }
        rtn = 1 as ::core::ffi::c_int;
        door = Z_Malloc(
            ::core::mem::size_of::<vldoor_t>() as ::core::ffi::c_int,
            PU_LEVSPEC as ::core::ffi::c_int,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ) as *mut vldoor_t;
        P_AddThinker(&raw mut (*door).thinker);
        (*sec).specialdata = door as *mut ::core::ffi::c_void;
        (*door).thinker.function.acp1 = ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut vldoor_t) -> ()>,
            actionf_p1,
        >(Some(
            T_VerticalDoor as unsafe extern "C" fn(*mut vldoor_t) -> (),
        ));
        (*door).sector = sec;
        (*door).type_0 = type_0;
        (*door).topwait = VDOORWAIT;
        (*door).speed = (FRACUNIT * 2 as ::core::ffi::c_int) as fixed_t;
        match type_0 as ::core::ffi::c_uint {
            7 => {
                (*door).topheight = P_FindLowestCeilingSurrounding(sec);
                (*door).topheight -= 4 as ::core::ffi::c_int * FRACUNIT;
                (*door).direction = -(1 as ::core::ffi::c_int);
                (*door).speed =
                    (FRACUNIT * 2 as ::core::ffi::c_int * 4 as ::core::ffi::c_int) as fixed_t;
                S_StartSound(
                    &raw mut (*(*door).sector).soundorg as *mut ::core::ffi::c_void,
                    sfx_bdcls as ::core::ffi::c_int,
                );
            }
            2 => {
                (*door).topheight = P_FindLowestCeilingSurrounding(sec);
                (*door).topheight -= 4 as ::core::ffi::c_int * FRACUNIT;
                (*door).direction = -(1 as ::core::ffi::c_int);
                S_StartSound(
                    &raw mut (*(*door).sector).soundorg as *mut ::core::ffi::c_void,
                    sfx_dorcls as ::core::ffi::c_int,
                );
            }
            1 => {
                (*door).topheight = (*sec).ceilingheight;
                (*door).direction = -(1 as ::core::ffi::c_int);
                S_StartSound(
                    &raw mut (*(*door).sector).soundorg as *mut ::core::ffi::c_void,
                    sfx_dorcls as ::core::ffi::c_int,
                );
            }
            5 | 6 => {
                (*door).direction = 1 as ::core::ffi::c_int;
                (*door).topheight = P_FindLowestCeilingSurrounding(sec);
                (*door).topheight -= 4 as ::core::ffi::c_int * FRACUNIT;
                (*door).speed =
                    (FRACUNIT * 2 as ::core::ffi::c_int * 4 as ::core::ffi::c_int) as fixed_t;
                if (*door).topheight != (*sec).ceilingheight {
                    S_StartSound(
                        &raw mut (*(*door).sector).soundorg as *mut ::core::ffi::c_void,
                        sfx_bdopn as ::core::ffi::c_int,
                    );
                }
            }
            0 | 3 => {
                (*door).direction = 1 as ::core::ffi::c_int;
                (*door).topheight = P_FindLowestCeilingSurrounding(sec);
                (*door).topheight -= 4 as ::core::ffi::c_int * FRACUNIT;
                if (*door).topheight != (*sec).ceilingheight {
                    S_StartSound(
                        &raw mut (*(*door).sector).soundorg as *mut ::core::ffi::c_void,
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
pub unsafe extern "C" fn EV_VerticalDoor(mut line: *mut line_t, mut thing: *mut mobj_t) {
    let mut player: *mut player_t = ::core::ptr::null_mut::<player_t>();
    let mut sec: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut door: *mut vldoor_t = ::core::ptr::null_mut::<vldoor_t>();
    let mut side: ::core::ffi::c_int = 0;
    side = 0 as ::core::ffi::c_int;
    player = (*thing).player as *mut player_t;
    match (*line).special as ::core::ffi::c_int {
        26 | 32 => {
            if player.is_null() {
                return;
            }
            if (*player).cards[it_bluecard as ::core::ffi::c_int as usize] == 0
                && (*player).cards[it_blueskull as ::core::ffi::c_int as usize] == 0
            {
                (*player).message = b"You need a blue key to open this door\0" as *const u8
                    as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                S_StartSound(NULL, sfx_oof as ::core::ffi::c_int);
                return;
            }
        }
        27 | 34 => {
            if player.is_null() {
                return;
            }
            if (*player).cards[it_yellowcard as ::core::ffi::c_int as usize] == 0
                && (*player).cards[it_yellowskull as ::core::ffi::c_int as usize] == 0
            {
                (*player).message = b"You need a yellow key to open this door\0" as *const u8
                    as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                S_StartSound(NULL, sfx_oof as ::core::ffi::c_int);
                return;
            }
        }
        28 | 33 => {
            if player.is_null() {
                return;
            }
            if (*player).cards[it_redcard as ::core::ffi::c_int as usize] == 0
                && (*player).cards[it_redskull as ::core::ffi::c_int as usize] == 0
            {
                (*player).message = b"You need a red key to open this door\0" as *const u8
                    as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                S_StartSound(NULL, sfx_oof as ::core::ffi::c_int);
                return;
            }
        }
        _ => {}
    }
    sec =
        (*sides.offset((*line).sidenum[(side ^ 1 as ::core::ffi::c_int) as usize] as isize)).sector;
    if !(*sec).specialdata.is_null() {
        door = (*sec).specialdata as *mut vldoor_t;
        match (*line).special as ::core::ffi::c_int {
            1 | 26 | 27 | 28 | 117 => {
                if (*door).direction == -(1 as ::core::ffi::c_int) {
                    (*door).direction = 1 as ::core::ffi::c_int;
                } else {
                    if (*thing).player.is_null() {
                        return;
                    }
                    if (*door).thinker.function.acp1
                        == ::core::mem::transmute::<
                            Option<unsafe extern "C" fn(*mut vldoor_t) -> ()>,
                            actionf_p1,
                        >(Some(
                            T_VerticalDoor as unsafe extern "C" fn(*mut vldoor_t) -> (),
                        ))
                    {
                        (*door).direction = -(1 as ::core::ffi::c_int);
                    } else if (*door).thinker.function.acp1
                        == ::core::mem::transmute::<
                            Option<unsafe extern "C" fn(*mut plat_t) -> ()>,
                            actionf_p1,
                        >(Some(
                            T_PlatRaise as unsafe extern "C" fn(*mut plat_t) -> (),
                        ))
                    {
                        let mut plat: *mut plat_t = ::core::ptr::null_mut::<plat_t>();
                        plat = door as *mut plat_t;
                        (*plat).wait = -(1 as ::core::ffi::c_int);
                    } else {
                        fprintf(
                            stderr,
                            b"EV_VerticalDoor: Tried to close something that wasn't a door.\n\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        (*door).direction = -(1 as ::core::ffi::c_int);
                    }
                }
                return;
            }
            _ => {}
        }
    }
    match (*line).special as ::core::ffi::c_int {
        117 | 118 => {
            S_StartSound(
                &raw mut (*sec).soundorg as *mut ::core::ffi::c_void,
                sfx_bdopn as ::core::ffi::c_int,
            );
        }
        1 | 31 => {
            S_StartSound(
                &raw mut (*sec).soundorg as *mut ::core::ffi::c_void,
                sfx_doropn as ::core::ffi::c_int,
            );
        }
        _ => {
            S_StartSound(
                &raw mut (*sec).soundorg as *mut ::core::ffi::c_void,
                sfx_doropn as ::core::ffi::c_int,
            );
        }
    }
    door = Z_Malloc(
        ::core::mem::size_of::<vldoor_t>() as ::core::ffi::c_int,
        PU_LEVSPEC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut vldoor_t;
    P_AddThinker(&raw mut (*door).thinker);
    (*sec).specialdata = door as *mut ::core::ffi::c_void;
    (*door).thinker.function.acp1 =
        ::core::mem::transmute::<Option<unsafe extern "C" fn(*mut vldoor_t) -> ()>, actionf_p1>(
            Some(T_VerticalDoor as unsafe extern "C" fn(*mut vldoor_t) -> ()),
        );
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
    (*door).topheight = P_FindLowestCeilingSurrounding(sec);
    (*door).topheight -= 4 as ::core::ffi::c_int * FRACUNIT;
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnDoorCloseIn30(mut sec: *mut sector_t) {
    let mut door: *mut vldoor_t = ::core::ptr::null_mut::<vldoor_t>();
    door = Z_Malloc(
        ::core::mem::size_of::<vldoor_t>() as ::core::ffi::c_int,
        PU_LEVSPEC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut vldoor_t;
    P_AddThinker(&raw mut (*door).thinker);
    (*sec).specialdata = door as *mut ::core::ffi::c_void;
    (*sec).special = 0 as ::core::ffi::c_short;
    (*door).thinker.function.acp1 =
        ::core::mem::transmute::<Option<unsafe extern "C" fn(*mut vldoor_t) -> ()>, actionf_p1>(
            Some(T_VerticalDoor as unsafe extern "C" fn(*mut vldoor_t) -> ()),
        );
    (*door).sector = sec;
    (*door).direction = 0 as ::core::ffi::c_int;
    (*door).type_0 = vld_normal;
    (*door).speed = (FRACUNIT * 2 as ::core::ffi::c_int) as fixed_t;
    (*door).topcountdown = 30 as ::core::ffi::c_int * TICRATE;
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnDoorRaiseIn5Mins(
    mut sec: *mut sector_t,
    mut secnum: ::core::ffi::c_int,
) {
    let mut door: *mut vldoor_t = ::core::ptr::null_mut::<vldoor_t>();
    door = Z_Malloc(
        ::core::mem::size_of::<vldoor_t>() as ::core::ffi::c_int,
        PU_LEVSPEC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut vldoor_t;
    P_AddThinker(&raw mut (*door).thinker);
    (*sec).specialdata = door as *mut ::core::ffi::c_void;
    (*sec).special = 0 as ::core::ffi::c_short;
    (*door).thinker.function.acp1 =
        ::core::mem::transmute::<Option<unsafe extern "C" fn(*mut vldoor_t) -> ()>, actionf_p1>(
            Some(T_VerticalDoor as unsafe extern "C" fn(*mut vldoor_t) -> ()),
        );
    (*door).sector = sec;
    (*door).direction = 2 as ::core::ffi::c_int;
    (*door).type_0 = vld_raiseIn5Mins;
    (*door).speed = (FRACUNIT * 2 as ::core::ffi::c_int) as fixed_t;
    (*door).topheight = P_FindLowestCeilingSurrounding(sec);
    (*door).topheight -= 4 as ::core::ffi::c_int * FRACUNIT;
    (*door).topwait = VDOORWAIT;
    (*door).topcountdown = 5 as ::core::ffi::c_int * 60 as ::core::ffi::c_int * TICRATE;
}
