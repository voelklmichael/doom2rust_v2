use crate::types::*;
use crate::src::i_system::{I_Error};
use crate::src::m_random::{P_Random};
use crate::src::p_floor::{T_MovePlane};
use crate::src::p_spec::{P_FindHighestFloorSurrounding, P_FindLowestFloorSurrounding, P_FindNextHighestFloor, P_FindSectorFromLineTag};
use crate::src::p_tick::{P_AddThinker, P_RemoveThinker};
use crate::src::s_sound::{S_StartSound};
use crate::src::z_zone::{Z_Malloc};
use crate::src::game::{GameState};
#[no_mangle]
pub unsafe extern "C" fn T_PlatRaise(g: &mut GameState, mut plat: *mut plat_t) {
    let mut res: result_e = ok;
    match (*plat).status as ::core::ffi::c_uint {
        0 => {
            res = T_MovePlane(g, 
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
                if g.p_tick.leveltime & 7 as ::core::ffi::c_int == 0 {
                    S_StartSound(g, 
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
                S_StartSound(g, 
                    &raw mut (*(*plat).sector).soundorg as *mut ::core::ffi::c_void,
                    sfx_pstart as ::core::ffi::c_int,
                );
            } else if res as ::core::ffi::c_uint
                == pastdest as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                (*plat).count = (*plat).wait;
                (*plat).status = waiting;
                S_StartSound(g, 
                    &raw mut (*(*plat).sector).soundorg as *mut ::core::ffi::c_void,
                    sfx_pstop as ::core::ffi::c_int,
                );
                match (*plat).type_0 as ::core::ffi::c_uint {
                    4 | 1 => {
                        P_RemoveActivePlat(g, plat);
                    }
                    2 | 3 => {
                        P_RemoveActivePlat(g, plat);
                    }
                    _ => {}
                }
            }
        }
        1 => {
            res = T_MovePlane(g, 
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
                S_StartSound(g, 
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
                S_StartSound(g, 
                    &raw mut (*(*plat).sector).soundorg as *mut ::core::ffi::c_void,
                    sfx_pstart as ::core::ffi::c_int,
                );
            }
        }
        3 | _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn EV_DoPlat(g: &mut GameState, 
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
            P_ActivateInStasis(g, (*line).tag as ::core::ffi::c_int);
        }
        _ => {}
    }
    loop {
        secnum = P_FindSectorFromLineTag(g, line, secnum);
        if !(secnum >= 0 as ::core::ffi::c_int) {
            break;
        }
        sec = g.p_setup.sectors.offset(secnum as isize) as *mut sector_t;
        if !(*sec).specialdata.is_null() {
            continue;
        }
        rtn = 1 as ::core::ffi::c_int;
        plat = Z_Malloc(g, 
            ::core::mem::size_of::<plat_t>() as ::core::ffi::c_int,
            PU_LEVSPEC as ::core::ffi::c_int,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ) as *mut plat_t;
        P_AddThinker(g, &raw mut (*plat).thinker);
        (*plat).type_0 = type_0;
        (*plat).sector = sec;
        (*(*plat).sector).specialdata = plat as *mut ::core::ffi::c_void;
        (*plat).thinker.function.acp1 =
            ::core::mem::transmute::<Option<unsafe extern "C" fn(&mut GameState, *mut plat_t) -> ()>, actionf_p1>(
                Some(T_PlatRaise as unsafe extern "C" fn(&mut GameState, *mut plat_t) -> ()),
            );
        (*plat).crush = false_0 as boolean;
        (*plat).tag = (*line).tag as ::core::ffi::c_int;
        match type_0 as ::core::ffi::c_uint {
            3 => {
                (*plat).speed = (PLATSPEED / 2 as ::core::ffi::c_int) as fixed_t;
                (*sec).floorpic = (*(*g.p_setup.sides
                    .offset((*line).sidenum[0 as ::core::ffi::c_int as usize] as isize))
                .sector)
                    .floorpic;
                (*plat).high =
                    P_FindNextHighestFloor(g, sec, (*sec).floorheight as ::core::ffi::c_int);
                (*plat).wait = 0 as ::core::ffi::c_int;
                (*plat).status = up;
                (*sec).special = 0 as ::core::ffi::c_short;
                S_StartSound(g, 
                    &raw mut (*sec).soundorg as *mut ::core::ffi::c_void,
                    sfx_stnmov as ::core::ffi::c_int,
                );
            }
            2 => {
                (*plat).speed = (PLATSPEED / 2 as ::core::ffi::c_int) as fixed_t;
                (*sec).floorpic = (*(*g.p_setup.sides
                    .offset((*line).sidenum[0 as ::core::ffi::c_int as usize] as isize))
                .sector)
                    .floorpic;
                (*plat).high =
                    ((*sec).floorheight as ::core::ffi::c_int + amount * FRACUNIT) as fixed_t;
                (*plat).wait = 0 as ::core::ffi::c_int;
                (*plat).status = up;
                S_StartSound(g, 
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
                S_StartSound(g, 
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
                S_StartSound(g, 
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
                (*plat).status = (P_Random(g) & 1 as ::core::ffi::c_int) as plat_e;
                S_StartSound(g, 
                    &raw mut (*sec).soundorg as *mut ::core::ffi::c_void,
                    sfx_pstart as ::core::ffi::c_int,
                );
            }
            _ => {}
        }
        P_AddActivePlat(g, plat);
    }
    return rtn;
}
#[no_mangle]
pub unsafe extern "C" fn P_ActivateInStasis(g: &mut GameState, mut tag: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLATS {
        if !g.p_plats.activeplats[i as usize].is_null()
            && (*g.p_plats.activeplats[i as usize]).tag == tag
            && (*g.p_plats.activeplats[i as usize]).status as ::core::ffi::c_uint
                == in_stasis as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*g.p_plats.activeplats[i as usize]).status = (*g.p_plats.activeplats[i as usize]).oldstatus;
            (*g.p_plats.activeplats[i as usize]).thinker.function.acp1 = ::core::mem::transmute::<
                Option<unsafe extern "C" fn(&mut GameState, *mut plat_t) -> ()>,
                actionf_p1,
            >(Some(
                T_PlatRaise as unsafe extern "C" fn(&mut GameState, *mut plat_t) -> (),
            ));
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn EV_StopPlat(g: &mut GameState, mut line: *mut line_t) {
    let mut j: ::core::ffi::c_int = 0;
    j = 0 as ::core::ffi::c_int;
    while j < MAXPLATS {
        if !g.p_plats.activeplats[j as usize].is_null()
            && (*g.p_plats.activeplats[j as usize]).status as ::core::ffi::c_uint
                != in_stasis as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*g.p_plats.activeplats[j as usize]).tag == (*line).tag as ::core::ffi::c_int
        {
            (*g.p_plats.activeplats[j as usize]).oldstatus = (*g.p_plats.activeplats[j as usize]).status;
            (*g.p_plats.activeplats[j as usize]).status = in_stasis;
            (*g.p_plats.activeplats[j as usize]).thinker.function.acv =
                ::core::mem::transmute::<*mut ::core::ffi::c_void, actionf_v>(NULL);
        }
        j += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_AddActivePlat(g: &mut GameState, mut plat: *mut plat_t) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLATS {
        if g.p_plats.activeplats[i as usize].is_null() {
            g.p_plats.activeplats[i as usize] = plat;
            return;
        }
        i += 1;
    }
    I_Error(g, 
        b"P_AddActivePlat: no more plats!\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn P_RemoveActivePlat(g: &mut GameState, mut plat: *mut plat_t) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLATS {
        if plat == g.p_plats.activeplats[i as usize] {
            (*(*g.p_plats.activeplats[i as usize]).sector).specialdata = NULL;
            P_RemoveThinker(
                &raw mut (**(&raw mut g.p_plats.activeplats as *mut *mut plat_t).offset(i as isize)).thinker,
            );
            g.p_plats.activeplats[i as usize] = ::core::ptr::null_mut::<plat_t>();
            return;
        }
        i += 1;
    }
    I_Error(g, 
        b"P_RemoveActivePlat: can't find plat!\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    );
}

pub struct PPlatsState {
    pub activeplats: [*mut plat_t; 30],
}
impl PPlatsState {
    pub const fn new() -> Self {
        Self {
            activeplats: [::core::ptr::null::<plat_t>() as *mut plat_t; 30],
        }
    }
}
