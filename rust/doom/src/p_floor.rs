#![forbid(unsafe_code)]
use crate::types::SideRef;
use crate::types::SectorRef;
use crate::types::SpecialRef;
use crate::types::*;
use crate::src::p_map::{P_ChangeSector};
use crate::src::p_spec::{P_FindHighestFloorSurrounding, P_FindLowestCeilingSurrounding, P_FindLowestFloorSurrounding, P_FindNextHighestFloor, P_FindSectorFromLineTag, getSector, getSide, twoSided};
use crate::src::p_tick::{P_AddSpecial, P_RemoveSpecial};
use crate::src::s_sound::{SoundOrigin, S_StartSound};
use crate::src::game::{GameState};
pub fn T_MovePlane(g: &mut GameState, 
    sector: SectorRef,
    speed: fixed_t,
    dest: fixed_t,
    crush: boolean,
    floorOrCeiling: i32,
    direction: i32,
) -> result_e {
    let mut flag: boolean = 0;
    let mut lastpos: fixed_t = 0;
    match floorOrCeiling {
        0 => match direction {
            -1 => {
                if sector.get(&g.p_setup).floorheight - speed < dest {
                    lastpos = sector.get(&g.p_setup).floorheight;
                    sector.get_mut(&mut g.p_setup).floorheight = dest;
                    flag = P_ChangeSector(g, sector, crush);
                    if flag == true_0 as boolean {
                        sector.get_mut(&mut g.p_setup).floorheight = lastpos;
                        P_ChangeSector(g, sector, crush);
                    }
                    return pastdest;
                } else {
                    lastpos = sector.get(&g.p_setup).floorheight;
                    sector.get_mut(&mut g.p_setup).floorheight -= speed;
                    flag = P_ChangeSector(g, sector, crush);
                    if flag == true_0 as boolean {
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
                    if flag == true_0 as boolean {
                        sector.get_mut(&mut g.p_setup).floorheight = lastpos;
                        P_ChangeSector(g, sector, crush);
                    }
                    return pastdest;
                } else {
                    lastpos = sector.get(&g.p_setup).floorheight;
                    sector.get_mut(&mut g.p_setup).floorheight += speed;
                    flag = P_ChangeSector(g, sector, crush);
                    if flag == true_0 as boolean {
                        if crush == true_0 as boolean {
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
                    if flag == true_0 as boolean {
                        sector.get_mut(&mut g.p_setup).ceilingheight = lastpos;
                        P_ChangeSector(g, sector, crush);
                    }
                    return pastdest;
                } else {
                    lastpos = sector.get(&g.p_setup).ceilingheight;
                    sector.get_mut(&mut g.p_setup).ceilingheight -= speed;
                    flag = P_ChangeSector(g, sector, crush);
                    if flag == true_0 as boolean {
                        if crush == true_0 as boolean {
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
                    if flag == true_0 as boolean {
                        sector.get_mut(&mut g.p_setup).ceilingheight = lastpos;
                        P_ChangeSector(g, sector, crush);
                    }
                    return pastdest;
                } else {
                    lastpos = sector.get(&g.p_setup).ceilingheight;
                    sector.get_mut(&mut g.p_setup).ceilingheight += speed;
                    flag = P_ChangeSector(g, sector, crush);
                }
            }
            _ => {}
        },
        _ => {}
    }
    return ok;
}
pub fn T_MoveFloor(g: &mut GameState, floor: SpecialRef) {
    let mut res: result_e = ok;
    res = T_MovePlane(g, 
        g.p_tick.floor(floor).sector,
        g.p_tick.floor(floor).speed,
        g.p_tick.floor(floor).floordestheight,
        g.p_tick.floor(floor).crush,
        0,
        g.p_tick.floor(floor).direction,
    );
    if g.p_tick.leveltime & 7 == 0 {
        S_StartSound(g, SoundOrigin::sector(g.p_tick.floor(floor).sector),
            sfx_stnmov as i32,
        );
    }
    if res as u32 == pastdest as i32 as u32 {
        (g.p_tick.floor(floor).sector).get_mut(&mut g.p_setup).specialdata = SpecialRef::NONE;
        if g.p_tick.floor(floor).direction == 1 {
            match g.p_tick.floor(floor).type_0 {
                11 => {
                    (g.p_tick.floor(floor).sector).get_mut(&mut g.p_setup).special = g.p_tick.floor(floor).newspecial as i16;
                    (g.p_tick.floor(floor).sector).get_mut(&mut g.p_setup).floorpic = g.p_tick.floor(floor).texture;
                }
                _ => {}
            }
        } else if g.p_tick.floor(floor).direction == -1 {
            match g.p_tick.floor(floor).type_0 {
                6 => {
                    (g.p_tick.floor(floor).sector).get_mut(&mut g.p_setup).special = g.p_tick.floor(floor).newspecial as i16;
                    (g.p_tick.floor(floor).sector).get_mut(&mut g.p_setup).floorpic = g.p_tick.floor(floor).texture;
                }
                _ => {}
            }
        }
        P_RemoveSpecial(g, floor);
        S_StartSound(g, SoundOrigin::sector(g.p_tick.floor(floor).sector),
            sfx_pstop as i32,
        );
    }
}
pub fn EV_DoFloor(g: &mut GameState, 
    line: LineRef,
    floortype: floor_e,
) -> i32 {
    let mut secnum: i32 = 0;
    let mut rtn: i32 = 0;
    let mut i: i32 = 0;
    let mut sec: SectorRef = SectorRef::NONE;
    let mut floor: SpecialRef = SpecialRef::NONE;
    secnum = -1;
    rtn = 0;
    loop {
        secnum = P_FindSectorFromLineTag(g, line, secnum);
        if !(secnum >= 0) {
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
        g.p_tick.floor_mut(floor).crush = false_0 as boolean;
        let current_block_84: u64;
        match floortype {
            0 => {
                g.p_tick.floor_mut(floor).direction = -1;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = FLOORSPEED as fixed_t;
                g.p_tick.floor_mut(floor).floordestheight = P_FindHighestFloorSurrounding(g, sec);
                current_block_84 = 15514718523126015390;
            }
            1 => {
                g.p_tick.floor_mut(floor).direction = -1;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = FLOORSPEED as fixed_t;
                g.p_tick.floor_mut(floor).floordestheight = P_FindLowestFloorSurrounding(g, sec);
                current_block_84 = 15514718523126015390;
            }
            2 => {
                g.p_tick.floor_mut(floor).direction = -1;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = (FLOORSPEED * 4) as fixed_t;
                g.p_tick.floor_mut(floor).floordestheight = P_FindHighestFloorSurrounding(g, sec);
                if g.p_tick.floor(floor).floordestheight != sec.get(&g.p_setup).floorheight {
                    g.p_tick.floor_mut(floor).floordestheight += 8 * FRACUNIT;
                }
                current_block_84 = 15514718523126015390;
            }
            9 => {
                g.p_tick.floor_mut(floor).crush = true_0 as boolean;
                current_block_84 = 12700462564138604917;
            }
            3 => {
                current_block_84 = 12700462564138604917;
            }
            10 => {
                g.p_tick.floor_mut(floor).direction = 1;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = (FLOORSPEED * 4) as fixed_t;
                g.p_tick.floor_mut(floor).floordestheight =
                    P_FindNextHighestFloor(g, sec, sec.get(&g.p_setup).floorheight);
                current_block_84 = 15514718523126015390;
            }
            4 => {
                g.p_tick.floor_mut(floor).direction = 1;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = FLOORSPEED as fixed_t;
                g.p_tick.floor_mut(floor).floordestheight =
                    P_FindNextHighestFloor(g, sec, sec.get(&g.p_setup).floorheight);
                current_block_84 = 15514718523126015390;
            }
            7 => {
                g.p_tick.floor_mut(floor).direction = 1;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = FLOORSPEED as fixed_t;
                g.p_tick.floor_mut(floor).floordestheight = ((g.p_tick.floor(floor).sector).get(&g.p_setup).floorheight
                    + 24 * FRACUNIT)
                    as fixed_t;
                current_block_84 = 15514718523126015390;
            }
            12 => {
                g.p_tick.floor_mut(floor).direction = 1;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = FLOORSPEED as fixed_t;
                g.p_tick.floor_mut(floor).floordestheight = ((g.p_tick.floor(floor).sector).get(&g.p_setup).floorheight
                    + 512 * FRACUNIT)
                    as fixed_t;
                current_block_84 = 15514718523126015390;
            }
            8 => {
                g.p_tick.floor_mut(floor).direction = 1;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = FLOORSPEED as fixed_t;
                g.p_tick.floor_mut(floor).floordestheight = ((g.p_tick.floor(floor).sector).get(&g.p_setup).floorheight
                    + 24 * FRACUNIT)
                    as fixed_t;
                sec.get_mut(&mut g.p_setup).floorpic = (line.get(&g.p_setup).frontsector).get(&g.p_setup).floorpic;
                sec.get_mut(&mut g.p_setup).special = (line.get(&g.p_setup).frontsector).get(&g.p_setup).special;
                current_block_84 = 15514718523126015390;
            }
            5 => {
                let mut minsize: i32 = INT_MAX;
                let mut side: SideRef = SideRef::NONE;
                g.p_tick.floor_mut(floor).direction = 1;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = FLOORSPEED as fixed_t;
                i = 0;
                while i < sec.get(&g.p_setup).linecount {
                    if twoSided(g, secnum, i) != 0 {
                        side = getSide(g, secnum, i, 0);
                        if side.get(&g.p_setup).bottomtexture as i32 >= 0 {
                            if g.r_data.textureheight[side.get(&g.p_setup).bottomtexture as usize] < minsize {
                                minsize = g.r_data.textureheight[side.get(&g.p_setup).bottomtexture as usize];
                            }
                        }
                        side = getSide(g, secnum, i, 1);
                        if side.get(&g.p_setup).bottomtexture as i32 >= 0 {
                            if g.r_data.textureheight[side.get(&g.p_setup).bottomtexture as usize] < minsize {
                                minsize = g.r_data.textureheight[side.get(&g.p_setup).bottomtexture as usize];
                            }
                        }
                    }
                    i += 1;
                }
                g.p_tick.floor_mut(floor).floordestheight =
                    ((g.p_tick.floor(floor).sector).get(&g.p_setup).floorheight + minsize) as fixed_t;
                current_block_84 = 15514718523126015390;
            }
            6 => {
                g.p_tick.floor_mut(floor).direction = -1;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = FLOORSPEED as fixed_t;
                g.p_tick.floor_mut(floor).floordestheight = P_FindLowestFloorSurrounding(g, sec);
                g.p_tick.floor_mut(floor).texture = sec.get(&g.p_setup).floorpic;
                i = 0;
                while i < sec.get(&g.p_setup).linecount {
                    if twoSided(g, secnum, i) != 0 {
                        if getSide(g, secnum, i, 0).get(&g.p_setup).sector.0
                            == secnum as i64
                        {
                            sec = getSector(g, secnum, i, 1);
                            if sec.get(&g.p_setup).floorheight == g.p_tick.floor(floor).floordestheight {
                                g.p_tick.floor_mut(floor).texture = sec.get(&g.p_setup).floorpic;
                                g.p_tick.floor_mut(floor).newspecial = sec.get(&g.p_setup).special as i32;
                                break;
                            }
                        } else {
                            sec = getSector(g, secnum, i, 0);
                            if sec.get(&g.p_setup).floorheight == g.p_tick.floor(floor).floordestheight {
                                g.p_tick.floor_mut(floor).texture = sec.get(&g.p_setup).floorpic;
                                g.p_tick.floor_mut(floor).newspecial = sec.get(&g.p_setup).special as i32;
                                break;
                            }
                        }
                    }
                    i += 1;
                }
                current_block_84 = 15514718523126015390;
            }
            _ => {
                current_block_84 = 15514718523126015390;
            }
        }
        match current_block_84 {
            12700462564138604917 => {
                g.p_tick.floor_mut(floor).direction = 1;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = FLOORSPEED as fixed_t;
                g.p_tick.floor_mut(floor).floordestheight = P_FindLowestCeilingSurrounding(g, sec);
                if g.p_tick.floor(floor).floordestheight > sec.get(&g.p_setup).ceilingheight {
                    g.p_tick.floor_mut(floor).floordestheight = sec.get(&g.p_setup).ceilingheight;
                }
                g.p_tick.floor_mut(floor).floordestheight -= 8
                    * FRACUNIT
                    * (floortype
                        == raiseFloorCrush as i32 as u32)
                        as i32;
            }
            _ => {}
        }
    }
    return rtn;
}
pub fn EV_BuildStairs(g: &mut GameState, 
    line: LineRef,
    type_0: stair_e,
) -> i32 {
    let mut secnum: i32 = 0;
    let mut height: i32 = 0;
    let mut i: i32 = 0;
    let mut newsecnum: i32 = 0;
    let mut texture: i32 = 0;
    let mut ok_0: i32 = 0;
    let mut rtn: i32 = 0;
    let mut sec: SectorRef = SectorRef::NONE;
    let mut tsec: SectorRef = SectorRef::NONE;
    let mut floor: SpecialRef = SpecialRef::NONE;
    let mut stairsize: fixed_t = 0 as fixed_t;
    let mut speed: fixed_t = 0 as fixed_t;
    secnum = -1;
    rtn = 0;
    loop {
        secnum = P_FindSectorFromLineTag(g, line, secnum);
        if !(secnum >= 0) {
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
            0 => {
                speed = (FLOORSPEED / 4) as fixed_t;
                stairsize = (8 * FRACUNIT) as fixed_t;
            }
            1 => {
                speed = (FLOORSPEED * 4) as fixed_t;
                stairsize = (16 * FRACUNIT) as fixed_t;
            }
            _ => {}
        }
        g.p_tick.floor_mut(floor).speed = speed;
        height = (sec.get(&g.p_setup).floorheight + stairsize) as i32;
        g.p_tick.floor_mut(floor).floordestheight = height as fixed_t;
        texture = sec.get(&g.p_setup).floorpic as i32;
        loop {
            ok_0 = 0;
            i = 0;
            while i < sec.get(&g.p_setup).linecount {
                if !(sec.line(&g.p_setup, (i) as usize).get(&g.p_setup).flags as i32 & ML_TWOSIDED
                    == 0)
                {
                    tsec = sec.line(&g.p_setup, (i) as usize).get(&g.p_setup).frontsector;
                    newsecnum =
                        tsec.0 as i32;
                    if !(secnum != newsecnum) {
                        tsec = sec.line(&g.p_setup, (i) as usize).get(&g.p_setup).backsector;
                        newsecnum =
                            tsec.0 as i32;
                        if !(tsec.get(&g.p_setup).floorpic as i32 != texture) {
                            height += stairsize as i32;
                            if tsec.get(&g.p_setup).specialdata.is_none() {
                                sec = tsec;
                                secnum = newsecnum;
                                floor = P_AddSpecial::<floormove_t>(g, PU_LEVSPEC as i32);
                                sec.get_mut(&mut g.p_setup).specialdata = floor;
                                g.p_tick.floor_mut(floor).direction = 1;
                                g.p_tick.floor_mut(floor).sector = sec;
                                g.p_tick.floor_mut(floor).speed = speed;
                                g.p_tick.floor_mut(floor).floordestheight = height as fixed_t;
                                ok_0 = 1;
                                break;
                            }
                        }
                    }
                }
                i += 1;
            }
            if !(ok_0 != 0) {
                break;
            }
        }
    }
    return rtn;
}
