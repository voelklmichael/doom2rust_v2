//! Platforms (lifts) (C: p_plats.c).
use crate::game::GameState;
use crate::i_system::I_Error;
use crate::m_random::P_Random;
use crate::p_floor::T_MovePlane;
use crate::p_spec::{
    P_FindHighestFloorSurrounding, P_FindLowestFloorSurrounding, P_FindNextHighestFloor,
    P_FindSectorFromLineTag,
};
use crate::p_tick::{P_AddSpecial, P_RemoveSpecial, P_SetStasis};
use crate::s_sound::{S_StartSound, SoundOrigin};
use crate::types::SectorRef;
use crate::types::SpecialRef;
use crate::types::*;
pub fn T_PlatRaise(g: &mut GameState, plat: SpecialRef) {
    let res: result_e;
    match g.world.thinkers.plat(plat).status {
        up => {
            res = T_MovePlane(
                g,
                g.world.thinkers.plat(plat).sector,
                g.world.thinkers.plat(plat).speed,
                g.world.thinkers.plat(plat).high,
                g.world.thinkers.plat(plat).crush,
                0,
                1,
            );
            if (g.world.thinkers.plat(plat).type_0 == raiseAndChange
                || g.world.thinkers.plat(plat).type_0 == raiseToNearestAndChange)
                && g.world.thinkers.leveltime & 7 == 0
            {
                S_StartSound(
                    g,
                    SoundOrigin::sector(g.world.thinkers.plat(plat).sector),
                    sfx_stnmov,
                );
            }
            if res == crushed && !g.world.thinkers.plat(plat).crush {
                g.world.thinkers.plat_mut(plat).count = g.world.thinkers.plat(plat).wait;
                g.world.thinkers.plat_mut(plat).status = down;
                S_StartSound(
                    g,
                    SoundOrigin::sector(g.world.thinkers.plat(plat).sector),
                    sfx_pstart,
                );
            } else if res == pastdest {
                g.world.thinkers.plat_mut(plat).count = g.world.thinkers.plat(plat).wait;
                g.world.thinkers.plat_mut(plat).status = waiting;
                S_StartSound(
                    g,
                    SoundOrigin::sector(g.world.thinkers.plat(plat).sector),
                    sfx_pstop,
                );
                match g.world.thinkers.plat(plat).type_0 {
                    blazeDWUS | downWaitUpStay => {
                        P_RemoveActivePlat(g, plat);
                    }
                    raiseAndChange | raiseToNearestAndChange => {
                        P_RemoveActivePlat(g, plat);
                    }
                    _ => {}
                }
            }
        }
        down => {
            res = T_MovePlane(
                g,
                g.world.thinkers.plat(plat).sector,
                g.world.thinkers.plat(plat).speed,
                g.world.thinkers.plat(plat).low,
                false,
                0,
                -1,
            );
            if res == pastdest {
                g.world.thinkers.plat_mut(plat).count = g.world.thinkers.plat(plat).wait;
                g.world.thinkers.plat_mut(plat).status = waiting;
                S_StartSound(
                    g,
                    SoundOrigin::sector(g.world.thinkers.plat(plat).sector),
                    sfx_pstop,
                );
            }
        }
        waiting => {
            g.world.thinkers.plat_mut(plat).count -= 1;
            if g.world.thinkers.plat(plat).count == 0 {
                if (g.world.thinkers.plat(plat).sector)
                    .get(&g.world.level)
                    .floorheight
                    == g.world.thinkers.plat(plat).low
                {
                    g.world.thinkers.plat_mut(plat).status = up;
                } else {
                    g.world.thinkers.plat_mut(plat).status = down;
                }
                S_StartSound(
                    g,
                    SoundOrigin::sector(g.world.thinkers.plat(plat).sector),
                    sfx_pstart,
                );
            }
        }
        _ => {}
    };
}
pub fn EV_DoPlat(g: &mut GameState, line: LineRef, type_0: plattype_e, amount: i32) -> i32 {
    let mut plat: SpecialRef;
    let mut secnum: i32;
    let mut rtn: i32;
    let mut sec: SectorRef;
    secnum = -1;
    rtn = 0;
    if type_0 == perpetualRaise {
        P_ActivateInStasis(g, line.get(&g.world.level).tag as i32);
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
        plat = P_AddSpecial::<plat_t>(g);
        g.world.thinkers.plat_mut(plat).type_0 = type_0;
        g.world.thinkers.plat_mut(plat).sector = sec;
        (g.world.thinkers.plat(plat).sector)
            .get_mut(&mut g.world.level)
            .specialdata = plat;
        g.world.thinkers.plat_mut(plat).crush = false;
        g.world.thinkers.plat_mut(plat).tag = line.get(&g.world.level).tag as i32;
        match type_0 {
            raiseToNearestAndChange => {
                g.world.thinkers.plat_mut(plat).speed = Fixed(PLATSPEED / 2);
                sec.get_mut(&mut g.world.level).floorpic = (g.world.level.sides
                    [(line.get(&g.world.level).sidenum[0_usize]) as usize]
                    .sector)
                    .get(&g.world.level)
                    .floorpic;
                g.world.thinkers.plat_mut(plat).high =
                    P_FindNextHighestFloor(g, sec, sec.get(&g.world.level).floorheight.0);
                g.world.thinkers.plat_mut(plat).wait = 0;
                g.world.thinkers.plat_mut(plat).status = up;
                sec.get_mut(&mut g.world.level).special = 0_i16;
                S_StartSound(g, SoundOrigin::sector(sec), sfx_stnmov);
            }
            raiseAndChange => {
                g.world.thinkers.plat_mut(plat).speed = Fixed(PLATSPEED / 2);
                sec.get_mut(&mut g.world.level).floorpic = (g.world.level.sides
                    [(line.get(&g.world.level).sidenum[0_usize]) as usize]
                    .sector)
                    .get(&g.world.level)
                    .floorpic;
                g.world.thinkers.plat_mut(plat).high =
                    sec.get(&g.world.level).floorheight + amount * FRACUNIT;
                g.world.thinkers.plat_mut(plat).wait = 0;
                g.world.thinkers.plat_mut(plat).status = up;
                S_StartSound(g, SoundOrigin::sector(sec), sfx_stnmov);
            }
            downWaitUpStay => {
                g.world.thinkers.plat_mut(plat).speed = Fixed(PLATSPEED * 4);
                g.world.thinkers.plat_mut(plat).low = P_FindLowestFloorSurrounding(g, sec);
                if g.world.thinkers.plat(plat).low > sec.get(&g.world.level).floorheight {
                    g.world.thinkers.plat_mut(plat).low = sec.get(&g.world.level).floorheight;
                }
                g.world.thinkers.plat_mut(plat).high = sec.get(&g.world.level).floorheight;
                g.world.thinkers.plat_mut(plat).wait = TICRATE * PLATWAIT;
                g.world.thinkers.plat_mut(plat).status = down;
                S_StartSound(g, SoundOrigin::sector(sec), sfx_pstart);
            }
            blazeDWUS => {
                g.world.thinkers.plat_mut(plat).speed = Fixed(PLATSPEED * 8);
                g.world.thinkers.plat_mut(plat).low = P_FindLowestFloorSurrounding(g, sec);
                if g.world.thinkers.plat(plat).low > sec.get(&g.world.level).floorheight {
                    g.world.thinkers.plat_mut(plat).low = sec.get(&g.world.level).floorheight;
                }
                g.world.thinkers.plat_mut(plat).high = sec.get(&g.world.level).floorheight;
                g.world.thinkers.plat_mut(plat).wait = TICRATE * PLATWAIT;
                g.world.thinkers.plat_mut(plat).status = down;
                S_StartSound(g, SoundOrigin::sector(sec), sfx_pstart);
            }
            perpetualRaise => {
                g.world.thinkers.plat_mut(plat).speed = Fixed(PLATSPEED);
                g.world.thinkers.plat_mut(plat).low = P_FindLowestFloorSurrounding(g, sec);
                if g.world.thinkers.plat(plat).low > sec.get(&g.world.level).floorheight {
                    g.world.thinkers.plat_mut(plat).low = sec.get(&g.world.level).floorheight;
                }
                g.world.thinkers.plat_mut(plat).high = P_FindHighestFloorSurrounding(g, sec);
                if g.world.thinkers.plat(plat).high < sec.get(&g.world.level).floorheight {
                    g.world.thinkers.plat_mut(plat).high = sec.get(&g.world.level).floorheight;
                }
                g.world.thinkers.plat_mut(plat).wait = TICRATE * PLATWAIT;
                g.world.thinkers.plat_mut(plat).status = plat_e::from_i32(P_Random(g) & 1);
                S_StartSound(g, SoundOrigin::sector(sec), sfx_pstart);
            }
        }
        P_AddActivePlat(g, plat);
    }
    rtn
}
pub fn P_ActivateInStasis(g: &mut GameState, tag: i32) {
    for i in 0..MAXPLATS {
        if !g.world.plats.activeplats[i].is_none()
            && g.world.thinkers.plat(g.world.plats.activeplats[i]).tag == tag
            && g.world.thinkers.plat(g.world.plats.activeplats[i]).status == in_stasis
        {
            g.world
                .thinkers
                .plat_mut(g.world.plats.activeplats[i])
                .status = g
                .world
                .thinkers
                .plat(g.world.plats.activeplats[i])
                .oldstatus;
            P_SetStasis(g, g.world.plats.activeplats[i], false);
        }
    }
}
pub fn EV_StopPlat(g: &mut GameState, line: LineRef) {
    for j in 0..MAXPLATS {
        if !g.world.plats.activeplats[j].is_none()
            && g.world.thinkers.plat(g.world.plats.activeplats[j]).status != in_stasis
            && g.world.thinkers.plat(g.world.plats.activeplats[j]).tag
                == line.get(&g.world.level).tag as i32
        {
            g.world
                .thinkers
                .plat_mut(g.world.plats.activeplats[j])
                .oldstatus = g.world.thinkers.plat(g.world.plats.activeplats[j]).status;
            g.world
                .thinkers
                .plat_mut(g.world.plats.activeplats[j])
                .status = in_stasis;
            P_SetStasis(g, g.world.plats.activeplats[j], true);
        }
    }
}
pub fn P_AddActivePlat(g: &mut GameState, plat: SpecialRef) {
    for i in 0..MAXPLATS {
        if g.world.plats.activeplats[i].is_none() {
            g.world.plats.activeplats[i] = plat;
            return;
        }
    }
    I_Error(g, "P_AddActivePlat: no more plats!");
}
pub fn P_RemoveActivePlat(g: &mut GameState, plat: SpecialRef) {
    for i in 0..MAXPLATS {
        if plat == g.world.plats.activeplats[i] {
            (g.world.thinkers.plat(g.world.plats.activeplats[i]).sector)
                .get_mut(&mut g.world.level)
                .specialdata = SpecialRef::NONE;
            P_RemoveSpecial(g, plat);
            g.world.plats.activeplats[i] = SpecialRef::NONE;
            return;
        }
    }
    I_Error(g, "P_RemoveActivePlat: can't find plat!");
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
