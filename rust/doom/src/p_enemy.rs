use crate::types::SectorRef;
use crate::types::SpecialRef;
use crate::types::MobjRef;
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
use crate::src::p_mobj::{P_RemoveMobj, P_SetMobjState, P_SpawnMissile, P_SpawnMobj, P_SpawnPuff, P_SubstNullMobj};
use crate::src::p_pspr::{A_ReFire};
use crate::src::p_setup::{bmaporgx, bmaporgy};
use crate::src::p_sight::{P_CheckSight};
use crate::src::p_switch::{P_UseSpecialLine};
use crate::src::r_main::{R_PointToAngle2};
use crate::src::s_sound::{SoundOrigin, S_StartSound};
use crate::src::game::{GameState};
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
            P_LineOpening(g, check);
            if !(openrange <= 0 as ::core::ffi::c_int) {
                if (*g.p_setup.sides.offset((*check).sidenum[0 as ::core::ffi::c_int as usize] as isize)).sector.ptr(&g.p_setup)
                    == sec
                {
                    other = (*g.p_setup.sides
                        .offset((*check).sidenum[1 as ::core::ffi::c_int as usize] as isize)).sector.ptr(&g.p_setup);
                } else {
                    other = (*g.p_setup.sides
                        .offset((*check).sidenum[0 as ::core::ffi::c_int as usize] as isize)).sector.ptr(&g.p_setup);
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
pub unsafe extern "C" fn P_NoiseAlert(g: &mut GameState, target: MobjRef, emmiter: MobjRef) {
    let mut target = target.ptr(&g.p_tick);
    let mut emmiter = emmiter.ptr(&g.p_tick);
    g.p_enemy.soundtarget = MobjRef::of(target);
    g.r_main.validcount += 1;
    P_RecursiveSound(g, (*(*emmiter).subsector.ptr(&g.p_setup)).sector.ptr(&g.p_setup), 0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn P_CheckMeleeRange(g: &mut GameState, actor: MobjRef) -> boolean {
    let mut actor = actor.ptr(&g.p_tick);
    let mut pl: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut dist: fixed_t = 0;
    if g.p_tick.mobj_ptr((*actor).target).is_null() {
        return false_0 as boolean;
    }
    pl = g.p_tick.mobj_ptr((*actor).target) as *mut mobj_t;
    dist = P_AproxDistance((*pl).x - (*actor).x, (*pl).y - (*actor).y);
    if dist >= MELEERANGE - 20 as ::core::ffi::c_int * FRACUNIT + (*(*pl).info.ptr(&g.info)).radius {
        return false_0 as boolean;
    }
    if P_CheckSight(g, MobjRef::of(actor), MobjRef::of(g.p_tick.mobj_ptr((*actor).target) as *mut mobj_t)) == 0 {
        return false_0 as boolean;
    }
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_CheckMissileRange(g: &mut GameState, actor: MobjRef) -> boolean {
    let mut actor = actor.ptr(&g.p_tick);
    let mut dist: fixed_t = 0;
    if P_CheckSight(g, MobjRef::of(actor), MobjRef::of(g.p_tick.mobj_ptr((*actor).target) as *mut mobj_t)) == 0 {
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
        (*actor).x - (*g.p_tick.mobj_ptr((*actor).target)).x,
        (*actor).y - (*g.p_tick.mobj_ptr((*actor).target)).y,
    ) as ::core::ffi::c_int
        - 64 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    if (*(*actor).info.ptr(&g.info)).meleestate == 0 {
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
pub unsafe extern "C" fn P_Move(g: &mut GameState, actor: MobjRef) -> boolean {
    let mut actor = actor.ptr(&g.p_tick);
    let mut tryx: fixed_t = 0;
    let mut tryy: fixed_t = 0;
    let mut ld: *mut line_t = ::core::ptr::null_mut::<line_t>();
    let mut try_ok: boolean = 0;
    let mut good: boolean = 0;
    if (*actor).movedir == DI_NODIR as ::core::ffi::c_int {
        return false_0 as boolean;
    }
    if (*actor).movedir as ::core::ffi::c_uint >= 8 as ::core::ffi::c_uint {
        I_Error(g, &::std::format!("Weird actor->movedir!"));
    }
    tryx = (*actor).x + (*(*actor).info.ptr(&g.info)).speed as fixed_t * g.p_enemy.xspeed[(*actor).movedir as usize];
    tryy = (*actor).y + (*(*actor).info.ptr(&g.info)).speed as fixed_t * g.p_enemy.yspeed[(*actor).movedir as usize];
    try_ok = P_TryMove(g, MobjRef::of(actor), tryx, tryy);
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
pub unsafe extern "C" fn P_TryWalk(g: &mut GameState, actor: MobjRef) -> boolean {
    let mut actor = actor.ptr(&g.p_tick);
    if P_Move(g, MobjRef::of(actor)) == 0 {
        return false_0 as boolean;
    }
    (*actor).movecount = P_Random(g) & 15 as ::core::ffi::c_int;
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_NewChaseDir(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    let mut deltax: fixed_t = 0;
    let mut deltay: fixed_t = 0;
    let mut d: [dirtype_t; 3] = [DI_EAST; 3];
    let mut tdir: ::core::ffi::c_int = 0;
    let mut olddir: dirtype_t = DI_EAST;
    let mut turnaround: dirtype_t = DI_EAST;
    if g.p_tick.mobj_ptr((*actor).target).is_null() {
        I_Error(g, &::std::format!("P_NewChaseDir: called with no target"));
    }
    olddir = (*actor).movedir as dirtype_t;
    turnaround = g.p_enemy.opposite[olddir as usize];
    deltax = (*g.p_tick.mobj_ptr((*actor).target)).x - (*actor).x;
    deltay = (*g.p_tick.mobj_ptr((*actor).target)).y - (*actor).y;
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
        if (*actor).movedir != turnaround as ::core::ffi::c_int && P_TryWalk(g, MobjRef::of(actor)) != 0 {
            return;
        }
    }
    if P_Random(g) > 200 as ::core::ffi::c_int
        || (deltay as ::core::ffi::c_int).wrapping_abs() > (deltax as ::core::ffi::c_int).wrapping_abs()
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
        if P_TryWalk(g, MobjRef::of(actor)) != 0 {
            return;
        }
    }
    if d[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint
        != DI_NODIR as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*actor).movedir = d[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
        if P_TryWalk(g, MobjRef::of(actor)) != 0 {
            return;
        }
    }
    if olddir as ::core::ffi::c_uint != DI_NODIR as ::core::ffi::c_int as ::core::ffi::c_uint {
        (*actor).movedir = olddir as ::core::ffi::c_int;
        if P_TryWalk(g, MobjRef::of(actor)) != 0 {
            return;
        }
    }
    if P_Random(g) & 1 as ::core::ffi::c_int != 0 {
        tdir = DI_EAST as ::core::ffi::c_int;
        while tdir <= DI_SOUTHEAST as ::core::ffi::c_int {
            if tdir != turnaround as ::core::ffi::c_int {
                (*actor).movedir = tdir;
                if P_TryWalk(g, MobjRef::of(actor)) != 0 {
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
                if P_TryWalk(g, MobjRef::of(actor)) != 0 {
                    return;
                }
            }
            tdir -= 1;
        }
    }
    if turnaround as ::core::ffi::c_uint != DI_NODIR as ::core::ffi::c_int as ::core::ffi::c_uint {
        (*actor).movedir = turnaround as ::core::ffi::c_int;
        if P_TryWalk(g, MobjRef::of(actor)) != 0 {
            return;
        }
    }
    (*actor).movedir = DI_NODIR as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn P_LookForPlayers(g: &mut GameState, 
    actor: MobjRef,
    mut allaround: boolean,
) -> boolean {
    let mut actor = actor.ptr(&g.p_tick);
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
                if !(P_CheckSight(g, MobjRef::of(actor), MobjRef::of((*player).mo.ptr(&g.p_tick))) == 0) {
                    if allaround == 0 {
                        an = R_PointToAngle2(g, 
                            (*actor).x,
                            (*actor).y,
                            (*(*player).mo.ptr(&g.p_tick)).x,
                            (*(*player).mo.ptr(&g.p_tick)).y,
                        )
                        .wrapping_sub((*actor).angle);
                        if an > ANG90 as angle_t && an < ANG270 {
                            dist = P_AproxDistance(
                                (*(*player).mo.ptr(&g.p_tick)).x - (*actor).x,
                                (*(*player).mo.ptr(&g.p_tick)).y - (*actor).y,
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
                            (*actor).target = MobjRef::of((*player).mo.ptr(&g.p_tick) as *mut mobj_s);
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
pub unsafe extern "C" fn A_KeenDie(g: &mut GameState, mo: MobjRef) {
    let mut mo = mo.ptr(&g.p_tick);
    let mut th: *mut thinker_t = ::core::ptr::null_mut::<thinker_t>();
    let mut mo2: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut junk: line_t = line_s {
        v1: VertexRef::NONE,
        v2: VertexRef::NONE,
        dx: 0,
        dy: 0,
        flags: 0,
        special: 0,
        tag: 0,
        sidenum: [0; 2],
        bbox: [0; 4],
        slopetype: ST_HORIZONTAL,
        frontsector: SectorRef::NONE,
        backsector: SectorRef::NONE,
        validcount: 0,
        specialdata: SpecialRef::NONE,
    };
    A_Fall(g, MobjRef::of(mo));
    let mut ti_th: usize = 0;
    while ti_th < g.p_tick.thinkers.len() {
        th = g.p_tick.thinker_ptr(ti_th);
        ti_th += 1;
        if th.is_null() {
            continue;
        }
        if !th.is_null() {
            mo2 = th as *mut mobj_t;
            if mo2 != mo
                && (*mo2).type_0 as ::core::ffi::c_uint == (*mo).type_0 as ::core::ffi::c_uint
                && (*mo2).health > 0 as ::core::ffi::c_int
            {
                return;
            }
        }
    }
    junk.tag = 666 as ::core::ffi::c_short;
    EV_DoDoor(g, &raw mut junk, vld_open);
}
#[no_mangle]
pub unsafe extern "C" fn A_Look(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    let mut current_block: u64;
    let mut targ: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    (*actor).threshold = 0 as ::core::ffi::c_int;
    targ = (*(*(*actor).subsector.ptr(&g.p_setup)).sector.ptr(&g.p_setup)).soundtarget.ptr(&g.p_tick);
    if !targ.is_null() && (*targ).flags & MF_SHOOTABLE as ::core::ffi::c_int != 0 {
        (*actor).target = MobjRef::of(targ as *mut mobj_s);
        if (*actor).flags & MF_AMBUSH as ::core::ffi::c_int != 0 {
            if P_CheckSight(g, MobjRef::of(actor), MobjRef::of(g.p_tick.mobj_ptr((*actor).target) as *mut mobj_t)) != 0 {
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
            if P_LookForPlayers(g, MobjRef::of(actor), false_0 as boolean) == 0 {
                return;
            }
        }
        _ => {}
    }
    if (*(*actor).info.ptr(&g.info)).seesound != 0 {
        let mut sound: ::core::ffi::c_int = 0;
        match (*(*actor).info.ptr(&g.info)).seesound {
            36 | 37 | 38 => {
                sound = sfx_posit1 as ::core::ffi::c_int + P_Random(g) % 3 as ::core::ffi::c_int;
            }
            39 | 40 => {
                sound = sfx_bgsit1 as ::core::ffi::c_int + P_Random(g) % 2 as ::core::ffi::c_int;
            }
            _ => {
                sound = (*(*actor).info.ptr(&g.info)).seesound;
            }
        }
        if (*actor).type_0 as ::core::ffi::c_uint
            == MT_SPIDER as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*actor).type_0 as ::core::ffi::c_uint
                == MT_CYBORG as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            S_StartSound(g, SoundOrigin::None, sound);
        } else {
            S_StartSound(g, SoundOrigin::mobj(actor), sound);
        }
    }
    P_SetMobjState(g, MobjRef::of(actor), (*(*actor).info.ptr(&g.info)).seestate as statenum_t);
}
#[no_mangle]
pub unsafe extern "C" fn A_Chase(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    let mut delta: ::core::ffi::c_int = 0;
    if (*actor).reactiontime != 0 {
        (*actor).reactiontime -= 1;
    }
    if (*actor).threshold != 0 {
        if g.p_tick.mobj_ptr((*actor).target).is_null() || (*g.p_tick.mobj_ptr((*actor).target)).health <= 0 as ::core::ffi::c_int {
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
    if g.p_tick.mobj_ptr((*actor).target).is_null()
        || (*g.p_tick.mobj_ptr((*actor).target)).flags & MF_SHOOTABLE as ::core::ffi::c_int == 0
    {
        if P_LookForPlayers(g, MobjRef::of(actor), true_0 as boolean) != 0 {
            return;
        }
        P_SetMobjState(g, MobjRef::of(actor), (*(*actor).info.ptr(&g.info)).spawnstate as statenum_t);
        return;
    }
    if (*actor).flags & MF_JUSTATTACKED as ::core::ffi::c_int != 0 {
        (*actor).flags &= !(MF_JUSTATTACKED as ::core::ffi::c_int);
        if g.g_game.gameskill as ::core::ffi::c_int != sk_nightmare as ::core::ffi::c_int && g.d_main.fastparm == 0 {
            P_NewChaseDir(g, MobjRef::of(actor));
        }
        return;
    }
    if (*(*actor).info.ptr(&g.info)).meleestate != 0 && P_CheckMeleeRange(g, MobjRef::of(actor)) != 0 {
        if (*(*actor).info.ptr(&g.info)).attacksound != 0 {
            S_StartSound(g, SoundOrigin::mobj(actor),
                (*(*actor).info.ptr(&g.info)).attacksound,
            );
        }
        P_SetMobjState(g, MobjRef::of(actor), (*(*actor).info.ptr(&g.info)).meleestate as statenum_t);
        return;
    }
    if (*(*actor).info.ptr(&g.info)).missilestate != 0 {
        if !((g.g_game.gameskill as ::core::ffi::c_int) < sk_nightmare as ::core::ffi::c_int
            && g.d_main.fastparm == 0
            && (*actor).movecount != 0)
        {
            if !(P_CheckMissileRange(g, MobjRef::of(actor)) == 0) {
                P_SetMobjState(g, MobjRef::of(actor), (*(*actor).info.ptr(&g.info)).missilestate as statenum_t);
                (*actor).flags |= MF_JUSTATTACKED as ::core::ffi::c_int;
                return;
            }
        }
    }
    if g.g_game.netgame != 0
        && (*actor).threshold == 0
        && P_CheckSight(g, MobjRef::of(actor), MobjRef::of(g.p_tick.mobj_ptr((*actor).target) as *mut mobj_t)) == 0
    {
        if P_LookForPlayers(g, MobjRef::of(actor), true_0 as boolean) != 0 {
            return;
        }
    }
    (*actor).movecount -= 1;
    if (*actor).movecount < 0 as ::core::ffi::c_int || P_Move(g, MobjRef::of(actor)) == 0 {
        P_NewChaseDir(g, MobjRef::of(actor));
    }
    if (*(*actor).info.ptr(&g.info)).activesound != 0 && P_Random(g) < 3 as ::core::ffi::c_int {
        S_StartSound(g, SoundOrigin::mobj(actor),
            (*(*actor).info.ptr(&g.info)).activesound,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_FaceTarget(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    if g.p_tick.mobj_ptr((*actor).target).is_null() {
        return;
    }
    (*actor).flags &= !(MF_AMBUSH as ::core::ffi::c_int);
    (*actor).angle = R_PointToAngle2(g, 
        (*actor).x,
        (*actor).y,
        (*g.p_tick.mobj_ptr((*actor).target)).x,
        (*g.p_tick.mobj_ptr((*actor).target)).y,
    );
    if (*g.p_tick.mobj_ptr((*actor).target)).flags & MF_SHADOW as ::core::ffi::c_int != 0 {
        (*actor).angle = (*actor)
            .angle
            .wrapping_add((P_Random(g) - P_Random(g) << 21 as ::core::ffi::c_int) as angle_t);
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_PosAttack(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    let mut angle: ::core::ffi::c_int = 0;
    let mut damage: ::core::ffi::c_int = 0;
    let mut slope: ::core::ffi::c_int = 0;
    if g.p_tick.mobj_ptr((*actor).target).is_null() {
        return;
    }
    A_FaceTarget(g, MobjRef::of(actor));
    angle = (*actor).angle as ::core::ffi::c_int;
    slope = P_AimLineAttack(g, MobjRef::of(actor), angle as angle_t, MISSILERANGE) as ::core::ffi::c_int;
    S_StartSound(g, SoundOrigin::mobj(actor),
        sfx_pistol as ::core::ffi::c_int,
    );
    angle += P_Random(g) - P_Random(g) << 20 as ::core::ffi::c_int;
    damage =
        (P_Random(g) % 5 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) * 3 as ::core::ffi::c_int;
    P_LineAttack(g, 
        MobjRef::of(actor),
        angle as angle_t,
        MISSILERANGE,
        slope as fixed_t,
        damage,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_SPosAttack(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    let mut i: ::core::ffi::c_int = 0;
    let mut angle: ::core::ffi::c_int = 0;
    let mut bangle: ::core::ffi::c_int = 0;
    let mut damage: ::core::ffi::c_int = 0;
    let mut slope: ::core::ffi::c_int = 0;
    if g.p_tick.mobj_ptr((*actor).target).is_null() {
        return;
    }
    S_StartSound(g, SoundOrigin::mobj(actor),
        sfx_shotgn as ::core::ffi::c_int,
    );
    A_FaceTarget(g, MobjRef::of(actor));
    bangle = (*actor).angle as ::core::ffi::c_int;
    slope = P_AimLineAttack(g, MobjRef::of(actor), bangle as angle_t, MISSILERANGE) as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < 3 as ::core::ffi::c_int {
        angle = bangle + (P_Random(g) - P_Random(g) << 20 as ::core::ffi::c_int);
        damage = (P_Random(g) % 5 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            * 3 as ::core::ffi::c_int;
        P_LineAttack(g, 
            MobjRef::of(actor),
            angle as angle_t,
            MISSILERANGE,
            slope as fixed_t,
            damage,
        );
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_CPosAttack(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    let mut angle: ::core::ffi::c_int = 0;
    let mut bangle: ::core::ffi::c_int = 0;
    let mut damage: ::core::ffi::c_int = 0;
    let mut slope: ::core::ffi::c_int = 0;
    if g.p_tick.mobj_ptr((*actor).target).is_null() {
        return;
    }
    S_StartSound(g, SoundOrigin::mobj(actor),
        sfx_shotgn as ::core::ffi::c_int,
    );
    A_FaceTarget(g, MobjRef::of(actor));
    bangle = (*actor).angle as ::core::ffi::c_int;
    slope = P_AimLineAttack(g, MobjRef::of(actor), bangle as angle_t, MISSILERANGE) as ::core::ffi::c_int;
    angle = bangle + (P_Random(g) - P_Random(g) << 20 as ::core::ffi::c_int);
    damage =
        (P_Random(g) % 5 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) * 3 as ::core::ffi::c_int;
    P_LineAttack(g, 
        MobjRef::of(actor),
        angle as angle_t,
        MISSILERANGE,
        slope as fixed_t,
        damage,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_CPosRefire(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    A_FaceTarget(g, MobjRef::of(actor));
    if P_Random(g) < 40 as ::core::ffi::c_int {
        return;
    }
    if g.p_tick.mobj_ptr((*actor).target).is_null()
        || (*g.p_tick.mobj_ptr((*actor).target)).health <= 0 as ::core::ffi::c_int
        || P_CheckSight(g, MobjRef::of(actor), MobjRef::of(g.p_tick.mobj_ptr((*actor).target) as *mut mobj_t)) == 0
    {
        P_SetMobjState(g, MobjRef::of(actor), (*(*actor).info.ptr(&g.info)).seestate as statenum_t);
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_SpidRefire(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    A_FaceTarget(g, MobjRef::of(actor));
    if P_Random(g) < 10 as ::core::ffi::c_int {
        return;
    }
    if g.p_tick.mobj_ptr((*actor).target).is_null()
        || (*g.p_tick.mobj_ptr((*actor).target)).health <= 0 as ::core::ffi::c_int
        || P_CheckSight(g, MobjRef::of(actor), MobjRef::of(g.p_tick.mobj_ptr((*actor).target) as *mut mobj_t)) == 0
    {
        P_SetMobjState(g, MobjRef::of(actor), (*(*actor).info.ptr(&g.info)).seestate as statenum_t);
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_BspiAttack(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    if g.p_tick.mobj_ptr((*actor).target).is_null() {
        return;
    }
    A_FaceTarget(g, MobjRef::of(actor));
    P_SpawnMissile(g, MobjRef::of(actor), MobjRef::of(g.p_tick.mobj_ptr((*actor).target) as *mut mobj_t), MT_ARACHPLAZ);
}
#[no_mangle]
pub unsafe extern "C" fn A_TroopAttack(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    let mut damage: ::core::ffi::c_int = 0;
    if g.p_tick.mobj_ptr((*actor).target).is_null() {
        return;
    }
    A_FaceTarget(g, MobjRef::of(actor));
    if P_CheckMeleeRange(g, MobjRef::of(actor)) != 0 {
        S_StartSound(g, SoundOrigin::mobj(actor),
            sfx_claw as ::core::ffi::c_int,
        );
        damage = (P_Random(g) % 8 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            * 3 as ::core::ffi::c_int;
        P_DamageMobj(g, MobjRef::of(g.p_tick.mobj_ptr((*actor).target) as *mut mobj_t), MobjRef::of(actor), MobjRef::of(actor), damage);
        return;
    }
    P_SpawnMissile(g, MobjRef::of(actor), MobjRef::of(g.p_tick.mobj_ptr((*actor).target) as *mut mobj_t), MT_TROOPSHOT);
}
#[no_mangle]
pub unsafe extern "C" fn A_SargAttack(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    let mut damage: ::core::ffi::c_int = 0;
    if g.p_tick.mobj_ptr((*actor).target).is_null() {
        return;
    }
    A_FaceTarget(g, MobjRef::of(actor));
    if P_CheckMeleeRange(g, MobjRef::of(actor)) != 0 {
        damage = (P_Random(g) % 10 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            * 4 as ::core::ffi::c_int;
        P_DamageMobj(g, MobjRef::of(g.p_tick.mobj_ptr((*actor).target) as *mut mobj_t), MobjRef::of(actor), MobjRef::of(actor), damage);
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_HeadAttack(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    let mut damage: ::core::ffi::c_int = 0;
    if g.p_tick.mobj_ptr((*actor).target).is_null() {
        return;
    }
    A_FaceTarget(g, MobjRef::of(actor));
    if P_CheckMeleeRange(g, MobjRef::of(actor)) != 0 {
        damage = (P_Random(g) % 6 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            * 10 as ::core::ffi::c_int;
        P_DamageMobj(g, MobjRef::of(g.p_tick.mobj_ptr((*actor).target) as *mut mobj_t), MobjRef::of(actor), MobjRef::of(actor), damage);
        return;
    }
    P_SpawnMissile(g, MobjRef::of(actor), MobjRef::of(g.p_tick.mobj_ptr((*actor).target) as *mut mobj_t), MT_HEADSHOT);
}
#[no_mangle]
pub unsafe extern "C" fn A_CyberAttack(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    if g.p_tick.mobj_ptr((*actor).target).is_null() {
        return;
    }
    A_FaceTarget(g, MobjRef::of(actor));
    P_SpawnMissile(g, MobjRef::of(actor), MobjRef::of(g.p_tick.mobj_ptr((*actor).target) as *mut mobj_t), MT_ROCKET);
}
#[no_mangle]
pub unsafe extern "C" fn A_BruisAttack(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    let mut damage: ::core::ffi::c_int = 0;
    if g.p_tick.mobj_ptr((*actor).target).is_null() {
        return;
    }
    if P_CheckMeleeRange(g, MobjRef::of(actor)) != 0 {
        S_StartSound(g, SoundOrigin::mobj(actor),
            sfx_claw as ::core::ffi::c_int,
        );
        damage = (P_Random(g) % 8 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            * 10 as ::core::ffi::c_int;
        P_DamageMobj(g, MobjRef::of(g.p_tick.mobj_ptr((*actor).target) as *mut mobj_t), MobjRef::of(actor), MobjRef::of(actor), damage);
        return;
    }
    P_SpawnMissile(g, MobjRef::of(actor), MobjRef::of(g.p_tick.mobj_ptr((*actor).target) as *mut mobj_t), MT_BRUISERSHOT);
}
#[no_mangle]
pub unsafe extern "C" fn A_SkelMissile(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    let mut mo: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    if g.p_tick.mobj_ptr((*actor).target).is_null() {
        return;
    }
    A_FaceTarget(g, MobjRef::of(actor));
    (*actor).z += 16 as ::core::ffi::c_int * FRACUNIT;
    mo = P_SpawnMissile(g, MobjRef::of(actor), MobjRef::of(g.p_tick.mobj_ptr((*actor).target) as *mut mobj_t), MT_TRACER);
    (*actor).z -= 16 as ::core::ffi::c_int * FRACUNIT;
    (*mo).x += (*mo).momx;
    (*mo).y += (*mo).momy;
    (*mo).tracer = MobjRef::of(g.p_tick.mobj_ptr((*actor).target));
}
#[no_mangle]
pub unsafe extern "C" fn A_Tracer(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    let mut exact: angle_t = 0;
    let mut dist: fixed_t = 0;
    let mut slope: fixed_t = 0;
    let mut dest: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut th: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    if g.d_loop.gametic & 3 as ::core::ffi::c_int != 0 {
        return;
    }
    P_SpawnPuff(g, (*actor).x, (*actor).y, (*actor).z);
    th = P_SpawnMobj(g, 
        (*actor).x - (*actor).momx,
        (*actor).y - (*actor).momy,
        (*actor).z,
        MT_SMOKE,
    );
    (*th).momz = FRACUNIT as fixed_t;
    (*th).tics -= P_Random(g) & 3 as ::core::ffi::c_int;
    if (*th).tics < 1 as ::core::ffi::c_int {
        (*th).tics = 1 as ::core::ffi::c_int;
    }
    dest = g.p_tick.mobj_ptr((*actor).tracer) as *mut mobj_t;
    if dest.is_null() || (*dest).health <= 0 as ::core::ffi::c_int {
        return;
    }
    exact = R_PointToAngle2(g, (*actor).x, (*actor).y, (*dest).x, (*dest).y);
    if exact != (*actor).angle {
        if exact.wrapping_sub((*actor).angle) > 0x80000000 as ::core::ffi::c_uint {
            (*actor).angle = (*actor).angle.wrapping_sub(g.p_enemy.TRACEANGLE as angle_t);
            if exact.wrapping_sub((*actor).angle) < 0x80000000 as ::core::ffi::c_uint {
                (*actor).angle = exact;
            }
        } else {
            (*actor).angle = (*actor).angle.wrapping_add(g.p_enemy.TRACEANGLE as angle_t);
            if exact.wrapping_sub((*actor).angle) > 0x80000000 as ::core::ffi::c_uint {
                (*actor).angle = exact;
            }
        }
    }
    exact = (*actor).angle >> ANGLETOFINESHIFT;
    (*actor).momx = FixedMul(
        (*(*actor).info.ptr(&g.info)).speed as fixed_t,
        *g.tables.finecosine.offset(exact as isize),
    );
    (*actor).momy = FixedMul((*(*actor).info.ptr(&g.info)).speed as fixed_t, g.tables.finesine[exact as usize]);
    dist = P_AproxDistance((*dest).x - (*actor).x, (*dest).y - (*actor).y);
    dist = (dist as ::core::ffi::c_int / (*(*actor).info.ptr(&g.info)).speed) as fixed_t;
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
pub unsafe extern "C" fn A_SkelWhoosh(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    if g.p_tick.mobj_ptr((*actor).target).is_null() {
        return;
    }
    A_FaceTarget(g, MobjRef::of(actor));
    S_StartSound(g, SoundOrigin::mobj(actor),
        sfx_skeswg as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_SkelFist(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    let mut damage: ::core::ffi::c_int = 0;
    if g.p_tick.mobj_ptr((*actor).target).is_null() {
        return;
    }
    A_FaceTarget(g, MobjRef::of(actor));
    if P_CheckMeleeRange(g, MobjRef::of(actor)) != 0 {
        damage = (P_Random(g) % 10 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
            * 6 as ::core::ffi::c_int;
        S_StartSound(g, SoundOrigin::mobj(actor),
            sfx_skepch as ::core::ffi::c_int,
        );
        P_DamageMobj(g, MobjRef::of(g.p_tick.mobj_ptr((*actor).target) as *mut mobj_t), MobjRef::of(actor), MobjRef::of(actor), damage);
    }
}
#[no_mangle]
pub unsafe extern "C" fn PIT_VileCheck(g: &mut GameState, thing: MobjRef) -> boolean {
    let mut thing = thing.ptr(&g.p_tick);
    let mut maxdist: ::core::ffi::c_int = 0;
    let mut check: boolean = 0;
    if (*thing).flags & MF_CORPSE as ::core::ffi::c_int == 0 {
        return true_0 as boolean;
    }
    if (*thing).tics != -(1 as ::core::ffi::c_int) {
        return true_0 as boolean;
    }
    if (*(*thing).info.ptr(&g.info)).raisestate == S_NULL as ::core::ffi::c_int {
        return true_0 as boolean;
    }
    maxdist = (*(*thing).info.ptr(&g.info)).radius + g.info.mobjinfo[MT_VILE as ::core::ffi::c_int as usize].radius;
    if ((*thing).x as ::core::ffi::c_int - g.p_enemy.viletryx as ::core::ffi::c_int).wrapping_abs() > maxdist
        || ((*thing).y as ::core::ffi::c_int - g.p_enemy.viletryy as ::core::ffi::c_int).wrapping_abs() > maxdist
    {
        return true_0 as boolean;
    }
    g.p_enemy.corpsehit = MobjRef::of(thing);
    (*g.p_enemy.corpsehit.ptr(&g.p_tick)).momy = 0 as ::core::ffi::c_int as fixed_t;
    (*g.p_enemy.corpsehit.ptr(&g.p_tick)).momx = (*g.p_enemy.corpsehit.ptr(&g.p_tick)).momy;
    (*g.p_enemy.corpsehit.ptr(&g.p_tick)).height <<= 2 as ::core::ffi::c_int;
    check = { let __a0 = MobjRef::of(g.p_enemy.corpsehit.ptr(&g.p_tick)); let __a1 = (*g.p_enemy.corpsehit.ptr(&g.p_tick)).x; let __a2 = (*g.p_enemy.corpsehit.ptr(&g.p_tick)).y; P_CheckPosition(g, __a0, __a1, __a2) };
    (*g.p_enemy.corpsehit.ptr(&g.p_tick)).height >>= 2 as ::core::ffi::c_int;
    if check == 0 {
        return true_0 as boolean;
    }
    return false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn A_VileChase(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    let mut xl: ::core::ffi::c_int = 0;
    let mut xh: ::core::ffi::c_int = 0;
    let mut yl: ::core::ffi::c_int = 0;
    let mut yh: ::core::ffi::c_int = 0;
    let mut bx: ::core::ffi::c_int = 0;
    let mut by: ::core::ffi::c_int = 0;
    let mut info: *mut mobjinfo_t = ::core::ptr::null_mut::<mobjinfo_t>();
    let mut temp: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    if (*actor).movedir != DI_NODIR as ::core::ffi::c_int {
        g.p_enemy.viletryx =
            (*actor).x + (*(*actor).info.ptr(&g.info)).speed as fixed_t * g.p_enemy.xspeed[(*actor).movedir as usize];
        g.p_enemy.viletryy =
            (*actor).y + (*(*actor).info.ptr(&g.info)).speed as fixed_t * g.p_enemy.yspeed[(*actor).movedir as usize];
        xl = g.p_enemy.viletryx as ::core::ffi::c_int
            - bmaporgx as ::core::ffi::c_int
            - 32 as ::core::ffi::c_int * FRACUNIT * 2 as ::core::ffi::c_int
            >> MAPBLOCKSHIFT;
        xh = g.p_enemy.viletryx as ::core::ffi::c_int - bmaporgx as ::core::ffi::c_int
            + 32 as ::core::ffi::c_int * FRACUNIT * 2 as ::core::ffi::c_int
            >> MAPBLOCKSHIFT;
        yl = g.p_enemy.viletryy as ::core::ffi::c_int
            - bmaporgy as ::core::ffi::c_int
            - 32 as ::core::ffi::c_int * FRACUNIT * 2 as ::core::ffi::c_int
            >> MAPBLOCKSHIFT;
        yh = g.p_enemy.viletryy as ::core::ffi::c_int - bmaporgy as ::core::ffi::c_int
            + 32 as ::core::ffi::c_int * FRACUNIT * 2 as ::core::ffi::c_int
            >> MAPBLOCKSHIFT;
        g.p_enemy.vileobj = actor;
        bx = xl;
        while bx <= xh {
            by = yl;
            while by <= yh {
                if P_BlockThingsIterator(g, 
                    bx,
                    by,
                    Some(PIT_VileCheck as unsafe extern "C" fn(&mut GameState, MobjRef) -> boolean),
                ) == 0
                {
                    temp = g.p_tick.mobj_ptr((*actor).target) as *mut mobj_t;
                    (*actor).target = MobjRef::of(g.p_enemy.corpsehit.ptr(&g.p_tick) as *mut mobj_s);
                    A_FaceTarget(g, MobjRef::of(actor));
                    (*actor).target = MobjRef::of(temp as *mut mobj_s);
                    P_SetMobjState(g, MobjRef::of(actor), S_VILE_HEAL1);
                    { let __a0 = SoundOrigin::mobj(g.p_enemy.corpsehit.ptr(&g.p_tick)); S_StartSound(g, __a0, sfx_slop as ::core::ffi::c_int); };
                    info = (*g.p_enemy.corpsehit.ptr(&g.p_tick)).info.ptr(&g.info);
                    { let __a0 = MobjRef::of(g.p_enemy.corpsehit.ptr(&g.p_tick)); P_SetMobjState(g, __a0, (*info).raisestate as statenum_t); };
                    (*g.p_enemy.corpsehit.ptr(&g.p_tick)).height <<= 2 as ::core::ffi::c_int;
                    (*g.p_enemy.corpsehit.ptr(&g.p_tick)).flags = (*info).flags;
                    (*g.p_enemy.corpsehit.ptr(&g.p_tick)).health = (*info).spawnhealth;
                    (*g.p_enemy.corpsehit.ptr(&g.p_tick)).target = MobjRef::of(::core::ptr::null_mut::<mobj_s>());
                    return;
                }
                by += 1;
            }
            bx += 1;
        }
    }
    A_Chase(g, MobjRef::of(actor));
}
#[no_mangle]
pub unsafe extern "C" fn A_VileStart(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    S_StartSound(g, SoundOrigin::mobj(actor),
        sfx_vilatk as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_StartFire(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    S_StartSound(g, SoundOrigin::mobj(actor),
        sfx_flamst as ::core::ffi::c_int,
    );
    A_Fire(g, MobjRef::of(actor));
}
#[no_mangle]
pub unsafe extern "C" fn A_FireCrackle(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    S_StartSound(g, SoundOrigin::mobj(actor),
        sfx_flame as ::core::ffi::c_int,
    );
    A_Fire(g, MobjRef::of(actor));
}
#[no_mangle]
pub unsafe extern "C" fn A_Fire(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    let mut dest: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut target: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut an: ::core::ffi::c_uint = 0;
    dest = g.p_tick.mobj_ptr((*actor).tracer) as *mut mobj_t;
    if dest.is_null() {
        return;
    }
    target = P_SubstNullMobj(g.p_tick.mobj_ptr((*actor).target) as *mut mobj_t);
    if P_CheckSight(g, MobjRef::of(target), MobjRef::of(dest)) == 0 {
        return;
    }
    an = ((*dest).angle >> ANGLETOFINESHIFT) as ::core::ffi::c_uint;
    P_UnsetThingPosition(g, MobjRef::of(actor));
    (*actor).x = (*dest).x + FixedMul(24 as fixed_t * FRACUNIT, *g.tables.finecosine.offset(an as isize));
    (*actor).y = (*dest).y + FixedMul(24 as fixed_t * FRACUNIT, g.tables.finesine[an as usize]);
    (*actor).z = (*dest).z;
    P_SetThingPosition(g, MobjRef::of(actor));
}
#[no_mangle]
pub unsafe extern "C" fn A_VileTarget(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    let mut fog: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    if g.p_tick.mobj_ptr((*actor).target).is_null() {
        return;
    }
    A_FaceTarget(g, MobjRef::of(actor));
    fog = P_SpawnMobj(g, 
        (*g.p_tick.mobj_ptr((*actor).target)).x,
        (*g.p_tick.mobj_ptr((*actor).target)).x,
        (*g.p_tick.mobj_ptr((*actor).target)).z,
        MT_FIRE,
    );
    (*actor).tracer = MobjRef::of(fog as *mut mobj_s);
    (*fog).target = MobjRef::of(actor as *mut mobj_s);
    (*fog).tracer = MobjRef::of(g.p_tick.mobj_ptr((*actor).target));
    A_Fire(g, MobjRef::of(fog));
}
#[no_mangle]
pub unsafe extern "C" fn A_VileAttack(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    let mut fire: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut an: ::core::ffi::c_int = 0;
    if g.p_tick.mobj_ptr((*actor).target).is_null() {
        return;
    }
    A_FaceTarget(g, MobjRef::of(actor));
    if P_CheckSight(g, MobjRef::of(actor), MobjRef::of(g.p_tick.mobj_ptr((*actor).target) as *mut mobj_t)) == 0 {
        return;
    }
    S_StartSound(g, SoundOrigin::mobj(actor),
        sfx_barexp as ::core::ffi::c_int,
    );
    P_DamageMobj(g, 
        MobjRef::of(g.p_tick.mobj_ptr((*actor).target) as *mut mobj_t),
        MobjRef::of(actor),
        MobjRef::of(actor),
        20 as ::core::ffi::c_int,
    );
    (*g.p_tick.mobj_ptr((*actor).target)).momz =
        (1000 as ::core::ffi::c_int * FRACUNIT / (*(*g.p_tick.mobj_ptr((*actor).target)).info.ptr(&g.info)).mass) as fixed_t;
    an = ((*actor).angle >> ANGLETOFINESHIFT) as ::core::ffi::c_int;
    fire = g.p_tick.mobj_ptr((*actor).tracer) as *mut mobj_t;
    if fire.is_null() {
        return;
    }
    (*fire).x =
        (*g.p_tick.mobj_ptr((*actor).target)).x - FixedMul(24 as fixed_t * FRACUNIT, *g.tables.finecosine.offset(an as isize));
    (*fire).y = (*g.p_tick.mobj_ptr((*actor).target)).y - FixedMul(24 as fixed_t * FRACUNIT, g.tables.finesine[an as usize]);
    P_RadiusAttack(g, MobjRef::of(fire), MobjRef::of(actor), 70 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn A_FatRaise(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    A_FaceTarget(g, MobjRef::of(actor));
    S_StartSound(g, SoundOrigin::mobj(actor),
        sfx_manatk as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_FatAttack1(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    let mut mo: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut target: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut an: ::core::ffi::c_int = 0;
    A_FaceTarget(g, MobjRef::of(actor));
    (*actor).angle = (*actor).angle.wrapping_add(FATSPREAD as angle_t);
    target = P_SubstNullMobj(g.p_tick.mobj_ptr((*actor).target) as *mut mobj_t);
    P_SpawnMissile(g, MobjRef::of(actor), MobjRef::of(target), MT_FATSHOT);
    mo = P_SpawnMissile(g, MobjRef::of(actor), MobjRef::of(target), MT_FATSHOT);
    (*mo).angle = (*mo).angle.wrapping_add(FATSPREAD as angle_t);
    an = ((*mo).angle >> ANGLETOFINESHIFT) as ::core::ffi::c_int;
    (*mo).momx = FixedMul(
        (*(*mo).info.ptr(&g.info)).speed as fixed_t,
        *g.tables.finecosine.offset(an as isize),
    );
    (*mo).momy = FixedMul((*(*mo).info.ptr(&g.info)).speed as fixed_t, g.tables.finesine[an as usize]);
}
#[no_mangle]
pub unsafe extern "C" fn A_FatAttack2(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    let mut mo: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut target: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut an: ::core::ffi::c_int = 0;
    A_FaceTarget(g, MobjRef::of(actor));
    (*actor).angle = (*actor).angle.wrapping_sub(FATSPREAD as angle_t);
    target = P_SubstNullMobj(g.p_tick.mobj_ptr((*actor).target) as *mut mobj_t);
    P_SpawnMissile(g, MobjRef::of(actor), MobjRef::of(target), MT_FATSHOT);
    mo = P_SpawnMissile(g, MobjRef::of(actor), MobjRef::of(target), MT_FATSHOT);
    (*mo).angle = (*mo)
        .angle
        .wrapping_sub((FATSPREAD * 2 as ::core::ffi::c_int) as angle_t);
    an = ((*mo).angle >> ANGLETOFINESHIFT) as ::core::ffi::c_int;
    (*mo).momx = FixedMul(
        (*(*mo).info.ptr(&g.info)).speed as fixed_t,
        *g.tables.finecosine.offset(an as isize),
    );
    (*mo).momy = FixedMul((*(*mo).info.ptr(&g.info)).speed as fixed_t, g.tables.finesine[an as usize]);
}
#[no_mangle]
pub unsafe extern "C" fn A_FatAttack3(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    let mut mo: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut target: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut an: ::core::ffi::c_int = 0;
    A_FaceTarget(g, MobjRef::of(actor));
    target = P_SubstNullMobj(g.p_tick.mobj_ptr((*actor).target) as *mut mobj_t);
    mo = P_SpawnMissile(g, MobjRef::of(actor), MobjRef::of(target), MT_FATSHOT);
    (*mo).angle = (*mo)
        .angle
        .wrapping_sub((FATSPREAD / 2 as ::core::ffi::c_int) as angle_t);
    an = ((*mo).angle >> ANGLETOFINESHIFT) as ::core::ffi::c_int;
    (*mo).momx = FixedMul(
        (*(*mo).info.ptr(&g.info)).speed as fixed_t,
        *g.tables.finecosine.offset(an as isize),
    );
    (*mo).momy = FixedMul((*(*mo).info.ptr(&g.info)).speed as fixed_t, g.tables.finesine[an as usize]);
    mo = P_SpawnMissile(g, MobjRef::of(actor), MobjRef::of(target), MT_FATSHOT);
    (*mo).angle = (*mo)
        .angle
        .wrapping_add((FATSPREAD / 2 as ::core::ffi::c_int) as angle_t);
    an = ((*mo).angle >> ANGLETOFINESHIFT) as ::core::ffi::c_int;
    (*mo).momx = FixedMul(
        (*(*mo).info.ptr(&g.info)).speed as fixed_t,
        *g.tables.finecosine.offset(an as isize),
    );
    (*mo).momy = FixedMul((*(*mo).info.ptr(&g.info)).speed as fixed_t, g.tables.finesine[an as usize]);
}
#[no_mangle]
pub unsafe extern "C" fn A_SkullAttack(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    let mut dest: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut an: angle_t = 0;
    let mut dist: ::core::ffi::c_int = 0;
    if g.p_tick.mobj_ptr((*actor).target).is_null() {
        return;
    }
    dest = g.p_tick.mobj_ptr((*actor).target) as *mut mobj_t;
    (*actor).flags |= MF_SKULLFLY as ::core::ffi::c_int;
    S_StartSound(g, SoundOrigin::mobj(actor),
        (*(*actor).info.ptr(&g.info)).attacksound,
    );
    A_FaceTarget(g, MobjRef::of(actor));
    an = (*actor).angle >> ANGLETOFINESHIFT;
    (*actor).momx = FixedMul(SKULLSPEED, *g.tables.finecosine.offset(an as isize));
    (*actor).momy = FixedMul(SKULLSPEED, g.tables.finesine[an as usize]);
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
pub unsafe extern "C" fn A_PainShootSkull(g: &mut GameState, actor: MobjRef, mut angle: angle_t) {
    let mut actor = actor.ptr(&g.p_tick);
    let mut x: fixed_t = 0;
    let mut y: fixed_t = 0;
    let mut z: fixed_t = 0;
    let mut newmobj: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut an: angle_t = 0;
    let mut prestep: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut currentthinker: *mut thinker_t = ::core::ptr::null_mut::<thinker_t>();
    count = 0 as ::core::ffi::c_int;
    let mut ti_currentthinker: usize = 0;
    while ti_currentthinker < g.p_tick.thinkers.len() {
        currentthinker = g.p_tick.thinker_ptr(ti_currentthinker);
        ti_currentthinker += 1;
        if currentthinker.is_null() {
            continue;
        }
        if (*(currentthinker as *mut mobj_t)).type_0 as ::core::ffi::c_uint
                == MT_SKULL as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            count += 1;
        }
    }
    if count > 20 as ::core::ffi::c_int {
        return;
    }
    an = angle >> ANGLETOFINESHIFT;
    prestep = 4 as ::core::ffi::c_int * FRACUNIT
        + 3 as ::core::ffi::c_int
            * ((*(*actor).info.ptr(&g.info)).radius + g.info.mobjinfo[MT_SKULL as ::core::ffi::c_int as usize].radius)
            / 2 as ::core::ffi::c_int;
    x = (*actor).x + FixedMul(prestep as fixed_t, *g.tables.finecosine.offset(an as isize));
    y = (*actor).y + FixedMul(prestep as fixed_t, g.tables.finesine[an as usize]);
    z = ((*actor).z as ::core::ffi::c_int + 8 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    newmobj = P_SpawnMobj(g, x, y, z, MT_SKULL);
    if P_TryMove(g, MobjRef::of(newmobj), (*newmobj).x, (*newmobj).y) == 0 {
        P_DamageMobj(g, MobjRef::of(newmobj), MobjRef::of(actor), MobjRef::of(actor), 10000 as ::core::ffi::c_int);
        return;
    }
    (*newmobj).target = MobjRef::of(g.p_tick.mobj_ptr((*actor).target));
    A_SkullAttack(g, MobjRef::of(newmobj));
}
#[no_mangle]
pub unsafe extern "C" fn A_PainAttack(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    if g.p_tick.mobj_ptr((*actor).target).is_null() {
        return;
    }
    A_FaceTarget(g, MobjRef::of(actor));
    A_PainShootSkull(g, MobjRef::of(actor), (*actor).angle);
}
#[no_mangle]
pub unsafe extern "C" fn A_PainDie(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    A_Fall(g, MobjRef::of(actor));
    A_PainShootSkull(g, MobjRef::of(actor), (*actor).angle.wrapping_add(ANG90 as angle_t));
    A_PainShootSkull(g, MobjRef::of(actor), (*actor).angle.wrapping_add(ANG180));
    A_PainShootSkull(g, MobjRef::of(actor), (*actor).angle.wrapping_add(ANG270));
}
#[no_mangle]
pub unsafe extern "C" fn A_Scream(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    let mut sound: ::core::ffi::c_int = 0;
    match (*(*actor).info.ptr(&g.info)).deathsound {
        0 => return,
        59 | 60 | 61 => {
            sound = sfx_podth1 as ::core::ffi::c_int + P_Random(g) % 3 as ::core::ffi::c_int;
        }
        62 | 63 => {
            sound = sfx_bgdth1 as ::core::ffi::c_int + P_Random(g) % 2 as ::core::ffi::c_int;
        }
        _ => {
            sound = (*(*actor).info.ptr(&g.info)).deathsound;
        }
    }
    if (*actor).type_0 as ::core::ffi::c_uint
        == MT_SPIDER as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*actor).type_0 as ::core::ffi::c_uint
            == MT_CYBORG as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        S_StartSound(g, SoundOrigin::None, sound);
    } else {
        S_StartSound(g, SoundOrigin::mobj(actor), sound);
    };
}
#[no_mangle]
pub unsafe extern "C" fn A_XScream(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    S_StartSound(g, SoundOrigin::mobj(actor),
        sfx_slop as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_Pain(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    if (*(*actor).info.ptr(&g.info)).painsound != 0 {
        S_StartSound(g, SoundOrigin::mobj(actor),
            (*(*actor).info.ptr(&g.info)).painsound,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_Fall(g: &mut GameState, actor: MobjRef) {
    let mut actor = actor.ptr(&g.p_tick);
    (*actor).flags &= !(MF_SOLID as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn A_Explode(g: &mut GameState, thingy: MobjRef) {
    let mut thingy = thingy.ptr(&g.p_tick);
    P_RadiusAttack(g, 
        MobjRef::of(thingy),
        MobjRef::of(g.p_tick.mobj_ptr((*thingy).target) as *mut mobj_t),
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
pub unsafe extern "C" fn A_BossDeath(g: &mut GameState, mo: MobjRef) {
    let mut mo = mo.ptr(&g.p_tick);
    let mut th: *mut thinker_t = ::core::ptr::null_mut::<thinker_t>();
    let mut mo2: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut junk: line_t = line_s {
        v1: VertexRef::NONE,
        v2: VertexRef::NONE,
        dx: 0,
        dy: 0,
        flags: 0,
        special: 0,
        tag: 0,
        sidenum: [0; 2],
        bbox: [0; 4],
        slopetype: ST_HORIZONTAL,
        frontsector: SectorRef::NONE,
        backsector: SectorRef::NONE,
        validcount: 0,
        specialdata: SpecialRef::NONE,
    };
    let mut i: ::core::ffi::c_int = 0;
    if g.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        if g.g_game.gamemap != 7 as ::core::ffi::c_int {
            return;
        }
        if (*mo).type_0 as ::core::ffi::c_uint
            != MT_FATSO as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*mo).type_0 as ::core::ffi::c_uint
                != MT_BABY as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            return;
        }
    } else if CheckBossEnd(g, (*mo).type_0) == 0 {
        return;
    }
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if g.g_game.playeringame[i as usize] != 0 && g.g_game.players[i as usize].health > 0 as ::core::ffi::c_int {
            break;
        }
        i += 1;
    }
    if i == MAXPLAYERS {
        return;
    }
    let mut ti_th: usize = 0;
    while ti_th < g.p_tick.thinkers.len() {
        th = g.p_tick.thinker_ptr(ti_th);
        ti_th += 1;
        if th.is_null() {
            continue;
        }
        if !th.is_null() {
            mo2 = th as *mut mobj_t;
            if mo2 != mo
                && (*mo2).type_0 as ::core::ffi::c_uint == (*mo).type_0 as ::core::ffi::c_uint
                && (*mo2).health > 0 as ::core::ffi::c_int
            {
                return;
            }
        }
    }
    if g.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        if g.g_game.gamemap == 7 as ::core::ffi::c_int {
            if (*mo).type_0 as ::core::ffi::c_uint
                == MT_FATSO as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                junk.tag = 666 as ::core::ffi::c_short;
                EV_DoFloor(g, &raw mut junk, lowerFloorToLowest);
                return;
            }
            if (*mo).type_0 as ::core::ffi::c_uint
                == MT_BABY as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                junk.tag = 667 as ::core::ffi::c_short;
                EV_DoFloor(g, &raw mut junk, raiseToTexture);
                return;
            }
        }
    } else {
        match g.g_game.gameepisode {
            1 => {
                junk.tag = 666 as ::core::ffi::c_short;
                EV_DoFloor(g, &raw mut junk, lowerFloorToLowest);
                return;
            }
            4 => match g.g_game.gamemap {
                6 => {
                    junk.tag = 666 as ::core::ffi::c_short;
                    EV_DoDoor(g, &raw mut junk, vld_blazeOpen);
                    return;
                }
                8 => {
                    junk.tag = 666 as ::core::ffi::c_short;
                    EV_DoFloor(g, &raw mut junk, lowerFloorToLowest);
                    return;
                }
                _ => {}
            },
            _ => {}
        }
    }
    G_ExitLevel(g);
}
#[no_mangle]
pub unsafe extern "C" fn A_Hoof(g: &mut GameState, mo: MobjRef) {
    let mut mo = mo.ptr(&g.p_tick);
    S_StartSound(g, SoundOrigin::mobj(mo),
        sfx_hoof as ::core::ffi::c_int,
    );
    A_Chase(g, MobjRef::of(mo));
}
#[no_mangle]
pub unsafe extern "C" fn A_Metal(g: &mut GameState, mo: MobjRef) {
    let mut mo = mo.ptr(&g.p_tick);
    S_StartSound(g, SoundOrigin::mobj(mo),
        sfx_metal as ::core::ffi::c_int,
    );
    A_Chase(g, MobjRef::of(mo));
}
#[no_mangle]
pub unsafe extern "C" fn A_BabyMetal(g: &mut GameState, mo: MobjRef) {
    let mut mo = mo.ptr(&g.p_tick);
    S_StartSound(g, SoundOrigin::mobj(mo),
        sfx_bspwlk as ::core::ffi::c_int,
    );
    A_Chase(g, MobjRef::of(mo));
}
#[no_mangle]
pub unsafe extern "C" fn A_OpenShotgun2(g: &mut GameState, mut player: *mut player_t, mut psp: *mut pspdef_t) {
    S_StartSound(g, SoundOrigin::mobj((*player).mo.ptr(&g.p_tick)),
        sfx_dbopn as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_LoadShotgun2(g: &mut GameState, mut player: *mut player_t, mut psp: *mut pspdef_t) {
    S_StartSound(g, SoundOrigin::mobj((*player).mo.ptr(&g.p_tick)),
        sfx_dbload as ::core::ffi::c_int,
    );
}
#[no_mangle]
pub unsafe extern "C" fn A_CloseShotgun2(g: &mut GameState, mut player: *mut player_t, mut psp: *mut pspdef_t) {
    S_StartSound(g, SoundOrigin::mobj((*player).mo.ptr(&g.p_tick)),
        sfx_dbcls as ::core::ffi::c_int,
    );
    A_ReFire(g, player, psp);
}
#[no_mangle]
pub unsafe extern "C" fn A_BrainAwake(g: &mut GameState, mo: MobjRef) {
    let mut mo = mo.ptr(&g.p_tick);
    let mut thinker: *mut thinker_t = ::core::ptr::null_mut::<thinker_t>();
    let mut m: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    g.p_enemy.numbraintargets = 0 as ::core::ffi::c_int;
    g.p_enemy.braintargeton = 0 as ::core::ffi::c_int;
    let mut ti_thinker: usize = 0;
    while ti_thinker < g.p_tick.thinkers.len() {
        thinker = g.p_tick.thinker_ptr(ti_thinker);
        ti_thinker += 1;
        if thinker.is_null() {
            continue;
        }
        if !thinker.is_null() {
            m = thinker as *mut mobj_t;
            if (*m).type_0 as ::core::ffi::c_uint
                == MT_BOSSTARGET as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                g.p_enemy.braintargets[g.p_enemy.numbraintargets as usize] = m;
                g.p_enemy.numbraintargets += 1;
            }
        }
    }
    S_StartSound(g, SoundOrigin::None, sfx_bossit as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn A_BrainPain(g: &mut GameState, mo: MobjRef) {
    let mut mo = mo.ptr(&g.p_tick);
    S_StartSound(g, SoundOrigin::None, sfx_bospn as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn A_BrainScream(g: &mut GameState, mo: MobjRef) {
    let mut mo = mo.ptr(&g.p_tick);
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut z: ::core::ffi::c_int = 0;
    let mut th: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    x = (*mo).x as ::core::ffi::c_int - 196 as ::core::ffi::c_int * FRACUNIT;
    while x < (*mo).x as ::core::ffi::c_int + 320 as ::core::ffi::c_int * FRACUNIT {
        y = (*mo).y as ::core::ffi::c_int - 320 as ::core::ffi::c_int * FRACUNIT;
        z = 128 as ::core::ffi::c_int + P_Random(g) * 2 as ::core::ffi::c_int * FRACUNIT;
        th = P_SpawnMobj(g, x as fixed_t, y as fixed_t, z as fixed_t, MT_ROCKET);
        (*th).momz = (P_Random(g) * 512 as ::core::ffi::c_int) as fixed_t;
        P_SetMobjState(g, MobjRef::of(th), S_BRAINEXPLODE1);
        (*th).tics -= P_Random(g) & 7 as ::core::ffi::c_int;
        if (*th).tics < 1 as ::core::ffi::c_int {
            (*th).tics = 1 as ::core::ffi::c_int;
        }
        x += FRACUNIT * 8 as ::core::ffi::c_int;
    }
    S_StartSound(g, SoundOrigin::None, sfx_bosdth as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn A_BrainExplode(g: &mut GameState, mo: MobjRef) {
    let mut mo = mo.ptr(&g.p_tick);
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut z: ::core::ffi::c_int = 0;
    let mut th: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    x = (*mo).x as ::core::ffi::c_int + (P_Random(g) - P_Random(g)) * 2048 as ::core::ffi::c_int;
    y = (*mo).y as ::core::ffi::c_int;
    z = 128 as ::core::ffi::c_int + P_Random(g) * 2 as ::core::ffi::c_int * FRACUNIT;
    th = P_SpawnMobj(g, x as fixed_t, y as fixed_t, z as fixed_t, MT_ROCKET);
    (*th).momz = (P_Random(g) * 512 as ::core::ffi::c_int) as fixed_t;
    P_SetMobjState(g, MobjRef::of(th), S_BRAINEXPLODE1);
    (*th).tics -= P_Random(g) & 7 as ::core::ffi::c_int;
    if (*th).tics < 1 as ::core::ffi::c_int {
        (*th).tics = 1 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn A_BrainDie(g: &mut GameState, mo: MobjRef) {
    let mut mo = mo.ptr(&g.p_tick);
    G_ExitLevel(g);
}
#[no_mangle]
pub unsafe extern "C" fn A_BrainSpit(g: &mut GameState, mo: MobjRef) {
    let mut mo = mo.ptr(&g.p_tick);
    let mut targ: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut newmobj: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    static mut easy: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    easy ^= 1 as ::core::ffi::c_int;
    if g.g_game.gameskill as ::core::ffi::c_int <= sk_easy as ::core::ffi::c_int && easy == 0 {
        return;
    }
    targ = g.p_enemy.braintargets[g.p_enemy.braintargeton as usize];
    g.p_enemy.braintargeton = (g.p_enemy.braintargeton + 1 as ::core::ffi::c_int) % g.p_enemy.numbraintargets;
    newmobj = P_SpawnMissile(g, MobjRef::of(mo), MobjRef::of(targ), MT_SPAWNSHOT);
    (*newmobj).target = MobjRef::of(targ as *mut mobj_s);
    (*newmobj).reactiontime = ((*targ).y as ::core::ffi::c_int - (*mo).y as ::core::ffi::c_int)
        / (*newmobj).momy as ::core::ffi::c_int
        / (*(*newmobj).state.ptr(&g.info)).tics;
    S_StartSound(g, SoundOrigin::None, sfx_bospit as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn A_SpawnSound(g: &mut GameState, mo: MobjRef) {
    let mut mo = mo.ptr(&g.p_tick);
    S_StartSound(g, SoundOrigin::mobj(mo),
        sfx_boscub as ::core::ffi::c_int,
    );
    A_SpawnFly(g, MobjRef::of(mo));
}
#[no_mangle]
pub unsafe extern "C" fn A_SpawnFly(g: &mut GameState, mo: MobjRef) {
    let mut mo = mo.ptr(&g.p_tick);
    let mut newmobj: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut fog: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut targ: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut r: ::core::ffi::c_int = 0;
    let mut type_0: mobjtype_t = MT_PLAYER;
    (*mo).reactiontime -= 1;
    if (*mo).reactiontime != 0 {
        return;
    }
    targ = P_SubstNullMobj(g.p_tick.mobj_ptr((*mo).target) as *mut mobj_t);
    fog = P_SpawnMobj(g, (*targ).x, (*targ).y, (*targ).z, MT_SPAWNFIRE);
    S_StartSound(g, SoundOrigin::mobj(fog),
        sfx_telept as ::core::ffi::c_int,
    );
    r = P_Random(g);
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
    newmobj = P_SpawnMobj(g, (*targ).x, (*targ).y, (*targ).z, type_0);
    if P_LookForPlayers(g, MobjRef::of(newmobj), true_0 as boolean) != 0 {
        P_SetMobjState(g, MobjRef::of(newmobj), (*(*newmobj).info.ptr(&g.info)).seestate as statenum_t);
    }
    P_TeleportMove(g, MobjRef::of(newmobj), (*newmobj).x, (*newmobj).y);
    P_RemoveMobj(g, MobjRef::of(mo));
}
#[no_mangle]
pub unsafe extern "C" fn A_PlayerScream(g: &mut GameState, mo: MobjRef) {
    let mut mo = mo.ptr(&g.p_tick);
    let mut sound: ::core::ffi::c_int = sfx_pldeth as ::core::ffi::c_int;
    if g.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*mo).health < -(50 as ::core::ffi::c_int)
    {
        sound = sfx_pdiehi as ::core::ffi::c_int;
    }
    S_StartSound(g, SoundOrigin::mobj(mo), sound);
}

pub struct PEnemyState {
    pub opposite: [dirtype_t; 9],
    pub diags: [dirtype_t; 4],
    pub soundtarget: MobjRef,
    pub xspeed: [fixed_t; 8],
    pub yspeed: [fixed_t; 8],
    pub TRACEANGLE: ::core::ffi::c_int,
    pub corpsehit: MobjRef,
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
            soundtarget: MobjRef::NONE,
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
            corpsehit: MobjRef::NONE,
            vileobj: ::core::ptr::null::<mobj_t>() as *mut mobj_t,
            viletryx: 0,
            viletryy: 0,
            braintargets: [::core::ptr::null::<mobj_t>() as *mut mobj_t; 32],
            numbraintargets: 0,
            braintargeton: 0 as ::core::ffi::c_int,
        }
    }
}
