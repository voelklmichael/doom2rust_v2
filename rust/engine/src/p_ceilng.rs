//! Ceiling movers: crushers and raising/lowering ceilings (C: p_ceilng.c).
use crate::p_floor::think_move_plane;
use crate::p_spec::{find_highest_ceiling_surrounding, find_sector_from_line_tag};
use crate::p_tick::{add_special, remove_special, set_stasis};
use crate::s_sound::{s_start_sound, SoundOrigin};
use crate::sim::Sim;
use crate::types::SectorRef;
use crate::types::SpecialRef;
use crate::types::*;
pub fn think_move_ceiling(g: &mut Sim, ceiling: SpecialRef) {
    let res: ResultKind;
    match g.world.thinkers.ceiling(ceiling).direction {
        1 => {
            res = think_move_plane(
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
                        s_start_sound(
                            g,
                            SoundOrigin::sector(g.world.thinkers.ceiling(ceiling).sector),
                            sfx_stnmov,
                        );
                    }
                }
            }
            if res == pastdest {
                match g.world.thinkers.ceiling(ceiling).type_0 {
                    raiseToHighest => remove_active_ceiling(g, ceiling),
                    silentCrushAndRaise => {
                        s_start_sound(
                            g,
                            SoundOrigin::sector(g.world.thinkers.ceiling(ceiling).sector),
                            sfx_pstop,
                        );
                        g.world.thinkers.ceiling_mut(ceiling).direction = -1;
                    }
                    fastCrushAndRaise | crushAndRaise => {
                        g.world.thinkers.ceiling_mut(ceiling).direction = -1;
                    }
                    _ => {}
                }
            }
        }
        -1 => {
            res = think_move_plane(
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
                        s_start_sound(
                            g,
                            SoundOrigin::sector(g.world.thinkers.ceiling(ceiling).sector),
                            sfx_stnmov,
                        );
                    }
                }
            }
            if res == pastdest {
                let kind = g.world.thinkers.ceiling(ceiling).type_0;
                if kind == silentCrushAndRaise {
                    s_start_sound(
                        g,
                        SoundOrigin::sector(g.world.thinkers.ceiling(ceiling).sector),
                        sfx_pstop,
                    );
                }
                match kind {
                    silentCrushAndRaise | crushAndRaise | fastCrushAndRaise => {
                        let ceiling = g.world.thinkers.ceiling_mut(ceiling);
                        if kind != fastCrushAndRaise {
                            ceiling.speed = Fixed(CEILSPEED);
                        }
                        ceiling.direction = 1;
                    }
                    lowerAndCrush | lowerToFloor => remove_active_ceiling(g, ceiling),
                    _ => {}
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
pub fn ev_do_ceiling(g: &mut Sim, line: LineRef, type_0: CeilingKind) -> i32 {
    let mut secnum: Option<SectorRef> = None;
    let mut rtn: i32 = 0;
    if matches!(
        type_0,
        crushAndRaise | fastCrushAndRaise | silentCrushAndRaise
    ) {
        activate_in_stasis_ceiling(g, line);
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
        let ceiling: SpecialRef = add_special::<CeilingType>(g);
        sec.get_mut(&mut g.world.level).specialdata = ceiling;
        g.world.thinkers.ceiling_mut(ceiling).sector = sec;
        g.world.thinkers.ceiling_mut(ceiling).crush = false;

        match type_0 {
            fastCrushAndRaise => {
                g.world.thinkers.ceiling_mut(ceiling).crush = true;
                g.world.thinkers.ceiling_mut(ceiling).topheight =
                    sec.get(&g.world.level).ceilingheight;
                g.world.thinkers.ceiling_mut(ceiling).bottomheight =
                    sec.get(&g.world.level).floorheight + 8 * FRACUNIT;
                g.world.thinkers.ceiling_mut(ceiling).direction = -1;
                g.world.thinkers.ceiling_mut(ceiling).speed = Fixed(CEILSPEED * 2);
            }
            silentCrushAndRaise | crushAndRaise | lowerAndCrush | lowerToFloor => {
                if matches!(type_0, silentCrushAndRaise | crushAndRaise) {
                    g.world.thinkers.ceiling_mut(ceiling).crush = true;
                    g.world.thinkers.ceiling_mut(ceiling).topheight =
                        sec.get(&g.world.level).ceilingheight;
                }
                g.world.thinkers.ceiling_mut(ceiling).bottomheight =
                    sec.get(&g.world.level).floorheight;
                if type_0 != lowerToFloor {
                    g.world.thinkers.ceiling_mut(ceiling).bottomheight += 8 * FRACUNIT;
                }
                g.world.thinkers.ceiling_mut(ceiling).direction = -1;
                g.world.thinkers.ceiling_mut(ceiling).speed = Fixed(CEILSPEED);
            }
            raiseToHighest => {
                g.world.thinkers.ceiling_mut(ceiling).topheight =
                    find_highest_ceiling_surrounding(g, sec);
                g.world.thinkers.ceiling_mut(ceiling).direction = 1;
                g.world.thinkers.ceiling_mut(ceiling).speed = Fixed(CEILSPEED);
            }
        };

        g.world.thinkers.ceiling_mut(ceiling).tag = sec.get(&g.world.level).tag;
        g.world.thinkers.ceiling_mut(ceiling).type_0 = type_0;
        add_active_ceiling(g, ceiling);
    }
    rtn
}
pub fn add_active_ceiling(g: &mut Sim, c: SpecialRef) {
    for i in 0..MAXCEILINGS {
        if g.world.ceilings.activeceilings[i].is_none() {
            g.world.ceilings.activeceilings[i] = c;
            return;
        }
    }
}
pub fn remove_active_ceiling(g: &mut Sim, c: SpecialRef) {
    let mut i: usize = 0;
    while i < MAXCEILINGS {
        if g.world.ceilings.activeceilings[i] == c {
            (g.world
                .thinkers
                .ceiling(g.world.ceilings.activeceilings[i])
                .sector)
                .get_mut(&mut g.world.level)
                .specialdata = SpecialRef::NONE;
            remove_special(g, c);
            g.world.ceilings.activeceilings[i] = SpecialRef::NONE;
            break;
        } else {
            i += 1;
        }
    }
}
pub fn activate_in_stasis_ceiling(g: &mut Sim, line: LineRef) {
    for i in 0..MAXCEILINGS {
        if !g.world.ceilings.activeceilings[i].is_none()
            && g.world
                .thinkers
                .ceiling(g.world.ceilings.activeceilings[i])
                .tag
                == line.get(&g.world.level).tag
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
            set_stasis(g, g.world.ceilings.activeceilings[i], false);
        }
    }
}
pub fn ev_ceiling_crush_stop(g: &mut Sim, line: LineRef) -> i32 {
    let mut rtn: i32 = 0;
    for i in 0..MAXCEILINGS {
        if !g.world.ceilings.activeceilings[i].is_none()
            && g.world
                .thinkers
                .ceiling(g.world.ceilings.activeceilings[i])
                .tag
                == line.get(&g.world.level).tag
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
            set_stasis(g, g.world.ceilings.activeceilings[i], true);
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
