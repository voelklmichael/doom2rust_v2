use crate::types::SectorRef;
use crate::types::SpecialRef;
use crate::types::*;
use crate::src::p_map::{P_ChangeSector};
use crate::src::p_spec::{P_FindHighestFloorSurrounding, P_FindLowestCeilingSurrounding, P_FindLowestFloorSurrounding, P_FindNextHighestFloor, P_FindSectorFromLineTag, getSector, getSide, twoSided};
use crate::src::p_tick::{P_AddSpecial, P_RemoveSpecial};
use crate::src::s_sound::{SoundOrigin, S_StartSound};
use crate::src::game::{GameState};
#[no_mangle]
pub unsafe extern "C" fn T_MovePlane(g: &mut GameState, 
    sector: SectorRef,
    mut speed: fixed_t,
    mut dest: fixed_t,
    mut crush: boolean,
    mut floorOrCeiling: ::core::ffi::c_int,
    mut direction: ::core::ffi::c_int,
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
#[no_mangle]
pub unsafe extern "C" fn T_MoveFloor(g: &mut GameState, floor: SpecialRef) {
    let mut res: result_e = ok;
    res = T_MovePlane(g, 
        g.p_tick.floor(floor).sector,
        g.p_tick.floor(floor).speed,
        g.p_tick.floor(floor).floordestheight,
        g.p_tick.floor(floor).crush,
        0 as ::core::ffi::c_int,
        g.p_tick.floor(floor).direction,
    );
    if g.p_tick.leveltime & 7 as ::core::ffi::c_int == 0 {
        S_StartSound(g, SoundOrigin::sector(g, g.p_tick.floor(floor).sector.ptr(&g.p_setup)),
            sfx_stnmov as ::core::ffi::c_int,
        );
    }
    if res as ::core::ffi::c_uint == pastdest as ::core::ffi::c_int as ::core::ffi::c_uint {
        (g.p_tick.floor(floor).sector).get_mut(&mut g.p_setup).specialdata = SpecialRef::NONE;
        if g.p_tick.floor(floor).direction == 1 as ::core::ffi::c_int {
            match g.p_tick.floor(floor).type_0 as ::core::ffi::c_uint {
                11 => {
                    (g.p_tick.floor(floor).sector).get_mut(&mut g.p_setup).special = g.p_tick.floor(floor).newspecial as ::core::ffi::c_short;
                    (g.p_tick.floor(floor).sector).get_mut(&mut g.p_setup).floorpic = g.p_tick.floor(floor).texture;
                }
                _ => {}
            }
        } else if g.p_tick.floor(floor).direction == -(1 as ::core::ffi::c_int) {
            match g.p_tick.floor(floor).type_0 as ::core::ffi::c_uint {
                6 => {
                    (g.p_tick.floor(floor).sector).get_mut(&mut g.p_setup).special = g.p_tick.floor(floor).newspecial as ::core::ffi::c_short;
                    (g.p_tick.floor(floor).sector).get_mut(&mut g.p_setup).floorpic = g.p_tick.floor(floor).texture;
                }
                _ => {}
            }
        }
        P_RemoveSpecial(g, floor);
        S_StartSound(g, SoundOrigin::sector(g, g.p_tick.floor(floor).sector.ptr(&g.p_setup)),
            sfx_pstop as ::core::ffi::c_int,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn EV_DoFloor(g: &mut GameState, 
    mut line: *mut line_t,
    mut floortype: floor_e,
) -> ::core::ffi::c_int {
    let mut secnum: ::core::ffi::c_int = 0;
    let mut rtn: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut sec: SectorRef = SectorRef::NONE;
    let mut floor: SpecialRef = SpecialRef::NONE;
    secnum = -(1 as ::core::ffi::c_int);
    rtn = 0 as ::core::ffi::c_int;
    loop {
        secnum = P_FindSectorFromLineTag(g, line, secnum);
        if !(secnum >= 0 as ::core::ffi::c_int) {
            break;
        }
        sec = SectorRef(secnum as i64);
        if !sec.get(&g.p_setup).specialdata.is_none() {
            continue;
        }
        rtn = 1 as ::core::ffi::c_int;
        floor = P_AddSpecial::<floormove_t>(g, PU_LEVSPEC as ::core::ffi::c_int);
        sec.get_mut(&mut g.p_setup).specialdata = floor;
        g.p_tick.floor_mut(floor).type_0 = floortype;
        g.p_tick.floor_mut(floor).crush = false_0 as boolean;
        let mut current_block_84: u64;
        match floortype as ::core::ffi::c_uint {
            0 => {
                g.p_tick.floor_mut(floor).direction = -(1 as ::core::ffi::c_int);
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = FLOORSPEED as fixed_t;
                g.p_tick.floor_mut(floor).floordestheight = P_FindHighestFloorSurrounding(g, sec);
                current_block_84 = 15514718523126015390;
            }
            1 => {
                g.p_tick.floor_mut(floor).direction = -(1 as ::core::ffi::c_int);
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = FLOORSPEED as fixed_t;
                g.p_tick.floor_mut(floor).floordestheight = P_FindLowestFloorSurrounding(g, sec);
                current_block_84 = 15514718523126015390;
            }
            2 => {
                g.p_tick.floor_mut(floor).direction = -(1 as ::core::ffi::c_int);
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = (FLOORSPEED * 4 as ::core::ffi::c_int) as fixed_t;
                g.p_tick.floor_mut(floor).floordestheight = P_FindHighestFloorSurrounding(g, sec);
                if g.p_tick.floor(floor).floordestheight != sec.get(&g.p_setup).floorheight {
                    g.p_tick.floor_mut(floor).floordestheight += 8 as ::core::ffi::c_int * FRACUNIT;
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
                g.p_tick.floor_mut(floor).direction = 1 as ::core::ffi::c_int;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = (FLOORSPEED * 4 as ::core::ffi::c_int) as fixed_t;
                g.p_tick.floor_mut(floor).floordestheight =
                    P_FindNextHighestFloor(g, sec, sec.get(&g.p_setup).floorheight as ::core::ffi::c_int);
                current_block_84 = 15514718523126015390;
            }
            4 => {
                g.p_tick.floor_mut(floor).direction = 1 as ::core::ffi::c_int;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = FLOORSPEED as fixed_t;
                g.p_tick.floor_mut(floor).floordestheight =
                    P_FindNextHighestFloor(g, sec, sec.get(&g.p_setup).floorheight as ::core::ffi::c_int);
                current_block_84 = 15514718523126015390;
            }
            7 => {
                g.p_tick.floor_mut(floor).direction = 1 as ::core::ffi::c_int;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = FLOORSPEED as fixed_t;
                g.p_tick.floor_mut(floor).floordestheight = ((g.p_tick.floor(floor).sector).get(&g.p_setup).floorheight as ::core::ffi::c_int
                    + 24 as ::core::ffi::c_int * FRACUNIT)
                    as fixed_t;
                current_block_84 = 15514718523126015390;
            }
            12 => {
                g.p_tick.floor_mut(floor).direction = 1 as ::core::ffi::c_int;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = FLOORSPEED as fixed_t;
                g.p_tick.floor_mut(floor).floordestheight = ((g.p_tick.floor(floor).sector).get(&g.p_setup).floorheight as ::core::ffi::c_int
                    + 512 as ::core::ffi::c_int * FRACUNIT)
                    as fixed_t;
                current_block_84 = 15514718523126015390;
            }
            8 => {
                g.p_tick.floor_mut(floor).direction = 1 as ::core::ffi::c_int;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = FLOORSPEED as fixed_t;
                g.p_tick.floor_mut(floor).floordestheight = ((g.p_tick.floor(floor).sector).get(&g.p_setup).floorheight as ::core::ffi::c_int
                    + 24 as ::core::ffi::c_int * FRACUNIT)
                    as fixed_t;
                sec.get_mut(&mut g.p_setup).floorpic = ((*line).frontsector).get(&g.p_setup).floorpic;
                sec.get_mut(&mut g.p_setup).special = ((*line).frontsector).get(&g.p_setup).special;
                current_block_84 = 15514718523126015390;
            }
            5 => {
                let mut minsize: ::core::ffi::c_int = INT_MAX;
                let mut side: *mut side_t = ::core::ptr::null_mut::<side_t>();
                g.p_tick.floor_mut(floor).direction = 1 as ::core::ffi::c_int;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = FLOORSPEED as fixed_t;
                i = 0 as ::core::ffi::c_int;
                while i < sec.get(&g.p_setup).linecount {
                    if twoSided(g, secnum, i) != 0 {
                        side = getSide(g, secnum, i, 0 as ::core::ffi::c_int);
                        if (*side).bottomtexture as ::core::ffi::c_int >= 0 as ::core::ffi::c_int {
                            if g.r_data.textureheight[(*side).bottomtexture as usize] < minsize {
                                minsize = g.r_data.textureheight[(*side).bottomtexture as usize]
                                    as ::core::ffi::c_int;
                            }
                        }
                        side = getSide(g, secnum, i, 1 as ::core::ffi::c_int);
                        if (*side).bottomtexture as ::core::ffi::c_int >= 0 as ::core::ffi::c_int {
                            if g.r_data.textureheight[(*side).bottomtexture as usize] < minsize {
                                minsize = g.r_data.textureheight[(*side).bottomtexture as usize]
                                    as ::core::ffi::c_int;
                            }
                        }
                    }
                    i += 1;
                }
                g.p_tick.floor_mut(floor).floordestheight =
                    ((g.p_tick.floor(floor).sector).get(&g.p_setup).floorheight as ::core::ffi::c_int + minsize) as fixed_t;
                current_block_84 = 15514718523126015390;
            }
            6 => {
                g.p_tick.floor_mut(floor).direction = -(1 as ::core::ffi::c_int);
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = FLOORSPEED as fixed_t;
                g.p_tick.floor_mut(floor).floordestheight = P_FindLowestFloorSurrounding(g, sec);
                g.p_tick.floor_mut(floor).texture = sec.get(&g.p_setup).floorpic;
                i = 0 as ::core::ffi::c_int;
                while i < sec.get(&g.p_setup).linecount {
                    if twoSided(g, secnum, i) != 0 {
                        if (*getSide(g, secnum, i, 0 as ::core::ffi::c_int)).sector.ptr(&g.p_setup)
                            .offset_from((g.p_setup.sectors.as_ptr() as *mut sector_t)) as ::core::ffi::c_long
                            == secnum as ::core::ffi::c_long
                        {
                            sec = getSector(g, secnum, i, 1 as ::core::ffi::c_int);
                            if sec.get(&g.p_setup).floorheight == g.p_tick.floor(floor).floordestheight {
                                g.p_tick.floor_mut(floor).texture = sec.get(&g.p_setup).floorpic;
                                g.p_tick.floor_mut(floor).newspecial = sec.get(&g.p_setup).special as ::core::ffi::c_int;
                                break;
                            }
                        } else {
                            sec = getSector(g, secnum, i, 0 as ::core::ffi::c_int);
                            if sec.get(&g.p_setup).floorheight == g.p_tick.floor(floor).floordestheight {
                                g.p_tick.floor_mut(floor).texture = sec.get(&g.p_setup).floorpic;
                                g.p_tick.floor_mut(floor).newspecial = sec.get(&g.p_setup).special as ::core::ffi::c_int;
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
                g.p_tick.floor_mut(floor).direction = 1 as ::core::ffi::c_int;
                g.p_tick.floor_mut(floor).sector = sec;
                g.p_tick.floor_mut(floor).speed = FLOORSPEED as fixed_t;
                g.p_tick.floor_mut(floor).floordestheight = P_FindLowestCeilingSurrounding(g, sec);
                if g.p_tick.floor(floor).floordestheight > sec.get(&g.p_setup).ceilingheight {
                    g.p_tick.floor_mut(floor).floordestheight = sec.get(&g.p_setup).ceilingheight;
                }
                g.p_tick.floor_mut(floor).floordestheight -= 8 as ::core::ffi::c_int
                    * FRACUNIT
                    * (floortype as ::core::ffi::c_uint
                        == raiseFloorCrush as ::core::ffi::c_int as ::core::ffi::c_uint)
                        as ::core::ffi::c_int;
            }
            _ => {}
        }
    }
    return rtn;
}
#[no_mangle]
pub unsafe extern "C" fn EV_BuildStairs(g: &mut GameState, 
    mut line: *mut line_t,
    mut type_0: stair_e,
) -> ::core::ffi::c_int {
    let mut secnum: ::core::ffi::c_int = 0;
    let mut height: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut newsecnum: ::core::ffi::c_int = 0;
    let mut texture: ::core::ffi::c_int = 0;
    let mut ok_0: ::core::ffi::c_int = 0;
    let mut rtn: ::core::ffi::c_int = 0;
    let mut sec: SectorRef = SectorRef::NONE;
    let mut tsec: SectorRef = SectorRef::NONE;
    let mut floor: SpecialRef = SpecialRef::NONE;
    let mut stairsize: fixed_t = 0 as fixed_t;
    let mut speed: fixed_t = 0 as fixed_t;
    secnum = -(1 as ::core::ffi::c_int);
    rtn = 0 as ::core::ffi::c_int;
    loop {
        secnum = P_FindSectorFromLineTag(g, line, secnum);
        if !(secnum >= 0 as ::core::ffi::c_int) {
            break;
        }
        sec = SectorRef(secnum as i64);
        if !sec.get(&g.p_setup).specialdata.is_none() {
            continue;
        }
        rtn = 1 as ::core::ffi::c_int;
        floor = P_AddSpecial::<floormove_t>(g, PU_LEVSPEC as ::core::ffi::c_int);
        sec.get_mut(&mut g.p_setup).specialdata = floor;
        g.p_tick.floor_mut(floor).direction = 1 as ::core::ffi::c_int;
        g.p_tick.floor_mut(floor).sector = sec;
        match type_0 as ::core::ffi::c_uint {
            0 => {
                speed = (FLOORSPEED / 4 as ::core::ffi::c_int) as fixed_t;
                stairsize = (8 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
            }
            1 => {
                speed = (FLOORSPEED * 4 as ::core::ffi::c_int) as fixed_t;
                stairsize = (16 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
            }
            _ => {}
        }
        g.p_tick.floor_mut(floor).speed = speed;
        height = (sec.get(&g.p_setup).floorheight + stairsize) as ::core::ffi::c_int;
        g.p_tick.floor_mut(floor).floordestheight = height as fixed_t;
        texture = sec.get(&g.p_setup).floorpic as ::core::ffi::c_int;
        loop {
            ok_0 = 0 as ::core::ffi::c_int;
            i = 0 as ::core::ffi::c_int;
            while i < sec.get(&g.p_setup).linecount {
                if !((*sec.line(&g.p_setup, (i) as usize).ptr(&g.p_setup)).flags as ::core::ffi::c_int & ML_TWOSIDED
                    == 0)
                {
                    tsec = (*sec.line(&g.p_setup, (i) as usize).ptr(&g.p_setup)).frontsector;
                    newsecnum =
                        tsec.0 as ::core::ffi::c_long as ::core::ffi::c_int;
                    if !(secnum != newsecnum) {
                        tsec = (*sec.line(&g.p_setup, (i) as usize).ptr(&g.p_setup)).backsector;
                        newsecnum =
                            tsec.0 as ::core::ffi::c_long as ::core::ffi::c_int;
                        if !(tsec.get(&g.p_setup).floorpic as ::core::ffi::c_int != texture) {
                            height += stairsize as ::core::ffi::c_int;
                            if tsec.get(&g.p_setup).specialdata.is_none() {
                                sec = tsec;
                                secnum = newsecnum;
                                floor = P_AddSpecial::<floormove_t>(g, PU_LEVSPEC as ::core::ffi::c_int);
                                sec.get_mut(&mut g.p_setup).specialdata = floor;
                                g.p_tick.floor_mut(floor).direction = 1 as ::core::ffi::c_int;
                                g.p_tick.floor_mut(floor).sector = sec;
                                g.p_tick.floor_mut(floor).speed = speed;
                                g.p_tick.floor_mut(floor).floordestheight = height as fixed_t;
                                ok_0 = 1 as ::core::ffi::c_int;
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
