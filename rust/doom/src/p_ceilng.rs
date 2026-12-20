use crate::types::*;
use crate::src::p_floor::{T_MovePlane};
use crate::src::p_spec::{P_FindHighestCeilingSurrounding, P_FindSectorFromLineTag};
use crate::src::p_tick::{P_AddThinker, P_RemoveThinker};
use crate::src::s_sound::{S_StartSound};
use crate::src::z_zone::{Z_Malloc};
use crate::src::game::GAME;
#[no_mangle]
pub unsafe extern "C" fn T_MoveCeiling(mut ceiling: *mut ceiling_t) {
    let mut res: result_e = ok;
    match (*ceiling).direction {
        1 => {
            res = T_MovePlane(
                (*ceiling).sector,
                (*ceiling).speed,
                (*ceiling).topheight,
                false_0 as boolean,
                1 as ::core::ffi::c_int,
                (*ceiling).direction,
            );
            if GAME.p_tick.leveltime & 7 as ::core::ffi::c_int == 0 {
                match (*ceiling).type_0 as ::core::ffi::c_uint {
                    5 => {}
                    _ => {
                        S_StartSound(&mut GAME, 
                            &raw mut (*(*ceiling).sector).soundorg as *mut ::core::ffi::c_void,
                            sfx_stnmov as ::core::ffi::c_int,
                        );
                    }
                }
            }
            if res as ::core::ffi::c_uint == pastdest as ::core::ffi::c_int as ::core::ffi::c_uint {
                let mut current_block_7: u64;
                match (*ceiling).type_0 as ::core::ffi::c_uint {
                    1 => {
                        P_RemoveActiveCeiling(ceiling);
                        current_block_7 = 10599921512955367680;
                    }
                    5 => {
                        S_StartSound(&mut GAME, 
                            &raw mut (*(*ceiling).sector).soundorg as *mut ::core::ffi::c_void,
                            sfx_pstop as ::core::ffi::c_int,
                        );
                        current_block_7 = 17225282106077580266;
                    }
                    4 | 3 => {
                        current_block_7 = 17225282106077580266;
                    }
                    _ => {
                        current_block_7 = 10599921512955367680;
                    }
                }
                match current_block_7 {
                    17225282106077580266 => {
                        (*ceiling).direction = -(1 as ::core::ffi::c_int);
                    }
                    _ => {}
                }
            }
        }
        -1 => {
            res = T_MovePlane(
                (*ceiling).sector,
                (*ceiling).speed,
                (*ceiling).bottomheight,
                (*ceiling).crush,
                1 as ::core::ffi::c_int,
                (*ceiling).direction,
            );
            if GAME.p_tick.leveltime & 7 as ::core::ffi::c_int == 0 {
                match (*ceiling).type_0 as ::core::ffi::c_uint {
                    5 => {}
                    _ => {
                        S_StartSound(&mut GAME, 
                            &raw mut (*(*ceiling).sector).soundorg as *mut ::core::ffi::c_void,
                            sfx_stnmov as ::core::ffi::c_int,
                        );
                    }
                }
            }
            if res as ::core::ffi::c_uint == pastdest as ::core::ffi::c_int as ::core::ffi::c_uint {
                let mut current_block_19: u64;
                match (*ceiling).type_0 as ::core::ffi::c_uint {
                    5 => {
                        S_StartSound(&mut GAME, 
                            &raw mut (*(*ceiling).sector).soundorg as *mut ::core::ffi::c_void,
                            sfx_pstop as ::core::ffi::c_int,
                        );
                        current_block_19 = 6238849917041036143;
                    }
                    3 => {
                        current_block_19 = 6238849917041036143;
                    }
                    4 => {
                        current_block_19 = 12984810581895796367;
                    }
                    2 | 0 => {
                        P_RemoveActiveCeiling(ceiling);
                        current_block_19 = 16924917904204750491;
                    }
                    _ => {
                        current_block_19 = 16924917904204750491;
                    }
                }
                match current_block_19 {
                    6238849917041036143 => {
                        (*ceiling).speed = CEILSPEED as fixed_t;
                        current_block_19 = 12984810581895796367;
                    }
                    _ => {}
                }
                match current_block_19 {
                    12984810581895796367 => {
                        (*ceiling).direction = 1 as ::core::ffi::c_int;
                    }
                    _ => {}
                }
            } else if res as ::core::ffi::c_uint
                == crushed as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                match (*ceiling).type_0 as ::core::ffi::c_uint {
                    5 | 3 | 2 => {
                        (*ceiling).speed = (CEILSPEED / 8 as ::core::ffi::c_int) as fixed_t;
                    }
                    _ => {}
                }
            }
        }
        0 | _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn EV_DoCeiling(
    mut line: *mut line_t,
    mut type_0: ceiling_e,
) -> ::core::ffi::c_int {
    let mut secnum: ::core::ffi::c_int = 0;
    let mut rtn: ::core::ffi::c_int = 0;
    let mut sec: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut ceiling: *mut ceiling_t = ::core::ptr::null_mut::<ceiling_t>();
    secnum = -(1 as ::core::ffi::c_int);
    rtn = 0 as ::core::ffi::c_int;
    match type_0 as ::core::ffi::c_uint {
        4 | 5 | 3 => {
            P_ActivateInStasisCeiling(line);
        }
        _ => {}
    }
    loop {
        secnum = P_FindSectorFromLineTag(line, secnum);
        if !(secnum >= 0 as ::core::ffi::c_int) {
            break;
        }
        sec = GAME.p_setup.sectors.offset(secnum as isize) as *mut sector_t;
        if !(*sec).specialdata.is_null() {
            continue;
        }
        rtn = 1 as ::core::ffi::c_int;
        ceiling = Z_Malloc(&mut GAME, 
            ::core::mem::size_of::<ceiling_t>() as ::core::ffi::c_int,
            PU_LEVSPEC as ::core::ffi::c_int,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ) as *mut ceiling_t;
        P_AddThinker(&raw mut (*ceiling).thinker);
        (*sec).specialdata = ceiling as *mut ::core::ffi::c_void;
        (*ceiling).thinker.function.acp1 = ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut ceiling_t) -> ()>,
            actionf_p1,
        >(Some(
            T_MoveCeiling as unsafe extern "C" fn(*mut ceiling_t) -> (),
        ));
        (*ceiling).sector = sec;
        (*ceiling).crush = false_0 as boolean;
        let mut current_block_26: u64;
        match type_0 as ::core::ffi::c_uint {
            4 => {
                (*ceiling).crush = true_0 as boolean;
                (*ceiling).topheight = (*sec).ceilingheight;
                (*ceiling).bottomheight = ((*sec).floorheight as ::core::ffi::c_int
                    + 8 as ::core::ffi::c_int * FRACUNIT)
                    as fixed_t;
                (*ceiling).direction = -(1 as ::core::ffi::c_int);
                (*ceiling).speed = (CEILSPEED * 2 as ::core::ffi::c_int) as fixed_t;
                current_block_26 = 7056779235015430508;
            }
            5 | 3 => {
                (*ceiling).crush = true_0 as boolean;
                (*ceiling).topheight = (*sec).ceilingheight;
                current_block_26 = 15397886692596416018;
            }
            2 | 0 => {
                current_block_26 = 15397886692596416018;
            }
            1 => {
                (*ceiling).topheight = P_FindHighestCeilingSurrounding(sec);
                (*ceiling).direction = 1 as ::core::ffi::c_int;
                (*ceiling).speed = CEILSPEED as fixed_t;
                current_block_26 = 7056779235015430508;
            }
            _ => {
                current_block_26 = 7056779235015430508;
            }
        }
        match current_block_26 {
            15397886692596416018 => {
                (*ceiling).bottomheight = (*sec).floorheight;
                if type_0 as ::core::ffi::c_uint
                    != lowerToFloor as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    (*ceiling).bottomheight += 8 as ::core::ffi::c_int * FRACUNIT;
                }
                (*ceiling).direction = -(1 as ::core::ffi::c_int);
                (*ceiling).speed = CEILSPEED as fixed_t;
            }
            _ => {}
        }
        (*ceiling).tag = (*sec).tag as ::core::ffi::c_int;
        (*ceiling).type_0 = type_0;
        P_AddActiveCeiling(ceiling);
    }
    return rtn;
}
#[no_mangle]
pub unsafe extern "C" fn P_AddActiveCeiling(mut c: *mut ceiling_t) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < MAXCEILINGS {
        if GAME.p_ceilng.activeceilings[i as usize].is_null() {
            GAME.p_ceilng.activeceilings[i as usize] = c;
            return;
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_RemoveActiveCeiling(mut c: *mut ceiling_t) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < MAXCEILINGS {
        if GAME.p_ceilng.activeceilings[i as usize] == c {
            (*(*GAME.p_ceilng.activeceilings[i as usize]).sector).specialdata = NULL;
            P_RemoveThinker(
                &raw mut (**(&raw mut GAME.p_ceilng.activeceilings as *mut *mut ceiling_t).offset(i as isize))
                    .thinker,
            );
            GAME.p_ceilng.activeceilings[i as usize] = ::core::ptr::null_mut::<ceiling_t>();
            break;
        } else {
            i += 1;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_ActivateInStasisCeiling(mut line: *mut line_t) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < MAXCEILINGS {
        if !GAME.p_ceilng.activeceilings[i as usize].is_null()
            && (*GAME.p_ceilng.activeceilings[i as usize]).tag == (*line).tag as ::core::ffi::c_int
            && (*GAME.p_ceilng.activeceilings[i as usize]).direction == 0 as ::core::ffi::c_int
        {
            (*GAME.p_ceilng.activeceilings[i as usize]).direction = (*GAME.p_ceilng.activeceilings[i as usize]).olddirection;
            (*GAME.p_ceilng.activeceilings[i as usize]).thinker.function.acp1 = ::core::mem::transmute::<
                Option<unsafe extern "C" fn(*mut ceiling_t) -> ()>,
                actionf_p1,
            >(Some(
                T_MoveCeiling as unsafe extern "C" fn(*mut ceiling_t) -> (),
            ));
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn EV_CeilingCrushStop(mut line: *mut line_t) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut rtn: ::core::ffi::c_int = 0;
    rtn = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < MAXCEILINGS {
        if !GAME.p_ceilng.activeceilings[i as usize].is_null()
            && (*GAME.p_ceilng.activeceilings[i as usize]).tag == (*line).tag as ::core::ffi::c_int
            && (*GAME.p_ceilng.activeceilings[i as usize]).direction != 0 as ::core::ffi::c_int
        {
            (*GAME.p_ceilng.activeceilings[i as usize]).olddirection = (*GAME.p_ceilng.activeceilings[i as usize]).direction;
            (*GAME.p_ceilng.activeceilings[i as usize]).thinker.function.acv =
                ::core::mem::transmute::<*mut ::core::ffi::c_void, actionf_v>(NULL);
            (*GAME.p_ceilng.activeceilings[i as usize]).direction = 0 as ::core::ffi::c_int;
            rtn = 1 as ::core::ffi::c_int;
        }
        i += 1;
    }
    return rtn;
}

pub struct PCeilngState {
    pub activeceilings: [*mut ceiling_t; 30],
}
impl PCeilngState {
    pub const fn new() -> Self {
        Self {
            activeceilings: [::core::ptr::null::<ceiling_t>() as *mut ceiling_t; 30],
        }
    }
}
