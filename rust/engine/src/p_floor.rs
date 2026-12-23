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
    floorOrCeiling: i32,
    direction: i32,
) -> result_e {
    let flag: bool;
    let lastpos: Fixed;
    match floorOrCeiling {
        0 => match direction {
            -1 => {
                if sector.get(&g.world.level).floorheight - speed < dest {
                    lastpos = sector.get(&g.world.level).floorheight;
                    sector.get_mut(&mut g.world.level).floorheight = dest;
                    flag = p_change_sector(g, sector, crush);
                    if flag {
                        sector.get_mut(&mut g.world.level).floorheight = lastpos;
                        p_change_sector(g, sector, crush);
                    }
                    return pastdest;
                } else {
                    lastpos = sector.get(&g.world.level).floorheight;
                    sector.get_mut(&mut g.world.level).floorheight -= speed;
                    flag = p_change_sector(g, sector, crush);
                    if flag {
                        sector.get_mut(&mut g.world.level).floorheight = lastpos;
                        p_change_sector(g, sector, crush);
                        return crushed;
                    }
                }
            }
            1 => {
                if sector.get(&g.world.level).floorheight + speed > dest {
                    lastpos = sector.get(&g.world.level).floorheight;
                    sector.get_mut(&mut g.world.level).floorheight = dest;
                    flag = p_change_sector(g, sector, crush);
                    if flag {
                        sector.get_mut(&mut g.world.level).floorheight = lastpos;
                        p_change_sector(g, sector, crush);
                    }
                    return pastdest;
                } else {
                    lastpos = sector.get(&g.world.level).floorheight;
                    sector.get_mut(&mut g.world.level).floorheight += speed;
                    flag = p_change_sector(g, sector, crush);
                    if flag {
                        if crush {
                            return crushed;
                        }
                        sector.get_mut(&mut g.world.level).floorheight = lastpos;
                        p_change_sector(g, sector, crush);
                        return crushed;
                    }
                }
            }
            _ => {}
        },
        1 => match direction {
            -1 => {
                if sector.get(&g.world.level).ceilingheight - speed < dest {
                    lastpos = sector.get(&g.world.level).ceilingheight;
                    sector.get_mut(&mut g.world.level).ceilingheight = dest;
                    flag = p_change_sector(g, sector, crush);
                    if flag {
                        sector.get_mut(&mut g.world.level).ceilingheight = lastpos;
                        p_change_sector(g, sector, crush);
                    }
                    return pastdest;
                } else {
                    lastpos = sector.get(&g.world.level).ceilingheight;
                    sector.get_mut(&mut g.world.level).ceilingheight -= speed;
                    flag = p_change_sector(g, sector, crush);
                    if flag {
                        if crush {
                            return crushed;
                        }
                        sector.get_mut(&mut g.world.level).ceilingheight = lastpos;
                        p_change_sector(g, sector, crush);
                        return crushed;
                    }
                }
            }
            1 => {
                if sector.get(&g.world.level).ceilingheight + speed > dest {
                    lastpos = sector.get(&g.world.level).ceilingheight;
                    sector.get_mut(&mut g.world.level).ceilingheight = dest;
                    flag = p_change_sector(g, sector, crush);
                    if flag {
                        sector.get_mut(&mut g.world.level).ceilingheight = lastpos;
                        p_change_sector(g, sector, crush);
                    }
                    return pastdest;
                } else {
                    sector.get_mut(&mut g.world.level).ceilingheight += speed;
                    p_change_sector(g, sector, crush);
                }
            }
            _ => {}
        },
        _ => {}
    }
    ok
}
pub fn think_move_floor(g: &mut Sim, floor: SpecialRef) {
    let res: result_e = think_move_plane(
        g,
        g.world.thinkers.floor(floor).sector,
        g.world.thinkers.floor(floor).speed,
        g.world.thinkers.floor(floor).floordestheight,
        g.world.thinkers.floor(floor).crush,
        0,
        g.world.thinkers.floor(floor).direction,
    );
    if g.world.thinkers.leveltime & 7 == 0 {
        s_start_sound(
            g,
            SoundOrigin::sector(g.world.thinkers.floor(floor).sector),
            sfx_stnmov,
        );
    }
    if res == pastdest {
        (g.world.thinkers.floor(floor).sector)
            .get_mut(&mut g.world.level)
            .specialdata = SpecialRef::NONE;
        if g.world.thinkers.floor(floor).direction == 1 {
            if g.world.thinkers.floor(floor).type_0 == donutRaise {
                (g.world.thinkers.floor(floor).sector)
                    .get_mut(&mut g.world.level)
                    .special = g.world.thinkers.floor(floor).newspecial;
                (g.world.thinkers.floor(floor).sector)
                    .get_mut(&mut g.world.level)
                    .floorpic = g.world.thinkers.floor(floor).texture;
            }
        } else if g.world.thinkers.floor(floor).direction == -1
            && g.world.thinkers.floor(floor).type_0 == lowerAndChange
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
            sfx_pstop,
        );
    }
}
pub fn ev_do_floor(g: &mut Sim, line: LineRef, floortype: floor_e) -> i32 {
    let mut secnum: Option<SectorRef> = None;
    let mut rtn: i32 = 0;
    loop {
        secnum = find_sector_from_line_tag(g, line, secnum);
        let Some(found) = secnum else {
            break;
        };
        let mut sec: SectorRef = found;
        if !sec.get(&g.world.level).specialdata.is_none() {
            continue;
        }
        rtn = 1;
        let floor: SpecialRef = add_special::<floormove_t>(g);
        sec.get_mut(&mut g.world.level).specialdata = floor;
        g.world.thinkers.floor_mut(floor).type_0 = floortype;
        g.world.thinkers.floor_mut(floor).crush = false;

        match floortype {
            lowerFloor => {
                g.world.thinkers.floor_mut(floor).direction = -1;
                g.world.thinkers.floor_mut(floor).sector = sec;
                g.world.thinkers.floor_mut(floor).speed = Fixed(FLOORSPEED);
                g.world.thinkers.floor_mut(floor).floordestheight =
                    find_highest_floor_surrounding(g, sec);
            }
            lowerFloorToLowest => {
                g.world.thinkers.floor_mut(floor).direction = -1;
                g.world.thinkers.floor_mut(floor).sector = sec;
                g.world.thinkers.floor_mut(floor).speed = Fixed(FLOORSPEED);
                g.world.thinkers.floor_mut(floor).floordestheight =
                    find_lowest_floor_surrounding(g, sec);
            }
            turboLower => {
                g.world.thinkers.floor_mut(floor).direction = -1;
                g.world.thinkers.floor_mut(floor).sector = sec;
                g.world.thinkers.floor_mut(floor).speed = Fixed(FLOORSPEED * 4);
                g.world.thinkers.floor_mut(floor).floordestheight =
                    find_highest_floor_surrounding(g, sec);
                if g.world.thinkers.floor(floor).floordestheight
                    != sec.get(&g.world.level).floorheight
                {
                    g.world.thinkers.floor_mut(floor).floordestheight += 8 * FRACUNIT;
                }
            }
            raiseFloorCrush | raiseFloor => {
                if floortype == raiseFloorCrush {
                    g.world.thinkers.floor_mut(floor).crush = true;
                }
                g.world.thinkers.floor_mut(floor).direction = 1;
                g.world.thinkers.floor_mut(floor).sector = sec;
                g.world.thinkers.floor_mut(floor).speed = Fixed(FLOORSPEED);
                g.world.thinkers.floor_mut(floor).floordestheight =
                    find_lowest_ceiling_surrounding(g, sec);
                if g.world.thinkers.floor(floor).floordestheight
                    > sec.get(&g.world.level).ceilingheight
                {
                    g.world.thinkers.floor_mut(floor).floordestheight =
                        sec.get(&g.world.level).ceilingheight;
                }
                g.world.thinkers.floor_mut(floor).floordestheight -=
                    8 * FRACUNIT * (floortype == raiseFloorCrush) as i32;
            }
            raiseFloorTurbo => {
                g.world.thinkers.floor_mut(floor).direction = 1;
                g.world.thinkers.floor_mut(floor).sector = sec;
                g.world.thinkers.floor_mut(floor).speed = Fixed(FLOORSPEED * 4);
                g.world.thinkers.floor_mut(floor).floordestheight =
                    find_next_highest_floor(g, sec, sec.get(&g.world.level).floorheight.0);
            }
            raiseFloorToNearest => {
                g.world.thinkers.floor_mut(floor).direction = 1;
                g.world.thinkers.floor_mut(floor).sector = sec;
                g.world.thinkers.floor_mut(floor).speed = Fixed(FLOORSPEED);
                g.world.thinkers.floor_mut(floor).floordestheight =
                    find_next_highest_floor(g, sec, sec.get(&g.world.level).floorheight.0);
            }
            raiseFloor24 => {
                g.world.thinkers.floor_mut(floor).direction = 1;
                g.world.thinkers.floor_mut(floor).sector = sec;
                g.world.thinkers.floor_mut(floor).speed = Fixed(FLOORSPEED);
                g.world.thinkers.floor_mut(floor).floordestheight =
                    (g.world.thinkers.floor(floor).sector)
                        .get(&g.world.level)
                        .floorheight
                        + 24 * FRACUNIT;
            }
            raiseFloor512 => {
                g.world.thinkers.floor_mut(floor).direction = 1;
                g.world.thinkers.floor_mut(floor).sector = sec;
                g.world.thinkers.floor_mut(floor).speed = Fixed(FLOORSPEED);
                g.world.thinkers.floor_mut(floor).floordestheight =
                    (g.world.thinkers.floor(floor).sector)
                        .get(&g.world.level)
                        .floorheight
                        + 512 * FRACUNIT;
            }
            raiseFloor24AndChange => {
                g.world.thinkers.floor_mut(floor).direction = 1;
                g.world.thinkers.floor_mut(floor).sector = sec;
                g.world.thinkers.floor_mut(floor).speed = Fixed(FLOORSPEED);
                g.world.thinkers.floor_mut(floor).floordestheight =
                    (g.world.thinkers.floor(floor).sector)
                        .get(&g.world.level)
                        .floorheight
                        + 24 * FRACUNIT;
                sec.get_mut(&mut g.world.level).floorpic = (line.get(&g.world.level).frontsector)
                    .get(&g.world.level)
                    .floorpic;
                sec.get_mut(&mut g.world.level).special = (line.get(&g.world.level).frontsector)
                    .get(&g.world.level)
                    .special;
            }
            raiseToTexture => {
                let mut minsize: i32 = INT_MAX;
                g.world.thinkers.floor_mut(floor).direction = 1;
                g.world.thinkers.floor_mut(floor).sector = sec;
                g.world.thinkers.floor_mut(floor).speed = Fixed(FLOORSPEED);
                for i in 0..sec.get(&g.world.level).linecount {
                    if two_sided(g, found, i) != 0 {
                        let mut side: SideRef = get_side(g, found, i, 0);
                        if side.get(&g.world.level).bottomtexture as i32 >= 0
                            && g.assets.textureheight
                                [side.get(&g.world.level).bottomtexture as usize]
                                < Fixed(minsize)
                        {
                            minsize = g.assets.textureheight
                                [side.get(&g.world.level).bottomtexture as usize]
                                .0;
                        }
                        side = get_side(g, found, i, 1);
                        if side.get(&g.world.level).bottomtexture as i32 >= 0
                            && g.assets.textureheight
                                [side.get(&g.world.level).bottomtexture as usize]
                                < Fixed(minsize)
                        {
                            minsize = g.assets.textureheight
                                [side.get(&g.world.level).bottomtexture as usize]
                                .0;
                        }
                    }
                }
                g.world.thinkers.floor_mut(floor).floordestheight =
                    (g.world.thinkers.floor(floor).sector)
                        .get(&g.world.level)
                        .floorheight
                        + Fixed(minsize);
            }
            lowerAndChange => {
                g.world.thinkers.floor_mut(floor).direction = -1;
                g.world.thinkers.floor_mut(floor).sector = sec;
                g.world.thinkers.floor_mut(floor).speed = Fixed(FLOORSPEED);
                g.world.thinkers.floor_mut(floor).floordestheight =
                    find_lowest_floor_surrounding(g, sec);
                g.world.thinkers.floor_mut(floor).texture = sec.get(&g.world.level).floorpic;
                for i in 0..sec.get(&g.world.level).linecount {
                    if two_sided(g, found, i) != 0 {
                        if get_side(g, found, i, 0).get(&g.world.level).sector == found {
                            sec = get_sector(g, found, i, 1);
                            if sec.get(&g.world.level).floorheight
                                == g.world.thinkers.floor(floor).floordestheight
                            {
                                g.world.thinkers.floor_mut(floor).texture =
                                    sec.get(&g.world.level).floorpic;
                                g.world.thinkers.floor_mut(floor).newspecial =
                                    sec.get(&g.world.level).special;
                                break;
                            }
                        } else {
                            sec = get_sector(g, found, i, 0);
                            if sec.get(&g.world.level).floorheight
                                == g.world.thinkers.floor(floor).floordestheight
                            {
                                g.world.thinkers.floor_mut(floor).texture =
                                    sec.get(&g.world.level).floorpic;
                                g.world.thinkers.floor_mut(floor).newspecial =
                                    sec.get(&g.world.level).special;
                                break;
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    rtn
}
pub fn ev_build_stairs(g: &mut Sim, line: LineRef, type_0: stair_e) -> i32 {
    let mut secnum: Option<SectorRef> = None;
    let mut rtn: i32 = 0;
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
        rtn = 1;
        let mut floor: SpecialRef = add_special::<floormove_t>(g);
        sec.get_mut(&mut g.world.level).specialdata = floor;
        g.world.thinkers.floor_mut(floor).direction = 1;
        g.world.thinkers.floor_mut(floor).sector = sec;
        match type_0 {
            build8 => {
                speed = Fixed(FLOORSPEED / 4);
                stairsize = 8 * FRACUNIT;
            }
            turbo16 => {
                speed = Fixed(FLOORSPEED * 4);
                stairsize = 16 * FRACUNIT;
            }
        }
        g.world.thinkers.floor_mut(floor).speed = speed;
        let mut height: Fixed = sec.get(&g.world.level).floorheight + stairsize;
        g.world.thinkers.floor_mut(floor).floordestheight = Fixed(height.0);
        let texture: i32 = sec.get(&g.world.level).floorpic;
        loop {
            let mut ok_0: i32 = 0;
            for i in 0..sec.get(&g.world.level).linecount {
                if sec.line(&g.world.level, i).get(&g.world.level).flags & ML_TWOSIDED != 0 {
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
                                floor = add_special::<floormove_t>(g);
                                sec.get_mut(&mut g.world.level).specialdata = floor;
                                g.world.thinkers.floor_mut(floor).direction = 1;
                                g.world.thinkers.floor_mut(floor).sector = sec;
                                g.world.thinkers.floor_mut(floor).speed = speed;
                                g.world.thinkers.floor_mut(floor).floordestheight = Fixed(height.0);
                                ok_0 = 1;
                                break;
                            }
                        }
                    }
                }
            }
            if ok_0 == 0 {
                break;
            }
        }
    }
    rtn
}
