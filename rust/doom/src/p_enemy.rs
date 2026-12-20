use crate::types::*;
use crate::src::g_game::{G_ExitLevel};
use crate::src::i_system::{I_Error};
use crate::src::m_fixed::{FixedMul};
use crate::src::m_random::{P_Random};
use crate::src::p_doors::{EV_DoDoor};
use crate::src::p_floor::{EV_DoFloor};
use crate::src::p_inter::{P_DamageMobj};
use crate::src::p_map::{P_AimLineAttack, P_CheckPosition, P_LineAttack, P_RadiusAttack, P_TeleportMove, P_TryMove};
use crate::src::p_maputl::{P_AproxDistance, P_BlockThingsIterator, P_LineOpening, P_SetThingPosition, P_UnsetThingPosition, openrange};
use crate::src::p_mobj::{P_MobjThinker, P_RemoveMobj, P_SetMobjState, P_SpawnMissile, P_SpawnMobj, P_SpawnPuff, P_SubstNullMobj};
use crate::src::p_pspr::{A_ReFire};
use crate::src::p_setup::{bmaporgx, bmaporgy};
use crate::src::p_sight::{P_CheckSight};
use crate::src::p_switch::{P_UseSpecialLine};
use crate::src::r_main::{R_PointToAngle2};
use crate::src::s_sound::{S_StartSound};
use crate::src::game::{GAME, GameState};
extern "C" {
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn P_RecursiveSound(g: &mut GameState, 
    mut sec: *mut sector_t,
    mut soundblocks: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut check: *mut line_t = ::core::ptr::null_mut::<line_t>();
    let mut other: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    if (*sec).validcount == g.r_main.validcount
        && (*sec).soundtraversed <= soundblocks + 1 as ::core::ffi::c_int
    {
        return;
    }
    (*sec).validcount = g.r_main.validcount;
    (*sec).soundtraversed = soundblocks + 1 as ::core::ffi::c_int;
    (*sec).soundtarget = g.p_enemy.soundtarget;
    i = 0 as ::core::ffi::c_int;
    while i < (*sec).linecount {
        check = *(*sec).lines.offset(i as isize) as *mut line_t;
        if !((*check).flags as ::core::ffi::c_int & ML_TWOSIDED == 0) {
            P_LineOpening(check);
            if !(openrange <= 0 as ::core::ffi::c_int) {
                if (*g.p_setup.sides.offset((*check).sidenum[0 as ::core::ffi::c_int as usize] as isize))
                    .sector
                    == sec
                {
                    other = (*g.p_setup.sides
                        .offset((*check).sidenum[1 as ::core::ffi::c_int as usize] as isize))
                    .sector;
                } else {
                    other = (*g.p_setup.sides
                        .offset((*check).sidenum[0 as ::core::ffi::c_int as usize] as isize))
                    .sector;
                }
                if (*check).flags as ::core::ffi::c_int & ML_SOUNDBLOCK != 0 {
                    if soundblocks == 0 {
                        P_RecursiveSound(g, other, 1 as ::core::ffi::c_int);
                    }
                } else {
                    P_RecursiveSound(g, other, soundblocks);
                }
            }
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_NoiseAlert(g: &mut GameState, mut target: *mut mobj_t, mut emmiter: *mut mobj_t) {
    g.p_enemy.soundtarget = target;
    g.r_main.validcount += 1;
    P_RecursiveSound(g, (*(*emmiter).subsector).sector, 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn P_CheckMeleeRange(g: &mut GameState, mut actor: *mut mobj_t) -> boolean {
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
    if P_CheckSight(g, actor, (*actor).target as *mut mobj_t) == 0 {
        return false_0 as boolean;
    }
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_CheckMissileRange(g: &mut GameState, mut actor: *mut mobj_t) -> boolean {
    let mut dist: fixed_t = 0;
    if P_CheckSight(g, actor, (*actor).target as *mut mobj_t) == 0 {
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
    if P_Random(g) < dist {
        return false_0 as boolean;
    }
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_Move(g: &mut GameState, mut actor: *mut mobj_t) -> boolean {
    let mut tryx: fixed_t = 0;
    let mut tryy: fixed_t = 0;
    let mut ld: *mut line_t = ::core::ptr::null_mut::<line_t>();
    let mut try_ok: boolean = 0;
    let mut good: boolean = 0;
    if (*actor).movedir == DI_NODIR as ::core::ffi::c_int {
        return false_0 as boolean;
    }
    if (*actor).movedir as ::core::ffi::c_uint >= 8 as ::core::ffi::c_uint {
        I_Error(g, 
            b"Weird actor->movedir!\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    tryx = (*actor).x + (*(*actor).info).speed as fixed_t * g.p_enemy.xspeed[(*actor).movedir as usize];
    tryy = (*actor).y + (*(*actor).info).speed as fixed_t * g.p_enemy.yspeed[(*actor).movedir as usize];
    try_ok = P_TryMove(g, actor, tryx, tryy);
    if try_ok == 0 {
        if (*actor).flags & MF_FLOAT as ::core::ffi::c_int != 0 && g.p_map.floatok != 0 {
            if (*actor).z < g.p_map.tmfloorz {
                (*actor).z += FLOATSPEED;
            } else {
                (*actor).z -= FLOATSPEED;
            }
            (*actor).flags |= MF_INFLOAT as ::core::ffi::c_int;
            return true_0 as boolean;
        }
        if g.p_map.numspechit == 0 {
            return false_0 as boolean;
        }
        (*actor).movedir = DI_NODIR as ::core::ffi::c_int;
        good = false_0 as boolean;
        loop {
            let fresh0 = g.p_map.numspechit;
            g.p_map.numspechit = g.p_map.numspechit - 1;
            if !(fresh0 != 0) {
                break;
            }
            ld = g.p_map.spechit[g.p_map.numspechit as usize];
            if P_UseSpecialLine(g, actor, ld, 0 as ::core::ffi::c_int) != 0 {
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
pub unsafe extern "C" fn P_TryWalk(g: &mut GameState, mut actor: *mut mobj_t) -> boolean {
    if P_Move(g, actor) == 0 {
        return false_0 as boolean;
    }
    (*actor).movecount = P_Random(g) & 15 as ::core::ffi::c_int;
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_NewChaseDir(g: &mut GameState, mut actor: *mut mobj_t) {
    let mut deltax: fixed_t = 0;
    let mut deltay: fixed_t = 0;
    let mut d: [dirtype_t; 3] = [DI_EAST; 3];
    let mut tdir: ::core::ffi::c_int = 0;
    let mut olddir: dirtype_t = DI_EAST;
    let mut turnaround: dirtype_t = DI_EAST;
    if (*actor).target.is_null() {
        I_Error(g, 
            b"P_NewChaseDir: called with no target\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    olddir = (*actor).movedir as dirtype_t;
    turnaround = g.p_enemy.opposite[olddir as usize];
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
        (*actor).movedir = g.p_enemy.diags[((((deltay < 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
            << 1 as ::core::ffi::c_int)
            + (deltax > 0 as ::core::ffi::c_int) as ::core::ffi::c_int)
            as usize] as ::core::ffi::c_int;
        if (*actor).movedir != turnaround as ::core::ffi::c_int && P_TryWalk(g, actor) != 0 {
            return;
        }
    }
    if P_Random(g) > 200 as ::core::ffi::c_int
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
        if P_TryWalk(g, actor) != 0 {
            return;
        }
    }
    if d[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint
        != DI_NODIR as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*actor).movedir = d[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
        if P_TryWalk(g, actor) != 0 {
            return;
        }
    }
    if olddir as ::core::ffi::c_uint != DI_NODIR as ::core::ffi::c_int as ::core::ffi::c_uint {
        (*actor).movedir = olddir as ::core::ffi::c_int;
        if P_TryWalk(g, actor) != 0 {
            return;
        }
    }
    if P_Random(g) & 1 as ::core::ffi::c_int != 0 {
        tdir = DI_EAST as ::core::ffi::c_int;
        while tdir <= DI_SOUTHEAST as ::core::ffi::c_int {
            if tdir != turnaround as ::core::ffi::c_int {
                (*actor).movedir = tdir;
                if P_TryWalk(g, actor) != 0 {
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
                if P_TryWalk(g, actor) != 0 {
                    return;
                }
            }
            tdir -= 1;
        }
    }
    if turnaround as ::core::ffi::c_uint != DI_NODIR as ::core::ffi::c_int as ::core::ffi::c_uint {
        (*actor).movedir = turnaround as ::core::ffi::c_int;
        if P_TryWalk(g, actor) != 0 {
            return;
        }
    }
    (*actor).movedir = DI_NODIR as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn P_LookForPlayers(g: &mut GameState, 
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
        if !(g.g_game.playeringame[(*actor).lastlook as usize] == 0) {
            let fresh1 = c;
            c = c + 1;
            if fresh1 == 2 as ::core::ffi::c_int || (*actor).lastlook == stop {
                return false_0 as boolean;
            }
            player = (&raw mut g.g_game.players as *mut player_t).offset((*actor).lastlook as isize)
                as *mut player_t;
            if !((*player).health <= 0 as ::core::ffi::c_int) {
                if !(P_CheckSight(g, actor, (*player).mo) == 0) {
                    if allaround == 0 {
                        an = R_PointToAngle2(g, 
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
    th = GAME.p_tick.thinkercap.next as *mut thinker_t;
    while th != &raw mut GAME.p_tick.thinkercap {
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
    EV_DoDoor(&mut GAME, &raw mut junk, vld_open);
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
            if P_CheckSight(&mut GAME, actor, (*actor).target as *mut mobj_t) != 0 {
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
            if P_LookForPlayers(&mut GAME, actor, false_0 as boolean) == 0 {
                return;
            }
        }
        _ => {}
    }
    if (*(*actor).info).seesound != 0 {
        let mut sound: ::core::ffi::c_int = 0;
        match (*(*actor).info).seesound {
            36 | 37 | 38 => {
                sound = sfx_posit1 as ::core::ffi::c_int + P_Random(&mut GAME) % 3 as ::core::ffi::c_int;
            }
            39 | 40 => {
                sound = sfx_bgsit1 as ::core::ffi::c_int + P_Random(&mut GAME) % 2 as ::core::ffi::c_int;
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
            S_StartSound(&mut GAME, NULL, sound);
        } else {
            S_StartSound(&mut GAME, actor as *mut ::core::ffi::c_void, sound);
        }
    }
    P_SetMobjState(&mut GAME, actor, (*(*actor).info).seestate as statenum_t);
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
        if P_LookForPlayers(&mut GAME, actor, true_0 as boolean) != 0 {
            return;
        }
        P_SetMobjState(&mut GAME, actor, (*(*actor).info).spawnstate as statenum_t);
        return;
    }
    if (*actor).flags & MF_JUSTATTACKED as ::core::ffi::c_int != 0 {
        (*actor).flags &= !(MF_JUSTATTACKED as ::core::ffi::c_int);
        if GAME.g_game.gameskill as ::core::ffi::c_int != sk_nightmare as ::core::ffi::c_int && GAME.d_main.fastparm == 0 {
            P_NewChaseDir(&mut GAME, actor);
        }
        return;
    }
    if (*(*actor).info).meleestate != 0 && P_CheckMeleeRange(&mut GAME, actor) != 0 {
        if (*(*actor).info).attacksound != 0 {
            S_StartSound(&mut GAME, 
                actor as *mut ::core::ffi::c_void,
                (*(*actor).info).attacksound,
            );
        }
        P_SetMobjState(&mut GAME, actor, (*(*actor).info).meleestate as statenum_t);
        return;
    }
    if (*(*actor).info).missilestate != 0 {
        if !((GAME.g_game.gameskill as ::core::ffi::c_int) < sk_nightmare as ::core::ffi::c_int
            && GAME.d_main.fastparm == 0
            && (*actor).movecount != 0)
        {
            if !(P_CheckMissileRange(&mut GAME, actor) == 0) {
                P_SetMobjState(&mut GAME, actor, (*(*actor).info).missilestate as statenum_t);
                (*actor).flags |= MF_JUSTATTACKED as ::core::ffi::c_int;
                return;
            }
        }
    }
    if GAME.g_game.netgame != 0
        && (*actor).threshold == 0
        && P_CheckSight(&mut GAME, actor, (*actor).target as *mut mobj_t) == 0
    {
        if P_LookForPlayers(&mut GAME, actor, true_0 as boolean) != 0 {
            return;
        }
    }
    (*actor).movecount -= 1;
    if (*actor).movecount < 0 as ::core::ffi::c_int || P_Move(&mut GAME, actor) == 0 {
        P_NewChaseDir(&mut GAME, actor);
    }
    if (*(*actor).info).activesound != 0 && P_Random(&mut GAME) < 3 as ::core::ffi::c_int {
        S_StartSound(&mut GAME, 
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
    (*actor).angle = R_PointToAngle2(&mut GAME, 
        (*actor).x,
        (*actor).y,
        (*(*actor).target).x,
        (*(*actor).target).y,
    );
    if (*(*actor).target).flags & MF_SHADOW as ::core::ffi::c_int != 0 {
        (*actor).angle = (*actor)
            .angle
            .wrapping_add((P_Random(&mut GAME) - P_Random(&mut GAME) << 21 as ::core::ffi::c_int) as angle_t);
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
    slope = P_AimLineAttack(&mut GAME, actor, angle as angle_t, MISSILERANGE) as ::core::ffi::c_int;
    S_StartSound(&mut GAME, 
        actor as *mut ::core::ffi::c_void,
        sfx_pistol as ::core::ffi::c_int,
    );
    angle += P_Random(&mut GAME) - P_Random(&mut GAME) << 20 as ::core::ffi::c_int;
    damage =
        (P_Random(&mut GAME) % 5 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) * 3 as ::core::ffi::c_int;
    P_LineAttack(&mut GAME, 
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
    S_StartSound(&mut GAME, 
        actor as *mut ::core::ffi::c_void,
        sfx_shotgn as ::core::ffi::c_int,
    );
    A_FaceTarget(actor);
    bangle = (*actor).angle as ::core::ffi::c_int;
    slope = P_AimLineAttack(&mut GAME, actor, bangle as angle_t, MISSILERANGE) as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < 3 as ::core::ffi::c_int {
        angle = bangle + (P_Random(&mut GAME) - P_Random(&mut GAME) << 20 as ::core::ffi::c_int);
        damage = (P_Random(&mut GAME) % 5 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            * 3 as ::core::ffi::c_int;
        P_LineAttack(&mut GAME, 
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
    S_StartSound(&mut GAME, 
        actor as *mut ::core::ffi::c_void,
        sfx_shotgn as ::core::ffi::c_int,
    );
    A_FaceTarget(actor);
    bangle = (*actor).angle as ::core::ffi::c_int;
    slope = P_AimLineAttack(&mut GAME, actor, bangle as angle_t, MISSILERANGE) as ::core::ffi::c_int;
    angle = bangle + (P_Random(&mut GAME) - P_Random(&mut GAME) << 20 as ::core::ffi::c_int);
    damage =
        (P_Random(&mut GAME) % 5 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) * 3 as ::core::ffi::c_int;
    P_LineAttack(&mut GAME, 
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
    if P_Random(&mut GAME) < 40 as ::core::ffi::c_int {
        return;
    }
    if (*actor).target.is_null()
        || (*(*actor).target).health <= 0 as ::core::ffi::c_int
        || P_CheckSight(&mut GAME, actor, (*actor).target as *mut mobj_t) == 0
    {
        P_SetMobjState(&mut GAME, actor, (*(*actor).info).seestate as statenum_t);
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_SpidRefire(mut actor: *mut mobj_t) {
    A_FaceTarget(actor);
    if P_Random(&mut GAME) < 10 as ::core::ffi::c_int {
        return;
    }
    if (*actor).target.is_null()
        || (*(*actor).target).health <= 0 as ::core::ffi::c_int
        || P_CheckSight(&mut GAME, actor, (*actor).target as *mut mobj_t) == 0
    {
        P_SetMobjState(&mut GAME, actor, (*(*actor).info).seestate as statenum_t);
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_BspiAttack(mut actor: *mut mobj_t) {
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    P_SpawnMissile(&mut GAME, actor, (*actor).target as *mut mobj_t, MT_ARACHPLAZ);
}
#[no_mangle]
pub unsafe extern "C" fn A_TroopAttack(mut actor: *mut mobj_t) {
    let mut damage: ::core::ffi::c_int = 0;
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    if P_CheckMeleeRange(&mut GAME, actor) != 0 {
        S_StartSound(&mut GAME, 
            actor as *mut ::core::ffi::c_void,
            sfx_claw as ::core::ffi::c_int,
        );
        damage = (P_Random(&mut GAME) % 8 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            * 3 as ::core::ffi::c_int;
        P_DamageMobj(&mut GAME, (*actor).target as *mut mobj_t, actor, actor, damage);
        return;
    }
    P_SpawnMissile(&mut GAME, actor, (*actor).target as *mut mobj_t, MT_TROOPSHOT);
}
#[no_mangle]
pub unsafe extern "C" fn A_SargAttack(mut actor: *mut mobj_t) {
    let mut damage: ::core::ffi::c_int = 0;
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    if P_CheckMeleeRange(&mut GAME, actor) != 0 {
        damage = (P_Random(&mut GAME) % 10 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            * 4 as ::core::ffi::c_int;
        P_DamageMobj(&mut GAME, (*actor).target as *mut mobj_t, actor, actor, damage);
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_HeadAttack(mut actor: *mut mobj_t) {
    let mut damage: ::core::ffi::c_int = 0;
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    if P_CheckMeleeRange(&mut GAME, actor) != 0 {
        damage = (P_Random(&mut GAME) % 6 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            * 10 as ::core::ffi::c_int;
        P_DamageMobj(&mut GAME, (*actor).target as *mut mobj_t, actor, actor, damage);
        return;
    }
    P_SpawnMissile(&mut GAME, actor, (*actor).target as *mut mobj_t, MT_HEADSHOT);
}
#[no_mangle]
pub unsafe extern "C" fn A_CyberAttack(mut actor: *mut mobj_t) {
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    P_SpawnMissile(&mut GAME, actor, (*actor).target as *mut mobj_t, MT_ROCKET);
}
#[no_mangle]
pub unsafe extern "C" fn A_BruisAttack(mut actor: *mut mobj_t) {
    let mut damage: ::core::ffi::c_int = 0;
    if (*actor).target.is_null() {
        return;
    }
    if P_CheckMeleeRange(&mut GAME, actor) != 0 {
        S_StartSound(&mut GAME, 
            actor as *mut ::core::ffi::c_void,
            sfx_claw as ::core::ffi::c_int,
        );
        damage = (P_Random(&mut GAME) % 8 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            * 10 as ::core::ffi::c_int;
        P_DamageMobj(&mut GAME, (*actor).target as *mut mobj_t, actor, actor, damage);
        return;
    }
    P_SpawnMissile(&mut GAME, actor, (*actor).target as *mut mobj_t, MT_BRUISERSHOT);
}
#[no_mangle]
pub unsafe extern "C" fn A_SkelMissile(mut actor: *mut mobj_t) {
    let mut mo: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    (*actor).z += 16 as ::core::ffi::c_int * FRACUNIT;
    mo = P_SpawnMissile(&mut GAME, actor, (*actor).target as *mut mobj_t, MT_TRACER);
    (*actor).z -= 16 as ::core::ffi::c_int * FRACUNIT;
    (*mo).x += (*mo).momx;
    (*mo).y += (*mo).momy;
    (*mo).tracer = (*actor).target;
}
#[no_mangle]
pub unsafe extern "C" fn A_Tracer(mut actor: *mut mobj_t) {
    let mut exact: angle_t = 0;
    let mut dist: fixed_t = 0;
    let mut slope: fixed_t = 0;
    let mut dest: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut th: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    if GAME.d_loop.gametic & 3 as ::core::ffi::c_int != 0 {
        return;
    }
    P_SpawnPuff(&mut GAME, (*actor).x, (*actor).y, (*actor).z);
    th = P_SpawnMobj(&mut GAME, 
        (*actor).x - (*actor).momx,
        (*actor).y - (*actor).momy,
        (*actor).z,
        MT_SMOKE,
    );
    (*th).momz = FRACUNIT as fixed_t;
    (*th).tics -= P_Random(&mut GAME) & 3 as ::core::ffi::c_int;
    if (*th).tics < 1 as ::core::ffi::c_int {
        (*th).tics = 1 as ::core::ffi::c_int;
    }
    dest = (*actor).tracer as *mut mobj_t;
    if dest.is_null() || (*dest).health <= 0 as ::core::ffi::c_int {
        return;
    }
    exact = R_PointToAngle2(&mut GAME, (*actor).x, (*actor).y, (*dest).x, (*dest).y);
    if exact != (*actor).angle {
        if exact.wrapping_sub((*actor).angle) > 0x80000000 as ::core::ffi::c_uint {
            (*actor).angle = (*actor).angle.wrapping_sub(GAME.p_enemy.TRACEANGLE as angle_t);
            if exact.wrapping_sub((*actor).angle) < 0x80000000 as ::core::ffi::c_uint {
                (*actor).angle = exact;
            }
        } else {
            (*actor).angle = (*actor).angle.wrapping_add(GAME.p_enemy.TRACEANGLE as angle_t);
            if exact.wrapping_sub((*actor).angle) > 0x80000000 as ::core::ffi::c_uint {
                (*actor).angle = exact;
            }
        }
    }
    exact = (*actor).angle >> ANGLETOFINESHIFT;
    (*actor).momx = FixedMul(
        (*(*actor).info).speed as fixed_t,
        *GAME.tables.finecosine.offset(exact as isize),
    );
    (*actor).momy = FixedMul((*(*actor).info).speed as fixed_t, GAME.tables.finesine[exact as usize]);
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
    S_StartSound(&mut GAME, 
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
    if P_CheckMeleeRange(&mut GAME, actor) != 0 {
        damage = (P_Random(&mut GAME) % 10 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            * 6 as ::core::ffi::c_int;
        S_StartSound(&mut GAME, 
            actor as *mut ::core::ffi::c_void,
            sfx_skepch as ::core::ffi::c_int,
        );
        P_DamageMobj(&mut GAME, (*actor).target as *mut mobj_t, actor, actor, damage);
    }
}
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
    maxdist = (*(*thing).info).radius + GAME.info.mobjinfo[MT_VILE as ::core::ffi::c_int as usize].radius;
    if abs((*thing).x as ::core::ffi::c_int - GAME.p_enemy.viletryx as ::core::ffi::c_int) > maxdist
        || abs((*thing).y as ::core::ffi::c_int - GAME.p_enemy.viletryy as ::core::ffi::c_int) > maxdist
    {
        return true_0 as boolean;
    }
    GAME.p_enemy.corpsehit = thing;
    (*GAME.p_enemy.corpsehit).momy = 0 as ::core::ffi::c_int as fixed_t;
    (*GAME.p_enemy.corpsehit).momx = (*GAME.p_enemy.corpsehit).momy;
    (*GAME.p_enemy.corpsehit).height <<= 2 as ::core::ffi::c_int;
    check = P_CheckPosition(GAME.alias(), GAME.p_enemy.corpsehit, (*GAME.p_enemy.corpsehit).x, (*GAME.p_enemy.corpsehit).y);
    (*GAME.p_enemy.corpsehit).height >>= 2 as ::core::ffi::c_int;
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
        GAME.p_enemy.viletryx =
            (*actor).x + (*(*actor).info).speed as fixed_t * GAME.p_enemy.xspeed[(*actor).movedir as usize];
        GAME.p_enemy.viletryy =
            (*actor).y + (*(*actor).info).speed as fixed_t * GAME.p_enemy.yspeed[(*actor).movedir as usize];
        xl = GAME.p_enemy.viletryx as ::core::ffi::c_int
            - bmaporgx as ::core::ffi::c_int
            - 32 as ::core::ffi::c_int * FRACUNIT * 2 as ::core::ffi::c_int
            >> MAPBLOCKSHIFT;
        xh = GAME.p_enemy.viletryx as ::core::ffi::c_int - bmaporgx as ::core::ffi::c_int
            + 32 as ::core::ffi::c_int * FRACUNIT * 2 as ::core::ffi::c_int
            >> MAPBLOCKSHIFT;
        yl = GAME.p_enemy.viletryy as ::core::ffi::c_int
            - bmaporgy as ::core::ffi::c_int
            - 32 as ::core::ffi::c_int * FRACUNIT * 2 as ::core::ffi::c_int
            >> MAPBLOCKSHIFT;
        yh = GAME.p_enemy.viletryy as ::core::ffi::c_int - bmaporgy as ::core::ffi::c_int
            + 32 as ::core::ffi::c_int * FRACUNIT * 2 as ::core::ffi::c_int
            >> MAPBLOCKSHIFT;
        GAME.p_enemy.vileobj = actor;
        bx = xl;
        while bx <= xh {
            by = yl;
            while by <= yh {
                if P_BlockThingsIterator(&mut GAME, 
                    bx,
                    by,
                    Some(PIT_VileCheck as unsafe extern "C" fn(*mut mobj_t) -> boolean),
                ) == 0
                {
                    temp = (*actor).target as *mut mobj_t;
                    (*actor).target = GAME.p_enemy.corpsehit as *mut mobj_s;
                    A_FaceTarget(actor);
                    (*actor).target = temp as *mut mobj_s;
                    P_SetMobjState(&mut GAME, actor, S_VILE_HEAL1);
                    S_StartSound(GAME.alias(), 
                        GAME.p_enemy.corpsehit as *mut ::core::ffi::c_void,
                        sfx_slop as ::core::ffi::c_int,
                    );
                    info = (*GAME.p_enemy.corpsehit).info;
                    P_SetMobjState(GAME.alias(), GAME.p_enemy.corpsehit, (*info).raisestate as statenum_t);
                    (*GAME.p_enemy.corpsehit).height <<= 2 as ::core::ffi::c_int;
                    (*GAME.p_enemy.corpsehit).flags = (*info).flags;
                    (*GAME.p_enemy.corpsehit).health = (*info).spawnhealth;
                    (*GAME.p_enemy.corpsehit).target = ::core::ptr::null_mut::<mobj_s>();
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
    S_StartSound(&mut GAME, 
        actor as *mut ::core::ffi::c_void,
        sfx_vilatk as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_StartFire(mut actor: *mut mobj_t) {
    S_StartSound(&mut GAME, 
        actor as *mut ::core::ffi::c_void,
        sfx_flamst as ::core::ffi::c_int,
    );
    A_Fire(actor);
}
#[no_mangle]
pub unsafe extern "C" fn A_FireCrackle(mut actor: *mut mobj_t) {
    S_StartSound(&mut GAME, 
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
    if P_CheckSight(&mut GAME, target, dest) == 0 {
        return;
    }
    an = ((*dest).angle >> ANGLETOFINESHIFT) as ::core::ffi::c_uint;
    P_UnsetThingPosition(&mut GAME, actor);
    (*actor).x = (*dest).x + FixedMul(24 as fixed_t * FRACUNIT, *GAME.tables.finecosine.offset(an as isize));
    (*actor).y = (*dest).y + FixedMul(24 as fixed_t * FRACUNIT, GAME.tables.finesine[an as usize]);
    (*actor).z = (*dest).z;
    P_SetThingPosition(&mut GAME, actor);
}
#[no_mangle]
pub unsafe extern "C" fn A_VileTarget(mut actor: *mut mobj_t) {
    let mut fog: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    if (*actor).target.is_null() {
        return;
    }
    A_FaceTarget(actor);
    fog = P_SpawnMobj(&mut GAME, 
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
    if P_CheckSight(&mut GAME, actor, (*actor).target as *mut mobj_t) == 0 {
        return;
    }
    S_StartSound(&mut GAME, 
        actor as *mut ::core::ffi::c_void,
        sfx_barexp as ::core::ffi::c_int,
    );
    P_DamageMobj(&mut GAME, 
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
        (*(*actor).target).x - FixedMul(24 as fixed_t * FRACUNIT, *GAME.tables.finecosine.offset(an as isize));
    (*fire).y = (*(*actor).target).y - FixedMul(24 as fixed_t * FRACUNIT, GAME.tables.finesine[an as usize]);
    P_RadiusAttack(&mut GAME, fire, actor, 70 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn A_FatRaise(mut actor: *mut mobj_t) {
    A_FaceTarget(actor);
    S_StartSound(&mut GAME, 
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
    P_SpawnMissile(&mut GAME, actor, target, MT_FATSHOT);
    mo = P_SpawnMissile(&mut GAME, actor, target, MT_FATSHOT);
    (*mo).angle = (*mo).angle.wrapping_add(FATSPREAD as angle_t);
    an = ((*mo).angle >> ANGLETOFINESHIFT) as ::core::ffi::c_int;
    (*mo).momx = FixedMul(
        (*(*mo).info).speed as fixed_t,
        *GAME.tables.finecosine.offset(an as isize),
    );
    (*mo).momy = FixedMul((*(*mo).info).speed as fixed_t, GAME.tables.finesine[an as usize]);
}
#[no_mangle]
pub unsafe extern "C" fn A_FatAttack2(mut actor: *mut mobj_t) {
    let mut mo: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut target: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut an: ::core::ffi::c_int = 0;
    A_FaceTarget(actor);
    (*actor).angle = (*actor).angle.wrapping_sub(FATSPREAD as angle_t);
    target = P_SubstNullMobj((*actor).target as *mut mobj_t);
    P_SpawnMissile(&mut GAME, actor, target, MT_FATSHOT);
    mo = P_SpawnMissile(&mut GAME, actor, target, MT_FATSHOT);
    (*mo).angle = (*mo)
        .angle
        .wrapping_sub((FATSPREAD * 2 as ::core::ffi::c_int) as angle_t);
    an = ((*mo).angle >> ANGLETOFINESHIFT) as ::core::ffi::c_int;
    (*mo).momx = FixedMul(
        (*(*mo).info).speed as fixed_t,
        *GAME.tables.finecosine.offset(an as isize),
    );
    (*mo).momy = FixedMul((*(*mo).info).speed as fixed_t, GAME.tables.finesine[an as usize]);
}
#[no_mangle]
pub unsafe extern "C" fn A_FatAttack3(mut actor: *mut mobj_t) {
    let mut mo: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut target: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut an: ::core::ffi::c_int = 0;
    A_FaceTarget(actor);
    target = P_SubstNullMobj((*actor).target as *mut mobj_t);
    mo = P_SpawnMissile(&mut GAME, actor, target, MT_FATSHOT);
    (*mo).angle = (*mo)
        .angle
        .wrapping_sub((FATSPREAD / 2 as ::core::ffi::c_int) as angle_t);
    an = ((*mo).angle >> ANGLETOFINESHIFT) as ::core::ffi::c_int;
    (*mo).momx = FixedMul(
        (*(*mo).info).speed as fixed_t,
        *GAME.tables.finecosine.offset(an as isize),
    );
    (*mo).momy = FixedMul((*(*mo).info).speed as fixed_t, GAME.tables.finesine[an as usize]);
    mo = P_SpawnMissile(&mut GAME, actor, target, MT_FATSHOT);
    (*mo).angle = (*mo)
        .angle
        .wrapping_add((FATSPREAD / 2 as ::core::ffi::c_int) as angle_t);
    an = ((*mo).angle >> ANGLETOFINESHIFT) as ::core::ffi::c_int;
    (*mo).momx = FixedMul(
        (*(*mo).info).speed as fixed_t,
        *GAME.tables.finecosine.offset(an as isize),
    );
    (*mo).momy = FixedMul((*(*mo).info).speed as fixed_t, GAME.tables.finesine[an as usize]);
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
    S_StartSound(&mut GAME, 
        actor as *mut ::core::ffi::c_void,
        (*(*actor).info).attacksound,
    );
    A_FaceTarget(actor);
    an = (*actor).angle >> ANGLETOFINESHIFT;
    (*actor).momx = FixedMul(SKULLSPEED, *GAME.tables.finecosine.offset(an as isize));
    (*actor).momy = FixedMul(SKULLSPEED, GAME.tables.finesine[an as usize]);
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
pub unsafe extern "C" fn A_PainShootSkull(g: &mut GameState, mut actor: *mut mobj_t, mut angle: angle_t) {
    let mut x: fixed_t = 0;
    let mut y: fixed_t = 0;
    let mut z: fixed_t = 0;
    let mut newmobj: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut an: angle_t = 0;
    let mut prestep: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut currentthinker: *mut thinker_t = ::core::ptr::null_mut::<thinker_t>();
    count = 0 as ::core::ffi::c_int;
    currentthinker = g.p_tick.thinkercap.next as *mut thinker_t;
    while currentthinker != &raw mut g.p_tick.thinkercap {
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
            * ((*(*actor).info).radius + g.info.mobjinfo[MT_SKULL as ::core::ffi::c_int as usize].radius)
            / 2 as ::core::ffi::c_int;
    x = (*actor).x + FixedMul(prestep as fixed_t, *g.tables.finecosine.offset(an as isize));
    y = (*actor).y + FixedMul(prestep as fixed_t, g.tables.finesine[an as usize]);
    z = ((*actor).z as ::core::ffi::c_int + 8 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    newmobj = P_SpawnMobj(g, x, y, z, MT_SKULL);
    if P_TryMove(g, newmobj, (*newmobj).x, (*newmobj).y) == 0 {
        P_DamageMobj(g, newmobj, actor, actor, 10000 as ::core::ffi::c_int);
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
    A_PainShootSkull(&mut GAME, actor, (*actor).angle);
}
#[no_mangle]
pub unsafe extern "C" fn A_PainDie(mut actor: *mut mobj_t) {
    A_Fall(actor);
    A_PainShootSkull(&mut GAME, actor, (*actor).angle.wrapping_add(ANG90 as angle_t));
    A_PainShootSkull(&mut GAME, actor, (*actor).angle.wrapping_add(ANG180));
    A_PainShootSkull(&mut GAME, actor, (*actor).angle.wrapping_add(ANG270));
}
#[no_mangle]
pub unsafe extern "C" fn A_Scream(mut actor: *mut mobj_t) {
    let mut sound: ::core::ffi::c_int = 0;
    match (*(*actor).info).deathsound {
        0 => return,
        59 | 60 | 61 => {
            sound = sfx_podth1 as ::core::ffi::c_int + P_Random(&mut GAME) % 3 as ::core::ffi::c_int;
        }
        62 | 63 => {
            sound = sfx_bgdth1 as ::core::ffi::c_int + P_Random(&mut GAME) % 2 as ::core::ffi::c_int;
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
        S_StartSound(&mut GAME, NULL, sound);
    } else {
        S_StartSound(&mut GAME, actor as *mut ::core::ffi::c_void, sound);
    };
}
#[no_mangle]
pub unsafe extern "C" fn A_XScream(mut actor: *mut mobj_t) {
    S_StartSound(&mut GAME, 
        actor as *mut ::core::ffi::c_void,
        sfx_slop as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_Pain(mut actor: *mut mobj_t) {
    if (*(*actor).info).painsound != 0 {
        S_StartSound(&mut GAME, 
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
    P_RadiusAttack(&mut GAME, 
        thingy,
        (*thingy).target as *mut mobj_t,
        128 as ::core::ffi::c_int,
    );
}
unsafe extern "C" fn CheckBossEnd(g: &mut GameState, mut motype: mobjtype_t) -> boolean {
    if (g.doomstat.gameversion as ::core::ffi::c_uint)
        < exe_ultimate as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if g.g_game.gamemap != 8 as ::core::ffi::c_int {
            return false_0 as boolean;
        }
        if motype as ::core::ffi::c_uint == MT_BRUISER as ::core::ffi::c_int as ::core::ffi::c_uint
            && g.g_game.gameepisode != 1 as ::core::ffi::c_int
        {
            return false_0 as boolean;
        }
        return true_0 as boolean;
    } else {
        match g.g_game.gameepisode {
            1 => {
                return (g.g_game.gamemap == 8 as ::core::ffi::c_int
                    && motype as ::core::ffi::c_uint
                        == MT_BRUISER as ::core::ffi::c_int as ::core::ffi::c_uint)
                    as ::core::ffi::c_int as boolean;
            }
            2 => {
                return (g.g_game.gamemap == 8 as ::core::ffi::c_int
                    && motype as ::core::ffi::c_uint
                        == MT_CYBORG as ::core::ffi::c_int as ::core::ffi::c_uint)
                    as ::core::ffi::c_int as boolean;
            }
            3 => {
                return (g.g_game.gamemap == 8 as ::core::ffi::c_int
                    && motype as ::core::ffi::c_uint
                        == MT_SPIDER as ::core::ffi::c_int as ::core::ffi::c_uint)
                    as ::core::ffi::c_int as boolean;
            }
            4 => {
                return (g.g_game.gamemap == 6 as ::core::ffi::c_int
                    && motype as ::core::ffi::c_uint
                        == MT_CYBORG as ::core::ffi::c_int as ::core::ffi::c_uint
                    || g.g_game.gamemap == 8 as ::core::ffi::c_int
                        && motype as ::core::ffi::c_uint
                            == MT_SPIDER as ::core::ffi::c_int as ::core::ffi::c_uint)
                    as ::core::ffi::c_int as boolean;
            }
            _ => {
                return (g.g_game.gamemap == 8 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean;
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
    if GAME.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        if GAME.g_game.gamemap != 7 as ::core::ffi::c_int {
            return;
        }
        if (*mo).type_0 as ::core::ffi::c_uint
            != MT_FATSO as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*mo).type_0 as ::core::ffi::c_uint
                != MT_BABY as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return;
        }
    } else if CheckBossEnd(&mut GAME, (*mo).type_0) == 0 {
        return;
    }
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if GAME.g_game.playeringame[i as usize] != 0 && GAME.g_game.players[i as usize].health > 0 as ::core::ffi::c_int {
            break;
        }
        i += 1;
    }
    if i == MAXPLAYERS {
        return;
    }
    th = GAME.p_tick.thinkercap.next as *mut thinker_t;
    while th != &raw mut GAME.p_tick.thinkercap {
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
    if GAME.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        if GAME.g_game.gamemap == 7 as ::core::ffi::c_int {
            if (*mo).type_0 as ::core::ffi::c_uint
                == MT_FATSO as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                junk.tag = 666 as ::core::ffi::c_short;
                EV_DoFloor(&mut GAME, &raw mut junk, lowerFloorToLowest);
                return;
            }
            if (*mo).type_0 as ::core::ffi::c_uint
                == MT_BABY as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                junk.tag = 667 as ::core::ffi::c_short;
                EV_DoFloor(&mut GAME, &raw mut junk, raiseToTexture);
                return;
            }
        }
    } else {
        match GAME.g_game.gameepisode {
            1 => {
                junk.tag = 666 as ::core::ffi::c_short;
                EV_DoFloor(&mut GAME, &raw mut junk, lowerFloorToLowest);
                return;
            }
            4 => match GAME.g_game.gamemap {
                6 => {
                    junk.tag = 666 as ::core::ffi::c_short;
                    EV_DoDoor(&mut GAME, &raw mut junk, vld_blazeOpen);
                    return;
                }
                8 => {
                    junk.tag = 666 as ::core::ffi::c_short;
                    EV_DoFloor(&mut GAME, &raw mut junk, lowerFloorToLowest);
                    return;
                }
                _ => {}
            },
            _ => {}
        }
    }
    G_ExitLevel(&mut GAME);
}
#[no_mangle]
pub unsafe extern "C" fn A_Hoof(mut mo: *mut mobj_t) {
    S_StartSound(&mut GAME, 
        mo as *mut ::core::ffi::c_void,
        sfx_hoof as ::core::ffi::c_int,
    );
    A_Chase(mo);
}
#[no_mangle]
pub unsafe extern "C" fn A_Metal(mut mo: *mut mobj_t) {
    S_StartSound(&mut GAME, 
        mo as *mut ::core::ffi::c_void,
        sfx_metal as ::core::ffi::c_int,
    );
    A_Chase(mo);
}
#[no_mangle]
pub unsafe extern "C" fn A_BabyMetal(mut mo: *mut mobj_t) {
    S_StartSound(&mut GAME, 
        mo as *mut ::core::ffi::c_void,
        sfx_bspwlk as ::core::ffi::c_int,
    );
    A_Chase(mo);
}
#[no_mangle]
pub unsafe extern "C" fn A_OpenShotgun2(mut player: *mut player_t, mut psp: *mut pspdef_t) {
    S_StartSound(&mut GAME, 
        (*player).mo as *mut ::core::ffi::c_void,
        sfx_dbopn as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_LoadShotgun2(mut player: *mut player_t, mut psp: *mut pspdef_t) {
    S_StartSound(&mut GAME, 
        (*player).mo as *mut ::core::ffi::c_void,
        sfx_dbload as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_CloseShotgun2(mut player: *mut player_t, mut psp: *mut pspdef_t) {
    S_StartSound(&mut GAME, 
        (*player).mo as *mut ::core::ffi::c_void,
        sfx_dbcls as ::core::ffi::c_int,
    );
    A_ReFire(player, psp);
}
#[no_mangle]
pub unsafe extern "C" fn A_BrainAwake(mut mo: *mut mobj_t) {
    let mut thinker: *mut thinker_t = ::core::ptr::null_mut::<thinker_t>();
    let mut m: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    GAME.p_enemy.numbraintargets = 0 as ::core::ffi::c_int;
    GAME.p_enemy.braintargeton = 0 as ::core::ffi::c_int;
    thinker = GAME.p_tick.thinkercap.next as *mut thinker_t;
    thinker = GAME.p_tick.thinkercap.next as *mut thinker_t;
    while thinker != &raw mut GAME.p_tick.thinkercap {
        if !((*thinker).function.acp1
            != ::core::mem::transmute::<Option<unsafe extern "C" fn(*mut mobj_t) -> ()>, actionf_p1>(
                Some(P_MobjThinker as unsafe extern "C" fn(*mut mobj_t) -> ()),
            ))
        {
            m = thinker as *mut mobj_t;
            if (*m).type_0 as ::core::ffi::c_uint
                == MT_BOSSTARGET as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                GAME.p_enemy.braintargets[GAME.p_enemy.numbraintargets as usize] = m;
                GAME.p_enemy.numbraintargets += 1;
            }
        }
        thinker = (*thinker).next as *mut thinker_t;
    }
    S_StartSound(&mut GAME, NULL, sfx_bossit as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn A_BrainPain(mut mo: *mut mobj_t) {
    S_StartSound(&mut GAME, NULL, sfx_bospn as ::core::ffi::c_int);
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
        z = 128 as ::core::ffi::c_int + P_Random(&mut GAME) * 2 as ::core::ffi::c_int * FRACUNIT;
        th = P_SpawnMobj(&mut GAME, x as fixed_t, y as fixed_t, z as fixed_t, MT_ROCKET);
        (*th).momz = (P_Random(&mut GAME) * 512 as ::core::ffi::c_int) as fixed_t;
        P_SetMobjState(&mut GAME, th, S_BRAINEXPLODE1);
        (*th).tics -= P_Random(&mut GAME) & 7 as ::core::ffi::c_int;
        if (*th).tics < 1 as ::core::ffi::c_int {
            (*th).tics = 1 as ::core::ffi::c_int;
        }
        x += FRACUNIT * 8 as ::core::ffi::c_int;
    }
    S_StartSound(&mut GAME, NULL, sfx_bosdth as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn A_BrainExplode(mut mo: *mut mobj_t) {
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut z: ::core::ffi::c_int = 0;
    let mut th: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    x = (*mo).x as ::core::ffi::c_int + (P_Random(&mut GAME) - P_Random(&mut GAME)) * 2048 as ::core::ffi::c_int;
    y = (*mo).y as ::core::ffi::c_int;
    z = 128 as ::core::ffi::c_int + P_Random(&mut GAME) * 2 as ::core::ffi::c_int * FRACUNIT;
    th = P_SpawnMobj(&mut GAME, x as fixed_t, y as fixed_t, z as fixed_t, MT_ROCKET);
    (*th).momz = (P_Random(&mut GAME) * 512 as ::core::ffi::c_int) as fixed_t;
    P_SetMobjState(&mut GAME, th, S_BRAINEXPLODE1);
    (*th).tics -= P_Random(&mut GAME) & 7 as ::core::ffi::c_int;
    if (*th).tics < 1 as ::core::ffi::c_int {
        (*th).tics = 1 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_BrainDie(mut mo: *mut mobj_t) {
    G_ExitLevel(&mut GAME);
}
#[no_mangle]
pub unsafe extern "C" fn A_BrainSpit(mut mo: *mut mobj_t) {
    let mut targ: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut newmobj: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    static mut easy: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    easy ^= 1 as ::core::ffi::c_int;
    if GAME.g_game.gameskill as ::core::ffi::c_int <= sk_easy as ::core::ffi::c_int && easy == 0 {
        return;
    }
    targ = GAME.p_enemy.braintargets[GAME.p_enemy.braintargeton as usize];
    GAME.p_enemy.braintargeton = (GAME.p_enemy.braintargeton + 1 as ::core::ffi::c_int) % GAME.p_enemy.numbraintargets;
    newmobj = P_SpawnMissile(&mut GAME, mo, targ, MT_SPAWNSHOT);
    (*newmobj).target = targ as *mut mobj_s;
    (*newmobj).reactiontime = ((*targ).y as ::core::ffi::c_int - (*mo).y as ::core::ffi::c_int)
        / (*newmobj).momy as ::core::ffi::c_int
        / (*(*newmobj).state).tics;
    S_StartSound(&mut GAME, NULL, sfx_bospit as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn A_SpawnSound(mut mo: *mut mobj_t) {
    S_StartSound(&mut GAME, 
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
    fog = P_SpawnMobj(&mut GAME, (*targ).x, (*targ).y, (*targ).z, MT_SPAWNFIRE);
    S_StartSound(&mut GAME, 
        fog as *mut ::core::ffi::c_void,
        sfx_telept as ::core::ffi::c_int,
    );
    r = P_Random(&mut GAME);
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
    newmobj = P_SpawnMobj(&mut GAME, (*targ).x, (*targ).y, (*targ).z, type_0);
    if P_LookForPlayers(&mut GAME, newmobj, true_0 as boolean) != 0 {
        P_SetMobjState(&mut GAME, newmobj, (*(*newmobj).info).seestate as statenum_t);
    }
    P_TeleportMove(&mut GAME, newmobj, (*newmobj).x, (*newmobj).y);
    P_RemoveMobj(&mut GAME, mo);
}
#[no_mangle]
pub unsafe extern "C" fn A_PlayerScream(mut mo: *mut mobj_t) {
    let mut sound: ::core::ffi::c_int = sfx_pldeth as ::core::ffi::c_int;
    if GAME.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*mo).health < -(50 as ::core::ffi::c_int)
    {
        sound = sfx_pdiehi as ::core::ffi::c_int;
    }
    S_StartSound(&mut GAME, mo as *mut ::core::ffi::c_void, sound);
}

pub struct PEnemyState {
    pub opposite: [dirtype_t; 9],
    pub diags: [dirtype_t; 4],
    pub soundtarget: *mut mobj_t,
    pub xspeed: [fixed_t; 8],
    pub yspeed: [fixed_t; 8],
    pub TRACEANGLE: ::core::ffi::c_int,
    pub corpsehit: *mut mobj_t,
    pub vileobj: *mut mobj_t,
    pub viletryx: fixed_t,
    pub viletryy: fixed_t,
    pub braintargets: [*mut mobj_t; 32],
    pub numbraintargets: ::core::ffi::c_int,
    pub braintargeton: ::core::ffi::c_int,
}
impl PEnemyState {
    pub const fn new() -> Self {
        Self {
            opposite: [
    DI_WEST,
    DI_SOUTHWEST,
    DI_SOUTH,
    DI_SOUTHEAST,
    DI_EAST,
    DI_NORTHEAST,
    DI_NORTH,
    DI_NORTHWEST,
    DI_NODIR,
],
            diags: [DI_NORTHWEST, DI_NORTHEAST, DI_SOUTHWEST, DI_SOUTHEAST],
            soundtarget: ::core::ptr::null::<mobj_t>() as *mut mobj_t,
            xspeed: [
    FRACUNIT,
    47000 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    -(47000 as ::core::ffi::c_int),
    -FRACUNIT,
    -(47000 as ::core::ffi::c_int),
    0 as ::core::ffi::c_int,
    47000 as ::core::ffi::c_int,
],
            yspeed: [
    0 as ::core::ffi::c_int,
    47000 as ::core::ffi::c_int,
    FRACUNIT,
    47000 as ::core::ffi::c_int,
    0 as ::core::ffi::c_int,
    -(47000 as ::core::ffi::c_int),
    -FRACUNIT,
    -(47000 as ::core::ffi::c_int),
],
            TRACEANGLE: 0xc000000 as ::core::ffi::c_int,
            corpsehit: ::core::ptr::null::<mobj_t>() as *mut mobj_t,
            vileobj: ::core::ptr::null::<mobj_t>() as *mut mobj_t,
            viletryx: 0,
            viletryy: 0,
            braintargets: [::core::ptr::null::<mobj_t>() as *mut mobj_t; 32],
            numbraintargets: 0,
            braintargeton: 0 as ::core::ffi::c_int,
        }
    }
}
