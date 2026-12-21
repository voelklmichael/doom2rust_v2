#![forbid(unsafe_code)]
use crate::types::VertexRef;
use crate::types::LineRef;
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
use crate::src::p_maputl::{P_AproxDistance, P_BlockThingsIterator, P_LineOpening, P_SetThingPosition, P_UnsetThingPosition};
use crate::src::p_mobj::{P_RemoveMobj, P_SetMobjState, P_SpawnMissile, P_SpawnMobj, P_SpawnPuff, P_SubstNullMobj};
use crate::src::p_pspr::{A_ReFire};

use crate::src::p_sight::{P_CheckSight};
use crate::src::p_switch::{P_UseSpecialLine};
use crate::src::r_main::{R_PointToAngle2};
use crate::src::s_sound::{SoundOrigin, S_StartSound};
use crate::src::game::{GameState};
use crate::src::p_setup::scratch_line;
pub fn P_RecursiveSound(g: &mut GameState, 
    sec: SectorRef,
    soundblocks: i32,
) {
    let mut i: i32 = 0;
    let mut check: LineRef = LineRef::NONE;
    let mut other: SectorRef = SectorRef::NONE;
    if sec.get(&g.p_setup).validcount == g.r_main.validcount
        && sec.get(&g.p_setup).soundtraversed <= soundblocks + 1
    {
        return;
    }
    sec.get_mut(&mut g.p_setup).validcount = g.r_main.validcount;
    sec.get_mut(&mut g.p_setup).soundtraversed = soundblocks + 1;
    sec.get_mut(&mut g.p_setup).soundtarget = g.p_enemy.soundtarget;
    i = 0;
    while i < sec.get(&g.p_setup).linecount {
        check = sec.line(&g.p_setup, (i) as usize);
        if !(check.get(&g.p_setup).flags as i32 & ML_TWOSIDED == 0) {
            P_LineOpening(g, check);
            if !(g.p_maputl.openrange <= 0) {
                if g.p_setup.sides[(check.get(&g.p_setup).sidenum[0 as usize]) as usize].sector
                    == sec
                {
                    other = g.p_setup.sides[check.get(&g.p_setup).sidenum[1] as usize].sector;
                } else {
                    other = g.p_setup.sides[check.get(&g.p_setup).sidenum[0] as usize].sector;
                }
                if check.get(&g.p_setup).flags as i32 & ML_SOUNDBLOCK != 0 {
                    if soundblocks == 0 {
                        P_RecursiveSound(g, other, 1);
                    }
                } else {
                    P_RecursiveSound(g, other, soundblocks);
                }
            }
        }
        i += 1;
    }
}
pub fn P_NoiseAlert(g: &mut GameState, target: MobjRef, emmiter: MobjRef) {
    g.p_enemy.soundtarget = target;
    g.r_main.validcount += 1;
    P_RecursiveSound(g, g.p_tick.mobj(emmiter).subsector.get(&g.p_setup).sector, 0);
}
pub fn P_CheckMeleeRange(g: &mut GameState, actor: MobjRef) -> boolean {
    let mut pl: MobjRef = MobjRef::NONE;
    let mut dist: fixed_t = 0;
    if !g.p_tick.alive(g.p_tick.mobj(actor).target) {
        return false_0 as boolean;
    }
    pl = g.p_tick.mobj(actor).target;
    dist = P_AproxDistance(g.p_tick.mobj(pl).x - g.p_tick.mobj(actor).x, g.p_tick.mobj(pl).y - g.p_tick.mobj(actor).y);
    if dist >= MELEERANGE - 20 * FRACUNIT + g.p_tick.mobj(pl).info.get(&g.info).radius {
        return false_0 as boolean;
    }
    if P_CheckSight(g, actor, g.p_tick.mobj(actor).target) == 0 {
        return false_0 as boolean;
    }
    return true_0 as boolean;
}
pub fn P_CheckMissileRange(g: &mut GameState, actor: MobjRef) -> boolean {
    let mut dist: fixed_t = 0;
    if P_CheckSight(g, actor, g.p_tick.mobj(actor).target) == 0 {
        return false_0 as boolean;
    }
    if g.p_tick.mobj(actor).flags & MF_JUSTHIT as i32 != 0 {
        g.p_tick.mobj_mut(actor).flags &= !(MF_JUSTHIT as i32);
        return true_0 as boolean;
    }
    if g.p_tick.mobj(actor).reactiontime != 0 {
        return false_0 as boolean;
    }
    dist = (P_AproxDistance(
        g.p_tick.mobj(actor).x - g.p_tick.mobj(g.p_tick.mobj(actor).target).x,
        g.p_tick.mobj(actor).y - g.p_tick.mobj(g.p_tick.mobj(actor).target).y,
    ) as i32
        - 64 * FRACUNIT) as fixed_t;
    if g.p_tick.mobj(actor).info.get(&g.info).meleestate == 0 {
        dist -= 128 * FRACUNIT;
    }
    dist >>= 16;
    if g.p_tick.mobj(actor).type_0
        == MT_VILE as i32 as u32
    {
        if dist > 14 * 64 {
            return false_0 as boolean;
        }
    }
    if g.p_tick.mobj(actor).type_0
        == MT_UNDEAD as i32 as u32
    {
        if dist < 196 {
            return false_0 as boolean;
        }
        dist >>= 1;
    }
    if g.p_tick.mobj(actor).type_0
        == MT_CYBORG as i32 as u32
        || g.p_tick.mobj(actor).type_0
            == MT_SPIDER as i32 as u32
        || g.p_tick.mobj(actor).type_0
            == MT_SKULL as i32 as u32
    {
        dist >>= 1;
    }
    if dist > 200 {
        dist = 200 as fixed_t;
    }
    if g.p_tick.mobj(actor).type_0
        == MT_CYBORG as i32 as u32
        && dist > 160
    {
        dist = 160 as fixed_t;
    }
    if P_Random(g) < dist {
        return false_0 as boolean;
    }
    return true_0 as boolean;
}
pub fn P_Move(g: &mut GameState, actor: MobjRef) -> boolean {
    let mut tryx: fixed_t = 0;
    let mut tryy: fixed_t = 0;
    let mut ld: LineRef = LineRef::NONE;
    let mut try_ok: boolean = 0;
    let mut good: boolean = 0;
    if g.p_tick.mobj(actor).movedir == DI_NODIR as i32 {
        return false_0 as boolean;
    }
    if g.p_tick.mobj(actor).movedir as u32 >= 8_u32 {
        I_Error(g, &::std::format!("Weird actor->movedir!"));
    }
    tryx = g.p_tick.mobj(actor).x + g.p_tick.mobj(actor).info.get(&g.info).speed as fixed_t * g.p_enemy.xspeed[g.p_tick.mobj(actor).movedir as usize];
    tryy = g.p_tick.mobj(actor).y + g.p_tick.mobj(actor).info.get(&g.info).speed as fixed_t * g.p_enemy.yspeed[g.p_tick.mobj(actor).movedir as usize];
    try_ok = P_TryMove(g, actor, tryx, tryy);
    if try_ok == 0 {
        if g.p_tick.mobj(actor).flags & MF_FLOAT as i32 != 0 && g.p_map.floatok != 0 {
            if g.p_tick.mobj(actor).z < g.p_map.tmfloorz {
                g.p_tick.mobj_mut(actor).z += FLOATSPEED;
            } else {
                g.p_tick.mobj_mut(actor).z -= FLOATSPEED;
            }
            g.p_tick.mobj_mut(actor).flags |= MF_INFLOAT as i32;
            return true_0 as boolean;
        }
        if g.p_map.numspechit == 0 {
            return false_0 as boolean;
        }
        g.p_tick.mobj_mut(actor).movedir = DI_NODIR as i32;
        good = false_0 as boolean;
        loop {
            let fresh0 = g.p_map.numspechit;
            g.p_map.numspechit = g.p_map.numspechit - 1;
            if !(fresh0 != 0) {
                break;
            }
            ld = g.p_map.spechit[g.p_map.numspechit as usize];
            if P_UseSpecialLine(g, actor, ld, 0) != 0 {
                good = true_0 as boolean;
            }
        }
        return good;
    } else {
        g.p_tick.mobj_mut(actor).flags &= !(MF_INFLOAT as i32);
    }
    if g.p_tick.mobj(actor).flags & MF_FLOAT as i32 == 0 {
        g.p_tick.mobj_mut(actor).z = g.p_tick.mobj(actor).floorz;
    }
    return true_0 as boolean;
}
pub fn P_TryWalk(g: &mut GameState, actor: MobjRef) -> boolean {
    if P_Move(g, actor) == 0 {
        return false_0 as boolean;
    }
    g.p_tick.mobj_mut(actor).movecount = P_Random(g) & 15;
    return true_0 as boolean;
}
pub fn P_NewChaseDir(g: &mut GameState, actor: MobjRef) {
    let mut deltax: fixed_t = 0;
    let mut deltay: fixed_t = 0;
    let mut d: [dirtype_t; 3] = [DI_EAST; 3];
    let mut tdir: i32 = 0;
    let mut olddir: dirtype_t = DI_EAST;
    let mut turnaround: dirtype_t = DI_EAST;
    if !g.p_tick.alive(g.p_tick.mobj(actor).target) {
        I_Error(g, &::std::format!("P_NewChaseDir: called with no target"));
    }
    olddir = g.p_tick.mobj(actor).movedir as dirtype_t;
    turnaround = g.p_enemy.opposite[olddir as usize];
    deltax = g.p_tick.mobj(g.p_tick.mobj(actor).target).x - g.p_tick.mobj(actor).x;
    deltay = g.p_tick.mobj(g.p_tick.mobj(actor).target).y - g.p_tick.mobj(actor).y;
    if deltax > 10 * FRACUNIT {
        d[1 as usize] = DI_EAST;
    } else if deltax < -10 * FRACUNIT {
        d[1 as usize] = DI_WEST;
    } else {
        d[1 as usize] = DI_NODIR;
    }
    if deltay < -10 * FRACUNIT {
        d[2 as usize] = DI_SOUTH;
    } else if deltay > 10 * FRACUNIT {
        d[2 as usize] = DI_NORTH;
    } else {
        d[2 as usize] = DI_NODIR;
    }
    if d[1 as usize]
        != DI_NODIR as i32 as u32
        && d[2 as usize]
            != DI_NODIR as i32 as u32
    {
        g.p_tick.mobj_mut(actor).movedir = g.p_enemy.diags[((((deltay < 0) as i32)
            << 1)
            + (deltax > 0) as i32)
            as usize] as i32;
        if g.p_tick.mobj(actor).movedir != turnaround as i32 && P_TryWalk(g, actor) != 0 {
            return;
        }
    }
    if P_Random(g) > 200
        || (deltay as i32).wrapping_abs() > (deltax as i32).wrapping_abs()
    {
        tdir = d[1 as usize] as i32;
        d[1 as usize] = d[2 as usize];
        d[2 as usize] = tdir as dirtype_t;
    }
    if d[1 as usize]
        == turnaround as u32
    {
        d[1 as usize] = DI_NODIR;
    }
    if d[2 as usize]
        == turnaround as u32
    {
        d[2 as usize] = DI_NODIR;
    }
    if d[1 as usize]
        != DI_NODIR as i32 as u32
    {
        g.p_tick.mobj_mut(actor).movedir = d[1 as usize] as i32;
        if P_TryWalk(g, actor) != 0 {
            return;
        }
    }
    if d[2 as usize]
        != DI_NODIR as i32 as u32
    {
        g.p_tick.mobj_mut(actor).movedir = d[2 as usize] as i32;
        if P_TryWalk(g, actor) != 0 {
            return;
        }
    }
    if olddir as u32 != DI_NODIR as i32 as u32 {
        g.p_tick.mobj_mut(actor).movedir = olddir as i32;
        if P_TryWalk(g, actor) != 0 {
            return;
        }
    }
    if P_Random(g) & 1 != 0 {
        tdir = DI_EAST as i32;
        while tdir <= DI_SOUTHEAST as i32 {
            if tdir != turnaround as i32 {
                g.p_tick.mobj_mut(actor).movedir = tdir;
                if P_TryWalk(g, actor) != 0 {
                    return;
                }
            }
            tdir += 1;
        }
    } else {
        tdir = DI_SOUTHEAST as i32;
        while tdir != DI_EAST as i32 - 1 {
            if tdir != turnaround as i32 {
                g.p_tick.mobj_mut(actor).movedir = tdir;
                if P_TryWalk(g, actor) != 0 {
                    return;
                }
            }
            tdir -= 1;
        }
    }
    if turnaround as u32 != DI_NODIR as i32 as u32 {
        g.p_tick.mobj_mut(actor).movedir = turnaround as i32;
        if P_TryWalk(g, actor) != 0 {
            return;
        }
    }
    g.p_tick.mobj_mut(actor).movedir = DI_NODIR as i32;
}
pub fn P_LookForPlayers(g: &mut GameState, 
    actor: MobjRef,
    allaround: boolean,
) -> boolean {
    let mut c: i32 = 0;
    let mut stop: i32 = 0;
    let mut player: PlayerRef = PlayerRef::NONE;
    let mut an: angle_t = 0;
    let mut dist: fixed_t = 0;
    c = 0;
    stop = g.p_tick.mobj(actor).lastlook - 1 & 3;
    let mut current_block_9: u64;
    loop {
        if !(g.g_game.playeringame[g.p_tick.mobj(actor).lastlook as usize] == 0) {
            let fresh1 = c;
            c = c + 1;
            if fresh1 == 2 || g.p_tick.mobj(actor).lastlook == stop {
                return false_0 as boolean;
            }
            player = PlayerRef::from_index(g.p_tick.mobj(actor).lastlook as i64);
            if !(player.get(&g.g_game).health <= 0) {
                if !(P_CheckSight(g, actor, player.get(&g.g_game).mo) == 0) {
                    if allaround == 0 {
                        an = R_PointToAngle2(g, 
                            g.p_tick.mobj(actor).x,
                            g.p_tick.mobj(actor).y,
                            g.p_tick.mobj(player.get(&g.g_game).mo).x,
                            g.p_tick.mobj(player.get(&g.g_game).mo).y,
                        )
                        .wrapping_sub(g.p_tick.mobj(actor).angle);
                        if an > ANG90 as angle_t && an < ANG270 {
                            dist = P_AproxDistance(
                                g.p_tick.mobj(player.get(&g.g_game).mo).x - g.p_tick.mobj(actor).x,
                                g.p_tick.mobj(player.get(&g.g_game).mo).y - g.p_tick.mobj(actor).y,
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
                            g.p_tick.mobj_mut(actor).target = player.get(&g.g_game).mo;
                            return true_0 as boolean;
                        }
                    }
                }
            }
        }
        g.p_tick.mobj_mut(actor).lastlook = g.p_tick.mobj(actor).lastlook + 1 & 3;
    }
}
pub fn A_KeenDie(g: &mut GameState, mo: MobjRef) {
    let mut th: MobjRef = MobjRef::NONE;
    let mut mo2: MobjRef = MobjRef::NONE;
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
    A_Fall(g, mo);
    let mut ti_th: usize = 0;
    while ti_th < g.p_tick.thinkers.len() {
        th = g.p_tick.thinker_mobj(ti_th);
        ti_th += 1;
        if th.is_none() {
            continue;
        }
        if !th.is_none() {
            mo2 = th;
            if mo2 != mo
                && g.p_tick.mobj(mo2).type_0 == g.p_tick.mobj(mo).type_0
                && g.p_tick.mobj(mo2).health > 0
            {
                return;
            }
        }
    }
    junk.tag = 666_i16;
    { let __j = scratch_line(&mut g.p_setup, junk); EV_DoDoor(g, __j, vld_open); }
}
pub fn A_Look(g: &mut GameState, actor: MobjRef) {
    let current_block: u64;
    let mut targ: MobjRef = MobjRef::NONE;
    g.p_tick.mobj_mut(actor).threshold = 0;
    targ = (g.p_tick.mobj(actor).subsector.get(&g.p_setup).sector).get(&g.p_setup).soundtarget;
    if !targ.is_none() && g.p_tick.mobj(targ).flags & MF_SHOOTABLE as i32 != 0 {
        g.p_tick.mobj_mut(actor).target = targ;
        if g.p_tick.mobj(actor).flags & MF_AMBUSH as i32 != 0 {
            if P_CheckSight(g, actor, g.p_tick.mobj(actor).target) != 0 {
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
            if P_LookForPlayers(g, actor, false_0 as boolean) == 0 {
                return;
            }
        }
        _ => {}
    }
    if g.p_tick.mobj(actor).info.get(&g.info).seesound != 0 {
        let mut sound: i32 = 0;
        match g.p_tick.mobj(actor).info.get(&g.info).seesound {
            36 | 37 | 38 => {
                sound = sfx_posit1 as i32 + P_Random(g) % 3;
            }
            39 | 40 => {
                sound = sfx_bgsit1 as i32 + P_Random(g) % 2;
            }
            _ => {
                sound = g.p_tick.mobj(actor).info.get(&g.info).seesound;
            }
        }
        if g.p_tick.mobj(actor).type_0
            == MT_SPIDER as i32 as u32
            || g.p_tick.mobj(actor).type_0
                == MT_CYBORG as i32 as u32
        {
            S_StartSound(g, SoundOrigin::None, sound);
        } else {
            S_StartSound(g, SoundOrigin::Mobj(actor), sound);
        }
    }
    P_SetMobjState(g, actor, g.p_tick.mobj(actor).info.get(&g.info).seestate as statenum_t);
}
pub fn A_Chase(g: &mut GameState, actor: MobjRef) {
    let mut delta: i32 = 0;
    if g.p_tick.mobj(actor).reactiontime != 0 {
        g.p_tick.mobj_mut(actor).reactiontime -= 1;
    }
    if g.p_tick.mobj(actor).threshold != 0 {
        if !g.p_tick.alive(g.p_tick.mobj(actor).target) || g.p_tick.mobj(g.p_tick.mobj(actor).target).health <= 0 {
            g.p_tick.mobj_mut(actor).threshold = 0;
        } else {
            g.p_tick.mobj_mut(actor).threshold -= 1;
        }
    }
    if g.p_tick.mobj(actor).movedir < 8 {
        g.p_tick.mobj_mut(actor).angle &= (7 << 29) as angle_t;
        delta = g.p_tick.mobj(actor)
            .angle
            .wrapping_sub((g.p_tick.mobj(actor).movedir << 29) as angle_t)
            as i32;
        if delta > 0 {
            g.p_tick.mobj_mut(actor).angle = g.p_tick.mobj(actor)
                .angle
                .wrapping_sub((ANG90 / 2) as angle_t);
        } else if delta < 0 {
            g.p_tick.mobj_mut(actor).angle = g.p_tick.mobj(actor)
                .angle
                .wrapping_add((ANG90 / 2) as angle_t);
        }
    }
    if !g.p_tick.alive(g.p_tick.mobj(actor).target)
        || g.p_tick.mobj(g.p_tick.mobj(actor).target).flags & MF_SHOOTABLE as i32 == 0
    {
        if P_LookForPlayers(g, actor, true_0 as boolean) != 0 {
            return;
        }
        P_SetMobjState(g, actor, g.p_tick.mobj(actor).info.get(&g.info).spawnstate as statenum_t);
        return;
    }
    if g.p_tick.mobj(actor).flags & MF_JUSTATTACKED as i32 != 0 {
        g.p_tick.mobj_mut(actor).flags &= !(MF_JUSTATTACKED as i32);
        if g.g_game.gameskill != sk_nightmare && g.d_main.fastparm == 0 {
            P_NewChaseDir(g, actor);
        }
        return;
    }
    if g.p_tick.mobj(actor).info.get(&g.info).meleestate != 0 && P_CheckMeleeRange(g, actor) != 0 {
        if g.p_tick.mobj(actor).info.get(&g.info).attacksound != 0 {
            S_StartSound(g, SoundOrigin::Mobj(actor),
                g.p_tick.mobj(actor).info.get(&g.info).attacksound,
            );
        }
        P_SetMobjState(g, actor, g.p_tick.mobj(actor).info.get(&g.info).meleestate as statenum_t);
        return;
    }
    if g.p_tick.mobj(actor).info.get(&g.info).missilestate != 0 {
        if !(g.g_game.gameskill < sk_nightmare
            && g.d_main.fastparm == 0
            && g.p_tick.mobj(actor).movecount != 0)
        {
            if !(P_CheckMissileRange(g, actor) == 0) {
                P_SetMobjState(g, actor, g.p_tick.mobj(actor).info.get(&g.info).missilestate as statenum_t);
                g.p_tick.mobj_mut(actor).flags |= MF_JUSTATTACKED as i32;
                return;
            }
        }
    }
    if g.g_game.netgame != 0
        && g.p_tick.mobj(actor).threshold == 0
        && P_CheckSight(g, actor, g.p_tick.mobj(actor).target) == 0
    {
        if P_LookForPlayers(g, actor, true_0 as boolean) != 0 {
            return;
        }
    }
    g.p_tick.mobj_mut(actor).movecount -= 1;
    if g.p_tick.mobj(actor).movecount < 0 || P_Move(g, actor) == 0 {
        P_NewChaseDir(g, actor);
    }
    if g.p_tick.mobj(actor).info.get(&g.info).activesound != 0 && P_Random(g) < 3 {
        S_StartSound(g, SoundOrigin::Mobj(actor),
            g.p_tick.mobj(actor).info.get(&g.info).activesound,
        );
    }
}
pub fn A_FaceTarget(g: &mut GameState, actor: MobjRef) {
    if !g.p_tick.alive(g.p_tick.mobj(actor).target) {
        return;
    }
    g.p_tick.mobj_mut(actor).flags &= !(MF_AMBUSH as i32);
    g.p_tick.mobj_mut(actor).angle = R_PointToAngle2(g, 
        g.p_tick.mobj(actor).x,
        g.p_tick.mobj(actor).y,
        g.p_tick.mobj(g.p_tick.mobj(actor).target).x,
        g.p_tick.mobj(g.p_tick.mobj(actor).target).y,
    );
    if g.p_tick.mobj(g.p_tick.mobj(actor).target).flags & MF_SHADOW as i32 != 0 {
        g.p_tick.mobj_mut(actor).angle = g.p_tick.mobj(actor)
            .angle
            .wrapping_add((P_Random(g) - P_Random(g) << 21) as angle_t);
    }
}
pub fn A_PosAttack(g: &mut GameState, actor: MobjRef) {
    let mut angle: i32 = 0;
    let mut damage: i32 = 0;
    let mut slope: i32 = 0;
    if !g.p_tick.alive(g.p_tick.mobj(actor).target) {
        return;
    }
    A_FaceTarget(g, actor);
    angle = g.p_tick.mobj(actor).angle as i32;
    slope = P_AimLineAttack(g, actor, angle as angle_t, MISSILERANGE) as i32;
    S_StartSound(g, SoundOrigin::Mobj(actor),
        sfx_pistol as i32,
    );
    angle += P_Random(g) - P_Random(g) << 20;
    damage =
        (P_Random(g) % 5 + 1) * 3;
    P_LineAttack(g, 
        actor,
        angle as angle_t,
        MISSILERANGE,
        slope as fixed_t,
        damage,
    );
}
pub fn A_SPosAttack(g: &mut GameState, actor: MobjRef) {
    let mut i: i32 = 0;
    let mut angle: i32 = 0;
    let mut bangle: i32 = 0;
    let mut damage: i32 = 0;
    let mut slope: i32 = 0;
    if !g.p_tick.alive(g.p_tick.mobj(actor).target) {
        return;
    }
    S_StartSound(g, SoundOrigin::Mobj(actor),
        sfx_shotgn as i32,
    );
    A_FaceTarget(g, actor);
    bangle = g.p_tick.mobj(actor).angle as i32;
    slope = P_AimLineAttack(g, actor, bangle as angle_t, MISSILERANGE) as i32;
    i = 0;
    while i < 3 {
        angle = bangle + (P_Random(g) - P_Random(g) << 20);
        damage = (P_Random(g) % 5 + 1)
            * 3;
        P_LineAttack(g, 
            actor,
            angle as angle_t,
            MISSILERANGE,
            slope as fixed_t,
            damage,
        );
        i += 1;
    }
}
pub fn A_CPosAttack(g: &mut GameState, actor: MobjRef) {
    let mut angle: i32 = 0;
    let mut bangle: i32 = 0;
    let mut damage: i32 = 0;
    let mut slope: i32 = 0;
    if !g.p_tick.alive(g.p_tick.mobj(actor).target) {
        return;
    }
    S_StartSound(g, SoundOrigin::Mobj(actor),
        sfx_shotgn as i32,
    );
    A_FaceTarget(g, actor);
    bangle = g.p_tick.mobj(actor).angle as i32;
    slope = P_AimLineAttack(g, actor, bangle as angle_t, MISSILERANGE) as i32;
    angle = bangle + (P_Random(g) - P_Random(g) << 20);
    damage =
        (P_Random(g) % 5 + 1) * 3;
    P_LineAttack(g, 
        actor,
        angle as angle_t,
        MISSILERANGE,
        slope as fixed_t,
        damage,
    );
}
pub fn A_CPosRefire(g: &mut GameState, actor: MobjRef) {
    A_FaceTarget(g, actor);
    if P_Random(g) < 40 {
        return;
    }
    if !g.p_tick.alive(g.p_tick.mobj(actor).target)
        || g.p_tick.mobj(g.p_tick.mobj(actor).target).health <= 0
        || P_CheckSight(g, actor, g.p_tick.mobj(actor).target) == 0
    {
        P_SetMobjState(g, actor, g.p_tick.mobj(actor).info.get(&g.info).seestate as statenum_t);
    }
}
pub fn A_SpidRefire(g: &mut GameState, actor: MobjRef) {
    A_FaceTarget(g, actor);
    if P_Random(g) < 10 {
        return;
    }
    if !g.p_tick.alive(g.p_tick.mobj(actor).target)
        || g.p_tick.mobj(g.p_tick.mobj(actor).target).health <= 0
        || P_CheckSight(g, actor, g.p_tick.mobj(actor).target) == 0
    {
        P_SetMobjState(g, actor, g.p_tick.mobj(actor).info.get(&g.info).seestate as statenum_t);
    }
}
pub fn A_BspiAttack(g: &mut GameState, actor: MobjRef) {
    if !g.p_tick.alive(g.p_tick.mobj(actor).target) {
        return;
    }
    A_FaceTarget(g, actor);
    P_SpawnMissile(g, actor, g.p_tick.mobj(actor).target, MT_ARACHPLAZ);
}
pub fn A_TroopAttack(g: &mut GameState, actor: MobjRef) {
    let mut damage: i32 = 0;
    if !g.p_tick.alive(g.p_tick.mobj(actor).target) {
        return;
    }
    A_FaceTarget(g, actor);
    if P_CheckMeleeRange(g, actor) != 0 {
        S_StartSound(g, SoundOrigin::Mobj(actor),
            sfx_claw as i32,
        );
        damage = (P_Random(g) % 8 + 1)
            * 3;
        P_DamageMobj(g, g.p_tick.mobj(actor).target, actor, actor, damage);
        return;
    }
    P_SpawnMissile(g, actor, g.p_tick.mobj(actor).target, MT_TROOPSHOT);
}
pub fn A_SargAttack(g: &mut GameState, actor: MobjRef) {
    let mut damage: i32 = 0;
    if !g.p_tick.alive(g.p_tick.mobj(actor).target) {
        return;
    }
    A_FaceTarget(g, actor);
    if P_CheckMeleeRange(g, actor) != 0 {
        damage = (P_Random(g) % 10 + 1)
            * 4;
        P_DamageMobj(g, g.p_tick.mobj(actor).target, actor, actor, damage);
    }
}
pub fn A_HeadAttack(g: &mut GameState, actor: MobjRef) {
    let mut damage: i32 = 0;
    if !g.p_tick.alive(g.p_tick.mobj(actor).target) {
        return;
    }
    A_FaceTarget(g, actor);
    if P_CheckMeleeRange(g, actor) != 0 {
        damage = (P_Random(g) % 6 + 1)
            * 10;
        P_DamageMobj(g, g.p_tick.mobj(actor).target, actor, actor, damage);
        return;
    }
    P_SpawnMissile(g, actor, g.p_tick.mobj(actor).target, MT_HEADSHOT);
}
pub fn A_CyberAttack(g: &mut GameState, actor: MobjRef) {
    if !g.p_tick.alive(g.p_tick.mobj(actor).target) {
        return;
    }
    A_FaceTarget(g, actor);
    P_SpawnMissile(g, actor, g.p_tick.mobj(actor).target, MT_ROCKET);
}
pub fn A_BruisAttack(g: &mut GameState, actor: MobjRef) {
    let mut damage: i32 = 0;
    if !g.p_tick.alive(g.p_tick.mobj(actor).target) {
        return;
    }
    if P_CheckMeleeRange(g, actor) != 0 {
        S_StartSound(g, SoundOrigin::Mobj(actor),
            sfx_claw as i32,
        );
        damage = (P_Random(g) % 8 + 1)
            * 10;
        P_DamageMobj(g, g.p_tick.mobj(actor).target, actor, actor, damage);
        return;
    }
    P_SpawnMissile(g, actor, g.p_tick.mobj(actor).target, MT_BRUISERSHOT);
}
pub fn A_SkelMissile(g: &mut GameState, actor: MobjRef) {
    let mut mo: MobjRef = MobjRef::NONE;
    if !g.p_tick.alive(g.p_tick.mobj(actor).target) {
        return;
    }
    A_FaceTarget(g, actor);
    g.p_tick.mobj_mut(actor).z += 16 * FRACUNIT;
    mo = P_SpawnMissile(g, actor, g.p_tick.mobj(actor).target, MT_TRACER);
    g.p_tick.mobj_mut(actor).z -= 16 * FRACUNIT;
    g.p_tick.mobj_mut(mo).x += g.p_tick.mobj(mo).momx;
    g.p_tick.mobj_mut(mo).y += g.p_tick.mobj(mo).momy;
    g.p_tick.mobj_mut(mo).tracer = g.p_tick.mobj(actor).target;
}
pub fn A_Tracer(g: &mut GameState, actor: MobjRef) {
    let mut exact: angle_t = 0;
    let mut dist: fixed_t = 0;
    let mut slope: fixed_t = 0;
    let mut dest: MobjRef = MobjRef::NONE;
    let mut th: MobjRef = MobjRef::NONE;
    if g.d_loop.gametic & 3 != 0 {
        return;
    }
    P_SpawnPuff(g, g.p_tick.mobj(actor).x, g.p_tick.mobj(actor).y, g.p_tick.mobj(actor).z);
    th = P_SpawnMobj(g, 
        g.p_tick.mobj(actor).x - g.p_tick.mobj(actor).momx,
        g.p_tick.mobj(actor).y - g.p_tick.mobj(actor).momy,
        g.p_tick.mobj(actor).z,
        MT_SMOKE,
    );
    g.p_tick.mobj_mut(th).momz = FRACUNIT as fixed_t;
    g.p_tick.mobj_mut(th).tics -= P_Random(g) & 3;
    if g.p_tick.mobj(th).tics < 1 {
        g.p_tick.mobj_mut(th).tics = 1;
    }
    dest = g.p_tick.mobj(actor).tracer;
    if dest.is_none() || g.p_tick.mobj(dest).health <= 0 {
        return;
    }
    exact = R_PointToAngle2(g, g.p_tick.mobj(actor).x, g.p_tick.mobj(actor).y, g.p_tick.mobj(dest).x, g.p_tick.mobj(dest).y);
    if exact != g.p_tick.mobj(actor).angle {
        if exact.wrapping_sub(g.p_tick.mobj(actor).angle) > 0x80000000_u32 {
            g.p_tick.mobj_mut(actor).angle = g.p_tick.mobj(actor).angle.wrapping_sub(g.p_enemy.TRACEANGLE as angle_t);
            if exact.wrapping_sub(g.p_tick.mobj(actor).angle) < 0x80000000_u32 {
                g.p_tick.mobj_mut(actor).angle = exact;
            }
        } else {
            g.p_tick.mobj_mut(actor).angle = g.p_tick.mobj(actor).angle.wrapping_add(g.p_enemy.TRACEANGLE as angle_t);
            if exact.wrapping_sub(g.p_tick.mobj(actor).angle) > 0x80000000_u32 {
                g.p_tick.mobj_mut(actor).angle = exact;
            }
        }
    }
    exact = g.p_tick.mobj(actor).angle >> ANGLETOFINESHIFT;
    g.p_tick.mobj_mut(actor).momx = FixedMul(
        g.p_tick.mobj(actor).info.get(&g.info).speed as fixed_t,
        g.tables.finesine[2048 + (exact) as usize],
    );
    g.p_tick.mobj_mut(actor).momy = FixedMul(g.p_tick.mobj(actor).info.get(&g.info).speed as fixed_t, g.tables.finesine[exact as usize]);
    dist = P_AproxDistance(g.p_tick.mobj(dest).x - g.p_tick.mobj(actor).x, g.p_tick.mobj(dest).y - g.p_tick.mobj(actor).y);
    dist = (dist as i32 / g.p_tick.mobj(actor).info.get(&g.info).speed) as fixed_t;
    if dist < 1 {
        dist = 1 as fixed_t;
    }
    slope = (g.p_tick.mobj(dest).z + 40 as fixed_t * FRACUNIT - g.p_tick.mobj(actor).z) / dist;
    if slope < g.p_tick.mobj(actor).momz {
        g.p_tick.mobj_mut(actor).momz -= FRACUNIT / 8;
    } else {
        g.p_tick.mobj_mut(actor).momz += FRACUNIT / 8;
    };
}
pub fn A_SkelWhoosh(g: &mut GameState, actor: MobjRef) {
    if !g.p_tick.alive(g.p_tick.mobj(actor).target) {
        return;
    }
    A_FaceTarget(g, actor);
    S_StartSound(g, SoundOrigin::Mobj(actor),
        sfx_skeswg as i32,
    );
}
pub fn A_SkelFist(g: &mut GameState, actor: MobjRef) {
    let mut damage: i32 = 0;
    if !g.p_tick.alive(g.p_tick.mobj(actor).target) {
        return;
    }
    A_FaceTarget(g, actor);
    if P_CheckMeleeRange(g, actor) != 0 {
        damage = (P_Random(g) % 10 + 1)
            * 6;
        S_StartSound(g, SoundOrigin::Mobj(actor),
            sfx_skepch as i32,
        );
        P_DamageMobj(g, g.p_tick.mobj(actor).target, actor, actor, damage);
    }
}
pub fn PIT_VileCheck(g: &mut GameState, thing: MobjRef) -> boolean {
    let mut maxdist: i32 = 0;
    let mut check: boolean = 0;
    if g.p_tick.mobj(thing).flags & MF_CORPSE as i32 == 0 {
        return true_0 as boolean;
    }
    if g.p_tick.mobj(thing).tics != -1 {
        return true_0 as boolean;
    }
    if g.p_tick.mobj(thing).info.get(&g.info).raisestate == S_NULL as i32 {
        return true_0 as boolean;
    }
    maxdist = g.p_tick.mobj(thing).info.get(&g.info).radius + g.info.mobjinfo[MT_VILE as i32 as usize].radius;
    if (g.p_tick.mobj(thing).x - g.p_enemy.viletryx).wrapping_abs() > maxdist
        || (g.p_tick.mobj(thing).y - g.p_enemy.viletryy).wrapping_abs() > maxdist
    {
        return true_0 as boolean;
    }
    g.p_enemy.corpsehit = thing;
    g.p_tick.mobj_mut(g.p_enemy.corpsehit).momy = 0 as fixed_t;
    g.p_tick.mobj_mut(g.p_enemy.corpsehit).momx = g.p_tick.mobj(g.p_enemy.corpsehit).momy;
    g.p_tick.mobj_mut(g.p_enemy.corpsehit).height <<= 2;
    check = { let __a0 = g.p_enemy.corpsehit; let __a1 = g.p_tick.mobj(g.p_enemy.corpsehit).x; let __a2 = g.p_tick.mobj(g.p_enemy.corpsehit).y; P_CheckPosition(g, __a0, __a1, __a2) };
    g.p_tick.mobj_mut(g.p_enemy.corpsehit).height >>= 2;
    if check == 0 {
        return true_0 as boolean;
    }
    return false_0 as boolean;
}
pub fn A_VileChase(g: &mut GameState, actor: MobjRef) {
    let mut xl: i32 = 0;
    let mut xh: i32 = 0;
    let mut yl: i32 = 0;
    let mut yh: i32 = 0;
    let mut bx: i32 = 0;
    let mut by: i32 = 0;
    let mut info: InfoRef = InfoRef::NONE;
    let mut temp: MobjRef = MobjRef::NONE;
    if g.p_tick.mobj(actor).movedir != DI_NODIR as i32 {
        g.p_enemy.viletryx =
            g.p_tick.mobj(actor).x + g.p_tick.mobj(actor).info.get(&g.info).speed as fixed_t * g.p_enemy.xspeed[g.p_tick.mobj(actor).movedir as usize];
        g.p_enemy.viletryy =
            g.p_tick.mobj(actor).y + g.p_tick.mobj(actor).info.get(&g.info).speed as fixed_t * g.p_enemy.yspeed[g.p_tick.mobj(actor).movedir as usize];
        xl = g.p_enemy.viletryx
            - g.p_setup.bmaporgx
            - 32 * FRACUNIT * 2
            >> MAPBLOCKSHIFT;
        xh = g.p_enemy.viletryx - g.p_setup.bmaporgx
            + 32 * FRACUNIT * 2
            >> MAPBLOCKSHIFT;
        yl = g.p_enemy.viletryy
            - g.p_setup.bmaporgy
            - 32 * FRACUNIT * 2
            >> MAPBLOCKSHIFT;
        yh = g.p_enemy.viletryy - g.p_setup.bmaporgy
            + 32 * FRACUNIT * 2
            >> MAPBLOCKSHIFT;
        g.p_enemy.vileobj = actor;
        bx = xl;
        while bx <= xh {
            by = yl;
            while by <= yh {
                if P_BlockThingsIterator(g, 
                    bx,
                    by,
                    Some(PIT_VileCheck),
                ) == 0
                {
                    temp = g.p_tick.mobj(actor).target;
                    g.p_tick.mobj_mut(actor).target = g.p_enemy.corpsehit;
                    A_FaceTarget(g, actor);
                    g.p_tick.mobj_mut(actor).target = temp;
                    P_SetMobjState(g, actor, S_VILE_HEAL1);
                    { let __a0 = SoundOrigin::mobj(g.p_enemy.corpsehit); S_StartSound(g, __a0, sfx_slop as i32); };
                    info = g.p_tick.mobj(g.p_enemy.corpsehit).info;
                    { let __a0 = g.p_enemy.corpsehit; P_SetMobjState(g, __a0, info.get(&g.info).raisestate as statenum_t); };
                    g.p_tick.mobj_mut(g.p_enemy.corpsehit).height <<= 2;
                    g.p_tick.mobj_mut(g.p_enemy.corpsehit).flags = info.get(&g.info).flags;
                    g.p_tick.mobj_mut(g.p_enemy.corpsehit).health = info.get(&g.info).spawnhealth;
                    g.p_tick.mobj_mut(g.p_enemy.corpsehit).target = MobjRef::NONE;
                    return;
                }
                by += 1;
            }
            bx += 1;
        }
    }
    A_Chase(g, actor);
}
pub fn A_VileStart(g: &mut GameState, actor: MobjRef) {
    S_StartSound(g, SoundOrigin::Mobj(actor),
        sfx_vilatk as i32,
    );
}
pub fn A_StartFire(g: &mut GameState, actor: MobjRef) {
    S_StartSound(g, SoundOrigin::Mobj(actor),
        sfx_flamst as i32,
    );
    A_Fire(g, actor);
}
pub fn A_FireCrackle(g: &mut GameState, actor: MobjRef) {
    S_StartSound(g, SoundOrigin::Mobj(actor),
        sfx_flame as i32,
    );
    A_Fire(g, actor);
}
pub fn A_Fire(g: &mut GameState, actor: MobjRef) {
    let mut dest: MobjRef = MobjRef::NONE;
    let mut target: MobjRef = MobjRef::NONE;
    let mut an: u32 = 0;
    dest = g.p_tick.mobj(actor).tracer;
    if dest.is_none() {
        return;
    }
    target = P_SubstNullMobj(g, g.p_tick.mobj(actor).target);
    if P_CheckSight(g, target, dest) == 0 {
        return;
    }
    an = g.p_tick.mobj(dest).angle >> ANGLETOFINESHIFT;
    P_UnsetThingPosition(g, actor);
    g.p_tick.mobj_mut(actor).x = g.p_tick.mobj(dest).x + FixedMul(24 as fixed_t * FRACUNIT, g.tables.finesine[2048 + (an) as usize]);
    g.p_tick.mobj_mut(actor).y = g.p_tick.mobj(dest).y + FixedMul(24 as fixed_t * FRACUNIT, g.tables.finesine[an as usize]);
    g.p_tick.mobj_mut(actor).z = g.p_tick.mobj(dest).z;
    P_SetThingPosition(g, actor);
}
pub fn A_VileTarget(g: &mut GameState, actor: MobjRef) {
    let mut fog: MobjRef = MobjRef::NONE;
    if !g.p_tick.alive(g.p_tick.mobj(actor).target) {
        return;
    }
    A_FaceTarget(g, actor);
    fog = P_SpawnMobj(g, 
        g.p_tick.mobj(g.p_tick.mobj(actor).target).x,
        g.p_tick.mobj(g.p_tick.mobj(actor).target).x,
        g.p_tick.mobj(g.p_tick.mobj(actor).target).z,
        MT_FIRE,
    );
    g.p_tick.mobj_mut(actor).tracer = fog;
    g.p_tick.mobj_mut(fog).target = actor;
    g.p_tick.mobj_mut(fog).tracer = g.p_tick.mobj(actor).target;
    A_Fire(g, fog);
}
pub fn A_VileAttack(g: &mut GameState, actor: MobjRef) {
    let mut fire: MobjRef = MobjRef::NONE;
    let mut an: i32 = 0;
    if !g.p_tick.alive(g.p_tick.mobj(actor).target) {
        return;
    }
    A_FaceTarget(g, actor);
    if P_CheckSight(g, actor, g.p_tick.mobj(actor).target) == 0 {
        return;
    }
    S_StartSound(g, SoundOrigin::Mobj(actor),
        sfx_barexp as i32,
    );
    P_DamageMobj(g, 
        g.p_tick.mobj(actor).target,
        actor,
        actor,
        20,
    );
    g.p_tick.mobj_mut(g.p_tick.mobj(actor).target).momz =
        (1000 * FRACUNIT / g.p_tick.mobj(g.p_tick.mobj(actor).target).info.get(&g.info).mass) as fixed_t;
    an = (g.p_tick.mobj(actor).angle >> ANGLETOFINESHIFT) as i32;
    fire = g.p_tick.mobj(actor).tracer;
    if fire.is_none() {
        return;
    }
    g.p_tick.mobj_mut(fire).x =
        g.p_tick.mobj(g.p_tick.mobj(actor).target).x - FixedMul(24 as fixed_t * FRACUNIT, g.tables.finesine[2048 + (an) as usize]);
    g.p_tick.mobj_mut(fire).y = g.p_tick.mobj(g.p_tick.mobj(actor).target).y - FixedMul(24 as fixed_t * FRACUNIT, g.tables.finesine[an as usize]);
    P_RadiusAttack(g, fire, actor, 70);
}
pub fn A_FatRaise(g: &mut GameState, actor: MobjRef) {
    A_FaceTarget(g, actor);
    S_StartSound(g, SoundOrigin::Mobj(actor),
        sfx_manatk as i32,
    );
}
pub fn A_FatAttack1(g: &mut GameState, actor: MobjRef) {
    let mut mo: MobjRef = MobjRef::NONE;
    let mut target: MobjRef = MobjRef::NONE;
    let mut an: i32 = 0;
    A_FaceTarget(g, actor);
    g.p_tick.mobj_mut(actor).angle = g.p_tick.mobj(actor).angle.wrapping_add(FATSPREAD as angle_t);
    target = P_SubstNullMobj(g, g.p_tick.mobj(actor).target);
    P_SpawnMissile(g, actor, target, MT_FATSHOT);
    mo = P_SpawnMissile(g, actor, target, MT_FATSHOT);
    g.p_tick.mobj_mut(mo).angle = g.p_tick.mobj(mo).angle.wrapping_add(FATSPREAD as angle_t);
    an = (g.p_tick.mobj(mo).angle >> ANGLETOFINESHIFT) as i32;
    g.p_tick.mobj_mut(mo).momx = FixedMul(
        g.p_tick.mobj(mo).info.get(&g.info).speed as fixed_t,
        g.tables.finesine[2048 + (an) as usize],
    );
    g.p_tick.mobj_mut(mo).momy = FixedMul(g.p_tick.mobj(mo).info.get(&g.info).speed as fixed_t, g.tables.finesine[an as usize]);
}
pub fn A_FatAttack2(g: &mut GameState, actor: MobjRef) {
    let mut mo: MobjRef = MobjRef::NONE;
    let mut target: MobjRef = MobjRef::NONE;
    let mut an: i32 = 0;
    A_FaceTarget(g, actor);
    g.p_tick.mobj_mut(actor).angle = g.p_tick.mobj(actor).angle.wrapping_sub(FATSPREAD as angle_t);
    target = P_SubstNullMobj(g, g.p_tick.mobj(actor).target);
    P_SpawnMissile(g, actor, target, MT_FATSHOT);
    mo = P_SpawnMissile(g, actor, target, MT_FATSHOT);
    g.p_tick.mobj_mut(mo).angle = g.p_tick.mobj(mo)
        .angle
        .wrapping_sub((FATSPREAD * 2) as angle_t);
    an = (g.p_tick.mobj(mo).angle >> ANGLETOFINESHIFT) as i32;
    g.p_tick.mobj_mut(mo).momx = FixedMul(
        g.p_tick.mobj(mo).info.get(&g.info).speed as fixed_t,
        g.tables.finesine[2048 + (an) as usize],
    );
    g.p_tick.mobj_mut(mo).momy = FixedMul(g.p_tick.mobj(mo).info.get(&g.info).speed as fixed_t, g.tables.finesine[an as usize]);
}
pub fn A_FatAttack3(g: &mut GameState, actor: MobjRef) {
    let mut mo: MobjRef = MobjRef::NONE;
    let mut target: MobjRef = MobjRef::NONE;
    let mut an: i32 = 0;
    A_FaceTarget(g, actor);
    target = P_SubstNullMobj(g, g.p_tick.mobj(actor).target);
    mo = P_SpawnMissile(g, actor, target, MT_FATSHOT);
    g.p_tick.mobj_mut(mo).angle = g.p_tick.mobj(mo)
        .angle
        .wrapping_sub((FATSPREAD / 2) as angle_t);
    an = (g.p_tick.mobj(mo).angle >> ANGLETOFINESHIFT) as i32;
    g.p_tick.mobj_mut(mo).momx = FixedMul(
        g.p_tick.mobj(mo).info.get(&g.info).speed as fixed_t,
        g.tables.finesine[2048 + (an) as usize],
    );
    g.p_tick.mobj_mut(mo).momy = FixedMul(g.p_tick.mobj(mo).info.get(&g.info).speed as fixed_t, g.tables.finesine[an as usize]);
    mo = P_SpawnMissile(g, actor, target, MT_FATSHOT);
    g.p_tick.mobj_mut(mo).angle = g.p_tick.mobj(mo)
        .angle
        .wrapping_add((FATSPREAD / 2) as angle_t);
    an = (g.p_tick.mobj(mo).angle >> ANGLETOFINESHIFT) as i32;
    g.p_tick.mobj_mut(mo).momx = FixedMul(
        g.p_tick.mobj(mo).info.get(&g.info).speed as fixed_t,
        g.tables.finesine[2048 + (an) as usize],
    );
    g.p_tick.mobj_mut(mo).momy = FixedMul(g.p_tick.mobj(mo).info.get(&g.info).speed as fixed_t, g.tables.finesine[an as usize]);
}
pub fn A_SkullAttack(g: &mut GameState, actor: MobjRef) {
    let mut dest: MobjRef = MobjRef::NONE;
    let mut an: angle_t = 0;
    let mut dist: i32 = 0;
    if !g.p_tick.alive(g.p_tick.mobj(actor).target) {
        return;
    }
    dest = g.p_tick.mobj(actor).target;
    g.p_tick.mobj_mut(actor).flags |= MF_SKULLFLY as i32;
    S_StartSound(g, SoundOrigin::Mobj(actor),
        g.p_tick.mobj(actor).info.get(&g.info).attacksound,
    );
    A_FaceTarget(g, actor);
    an = g.p_tick.mobj(actor).angle >> ANGLETOFINESHIFT;
    g.p_tick.mobj_mut(actor).momx = FixedMul(SKULLSPEED, g.tables.finesine[2048 + (an) as usize]);
    g.p_tick.mobj_mut(actor).momy = FixedMul(SKULLSPEED, g.tables.finesine[an as usize]);
    dist = P_AproxDistance(g.p_tick.mobj(dest).x - g.p_tick.mobj(actor).x, g.p_tick.mobj(dest).y - g.p_tick.mobj(actor).y) as i32;
    dist = dist / SKULLSPEED;
    if dist < 1 {
        dist = 1;
    }
    g.p_tick.mobj_mut(actor).momz = ((g.p_tick.mobj(dest).z
        + (g.p_tick.mobj(dest).height >> 1)
        - g.p_tick.mobj(actor).z)
        / dist) as fixed_t;
}
pub fn A_PainShootSkull(g: &mut GameState, actor: MobjRef, angle: angle_t) {
    let mut x: fixed_t = 0;
    let mut y: fixed_t = 0;
    let mut z: fixed_t = 0;
    let mut newmobj: MobjRef = MobjRef::NONE;
    let mut an: angle_t = 0;
    let mut prestep: i32 = 0;
    let mut count: i32 = 0;
    let mut currentthinker: MobjRef = MobjRef::NONE;
    count = 0;
    let mut ti_currentthinker: usize = 0;
    while ti_currentthinker < g.p_tick.thinkers.len() {
        currentthinker = g.p_tick.thinker_mobj(ti_currentthinker);
        ti_currentthinker += 1;
        if currentthinker.is_none() {
            continue;
        }
        if g.p_tick.mobj(currentthinker).type_0
                == MT_SKULL as i32 as u32
        {
            count += 1;
        }
    }
    if count > 20 {
        return;
    }
    an = angle >> ANGLETOFINESHIFT;
    prestep = 4 * FRACUNIT
        + 3
            * (g.p_tick.mobj(actor).info.get(&g.info).radius + g.info.mobjinfo[MT_SKULL as i32 as usize].radius)
            / 2;
    x = g.p_tick.mobj(actor).x + FixedMul(prestep as fixed_t, g.tables.finesine[2048 + (an) as usize]);
    y = g.p_tick.mobj(actor).y + FixedMul(prestep as fixed_t, g.tables.finesine[an as usize]);
    z = (g.p_tick.mobj(actor).z + 8 * FRACUNIT) as fixed_t;
    newmobj = P_SpawnMobj(g, x, y, z, MT_SKULL);
    if P_TryMove(g, newmobj, g.p_tick.mobj(newmobj).x, g.p_tick.mobj(newmobj).y) == 0 {
        P_DamageMobj(g, newmobj, actor, actor, 10000);
        return;
    }
    g.p_tick.mobj_mut(newmobj).target = g.p_tick.mobj(actor).target;
    A_SkullAttack(g, newmobj);
}
pub fn A_PainAttack(g: &mut GameState, actor: MobjRef) {
    if !g.p_tick.alive(g.p_tick.mobj(actor).target) {
        return;
    }
    A_FaceTarget(g, actor);
    A_PainShootSkull(g, actor, g.p_tick.mobj(actor).angle);
}
pub fn A_PainDie(g: &mut GameState, actor: MobjRef) {
    A_Fall(g, actor);
    A_PainShootSkull(g, actor, g.p_tick.mobj(actor).angle.wrapping_add(ANG90 as angle_t));
    A_PainShootSkull(g, actor, g.p_tick.mobj(actor).angle.wrapping_add(ANG180));
    A_PainShootSkull(g, actor, g.p_tick.mobj(actor).angle.wrapping_add(ANG270));
}
pub fn A_Scream(g: &mut GameState, actor: MobjRef) {
    let mut sound: i32 = 0;
    match g.p_tick.mobj(actor).info.get(&g.info).deathsound {
        0 => return,
        59 | 60 | 61 => {
            sound = sfx_podth1 as i32 + P_Random(g) % 3;
        }
        62 | 63 => {
            sound = sfx_bgdth1 as i32 + P_Random(g) % 2;
        }
        _ => {
            sound = g.p_tick.mobj(actor).info.get(&g.info).deathsound;
        }
    }
    if g.p_tick.mobj(actor).type_0
        == MT_SPIDER as i32 as u32
        || g.p_tick.mobj(actor).type_0
            == MT_CYBORG as i32 as u32
    {
        S_StartSound(g, SoundOrigin::None, sound);
    } else {
        S_StartSound(g, SoundOrigin::Mobj(actor), sound);
    };
}
pub fn A_XScream(g: &mut GameState, actor: MobjRef) {
    S_StartSound(g, SoundOrigin::Mobj(actor),
        sfx_slop as i32,
    );
}
pub fn A_Pain(g: &mut GameState, actor: MobjRef) {
    if g.p_tick.mobj(actor).info.get(&g.info).painsound != 0 {
        S_StartSound(g, SoundOrigin::Mobj(actor),
            g.p_tick.mobj(actor).info.get(&g.info).painsound,
        );
    }
}
pub fn A_Fall(g: &mut GameState, actor: MobjRef) {
    g.p_tick.mobj_mut(actor).flags &= !(MF_SOLID as i32);
}
pub fn A_Explode(g: &mut GameState, thingy: MobjRef) {
    P_RadiusAttack(g, 
        thingy,
        g.p_tick.mobj(thingy).target,
        128,
    );
}
fn CheckBossEnd(g: &mut GameState, motype: mobjtype_t) -> boolean {
    if g.doomstat.gameversion
        < exe_ultimate as i32 as u32
    {
        if g.g_game.gamemap != 8 {
            return false_0 as boolean;
        }
        if motype == MT_BRUISER as i32 as u32
            && g.g_game.gameepisode != 1
        {
            return false_0 as boolean;
        }
        return true_0 as boolean;
    } else {
        match g.g_game.gameepisode {
            1 => {
                return (g.g_game.gamemap == 8
                    && motype
                        == MT_BRUISER as i32 as u32)
                    as i32 as boolean;
            }
            2 => {
                return (g.g_game.gamemap == 8
                    && motype
                        == MT_CYBORG as i32 as u32)
                    as i32 as boolean;
            }
            3 => {
                return (g.g_game.gamemap == 8
                    && motype
                        == MT_SPIDER as i32 as u32)
                    as i32 as boolean;
            }
            4 => {
                return (g.g_game.gamemap == 6
                    && motype
                        == MT_CYBORG as i32 as u32
                    || g.g_game.gamemap == 8
                        && motype
                            == MT_SPIDER as i32 as u32)
                    as i32 as boolean;
            }
            _ => {
                return (g.g_game.gamemap == 8) as i32 as boolean;
            }
        }
    };
}
pub fn A_BossDeath(g: &mut GameState, mo: MobjRef) {
    let mut th: MobjRef = MobjRef::NONE;
    let mut mo2: MobjRef = MobjRef::NONE;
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
    let mut i: i32 = 0;
    if g.doomstat.gamemode == commercial as i32 as u32 {
        if g.g_game.gamemap != 7 {
            return;
        }
        if g.p_tick.mobj(mo).type_0
            != MT_FATSO as i32 as u32
            && g.p_tick.mobj(mo).type_0
                != MT_BABY as i32 as u32
        {
            return;
        }
    } else if CheckBossEnd(g, g.p_tick.mobj(mo).type_0) == 0 {
        return;
    }
    i = 0;
    while i < MAXPLAYERS {
        if g.g_game.playeringame[i as usize] != 0 && g.g_game.players[i as usize].health > 0 {
            break;
        }
        i += 1;
    }
    if i == MAXPLAYERS {
        return;
    }
    let mut ti_th: usize = 0;
    while ti_th < g.p_tick.thinkers.len() {
        th = g.p_tick.thinker_mobj(ti_th);
        ti_th += 1;
        if th.is_none() {
            continue;
        }
        if !th.is_none() {
            mo2 = th;
            if mo2 != mo
                && g.p_tick.mobj(mo2).type_0 == g.p_tick.mobj(mo).type_0
                && g.p_tick.mobj(mo2).health > 0
            {
                return;
            }
        }
    }
    if g.doomstat.gamemode == commercial as i32 as u32 {
        if g.g_game.gamemap == 7 {
            if g.p_tick.mobj(mo).type_0
                == MT_FATSO as i32 as u32
            {
                junk.tag = 666_i16;
                { let __j = scratch_line(&mut g.p_setup, junk); EV_DoFloor(g, __j, lowerFloorToLowest); }
                return;
            }
            if g.p_tick.mobj(mo).type_0
                == MT_BABY as i32 as u32
            {
                junk.tag = 667_i16;
                { let __j = scratch_line(&mut g.p_setup, junk); EV_DoFloor(g, __j, raiseToTexture); }
                return;
            }
        }
    } else {
        match g.g_game.gameepisode {
            1 => {
                junk.tag = 666_i16;
                { let __j = scratch_line(&mut g.p_setup, junk); EV_DoFloor(g, __j, lowerFloorToLowest); }
                return;
            }
            4 => match g.g_game.gamemap {
                6 => {
                    junk.tag = 666_i16;
                    { let __j = scratch_line(&mut g.p_setup, junk); EV_DoDoor(g, __j, vld_blazeOpen); }
                    return;
                }
                8 => {
                    junk.tag = 666_i16;
                    { let __j = scratch_line(&mut g.p_setup, junk); EV_DoFloor(g, __j, lowerFloorToLowest); }
                    return;
                }
                _ => {}
            },
            _ => {}
        }
    }
    G_ExitLevel(g);
}
pub fn A_Hoof(g: &mut GameState, mo: MobjRef) {
    S_StartSound(g, SoundOrigin::Mobj(mo),
        sfx_hoof as i32,
    );
    A_Chase(g, mo);
}
pub fn A_Metal(g: &mut GameState, mo: MobjRef) {
    S_StartSound(g, SoundOrigin::Mobj(mo),
        sfx_metal as i32,
    );
    A_Chase(g, mo);
}
pub fn A_BabyMetal(g: &mut GameState, mo: MobjRef) {
    S_StartSound(g, SoundOrigin::Mobj(mo),
        sfx_bspwlk as i32,
    );
    A_Chase(g, mo);
}
pub fn A_OpenShotgun2(g: &mut GameState, player: PlayerRef, _psp: usize) {
    S_StartSound(g, SoundOrigin::mobj(player.get(&g.g_game).mo),
        sfx_dbopn as i32,
    );
}
pub fn A_LoadShotgun2(g: &mut GameState, player: PlayerRef, _psp: usize) {
    S_StartSound(g, SoundOrigin::mobj(player.get(&g.g_game).mo),
        sfx_dbload as i32,
    );
}
pub fn A_CloseShotgun2(g: &mut GameState, player: PlayerRef, psp: usize) {
    S_StartSound(g, SoundOrigin::mobj(player.get(&g.g_game).mo),
        sfx_dbcls as i32,
    );
    A_ReFire(g, player, psp);
}
pub fn A_BrainAwake(g: &mut GameState, _mo: MobjRef) {
    let mut thinker: MobjRef = MobjRef::NONE;
    let mut m: MobjRef = MobjRef::NONE;
    g.p_enemy.numbraintargets = 0;
    g.p_enemy.braintargeton = 0;
    let mut ti_thinker: usize = 0;
    while ti_thinker < g.p_tick.thinkers.len() {
        thinker = g.p_tick.thinker_mobj(ti_thinker);
        ti_thinker += 1;
        if thinker.is_none() {
            continue;
        }
        if !thinker.is_none() {
            m = thinker;
            if g.p_tick.mobj(m).type_0
                == MT_BOSSTARGET as i32 as u32
            {
                g.p_enemy.braintargets[g.p_enemy.numbraintargets as usize] = m;
                g.p_enemy.numbraintargets += 1;
            }
        }
    }
    S_StartSound(g, SoundOrigin::None, sfx_bossit as i32);
}
pub fn A_BrainPain(g: &mut GameState, _mo: MobjRef) {
    S_StartSound(g, SoundOrigin::None, sfx_bospn as i32);
}
pub fn A_BrainScream(g: &mut GameState, mo: MobjRef) {
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    let mut z: i32 = 0;
    let mut th: MobjRef = MobjRef::NONE;
    x = g.p_tick.mobj(mo).x - 196 * FRACUNIT;
    while x < g.p_tick.mobj(mo).x + 320 * FRACUNIT {
        y = g.p_tick.mobj(mo).y - 320 * FRACUNIT;
        z = 128 + P_Random(g) * 2 * FRACUNIT;
        th = P_SpawnMobj(g, x as fixed_t, y as fixed_t, z as fixed_t, MT_ROCKET);
        g.p_tick.mobj_mut(th).momz = (P_Random(g) * 512) as fixed_t;
        P_SetMobjState(g, th, S_BRAINEXPLODE1);
        g.p_tick.mobj_mut(th).tics -= P_Random(g) & 7;
        if g.p_tick.mobj(th).tics < 1 {
            g.p_tick.mobj_mut(th).tics = 1;
        }
        x += FRACUNIT * 8;
    }
    S_StartSound(g, SoundOrigin::None, sfx_bosdth as i32);
}
pub fn A_BrainExplode(g: &mut GameState, mo: MobjRef) {
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    let mut z: i32 = 0;
    let mut th: MobjRef = MobjRef::NONE;
    x = g.p_tick.mobj(mo).x + (P_Random(g) - P_Random(g)) * 2048;
    y = g.p_tick.mobj(mo).y;
    z = 128 + P_Random(g) * 2 * FRACUNIT;
    th = P_SpawnMobj(g, x as fixed_t, y as fixed_t, z as fixed_t, MT_ROCKET);
    g.p_tick.mobj_mut(th).momz = (P_Random(g) * 512) as fixed_t;
    P_SetMobjState(g, th, S_BRAINEXPLODE1);
    g.p_tick.mobj_mut(th).tics -= P_Random(g) & 7;
    if g.p_tick.mobj(th).tics < 1 {
        g.p_tick.mobj_mut(th).tics = 1;
    }
}
pub fn A_BrainDie(g: &mut GameState, _mo: MobjRef) {
    G_ExitLevel(g);
}
pub fn A_BrainSpit(g: &mut GameState, mo: MobjRef) {
    let mut targ: MobjRef = MobjRef::NONE;
    let mut newmobj: MobjRef = MobjRef::NONE;
    g.p_enemy.easy ^= 1;
    if g.g_game.gameskill <= sk_easy && g.p_enemy.easy == 0 {
        return;
    }
    targ = g.p_enemy.braintargets[g.p_enemy.braintargeton as usize];
    g.p_enemy.braintargeton = (g.p_enemy.braintargeton + 1) % g.p_enemy.numbraintargets;
    newmobj = P_SpawnMissile(g, mo, targ, MT_SPAWNSHOT);
    g.p_tick.mobj_mut(newmobj).target = targ;
    g.p_tick.mobj_mut(newmobj).reactiontime = (g.p_tick.mobj(targ).y - g.p_tick.mobj(mo).y)
        / g.p_tick.mobj(newmobj).momy
        / g.p_tick.mobj(newmobj).state.get(&g.info).tics;
    S_StartSound(g, SoundOrigin::None, sfx_bospit as i32);
}
pub fn A_SpawnSound(g: &mut GameState, mo: MobjRef) {
    S_StartSound(g, SoundOrigin::Mobj(mo),
        sfx_boscub as i32,
    );
    A_SpawnFly(g, mo);
}
pub fn A_SpawnFly(g: &mut GameState, mo: MobjRef) {
    let mut newmobj: MobjRef = MobjRef::NONE;
    let mut fog: MobjRef = MobjRef::NONE;
    let mut targ: MobjRef = MobjRef::NONE;
    let mut r: i32 = 0;
    let mut type_0: mobjtype_t = MT_PLAYER;
    g.p_tick.mobj_mut(mo).reactiontime -= 1;
    if g.p_tick.mobj(mo).reactiontime != 0 {
        return;
    }
    targ = P_SubstNullMobj(g, g.p_tick.mobj(mo).target);
    fog = P_SpawnMobj(g, g.p_tick.mobj(targ).x, g.p_tick.mobj(targ).y, g.p_tick.mobj(targ).z, MT_SPAWNFIRE);
    S_StartSound(g, SoundOrigin::Mobj(fog),
        sfx_telept as i32,
    );
    r = P_Random(g);
    if r < 50 {
        type_0 = MT_TROOP;
    } else if r < 90 {
        type_0 = MT_SERGEANT;
    } else if r < 120 {
        type_0 = MT_SHADOWS;
    } else if r < 130 {
        type_0 = MT_PAIN;
    } else if r < 160 {
        type_0 = MT_HEAD;
    } else if r < 162 {
        type_0 = MT_VILE;
    } else if r < 172 {
        type_0 = MT_UNDEAD;
    } else if r < 192 {
        type_0 = MT_BABY;
    } else if r < 222 {
        type_0 = MT_FATSO;
    } else if r < 246 {
        type_0 = MT_KNIGHT;
    } else {
        type_0 = MT_BRUISER;
    }
    newmobj = P_SpawnMobj(g, g.p_tick.mobj(targ).x, g.p_tick.mobj(targ).y, g.p_tick.mobj(targ).z, type_0);
    if P_LookForPlayers(g, newmobj, true_0 as boolean) != 0 {
        P_SetMobjState(g, newmobj, g.p_tick.mobj(newmobj).info.get(&g.info).seestate as statenum_t);
    }
    P_TeleportMove(g, newmobj, g.p_tick.mobj(newmobj).x, g.p_tick.mobj(newmobj).y);
    P_RemoveMobj(g, mo);
}
pub fn A_PlayerScream(g: &mut GameState, mo: MobjRef) {
    let mut sound: i32 = sfx_pldeth as i32;
    if g.doomstat.gamemode == commercial as i32 as u32
        && g.p_tick.mobj(mo).health < -50
    {
        sound = sfx_pdiehi as i32;
    }
    S_StartSound(g, SoundOrigin::Mobj(mo), sound);
}

pub struct PEnemyState {
    pub opposite: [dirtype_t; 9],
    pub diags: [dirtype_t; 4],
    pub soundtarget: MobjRef,
    pub xspeed: [fixed_t; 8],
    pub yspeed: [fixed_t; 8],
    pub TRACEANGLE: i32,
    pub corpsehit: MobjRef,
    pub vileobj: MobjRef,
    pub easy: i32,
    pub viletryx: fixed_t,
    pub viletryy: fixed_t,
    pub braintargets: [MobjRef; 32],
    pub numbraintargets: i32,
    pub braintargeton: i32,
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
    47000,
    0,
    -47000,
    -FRACUNIT,
    -47000,
    0,
    47000,
],
            yspeed: [
    0,
    47000,
    FRACUNIT,
    47000,
    0,
    -47000,
    -FRACUNIT,
    -47000,
],
            TRACEANGLE: 0xc000000_i32,
            corpsehit: MobjRef::NONE,
            vileobj: MobjRef::NONE,
            easy: 0,
            viletryx: 0,
            viletryy: 0,
            braintargets: [MobjRef::NONE; 32],
            numbraintargets: 0,
            braintargeton: 0,
        }
    }
}
