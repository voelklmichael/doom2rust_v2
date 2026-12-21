#![forbid(unsafe_code)]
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
pub fn T_PlatRaise(g: &mut GameState, plat: SpecialRef) {
    let mut res: result_e = ok;
    match g.p_tick.plat(plat).status {
        0 => {
            res = T_MovePlane(g, 
                g.p_tick.plat(plat).sector,
                g.p_tick.plat(plat).speed,
                g.p_tick.plat(plat).high,
                g.p_tick.plat(plat).crush,
                0,
                1,
            );
            if g.p_tick.plat(plat).type_0
                == raiseAndChange as i32 as u32
                || g.p_tick.plat(plat).type_0
                    == raiseToNearestAndChange as i32 as u32
            {
                if g.p_tick.leveltime & 7 == 0 {
                    S_StartSound(g, SoundOrigin::sector(g.p_tick.plat(plat).sector),
                        sfx_stnmov as i32,
                    );
                }
            }
            if res as u32 == crushed as i32 as u32
                && g.p_tick.plat(plat).crush == 0
            {
                g.p_tick.plat_mut(plat).count = g.p_tick.plat(plat).wait;
                g.p_tick.plat_mut(plat).status = down;
                S_StartSound(g, SoundOrigin::sector(g.p_tick.plat(plat).sector),
                    sfx_pstart as i32,
                );
            } else if res as u32
                == pastdest as i32 as u32
            {
                g.p_tick.plat_mut(plat).count = g.p_tick.plat(plat).wait;
                g.p_tick.plat_mut(plat).status = waiting;
                S_StartSound(g, SoundOrigin::sector(g.p_tick.plat(plat).sector),
                    sfx_pstop as i32,
                );
                match g.p_tick.plat(plat).type_0 {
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
                0,
                -1,
            );
            if res as u32 == pastdest as i32 as u32 {
                g.p_tick.plat_mut(plat).count = g.p_tick.plat(plat).wait;
                g.p_tick.plat_mut(plat).status = waiting;
                S_StartSound(g, SoundOrigin::sector(g.p_tick.plat(plat).sector),
                    sfx_pstop as i32,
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
                S_StartSound(g, SoundOrigin::sector(g.p_tick.plat(plat).sector),
                    sfx_pstart as i32,
                );
            }
        }
        3 | _ => {}
    };
}
pub fn EV_DoPlat(g: &mut GameState, 
    line: LineRef,
    type_0: plattype_e,
    amount: i32,
) -> i32 {
    let mut plat: SpecialRef = SpecialRef::NONE;
    let mut secnum: i32 = 0;
    let mut rtn: i32 = 0;
    let mut sec: SectorRef = SectorRef::NONE;
    secnum = -1;
    rtn = 0;
    match type_0 {
        0 => {
            P_ActivateInStasis(g, line.get(&g.p_setup).tag as i32);
        }
        _ => {}
    }
    loop {
        secnum = P_FindSectorFromLineTag(g, line, secnum);
        if !(secnum >= 0) {
            break;
        }
        sec = SectorRef(secnum as i64);
        if !sec.get(&g.p_setup).specialdata.is_none() {
            continue;
        }
        rtn = 1;
        plat = P_AddSpecial::<plat_t>(g, PU_LEVSPEC as i32);
        g.p_tick.plat_mut(plat).type_0 = type_0;
        g.p_tick.plat_mut(plat).sector = sec;
        (g.p_tick.plat(plat).sector).get_mut(&mut g.p_setup).specialdata = plat;
        g.p_tick.plat_mut(plat).crush = false_0 as boolean;
        g.p_tick.plat_mut(plat).tag = line.get(&g.p_setup).tag as i32;
        match type_0 {
            3 => {
                g.p_tick.plat_mut(plat).speed = (PLATSPEED / 2) as fixed_t;
                sec.get_mut(&mut g.p_setup).floorpic = (g.p_setup.sides[(line.get(&g.p_setup).sidenum[0 as usize]) as usize].sector).get(&g.p_setup)
                    .floorpic;
                g.p_tick.plat_mut(plat).high =
                    P_FindNextHighestFloor(g, sec, sec.get(&g.p_setup).floorheight);
                g.p_tick.plat_mut(plat).wait = 0;
                g.p_tick.plat_mut(plat).status = up;
                sec.get_mut(&mut g.p_setup).special = 0_i16;
                S_StartSound(g, SoundOrigin::sector(sec),
                    sfx_stnmov as i32,
                );
            }
            2 => {
                g.p_tick.plat_mut(plat).speed = (PLATSPEED / 2) as fixed_t;
                sec.get_mut(&mut g.p_setup).floorpic = (g.p_setup.sides[(line.get(&g.p_setup).sidenum[0 as usize]) as usize].sector).get(&g.p_setup)
                    .floorpic;
                g.p_tick.plat_mut(plat).high =
                    (sec.get(&g.p_setup).floorheight + amount * FRACUNIT) as fixed_t;
                g.p_tick.plat_mut(plat).wait = 0;
                g.p_tick.plat_mut(plat).status = up;
                S_StartSound(g, SoundOrigin::sector(sec),
                    sfx_stnmov as i32,
                );
            }
            1 => {
                g.p_tick.plat_mut(plat).speed = (PLATSPEED * 4) as fixed_t;
                g.p_tick.plat_mut(plat).low = P_FindLowestFloorSurrounding(g, sec);
                if g.p_tick.plat(plat).low > sec.get(&g.p_setup).floorheight {
                    g.p_tick.plat_mut(plat).low = sec.get(&g.p_setup).floorheight;
                }
                g.p_tick.plat_mut(plat).high = sec.get(&g.p_setup).floorheight;
                g.p_tick.plat_mut(plat).wait = TICRATE * PLATWAIT;
                g.p_tick.plat_mut(plat).status = down;
                S_StartSound(g, SoundOrigin::sector(sec),
                    sfx_pstart as i32,
                );
            }
            4 => {
                g.p_tick.plat_mut(plat).speed = (PLATSPEED * 8) as fixed_t;
                g.p_tick.plat_mut(plat).low = P_FindLowestFloorSurrounding(g, sec);
                if g.p_tick.plat(plat).low > sec.get(&g.p_setup).floorheight {
                    g.p_tick.plat_mut(plat).low = sec.get(&g.p_setup).floorheight;
                }
                g.p_tick.plat_mut(plat).high = sec.get(&g.p_setup).floorheight;
                g.p_tick.plat_mut(plat).wait = TICRATE * PLATWAIT;
                g.p_tick.plat_mut(plat).status = down;
                S_StartSound(g, SoundOrigin::sector(sec),
                    sfx_pstart as i32,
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
                g.p_tick.plat_mut(plat).status = (P_Random(g) & 1) as plat_e;
                S_StartSound(g, SoundOrigin::sector(sec),
                    sfx_pstart as i32,
                );
            }
            _ => {}
        }
        P_AddActivePlat(g, plat);
    }
    return rtn;
}
pub fn P_ActivateInStasis(g: &mut GameState, tag: i32) {
    let mut i: i32 = 0;
    i = 0;
    while i < MAXPLATS {
        if !g.p_plats.activeplats[i as usize].is_none()
            && g.p_tick.plat(g.p_plats.activeplats[i as usize]).tag == tag
            && g.p_tick.plat(g.p_plats.activeplats[i as usize]).status
                == in_stasis as i32 as u32
        {
            g.p_tick.plat_mut(g.p_plats.activeplats[i as usize]).status = g.p_tick.plat(g.p_plats.activeplats[i as usize]).oldstatus;
            P_SetStasis(g, g.p_plats.activeplats[i as usize], false);
        }
        i += 1;
    }
}
pub fn EV_StopPlat(g: &mut GameState, line: LineRef) {
    let mut j: i32 = 0;
    j = 0;
    while j < MAXPLATS {
        if !g.p_plats.activeplats[j as usize].is_none()
            && g.p_tick.plat(g.p_plats.activeplats[j as usize]).status
                != in_stasis as i32 as u32
            && g.p_tick.plat(g.p_plats.activeplats[j as usize]).tag == line.get(&g.p_setup).tag as i32
        {
            g.p_tick.plat_mut(g.p_plats.activeplats[j as usize]).oldstatus = g.p_tick.plat(g.p_plats.activeplats[j as usize]).status;
            g.p_tick.plat_mut(g.p_plats.activeplats[j as usize]).status = in_stasis;
            P_SetStasis(g, g.p_plats.activeplats[j as usize], true);
        }
        j += 1;
    }
}
pub fn P_AddActivePlat(g: &mut GameState, plat: SpecialRef) {
    let mut i: i32 = 0;
    i = 0;
    while i < MAXPLATS {
        if g.p_plats.activeplats[i as usize].is_none() {
            g.p_plats.activeplats[i as usize] = plat;
            return;
        }
        i += 1;
    }
    I_Error(g, &::std::format!("P_AddActivePlat: no more plats!"));
}
pub fn P_RemoveActivePlat(g: &mut GameState, plat: SpecialRef) {
    let mut i: i32 = 0;
    i = 0;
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
