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
                            Sfx::Stnmov,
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
                            Sfx::Pstop,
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
                            Sfx::Stnmov,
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
                        Sfx::Pstop,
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
        if g.world.level[sec].specialdata.is_some() {
            continue;
        }
        rtn = true;
        let ceiling: SpecialRef = add_special::<Ceiling>(g);
        g.world.level[sec].specialdata = Some(ceiling);
        g.world.thinkers.ceiling_mut(ceiling).sector = sec;
        g.world.thinkers.ceiling_mut(ceiling).crush = false;

        match type_0 {
            CeilingKind::FastCrushAndRaise => {
                g.world.thinkers.ceiling_mut(ceiling).crush = true;
                g.world.thinkers.ceiling_mut(ceiling).topheight = g.world.level[sec].ceilingheight;
                g.world.thinkers.ceiling_mut(ceiling).bottomheight =
                    g.world.level[sec].floorheight + 8 * FRACUNIT;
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
                        g.world.level[sec].ceilingheight;
                }
                g.world.thinkers.ceiling_mut(ceiling).bottomheight = g.world.level[sec].floorheight;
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

        g.world.thinkers.ceiling_mut(ceiling).tag = g.world.level[sec].tag;
        g.world.thinkers.ceiling_mut(ceiling).type_0 = type_0;
        add_active_ceiling(&mut g.world.ceilings, ceiling);
    }
    rtn
}
pub fn add_active_ceiling(ceilings: &mut crate::p_ceilng::ActiveCeilings, c: SpecialRef) {
    for slot in &mut ceilings.activeceilings {
        if slot.is_none() {
            *slot = Some(c);
            return;
        }
    }
}
pub fn remove_active_ceiling(g: &mut Sim, c: SpecialRef) {
    let mut slots = g.world.ceilings.activeceilings.iter_mut();
    if let Some(slot) = slots.find(|slot| **slot == Some(c)) {
        *slot = None;
        let sector = g.world.thinkers.ceiling(c).sector;
        g.world.level[sector].specialdata = None;
        remove_special(g, c);
    }
}
pub fn activate_in_stasis_ceiling(g: &mut Sim, line: LineRef) {
    let tag = g.world.level[line].tag;
    for c in g.world.ceilings.activeceilings.into_iter().flatten() {
        let ceiling = g.world.thinkers.ceiling_mut(c);
        if ceiling.tag == tag && ceiling.direction == Direction::Still {
            ceiling.direction = ceiling.olddirection;
            set_stasis(&mut g.world.thinkers, c, false);
        }
    }
}
pub fn ev_ceiling_crush_stop(g: &mut Sim, line: LineRef) -> bool {
    let tag = g.world.level[line].tag;
    let mut rtn = false;
    for c in g.world.ceilings.activeceilings.into_iter().flatten() {
        let ceiling = g.world.thinkers.ceiling_mut(c);
        if ceiling.tag == tag && ceiling.direction != Direction::Still {
            ceiling.olddirection = ceiling.direction;
            ceiling.direction = Direction::Still;
            set_stasis(&mut g.world.thinkers, c, true);
            rtn = true;
        }
    }
    rtn
}

pub struct ActiveCeilings {
    pub activeceilings: [Option<SpecialRef>; MAXCEILINGS],
}
impl ActiveCeilings {
    pub const fn new() -> Self {
        Self {
            activeceilings: [None; MAXCEILINGS],
        }
    }
}

pub const CEILSPEED: i32 = FRACUNIT.0;
