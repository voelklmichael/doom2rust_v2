use crate::types::SectorRef;
use crate::types::SpecialRef;
use crate::types::*;
use crate::src::p_floor::{T_MovePlane};
use crate::src::p_spec::{P_FindHighestCeilingSurrounding, P_FindSectorFromLineTag};
use crate::src::p_tick::{P_AddSpecial, P_RemoveSpecial, P_SetStasis};
use crate::src::s_sound::{SoundOrigin, S_StartSound};
use crate::src::game::{GameState};
#[no_mangle]
pub unsafe extern "C" fn T_MoveCeiling(g: &mut GameState, ceiling: SpecialRef) {
    let mut res: result_e = ok;
    match g.p_tick.ceiling(ceiling).direction {
        1 => {
            res = T_MovePlane(g, 
                g.p_tick.ceiling(ceiling).sector,
                g.p_tick.ceiling(ceiling).speed,
                g.p_tick.ceiling(ceiling).topheight,
                false_0 as boolean,
                1 as ::core::ffi::c_int,
                g.p_tick.ceiling(ceiling).direction,
            );
            if g.p_tick.leveltime & 7 as ::core::ffi::c_int == 0 {
                match g.p_tick.ceiling(ceiling).type_0 as ::core::ffi::c_uint {
                    5 => {}
                    _ => {
                        S_StartSound(g, SoundOrigin::sector(g, g.p_tick.ceiling(ceiling).sector.ptr(&g.p_setup)),
                            sfx_stnmov as ::core::ffi::c_int,
                        );
                    }
                }
            }
            if res as ::core::ffi::c_uint == pastdest as ::core::ffi::c_int as ::core::ffi::c_uint {
                let mut current_block_7: u64;
                match g.p_tick.ceiling(ceiling).type_0 as ::core::ffi::c_uint {
                    1 => {
                        P_RemoveActiveCeiling(g, ceiling);
                        current_block_7 = 10599921512955367680;
                    }
                    5 => {
                        S_StartSound(g, SoundOrigin::sector(g, g.p_tick.ceiling(ceiling).sector.ptr(&g.p_setup)),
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
                        g.p_tick.ceiling_mut(ceiling).direction = -(1 as ::core::ffi::c_int);
                    }
                    _ => {}
                }
            }
        }
        -1 => {
            res = T_MovePlane(g, 
                g.p_tick.ceiling(ceiling).sector,
                g.p_tick.ceiling(ceiling).speed,
                g.p_tick.ceiling(ceiling).bottomheight,
                g.p_tick.ceiling(ceiling).crush,
                1 as ::core::ffi::c_int,
                g.p_tick.ceiling(ceiling).direction,
            );
            if g.p_tick.leveltime & 7 as ::core::ffi::c_int == 0 {
                match g.p_tick.ceiling(ceiling).type_0 as ::core::ffi::c_uint {
                    5 => {}
                    _ => {
                        S_StartSound(g, SoundOrigin::sector(g, g.p_tick.ceiling(ceiling).sector.ptr(&g.p_setup)),
                            sfx_stnmov as ::core::ffi::c_int,
                        );
                    }
                }
            }
            if res as ::core::ffi::c_uint == pastdest as ::core::ffi::c_int as ::core::ffi::c_uint {
                let mut current_block_19: u64;
                match g.p_tick.ceiling(ceiling).type_0 as ::core::ffi::c_uint {
                    5 => {
                        S_StartSound(g, SoundOrigin::sector(g, g.p_tick.ceiling(ceiling).sector.ptr(&g.p_setup)),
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
                        P_RemoveActiveCeiling(g, ceiling);
                        current_block_19 = 16924917904204750491;
                    }
                    _ => {
                        current_block_19 = 16924917904204750491;
                    }
                }
                match current_block_19 {
                    6238849917041036143 => {
                        g.p_tick.ceiling_mut(ceiling).speed = CEILSPEED as fixed_t;
                        current_block_19 = 12984810581895796367;
                    }
                    _ => {}
                }
                match current_block_19 {
                    12984810581895796367 => {
                        g.p_tick.ceiling_mut(ceiling).direction = 1 as ::core::ffi::c_int;
                    }
                    _ => {}
                }
            } else if res as ::core::ffi::c_uint
                == crushed as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                match g.p_tick.ceiling(ceiling).type_0 as ::core::ffi::c_uint {
                    5 | 3 | 2 => {
                        g.p_tick.ceiling_mut(ceiling).speed = (CEILSPEED / 8 as ::core::ffi::c_int) as fixed_t;
                    }
                    _ => {}
                }
            }
        }
        0 | _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn EV_DoCeiling(g: &mut GameState, 
    mut line: *mut line_t,
    mut type_0: ceiling_e,
) -> ::core::ffi::c_int {
    let mut secnum: ::core::ffi::c_int = 0;
    let mut rtn: ::core::ffi::c_int = 0;
    let mut sec: SectorRef = SectorRef::NONE;
    let mut ceiling: SpecialRef = SpecialRef::NONE;
    secnum = -(1 as ::core::ffi::c_int);
    rtn = 0 as ::core::ffi::c_int;
    match type_0 as ::core::ffi::c_uint {
        4 | 5 | 3 => {
            P_ActivateInStasisCeiling(g, line);
        }
        _ => {}
    }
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
        ceiling = P_AddSpecial::<ceiling_t>(g, PU_LEVSPEC as ::core::ffi::c_int);
        sec.get_mut(&mut g.p_setup).specialdata = ceiling;
        g.p_tick.ceiling_mut(ceiling).sector = sec;
        g.p_tick.ceiling_mut(ceiling).crush = false_0 as boolean;
        let mut current_block_26: u64;
        match type_0 as ::core::ffi::c_uint {
            4 => {
                g.p_tick.ceiling_mut(ceiling).crush = true_0 as boolean;
                g.p_tick.ceiling_mut(ceiling).topheight = sec.get(&g.p_setup).ceilingheight;
                g.p_tick.ceiling_mut(ceiling).bottomheight = (sec.get(&g.p_setup).floorheight as ::core::ffi::c_int
                    + 8 as ::core::ffi::c_int * FRACUNIT)
                    as fixed_t;
                g.p_tick.ceiling_mut(ceiling).direction = -(1 as ::core::ffi::c_int);
                g.p_tick.ceiling_mut(ceiling).speed = (CEILSPEED * 2 as ::core::ffi::c_int) as fixed_t;
                current_block_26 = 7056779235015430508;
            }
            5 | 3 => {
                g.p_tick.ceiling_mut(ceiling).crush = true_0 as boolean;
                g.p_tick.ceiling_mut(ceiling).topheight = sec.get(&g.p_setup).ceilingheight;
                current_block_26 = 15397886692596416018;
            }
            2 | 0 => {
                current_block_26 = 15397886692596416018;
            }
            1 => {
                g.p_tick.ceiling_mut(ceiling).topheight = P_FindHighestCeilingSurrounding(g, sec);
                g.p_tick.ceiling_mut(ceiling).direction = 1 as ::core::ffi::c_int;
                g.p_tick.ceiling_mut(ceiling).speed = CEILSPEED as fixed_t;
                current_block_26 = 7056779235015430508;
            }
            _ => {
                current_block_26 = 7056779235015430508;
            }
        }
        match current_block_26 {
            15397886692596416018 => {
                g.p_tick.ceiling_mut(ceiling).bottomheight = sec.get(&g.p_setup).floorheight;
                if type_0 as ::core::ffi::c_uint
                    != lowerToFloor as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    g.p_tick.ceiling_mut(ceiling).bottomheight += 8 as ::core::ffi::c_int * FRACUNIT;
                }
                g.p_tick.ceiling_mut(ceiling).direction = -(1 as ::core::ffi::c_int);
                g.p_tick.ceiling_mut(ceiling).speed = CEILSPEED as fixed_t;
            }
            _ => {}
        }
        g.p_tick.ceiling_mut(ceiling).tag = sec.get(&g.p_setup).tag as ::core::ffi::c_int;
        g.p_tick.ceiling_mut(ceiling).type_0 = type_0;
        P_AddActiveCeiling(g, ceiling);
    }
    return rtn;
}
#[no_mangle]
pub unsafe extern "C" fn P_AddActiveCeiling(g: &mut GameState, c: SpecialRef) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < MAXCEILINGS {
        if g.p_ceilng.activeceilings[i as usize].is_none() {
            g.p_ceilng.activeceilings[i as usize] = c;
            return;
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_RemoveActiveCeiling(g: &mut GameState, c: SpecialRef) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < MAXCEILINGS {
        if g.p_ceilng.activeceilings[i as usize] == c {
            (g.p_tick.ceiling(g.p_ceilng.activeceilings[i as usize]).sector).get_mut(&mut g.p_setup).specialdata = SpecialRef::NONE;
            P_RemoveSpecial(g, c);
            g.p_ceilng.activeceilings[i as usize] = SpecialRef::NONE;
            break;
        } else {
            i += 1;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_ActivateInStasisCeiling(g: &mut GameState, mut line: *mut line_t) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < MAXCEILINGS {
        if !g.p_ceilng.activeceilings[i as usize].is_none()
            && g.p_tick.ceiling(g.p_ceilng.activeceilings[i as usize]).tag == (*line).tag as ::core::ffi::c_int
            && g.p_tick.ceiling(g.p_ceilng.activeceilings[i as usize]).direction == 0 as ::core::ffi::c_int
        {
            g.p_tick.ceiling_mut(g.p_ceilng.activeceilings[i as usize]).direction = g.p_tick.ceiling(g.p_ceilng.activeceilings[i as usize]).olddirection;
            P_SetStasis(g, g.p_ceilng.activeceilings[i as usize], false);
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn EV_CeilingCrushStop(g: &mut GameState, mut line: *mut line_t) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut rtn: ::core::ffi::c_int = 0;
    rtn = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < MAXCEILINGS {
        if !g.p_ceilng.activeceilings[i as usize].is_none()
            && g.p_tick.ceiling(g.p_ceilng.activeceilings[i as usize]).tag == (*line).tag as ::core::ffi::c_int
            && g.p_tick.ceiling(g.p_ceilng.activeceilings[i as usize]).direction != 0 as ::core::ffi::c_int
        {
            g.p_tick.ceiling_mut(g.p_ceilng.activeceilings[i as usize]).olddirection = g.p_tick.ceiling(g.p_ceilng.activeceilings[i as usize]).direction;
            P_SetStasis(g, g.p_ceilng.activeceilings[i as usize], true);
            g.p_tick.ceiling_mut(g.p_ceilng.activeceilings[i as usize]).direction = 0 as ::core::ffi::c_int;
            rtn = 1 as ::core::ffi::c_int;
        }
        i += 1;
    }
    return rtn;
}

pub struct PCeilngState {
    pub activeceilings: [SpecialRef; 30],
}
impl PCeilngState {
    pub const fn new() -> Self {
        Self {
            activeceilings: [SpecialRef::NONE; 30],
        }
    }
}
