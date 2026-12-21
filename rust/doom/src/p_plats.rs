use crate::types::SectorRef;
use crate::types::SpecialRef;
use crate::types::*;
use crate::src::i_system::{I_Error};
use crate::src::m_random::{P_Random};
use crate::src::p_floor::{T_MovePlane};
use crate::src::p_spec::{P_FindHighestFloorSurrounding, P_FindLowestFloorSurrounding, P_FindNextHighestFloor, P_FindSectorFromLineTag};
use crate::src::p_tick::{P_AddSpecial, P_RemoveSpecial, P_SetStasis};
use crate::src::s_sound::{SoundOrigin, S_StartSound};
use crate::src::game::{GameState};
#[no_mangle]
pub unsafe extern "C" fn T_PlatRaise(g: &mut GameState, plat: SpecialRef) {
    let mut res: result_e = ok;
    match g.p_tick.plat(plat).status as ::core::ffi::c_uint {
        0 => {
            res = T_MovePlane(g, 
                g.p_tick.plat(plat).sector,
                g.p_tick.plat(plat).speed,
                g.p_tick.plat(plat).high,
                g.p_tick.plat(plat).crush,
                0 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            if g.p_tick.plat(plat).type_0 as ::core::ffi::c_uint
                == raiseAndChange as ::core::ffi::c_int as ::core::ffi::c_uint
                || g.p_tick.plat(plat).type_0 as ::core::ffi::c_uint
                    == raiseToNearestAndChange as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if g.p_tick.leveltime & 7 as ::core::ffi::c_int == 0 {
                    S_StartSound(g, SoundOrigin::sector(g, g.p_tick.plat(plat).sector.ptr(&g.p_setup)),
                        sfx_stnmov as ::core::ffi::c_int,
                    );
                }
            }
            if res as ::core::ffi::c_uint == crushed as ::core::ffi::c_int as ::core::ffi::c_uint
                && g.p_tick.plat(plat).crush == 0
            {
                g.p_tick.plat_mut(plat).count = g.p_tick.plat(plat).wait;
                g.p_tick.plat_mut(plat).status = down;
                S_StartSound(g, SoundOrigin::sector(g, g.p_tick.plat(plat).sector.ptr(&g.p_setup)),
                    sfx_pstart as ::core::ffi::c_int,
                );
            } else if res as ::core::ffi::c_uint
                == pastdest as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                g.p_tick.plat_mut(plat).count = g.p_tick.plat(plat).wait;
                g.p_tick.plat_mut(plat).status = waiting;
                S_StartSound(g, SoundOrigin::sector(g, g.p_tick.plat(plat).sector.ptr(&g.p_setup)),
                    sfx_pstop as ::core::ffi::c_int,
                );
                match g.p_tick.plat(plat).type_0 as ::core::ffi::c_uint {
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
                g.p_tick.plat(plat).sector,
                g.p_tick.plat(plat).speed,
                g.p_tick.plat(plat).low,
                false_0 as boolean,
                0 as ::core::ffi::c_int,
                -(1 as ::core::ffi::c_int),
            );
            if res as ::core::ffi::c_uint == pastdest as ::core::ffi::c_int as ::core::ffi::c_uint {
                g.p_tick.plat_mut(plat).count = g.p_tick.plat(plat).wait;
                g.p_tick.plat_mut(plat).status = waiting;
                S_StartSound(g, SoundOrigin::sector(g, g.p_tick.plat(plat).sector.ptr(&g.p_setup)),
                    sfx_pstop as ::core::ffi::c_int,
                );
            }
        }
        2 => {
            g.p_tick.plat_mut(plat).count -= 1;
            if g.p_tick.plat(plat).count == 0 {
                if (g.p_tick.plat(plat).sector).get(&g.p_setup).floorheight == g.p_tick.plat(plat).low {
                    g.p_tick.plat_mut(plat).status = up;
                } else {
                    g.p_tick.plat_mut(plat).status = down;
                }
                S_StartSound(g, SoundOrigin::sector(g, g.p_tick.plat(plat).sector.ptr(&g.p_setup)),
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
    let mut plat: SpecialRef = SpecialRef::NONE;
    let mut secnum: ::core::ffi::c_int = 0;
    let mut rtn: ::core::ffi::c_int = 0;
    let mut sec: SectorRef = SectorRef::NONE;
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
        sec = SectorRef(secnum as i64);
        if !sec.get(&g.p_setup).specialdata.is_none() {
            continue;
        }
        rtn = 1 as ::core::ffi::c_int;
        plat = P_AddSpecial::<plat_t>(g, PU_LEVSPEC as ::core::ffi::c_int);
        g.p_tick.plat_mut(plat).type_0 = type_0;
        g.p_tick.plat_mut(plat).sector = sec;
        (g.p_tick.plat(plat).sector).get_mut(&mut g.p_setup).specialdata = plat;
        g.p_tick.plat_mut(plat).crush = false_0 as boolean;
        g.p_tick.plat_mut(plat).tag = (*line).tag as ::core::ffi::c_int;
        match type_0 as ::core::ffi::c_uint {
            3 => {
                g.p_tick.plat_mut(plat).speed = (PLATSPEED / 2 as ::core::ffi::c_int) as fixed_t;
                sec.get_mut(&mut g.p_setup).floorpic = ((*(g.p_setup.sides.as_ptr() as *mut side_t)
                    .offset((*line).sidenum[0 as ::core::ffi::c_int as usize] as isize)).sector).get(&g.p_setup)
                    .floorpic;
                g.p_tick.plat_mut(plat).high =
                    P_FindNextHighestFloor(g, sec, sec.get(&g.p_setup).floorheight as ::core::ffi::c_int);
                g.p_tick.plat_mut(plat).wait = 0 as ::core::ffi::c_int;
                g.p_tick.plat_mut(plat).status = up;
                sec.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
                S_StartSound(g, SoundOrigin::sector(g, sec.ptr(&g.p_setup)),
                    sfx_stnmov as ::core::ffi::c_int,
                );
            }
            2 => {
                g.p_tick.plat_mut(plat).speed = (PLATSPEED / 2 as ::core::ffi::c_int) as fixed_t;
                sec.get_mut(&mut g.p_setup).floorpic = ((*(g.p_setup.sides.as_ptr() as *mut side_t)
                    .offset((*line).sidenum[0 as ::core::ffi::c_int as usize] as isize)).sector).get(&g.p_setup)
                    .floorpic;
                g.p_tick.plat_mut(plat).high =
                    (sec.get(&g.p_setup).floorheight as ::core::ffi::c_int + amount * FRACUNIT) as fixed_t;
                g.p_tick.plat_mut(plat).wait = 0 as ::core::ffi::c_int;
                g.p_tick.plat_mut(plat).status = up;
                S_StartSound(g, SoundOrigin::sector(g, sec.ptr(&g.p_setup)),
                    sfx_stnmov as ::core::ffi::c_int,
                );
            }
            1 => {
                g.p_tick.plat_mut(plat).speed = (PLATSPEED * 4 as ::core::ffi::c_int) as fixed_t;
                g.p_tick.plat_mut(plat).low = P_FindLowestFloorSurrounding(g, sec);
                if g.p_tick.plat(plat).low > sec.get(&g.p_setup).floorheight {
                    g.p_tick.plat_mut(plat).low = sec.get(&g.p_setup).floorheight;
                }
                g.p_tick.plat_mut(plat).high = sec.get(&g.p_setup).floorheight;
                g.p_tick.plat_mut(plat).wait = TICRATE * PLATWAIT;
                g.p_tick.plat_mut(plat).status = down;
                S_StartSound(g, SoundOrigin::sector(g, sec.ptr(&g.p_setup)),
                    sfx_pstart as ::core::ffi::c_int,
                );
            }
            4 => {
                g.p_tick.plat_mut(plat).speed = (PLATSPEED * 8 as ::core::ffi::c_int) as fixed_t;
                g.p_tick.plat_mut(plat).low = P_FindLowestFloorSurrounding(g, sec);
                if g.p_tick.plat(plat).low > sec.get(&g.p_setup).floorheight {
                    g.p_tick.plat_mut(plat).low = sec.get(&g.p_setup).floorheight;
                }
                g.p_tick.plat_mut(plat).high = sec.get(&g.p_setup).floorheight;
                g.p_tick.plat_mut(plat).wait = TICRATE * PLATWAIT;
                g.p_tick.plat_mut(plat).status = down;
                S_StartSound(g, SoundOrigin::sector(g, sec.ptr(&g.p_setup)),
                    sfx_pstart as ::core::ffi::c_int,
                );
            }
            0 => {
                g.p_tick.plat_mut(plat).speed = PLATSPEED as fixed_t;
                g.p_tick.plat_mut(plat).low = P_FindLowestFloorSurrounding(g, sec);
                if g.p_tick.plat(plat).low > sec.get(&g.p_setup).floorheight {
                    g.p_tick.plat_mut(plat).low = sec.get(&g.p_setup).floorheight;
                }
                g.p_tick.plat_mut(plat).high = P_FindHighestFloorSurrounding(g, sec);
                if g.p_tick.plat(plat).high < sec.get(&g.p_setup).floorheight {
                    g.p_tick.plat_mut(plat).high = sec.get(&g.p_setup).floorheight;
                }
                g.p_tick.plat_mut(plat).wait = TICRATE * PLATWAIT;
                g.p_tick.plat_mut(plat).status = (P_Random(g) & 1 as ::core::ffi::c_int) as plat_e;
                S_StartSound(g, SoundOrigin::sector(g, sec.ptr(&g.p_setup)),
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
        if !g.p_plats.activeplats[i as usize].is_none()
            && g.p_tick.plat(g.p_plats.activeplats[i as usize]).tag == tag
            && g.p_tick.plat(g.p_plats.activeplats[i as usize]).status as ::core::ffi::c_uint
                == in_stasis as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            g.p_tick.plat_mut(g.p_plats.activeplats[i as usize]).status = g.p_tick.plat(g.p_plats.activeplats[i as usize]).oldstatus;
            P_SetStasis(g, g.p_plats.activeplats[i as usize], false);
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn EV_StopPlat(g: &mut GameState, mut line: *mut line_t) {
    let mut j: ::core::ffi::c_int = 0;
    j = 0 as ::core::ffi::c_int;
    while j < MAXPLATS {
        if !g.p_plats.activeplats[j as usize].is_none()
            && g.p_tick.plat(g.p_plats.activeplats[j as usize]).status as ::core::ffi::c_uint
                != in_stasis as ::core::ffi::c_int as ::core::ffi::c_uint
            && g.p_tick.plat(g.p_plats.activeplats[j as usize]).tag == (*line).tag as ::core::ffi::c_int
        {
            g.p_tick.plat_mut(g.p_plats.activeplats[j as usize]).oldstatus = g.p_tick.plat(g.p_plats.activeplats[j as usize]).status;
            g.p_tick.plat_mut(g.p_plats.activeplats[j as usize]).status = in_stasis;
            P_SetStasis(g, g.p_plats.activeplats[j as usize], true);
        }
        j += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_AddActivePlat(g: &mut GameState, plat: SpecialRef) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLATS {
        if g.p_plats.activeplats[i as usize].is_none() {
            g.p_plats.activeplats[i as usize] = plat;
            return;
        }
        i += 1;
    }
    I_Error(g, &::std::format!("P_AddActivePlat: no more plats!"));
}
#[no_mangle]
pub unsafe extern "C" fn P_RemoveActivePlat(g: &mut GameState, plat: SpecialRef) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLATS {
        if plat == g.p_plats.activeplats[i as usize] {
            (g.p_tick.plat(g.p_plats.activeplats[i as usize]).sector).get_mut(&mut g.p_setup).specialdata = SpecialRef::NONE;
            P_RemoveSpecial(g, plat);
            g.p_plats.activeplats[i as usize] = SpecialRef::NONE;
            return;
        }
        i += 1;
    }
    I_Error(g, &::std::format!("P_RemoveActivePlat: can't find plat!"));
}

pub struct PPlatsState {
    pub activeplats: [SpecialRef; 30],
}
impl PPlatsState {
    pub const fn new() -> Self {
        Self {
            activeplats: [SpecialRef::NONE; 30],
        }
    }
}
