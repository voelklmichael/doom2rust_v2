use crate::types::*;
extern "C" {
    fn Z_Malloc(
        size: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
        ptr: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    static mut textureheight: *mut fixed_t;
    static mut sectors: *mut sector_t;
    fn P_AddThinker(thinker: *mut thinker_t);
    fn P_RemoveThinker(thinker: *mut thinker_t);
    fn P_ChangeSector(sector: *mut sector_t, crunch: boolean) -> boolean;
    fn twoSided(sector: ::core::ffi::c_int, line: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn getSector(
        currentSector: ::core::ffi::c_int,
        line: ::core::ffi::c_int,
        side: ::core::ffi::c_int,
    ) -> *mut sector_t;
    fn getSide(
        currentSector: ::core::ffi::c_int,
        line: ::core::ffi::c_int,
        side: ::core::ffi::c_int,
    ) -> *mut side_t;
    fn P_FindLowestFloorSurrounding(sec: *mut sector_t) -> fixed_t;
    fn P_FindHighestFloorSurrounding(sec: *mut sector_t) -> fixed_t;
    fn P_FindNextHighestFloor(sec: *mut sector_t, currentheight: ::core::ffi::c_int) -> fixed_t;
    fn P_FindLowestCeilingSurrounding(sec: *mut sector_t) -> fixed_t;
    fn P_FindSectorFromLineTag(line: *mut line_t, start: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn S_StartSound(origin: *mut ::core::ffi::c_void, sound_id: ::core::ffi::c_int);
    static mut leveltime: ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn T_MovePlane(
    mut sector: *mut sector_t,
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
                if (*sector).floorheight - speed < dest {
                    lastpos = (*sector).floorheight;
                    (*sector).floorheight = dest;
                    flag = P_ChangeSector(sector, crush);
                    if flag == true_0 as boolean {
                        (*sector).floorheight = lastpos;
                        P_ChangeSector(sector, crush);
                    }
                    return pastdest;
                } else {
                    lastpos = (*sector).floorheight;
                    (*sector).floorheight -= speed;
                    flag = P_ChangeSector(sector, crush);
                    if flag == true_0 as boolean {
                        (*sector).floorheight = lastpos;
                        P_ChangeSector(sector, crush);
                        return crushed;
                    }
                }
            }
            1 => {
                if (*sector).floorheight + speed > dest {
                    lastpos = (*sector).floorheight;
                    (*sector).floorheight = dest;
                    flag = P_ChangeSector(sector, crush);
                    if flag == true_0 as boolean {
                        (*sector).floorheight = lastpos;
                        P_ChangeSector(sector, crush);
                    }
                    return pastdest;
                } else {
                    lastpos = (*sector).floorheight;
                    (*sector).floorheight += speed;
                    flag = P_ChangeSector(sector, crush);
                    if flag == true_0 as boolean {
                        if crush == true_0 as boolean {
                            return crushed;
                        }
                        (*sector).floorheight = lastpos;
                        P_ChangeSector(sector, crush);
                        return crushed;
                    }
                }
            }
            _ => {}
        },
        1 => match direction {
            -1 => {
                if (*sector).ceilingheight - speed < dest {
                    lastpos = (*sector).ceilingheight;
                    (*sector).ceilingheight = dest;
                    flag = P_ChangeSector(sector, crush);
                    if flag == true_0 as boolean {
                        (*sector).ceilingheight = lastpos;
                        P_ChangeSector(sector, crush);
                    }
                    return pastdest;
                } else {
                    lastpos = (*sector).ceilingheight;
                    (*sector).ceilingheight -= speed;
                    flag = P_ChangeSector(sector, crush);
                    if flag == true_0 as boolean {
                        if crush == true_0 as boolean {
                            return crushed;
                        }
                        (*sector).ceilingheight = lastpos;
                        P_ChangeSector(sector, crush);
                        return crushed;
                    }
                }
            }
            1 => {
                if (*sector).ceilingheight + speed > dest {
                    lastpos = (*sector).ceilingheight;
                    (*sector).ceilingheight = dest;
                    flag = P_ChangeSector(sector, crush);
                    if flag == true_0 as boolean {
                        (*sector).ceilingheight = lastpos;
                        P_ChangeSector(sector, crush);
                    }
                    return pastdest;
                } else {
                    lastpos = (*sector).ceilingheight;
                    (*sector).ceilingheight += speed;
                    flag = P_ChangeSector(sector, crush);
                }
            }
            _ => {}
        },
        _ => {}
    }
    return ok;
}
#[no_mangle]
pub unsafe extern "C" fn T_MoveFloor(mut floor: *mut floormove_t) {
    let mut res: result_e = ok;
    res = T_MovePlane(
        (*floor).sector,
        (*floor).speed,
        (*floor).floordestheight,
        (*floor).crush,
        0 as ::core::ffi::c_int,
        (*floor).direction,
    );
    if leveltime & 7 as ::core::ffi::c_int == 0 {
        S_StartSound(
            &raw mut (*(*floor).sector).soundorg as *mut ::core::ffi::c_void,
            sfx_stnmov as ::core::ffi::c_int,
        );
    }
    if res as ::core::ffi::c_uint == pastdest as ::core::ffi::c_int as ::core::ffi::c_uint {
        (*(*floor).sector).specialdata = NULL;
        if (*floor).direction == 1 as ::core::ffi::c_int {
            match (*floor).type_0 as ::core::ffi::c_uint {
                11 => {
                    (*(*floor).sector).special = (*floor).newspecial as ::core::ffi::c_short;
                    (*(*floor).sector).floorpic = (*floor).texture;
                }
                _ => {}
            }
        } else if (*floor).direction == -(1 as ::core::ffi::c_int) {
            match (*floor).type_0 as ::core::ffi::c_uint {
                6 => {
                    (*(*floor).sector).special = (*floor).newspecial as ::core::ffi::c_short;
                    (*(*floor).sector).floorpic = (*floor).texture;
                }
                _ => {}
            }
        }
        P_RemoveThinker(&raw mut (*floor).thinker);
        S_StartSound(
            &raw mut (*(*floor).sector).soundorg as *mut ::core::ffi::c_void,
            sfx_pstop as ::core::ffi::c_int,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn EV_DoFloor(
    mut line: *mut line_t,
    mut floortype: floor_e,
) -> ::core::ffi::c_int {
    let mut secnum: ::core::ffi::c_int = 0;
    let mut rtn: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut sec: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut floor: *mut floormove_t = ::core::ptr::null_mut::<floormove_t>();
    secnum = -(1 as ::core::ffi::c_int);
    rtn = 0 as ::core::ffi::c_int;
    loop {
        secnum = P_FindSectorFromLineTag(line, secnum);
        if !(secnum >= 0 as ::core::ffi::c_int) {
            break;
        }
        sec = sectors.offset(secnum as isize) as *mut sector_t;
        if !(*sec).specialdata.is_null() {
            continue;
        }
        rtn = 1 as ::core::ffi::c_int;
        floor = Z_Malloc(
            ::core::mem::size_of::<floormove_t>() as ::core::ffi::c_int,
            PU_LEVSPEC as ::core::ffi::c_int,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ) as *mut floormove_t;
        P_AddThinker(&raw mut (*floor).thinker);
        (*sec).specialdata = floor as *mut ::core::ffi::c_void;
        (*floor).thinker.function.acp1 = ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut floormove_t) -> ()>,
            actionf_p1,
        >(Some(
            T_MoveFloor as unsafe extern "C" fn(*mut floormove_t) -> (),
        ));
        (*floor).type_0 = floortype;
        (*floor).crush = false_0 as boolean;
        let mut current_block_84: u64;
        match floortype as ::core::ffi::c_uint {
            0 => {
                (*floor).direction = -(1 as ::core::ffi::c_int);
                (*floor).sector = sec;
                (*floor).speed = FLOORSPEED as fixed_t;
                (*floor).floordestheight = P_FindHighestFloorSurrounding(sec);
                current_block_84 = 15514718523126015390;
            }
            1 => {
                (*floor).direction = -(1 as ::core::ffi::c_int);
                (*floor).sector = sec;
                (*floor).speed = FLOORSPEED as fixed_t;
                (*floor).floordestheight = P_FindLowestFloorSurrounding(sec);
                current_block_84 = 15514718523126015390;
            }
            2 => {
                (*floor).direction = -(1 as ::core::ffi::c_int);
                (*floor).sector = sec;
                (*floor).speed = (FLOORSPEED * 4 as ::core::ffi::c_int) as fixed_t;
                (*floor).floordestheight = P_FindHighestFloorSurrounding(sec);
                if (*floor).floordestheight != (*sec).floorheight {
                    (*floor).floordestheight += 8 as ::core::ffi::c_int * FRACUNIT;
                }
                current_block_84 = 15514718523126015390;
            }
            9 => {
                (*floor).crush = true_0 as boolean;
                current_block_84 = 12700462564138604917;
            }
            3 => {
                current_block_84 = 12700462564138604917;
            }
            10 => {
                (*floor).direction = 1 as ::core::ffi::c_int;
                (*floor).sector = sec;
                (*floor).speed = (FLOORSPEED * 4 as ::core::ffi::c_int) as fixed_t;
                (*floor).floordestheight =
                    P_FindNextHighestFloor(sec, (*sec).floorheight as ::core::ffi::c_int);
                current_block_84 = 15514718523126015390;
            }
            4 => {
                (*floor).direction = 1 as ::core::ffi::c_int;
                (*floor).sector = sec;
                (*floor).speed = FLOORSPEED as fixed_t;
                (*floor).floordestheight =
                    P_FindNextHighestFloor(sec, (*sec).floorheight as ::core::ffi::c_int);
                current_block_84 = 15514718523126015390;
            }
            7 => {
                (*floor).direction = 1 as ::core::ffi::c_int;
                (*floor).sector = sec;
                (*floor).speed = FLOORSPEED as fixed_t;
                (*floor).floordestheight = ((*(*floor).sector).floorheight as ::core::ffi::c_int
                    + 24 as ::core::ffi::c_int * FRACUNIT)
                    as fixed_t;
                current_block_84 = 15514718523126015390;
            }
            12 => {
                (*floor).direction = 1 as ::core::ffi::c_int;
                (*floor).sector = sec;
                (*floor).speed = FLOORSPEED as fixed_t;
                (*floor).floordestheight = ((*(*floor).sector).floorheight as ::core::ffi::c_int
                    + 512 as ::core::ffi::c_int * FRACUNIT)
                    as fixed_t;
                current_block_84 = 15514718523126015390;
            }
            8 => {
                (*floor).direction = 1 as ::core::ffi::c_int;
                (*floor).sector = sec;
                (*floor).speed = FLOORSPEED as fixed_t;
                (*floor).floordestheight = ((*(*floor).sector).floorheight as ::core::ffi::c_int
                    + 24 as ::core::ffi::c_int * FRACUNIT)
                    as fixed_t;
                (*sec).floorpic = (*(*line).frontsector).floorpic;
                (*sec).special = (*(*line).frontsector).special;
                current_block_84 = 15514718523126015390;
            }
            5 => {
                let mut minsize: ::core::ffi::c_int = INT_MAX;
                let mut side: *mut side_t = ::core::ptr::null_mut::<side_t>();
                (*floor).direction = 1 as ::core::ffi::c_int;
                (*floor).sector = sec;
                (*floor).speed = FLOORSPEED as fixed_t;
                i = 0 as ::core::ffi::c_int;
                while i < (*sec).linecount {
                    if twoSided(secnum, i) != 0 {
                        side = getSide(secnum, i, 0 as ::core::ffi::c_int);
                        if (*side).bottomtexture as ::core::ffi::c_int >= 0 as ::core::ffi::c_int {
                            if *textureheight.offset((*side).bottomtexture as isize) < minsize {
                                minsize = *textureheight.offset((*side).bottomtexture as isize)
                                    as ::core::ffi::c_int;
                            }
                        }
                        side = getSide(secnum, i, 1 as ::core::ffi::c_int);
                        if (*side).bottomtexture as ::core::ffi::c_int >= 0 as ::core::ffi::c_int {
                            if *textureheight.offset((*side).bottomtexture as isize) < minsize {
                                minsize = *textureheight.offset((*side).bottomtexture as isize)
                                    as ::core::ffi::c_int;
                            }
                        }
                    }
                    i += 1;
                }
                (*floor).floordestheight =
                    ((*(*floor).sector).floorheight as ::core::ffi::c_int + minsize) as fixed_t;
                current_block_84 = 15514718523126015390;
            }
            6 => {
                (*floor).direction = -(1 as ::core::ffi::c_int);
                (*floor).sector = sec;
                (*floor).speed = FLOORSPEED as fixed_t;
                (*floor).floordestheight = P_FindLowestFloorSurrounding(sec);
                (*floor).texture = (*sec).floorpic;
                i = 0 as ::core::ffi::c_int;
                while i < (*sec).linecount {
                    if twoSided(secnum, i) != 0 {
                        if (*getSide(secnum, i, 0 as ::core::ffi::c_int))
                            .sector
                            .offset_from(sectors) as ::core::ffi::c_long
                            == secnum as ::core::ffi::c_long
                        {
                            sec = getSector(secnum, i, 1 as ::core::ffi::c_int);
                            if (*sec).floorheight == (*floor).floordestheight {
                                (*floor).texture = (*sec).floorpic;
                                (*floor).newspecial = (*sec).special as ::core::ffi::c_int;
                                break;
                            }
                        } else {
                            sec = getSector(secnum, i, 0 as ::core::ffi::c_int);
                            if (*sec).floorheight == (*floor).floordestheight {
                                (*floor).texture = (*sec).floorpic;
                                (*floor).newspecial = (*sec).special as ::core::ffi::c_int;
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
                (*floor).direction = 1 as ::core::ffi::c_int;
                (*floor).sector = sec;
                (*floor).speed = FLOORSPEED as fixed_t;
                (*floor).floordestheight = P_FindLowestCeilingSurrounding(sec);
                if (*floor).floordestheight > (*sec).ceilingheight {
                    (*floor).floordestheight = (*sec).ceilingheight;
                }
                (*floor).floordestheight -= 8 as ::core::ffi::c_int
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
pub unsafe extern "C" fn EV_BuildStairs(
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
    let mut sec: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut tsec: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut floor: *mut floormove_t = ::core::ptr::null_mut::<floormove_t>();
    let mut stairsize: fixed_t = 0 as fixed_t;
    let mut speed: fixed_t = 0 as fixed_t;
    secnum = -(1 as ::core::ffi::c_int);
    rtn = 0 as ::core::ffi::c_int;
    loop {
        secnum = P_FindSectorFromLineTag(line, secnum);
        if !(secnum >= 0 as ::core::ffi::c_int) {
            break;
        }
        sec = sectors.offset(secnum as isize) as *mut sector_t;
        if !(*sec).specialdata.is_null() {
            continue;
        }
        rtn = 1 as ::core::ffi::c_int;
        floor = Z_Malloc(
            ::core::mem::size_of::<floormove_t>() as ::core::ffi::c_int,
            PU_LEVSPEC as ::core::ffi::c_int,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ) as *mut floormove_t;
        P_AddThinker(&raw mut (*floor).thinker);
        (*sec).specialdata = floor as *mut ::core::ffi::c_void;
        (*floor).thinker.function.acp1 = ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*mut floormove_t) -> ()>,
            actionf_p1,
        >(Some(
            T_MoveFloor as unsafe extern "C" fn(*mut floormove_t) -> (),
        ));
        (*floor).direction = 1 as ::core::ffi::c_int;
        (*floor).sector = sec;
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
        (*floor).speed = speed;
        height = ((*sec).floorheight + stairsize) as ::core::ffi::c_int;
        (*floor).floordestheight = height as fixed_t;
        texture = (*sec).floorpic as ::core::ffi::c_int;
        loop {
            ok_0 = 0 as ::core::ffi::c_int;
            i = 0 as ::core::ffi::c_int;
            while i < (*sec).linecount {
                if !((**(*sec).lines.offset(i as isize)).flags as ::core::ffi::c_int & ML_TWOSIDED
                    == 0)
                {
                    tsec = (**(*sec).lines.offset(i as isize)).frontsector;
                    newsecnum =
                        tsec.offset_from(sectors) as ::core::ffi::c_long as ::core::ffi::c_int;
                    if !(secnum != newsecnum) {
                        tsec = (**(*sec).lines.offset(i as isize)).backsector;
                        newsecnum =
                            tsec.offset_from(sectors) as ::core::ffi::c_long as ::core::ffi::c_int;
                        if !((*tsec).floorpic as ::core::ffi::c_int != texture) {
                            height += stairsize as ::core::ffi::c_int;
                            if (*tsec).specialdata.is_null() {
                                sec = tsec;
                                secnum = newsecnum;
                                floor = Z_Malloc(
                                    ::core::mem::size_of::<floormove_t>() as ::core::ffi::c_int,
                                    PU_LEVSPEC as ::core::ffi::c_int,
                                    ::core::ptr::null_mut::<::core::ffi::c_void>(),
                                ) as *mut floormove_t;
                                P_AddThinker(&raw mut (*floor).thinker);
                                (*sec).specialdata = floor as *mut ::core::ffi::c_void;
                                (*floor).thinker.function.acp1 =
                                    ::core::mem::transmute::<
                                        Option<unsafe extern "C" fn(*mut floormove_t) -> ()>,
                                        actionf_p1,
                                    >(Some(
                                        T_MoveFloor as unsafe extern "C" fn(*mut floormove_t) -> (),
                                    ));
                                (*floor).direction = 1 as ::core::ffi::c_int;
                                (*floor).sector = sec;
                                (*floor).speed = speed;
                                (*floor).floordestheight = height as fixed_t;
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
