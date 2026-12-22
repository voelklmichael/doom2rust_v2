//! Ceiling movers: crushers and raising/lowering ceilings (C: p_ceilng.c).
use crate::game::GameState;
use crate::p_floor::T_MovePlane;
use crate::p_spec::{P_FindHighestCeilingSurrounding, P_FindSectorFromLineTag};
use crate::p_tick::{P_AddSpecial, P_RemoveSpecial, P_SetStasis};
use crate::s_sound::{S_StartSound, SoundOrigin};
use crate::types::SectorRef;
use crate::types::SpecialRef;
use crate::types::*;
pub fn T_MoveCeiling(g: &mut GameState, ceiling: SpecialRef) {
    let res: result_e;
    match g.world.thinkers.ceiling(ceiling).direction {
        1 => {
            res = T_MovePlane(
                g,
                g.world.thinkers.ceiling(ceiling).sector,
                g.world.thinkers.ceiling(ceiling).speed,
                g.world.thinkers.ceiling(ceiling).topheight,
                false,
                1,
                g.world.thinkers.ceiling(ceiling).direction,
            );
            if g.world.thinkers.leveltime & 7 == 0 {
                match g.world.thinkers.ceiling(ceiling).type_0 {
                    silentCrushAndRaise => {}
                    _ => {
                        S_StartSound(
                            g,
                            SoundOrigin::sector(g.world.thinkers.ceiling(ceiling).sector),
                            sfx_stnmov,
                        );
                    }
                }
            }
            if res == pastdest {
                let current_block_7: u64 = match g.world.thinkers.ceiling(ceiling).type_0 {
                    raiseToHighest => {
                        P_RemoveActiveCeiling(g, ceiling);
                        10599921512955367680
                    }
                    silentCrushAndRaise => {
                        S_StartSound(
                            g,
                            SoundOrigin::sector(g.world.thinkers.ceiling(ceiling).sector),
                            sfx_pstop,
                        );
                        17225282106077580266
                    }
                    fastCrushAndRaise | crushAndRaise => 17225282106077580266,
                    _ => 10599921512955367680,
                };
                if current_block_7 == 17225282106077580266 {
                    g.world.thinkers.ceiling_mut(ceiling).direction = -1;
                }
            }
        }
        -1 => {
            res = T_MovePlane(
                g,
                g.world.thinkers.ceiling(ceiling).sector,
                g.world.thinkers.ceiling(ceiling).speed,
                g.world.thinkers.ceiling(ceiling).bottomheight,
                g.world.thinkers.ceiling(ceiling).crush,
                1,
                g.world.thinkers.ceiling(ceiling).direction,
            );
            if g.world.thinkers.leveltime & 7 == 0 {
                match g.world.thinkers.ceiling(ceiling).type_0 {
                    silentCrushAndRaise => {}
                    _ => {
                        S_StartSound(
                            g,
                            SoundOrigin::sector(g.world.thinkers.ceiling(ceiling).sector),
                            sfx_stnmov,
                        );
                    }
                }
            }
            if res == pastdest {
                let mut current_block_19: u64;
                match g.world.thinkers.ceiling(ceiling).type_0 {
                    silentCrushAndRaise => {
                        S_StartSound(
                            g,
                            SoundOrigin::sector(g.world.thinkers.ceiling(ceiling).sector),
                            sfx_pstop,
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
                    g.world.thinkers.ceiling_mut(ceiling).speed = Fixed(CEILSPEED);
                    current_block_19 = 12984810581895796367;
                }
                if current_block_19 == 12984810581895796367 {
                    g.world.thinkers.ceiling_mut(ceiling).direction = 1;
                }
            } else if res == crushed {
                match g.world.thinkers.ceiling(ceiling).type_0 {
                    silentCrushAndRaise | crushAndRaise | lowerAndCrush => {
                        g.world.thinkers.ceiling_mut(ceiling).speed = Fixed(CEILSPEED / 8);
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
        if !sec.get(&g.world.level).specialdata.is_none() {
            continue;
        }
        rtn = 1;
        ceiling = P_AddSpecial::<ceiling_t>(g);
        sec.get_mut(&mut g.world.level).specialdata = ceiling;
        g.world.thinkers.ceiling_mut(ceiling).sector = sec;
        g.world.thinkers.ceiling_mut(ceiling).crush = false;

        let current_block_26: u64 = match type_0 {
            fastCrushAndRaise => {
                g.world.thinkers.ceiling_mut(ceiling).crush = true;
                g.world.thinkers.ceiling_mut(ceiling).topheight =
                    sec.get(&g.world.level).ceilingheight;
                g.world.thinkers.ceiling_mut(ceiling).bottomheight =
                    sec.get(&g.world.level).floorheight + 8 * FRACUNIT;
                g.world.thinkers.ceiling_mut(ceiling).direction = -1;
                g.world.thinkers.ceiling_mut(ceiling).speed = Fixed(CEILSPEED * 2);
                7056779235015430508
            }
            silentCrushAndRaise | crushAndRaise => {
                g.world.thinkers.ceiling_mut(ceiling).crush = true;
                g.world.thinkers.ceiling_mut(ceiling).topheight =
                    sec.get(&g.world.level).ceilingheight;
                15397886692596416018
            }
            lowerAndCrush | lowerToFloor => 15397886692596416018,
            raiseToHighest => {
                g.world.thinkers.ceiling_mut(ceiling).topheight =
                    P_FindHighestCeilingSurrounding(g, sec);
                g.world.thinkers.ceiling_mut(ceiling).direction = 1;
                g.world.thinkers.ceiling_mut(ceiling).speed = Fixed(CEILSPEED);
                7056779235015430508
            }
        };
        if current_block_26 == 15397886692596416018 {
            g.world.thinkers.ceiling_mut(ceiling).bottomheight =
                sec.get(&g.world.level).floorheight;
            if type_0 != lowerToFloor {
                g.world.thinkers.ceiling_mut(ceiling).bottomheight += 8 * FRACUNIT;
            }
            g.world.thinkers.ceiling_mut(ceiling).direction = -1;
            g.world.thinkers.ceiling_mut(ceiling).speed = Fixed(CEILSPEED);
        }
        g.world.thinkers.ceiling_mut(ceiling).tag = sec.get(&g.world.level).tag as i32;
        g.world.thinkers.ceiling_mut(ceiling).type_0 = type_0;
        P_AddActiveCeiling(g, ceiling);
    }
    rtn
}
pub fn P_AddActiveCeiling(g: &mut GameState, c: SpecialRef) {
    for i in 0..MAXCEILINGS {
        if g.world.ceilings.activeceilings[i].is_none() {
            g.world.ceilings.activeceilings[i] = c;
            return;
        }
    }
}
pub fn P_RemoveActiveCeiling(g: &mut GameState, c: SpecialRef) {
    let mut i: usize = 0;
    while i < MAXCEILINGS {
        if g.world.ceilings.activeceilings[i] == c {
            (g.world
                .thinkers
                .ceiling(g.world.ceilings.activeceilings[i])
                .sector)
                .get_mut(&mut g.world.level)
                .specialdata = SpecialRef::NONE;
            P_RemoveSpecial(g, c);
            g.world.ceilings.activeceilings[i] = SpecialRef::NONE;
            break;
        } else {
            i += 1;
        }
    }
}
pub fn P_ActivateInStasisCeiling(g: &mut GameState, line: LineRef) {
    for i in 0..MAXCEILINGS {
        if !g.world.ceilings.activeceilings[i].is_none()
            && g.world
                .thinkers
                .ceiling(g.world.ceilings.activeceilings[i])
                .tag
                == line.get(&g.world.level).tag as i32
            && g.world
                .thinkers
                .ceiling(g.world.ceilings.activeceilings[i])
                .direction
                == 0
        {
            g.world
                .thinkers
                .ceiling_mut(g.world.ceilings.activeceilings[i])
                .direction = g
                .world
                .thinkers
                .ceiling(g.world.ceilings.activeceilings[i])
                .olddirection;
            P_SetStasis(g, g.world.ceilings.activeceilings[i], false);
        }
    }
}
pub fn EV_CeilingCrushStop(g: &mut GameState, line: LineRef) -> i32 {
    let mut rtn: i32;
    rtn = 0;
    for i in 0..MAXCEILINGS {
        if !g.world.ceilings.activeceilings[i].is_none()
            && g.world
                .thinkers
                .ceiling(g.world.ceilings.activeceilings[i])
                .tag
                == line.get(&g.world.level).tag as i32
            && g.world
                .thinkers
                .ceiling(g.world.ceilings.activeceilings[i])
                .direction
                != 0
        {
            g.world
                .thinkers
                .ceiling_mut(g.world.ceilings.activeceilings[i])
                .olddirection = g
                .world
                .thinkers
                .ceiling(g.world.ceilings.activeceilings[i])
                .direction;
            P_SetStasis(g, g.world.ceilings.activeceilings[i], true);
            g.world
                .thinkers
                .ceiling_mut(g.world.ceilings.activeceilings[i])
                .direction = 0;
            rtn = 1;
        }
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
