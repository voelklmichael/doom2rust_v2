//! Floor movers and stair building (C: p_floor.c).
use crate::game::GameState;
use crate::p_map::P_ChangeSector;
use crate::p_spec::{
    getSector, getSide, twoSided, P_FindHighestFloorSurrounding, P_FindLowestCeilingSurrounding,
    P_FindLowestFloorSurrounding, P_FindNextHighestFloor, P_FindSectorFromLineTag,
};
use crate::p_tick::{P_AddSpecial, P_RemoveSpecial};
use crate::s_sound::{S_StartSound, SoundOrigin};
use crate::types::SectorRef;
use crate::types::SideRef;
use crate::types::SpecialRef;
use crate::types::*;
pub fn T_MovePlane(
    g: &mut GameState,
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
                    flag = P_ChangeSector(g, sector, crush);
                    if flag {
                        sector.get_mut(&mut g.world.level).floorheight = lastpos;
                        P_ChangeSector(g, sector, crush);
                    }
                    return pastdest;
                } else {
                    lastpos = sector.get(&g.world.level).floorheight;
                    sector.get_mut(&mut g.world.level).floorheight -= speed;
                    flag = P_ChangeSector(g, sector, crush);
                    if flag {
                        sector.get_mut(&mut g.world.level).floorheight = lastpos;
                        P_ChangeSector(g, sector, crush);
                        return crushed;
                    }
                }
            }
            1 => {
                if sector.get(&g.world.level).floorheight + speed > dest {
                    lastpos = sector.get(&g.world.level).floorheight;
                    sector.get_mut(&mut g.world.level).floorheight = dest;
                    flag = P_ChangeSector(g, sector, crush);
                    if flag {
                        sector.get_mut(&mut g.world.level).floorheight = lastpos;
                        P_ChangeSector(g, sector, crush);
                    }
                    return pastdest;
                } else {
                    lastpos = sector.get(&g.world.level).floorheight;
                    sector.get_mut(&mut g.world.level).floorheight += speed;
                    flag = P_ChangeSector(g, sector, crush);
                    if flag {
                        if crush {
                            return crushed;
                        }
                        sector.get_mut(&mut g.world.level).floorheight = lastpos;
                        P_ChangeSector(g, sector, crush);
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
                    flag = P_ChangeSector(g, sector, crush);
                    if flag {
                        sector.get_mut(&mut g.world.level).ceilingheight = lastpos;
                        P_ChangeSector(g, sector, crush);
                    }
                    return pastdest;
                } else {
                    lastpos = sector.get(&g.world.level).ceilingheight;
                    sector.get_mut(&mut g.world.level).ceilingheight -= speed;
                    flag = P_ChangeSector(g, sector, crush);
                    if flag {
                        if crush {
                            return crushed;
                        }
                        sector.get_mut(&mut g.world.level).ceilingheight = lastpos;
                        P_ChangeSector(g, sector, crush);
                        return crushed;
                    }
                }
            }
            1 => {
                if sector.get(&g.world.level).ceilingheight + speed > dest {
                    lastpos = sector.get(&g.world.level).ceilingheight;
                    sector.get_mut(&mut g.world.level).ceilingheight = dest;
                    flag = P_ChangeSector(g, sector, crush);
                    if flag {
                        sector.get_mut(&mut g.world.level).ceilingheight = lastpos;
                        P_ChangeSector(g, sector, crush);
                    }
                    return pastdest;
                } else {
                    sector.get_mut(&mut g.world.level).ceilingheight += speed;
                    P_ChangeSector(g, sector, crush);
                }
            }
            _ => {}
        },
        _ => {}
    }
    ok
}
pub fn T_MoveFloor(g: &mut GameState, floor: SpecialRef) {
    let res: result_e = T_MovePlane(
        g,
        g.world.thinkers.floor(floor).sector,
        g.world.thinkers.floor(floor).speed,
        g.world.thinkers.floor(floor).floordestheight,
        g.world.thinkers.floor(floor).crush,
        0,
        g.world.thinkers.floor(floor).direction,
    );
    if g.world.thinkers.leveltime & 7 == 0 {
        S_StartSound(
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
                    .special = g.world.thinkers.floor(floor).newspecial as i16;
                (g.world.thinkers.floor(floor).sector)
                    .get_mut(&mut g.world.level)
                    .floorpic = g.world.thinkers.floor(floor).texture;
            }
        } else if g.world.thinkers.floor(floor).direction == -1
            && g.world.thinkers.floor(floor).type_0 == lowerAndChange
        {
            (g.world.thinkers.floor(floor).sector)
                .get_mut(&mut g.world.level)
                .special = g.world.thinkers.floor(floor).newspecial as i16;
            (g.world.thinkers.floor(floor).sector)
                .get_mut(&mut g.world.level)
                .floorpic = g.world.thinkers.floor(floor).texture;
        }
        P_RemoveSpecial(g, floor);
        S_StartSound(
            g,
            SoundOrigin::sector(g.world.thinkers.floor(floor).sector),
            sfx_pstop,
        );
    }
}
pub fn EV_DoFloor(g: &mut GameState, line: LineRef, floortype: floor_e) -> i32 {
    let mut secnum: i32;
    let mut rtn: i32;
    let mut sec: SectorRef;
    let mut floor: SpecialRef;
    secnum = -1;
    rtn = 0;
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
        floor = P_AddSpecial::<floormove_t>(g);
        sec.get_mut(&mut g.world.level).specialdata = floor;
        g.world.thinkers.floor_mut(floor).type_0 = floortype;
        g.world.thinkers.floor_mut(floor).crush = false;

        let current_block_84: u64 = match floortype {
            lowerFloor => {
                g.world.thinkers.floor_mut(floor).direction = -1;
                g.world.thinkers.floor_mut(floor).sector = sec;
                g.world.thinkers.floor_mut(floor).speed = Fixed(FLOORSPEED);
                g.world.thinkers.floor_mut(floor).floordestheight =
                    P_FindHighestFloorSurrounding(g, sec);
                15514718523126015390
            }
            lowerFloorToLowest => {
                g.world.thinkers.floor_mut(floor).direction = -1;
                g.world.thinkers.floor_mut(floor).sector = sec;
                g.world.thinkers.floor_mut(floor).speed = Fixed(FLOORSPEED);
                g.world.thinkers.floor_mut(floor).floordestheight =
                    P_FindLowestFloorSurrounding(g, sec);
                15514718523126015390
            }
            turboLower => {
                g.world.thinkers.floor_mut(floor).direction = -1;
                g.world.thinkers.floor_mut(floor).sector = sec;
                g.world.thinkers.floor_mut(floor).speed = Fixed(FLOORSPEED * 4);
                g.world.thinkers.floor_mut(floor).floordestheight =
                    P_FindHighestFloorSurrounding(g, sec);
                if g.world.thinkers.floor(floor).floordestheight
                    != sec.get(&g.world.level).floorheight
                {
                    g.world.thinkers.floor_mut(floor).floordestheight += 8 * FRACUNIT;
                }
                15514718523126015390
            }
            raiseFloorCrush => {
                g.world.thinkers.floor_mut(floor).crush = true;
                12700462564138604917
            }
            raiseFloor => 12700462564138604917,
            raiseFloorTurbo => {
                g.world.thinkers.floor_mut(floor).direction = 1;
                g.world.thinkers.floor_mut(floor).sector = sec;
                g.world.thinkers.floor_mut(floor).speed = Fixed(FLOORSPEED * 4);
                g.world.thinkers.floor_mut(floor).floordestheight =
                    P_FindNextHighestFloor(g, sec, sec.get(&g.world.level).floorheight.0);
                15514718523126015390
            }
            raiseFloorToNearest => {
                g.world.thinkers.floor_mut(floor).direction = 1;
                g.world.thinkers.floor_mut(floor).sector = sec;
                g.world.thinkers.floor_mut(floor).speed = Fixed(FLOORSPEED);
                g.world.thinkers.floor_mut(floor).floordestheight =
                    P_FindNextHighestFloor(g, sec, sec.get(&g.world.level).floorheight.0);
                15514718523126015390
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
                15514718523126015390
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
                15514718523126015390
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
                15514718523126015390
            }
            raiseToTexture => {
                let mut minsize: i32 = INT_MAX;
                let mut side: SideRef;
                g.world.thinkers.floor_mut(floor).direction = 1;
                g.world.thinkers.floor_mut(floor).sector = sec;
                g.world.thinkers.floor_mut(floor).speed = Fixed(FLOORSPEED);
                for i in 0..sec.get(&g.world.level).linecount {
                    if twoSided(g, secnum, i) != 0 {
                        side = getSide(g, secnum, i, 0);
                        if side.get(&g.world.level).bottomtexture as i32 >= 0
                            && g.assets.textureheight
                                [side.get(&g.world.level).bottomtexture as usize]
                                < Fixed(minsize)
                        {
                            minsize = g.assets.textureheight
                                [side.get(&g.world.level).bottomtexture as usize]
                                .0;
                        }
                        side = getSide(g, secnum, i, 1);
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
                15514718523126015390
            }
            lowerAndChange => {
                g.world.thinkers.floor_mut(floor).direction = -1;
                g.world.thinkers.floor_mut(floor).sector = sec;
                g.world.thinkers.floor_mut(floor).speed = Fixed(FLOORSPEED);
                g.world.thinkers.floor_mut(floor).floordestheight =
                    P_FindLowestFloorSurrounding(g, sec);
                g.world.thinkers.floor_mut(floor).texture = sec.get(&g.world.level).floorpic;
                for i in 0..sec.get(&g.world.level).linecount {
                    if twoSided(g, secnum, i) != 0 {
                        if getSide(g, secnum, i, 0).get(&g.world.level).sector.0 == secnum as i64 {
                            sec = getSector(g, secnum, i, 1);
                            if sec.get(&g.world.level).floorheight
                                == g.world.thinkers.floor(floor).floordestheight
                            {
                                g.world.thinkers.floor_mut(floor).texture =
                                    sec.get(&g.world.level).floorpic;
                                g.world.thinkers.floor_mut(floor).newspecial =
                                    sec.get(&g.world.level).special as i32;
                                break;
                            }
                        } else {
                            sec = getSector(g, secnum, i, 0);
                            if sec.get(&g.world.level).floorheight
                                == g.world.thinkers.floor(floor).floordestheight
                            {
                                g.world.thinkers.floor_mut(floor).texture =
                                    sec.get(&g.world.level).floorpic;
                                g.world.thinkers.floor_mut(floor).newspecial =
                                    sec.get(&g.world.level).special as i32;
                                break;
                            }
                        }
                    }
                }
                15514718523126015390
            }
            _ => 15514718523126015390,
        };
        if current_block_84 == 12700462564138604917 {
            g.world.thinkers.floor_mut(floor).direction = 1;
            g.world.thinkers.floor_mut(floor).sector = sec;
            g.world.thinkers.floor_mut(floor).speed = Fixed(FLOORSPEED);
            g.world.thinkers.floor_mut(floor).floordestheight =
                P_FindLowestCeilingSurrounding(g, sec);
            if g.world.thinkers.floor(floor).floordestheight > sec.get(&g.world.level).ceilingheight
            {
                g.world.thinkers.floor_mut(floor).floordestheight =
                    sec.get(&g.world.level).ceilingheight;
            }
            g.world.thinkers.floor_mut(floor).floordestheight -=
                8 * FRACUNIT * (floortype == raiseFloorCrush) as i32;
        }
    }
    rtn
}
pub fn EV_BuildStairs(g: &mut GameState, line: LineRef, type_0: stair_e) -> i32 {
    let mut secnum: i32;
    let mut height: Fixed;
    let mut newsecnum: i32;
    let mut texture: i32;
    let mut ok_0: i32;
    let mut rtn: i32;
    let mut sec: SectorRef;
    let mut tsec: SectorRef;
    let mut floor: SpecialRef;
    let mut stairsize: Fixed;
    let mut speed: Fixed;
    secnum = -1;
    rtn = 0;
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
        floor = P_AddSpecial::<floormove_t>(g);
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
        height = sec.get(&g.world.level).floorheight + stairsize;
        g.world.thinkers.floor_mut(floor).floordestheight = Fixed(height.0);
        texture = sec.get(&g.world.level).floorpic as i32;
        loop {
            ok_0 = 0;
            for i in 0..sec.get(&g.world.level).linecount {
                if sec
                    .line(&g.world.level, (i) as usize)
                    .get(&g.world.level)
                    .flags as i32
                    & ML_TWOSIDED
                    != 0
                {
                    tsec = sec
                        .line(&g.world.level, (i) as usize)
                        .get(&g.world.level)
                        .frontsector;
                    newsecnum = tsec.0 as i32;
                    if secnum == newsecnum {
                        tsec = sec
                            .line(&g.world.level, (i) as usize)
                            .get(&g.world.level)
                            .backsector;
                        newsecnum = tsec.0 as i32;
                        if tsec.get(&g.world.level).floorpic as i32 == texture {
                            height += stairsize;
                            if tsec.get(&g.world.level).specialdata.is_none() {
                                sec = tsec;
                                secnum = newsecnum;
                                floor = P_AddSpecial::<floormove_t>(g);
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
