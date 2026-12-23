//! Platforms (lifts) (C: p_plats.c).
use crate::m_random::p_random;
use crate::p_floor::think_move_plane;
use crate::p_spec::{
    find_highest_floor_surrounding, find_lowest_floor_surrounding, find_next_highest_floor,
    find_sector_from_line_tag,
};
use crate::p_tick::{add_special, remove_special, set_stasis};
use crate::s_sound::{s_start_sound, SoundOrigin};
use crate::sim::Sim;
use crate::types::SectorRef;
use crate::types::SpecialRef;
use crate::types::*;
pub fn think_plat_raise(g: &mut Sim, plat: SpecialRef) {
    let res: ResultKind;
    match g.world.thinkers.plat(plat).status {
        Up => {
            res = think_move_plane(
                g,
                g.world.thinkers.plat(plat).sector,
                g.world.thinkers.plat(plat).speed,
                g.world.thinkers.plat(plat).high,
                g.world.thinkers.plat(plat).crush,
                0,
                1,
            );
            if (g.world.thinkers.plat(plat).type_0 == RaiseAndChange
                || g.world.thinkers.plat(plat).type_0 == RaiseToNearestAndChange)
                && g.world.thinkers.leveltime & 7 == 0
            {
                s_start_sound(
                    g,
                    SoundOrigin::sector(g.world.thinkers.plat(plat).sector),
                    SFX_STNMOV,
                );
            }
            if res == Crushed && !g.world.thinkers.plat(plat).crush {
                g.world.thinkers.plat_mut(plat).count = g.world.thinkers.plat(plat).wait;
                g.world.thinkers.plat_mut(plat).status = Down;
                s_start_sound(
                    g,
                    SoundOrigin::sector(g.world.thinkers.plat(plat).sector),
                    SFX_PSTART,
                );
            } else if res == Pastdest {
                g.world.thinkers.plat_mut(plat).count = g.world.thinkers.plat(plat).wait;
                g.world.thinkers.plat_mut(plat).status = Waiting;
                s_start_sound(
                    g,
                    SoundOrigin::sector(g.world.thinkers.plat(plat).sector),
                    SFX_PSTOP,
                );
                match g.world.thinkers.plat(plat).type_0 {
                    BlazeDwus | DownWaitUpStay => {
                        remove_active_plat(g, plat);
                    }
                    RaiseAndChange | RaiseToNearestAndChange => {
                        remove_active_plat(g, plat);
                    }
                    _ => {}
                }
            }
        }
        Down => {
            res = think_move_plane(
                g,
                g.world.thinkers.plat(plat).sector,
                g.world.thinkers.plat(plat).speed,
                g.world.thinkers.plat(plat).low,
                false,
                0,
                -1,
            );
            if res == Pastdest {
                g.world.thinkers.plat_mut(plat).count = g.world.thinkers.plat(plat).wait;
                g.world.thinkers.plat_mut(plat).status = Waiting;
                s_start_sound(
                    g,
                    SoundOrigin::sector(g.world.thinkers.plat(plat).sector),
                    SFX_PSTOP,
                );
            }
        }
        Waiting => {
            g.world.thinkers.plat_mut(plat).count -= 1;
            if g.world.thinkers.plat(plat).count == 0 {
                if (g.world.thinkers.plat(plat).sector)
                    .get(&g.world.level)
                    .floorheight
                    == g.world.thinkers.plat(plat).low
                {
                    g.world.thinkers.plat_mut(plat).status = Up;
                } else {
                    g.world.thinkers.plat_mut(plat).status = Down;
                }
                s_start_sound(
                    g,
                    SoundOrigin::sector(g.world.thinkers.plat(plat).sector),
                    SFX_PSTART,
                );
            }
        }
        _ => {}
    };
}
pub fn ev_do_plat(g: &mut Sim, line: LineRef, type_0: Plattype, amount: i32) -> i32 {
    let mut secnum: Option<SectorRef> = None;
    let mut rtn: i32 = 0;
    if type_0 == PerpetualRaise {
        activate_in_stasis(g, line.get(&g.world.level).tag);
    }
    loop {
        secnum = find_sector_from_line_tag(g, line, secnum);
        let Some(found) = secnum else {
            break;
        };
        let sec: SectorRef = found;
        if !sec.get(&g.world.level).specialdata.is_none() {
            continue;
        }
        rtn = 1;
        let plat: SpecialRef = add_special::<PlatType>(g);
        g.world.thinkers.plat_mut(plat).type_0 = type_0;
        g.world.thinkers.plat_mut(plat).sector = sec;
        (g.world.thinkers.plat(plat).sector)
            .get_mut(&mut g.world.level)
            .specialdata = plat;
        g.world.thinkers.plat_mut(plat).crush = false;
        g.world.thinkers.plat_mut(plat).tag = line.get(&g.world.level).tag;
        match type_0 {
            RaiseToNearestAndChange => {
                g.world.thinkers.plat_mut(plat).speed = Fixed(PLATSPEED / 2);
                sec.get_mut(&mut g.world.level).floorpic =
                    (g.world.level.sides[line.get(&g.world.level).side(0_usize)].sector)
                        .get(&g.world.level)
                        .floorpic;
                g.world.thinkers.plat_mut(plat).high =
                    find_next_highest_floor(g, sec, sec.get(&g.world.level).floorheight.0);
                g.world.thinkers.plat_mut(plat).wait = 0;
                g.world.thinkers.plat_mut(plat).status = Up;
                sec.get_mut(&mut g.world.level).special = 0;
                s_start_sound(g, SoundOrigin::sector(sec), SFX_STNMOV);
            }
            RaiseAndChange => {
                g.world.thinkers.plat_mut(plat).speed = Fixed(PLATSPEED / 2);
                sec.get_mut(&mut g.world.level).floorpic =
                    (g.world.level.sides[line.get(&g.world.level).side(0_usize)].sector)
                        .get(&g.world.level)
                        .floorpic;
                g.world.thinkers.plat_mut(plat).high =
                    sec.get(&g.world.level).floorheight + amount * FRACUNIT;
                g.world.thinkers.plat_mut(plat).wait = 0;
                g.world.thinkers.plat_mut(plat).status = Up;
                s_start_sound(g, SoundOrigin::sector(sec), SFX_STNMOV);
            }
            DownWaitUpStay => {
                g.world.thinkers.plat_mut(plat).speed = Fixed(PLATSPEED * 4);
                g.world.thinkers.plat_mut(plat).low = find_lowest_floor_surrounding(g, sec);
                if g.world.thinkers.plat(plat).low > sec.get(&g.world.level).floorheight {
                    g.world.thinkers.plat_mut(plat).low = sec.get(&g.world.level).floorheight;
                }
                g.world.thinkers.plat_mut(plat).high = sec.get(&g.world.level).floorheight;
                g.world.thinkers.plat_mut(plat).wait = TICRATE * PLATWAIT;
                g.world.thinkers.plat_mut(plat).status = Down;
                s_start_sound(g, SoundOrigin::sector(sec), SFX_PSTART);
            }
            BlazeDwus => {
                g.world.thinkers.plat_mut(plat).speed = Fixed(PLATSPEED * 8);
                g.world.thinkers.plat_mut(plat).low = find_lowest_floor_surrounding(g, sec);
                if g.world.thinkers.plat(plat).low > sec.get(&g.world.level).floorheight {
                    g.world.thinkers.plat_mut(plat).low = sec.get(&g.world.level).floorheight;
                }
                g.world.thinkers.plat_mut(plat).high = sec.get(&g.world.level).floorheight;
                g.world.thinkers.plat_mut(plat).wait = TICRATE * PLATWAIT;
                g.world.thinkers.plat_mut(plat).status = Down;
                s_start_sound(g, SoundOrigin::sector(sec), SFX_PSTART);
            }
            PerpetualRaise => {
                g.world.thinkers.plat_mut(plat).speed = Fixed(PLATSPEED);
                g.world.thinkers.plat_mut(plat).low = find_lowest_floor_surrounding(g, sec);
                if g.world.thinkers.plat(plat).low > sec.get(&g.world.level).floorheight {
                    g.world.thinkers.plat_mut(plat).low = sec.get(&g.world.level).floorheight;
                }
                g.world.thinkers.plat_mut(plat).high = find_highest_floor_surrounding(g, sec);
                if g.world.thinkers.plat(plat).high < sec.get(&g.world.level).floorheight {
                    g.world.thinkers.plat_mut(plat).high = sec.get(&g.world.level).floorheight;
                }
                g.world.thinkers.plat_mut(plat).wait = TICRATE * PLATWAIT;
                g.world.thinkers.plat_mut(plat).status = PlatKind::from_i32(p_random(g) & 1);
                s_start_sound(g, SoundOrigin::sector(sec), SFX_PSTART);
            }
        }
        add_active_plat(g, plat);
    }
    rtn
}
pub fn activate_in_stasis(g: &mut Sim, tag: i32) {
    for i in 0..MAXPLATS {
        if !g.world.plats.activeplats[i].is_none()
            && g.world.thinkers.plat(g.world.plats.activeplats[i]).tag == tag
            && g.world.thinkers.plat(g.world.plats.activeplats[i]).status == InStasis
        {
            g.world
                .thinkers
                .plat_mut(g.world.plats.activeplats[i])
                .status = g
                .world
                .thinkers
                .plat(g.world.plats.activeplats[i])
                .oldstatus;
            set_stasis(g, g.world.plats.activeplats[i], false);
        }
    }
}
pub fn ev_stop_plat(g: &mut Sim, line: LineRef) {
    for j in 0..MAXPLATS {
        if !g.world.plats.activeplats[j].is_none()
            && g.world.thinkers.plat(g.world.plats.activeplats[j]).status != InStasis
            && g.world.thinkers.plat(g.world.plats.activeplats[j]).tag
                == line.get(&g.world.level).tag
        {
            g.world
                .thinkers
                .plat_mut(g.world.plats.activeplats[j])
                .oldstatus = g.world.thinkers.plat(g.world.plats.activeplats[j]).status;
            g.world
                .thinkers
                .plat_mut(g.world.plats.activeplats[j])
                .status = InStasis;
            set_stasis(g, g.world.plats.activeplats[j], true);
        }
    }
}
pub fn add_active_plat(g: &mut Sim, plat: SpecialRef) {
    for i in 0..MAXPLATS {
        if g.world.plats.activeplats[i].is_none() {
            g.world.plats.activeplats[i] = plat;
            return;
        }
    }
    panic!("P_AddActivePlat: no more plats!");
}
pub fn remove_active_plat(g: &mut Sim, plat: SpecialRef) {
    for i in 0..MAXPLATS {
        if plat == g.world.plats.activeplats[i] {
            (g.world.thinkers.plat(g.world.plats.activeplats[i]).sector)
                .get_mut(&mut g.world.level)
                .specialdata = SpecialRef::NONE;
            remove_special(g, plat);
            g.world.plats.activeplats[i] = SpecialRef::NONE;
            return;
        }
    }
    panic!("P_RemoveActivePlat: can't find plat!");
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

pub const SFX_PSTART: Sfxenum = 18;
pub const PLATWAIT: i32 = 3;
pub const PLATSPEED: i32 = FRACUNIT.0;
