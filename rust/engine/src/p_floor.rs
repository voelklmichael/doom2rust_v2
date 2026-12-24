//! Floor movers and stair building (C: p_floor.c).
use crate::p_map::p_change_sector;
use crate::p_spec::{
    find_highest_floor_surrounding, find_lowest_ceiling_surrounding, find_lowest_floor_surrounding,
    find_next_highest_floor, find_sector_from_line_tag, get_sector, get_side, two_sided,
};
use crate::p_tick::{add_special, remove_special};
use crate::s_sound::{s_start_sound, SoundOrigin};
use crate::sim::Sim;
use crate::types::SectorRef;
use crate::types::SideRef;
use crate::types::SpecialRef;
use crate::types::*;
pub fn think_move_plane(
    g: &mut Sim,
    sector: SectorRef,
    speed: Fixed,
    dest: Fixed,
    crush: bool,
    plane: Plane,
    direction: Direction,
) -> ResultKind {
    let flag: bool;
    let lastpos: Fixed;
    match plane {
        Plane::Floor => match direction {
            Direction::Down => {
                if sector.get(&g.world.level).floorheight - speed < dest {
                    lastpos = sector.get(&g.world.level).floorheight;
                    sector.get_mut(&mut g.world.level).floorheight = dest;
                    flag = p_change_sector(g, sector, crush);
                    if flag {
                        sector.get_mut(&mut g.world.level).floorheight = lastpos;
                        p_change_sector(g, sector, crush);
                    }
                    return ResultKind::Pastdest;
                } else {
                    lastpos = sector.get(&g.world.level).floorheight;
                    sector.get_mut(&mut g.world.level).floorheight -= speed;
                    flag = p_change_sector(g, sector, crush);
                    if flag {
                        sector.get_mut(&mut g.world.level).floorheight = lastpos;
                        p_change_sector(g, sector, crush);
                        return ResultKind::Crushed;
                    }
                }
            }
            Direction::Up => {
                if sector.get(&g.world.level).floorheight + speed > dest {
                    lastpos = sector.get(&g.world.level).floorheight;
                    sector.get_mut(&mut g.world.level).floorheight = dest;
                    flag = p_change_sector(g, sector, crush);
                    if flag {
                        sector.get_mut(&mut g.world.level).floorheight = lastpos;
                        p_change_sector(g, sector, crush);
                    }
                    return ResultKind::Pastdest;
                } else {
                    lastpos = sector.get(&g.world.level).floorheight;
                    sector.get_mut(&mut g.world.level).floorheight += speed;
                    flag = p_change_sector(g, sector, crush);
                    if flag {
                        if crush {
                            return ResultKind::Crushed;
                        }
                        sector.get_mut(&mut g.world.level).floorheight = lastpos;
                        p_change_sector(g, sector, crush);
                        return ResultKind::Crushed;
                    }
                }
            }
            _ => {}
        },
        Plane::Ceiling => match direction {
            Direction::Down => {
                if sector.get(&g.world.level).ceilingheight - speed < dest {
                    lastpos = sector.get(&g.world.level).ceilingheight;
                    sector.get_mut(&mut g.world.level).ceilingheight = dest;
                    flag = p_change_sector(g, sector, crush);
                    if flag {
                        sector.get_mut(&mut g.world.level).ceilingheight = lastpos;
                        p_change_sector(g, sector, crush);
                    }
                    return ResultKind::Pastdest;
                } else {
                    lastpos = sector.get(&g.world.level).ceilingheight;
                    sector.get_mut(&mut g.world.level).ceilingheight -= speed;
                    flag = p_change_sector(g, sector, crush);
                    if flag {
                        if crush {
                            return ResultKind::Crushed;
                        }
                        sector.get_mut(&mut g.world.level).ceilingheight = lastpos;
                        p_change_sector(g, sector, crush);
                        return ResultKind::Crushed;
                    }
                }
            }
            Direction::Up => {
                if sector.get(&g.world.level).ceilingheight + speed > dest {
                    lastpos = sector.get(&g.world.level).ceilingheight;
                    sector.get_mut(&mut g.world.level).ceilingheight = dest;
                    flag = p_change_sector(g, sector, crush);
                    if flag {
                        sector.get_mut(&mut g.world.level).ceilingheight = lastpos;
                        p_change_sector(g, sector, crush);
                    }
                    return ResultKind::Pastdest;
                } else {
                    sector.get_mut(&mut g.world.level).ceilingheight += speed;
                    p_change_sector(g, sector, crush);
                }
            }
            _ => {}
        },
    }
    ResultKind::Moved
}
pub fn think_move_floor(g: &mut Sim, floor: SpecialRef) {
    let res: ResultKind = think_move_plane(
        g,
        g.world.thinkers.floor(floor).sector,
        g.world.thinkers.floor(floor).speed,
        g.world.thinkers.floor(floor).floordestheight,
        g.world.thinkers.floor(floor).crush,
        Plane::Floor,
        g.world.thinkers.floor(floor).direction,
    );
    if g.world.thinkers.leveltime & 7 == 0 {
        s_start_sound(
            g,
            SoundOrigin::sector(g.world.thinkers.floor(floor).sector),
            SFX_STNMOV,
        );
    }
    if res == ResultKind::Pastdest {
        (g.world.thinkers.floor(floor).sector)
            .get_mut(&mut g.world.level)
            .specialdata = SpecialRef::NONE;
        if g.world.thinkers.floor(floor).direction == Direction::Up {
            if g.world.thinkers.floor(floor).type_0 == FloorKind::DonutRaise {
                (g.world.thinkers.floor(floor).sector)
                    .get_mut(&mut g.world.level)
                    .special = g.world.thinkers.floor(floor).newspecial;
                (g.world.thinkers.floor(floor).sector)
                    .get_mut(&mut g.world.level)
                    .floorpic = g.world.thinkers.floor(floor).texture;
            }
        } else if g.world.thinkers.floor(floor).direction == Direction::Down
            && g.world.thinkers.floor(floor).type_0 == FloorKind::LowerAndChange
        {
            (g.world.thinkers.floor(floor).sector)
                .get_mut(&mut g.world.level)
                .special = g.world.thinkers.floor(floor).newspecial;
            (g.world.thinkers.floor(floor).sector)
                .get_mut(&mut g.world.level)
                .floorpic = g.world.thinkers.floor(floor).texture;
        }
        remove_special(g, floor);
        s_start_sound(
            g,
            SoundOrigin::sector(g.world.thinkers.floor(floor).sector),
            SFX_PSTOP,
        );
    }
}
/// The height of the shortest lower texture around `sec`.
fn shortest_lower_texture(
    level: &crate::p_setup::Level,
    assets: &crate::r_data::Assets,
    sec: SectorRef,
) -> Fixed {
    let mut minsize: i32 = INT_MAX;
    for i in 0..sec.get(level).linecount {
        if two_sided(level, sec, i) {
            let mut side: SideRef = get_side(level, sec, i, 0);
            if assets.textureheight[side.get(level).bottomtexture] < Fixed(minsize) {
                minsize = assets.textureheight[side.get(level).bottomtexture].0;
            }
            side = get_side(level, sec, i, 1);
            if assets.textureheight[side.get(level).bottomtexture] < Fixed(minsize) {
                minsize = assets.textureheight[side.get(level).bottomtexture].0;
            }
        }
    }
    Fixed(minsize)
}

/// Where a new floor mover of this kind in `sec` is headed.
fn floor_destination(
    level: &crate::p_setup::Level,
    assets: &crate::r_data::Assets,
    sec: SectorRef,
    floortype: FloorKind,
) -> Fixed {
    let height = sec.get(level).floorheight;
    match floortype {
        FloorKind::LowerFloor => find_highest_floor_surrounding(level, sec),
        FloorKind::LowerFloorToLowest | FloorKind::LowerAndChange => {
            find_lowest_floor_surrounding(level, sec)
        }
        FloorKind::TurboLower => {
            let highest = find_highest_floor_surrounding(level, sec);
            if highest != height {
                highest + 8 * FRACUNIT
            } else {
                highest
            }
        }
        FloorKind::RaiseFloor | FloorKind::RaiseFloorCrush => {
            let lowest =
                find_lowest_ceiling_surrounding(level, sec).min(sec.get(level).ceilingheight);
            if floortype == FloorKind::RaiseFloorCrush {
                lowest - 8 * FRACUNIT
            } else {
                lowest
            }
        }
        FloorKind::RaiseFloorTurbo | FloorKind::RaiseFloorToNearest => {
            find_next_highest_floor(level, sec, height.0)
        }
        FloorKind::RaiseFloor24 | FloorKind::RaiseFloor24andChange => height + 24 * FRACUNIT,
        FloorKind::RaiseFloor512 => height + 512 * FRACUNIT,
        FloorKind::RaiseToTexture => height + shortest_lower_texture(level, assets, sec),
        FloorKind::DonutRaise => unreachable!("made by ev_do_donut"),
    }
}

/// A floor that lowers and changes takes its flat and special from the first neighbour
/// already at the height it is headed for.
fn take_neighbour_model(
    thinkers: &mut crate::p_tick::Thinkers,
    level: &mut crate::p_setup::Level,
    found: SectorRef,
    floor: SpecialRef,
) {
    let mover = thinkers.floor_mut(floor);
    mover.texture = found.get(level).floorpic;
    let height = mover.floordestheight;
    for i in 0..found.get(level).linecount {
        if !two_sided(level, found, i) {
            continue;
        }
        // the side of the line that faces away from this sector
        let away = if get_side(level, found, i, 0).get(level).sector == found {
            1
        } else {
            0
        };
        let model = get_sector(level, found, i, away).get(level);
        if model.floorheight == height {
            let (floorpic, special) = (model.floorpic, model.special);
            let mover = thinkers.floor_mut(floor);
            mover.texture = floorpic;
            mover.newspecial = special;
            break;
        }
    }
}

pub fn ev_do_floor(g: &mut Sim, line: LineRef, floortype: FloorKind) -> bool {
    let mut secnum: Option<SectorRef> = None;
    let mut rtn = false;
    loop {
        secnum = find_sector_from_line_tag(g, line, secnum);
        let Some(sec) = secnum else {
            break;
        };
        if !sec.get(&g.world.level).specialdata.is_none() {
            continue;
        }
        rtn = true;
        let floor: SpecialRef = add_special::<FloorMover>(g);
        sec.get_mut(&mut g.world.level).specialdata = floor;

        let direction = match floortype {
            FloorKind::LowerFloor
            | FloorKind::LowerFloorToLowest
            | FloorKind::TurboLower
            | FloorKind::LowerAndChange => Direction::Down,
            _ => Direction::Up,
        };
        let speed = match floortype {
            FloorKind::TurboLower | FloorKind::RaiseFloorTurbo => FLOORSPEED * 4,
            _ => FLOORSPEED,
        };
        let destination = floor_destination(&g.world.level, g.assets, sec, floortype);
        let mover = g.world.thinkers.floor_mut(floor);
        mover.type_0 = floortype;
        mover.crush = floortype == FloorKind::RaiseFloorCrush;
        mover.direction = direction;
        mover.sector = sec;
        mover.speed = Fixed(speed);
        mover.floordestheight = destination;

        if floortype == FloorKind::RaiseFloor24andChange {
            let front = line.get(&g.world.level).frontsector.get(&g.world.level);
            let (floorpic, special) = (front.floorpic, front.special);
            let sector = sec.get_mut(&mut g.world.level);
            sector.floorpic = floorpic;
            sector.special = special;
        } else if floortype == FloorKind::LowerAndChange {
            take_neighbour_model(&mut g.world.thinkers, &mut g.world.level, sec, floor);
        }
    }
    rtn
}
pub fn ev_build_stairs(g: &mut Sim, line: LineRef, type_0: Stair) -> bool {
    let mut secnum: Option<SectorRef> = None;
    let mut rtn = false;
    loop {
        let speed: Fixed;
        let stairsize: Fixed;
        secnum = find_sector_from_line_tag(g, line, secnum);
        let Some(mut found) = secnum else {
            break;
        };
        let mut sec: SectorRef = found;
        if !sec.get(&g.world.level).specialdata.is_none() {
            continue;
        }
        rtn = true;
        let mut floor: SpecialRef = add_special::<FloorMover>(g);
        sec.get_mut(&mut g.world.level).specialdata = floor;
        g.world.thinkers.floor_mut(floor).direction = Direction::Up;
        g.world.thinkers.floor_mut(floor).sector = sec;
        match type_0 {
            Stair::Build8 => {
                speed = Fixed(FLOORSPEED / 4);
                stairsize = 8 * FRACUNIT;
            }
            Stair::Turbo16 => {
                speed = Fixed(FLOORSPEED * 4);
                stairsize = 16 * FRACUNIT;
            }
        }
        g.world.thinkers.floor_mut(floor).speed = speed;
        let mut height: Fixed = sec.get(&g.world.level).floorheight + stairsize;
        g.world.thinkers.floor_mut(floor).floordestheight = Fixed(height.0);
        let texture = sec.get(&g.world.level).floorpic;
        loop {
            let mut ok_0 = false;
            for i in 0..sec.get(&g.world.level).linecount {
                if sec
                    .line(&g.world.level, i)
                    .get(&g.world.level)
                    .flags
                    .intersects(LineFlags::TWOSIDED)
                {
                    let mut tsec: SectorRef =
                        sec.line(&g.world.level, i).get(&g.world.level).frontsector;
                    let mut newsecnum: SectorRef = tsec;
                    if found == newsecnum {
                        tsec = sec.line(&g.world.level, i).get(&g.world.level).backsector;
                        newsecnum = tsec;
                        if tsec.get(&g.world.level).floorpic == texture {
                            height += stairsize;
                            if tsec.get(&g.world.level).specialdata.is_none() {
                                sec = tsec;
                                found = newsecnum;
                                secnum = Some(found);
                                floor = add_special::<FloorMover>(g);
                                sec.get_mut(&mut g.world.level).specialdata = floor;
                                g.world.thinkers.floor_mut(floor).direction = Direction::Up;
                                g.world.thinkers.floor_mut(floor).sector = sec;
                                g.world.thinkers.floor_mut(floor).speed = speed;
                                g.world.thinkers.floor_mut(floor).floordestheight = Fixed(height.0);
                                ok_0 = true;
                                break;
                            }
                        }
                    }
                }
            }
            if !ok_0 {
                break;
            }
        }
    }
    rtn
}
