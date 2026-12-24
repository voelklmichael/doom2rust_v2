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
        Direction::Up => {
            res = think_move_plane(
                g,
                g.world.thinkers.ceiling(ceiling).sector,
                g.world.thinkers.ceiling(ceiling).speed,
                g.world.thinkers.ceiling(ceiling).topheight,
                false,
                Plane::Ceiling,
                g.world.thinkers.ceiling(ceiling).direction,
            );
            if g.world.thinkers.leveltime & 7 == 0 {
                match g.world.thinkers.ceiling(ceiling).type_0 {
                    CeilingKind::SilentCrushAndRaise => {}
                    _ => {
                        s_start_sound(
                            g,
                            SoundOrigin::sector(g.world.thinkers.ceiling(ceiling).sector),
                            SFX_STNMOV,
                        );
                    }
                }
            }
            if res == ResultKind::Pastdest {
                match g.world.thinkers.ceiling(ceiling).type_0 {
                    CeilingKind::RaiseToHighest => remove_active_ceiling(g, ceiling),
                    CeilingKind::SilentCrushAndRaise => {
                        s_start_sound(
                            g,
                            SoundOrigin::sector(g.world.thinkers.ceiling(ceiling).sector),
                            SFX_PSTOP,
                        );
                        g.world.thinkers.ceiling_mut(ceiling).direction = Direction::Down;
                    }
                    CeilingKind::FastCrushAndRaise | CeilingKind::CrushAndRaise => {
                        g.world.thinkers.ceiling_mut(ceiling).direction = Direction::Down;
                    }
                    _ => {}
                }
            }
        }
        Direction::Down => {
            res = think_move_plane(
                g,
                g.world.thinkers.ceiling(ceiling).sector,
                g.world.thinkers.ceiling(ceiling).speed,
                g.world.thinkers.ceiling(ceiling).bottomheight,
                g.world.thinkers.ceiling(ceiling).crush,
                Plane::Ceiling,
                g.world.thinkers.ceiling(ceiling).direction,
            );
            if g.world.thinkers.leveltime & 7 == 0 {
                match g.world.thinkers.ceiling(ceiling).type_0 {
                    CeilingKind::SilentCrushAndRaise => {}
                    _ => {
                        s_start_sound(
                            g,
                            SoundOrigin::sector(g.world.thinkers.ceiling(ceiling).sector),
                            SFX_STNMOV,
                        );
                    }
                }
            }
            if res == ResultKind::Pastdest {
                let kind = g.world.thinkers.ceiling(ceiling).type_0;
                if kind == CeilingKind::SilentCrushAndRaise {
                    s_start_sound(
                        g,
                        SoundOrigin::sector(g.world.thinkers.ceiling(ceiling).sector),
                        SFX_PSTOP,
                    );
                }
                match kind {
                    CeilingKind::SilentCrushAndRaise
                    | CeilingKind::CrushAndRaise
                    | CeilingKind::FastCrushAndRaise => {
                        let ceiling = g.world.thinkers.ceiling_mut(ceiling);
                        if kind != CeilingKind::FastCrushAndRaise {
                            ceiling.speed = Fixed(CEILSPEED);
                        }
                        ceiling.direction = Direction::Up;
                    }
                    CeilingKind::LowerAndCrush | CeilingKind::LowerToFloor => {
                        remove_active_ceiling(g, ceiling)
                    }
                    _ => {}
                }
            } else if res == ResultKind::Crushed {
                match g.world.thinkers.ceiling(ceiling).type_0 {
                    CeilingKind::SilentCrushAndRaise
                    | CeilingKind::CrushAndRaise
                    | CeilingKind::LowerAndCrush => {
                        g.world.thinkers.ceiling_mut(ceiling).speed = Fixed(CEILSPEED / 8);
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    };
}
pub fn ev_do_ceiling(g: &mut Sim, line: LineRef, type_0: CeilingKind) -> bool {
    let mut secnum: Option<SectorRef> = None;
    let mut rtn = false;
    if matches!(
        type_0,
        CeilingKind::CrushAndRaise
            | CeilingKind::FastCrushAndRaise
            | CeilingKind::SilentCrushAndRaise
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
        rtn = true;
        let ceiling: SpecialRef = add_special::<Ceiling>(g);
        sec.get_mut(&mut g.world.level).specialdata = ceiling;
        g.world.thinkers.ceiling_mut(ceiling).sector = sec;
        g.world.thinkers.ceiling_mut(ceiling).crush = false;

        match type_0 {
            CeilingKind::FastCrushAndRaise => {
                g.world.thinkers.ceiling_mut(ceiling).crush = true;
                g.world.thinkers.ceiling_mut(ceiling).topheight =
                    sec.get(&g.world.level).ceilingheight;
                g.world.thinkers.ceiling_mut(ceiling).bottomheight =
                    sec.get(&g.world.level).floorheight + 8 * FRACUNIT;
                g.world.thinkers.ceiling_mut(ceiling).direction = Direction::Down;
                g.world.thinkers.ceiling_mut(ceiling).speed = Fixed(CEILSPEED * 2);
            }
            CeilingKind::SilentCrushAndRaise
            | CeilingKind::CrushAndRaise
            | CeilingKind::LowerAndCrush
            | CeilingKind::LowerToFloor => {
                if matches!(
                    type_0,
                    CeilingKind::SilentCrushAndRaise | CeilingKind::CrushAndRaise
                ) {
                    g.world.thinkers.ceiling_mut(ceiling).crush = true;
                    g.world.thinkers.ceiling_mut(ceiling).topheight =
                        sec.get(&g.world.level).ceilingheight;
                }
                g.world.thinkers.ceiling_mut(ceiling).bottomheight =
                    sec.get(&g.world.level).floorheight;
                if type_0 != CeilingKind::LowerToFloor {
                    g.world.thinkers.ceiling_mut(ceiling).bottomheight += 8 * FRACUNIT;
                }
                g.world.thinkers.ceiling_mut(ceiling).direction = Direction::Down;
                g.world.thinkers.ceiling_mut(ceiling).speed = Fixed(CEILSPEED);
            }
            CeilingKind::RaiseToHighest => {
                g.world.thinkers.ceiling_mut(ceiling).topheight =
                    find_highest_ceiling_surrounding(&g.world.level, sec);
                g.world.thinkers.ceiling_mut(ceiling).direction = Direction::Up;
                g.world.thinkers.ceiling_mut(ceiling).speed = Fixed(CEILSPEED);
            }
        };

        g.world.thinkers.ceiling_mut(ceiling).tag = sec.get(&g.world.level).tag;
        g.world.thinkers.ceiling_mut(ceiling).type_0 = type_0;
        add_active_ceiling(&mut g.world.ceilings, ceiling);
    }
    rtn
}
pub fn add_active_ceiling(ceilings: &mut crate::p_ceilng::ActiveCeilings, c: SpecialRef) {
    for slot in &mut ceilings.activeceilings {
        if slot.is_none() {
            *slot = c;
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
                == Direction::Still
        {
            g.world
                .thinkers
                .ceiling_mut(g.world.ceilings.activeceilings[i])
                .direction = g
                .world
                .thinkers
                .ceiling(g.world.ceilings.activeceilings[i])
                .olddirection;
            set_stasis(
                &mut g.world.thinkers,
                g.world.ceilings.activeceilings[i],
                false,
            );
        }
    }
}
pub fn ev_ceiling_crush_stop(g: &mut Sim, line: LineRef) -> bool {
    let mut rtn = false;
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
                != Direction::Still
        {
            g.world
                .thinkers
                .ceiling_mut(g.world.ceilings.activeceilings[i])
                .olddirection = g
                .world
                .thinkers
                .ceiling(g.world.ceilings.activeceilings[i])
                .direction;
            set_stasis(
                &mut g.world.thinkers,
                g.world.ceilings.activeceilings[i],
                true,
            );
            g.world
                .thinkers
                .ceiling_mut(g.world.ceilings.activeceilings[i])
                .direction = Direction::Still;
            rtn = true;
        }
    }
    rtn
}

pub struct ActiveCeilings {
    pub activeceilings: [SpecialRef; 30],
}
impl ActiveCeilings {
    pub const fn new() -> Self {
        Self {
            activeceilings: [SpecialRef::NONE; 30],
        }
    }
}

pub const CEILSPEED: i32 = FRACUNIT.0;
