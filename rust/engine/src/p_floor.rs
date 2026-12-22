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
                if sector.get(&g.p_setup).floorheight - speed < dest {
                    lastpos = sector.get(&g.p_setup).floorheight;
                    sector.get_mut(&mut g.p_setup).floorheight = dest;
                    flag = P_ChangeSector(g, sector, crush);
                    if flag {
                        sector.get_mut(&mut g.p_setup).floorheight = lastpos;
                        P_ChangeSector(g, sector, crush);
                    }
                    return pastdest;
                } else {
                    lastpos = sector.get(&g.p_setup).floorheight;
                    sector.get_mut(&mut g.p_setup).floorheight -= speed;
                    flag = P_ChangeSector(g, sector, crush);
                    if flag {
                        sector.get_mut(&mut g.p_setup).floorheight = lastpos;
                        P_ChangeSector(g, sector, crush);
                        return crushed;
                    }
                }
            }
            1 => {
                if sector.get(&g.p_setup).floorheight + speed > dest {
                    lastpos = sector.get(&g.p_setup).floorheight;
                    sector.get_mut(&mut g.p_setup).floorheight = dest;
                    flag = P_ChangeSector(g, sector, crush);
                    if flag {
                        sector.get_mut(&mut g.p_setup).floorheight = lastpos;
                        P_ChangeSector(g, sector, crush);
                    }
                    return pastdest;
                } else {
                    lastpos = sector.get(&g.p_setup).floorheight;
                    sector.get_mut(&mut g.p_setup).floorheight += speed;
                    flag = P_ChangeSector(g, sector, crush);
                    if flag {
                        if crush {
                            return crushed;
                        }
                        sector.get_mut(&mut g.p_setup).floorheight = lastpos;
                        P_ChangeSector(g, sector, crush);
                        return crushed;
                    }
                }
            }
            _ => {}
        },
        1 => match direction {
            -1 => {
                if sector.get(&g.p_setup).ceilingheight - speed < dest {
                    lastpos = sector.get(&g.p_setup).ceilingheight;
                    sector.get_mut(&mut g.p_setup).ceilingheight = dest;
                    flag = P_ChangeSector(g, sector, crush);
                    if flag {
                        sector.get_mut(&mut g.p_setup).ceilingheight = lastpos;
                        P_ChangeSector(g, sector, crush);
                    }
                    return pastdest;
                } else {
                    lastpos = sector.get(&g.p_setup).ceilingheight;
                    sector.get_mut(&mut g.p_setup).ceilingheight -= speed;
                    flag = P_ChangeSector(g, sector, crush);
                    if flag {
                        if crush {
                            return crushed;
                        }
                        sector.get_mut(&mut g.p_setup).ceilingheight = lastpos;
                        P_ChangeSector(g, sector, crush);
                        return crushed;
                    }
                }
            }
            1 => {
                if sector.get(&g.p_setup).ceilingheight + speed > dest {
                    lastpos = sector.get(&g.p_setup).ceilingheight;
                    sector.get_mut(&mut g.p_setup).ceilingheight = dest;
                    flag = P_ChangeSector(g, sector, crush);
                    if flag {
                        sector.get_mut(&mut g.p_setup).ceilingheight = lastpos;
                        P_ChangeSector(g, sector, crush);
                    }
                    return pastdest;
                } else {
                    sector.get_mut(&mut g.p_setup).ceilingheight += speed;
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
        g.p_tick.floor(floor).sector,
        g.p_tick.floor(floor).speed,
        g.p_tick.floor(floor).floordestheight,
        g.p_tick.floor(floor).crush,
        0,
        g.p_tick.floor(floor).direction,
    );
    if g.p_tick.leveltime & 7 == 0 {
        S_StartSound(
            g,
            SoundOrigin::sector(g.p_tick.floor(floor).sector),
            sfx_stnmov as i32,
        );
    }
    if res == pastdest {
        (g.p_tick.floor(floor).sector)
            .get_mut(&mut g.p_setup)
            .specialdata = SpecialRef::NONE;
        if g.p_tick.floor(floor).direction == 1 {
            if g.p_tick.floor(floor).type_0 == donutRaise {
                (g.p_tick.floor(floor).sector)
                    .get_mut(&mut g.p_setup)
                    .special = g.p_tick.floor(floor).newspecial as i16;
                (g.p_tick.floor(floor).sector)
                    .get_mut(&mut g.p_setup)
                    .floorpic = g.p_tick.floor(floor).texture;
            }
        } else if g.p_tick.floor(floor).direction == -1
            && g.p_tick.floor(floor).type_0 == lowerAndChange
        {
            (g.p_tick.floor(floor).sector)
                .get_mut(&mut g.p_setup)
                .special = g.p_tick.floor(floor).newspecial as i16;
            (g.p_tick.floor(floor).sector)
                .get_mut(&mut g.p_setup)
                .floorpic = g.p_tick.floor(floor).texture;
        }
        P_RemoveSpecial(g, floor);
        S_StartSound(
            g,
            SoundOrigin::sector(g.p_tick.floor(floor).sector),
            sfx_pstop as i32,
        );
    }
}
pub fn EV_DoFloor(g: &mut GameState, line: LineRef, floortype: floor_e) -> i32 {
    let mut secnum: i32;
    let mut rtn: i32;
    let mut i: i32;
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
        if !sec.get(&g.p_setup).specialdata.is_none() {
            continue;
        }
        rtn = 1;
        floor = P_AddSpecial::<floormove_t>(g, PU_LEVSPEC as i32);
        sec.get_mut(&mut g.p_setup).specialdata = floor;
        g.p_tick.floor_mut(floor).type_0 = floortype;
        g.p_tick.floor_mut(floor).crush = false;

        let current_block_84: u64 = match floortype {
            lowerFloor => {
                g.p_tick.floor_mut(floor).direction = -1;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = Fixed(FLOORSPEED);
                g.p_tick.floor_mut(floor).floordestheight = P_FindHighestFloorSurrounding(g, sec);
                15514718523126015390
            }
            lowerFloorToLowest => {
                g.p_tick.floor_mut(floor).direction = -1;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = Fixed(FLOORSPEED);
                g.p_tick.floor_mut(floor).floordestheight = P_FindLowestFloorSurrounding(g, sec);
                15514718523126015390
            }
            turboLower => {
                g.p_tick.floor_mut(floor).direction = -1;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = Fixed(FLOORSPEED * 4);
                g.p_tick.floor_mut(floor).floordestheight = P_FindHighestFloorSurrounding(g, sec);
                if g.p_tick.floor(floor).floordestheight != sec.get(&g.p_setup).floorheight {
                    g.p_tick.floor_mut(floor).floordestheight += 8 * FRACUNIT;
                }
                15514718523126015390
            }
            raiseFloorCrush => {
                g.p_tick.floor_mut(floor).crush = true;
                12700462564138604917
            }
            raiseFloor => 12700462564138604917,
            raiseFloorTurbo => {
                g.p_tick.floor_mut(floor).direction = 1;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = Fixed(FLOORSPEED * 4);
                g.p_tick.floor_mut(floor).floordestheight =
                    P_FindNextHighestFloor(g, sec, sec.get(&g.p_setup).floorheight.0);
                15514718523126015390
            }
            raiseFloorToNearest => {
                g.p_tick.floor_mut(floor).direction = 1;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = Fixed(FLOORSPEED);
                g.p_tick.floor_mut(floor).floordestheight =
                    P_FindNextHighestFloor(g, sec, sec.get(&g.p_setup).floorheight.0);
                15514718523126015390
            }
            raiseFloor24 => {
                g.p_tick.floor_mut(floor).direction = 1;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = Fixed(FLOORSPEED);
                g.p_tick.floor_mut(floor).floordestheight =
                    (g.p_tick.floor(floor).sector).get(&g.p_setup).floorheight + 24 * FRACUNIT;
                15514718523126015390
            }
            raiseFloor512 => {
                g.p_tick.floor_mut(floor).direction = 1;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = Fixed(FLOORSPEED);
                g.p_tick.floor_mut(floor).floordestheight =
                    (g.p_tick.floor(floor).sector).get(&g.p_setup).floorheight + 512 * FRACUNIT;
                15514718523126015390
            }
            raiseFloor24AndChange => {
                g.p_tick.floor_mut(floor).direction = 1;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = Fixed(FLOORSPEED);
                g.p_tick.floor_mut(floor).floordestheight =
                    (g.p_tick.floor(floor).sector).get(&g.p_setup).floorheight + 24 * FRACUNIT;
                sec.get_mut(&mut g.p_setup).floorpic =
                    (line.get(&g.p_setup).frontsector).get(&g.p_setup).floorpic;
                sec.get_mut(&mut g.p_setup).special =
                    (line.get(&g.p_setup).frontsector).get(&g.p_setup).special;
                15514718523126015390
            }
            raiseToTexture => {
                let mut minsize: i32 = INT_MAX;
                let mut side: SideRef;
                g.p_tick.floor_mut(floor).direction = 1;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = Fixed(FLOORSPEED);
                i = 0;
                while i < sec.get(&g.p_setup).linecount {
                    if twoSided(g, secnum, i) != 0 {
                        side = getSide(g, secnum, i, 0);
                        if side.get(&g.p_setup).bottomtexture as i32 >= 0
                            && g.r_data.textureheight[side.get(&g.p_setup).bottomtexture as usize]
                                < Fixed(minsize)
                        {
                            minsize = g.r_data.textureheight
                                [side.get(&g.p_setup).bottomtexture as usize]
                                .0;
                        }
                        side = getSide(g, secnum, i, 1);
                        if side.get(&g.p_setup).bottomtexture as i32 >= 0
                            && g.r_data.textureheight[side.get(&g.p_setup).bottomtexture as usize]
                                < Fixed(minsize)
                        {
                            minsize = g.r_data.textureheight
                                [side.get(&g.p_setup).bottomtexture as usize]
                                .0;
                        }
                    }
                    i += 1;
                }
                g.p_tick.floor_mut(floor).floordestheight =
                    (g.p_tick.floor(floor).sector).get(&g.p_setup).floorheight + Fixed(minsize);
                15514718523126015390
            }
            lowerAndChange => {
                g.p_tick.floor_mut(floor).direction = -1;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = Fixed(FLOORSPEED);
                g.p_tick.floor_mut(floor).floordestheight = P_FindLowestFloorSurrounding(g, sec);
                g.p_tick.floor_mut(floor).texture = sec.get(&g.p_setup).floorpic;
                i = 0;
                while i < sec.get(&g.p_setup).linecount {
                    if twoSided(g, secnum, i) != 0 {
                        if getSide(g, secnum, i, 0).get(&g.p_setup).sector.0 == secnum as i64 {
                            sec = getSector(g, secnum, i, 1);
                            if sec.get(&g.p_setup).floorheight
                                == g.p_tick.floor(floor).floordestheight
                            {
                                g.p_tick.floor_mut(floor).texture = sec.get(&g.p_setup).floorpic;
                                g.p_tick.floor_mut(floor).newspecial =
                                    sec.get(&g.p_setup).special as i32;
                                break;
                            }
                        } else {
                            sec = getSector(g, secnum, i, 0);
                            if sec.get(&g.p_setup).floorheight
                                == g.p_tick.floor(floor).floordestheight
                            {
                                g.p_tick.floor_mut(floor).texture = sec.get(&g.p_setup).floorpic;
                                g.p_tick.floor_mut(floor).newspecial =
                                    sec.get(&g.p_setup).special as i32;
                                break;
                            }
                        }
                    }
                    i += 1;
                }
                15514718523126015390
            }
            _ => 15514718523126015390,
        };
        if current_block_84 == 12700462564138604917 {
            g.p_tick.floor_mut(floor).direction = 1;
            g.p_tick.floor_mut(floor).sector = sec;
            g.p_tick.floor_mut(floor).speed = Fixed(FLOORSPEED);
            g.p_tick.floor_mut(floor).floordestheight = P_FindLowestCeilingSurrounding(g, sec);
            if g.p_tick.floor(floor).floordestheight > sec.get(&g.p_setup).ceilingheight {
                g.p_tick.floor_mut(floor).floordestheight = sec.get(&g.p_setup).ceilingheight;
            }
            g.p_tick.floor_mut(floor).floordestheight -=
                8 * FRACUNIT * (floortype == raiseFloorCrush) as i32;
        }
    }
    rtn
}
pub fn EV_BuildStairs(g: &mut GameState, line: LineRef, type_0: stair_e) -> i32 {
    let mut secnum: i32;
    let mut height: Fixed;
    let mut i: i32;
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
        if !sec.get(&g.p_setup).specialdata.is_none() {
            continue;
        }
        rtn = 1;
        floor = P_AddSpecial::<floormove_t>(g, PU_LEVSPEC as i32);
        sec.get_mut(&mut g.p_setup).specialdata = floor;
        g.p_tick.floor_mut(floor).direction = 1;
        g.p_tick.floor_mut(floor).sector = sec;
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
        g.p_tick.floor_mut(floor).speed = speed;
        height = sec.get(&g.p_setup).floorheight + stairsize;
        g.p_tick.floor_mut(floor).floordestheight = Fixed(height.0);
        texture = sec.get(&g.p_setup).floorpic as i32;
        loop {
            ok_0 = 0;
            i = 0;
            while i < sec.get(&g.p_setup).linecount {
                if sec.line(&g.p_setup, (i) as usize).get(&g.p_setup).flags as i32 & ML_TWOSIDED
                    != 0
                {
                    tsec = sec
                        .line(&g.p_setup, (i) as usize)
                        .get(&g.p_setup)
                        .frontsector;
                    newsecnum = tsec.0 as i32;
                    if secnum == newsecnum {
                        tsec = sec
                            .line(&g.p_setup, (i) as usize)
                            .get(&g.p_setup)
                            .backsector;
                        newsecnum = tsec.0 as i32;
                        if tsec.get(&g.p_setup).floorpic as i32 == texture {
                            height += stairsize;
                            if tsec.get(&g.p_setup).specialdata.is_none() {
                                sec = tsec;
                                secnum = newsecnum;
                                floor = P_AddSpecial::<floormove_t>(g, PU_LEVSPEC as i32);
                                sec.get_mut(&mut g.p_setup).specialdata = floor;
                                g.p_tick.floor_mut(floor).direction = 1;
                                g.p_tick.floor_mut(floor).sector = sec;
                                g.p_tick.floor_mut(floor).speed = speed;
                                g.p_tick.floor_mut(floor).floordestheight = Fixed(height.0);
                                ok_0 = 1;
                                break;
                            }
                        }
                    }
                }
                i += 1;
            }
            if ok_0 == 0 {
                break;
            }
        }
    }
    rtn
}
