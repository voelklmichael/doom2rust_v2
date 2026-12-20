use crate::types::*;
extern "C" {
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn P_Random() -> ::core::ffi::c_int;
    fn I_Error(error: *mut ::core::ffi::c_char, ...);
    fn FixedMul(a: fixed_t, b: fixed_t) -> fixed_t;
    static finesine: [fixed_t; 10240];
    static mut finecosine: *const fixed_t;
    static mut mobjinfo: [mobjinfo_t; 137];
    static mut sides: *mut side_t;
    static mut validcount: ::core::ffi::c_int;
    fn R_PointToAngle2(x1: fixed_t, y1: fixed_t, x2: fixed_t, y2: fixed_t) -> angle_t;
    static mut thinkercap: thinker_t;
    fn P_SpawnMobj(x: fixed_t, y: fixed_t, z: fixed_t, type_0: mobjtype_t) -> *mut mobj_t;
    fn P_RemoveMobj(th: *mut mobj_t);
    fn P_SubstNullMobj(th: *mut mobj_t) -> *mut mobj_t;
    fn P_SetMobjState(mobj: *mut mobj_t, state: statenum_t) -> boolean;
    fn P_MobjThinker(mobj: *mut mobj_t);
    fn P_SpawnPuff(x: fixed_t, y: fixed_t, z: fixed_t);
    fn P_SpawnMissile(source: *mut mobj_t, dest: *mut mobj_t, type_0: mobjtype_t) -> *mut mobj_t;
    fn P_AproxDistance(dx: fixed_t, dy: fixed_t) -> fixed_t;
    static mut openrange: fixed_t;
    fn P_LineOpening(linedef: *mut line_t);
    fn P_BlockThingsIterator(
        x: ::core::ffi::c_int,
        y: ::core::ffi::c_int,
        func: Option<unsafe extern "C" fn(*mut mobj_t) -> boolean>,
    ) -> boolean;
    fn P_UnsetThingPosition(thing: *mut mobj_t);
    fn P_SetThingPosition(thing: *mut mobj_t);
    static mut floatok: boolean;
    static mut tmfloorz: fixed_t;
    static mut spechit: [*mut line_t; 20];
    static mut numspechit: ::core::ffi::c_int;
    fn P_CheckPosition(thing: *mut mobj_t, x: fixed_t, y: fixed_t) -> boolean;
    fn P_TryMove(thing: *mut mobj_t, x: fixed_t, y: fixed_t) -> boolean;
    fn P_TeleportMove(thing: *mut mobj_t, x: fixed_t, y: fixed_t) -> boolean;
    fn P_CheckSight(t1: *mut mobj_t, t2: *mut mobj_t) -> boolean;
    fn P_AimLineAttack(t1: *mut mobj_t, angle: angle_t, distance: fixed_t) -> fixed_t;
    fn P_LineAttack(
        t1: *mut mobj_t,
        angle: angle_t,
        distance: fixed_t,
        slope: fixed_t,
        damage: ::core::ffi::c_int,
    );
    fn P_RadiusAttack(spot: *mut mobj_t, source: *mut mobj_t, damage: ::core::ffi::c_int);
    static mut bmaporgx: fixed_t;
    static mut bmaporgy: fixed_t;
    fn P_DamageMobj(
        target: *mut mobj_t,
        inflictor: *mut mobj_t,
        source: *mut mobj_t,
        damage: ::core::ffi::c_int,
    );
    fn P_UseSpecialLine(thing: *mut mobj_t, line: *mut line_t, side: ::core::ffi::c_int)
        -> boolean;
    fn EV_DoDoor(line: *mut line_t, type_0: vldoor_e) -> ::core::ffi::c_int;
    fn EV_DoFloor(line: *mut line_t, floortype: floor_e) -> ::core::ffi::c_int;
    fn S_StartSound(origin: *mut ::core::ffi::c_void, sound_id: ::core::ffi::c_int);
    fn G_ExitLevel();
    static mut gametic: ::core::ffi::c_int;
    static mut fastparm: boolean;
    static mut gamemode: GameMode_t;
    static mut gameversion: GameVersion_t;
    static mut gameskill: skill_t;
    static mut gameepisode: ::core::ffi::c_int;
    static mut gamemap: ::core::ffi::c_int;
    static mut netgame: boolean;
    static mut players: [player_t; 4];
    static mut playeringame: [boolean; 4];
    fn A_ReFire(player: *mut player_t, psp: *mut pspdef_t);
}
#[no_mangle]
pub static mut opposite: [dirtype_t; 9] = [
    DI_WEST,
    DI_SOUTHWEST,
    DI_SOUTH,
    DI_SOUTHEAST,
    DI_EAST,
    DI_NORTHEAST,
    DI_NORTH,
    DI_NORTHWEST,
    DI_NODIR,
];
#[no_mangle]
pub static mut diags: [dirtype_t; 4] = [DI_NORTHWEST, DI_NORTHEAST, DI_SOUTHWEST, DI_SOUTHEAST];
#[no_mangle]
pub static mut soundtarget: *mut mobj_t = ::core::ptr::null::<mobj_t>() as *mut mobj_t;
#[no_mangle]
pub unsafe extern "C" fn P_RecursiveSound(
    mut sec: *mut sector_t,
    mut soundblocks: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut check: *mut line_t = ::core::ptr::null_mut::<line_t>();
    let mut other: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    if (*sec).validcount == validcount
        && (*sec).soundtraversed <= soundblocks + 1 as ::core::ffi::c_int
    {
        return;
    }
    (*sec).validcount = validcount;
    (*sec).soundtraversed = soundblocks + 1 as ::core::ffi::c_int;
    (*sec).soundtarget = soundtarget;
    i = 0 as ::core::ffi::c_int;
    while i < (*sec).linecount {
        check = *(*sec).lines.offset(i as isize) as *mut line_t;
        if !((*check).flags as ::core::ffi::c_int & ML_TWOSIDED == 0) {
            P_LineOpening(check);
            if !(openrange <= 0 as ::core::ffi::c_int) {
                if (*sides.offset((*check).sidenum[0 as ::core::ffi::c_int as usize] as isize))
                    .sector
                    == sec
                {
                    other = (*sides
                        .offset((*check).sidenum[1 as ::core::ffi::c_int as usize] as isize))
                    .sector;
                } else {
                    other = (*sides
                        .offset((*check).sidenum[0 as ::core::ffi::c_int as usize] as isize))
                    .sector;
                }
                if (*check).flags as ::core::ffi::c_int & ML_SOUNDBLOCK != 0 {
                    if soundblocks == 0 {
                        P_RecursiveSound(other, 1 as ::core::ffi::c_int);
                    }
                } else {
                    P_RecursiveSound(other, soundblocks);
                }
            }
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_NoiseAlert(mut target: *mut mobj_t, mut emmiter: *mut mobj_t) {
    soundtarget = target;
    validcount += 1;
    P_RecursiveSound((*(*emmiter).subsector).sector, 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn P_CheckMeleeRange(mut actor: *mut mobj_t) -> boolean {
    let mut pl: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut dist: fixed_t = 0;
    if (*actor).target.is_null() {
        return false_0 as boolean;
    }
    pl = (*actor).target as *mut mobj_t;
    dist = P_AproxDistance((*pl).x - (*actor).x, (*pl).y - (*actor).y);
    if dist >= MELEERANGE - 20 as ::core::ffi::c_int * FRACUNIT + (*(*pl).info).radius {
        return false_0 as boolean;
    }
    if P_CheckSight(actor, (*actor).target as *mut mobj_t) == 0 {
        return false_0 as boolean;
    }
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_CheckMissileRange(mut actor: *mut mobj_t) -> boolean {
    let mut dist: fixed_t = 0;
    if P_CheckSight(actor, (*actor).target as *mut mobj_t) == 0 {
        return false_0 as boolean;
    }
    if (*actor).flags & MF_JUSTHIT as ::core::ffi::c_int != 0 {
        (*actor).flags &= !(MF_JUSTHIT as ::core::ffi::c_int);
        return true_0 as boolean;
    }
    if (*actor).reactiontime != 0 {
        return false_0 as boolean;
    }
    dist = (P_AproxDistance(
        (*actor).x - (*(*actor).target).x,
        (*actor).y - (*(*actor).target).y,
    ) as ::core::ffi::c_int
        - 64 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    if (*(*actor).info).meleestate == 0 {
        dist -= 128 as ::core::ffi::c_int * FRACUNIT;
    }
    dist >>= 16 as ::core::ffi::c_int;
    if (*actor).type_0 as ::core::ffi::c_uint
        == MT_VILE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if dist > 14 as ::core::ffi::c_int * 64 as ::core::ffi::c_int {
            return false_0 as boolean;
        }
    }
    if (*actor).type_0 as ::core::ffi::c_uint
        == MT_UNDEAD as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if dist < 196 as ::core::ffi::c_int {
            return false_0 as boolean;
        }
        dist >>= 1 as ::core::ffi::c_int;
    }
    if (*actor).type_0 as ::core::ffi::c_uint
        == MT_CYBORG as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*actor).type_0 as ::core::ffi::c_uint
            == MT_SPIDER as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*actor).type_0 as ::core::ffi::c_uint
            == MT_SKULL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        dist >>= 1 as ::core::ffi::c_int;
    }
    if dist > 200 as ::core::ffi::c_int {
        dist = 200 as ::core::ffi::c_int as fixed_t;
    }
    if (*actor).type_0 as ::core::ffi::c_uint
        == MT_CYBORG as ::core::ffi::c_int as ::core::ffi::c_uint
        && dist > 160 as ::core::ffi::c_int
    {
        dist = 160 as ::core::ffi::c_int as fixed_t;
    }
    if P_Random() < dist {
        return false_0 as boolean;
    }
    return true_0 as boolean;
}
#[no_mangle]
pub static mut xspeed: [fixed_t; 8] = [
    FRACUNIT,
    47000 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    -(47000 as ::core::ffi::c_int),
    -FRACUNIT,
    -(47000 as ::core::ffi::c_int),
    0 as ::core::ffi::c_int,
    47000 as ::core::ffi::c_int,
];
#[no_mangle]
pub static mut yspeed: [fixed_t; 8] = [
    0 as ::core::ffi::c_int,
    47000 as ::core::ffi::c_int,
    FRACUNIT,
    47000 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    -(47000 as ::core::ffi::c_int),
    -FRACUNIT,
    -(47000 as ::core::ffi::c_int),
];
#[no_mangle]
pub unsafe extern "C" fn P_Move(mut actor: *mut mobj_t) -> boolean {
    let mut tryx: fixed_t = 0;
    let mut tryy: fixed_t = 0;
    let mut ld: *mut line_t = ::core::ptr::null_mut::<line_t>();
    let mut try_ok: boolean = 0;
    let mut good: boolean = 0;
    if (*actor).movedir == DI_NODIR as ::core::ffi::c_int {
        return false_0 as boolean;
    }
    if (*actor).movedir as ::core::ffi::c_uint >= 8 as ::core::ffi::c_uint {
        I_Error(
            b"Weird actor->movedir!\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    tryx = (*actor).x + (*(*actor).info).speed as fixed_t * xspeed[(*actor).movedir as usize];
    tryy = (*actor).y + (*(*actor).info).speed as fixed_t * yspeed[(*actor).movedir as usize];
    try_ok = P_TryMove(actor, tryx, tryy);
    if try_ok == 0 {
        if (*actor).flags & MF_FLOAT as ::core::ffi::c_int != 0 && floatok != 0 {
            if (*actor).z < tmfloorz {
                (*actor).z += FLOATSPEED;
            } else {
                (*actor).z -= FLOATSPEED;
            }
            (*actor).flags |= MF_INFLOAT as ::core::ffi::c_int;
            return true_0 as boolean;
        }
        if numspechit == 0 {
            return false_0 as boolean;
        }
        (*actor).movedir = DI_NODIR as ::core::ffi::c_int;
        good = false_0 as boolean;
        loop {
            let fresh0 = numspechit;
            numspechit = numspechit - 1;
            if !(fresh0 != 0) {
                break;
            }
            ld = spechit[numspechit as usize];
            if P_UseSpecialLine(actor, ld, 0 as ::core::ffi::c_int) != 0 {
                good = true_0 as boolean;
            }
        }
        return good;
    } else {
        (*actor).flags &= !(MF_INFLOAT as ::core::ffi::c_int);
    }
    if (*actor).flags & MF_FLOAT as ::core::ffi::c_int == 0 {
        (*actor).z = (*actor).floorz;
    }
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_TryWalk(mut actor: *mut mobj_t) -> boolean {
    if P_Move(actor) == 0 {
        return false_0 as boolean;
    }
    (*actor).movecount = P_Random() & 15 as ::core::ffi::c_int;
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_NewChaseDir(mut actor: *mut mobj_t) {
    let mut deltax: fixed_t = 0;
    let mut deltay: fixed_t = 0;
    let mut d: [dirtype_t; 3] = [DI_EAST; 3];
    let mut tdir: ::core::ffi::c_int = 0;
    let mut olddir: dirtype_t = DI_EAST;
    let mut turnaround: dirtype_t = DI_EAST;
    if (*actor).target.is_null() {
        I_Error(
            b"P_NewChaseDir: called with no target\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    olddir = (*actor).movedir as dirtype_t;
    turnaround = opposite[olddir as usize];
    deltax = (*(*actor).target).x - (*actor).x;
    deltay = (*(*actor).target).y - (*actor).y;
    if deltax > 10 as ::core::ffi::c_int * FRACUNIT {
        d[1 as ::core::ffi::c_int as usize] = DI_EAST;
    } else if deltax < -(10 as ::core::ffi::c_int) * FRACUNIT {
        d[1 as ::core::ffi::c_int as usize] = DI_WEST;
    } else {
        d[1 as ::core::ffi::c_int as usize] = DI_NODIR;
    }
    if deltay < -(10 as ::core::ffi::c_int) * FRACUNIT {
        d[2 as ::core::ffi::c_int as usize] = DI_SOUTH;
    } else if deltay > 10 as ::core::ffi::c_int * FRACUNIT {
        d[2 as ::core::ffi::c_int as usize] = DI_NORTH;
    } else {
        d[2 as ::core::ffi::c_int as usize] = DI_NODIR;
    }
    if d[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint
        != DI_NODIR as ::core::ffi::c_int as ::core::ffi::c_uint
        && d[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint
            != DI_NODIR as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*actor).movedir = diags[((((deltay < 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
            << 1 as ::core::ffi::c_int)
            + (deltax > 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
            as usize] as ::core::ffi::c_int;
        if (*actor).movedir != turnaround as ::core::ffi::c_int && P_TryWalk(actor) != 0 {
            return;
        }
    }
    if P_Random() > 200 as ::core::ffi::c_int
        || abs(deltay as ::core::ffi::c_int) > abs(deltax as ::core::ffi::c_int)
    {
        tdir = d[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
        d[1 as ::core::ffi::c_int as usize] = d[2 as ::core::ffi::c_int as usize];
        d[2 as ::core::ffi::c_int as usize] = tdir as dirtype_t;
    }
    if d[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint
        == turnaround as ::core::ffi::c_uint
    {
        d[1 as ::core::ffi::c_int as usize] = DI_NODIR;
    }
    if d[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint
        == turnaround as ::core::ffi::c_uint
    {
        d[2 as ::core::ffi::c_int as usize] = DI_NODIR;
    }
    if d[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint
        != DI_NODIR as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*actor).movedir = d[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
        if P_TryWalk(actor) != 0 {
            return;
        }
    }
    if d[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint
        != DI_NODIR as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*actor).movedir = d[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
        if P_TryWalk(actor) != 0 {
            return;
        }
    }
    if olddir as ::core::ffi::c_uint != DI_NODIR as ::core::ffi::c_int as ::core::ffi::c_uint {
        (*actor).movedir = olddir as ::core::ffi::c_int;
        if P_TryWalk(actor) != 0 {
            return;
        }
    }
    if P_Random() & 1 as ::core::ffi::c_int != 0 {
        tdir = DI_EAST as ::core::ffi::c_int;
        while tdir <= DI_SOUTHEAST as ::core::ffi::c_int {
            if tdir != turnaround as ::core::ffi::c_int {
                (*actor).movedir = tdir;
                if P_TryWalk(actor) != 0 {
                    return;
                }
            }
            tdir += 1;
        }
    } else {
        tdir = DI_SOUTHEAST as ::core::ffi::c_int;
        while tdir != DI_EAST as ::core::ffi::c_int - 1 as ::core::ffi::c_int {
            if tdir != turnaround as ::core::ffi::c_int {
                (*actor).movedir = tdir;
                if P_TryWalk(actor) != 0 {
                    return;
                }
            }
            tdir -= 1;
        }
    }
    if turnaround as ::core::ffi::c_uint != DI_NODIR as ::core::ffi::c_int as ::core::ffi::c_uint {
        (*actor).movedir = turnaround as ::core::ffi::c_int;
        if P_TryWalk(actor) != 0 {
            return;
        }
    }
    (*actor).movedir = DI_NODIR as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn P_LookForPlayers(
    mut actor: *mut mobj_t,
    mut allaround: boolean,
) -> boolean {
    let mut c: ::core::ffi::c_int = 0;
    let mut stop: ::core::ffi::c_int = 0;
    let mut player: *mut player_t = ::core::ptr::null_mut::<player_t>();
    let mut an: angle_t = 0;
    let mut dist: fixed_t = 0;
    c = 0 as ::core::ffi::c_int;
    stop = (*actor).lastlook - 1 as ::core::ffi::c_int & 3 as ::core::ffi::c_int;
    let mut current_block_9: u64;
    loop {
        if !(playeringame[(*actor).lastlook as usize] == 0) {
            let fresh1 = c;
            c = c + 1;
            if fresh1 == 2 as ::core::ffi::c_int || (*actor).lastlook == stop {
                return false_0 as boolean;
            }
            player = (&raw mut players as *mut player_t).offset((*actor).lastlook as isize)
                as *mut player_t;
            if !((*player).health <= 0 as ::core::ffi::c_int) {
                if !(P_CheckSight(actor, (*player).mo) == 0) {
                    if allaround == 0 {
                        an = R_PointToAngle2(
                            (*actor).x,
                            (*actor).y,
                            (*(*player).mo).x,
                            (*(*player).mo).y,
                        )
                        .wrapping_sub((*actor).angle);
                        if an > ANG90 as angle_t && an < ANG270 {
                            dist = P_AproxDistance(
                                (*(*player).mo).x - (*actor).x,
                                (*(*player).mo).y - (*actor).y,
                            );
                            if dist > MELEERANGE {
                                current_block_9 = 4644295000439058019;
                            } else {
                                current_block_9 = 8236137900636309791;
                            }
                        } else {
                            current_block_9 = 8236137900636309791;
                        }
                    } else {
                        current_block_9 = 8236137900636309791;
                    }
                    match current_block_9 {
                        4644295000439058019 => {}
                        _ => {
                            (*actor).target = (*player).mo as *mut mobj_s;
                            return true_0 as boolean;
                        }
                    }
                }
            }
        }
        (*actor).lastlook = (*actor).lastlook + 1 as ::core::ffi::c_int & 3 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_KeenDie(mut mo: *mut mobj_t) {
    let mut th: *mut thinker_t = ::core::ptr::null_mut::<thinker_t>();
    let mut mo2: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut junk: line_t = line_s {
        v1: ::core::ptr::null_mut::<vertex_t>(),
        v2: ::core::ptr::null_mut::<vertex_t>(),
        dx: 0,
        dy: 0,
        flags: 0,
        special: 0,
        tag: 0,
        sidenum: [0; 2],
        bbox: [0; 4],
        slopetype: ST_HORIZONTAL,
        frontsector: ::core::ptr::null_mut::<sector_t>(),
        backsector: ::core::ptr::null_mut::<sector_t>(),
        validcount: 0,
        specialdata: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    A_Fall(mo);
    th = thinkercap.next as *mut thinker_t;
    while th != &raw mut thinkercap {
        if !((*th).function.acp1
            != ::core::mem::transmute::<Option<unsafe extern "C" fn(*mut mobj_t) -> ()>, actionf_p1>(
                Some(P_MobjThinker as unsafe extern "C" fn(*mut mobj_t) -> ()),
            ))
        {
            mo2 = th as *mut mobj_t;
            if mo2 != mo
                && (*mo2).type_0 as ::core::ffi::c_uint == (*mo).type_0 as ::core::ffi::c_uint
                && (*mo2).health > 0 as ::core::ffi::c_int
            {
                return;
            }
        }
        th = (*th).next as *mut thinker_t;
    }
    junk.tag = 666 as ::core::ffi::c_short;
    EV_DoDoor(&raw mut junk, vld_open);
}
#[no_mangle]
pub unsafe extern "C" fn A_Look(mut actor: *mut mobj_t) {
    let mut current_block: u64;
    let mut targ: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    (*actor).threshold = 0 as ::core::ffi::c_int;
    targ = (*(*(*actor).subsector).sector).soundtarget;
    if !targ.is_null() && (*targ).flags & MF_SHOOTABLE as ::core::ffi::c_int != 0 {
        (*actor).target = targ as *mut mobj_s;
        if (*actor).flags & MF_AMBUSH as ::core::ffi::c_int != 0 {
            if P_CheckSight(actor, (*actor).target as *mut mobj_t) != 0 {
                current_block = 11593087753477431509;
            } else {
                current_block = 15619007995458559411;
            }
        } else {
            current_block = 11593087753477431509;
        }
    } else {
        current_block = 15619007995458559411;
    }
    match current_block {
        15619007995458559411 => {
            if P_LookForPlayers(actor, false_0 as boolean) == 0 {
                return;
            }
        }
        _ => {}
    }
    if (*(*actor).info).seesound != 0 {
        let mut sound: ::core::ffi::c_int = 0;
        match (*(*actor).info).seesound {
            36 | 37 | 38 => {
                sound = sfx_posit1 as ::core::ffi::c_int + P_Random() % 3 as ::core::ffi::c_int;
            }
            39 | 40 => {
                sound = sfx_bgsit1 as ::core::ffi::c_int + P_Random() % 2 as ::core::ffi::c_int;
            }
            _ => {
                sound = (*(*actor).info).seesound;
            }
        }
        if (*actor).type_0 as ::core::ffi::c_uint
            == MT_SPIDER as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*actor).type_0 as ::core::ffi::c_uint
                == MT_CYBORG as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            S_StartSound(NULL, sound);
        } else {
            S_StartSound(actor as *mut ::core::ffi::c_void, sound);
        }
    }
    P_SetMobjState(actor, (*(*actor).info).seestate as statenum_t);
}
#[no_mangle]
pub unsafe extern "C" fn A_Chase(mut actor: *mut mobj_t) {
    let mut delta: ::core::ffi::c_int = 0;
    if (*actor).reactiontime != 0 {
        (*actor).reactiontime -= 1;
    }
    if (*actor).threshold != 0 {
        if (*actor).target.is_null() || (*(*actor).target).health <= 0 as ::core::ffi::c_int {
            (*actor).threshold = 0 as ::core::ffi::c_int;
        } else {
            (*actor).threshold -= 1;
        }
    }
    if (*actor).movedir < 8 as ::core::ffi::c_int {
        (*actor).angle &= ((7 as ::core::ffi::c_int) << 29 as ::core::ffi::c_int) as angle_t;
        delta = (*actor)
            .angle
            .wrapping_sub(((*actor).movedir << 29 as ::core::ffi::c_int) as angle_t)
            as ::core::ffi::c_int;
        if delta > 0 as ::core::ffi::c_int {
            (*actor).angle = (*actor)
                .angle
                .wrapping_sub((ANG90 / 2 as ::core::ffi::c_int) as angle_t);
        } else if delta < 0 as ::core::ffi::c_int {
            (*actor).angle = (*actor)
                .angle
                .wrapping_add((ANG90 / 2 as ::core::ffi::c_int) as angle_t);
        }
    }
    if (*actor).target.is_null()
        || (*(*actor).target).flags & MF_SHOOTABLE as ::core::ffi::c_int == 0
    {
        if P_LookForPlayers(actor, true_0 as boolean) != 0 {
            return;
        }
        P_SetMobjState(actor, (*(*actor).info).spawnstate as statenum_t);
        return;
    }
    if (*actor).flags & MF_JUSTATTACKED as ::core::ffi::c_int != 0 {
        (*actor).flags &= !(MF_JUSTATTACKED as ::core::ffi::c_int);
        if gameskill as ::core::ffi::c_int != sk_nightmare as ::core::ffi::c_int && fastparm == 0 {
            P_NewChaseDir(actor);
        }
        return;
    }
    if (*(*actor).info).meleestate != 0 && P_CheckMeleeRange(actor) != 0 {
        if (*(*actor).info).attacksound != 0 {
            S_StartSound(
                actor as *mut ::core::ffi::c_void,
                (*(*actor).info).attacksound,
            );
        }
        P_SetMobjState(actor, (*(*actor).info).meleestate as statenum_t);
        return;
    }
    if (*(*actor).info).missilestate != 0 {
        if !((gameskill as ::core::ffi::c_int) < sk_nightmare as ::core::ffi::c_int
            && fastparm == 0
            && (*actor).movecount != 0)
        {
            if !(P_CheckMissileRange(actor) == 0) {
                P_SetMobjState(actor, (*(*actor).info).missilestate as statenum_t);
                (*actor).flags |= MF_JUSTATTACKED as ::core::ffi::c_int;
                return;
            }
        }
    }
    if netgame != 0
        && (*actor).threshold == 0
        && P_CheckSight(actor, (*actor).target as *mut mobj_t) == 0
    {
        if P_LookForPlayers(actor, true_0 as boolean) != 0 {
            return;
        }
    }
    (*actor).movecount -= 1;
    if (*actor).movecount < 0 as ::core::ffi::c_int || P_Move(actor) == 0 {
        P_NewChaseDir(actor);
    }
    if (*(*actor).info).activesound != 0 && P_Random() < 3 as ::core::ffi::c_int {
        S_StartSound(
            actor as *mut ::core::ffi::c_void,
            (*(*actor).info).activesound,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_FaceTarget(mut actor: *mut mobj_t) {
    if (*actor).target.is_null() {
        return;
    }
    (*actor).flags &= !(MF_AMBUSH as ::core::ffi::c_int);
    (*actor).angle = R_PointToAngle2(
        (*actor).x,
        (*actor).y,
        (*(*actor).target).x,
        (*(*actor).target).y,
    );
    if (*(*actor).target).flags & MF_SHADOW as ::core::ffi::c_int != 0 {
        (*actor).angle = (*actor)
            .angle
            .wrapping_add((P_Random() - P_Random() << 21 as ::core::ffi::c_int) as angle_t);
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_PosAttack(mut actor: *mut mobj_t) {
    let mut angle: ::core::ffi::c_int = 0;
    let mut damage: ::core::ffi::c_int = 0;
    let mut slope: ::core::ffi::c_int = 0;
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    angle = (*actor).angle as ::core::ffi::c_int;
    slope = P_AimLineAttack(actor, angle as angle_t, MISSILERANGE) as ::core::ffi::c_int;
    S_StartSound(
        actor as *mut ::core::ffi::c_void,
        sfx_pistol as ::core::ffi::c_int,
    );
    angle += P_Random() - P_Random() << 20 as ::core::ffi::c_int;
    damage =
        (P_Random() % 5 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) * 3 as ::core::ffi::c_int;
    P_LineAttack(
        actor,
        angle as angle_t,
        MISSILERANGE,
        slope as fixed_t,
        damage,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_SPosAttack(mut actor: *mut mobj_t) {
    let mut i: ::core::ffi::c_int = 0;
    let mut angle: ::core::ffi::c_int = 0;
    let mut bangle: ::core::ffi::c_int = 0;
    let mut damage: ::core::ffi::c_int = 0;
    let mut slope: ::core::ffi::c_int = 0;
    if (*actor).target.is_null() {
        return;
    }
    S_StartSound(
        actor as *mut ::core::ffi::c_void,
        sfx_shotgn as ::core::ffi::c_int,
    );
    A_FaceTarget(actor);
    bangle = (*actor).angle as ::core::ffi::c_int;
    slope = P_AimLineAttack(actor, bangle as angle_t, MISSILERANGE) as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < 3 as ::core::ffi::c_int {
        angle = bangle + (P_Random() - P_Random() << 20 as ::core::ffi::c_int);
        damage = (P_Random() % 5 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            * 3 as ::core::ffi::c_int;
        P_LineAttack(
            actor,
            angle as angle_t,
            MISSILERANGE,
            slope as fixed_t,
            damage,
        );
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_CPosAttack(mut actor: *mut mobj_t) {
    let mut angle: ::core::ffi::c_int = 0;
    let mut bangle: ::core::ffi::c_int = 0;
    let mut damage: ::core::ffi::c_int = 0;
    let mut slope: ::core::ffi::c_int = 0;
    if (*actor).target.is_null() {
        return;
    }
    S_StartSound(
        actor as *mut ::core::ffi::c_void,
        sfx_shotgn as ::core::ffi::c_int,
    );
    A_FaceTarget(actor);
    bangle = (*actor).angle as ::core::ffi::c_int;
    slope = P_AimLineAttack(actor, bangle as angle_t, MISSILERANGE) as ::core::ffi::c_int;
    angle = bangle + (P_Random() - P_Random() << 20 as ::core::ffi::c_int);
    damage =
        (P_Random() % 5 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) * 3 as ::core::ffi::c_int;
    P_LineAttack(
        actor,
        angle as angle_t,
        MISSILERANGE,
        slope as fixed_t,
        damage,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_CPosRefire(mut actor: *mut mobj_t) {
    A_FaceTarget(actor);
    if P_Random() < 40 as ::core::ffi::c_int {
        return;
    }
    if (*actor).target.is_null()
        || (*(*actor).target).health <= 0 as ::core::ffi::c_int
        || P_CheckSight(actor, (*actor).target as *mut mobj_t) == 0
    {
        P_SetMobjState(actor, (*(*actor).info).seestate as statenum_t);
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_SpidRefire(mut actor: *mut mobj_t) {
    A_FaceTarget(actor);
    if P_Random() < 10 as ::core::ffi::c_int {
        return;
    }
    if (*actor).target.is_null()
        || (*(*actor).target).health <= 0 as ::core::ffi::c_int
        || P_CheckSight(actor, (*actor).target as *mut mobj_t) == 0
    {
        P_SetMobjState(actor, (*(*actor).info).seestate as statenum_t);
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_BspiAttack(mut actor: *mut mobj_t) {
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    P_SpawnMissile(actor, (*actor).target as *mut mobj_t, MT_ARACHPLAZ);
}
#[no_mangle]
pub unsafe extern "C" fn A_TroopAttack(mut actor: *mut mobj_t) {
    let mut damage: ::core::ffi::c_int = 0;
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    if P_CheckMeleeRange(actor) != 0 {
        S_StartSound(
            actor as *mut ::core::ffi::c_void,
            sfx_claw as ::core::ffi::c_int,
        );
        damage = (P_Random() % 8 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            * 3 as ::core::ffi::c_int;
        P_DamageMobj((*actor).target as *mut mobj_t, actor, actor, damage);
        return;
    }
    P_SpawnMissile(actor, (*actor).target as *mut mobj_t, MT_TROOPSHOT);
}
#[no_mangle]
pub unsafe extern "C" fn A_SargAttack(mut actor: *mut mobj_t) {
    let mut damage: ::core::ffi::c_int = 0;
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    if P_CheckMeleeRange(actor) != 0 {
        damage = (P_Random() % 10 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            * 4 as ::core::ffi::c_int;
        P_DamageMobj((*actor).target as *mut mobj_t, actor, actor, damage);
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_HeadAttack(mut actor: *mut mobj_t) {
    let mut damage: ::core::ffi::c_int = 0;
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    if P_CheckMeleeRange(actor) != 0 {
        damage = (P_Random() % 6 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            * 10 as ::core::ffi::c_int;
        P_DamageMobj((*actor).target as *mut mobj_t, actor, actor, damage);
        return;
    }
    P_SpawnMissile(actor, (*actor).target as *mut mobj_t, MT_HEADSHOT);
}
#[no_mangle]
pub unsafe extern "C" fn A_CyberAttack(mut actor: *mut mobj_t) {
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    P_SpawnMissile(actor, (*actor).target as *mut mobj_t, MT_ROCKET);
}
#[no_mangle]
pub unsafe extern "C" fn A_BruisAttack(mut actor: *mut mobj_t) {
    let mut damage: ::core::ffi::c_int = 0;
    if (*actor).target.is_null() {
        return;
    }
    if P_CheckMeleeRange(actor) != 0 {
        S_StartSound(
            actor as *mut ::core::ffi::c_void,
            sfx_claw as ::core::ffi::c_int,
        );
        damage = (P_Random() % 8 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            * 10 as ::core::ffi::c_int;
        P_DamageMobj((*actor).target as *mut mobj_t, actor, actor, damage);
        return;
    }
    P_SpawnMissile(actor, (*actor).target as *mut mobj_t, MT_BRUISERSHOT);
}
#[no_mangle]
pub unsafe extern "C" fn A_SkelMissile(mut actor: *mut mobj_t) {
    let mut mo: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    (*actor).z += 16 as ::core::ffi::c_int * FRACUNIT;
    mo = P_SpawnMissile(actor, (*actor).target as *mut mobj_t, MT_TRACER);
    (*actor).z -= 16 as ::core::ffi::c_int * FRACUNIT;
    (*mo).x += (*mo).momx;
    (*mo).y += (*mo).momy;
    (*mo).tracer = (*actor).target;
}
#[no_mangle]
pub static mut TRACEANGLE: ::core::ffi::c_int = 0xc000000 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn A_Tracer(mut actor: *mut mobj_t) {
    let mut exact: angle_t = 0;
    let mut dist: fixed_t = 0;
    let mut slope: fixed_t = 0;
    let mut dest: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut th: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    if gametic & 3 as ::core::ffi::c_int != 0 {
        return;
    }
    P_SpawnPuff((*actor).x, (*actor).y, (*actor).z);
    th = P_SpawnMobj(
        (*actor).x - (*actor).momx,
        (*actor).y - (*actor).momy,
        (*actor).z,
        MT_SMOKE,
    );
    (*th).momz = FRACUNIT as fixed_t;
    (*th).tics -= P_Random() & 3 as ::core::ffi::c_int;
    if (*th).tics < 1 as ::core::ffi::c_int {
        (*th).tics = 1 as ::core::ffi::c_int;
    }
    dest = (*actor).tracer as *mut mobj_t;
    if dest.is_null() || (*dest).health <= 0 as ::core::ffi::c_int {
        return;
    }
    exact = R_PointToAngle2((*actor).x, (*actor).y, (*dest).x, (*dest).y);
    if exact != (*actor).angle {
        if exact.wrapping_sub((*actor).angle) > 0x80000000 as ::core::ffi::c_uint {
            (*actor).angle = (*actor).angle.wrapping_sub(TRACEANGLE as angle_t);
            if exact.wrapping_sub((*actor).angle) < 0x80000000 as ::core::ffi::c_uint {
                (*actor).angle = exact;
            }
        } else {
            (*actor).angle = (*actor).angle.wrapping_add(TRACEANGLE as angle_t);
            if exact.wrapping_sub((*actor).angle) > 0x80000000 as ::core::ffi::c_uint {
                (*actor).angle = exact;
            }
        }
    }
    exact = (*actor).angle >> ANGLETOFINESHIFT;
    (*actor).momx = FixedMul(
        (*(*actor).info).speed as fixed_t,
        *finecosine.offset(exact as isize),
    );
    (*actor).momy = FixedMul((*(*actor).info).speed as fixed_t, finesine[exact as usize]);
    dist = P_AproxDistance((*dest).x - (*actor).x, (*dest).y - (*actor).y);
    dist = (dist as ::core::ffi::c_int / (*(*actor).info).speed) as fixed_t;
    if dist < 1 as ::core::ffi::c_int {
        dist = 1 as ::core::ffi::c_int as fixed_t;
    }
    slope = ((*dest).z + 40 as fixed_t * FRACUNIT - (*actor).z) / dist;
    if slope < (*actor).momz {
        (*actor).momz -= FRACUNIT / 8 as ::core::ffi::c_int;
    } else {
        (*actor).momz += FRACUNIT / 8 as ::core::ffi::c_int;
    };
}
#[no_mangle]
pub unsafe extern "C" fn A_SkelWhoosh(mut actor: *mut mobj_t) {
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    S_StartSound(
        actor as *mut ::core::ffi::c_void,
        sfx_skeswg as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_SkelFist(mut actor: *mut mobj_t) {
    let mut damage: ::core::ffi::c_int = 0;
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    if P_CheckMeleeRange(actor) != 0 {
        damage = (P_Random() % 10 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            * 6 as ::core::ffi::c_int;
        S_StartSound(
            actor as *mut ::core::ffi::c_void,
            sfx_skepch as ::core::ffi::c_int,
        );
        P_DamageMobj((*actor).target as *mut mobj_t, actor, actor, damage);
    }
}
#[no_mangle]
pub static mut corpsehit: *mut mobj_t = ::core::ptr::null::<mobj_t>() as *mut mobj_t;
#[no_mangle]
pub static mut vileobj: *mut mobj_t = ::core::ptr::null::<mobj_t>() as *mut mobj_t;
#[no_mangle]
pub static mut viletryx: fixed_t = 0;
#[no_mangle]
pub static mut viletryy: fixed_t = 0;
#[no_mangle]
pub unsafe extern "C" fn PIT_VileCheck(mut thing: *mut mobj_t) -> boolean {
    let mut maxdist: ::core::ffi::c_int = 0;
    let mut check: boolean = 0;
    if (*thing).flags & MF_CORPSE as ::core::ffi::c_int == 0 {
        return true_0 as boolean;
    }
    if (*thing).tics != -(1 as ::core::ffi::c_int) {
        return true_0 as boolean;
    }
    if (*(*thing).info).raisestate == S_NULL as ::core::ffi::c_int {
        return true_0 as boolean;
    }
    maxdist = (*(*thing).info).radius + mobjinfo[MT_VILE as ::core::ffi::c_int as usize].radius;
    if abs((*thing).x as ::core::ffi::c_int - viletryx as ::core::ffi::c_int) > maxdist
        || abs((*thing).y as ::core::ffi::c_int - viletryy as ::core::ffi::c_int) > maxdist
    {
        return true_0 as boolean;
    }
    corpsehit = thing;
    (*corpsehit).momy = 0 as ::core::ffi::c_int as fixed_t;
    (*corpsehit).momx = (*corpsehit).momy;
    (*corpsehit).height <<= 2 as ::core::ffi::c_int;
    check = P_CheckPosition(corpsehit, (*corpsehit).x, (*corpsehit).y);
    (*corpsehit).height >>= 2 as ::core::ffi::c_int;
    if check == 0 {
        return true_0 as boolean;
    }
    return false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn A_VileChase(mut actor: *mut mobj_t) {
    let mut xl: ::core::ffi::c_int = 0;
    let mut xh: ::core::ffi::c_int = 0;
    let mut yl: ::core::ffi::c_int = 0;
    let mut yh: ::core::ffi::c_int = 0;
    let mut bx: ::core::ffi::c_int = 0;
    let mut by: ::core::ffi::c_int = 0;
    let mut info: *mut mobjinfo_t = ::core::ptr::null_mut::<mobjinfo_t>();
    let mut temp: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    if (*actor).movedir != DI_NODIR as ::core::ffi::c_int {
        viletryx =
            (*actor).x + (*(*actor).info).speed as fixed_t * xspeed[(*actor).movedir as usize];
        viletryy =
            (*actor).y + (*(*actor).info).speed as fixed_t * yspeed[(*actor).movedir as usize];
        xl = viletryx as ::core::ffi::c_int
            - bmaporgx as ::core::ffi::c_int
            - 32 as ::core::ffi::c_int * FRACUNIT * 2 as ::core::ffi::c_int
            >> MAPBLOCKSHIFT;
        xh = viletryx as ::core::ffi::c_int - bmaporgx as ::core::ffi::c_int
            + 32 as ::core::ffi::c_int * FRACUNIT * 2 as ::core::ffi::c_int
            >> MAPBLOCKSHIFT;
        yl = viletryy as ::core::ffi::c_int
            - bmaporgy as ::core::ffi::c_int
            - 32 as ::core::ffi::c_int * FRACUNIT * 2 as ::core::ffi::c_int
            >> MAPBLOCKSHIFT;
        yh = viletryy as ::core::ffi::c_int - bmaporgy as ::core::ffi::c_int
            + 32 as ::core::ffi::c_int * FRACUNIT * 2 as ::core::ffi::c_int
            >> MAPBLOCKSHIFT;
        vileobj = actor;
        bx = xl;
        while bx <= xh {
            by = yl;
            while by <= yh {
                if P_BlockThingsIterator(
                    bx,
                    by,
                    Some(PIT_VileCheck as unsafe extern "C" fn(*mut mobj_t) -> boolean),
                ) == 0
                {
                    temp = (*actor).target as *mut mobj_t;
                    (*actor).target = corpsehit as *mut mobj_s;
                    A_FaceTarget(actor);
                    (*actor).target = temp as *mut mobj_s;
                    P_SetMobjState(actor, S_VILE_HEAL1);
                    S_StartSound(
                        corpsehit as *mut ::core::ffi::c_void,
                        sfx_slop as ::core::ffi::c_int,
                    );
                    info = (*corpsehit).info;
                    P_SetMobjState(corpsehit, (*info).raisestate as statenum_t);
                    (*corpsehit).height <<= 2 as ::core::ffi::c_int;
                    (*corpsehit).flags = (*info).flags;
                    (*corpsehit).health = (*info).spawnhealth;
                    (*corpsehit).target = ::core::ptr::null_mut::<mobj_s>();
                    return;
                }
                by += 1;
            }
            bx += 1;
        }
    }
    A_Chase(actor);
}
#[no_mangle]
pub unsafe extern "C" fn A_VileStart(mut actor: *mut mobj_t) {
    S_StartSound(
        actor as *mut ::core::ffi::c_void,
        sfx_vilatk as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_StartFire(mut actor: *mut mobj_t) {
    S_StartSound(
        actor as *mut ::core::ffi::c_void,
        sfx_flamst as ::core::ffi::c_int,
    );
    A_Fire(actor);
}
#[no_mangle]
pub unsafe extern "C" fn A_FireCrackle(mut actor: *mut mobj_t) {
    S_StartSound(
        actor as *mut ::core::ffi::c_void,
        sfx_flame as ::core::ffi::c_int,
    );
    A_Fire(actor);
}
#[no_mangle]
pub unsafe extern "C" fn A_Fire(mut actor: *mut mobj_t) {
    let mut dest: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut target: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut an: ::core::ffi::c_uint = 0;
    dest = (*actor).tracer as *mut mobj_t;
    if dest.is_null() {
        return;
    }
    target = P_SubstNullMobj((*actor).target as *mut mobj_t);
    if P_CheckSight(target, dest) == 0 {
        return;
    }
    an = ((*dest).angle >> ANGLETOFINESHIFT) as ::core::ffi::c_uint;
    P_UnsetThingPosition(actor);
    (*actor).x = (*dest).x + FixedMul(24 as fixed_t * FRACUNIT, *finecosine.offset(an as isize));
    (*actor).y = (*dest).y + FixedMul(24 as fixed_t * FRACUNIT, finesine[an as usize]);
    (*actor).z = (*dest).z;
    P_SetThingPosition(actor);
}
#[no_mangle]
pub unsafe extern "C" fn A_VileTarget(mut actor: *mut mobj_t) {
    let mut fog: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    fog = P_SpawnMobj(
        (*(*actor).target).x,
        (*(*actor).target).x,
        (*(*actor).target).z,
        MT_FIRE,
    );
    (*actor).tracer = fog as *mut mobj_s;
    (*fog).target = actor as *mut mobj_s;
    (*fog).tracer = (*actor).target;
    A_Fire(fog);
}
#[no_mangle]
pub unsafe extern "C" fn A_VileAttack(mut actor: *mut mobj_t) {
    let mut fire: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut an: ::core::ffi::c_int = 0;
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    if P_CheckSight(actor, (*actor).target as *mut mobj_t) == 0 {
        return;
    }
    S_StartSound(
        actor as *mut ::core::ffi::c_void,
        sfx_barexp as ::core::ffi::c_int,
    );
    P_DamageMobj(
        (*actor).target as *mut mobj_t,
        actor,
        actor,
        20 as ::core::ffi::c_int,
    );
    (*(*actor).target).momz =
        (1000 as ::core::ffi::c_int * FRACUNIT / (*(*(*actor).target).info).mass) as fixed_t;
    an = ((*actor).angle >> ANGLETOFINESHIFT) as ::core::ffi::c_int;
    fire = (*actor).tracer as *mut mobj_t;
    if fire.is_null() {
        return;
    }
    (*fire).x =
        (*(*actor).target).x - FixedMul(24 as fixed_t * FRACUNIT, *finecosine.offset(an as isize));
    (*fire).y = (*(*actor).target).y - FixedMul(24 as fixed_t * FRACUNIT, finesine[an as usize]);
    P_RadiusAttack(fire, actor, 70 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn A_FatRaise(mut actor: *mut mobj_t) {
    A_FaceTarget(actor);
    S_StartSound(
        actor as *mut ::core::ffi::c_void,
        sfx_manatk as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_FatAttack1(mut actor: *mut mobj_t) {
    let mut mo: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut target: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut an: ::core::ffi::c_int = 0;
    A_FaceTarget(actor);
    (*actor).angle = (*actor).angle.wrapping_add(FATSPREAD as angle_t);
    target = P_SubstNullMobj((*actor).target as *mut mobj_t);
    P_SpawnMissile(actor, target, MT_FATSHOT);
    mo = P_SpawnMissile(actor, target, MT_FATSHOT);
    (*mo).angle = (*mo).angle.wrapping_add(FATSPREAD as angle_t);
    an = ((*mo).angle >> ANGLETOFINESHIFT) as ::core::ffi::c_int;
    (*mo).momx = FixedMul(
        (*(*mo).info).speed as fixed_t,
        *finecosine.offset(an as isize),
    );
    (*mo).momy = FixedMul((*(*mo).info).speed as fixed_t, finesine[an as usize]);
}
#[no_mangle]
pub unsafe extern "C" fn A_FatAttack2(mut actor: *mut mobj_t) {
    let mut mo: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut target: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut an: ::core::ffi::c_int = 0;
    A_FaceTarget(actor);
    (*actor).angle = (*actor).angle.wrapping_sub(FATSPREAD as angle_t);
    target = P_SubstNullMobj((*actor).target as *mut mobj_t);
    P_SpawnMissile(actor, target, MT_FATSHOT);
    mo = P_SpawnMissile(actor, target, MT_FATSHOT);
    (*mo).angle = (*mo)
        .angle
        .wrapping_sub((FATSPREAD * 2 as ::core::ffi::c_int) as angle_t);
    an = ((*mo).angle >> ANGLETOFINESHIFT) as ::core::ffi::c_int;
    (*mo).momx = FixedMul(
        (*(*mo).info).speed as fixed_t,
        *finecosine.offset(an as isize),
    );
    (*mo).momy = FixedMul((*(*mo).info).speed as fixed_t, finesine[an as usize]);
}
#[no_mangle]
pub unsafe extern "C" fn A_FatAttack3(mut actor: *mut mobj_t) {
    let mut mo: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut target: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut an: ::core::ffi::c_int = 0;
    A_FaceTarget(actor);
    target = P_SubstNullMobj((*actor).target as *mut mobj_t);
    mo = P_SpawnMissile(actor, target, MT_FATSHOT);
    (*mo).angle = (*mo)
        .angle
        .wrapping_sub((FATSPREAD / 2 as ::core::ffi::c_int) as angle_t);
    an = ((*mo).angle >> ANGLETOFINESHIFT) as ::core::ffi::c_int;
    (*mo).momx = FixedMul(
        (*(*mo).info).speed as fixed_t,
        *finecosine.offset(an as isize),
    );
    (*mo).momy = FixedMul((*(*mo).info).speed as fixed_t, finesine[an as usize]);
    mo = P_SpawnMissile(actor, target, MT_FATSHOT);
    (*mo).angle = (*mo)
        .angle
        .wrapping_add((FATSPREAD / 2 as ::core::ffi::c_int) as angle_t);
    an = ((*mo).angle >> ANGLETOFINESHIFT) as ::core::ffi::c_int;
    (*mo).momx = FixedMul(
        (*(*mo).info).speed as fixed_t,
        *finecosine.offset(an as isize),
    );
    (*mo).momy = FixedMul((*(*mo).info).speed as fixed_t, finesine[an as usize]);
}
#[no_mangle]
pub unsafe extern "C" fn A_SkullAttack(mut actor: *mut mobj_t) {
    let mut dest: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut an: angle_t = 0;
    let mut dist: ::core::ffi::c_int = 0;
    if (*actor).target.is_null() {
        return;
    }
    dest = (*actor).target as *mut mobj_t;
    (*actor).flags |= MF_SKULLFLY as ::core::ffi::c_int;
    S_StartSound(
        actor as *mut ::core::ffi::c_void,
        (*(*actor).info).attacksound,
    );
    A_FaceTarget(actor);
    an = (*actor).angle >> ANGLETOFINESHIFT;
    (*actor).momx = FixedMul(SKULLSPEED, *finecosine.offset(an as isize));
    (*actor).momy = FixedMul(SKULLSPEED, finesine[an as usize]);
    dist = P_AproxDistance((*dest).x - (*actor).x, (*dest).y - (*actor).y) as ::core::ffi::c_int;
    dist = dist / SKULLSPEED;
    if dist < 1 as ::core::ffi::c_int {
        dist = 1 as ::core::ffi::c_int;
    }
    (*actor).momz = (((*dest).z as ::core::ffi::c_int
        + ((*dest).height as ::core::ffi::c_int >> 1 as ::core::ffi::c_int)
        - (*actor).z as ::core::ffi::c_int)
        / dist) as fixed_t;
}
#[no_mangle]
pub unsafe extern "C" fn A_PainShootSkull(mut actor: *mut mobj_t, mut angle: angle_t) {
    let mut x: fixed_t = 0;
    let mut y: fixed_t = 0;
    let mut z: fixed_t = 0;
    let mut newmobj: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut an: angle_t = 0;
    let mut prestep: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut currentthinker: *mut thinker_t = ::core::ptr::null_mut::<thinker_t>();
    count = 0 as ::core::ffi::c_int;
    currentthinker = thinkercap.next as *mut thinker_t;
    while currentthinker != &raw mut thinkercap {
        if (*currentthinker).function.acp1
            == ::core::mem::transmute::<Option<unsafe extern "C" fn(*mut mobj_t) -> ()>, actionf_p1>(
                Some(P_MobjThinker as unsafe extern "C" fn(*mut mobj_t) -> ()),
            )
            && (*(currentthinker as *mut mobj_t)).type_0 as ::core::ffi::c_uint
                == MT_SKULL as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            count += 1;
        }
        currentthinker = (*currentthinker).next as *mut thinker_t;
    }
    if count > 20 as ::core::ffi::c_int {
        return;
    }
    an = angle >> ANGLETOFINESHIFT;
    prestep = 4 as ::core::ffi::c_int * FRACUNIT
        + 3 as ::core::ffi::c_int
            * ((*(*actor).info).radius + mobjinfo[MT_SKULL as ::core::ffi::c_int as usize].radius)
            / 2 as ::core::ffi::c_int;
    x = (*actor).x + FixedMul(prestep as fixed_t, *finecosine.offset(an as isize));
    y = (*actor).y + FixedMul(prestep as fixed_t, finesine[an as usize]);
    z = ((*actor).z as ::core::ffi::c_int + 8 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    newmobj = P_SpawnMobj(x, y, z, MT_SKULL);
    if P_TryMove(newmobj, (*newmobj).x, (*newmobj).y) == 0 {
        P_DamageMobj(newmobj, actor, actor, 10000 as ::core::ffi::c_int);
        return;
    }
    (*newmobj).target = (*actor).target;
    A_SkullAttack(newmobj);
}
#[no_mangle]
pub unsafe extern "C" fn A_PainAttack(mut actor: *mut mobj_t) {
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    A_PainShootSkull(actor, (*actor).angle);
}
#[no_mangle]
pub unsafe extern "C" fn A_PainDie(mut actor: *mut mobj_t) {
    A_Fall(actor);
    A_PainShootSkull(actor, (*actor).angle.wrapping_add(ANG90 as angle_t));
    A_PainShootSkull(actor, (*actor).angle.wrapping_add(ANG180));
    A_PainShootSkull(actor, (*actor).angle.wrapping_add(ANG270));
}
#[no_mangle]
pub unsafe extern "C" fn A_Scream(mut actor: *mut mobj_t) {
    let mut sound: ::core::ffi::c_int = 0;
    match (*(*actor).info).deathsound {
        0 => return,
        59 | 60 | 61 => {
            sound = sfx_podth1 as ::core::ffi::c_int + P_Random() % 3 as ::core::ffi::c_int;
        }
        62 | 63 => {
            sound = sfx_bgdth1 as ::core::ffi::c_int + P_Random() % 2 as ::core::ffi::c_int;
        }
        _ => {
            sound = (*(*actor).info).deathsound;
        }
    }
    if (*actor).type_0 as ::core::ffi::c_uint
        == MT_SPIDER as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*actor).type_0 as ::core::ffi::c_uint
            == MT_CYBORG as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        S_StartSound(NULL, sound);
    } else {
        S_StartSound(actor as *mut ::core::ffi::c_void, sound);
    };
}
#[no_mangle]
pub unsafe extern "C" fn A_XScream(mut actor: *mut mobj_t) {
    S_StartSound(
        actor as *mut ::core::ffi::c_void,
        sfx_slop as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_Pain(mut actor: *mut mobj_t) {
    if (*(*actor).info).painsound != 0 {
        S_StartSound(
            actor as *mut ::core::ffi::c_void,
            (*(*actor).info).painsound,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_Fall(mut actor: *mut mobj_t) {
    (*actor).flags &= !(MF_SOLID as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn A_Explode(mut thingy: *mut mobj_t) {
    P_RadiusAttack(
        thingy,
        (*thingy).target as *mut mobj_t,
        128 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn CheckBossEnd(mut motype: mobjtype_t) -> boolean {
    if (gameversion as ::core::ffi::c_uint)
        < exe_ultimate as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if gamemap != 8 as ::core::ffi::c_int {
            return false_0 as boolean;
        }
        if motype as ::core::ffi::c_uint == MT_BRUISER as ::core::ffi::c_int as ::core::ffi::c_uint
            && gameepisode != 1 as ::core::ffi::c_int
        {
            return false_0 as boolean;
        }
        return true_0 as boolean;
    } else {
        match gameepisode {
            1 => {
                return (gamemap == 8 as ::core::ffi::c_int
                    && motype as ::core::ffi::c_uint
                        == MT_BRUISER as ::core::ffi::c_int as ::core::ffi::c_uint)
                    as ::core::ffi::c_int as boolean;
            }
            2 => {
                return (gamemap == 8 as ::core::ffi::c_int
                    && motype as ::core::ffi::c_uint
                        == MT_CYBORG as ::core::ffi::c_int as ::core::ffi::c_uint)
                    as ::core::ffi::c_int as boolean;
            }
            3 => {
                return (gamemap == 8 as ::core::ffi::c_int
                    && motype as ::core::ffi::c_uint
                        == MT_SPIDER as ::core::ffi::c_int as ::core::ffi::c_uint)
                    as ::core::ffi::c_int as boolean;
            }
            4 => {
                return (gamemap == 6 as ::core::ffi::c_int
                    && motype as ::core::ffi::c_uint
                        == MT_CYBORG as ::core::ffi::c_int as ::core::ffi::c_uint
                    || gamemap == 8 as ::core::ffi::c_int
                        && motype as ::core::ffi::c_uint
                            == MT_SPIDER as ::core::ffi::c_int as ::core::ffi::c_uint)
                    as ::core::ffi::c_int as boolean;
            }
            _ => {
                return (gamemap == 8 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean;
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn A_BossDeath(mut mo: *mut mobj_t) {
    let mut th: *mut thinker_t = ::core::ptr::null_mut::<thinker_t>();
    let mut mo2: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut junk: line_t = line_s {
        v1: ::core::ptr::null_mut::<vertex_t>(),
        v2: ::core::ptr::null_mut::<vertex_t>(),
        dx: 0,
        dy: 0,
        flags: 0,
        special: 0,
        tag: 0,
        sidenum: [0; 2],
        bbox: [0; 4],
        slopetype: ST_HORIZONTAL,
        frontsector: ::core::ptr::null_mut::<sector_t>(),
        backsector: ::core::ptr::null_mut::<sector_t>(),
        validcount: 0,
        specialdata: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let mut i: ::core::ffi::c_int = 0;
    if gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        if gamemap != 7 as ::core::ffi::c_int {
            return;
        }
        if (*mo).type_0 as ::core::ffi::c_uint
            != MT_FATSO as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*mo).type_0 as ::core::ffi::c_uint
                != MT_BABY as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return;
        }
    } else if CheckBossEnd((*mo).type_0) == 0 {
        return;
    }
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if playeringame[i as usize] != 0 && players[i as usize].health > 0 as ::core::ffi::c_int {
            break;
        }
        i += 1;
    }
    if i == MAXPLAYERS {
        return;
    }
    th = thinkercap.next as *mut thinker_t;
    while th != &raw mut thinkercap {
        if !((*th).function.acp1
            != ::core::mem::transmute::<Option<unsafe extern "C" fn(*mut mobj_t) -> ()>, actionf_p1>(
                Some(P_MobjThinker as unsafe extern "C" fn(*mut mobj_t) -> ()),
            ))
        {
            mo2 = th as *mut mobj_t;
            if mo2 != mo
                && (*mo2).type_0 as ::core::ffi::c_uint == (*mo).type_0 as ::core::ffi::c_uint
                && (*mo2).health > 0 as ::core::ffi::c_int
            {
                return;
            }
        }
        th = (*th).next as *mut thinker_t;
    }
    if gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        if gamemap == 7 as ::core::ffi::c_int {
            if (*mo).type_0 as ::core::ffi::c_uint
                == MT_FATSO as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                junk.tag = 666 as ::core::ffi::c_short;
                EV_DoFloor(&raw mut junk, lowerFloorToLowest);
                return;
            }
            if (*mo).type_0 as ::core::ffi::c_uint
                == MT_BABY as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                junk.tag = 667 as ::core::ffi::c_short;
                EV_DoFloor(&raw mut junk, raiseToTexture);
                return;
            }
        }
    } else {
        match gameepisode {
            1 => {
                junk.tag = 666 as ::core::ffi::c_short;
                EV_DoFloor(&raw mut junk, lowerFloorToLowest);
                return;
            }
            4 => match gamemap {
                6 => {
                    junk.tag = 666 as ::core::ffi::c_short;
                    EV_DoDoor(&raw mut junk, vld_blazeOpen);
                    return;
                }
                8 => {
                    junk.tag = 666 as ::core::ffi::c_short;
                    EV_DoFloor(&raw mut junk, lowerFloorToLowest);
                    return;
                }
                _ => {}
            },
            _ => {}
        }
    }
    G_ExitLevel();
}
#[no_mangle]
pub unsafe extern "C" fn A_Hoof(mut mo: *mut mobj_t) {
    S_StartSound(
        mo as *mut ::core::ffi::c_void,
        sfx_hoof as ::core::ffi::c_int,
    );
    A_Chase(mo);
}
#[no_mangle]
pub unsafe extern "C" fn A_Metal(mut mo: *mut mobj_t) {
    S_StartSound(
        mo as *mut ::core::ffi::c_void,
        sfx_metal as ::core::ffi::c_int,
    );
    A_Chase(mo);
}
#[no_mangle]
pub unsafe extern "C" fn A_BabyMetal(mut mo: *mut mobj_t) {
    S_StartSound(
        mo as *mut ::core::ffi::c_void,
        sfx_bspwlk as ::core::ffi::c_int,
    );
    A_Chase(mo);
}
#[no_mangle]
pub unsafe extern "C" fn A_OpenShotgun2(mut player: *mut player_t, mut psp: *mut pspdef_t) {
    S_StartSound(
        (*player).mo as *mut ::core::ffi::c_void,
        sfx_dbopn as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_LoadShotgun2(mut player: *mut player_t, mut psp: *mut pspdef_t) {
    S_StartSound(
        (*player).mo as *mut ::core::ffi::c_void,
        sfx_dbload as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_CloseShotgun2(mut player: *mut player_t, mut psp: *mut pspdef_t) {
    S_StartSound(
        (*player).mo as *mut ::core::ffi::c_void,
        sfx_dbcls as ::core::ffi::c_int,
    );
    A_ReFire(player, psp);
}
#[no_mangle]
pub static mut braintargets: [*mut mobj_t; 32] = [::core::ptr::null::<mobj_t>() as *mut mobj_t; 32];
#[no_mangle]
pub static mut numbraintargets: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut braintargeton: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn A_BrainAwake(mut mo: *mut mobj_t) {
    let mut thinker: *mut thinker_t = ::core::ptr::null_mut::<thinker_t>();
    let mut m: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    numbraintargets = 0 as ::core::ffi::c_int;
    braintargeton = 0 as ::core::ffi::c_int;
    thinker = thinkercap.next as *mut thinker_t;
    thinker = thinkercap.next as *mut thinker_t;
    while thinker != &raw mut thinkercap {
        if !((*thinker).function.acp1
            != ::core::mem::transmute::<Option<unsafe extern "C" fn(*mut mobj_t) -> ()>, actionf_p1>(
                Some(P_MobjThinker as unsafe extern "C" fn(*mut mobj_t) -> ()),
            ))
        {
            m = thinker as *mut mobj_t;
            if (*m).type_0 as ::core::ffi::c_uint
                == MT_BOSSTARGET as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                braintargets[numbraintargets as usize] = m;
                numbraintargets += 1;
            }
        }
        thinker = (*thinker).next as *mut thinker_t;
    }
    S_StartSound(NULL, sfx_bossit as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn A_BrainPain(mut mo: *mut mobj_t) {
    S_StartSound(NULL, sfx_bospn as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn A_BrainScream(mut mo: *mut mobj_t) {
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut z: ::core::ffi::c_int = 0;
    let mut th: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    x = (*mo).x as ::core::ffi::c_int - 196 as ::core::ffi::c_int * FRACUNIT;
    while x < (*mo).x as ::core::ffi::c_int + 320 as ::core::ffi::c_int * FRACUNIT {
        y = (*mo).y as ::core::ffi::c_int - 320 as ::core::ffi::c_int * FRACUNIT;
        z = 128 as ::core::ffi::c_int + P_Random() * 2 as ::core::ffi::c_int * FRACUNIT;
        th = P_SpawnMobj(x as fixed_t, y as fixed_t, z as fixed_t, MT_ROCKET);
        (*th).momz = (P_Random() * 512 as ::core::ffi::c_int) as fixed_t;
        P_SetMobjState(th, S_BRAINEXPLODE1);
        (*th).tics -= P_Random() & 7 as ::core::ffi::c_int;
        if (*th).tics < 1 as ::core::ffi::c_int {
            (*th).tics = 1 as ::core::ffi::c_int;
        }
        x += FRACUNIT * 8 as ::core::ffi::c_int;
    }
    S_StartSound(NULL, sfx_bosdth as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn A_BrainExplode(mut mo: *mut mobj_t) {
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut z: ::core::ffi::c_int = 0;
    let mut th: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    x = (*mo).x as ::core::ffi::c_int + (P_Random() - P_Random()) * 2048 as ::core::ffi::c_int;
    y = (*mo).y as ::core::ffi::c_int;
    z = 128 as ::core::ffi::c_int + P_Random() * 2 as ::core::ffi::c_int * FRACUNIT;
    th = P_SpawnMobj(x as fixed_t, y as fixed_t, z as fixed_t, MT_ROCKET);
    (*th).momz = (P_Random() * 512 as ::core::ffi::c_int) as fixed_t;
    P_SetMobjState(th, S_BRAINEXPLODE1);
    (*th).tics -= P_Random() & 7 as ::core::ffi::c_int;
    if (*th).tics < 1 as ::core::ffi::c_int {
        (*th).tics = 1 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_BrainDie(mut mo: *mut mobj_t) {
    G_ExitLevel();
}
#[no_mangle]
pub unsafe extern "C" fn A_BrainSpit(mut mo: *mut mobj_t) {
    let mut targ: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut newmobj: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    static mut easy: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    easy ^= 1 as ::core::ffi::c_int;
    if gameskill as ::core::ffi::c_int <= sk_easy as ::core::ffi::c_int && easy == 0 {
        return;
    }
    targ = braintargets[braintargeton as usize];
    braintargeton = (braintargeton + 1 as ::core::ffi::c_int) % numbraintargets;
    newmobj = P_SpawnMissile(mo, targ, MT_SPAWNSHOT);
    (*newmobj).target = targ as *mut mobj_s;
    (*newmobj).reactiontime = ((*targ).y as ::core::ffi::c_int - (*mo).y as ::core::ffi::c_int)
        / (*newmobj).momy as ::core::ffi::c_int
        / (*(*newmobj).state).tics;
    S_StartSound(NULL, sfx_bospit as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn A_SpawnSound(mut mo: *mut mobj_t) {
    S_StartSound(
        mo as *mut ::core::ffi::c_void,
        sfx_boscub as ::core::ffi::c_int,
    );
    A_SpawnFly(mo);
}
#[no_mangle]
pub unsafe extern "C" fn A_SpawnFly(mut mo: *mut mobj_t) {
    let mut newmobj: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut fog: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut targ: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut r: ::core::ffi::c_int = 0;
    let mut type_0: mobjtype_t = MT_PLAYER;
    (*mo).reactiontime -= 1;
    if (*mo).reactiontime != 0 {
        return;
    }
    targ = P_SubstNullMobj((*mo).target as *mut mobj_t);
    fog = P_SpawnMobj((*targ).x, (*targ).y, (*targ).z, MT_SPAWNFIRE);
    S_StartSound(
        fog as *mut ::core::ffi::c_void,
        sfx_telept as ::core::ffi::c_int,
    );
    r = P_Random();
    if r < 50 as ::core::ffi::c_int {
        type_0 = MT_TROOP;
    } else if r < 90 as ::core::ffi::c_int {
        type_0 = MT_SERGEANT;
    } else if r < 120 as ::core::ffi::c_int {
        type_0 = MT_SHADOWS;
    } else if r < 130 as ::core::ffi::c_int {
        type_0 = MT_PAIN;
    } else if r < 160 as ::core::ffi::c_int {
        type_0 = MT_HEAD;
    } else if r < 162 as ::core::ffi::c_int {
        type_0 = MT_VILE;
    } else if r < 172 as ::core::ffi::c_int {
        type_0 = MT_UNDEAD;
    } else if r < 192 as ::core::ffi::c_int {
        type_0 = MT_BABY;
    } else if r < 222 as ::core::ffi::c_int {
        type_0 = MT_FATSO;
    } else if r < 246 as ::core::ffi::c_int {
        type_0 = MT_KNIGHT;
    } else {
        type_0 = MT_BRUISER;
    }
    newmobj = P_SpawnMobj((*targ).x, (*targ).y, (*targ).z, type_0);
    if P_LookForPlayers(newmobj, true_0 as boolean) != 0 {
        P_SetMobjState(newmobj, (*(*newmobj).info).seestate as statenum_t);
    }
    P_TeleportMove(newmobj, (*newmobj).x, (*newmobj).y);
    P_RemoveMobj(mo);
}
#[no_mangle]
pub unsafe extern "C" fn A_PlayerScream(mut mo: *mut mobj_t) {
    let mut sound: ::core::ffi::c_int = sfx_pldeth as ::core::ffi::c_int;
    if gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*mo).health < -(50 as ::core::ffi::c_int)
    {
        sound = sfx_pdiehi as ::core::ffi::c_int;
    }
    S_StartSound(mo as *mut ::core::ffi::c_void, sound);
}
