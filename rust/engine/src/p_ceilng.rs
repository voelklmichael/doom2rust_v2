//! Ceiling movers: crushers and raising/lowering ceilings (C: p_ceilng.c).
use crate::game::GameState;
use crate::p_floor::T_MovePlane;
use crate::p_spec::{P_FindHighestCeilingSurrounding, P_FindSectorFromLineTag};
use crate::p_tick::{P_AddSpecial, P_RemoveSpecial, P_SetStasis};
#[allow(unused_imports)]
use crate::prelude::*;
use crate::s_sound::{S_StartSound, SoundOrigin};
use crate::types::SectorRef;
use crate::types::SpecialRef;
use crate::types::*;
pub fn T_MoveCeiling(g: &mut GameState, ceiling: SpecialRef) {
    let res: result_e;
    match g.p_tick.ceiling(ceiling).direction {
        1 => {
            res = T_MovePlane(
                g,
                g.p_tick.ceiling(ceiling).sector,
                g.p_tick.ceiling(ceiling).speed,
                g.p_tick.ceiling(ceiling).topheight,
                false,
                1,
                g.p_tick.ceiling(ceiling).direction,
            );
            if g.p_tick.leveltime & 7 == 0 {
                match g.p_tick.ceiling(ceiling).type_0 {
                    silentCrushAndRaise => {}
                    _ => {
                        S_StartSound(
                            g,
                            SoundOrigin::sector(g.p_tick.ceiling(ceiling).sector),
                            sfx_stnmov as i32,
                        );
                    }
                }
            }
            if res == pastdest {
                let current_block_7: u64 = match g.p_tick.ceiling(ceiling).type_0 {
                    raiseToHighest => {
                        P_RemoveActiveCeiling(g, ceiling);
                        10599921512955367680
                    }
                    silentCrushAndRaise => {
                        S_StartSound(
                            g,
                            SoundOrigin::sector(g.p_tick.ceiling(ceiling).sector),
                            sfx_pstop as i32,
                        );
                        17225282106077580266
                    }
                    fastCrushAndRaise | crushAndRaise => 17225282106077580266,
                    _ => 10599921512955367680,
                };
                if current_block_7 == 17225282106077580266 {
                    g.p_tick.ceiling_mut(ceiling).direction = -1;
                }
            }
        }
        -1 => {
            res = T_MovePlane(
                g,
                g.p_tick.ceiling(ceiling).sector,
                g.p_tick.ceiling(ceiling).speed,
                g.p_tick.ceiling(ceiling).bottomheight,
                g.p_tick.ceiling(ceiling).crush,
                1,
                g.p_tick.ceiling(ceiling).direction,
            );
            if g.p_tick.leveltime & 7 == 0 {
                match g.p_tick.ceiling(ceiling).type_0 {
                    silentCrushAndRaise => {}
                    _ => {
                        S_StartSound(
                            g,
                            SoundOrigin::sector(g.p_tick.ceiling(ceiling).sector),
                            sfx_stnmov as i32,
                        );
                    }
                }
            }
            if res == pastdest {
                let mut current_block_19: u64;
                match g.p_tick.ceiling(ceiling).type_0 {
                    silentCrushAndRaise => {
                        S_StartSound(
                            g,
                            SoundOrigin::sector(g.p_tick.ceiling(ceiling).sector),
                            sfx_pstop as i32,
                        );
                        current_block_19 = 6238849917041036143;
                    }
                    crushAndRaise => {
                        current_block_19 = 6238849917041036143;
                    }
                    fastCrushAndRaise => {
                        current_block_19 = 12984810581895796367;
                    }
                    lowerAndCrush | lowerToFloor => {
                        P_RemoveActiveCeiling(g, ceiling);
                        current_block_19 = 16924917904204750491;
                    }
                    _ => {
                        current_block_19 = 16924917904204750491;
                    }
                }
                if current_block_19 == 6238849917041036143 {
                    g.p_tick.ceiling_mut(ceiling).speed = CEILSPEED;
                    current_block_19 = 12984810581895796367;
                }
                if current_block_19 == 12984810581895796367 {
                    g.p_tick.ceiling_mut(ceiling).direction = 1;
                }
            } else if res == crushed {
                match g.p_tick.ceiling(ceiling).type_0 {
                    silentCrushAndRaise | crushAndRaise | lowerAndCrush => {
                        g.p_tick.ceiling_mut(ceiling).speed = CEILSPEED / 8;
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    };
}
pub fn EV_DoCeiling(g: &mut GameState, line: LineRef, type_0: ceiling_e) -> i32 {
    let mut secnum: i32;
    let mut rtn: i32;
    let mut sec: SectorRef;
    let mut ceiling: SpecialRef;
    secnum = -1;
    rtn = 0;
    if matches!(
        type_0,
        crushAndRaise | fastCrushAndRaise | silentCrushAndRaise
    ) {
        P_ActivateInStasisCeiling(g, line);
    }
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
        ceiling = P_AddSpecial::<ceiling_t>(g, PU_LEVSPEC as i32);
        sec.get_mut(&mut g.p_setup).specialdata = ceiling;
        g.p_tick.ceiling_mut(ceiling).sector = sec;
        g.p_tick.ceiling_mut(ceiling).crush = false;

        let current_block_26: u64 = match type_0 {
            fastCrushAndRaise => {
                g.p_tick.ceiling_mut(ceiling).crush = true;
                g.p_tick.ceiling_mut(ceiling).topheight = sec.get(&g.p_setup).ceilingheight;
                g.p_tick.ceiling_mut(ceiling).bottomheight =
                    sec.get(&g.p_setup).floorheight + 8 * FRACUNIT;
                g.p_tick.ceiling_mut(ceiling).direction = -1;
                g.p_tick.ceiling_mut(ceiling).speed = CEILSPEED * 2;
                7056779235015430508
            }
            silentCrushAndRaise | crushAndRaise => {
                g.p_tick.ceiling_mut(ceiling).crush = true;
                g.p_tick.ceiling_mut(ceiling).topheight = sec.get(&g.p_setup).ceilingheight;
                15397886692596416018
            }
            lowerAndCrush | lowerToFloor => 15397886692596416018,
            raiseToHighest => {
                g.p_tick.ceiling_mut(ceiling).topheight = P_FindHighestCeilingSurrounding(g, sec);
                g.p_tick.ceiling_mut(ceiling).direction = 1;
                g.p_tick.ceiling_mut(ceiling).speed = CEILSPEED;
                7056779235015430508
            }
        };
        if current_block_26 == 15397886692596416018 {
            g.p_tick.ceiling_mut(ceiling).bottomheight = sec.get(&g.p_setup).floorheight;
            if type_0 != lowerToFloor {
                g.p_tick.ceiling_mut(ceiling).bottomheight += 8 * FRACUNIT;
            }
            g.p_tick.ceiling_mut(ceiling).direction = -1;
            g.p_tick.ceiling_mut(ceiling).speed = CEILSPEED;
        }
        g.p_tick.ceiling_mut(ceiling).tag = sec.get(&g.p_setup).tag as i32;
        g.p_tick.ceiling_mut(ceiling).type_0 = type_0;
        P_AddActiveCeiling(g, ceiling);
    }
    rtn
}
pub fn P_AddActiveCeiling(g: &mut GameState, c: SpecialRef) {
    let mut i: i32;
    i = 0;
    while i < MAXCEILINGS {
        if g.p_ceilng.activeceilings[i as usize].is_none() {
            g.p_ceilng.activeceilings[i as usize] = c;
            return;
        }
        i += 1;
    }
}
pub fn P_RemoveActiveCeiling(g: &mut GameState, c: SpecialRef) {
    let mut i: i32;
    i = 0;
    while i < MAXCEILINGS {
        if g.p_ceilng.activeceilings[i as usize] == c {
            (g.p_tick
                .ceiling(g.p_ceilng.activeceilings[i as usize])
                .sector)
                .get_mut(&mut g.p_setup)
                .specialdata = SpecialRef::NONE;
            P_RemoveSpecial(g, c);
            g.p_ceilng.activeceilings[i as usize] = SpecialRef::NONE;
            break;
        } else {
            i += 1;
        }
    }
}
pub fn P_ActivateInStasisCeiling(g: &mut GameState, line: LineRef) {
    let mut i: i32;
    i = 0;
    while i < MAXCEILINGS {
        if !g.p_ceilng.activeceilings[i as usize].is_none()
            && g.p_tick.ceiling(g.p_ceilng.activeceilings[i as usize]).tag
                == line.get(&g.p_setup).tag as i32
            && g.p_tick
                .ceiling(g.p_ceilng.activeceilings[i as usize])
                .direction
                == 0
        {
            g.p_tick
                .ceiling_mut(g.p_ceilng.activeceilings[i as usize])
                .direction = g
                .p_tick
                .ceiling(g.p_ceilng.activeceilings[i as usize])
                .olddirection;
            P_SetStasis(g, g.p_ceilng.activeceilings[i as usize], false);
        }
        i += 1;
    }
}
pub fn EV_CeilingCrushStop(g: &mut GameState, line: LineRef) -> i32 {
    let mut i: i32;
    let mut rtn: i32;
    rtn = 0;
    i = 0;
    while i < MAXCEILINGS {
        if !g.p_ceilng.activeceilings[i as usize].is_none()
            && g.p_tick.ceiling(g.p_ceilng.activeceilings[i as usize]).tag
                == line.get(&g.p_setup).tag as i32
            && g.p_tick
                .ceiling(g.p_ceilng.activeceilings[i as usize])
                .direction
                != 0
        {
            g.p_tick
                .ceiling_mut(g.p_ceilng.activeceilings[i as usize])
                .olddirection = g
                .p_tick
                .ceiling(g.p_ceilng.activeceilings[i as usize])
                .direction;
            P_SetStasis(g, g.p_ceilng.activeceilings[i as usize], true);
            g.p_tick
                .ceiling_mut(g.p_ceilng.activeceilings[i as usize])
                .direction = 0;
            rtn = 1;
        }
        i += 1;
    }
    rtn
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

impl Default for PCeilngState {
    fn default() -> Self {
        Self::new()
    }
}
