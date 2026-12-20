use crate::types::*;
extern "C" {
    fn I_Error(error: *mut ::core::ffi::c_char, ...);
    fn Z_Malloc(
        size: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
        ptr: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn P_Random() -> ::core::ffi::c_int;
    static mut sectors: *mut sector_t;
    static mut sides: *mut side_t;
    fn P_AddThinker(thinker: *mut thinker_t);
    fn P_RemoveThinker(thinker: *mut thinker_t);
    fn P_FindLowestFloorSurrounding(sec: *mut sector_t) -> fixed_t;
    fn P_FindHighestFloorSurrounding(sec: *mut sector_t) -> fixed_t;
    fn P_FindNextHighestFloor(sec: *mut sector_t, currentheight: ::core::ffi::c_int) -> fixed_t;
    fn P_FindSectorFromLineTag(line: *mut line_t, start: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn T_MovePlane(
        sector: *mut sector_t,
        speed: fixed_t,
        dest: fixed_t,
        crush: boolean,
        floorOrCeiling: ::core::ffi::c_int,
        direction: ::core::ffi::c_int,
    ) -> result_e;
    fn S_StartSound(origin: *mut ::core::ffi::c_void, sound_id: ::core::ffi::c_int);
    static mut leveltime: ::core::ffi::c_int;
}
#[no_mangle]
pub static mut activeplats: [*mut plat_t; 30] = [::core::ptr::null::<plat_t>() as *mut plat_t; 30];
#[no_mangle]
pub unsafe extern "C" fn T_PlatRaise(mut plat: *mut plat_t) {
    let mut res: result_e = ok;
    match (*plat).status as ::core::ffi::c_uint {
        0 => {
            res = T_MovePlane(
                (*plat).sector,
                (*plat).speed,
                (*plat).high,
                (*plat).crush,
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            if (*plat).type_0 as ::core::ffi::c_uint
                == raiseAndChange as ::core::ffi::c_int as ::core::ffi::c_uint
                || (*plat).type_0 as ::core::ffi::c_uint
                    == raiseToNearestAndChange as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if leveltime & 7 as ::core::ffi::c_int == 0 {
                    S_StartSound(
                        &raw mut (*(*plat).sector).soundorg as *mut ::core::ffi::c_void,
                        sfx_stnmov as ::core::ffi::c_int,
                    );
                }
            }
            if res as ::core::ffi::c_uint == crushed as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*plat).crush == 0
            {
                (*plat).count = (*plat).wait;
                (*plat).status = down;
                S_StartSound(
                    &raw mut (*(*plat).sector).soundorg as *mut ::core::ffi::c_void,
                    sfx_pstart as ::core::ffi::c_int,
                );
            } else if res as ::core::ffi::c_uint
                == pastdest as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                (*plat).count = (*plat).wait;
                (*plat).status = waiting;
                S_StartSound(
                    &raw mut (*(*plat).sector).soundorg as *mut ::core::ffi::c_void,
                    sfx_pstop as ::core::ffi::c_int,
                );
                match (*plat).type_0 as ::core::ffi::c_uint {
                    4 | 1 => {
                        P_RemoveActivePlat(plat);
                    }
                    2 | 3 => {
                        P_RemoveActivePlat(plat);
                    }
                    _ => {}
                }
            }
        }
        1 => {
            res = T_MovePlane(
                (*plat).sector,
                (*plat).speed,
                (*plat).low,
                false_0 as boolean,
                0 as ::core::ffi::c_int,
                -(1 as ::core::ffi::c_int),
            );
            if res as ::core::ffi::c_uint == pastdest as ::core::ffi::c_int as ::core::ffi::c_uint {
                (*plat).count = (*plat).wait;
                (*plat).status = waiting;
                S_StartSound(
                    &raw mut (*(*plat).sector).soundorg as *mut ::core::ffi::c_void,
                    sfx_pstop as ::core::ffi::c_int,
                );
            }
        }
        2 => {
            (*plat).count -= 1;
            if (*plat).count == 0 {
                if (*(*plat).sector).floorheight == (*plat).low {
                    (*plat).status = up;
                } else {
                    (*plat).status = down;
                }
                S_StartSound(
                    &raw mut (*(*plat).sector).soundorg as *mut ::core::ffi::c_void,
                    sfx_pstart as ::core::ffi::c_int,
                );
            }
        }
        3 | _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn EV_DoPlat(
    mut line: *mut line_t,
    mut type_0: plattype_e,
    mut amount: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut plat: *mut plat_t = ::core::ptr::null_mut::<plat_t>();
    let mut secnum: ::core::ffi::c_int = 0;
    let mut rtn: ::core::ffi::c_int = 0;
    let mut sec: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    secnum = -(1 as ::core::ffi::c_int);
    rtn = 0 as ::core::ffi::c_int;
    match type_0 as ::core::ffi::c_uint {
        0 => {
            P_ActivateInStasis((*line).tag as ::core::ffi::c_int);
        }
        _ => {}
    }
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
        plat = Z_Malloc(
            ::core::mem::size_of::<plat_t>() as ::core::ffi::c_int,
            PU_LEVSPEC as ::core::ffi::c_int,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ) as *mut plat_t;
        P_AddThinker(&raw mut (*plat).thinker);
        (*plat).type_0 = type_0;
        (*plat).sector = sec;
        (*(*plat).sector).specialdata = plat as *mut ::core::ffi::c_void;
        (*plat).thinker.function.acp1 =
            ::core::mem::transmute::<Option<unsafe extern "C" fn(*mut plat_t) -> ()>, actionf_p1>(
                Some(T_PlatRaise as unsafe extern "C" fn(*mut plat_t) -> ()),
            );
        (*plat).crush = false_0 as boolean;
        (*plat).tag = (*line).tag as ::core::ffi::c_int;
        match type_0 as ::core::ffi::c_uint {
            3 => {
                (*plat).speed = (PLATSPEED / 2 as ::core::ffi::c_int) as fixed_t;
                (*sec).floorpic = (*(*sides
                    .offset((*line).sidenum[0 as ::core::ffi::c_int as usize] as isize))
                .sector)
                    .floorpic;
                (*plat).high =
                    P_FindNextHighestFloor(sec, (*sec).floorheight as ::core::ffi::c_int);
                (*plat).wait = 0 as ::core::ffi::c_int;
                (*plat).status = up;
                (*sec).special = 0 as ::core::ffi::c_short;
                S_StartSound(
                    &raw mut (*sec).soundorg as *mut ::core::ffi::c_void,
                    sfx_stnmov as ::core::ffi::c_int,
                );
            }
            2 => {
                (*plat).speed = (PLATSPEED / 2 as ::core::ffi::c_int) as fixed_t;
                (*sec).floorpic = (*(*sides
                    .offset((*line).sidenum[0 as ::core::ffi::c_int as usize] as isize))
                .sector)
                    .floorpic;
                (*plat).high =
                    ((*sec).floorheight as ::core::ffi::c_int + amount * FRACUNIT) as fixed_t;
                (*plat).wait = 0 as ::core::ffi::c_int;
                (*plat).status = up;
                S_StartSound(
                    &raw mut (*sec).soundorg as *mut ::core::ffi::c_void,
                    sfx_stnmov as ::core::ffi::c_int,
                );
            }
            1 => {
                (*plat).speed = (PLATSPEED * 4 as ::core::ffi::c_int) as fixed_t;
                (*plat).low = P_FindLowestFloorSurrounding(sec);
                if (*plat).low > (*sec).floorheight {
                    (*plat).low = (*sec).floorheight;
                }
                (*plat).high = (*sec).floorheight;
                (*plat).wait = TICRATE * PLATWAIT;
                (*plat).status = down;
                S_StartSound(
                    &raw mut (*sec).soundorg as *mut ::core::ffi::c_void,
                    sfx_pstart as ::core::ffi::c_int,
                );
            }
            4 => {
                (*plat).speed = (PLATSPEED * 8 as ::core::ffi::c_int) as fixed_t;
                (*plat).low = P_FindLowestFloorSurrounding(sec);
                if (*plat).low > (*sec).floorheight {
                    (*plat).low = (*sec).floorheight;
                }
                (*plat).high = (*sec).floorheight;
                (*plat).wait = TICRATE * PLATWAIT;
                (*plat).status = down;
                S_StartSound(
                    &raw mut (*sec).soundorg as *mut ::core::ffi::c_void,
                    sfx_pstart as ::core::ffi::c_int,
                );
            }
            0 => {
                (*plat).speed = PLATSPEED as fixed_t;
                (*plat).low = P_FindLowestFloorSurrounding(sec);
                if (*plat).low > (*sec).floorheight {
                    (*plat).low = (*sec).floorheight;
                }
                (*plat).high = P_FindHighestFloorSurrounding(sec);
                if (*plat).high < (*sec).floorheight {
                    (*plat).high = (*sec).floorheight;
                }
                (*plat).wait = TICRATE * PLATWAIT;
                (*plat).status = (P_Random() & 1 as ::core::ffi::c_int) as plat_e;
                S_StartSound(
                    &raw mut (*sec).soundorg as *mut ::core::ffi::c_void,
                    sfx_pstart as ::core::ffi::c_int,
                );
            }
            _ => {}
        }
        P_AddActivePlat(plat);
    }
    return rtn;
}
#[no_mangle]
pub unsafe extern "C" fn P_ActivateInStasis(mut tag: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLATS {
        if !activeplats[i as usize].is_null()
            && (*activeplats[i as usize]).tag == tag
            && (*activeplats[i as usize]).status as ::core::ffi::c_uint
                == in_stasis as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*activeplats[i as usize]).status = (*activeplats[i as usize]).oldstatus;
            (*activeplats[i as usize]).thinker.function.acp1 = ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut plat_t) -> ()>,
                actionf_p1,
            >(Some(
                T_PlatRaise as unsafe extern "C" fn(*mut plat_t) -> (),
            ));
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn EV_StopPlat(mut line: *mut line_t) {
    let mut j: ::core::ffi::c_int = 0;
    j = 0 as ::core::ffi::c_int;
    while j < MAXPLATS {
        if !activeplats[j as usize].is_null()
            && (*activeplats[j as usize]).status as ::core::ffi::c_uint
                != in_stasis as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*activeplats[j as usize]).tag == (*line).tag as ::core::ffi::c_int
        {
            (*activeplats[j as usize]).oldstatus = (*activeplats[j as usize]).status;
            (*activeplats[j as usize]).status = in_stasis;
            (*activeplats[j as usize]).thinker.function.acv =
                ::core::mem::transmute::<*mut ::core::ffi::c_void, actionf_v>(NULL);
        }
        j += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_AddActivePlat(mut plat: *mut plat_t) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLATS {
        if activeplats[i as usize].is_null() {
            activeplats[i as usize] = plat;
            return;
        }
        i += 1;
    }
    I_Error(
        b"P_AddActivePlat: no more plats!\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn P_RemoveActivePlat(mut plat: *mut plat_t) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLATS {
        if plat == activeplats[i as usize] {
            (*(*activeplats[i as usize]).sector).specialdata = NULL;
            P_RemoveThinker(
                &raw mut (**(&raw mut activeplats as *mut *mut plat_t).offset(i as isize)).thinker,
            );
            activeplats[i as usize] = ::core::ptr::null_mut::<plat_t>();
            return;
        }
        i += 1;
    }
    I_Error(
        b"P_RemoveActivePlat: can't find plat!\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    );
}
