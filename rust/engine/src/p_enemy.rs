//! Monster AI: look, chase, attack and special death actions (C: p_enemy.c).
use crate::g_game::G_ExitLevel;
use crate::i_system::I_Error;
use crate::m_random::P_Random;
use crate::p_doors::EV_DoDoor;
use crate::p_floor::EV_DoFloor;
use crate::p_inter::P_DamageMobj;
use crate::p_map::{
    P_AimLineAttack, P_CheckPosition, P_LineAttack, P_RadiusAttack, P_TeleportMove, P_TryMove,
};
use crate::p_maputl::{
    P_AproxDistance, P_BlockThingsIterator, P_LineOpening, P_SetThingPosition, P_UnsetThingPosition,
};
use crate::p_mobj::{
    P_RemoveMobj, P_SetMobjState, P_SpawnMissile, P_SpawnMobj, P_SpawnPuff, P_SubstNullMobj,
};
use crate::p_pspr::A_ReFire;
use crate::types::LineRef;
use crate::types::MobjRef;
use crate::types::SectorRef;
use crate::types::VertexRef;
use crate::types::*;

use crate::game::GameState;
use crate::p_setup::scratch_line;
use crate::p_sight::P_CheckSight;
use crate::p_switch::P_UseSpecialLine;
use crate::r_main::R_PointToAngle2;
use crate::s_sound::{S_StartSound, SoundOrigin};
pub fn P_RecursiveSound(g: &mut GameState, target: MobjRef, sec: SectorRef, soundblocks: i32) {
    let mut check: LineRef;
    let mut other: SectorRef;
    if sec.get(&g.world.level).validcount == g.world.level.validcount
        && sec.get(&g.world.level).soundtraversed <= soundblocks + 1
    {
        return;
    }
    sec.get_mut(&mut g.world.level).validcount = g.world.level.validcount;
    sec.get_mut(&mut g.world.level).soundtraversed = soundblocks + 1;
    sec.get_mut(&mut g.world.level).soundtarget = target;
    for i in 0..sec.get(&g.world.level).linecount {
        check = sec.line(&g.world.level, (i) as usize);
        if check.get(&g.world.level).flags as i32 & ML_TWOSIDED != 0 {
            let open = P_LineOpening(&g.world.level, &mut g.world.traversal, check);
            if open.range > Fixed(0) {
                if g.world.level.sides[(check.get(&g.world.level).sidenum[0_usize]) as usize].sector
                    == sec
                {
                    other =
                        g.world.level.sides[check.get(&g.world.level).sidenum[1] as usize].sector;
                } else {
                    other =
                        g.world.level.sides[check.get(&g.world.level).sidenum[0] as usize].sector;
                }
                if check.get(&g.world.level).flags as i32 & ML_SOUNDBLOCK != 0 {
                    if soundblocks == 0 {
                        P_RecursiveSound(g, target, other, 1);
                    }
                } else {
                    P_RecursiveSound(g, target, other, soundblocks);
                }
            }
        }
    }
}
pub fn P_NoiseAlert(g: &mut GameState, target: MobjRef, emmiter: MobjRef) {
    g.world.level.validcount += 1;
    P_RecursiveSound(
        g,
        target,
        g.world
            .thinkers
            .mobj(emmiter)
            .subsector
            .get(&g.world.level)
            .sector,
        0,
    );
}
pub fn P_CheckMeleeRange(g: &mut GameState, actor: MobjRef) -> bool {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return false;
    }
    let pl: MobjRef = g.world.thinkers.mobj(actor).target;
    let dist: Fixed = P_AproxDistance(
        g.world.thinkers.mobj(pl).x - g.world.thinkers.mobj(actor).x,
        g.world.thinkers.mobj(pl).y - g.world.thinkers.mobj(actor).y,
    );
    if dist >= MELEERANGE - 20 * FRACUNIT + g.world.thinkers.mobj(pl).info.get(&g.info).radius {
        return false;
    }
    if !P_CheckSight(g, actor, g.world.thinkers.mobj(actor).target) {
        return false;
    }
    true
}
pub fn P_CheckMissileRange(g: &mut GameState, actor: MobjRef) -> bool {
    let mut dist: Fixed;
    if !P_CheckSight(g, actor, g.world.thinkers.mobj(actor).target) {
        return false;
    }
    if g.world.thinkers.mobj(actor).flags & MF_JUSTHIT != 0 {
        g.world.thinkers.mobj_mut(actor).flags &= !(MF_JUSTHIT);
        return true;
    }
    if g.world.thinkers.mobj(actor).reactiontime != 0 {
        return false;
    }
    dist = (P_AproxDistance(
        g.world.thinkers.mobj(actor).x
            - g.world.thinkers.mobj(g.world.thinkers.mobj(actor).target).x,
        g.world.thinkers.mobj(actor).y
            - g.world.thinkers.mobj(g.world.thinkers.mobj(actor).target).y,
    )) - 64 * FRACUNIT;
    if g.world.thinkers.mobj(actor).info.get(&g.info).meleestate == 0 {
        dist -= 128 * FRACUNIT;
    }
    dist >>= 16;
    if g.world.thinkers.mobj(actor).type_0 == MT_VILE as i32 as u32 && dist > Fixed(14 * 64) {
        return false;
    }
    if g.world.thinkers.mobj(actor).type_0 == MT_UNDEAD as i32 as u32 {
        if dist < Fixed(196) {
            return false;
        }
        dist >>= 1;
    }
    if g.world.thinkers.mobj(actor).type_0 == MT_CYBORG as i32 as u32
        || g.world.thinkers.mobj(actor).type_0 == MT_SPIDER as i32 as u32
        || g.world.thinkers.mobj(actor).type_0 == MT_SKULL as i32 as u32
    {
        dist >>= 1;
    }
    if dist > Fixed(200) {
        dist = Fixed(200);
    }
    if g.world.thinkers.mobj(actor).type_0 == MT_CYBORG as i32 as u32 && dist > Fixed(160) {
        dist = Fixed(160);
    }
    P_Random(g) >= dist.0
}
pub fn P_Move(g: &mut GameState, actor: MobjRef) -> bool {
    let mut ld: LineRef;

    let mut good: bool;
    if g.world.thinkers.mobj(actor).movedir == DI_NODIR as i32 {
        return false;
    }
    if g.world.thinkers.mobj(actor).movedir as u32 >= 8_u32 {
        I_Error(g, "Weird actor->movedir!");
    }
    let tryx: Fixed = g.world.thinkers.mobj(actor).x
        + (g.world.thinkers.mobj(actor).info.get(&g.info).speed)
            * XSPEED[g.world.thinkers.mobj(actor).movedir as usize];
    let tryy: Fixed = g.world.thinkers.mobj(actor).y
        + (g.world.thinkers.mobj(actor).info.get(&g.info).speed)
            * YSPEED[g.world.thinkers.mobj(actor).movedir as usize];
    let mut attempt = P_TryMove(g, actor, tryx, tryy);
    let try_ok = attempt.moved;
    if !try_ok {
        if g.world.thinkers.mobj(actor).flags & MF_FLOAT != 0 && attempt.floatok {
            if g.world.thinkers.mobj(actor).z < attempt.clip.floorz {
                g.world.thinkers.mobj_mut(actor).z += FLOATSPEED;
            } else {
                g.world.thinkers.mobj_mut(actor).z -= FLOATSPEED;
            }
            g.world.thinkers.mobj_mut(actor).flags |= MF_INFLOAT;
            return true;
        }
        if attempt.clip.numspechit == 0 {
            return false;
        }
        g.world.thinkers.mobj_mut(actor).movedir = DI_NODIR as i32;
        good = false;
        while attempt.clip.numspechit != 0 {
            attempt.clip.numspechit -= 1;
            ld = attempt.clip.spechit[attempt.clip.numspechit as usize];
            if P_UseSpecialLine(g, actor, ld, 0) {
                good = true;
            }
        }
        return good;
    } else {
        g.world.thinkers.mobj_mut(actor).flags &= !(MF_INFLOAT);
    }
    if g.world.thinkers.mobj(actor).flags & MF_FLOAT == 0 {
        g.world.thinkers.mobj_mut(actor).z = g.world.thinkers.mobj(actor).floorz;
    }
    true
}
pub fn P_TryWalk(g: &mut GameState, actor: MobjRef) -> bool {
    if !P_Move(g, actor) {
        return false;
    }
    g.world.thinkers.mobj_mut(actor).movecount = P_Random(g) & 15;
    true
}
pub fn P_NewChaseDir(g: &mut GameState, actor: MobjRef) {
    let mut d: [dirtype_t; 3] = [DI_EAST; 3];
    let mut tdir: i32;

    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        I_Error(g, "P_NewChaseDir: called with no target");
    }
    let olddir: dirtype_t = dirtype_t::from_i32(g.world.thinkers.mobj(actor).movedir);
    let turnaround: dirtype_t = OPPOSITE[olddir as usize];
    let deltax: Fixed = g.world.thinkers.mobj(g.world.thinkers.mobj(actor).target).x
        - g.world.thinkers.mobj(actor).x;
    let deltay: Fixed = g.world.thinkers.mobj(g.world.thinkers.mobj(actor).target).y
        - g.world.thinkers.mobj(actor).y;
    if deltax > 10 * FRACUNIT {
        d[1_usize] = DI_EAST;
    } else if deltax < -10 * FRACUNIT {
        d[1_usize] = DI_WEST;
    } else {
        d[1_usize] = DI_NODIR;
    }
    if deltay < -10 * FRACUNIT {
        d[2_usize] = DI_SOUTH;
    } else if deltay > 10 * FRACUNIT {
        d[2_usize] = DI_NORTH;
    } else {
        d[2_usize] = DI_NODIR;
    }
    if d[1_usize] != DI_NODIR && d[2_usize] != DI_NODIR {
        g.world.thinkers.mobj_mut(actor).movedir = DIAGS
            [((((deltay < Fixed(0)) as i32) << 1) + (deltax > Fixed(0)) as i32) as usize]
            as i32;
        if g.world.thinkers.mobj(actor).movedir != turnaround as i32 && P_TryWalk(g, actor) {
            return;
        }
    }
    if P_Random(g) > 200 || deltay.0.wrapping_abs() > deltax.0.wrapping_abs() {
        tdir = d[1_usize] as i32;
        d[1_usize] = d[2_usize];
        d[2_usize] = dirtype_t::from_i32(tdir);
    }
    if d[1_usize] == turnaround {
        d[1_usize] = DI_NODIR;
    }
    if d[2_usize] == turnaround {
        d[2_usize] = DI_NODIR;
    }
    if d[1_usize] != DI_NODIR {
        g.world.thinkers.mobj_mut(actor).movedir = d[1_usize] as i32;
        if P_TryWalk(g, actor) {
            return;
        }
    }
    if d[2_usize] != DI_NODIR {
        g.world.thinkers.mobj_mut(actor).movedir = d[2_usize] as i32;
        if P_TryWalk(g, actor) {
            return;
        }
    }
    if olddir != DI_NODIR {
        g.world.thinkers.mobj_mut(actor).movedir = olddir as i32;
        if P_TryWalk(g, actor) {
            return;
        }
    }
    if P_Random(g) & 1 != 0 {
        tdir = DI_EAST as i32;
        while tdir <= DI_SOUTHEAST as i32 {
            if tdir != turnaround as i32 {
                g.world.thinkers.mobj_mut(actor).movedir = tdir;
                if P_TryWalk(g, actor) {
                    return;
                }
            }
            tdir += 1;
        }
    } else {
        tdir = DI_SOUTHEAST as i32;
        while tdir != DI_EAST as i32 - 1 {
            if tdir != turnaround as i32 {
                g.world.thinkers.mobj_mut(actor).movedir = tdir;
                if P_TryWalk(g, actor) {
                    return;
                }
            }
            tdir -= 1;
        }
    }
    if turnaround != DI_NODIR {
        g.world.thinkers.mobj_mut(actor).movedir = turnaround as i32;
        if P_TryWalk(g, actor) {
            return;
        }
    }
    g.world.thinkers.mobj_mut(actor).movedir = DI_NODIR as i32;
}
pub fn P_LookForPlayers(g: &mut GameState, actor: MobjRef, allaround: bool) -> bool {
    let mut c: i32;

    let mut player: PlayerRef;
    let mut an: Angle;
    let mut dist: Fixed;
    c = 0;
    let stop = g.world.thinkers.mobj(actor).lastlook.wrapping_sub(1) & 3;
    let mut current_block_9: u64;
    loop {
        if !(!g.g_game.playeringame[g.world.thinkers.mobj(actor).lastlook]) {
            c += 1;
            if c - 1 == 2 || g.world.thinkers.mobj(actor).lastlook == stop {
                return false;
            }
            player = PlayerRef::from_index(g.world.thinkers.mobj(actor).lastlook as i64);
            if (player.get(&g.g_game).health > 0)
                && !(!P_CheckSight(g, actor, player.get(&g.g_game).mo))
            {
                if !allaround {
                    an = R_PointToAngle2(
                        g.world.thinkers.mobj(actor).x,
                        g.world.thinkers.mobj(actor).y,
                        g.world.thinkers.mobj(player.get(&g.g_game).mo).x,
                        g.world.thinkers.mobj(player.get(&g.g_game).mo).y,
                    )
                    .wrapping_sub(g.world.thinkers.mobj(actor).angle);
                    if an > ANG90 && an < ANG270 {
                        dist = P_AproxDistance(
                            g.world.thinkers.mobj(player.get(&g.g_game).mo).x
                                - g.world.thinkers.mobj(actor).x,
                            g.world.thinkers.mobj(player.get(&g.g_game).mo).y
                                - g.world.thinkers.mobj(actor).y,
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
                        g.world.thinkers.mobj_mut(actor).target = player.get(&g.g_game).mo;
                        return true;
                    }
                }
            }
        }
        g.world.thinkers.mobj_mut(actor).lastlook = (g.world.thinkers.mobj(actor).lastlook + 1) & 3;
    }
}
pub fn A_KeenDie(g: &mut GameState, mo: MobjRef) {
    let mut th: MobjRef;
    let mut mo2: MobjRef;
    let mut junk: line_t = line_s {
        v1: VertexRef::NONE,
        v2: VertexRef::NONE,
        dx: Fixed(0),
        dy: Fixed(0),
        flags: 0,
        special: 0,
        tag: 0,
        sidenum: [0; 2],
        bbox: [Fixed(0); 4],
        slopetype: ST_HORIZONTAL,
        frontsector: SectorRef::NONE,
        backsector: SectorRef::NONE,
        validcount: 0,
    };
    A_Fall(g, mo);
    let mut ti_th: usize = 0;
    while ti_th < g.world.thinkers.thinkers.len() {
        th = g.world.thinkers.thinker_mobj(ti_th);
        ti_th += 1;
        if th.is_none() {
            continue;
        }
        if !th.is_none() {
            mo2 = th;
            if mo2 != mo
                && g.world.thinkers.mobj(mo2).type_0 == g.world.thinkers.mobj(mo).type_0
                && g.world.thinkers.mobj(mo2).health > 0
            {
                return;
            }
        }
    }
    junk.tag = 666_i16;
    {
        let __j = scratch_line(&mut g.world.level, junk);
        EV_DoDoor(g, __j, vld_open);
    }
}
pub fn A_Look(g: &mut GameState, actor: MobjRef) {
    let current_block: u64;

    g.world.thinkers.mobj_mut(actor).threshold = 0;
    let targ: MobjRef = (g
        .world
        .thinkers
        .mobj(actor)
        .subsector
        .get(&g.world.level)
        .sector)
        .get(&g.world.level)
        .soundtarget;
    if !targ.is_none() && g.world.thinkers.mobj(targ).flags & MF_SHOOTABLE != 0 {
        g.world.thinkers.mobj_mut(actor).target = targ;
        if g.world.thinkers.mobj(actor).flags & MF_AMBUSH != 0 {
            if P_CheckSight(g, actor, g.world.thinkers.mobj(actor).target) {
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
    if current_block == 15619007995458559411 && !P_LookForPlayers(g, actor, false) {
        return;
    }
    if g.world.thinkers.mobj(actor).info.get(&g.info).seesound != 0 {
        let sound: sfxenum_t = match g.world.thinkers.mobj(actor).info.get(&g.info).seesound {
            36..=38 => [sfx_posit1, sfx_posit2, sfx_posit3][P_Random(g) as usize % 3],
            39 | 40 => [sfx_bgsit1, sfx_bgsit2][P_Random(g) as usize % 2],
            _ => g.world.thinkers.mobj(actor).info.get(&g.info).seesound,
        };
        if g.world.thinkers.mobj(actor).type_0 == MT_SPIDER as i32 as u32
            || g.world.thinkers.mobj(actor).type_0 == MT_CYBORG as i32 as u32
        {
            S_StartSound(g, SoundOrigin::None, sound);
        } else {
            S_StartSound(g, SoundOrigin::Mobj(actor), sound);
        }
    }
    P_SetMobjState(
        g,
        actor,
        g.world.thinkers.mobj(actor).info.get(&g.info).seestate,
    );
}
pub fn A_Chase(g: &mut GameState, actor: MobjRef) {
    let delta: i32;
    if g.world.thinkers.mobj(actor).reactiontime != 0 {
        g.world.thinkers.mobj_mut(actor).reactiontime -= 1;
    }
    if g.world.thinkers.mobj(actor).threshold != 0 {
        if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target)
            || g.world
                .thinkers
                .mobj(g.world.thinkers.mobj(actor).target)
                .health
                <= 0
        {
            g.world.thinkers.mobj_mut(actor).threshold = 0;
        } else {
            g.world.thinkers.mobj_mut(actor).threshold -= 1;
        }
    }
    if g.world.thinkers.mobj(actor).movedir < 8 {
        g.world.thinkers.mobj_mut(actor).angle &= 7 << 29;
        delta = g
            .world
            .thinkers
            .mobj(actor)
            .angle
            .wrapping_sub(Angle((g.world.thinkers.mobj(actor).movedir << 29) as u32))
            .signed();
        if delta > 0 {
            g.world.thinkers.mobj_mut(actor).angle =
                g.world.thinkers.mobj(actor).angle.wrapping_sub(ANG90 / 2);
        } else if delta < 0 {
            g.world.thinkers.mobj_mut(actor).angle =
                g.world.thinkers.mobj(actor).angle.wrapping_add(ANG90 / 2);
        }
    }
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target)
        || g.world
            .thinkers
            .mobj(g.world.thinkers.mobj(actor).target)
            .flags
            & MF_SHOOTABLE
            == 0
    {
        if P_LookForPlayers(g, actor, true) {
            return;
        }
        P_SetMobjState(
            g,
            actor,
            g.world.thinkers.mobj(actor).info.get(&g.info).spawnstate,
        );
        return;
    }
    if g.world.thinkers.mobj(actor).flags & MF_JUSTATTACKED != 0 {
        g.world.thinkers.mobj_mut(actor).flags &= !(MF_JUSTATTACKED);
        if g.g_game.gameskill != sk_nightmare && !g.d_main.fastparm {
            P_NewChaseDir(g, actor);
        }
        return;
    }
    if g.world.thinkers.mobj(actor).info.get(&g.info).meleestate != 0 && P_CheckMeleeRange(g, actor)
    {
        if g.world.thinkers.mobj(actor).info.get(&g.info).attacksound != 0 {
            S_StartSound(
                g,
                SoundOrigin::Mobj(actor),
                g.world.thinkers.mobj(actor).info.get(&g.info).attacksound,
            );
        }
        P_SetMobjState(
            g,
            actor,
            g.world.thinkers.mobj(actor).info.get(&g.info).meleestate,
        );
        return;
    }
    if g.world.thinkers.mobj(actor).info.get(&g.info).missilestate != 0
        && !(g.g_game.gameskill < sk_nightmare
            && !g.d_main.fastparm
            && g.world.thinkers.mobj(actor).movecount != 0)
        && !(!P_CheckMissileRange(g, actor))
    {
        P_SetMobjState(
            g,
            actor,
            g.world.thinkers.mobj(actor).info.get(&g.info).missilestate,
        );
        g.world.thinkers.mobj_mut(actor).flags |= MF_JUSTATTACKED;
        return;
    }
    if g.g_game.netgame
        && g.world.thinkers.mobj(actor).threshold == 0
        && !P_CheckSight(g, actor, g.world.thinkers.mobj(actor).target)
        && P_LookForPlayers(g, actor, true)
    {
        return;
    }
    g.world.thinkers.mobj_mut(actor).movecount -= 1;
    if g.world.thinkers.mobj(actor).movecount < 0 || !P_Move(g, actor) {
        P_NewChaseDir(g, actor);
    }
    if g.world.thinkers.mobj(actor).info.get(&g.info).activesound != 0 && P_Random(g) < 3 {
        S_StartSound(
            g,
            SoundOrigin::Mobj(actor),
            g.world.thinkers.mobj(actor).info.get(&g.info).activesound,
        );
    }
}
pub fn A_FaceTarget(g: &mut GameState, actor: MobjRef) {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    g.world.thinkers.mobj_mut(actor).flags &= !(MF_AMBUSH);
    g.world.thinkers.mobj_mut(actor).angle = R_PointToAngle2(
        g.world.thinkers.mobj(actor).x,
        g.world.thinkers.mobj(actor).y,
        g.world.thinkers.mobj(g.world.thinkers.mobj(actor).target).x,
        g.world.thinkers.mobj(g.world.thinkers.mobj(actor).target).y,
    );
    if g.world
        .thinkers
        .mobj(g.world.thinkers.mobj(actor).target)
        .flags
        & MF_SHADOW
        != 0
    {
        g.world.thinkers.mobj_mut(actor).angle = g
            .world
            .thinkers
            .mobj(actor)
            .angle
            .wrapping_add(Angle(((P_Random(g) - P_Random(g)) << 21) as u32));
    }
}
pub fn A_PosAttack(g: &mut GameState, actor: MobjRef) {
    let mut angle: i32;

    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    A_FaceTarget(g, actor);
    angle = g.world.thinkers.mobj(actor).angle.signed();
    let slope: i32 = P_AimLineAttack(g, actor, Angle(angle as u32), MISSILERANGE)
        .slope
        .0;
    S_StartSound(g, SoundOrigin::Mobj(actor), sfx_pistol);
    angle += (P_Random(g) - P_Random(g)) << 20;
    let damage: i32 = (P_Random(g) % 5 + 1) * 3;
    P_LineAttack(
        g,
        actor,
        Angle(angle as u32),
        MISSILERANGE,
        Fixed(slope),
        damage,
    );
}
pub fn A_SPosAttack(g: &mut GameState, actor: MobjRef) {
    let mut angle: i32;

    let mut damage: i32;

    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    S_StartSound(g, SoundOrigin::Mobj(actor), sfx_shotgn);
    A_FaceTarget(g, actor);
    let bangle: i32 = g.world.thinkers.mobj(actor).angle.signed();
    let slope: i32 = P_AimLineAttack(g, actor, Angle(bangle as u32), MISSILERANGE)
        .slope
        .0;
    for _ in 0..3 {
        angle = bangle + ((P_Random(g) - P_Random(g)) << 20);
        damage = (P_Random(g) % 5 + 1) * 3;
        P_LineAttack(
            g,
            actor,
            Angle(angle as u32),
            MISSILERANGE,
            Fixed(slope),
            damage,
        );
    }
}
pub fn A_CPosAttack(g: &mut GameState, actor: MobjRef) {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    S_StartSound(g, SoundOrigin::Mobj(actor), sfx_shotgn);
    A_FaceTarget(g, actor);
    let bangle: i32 = g.world.thinkers.mobj(actor).angle.signed();
    let slope: i32 = P_AimLineAttack(g, actor, Angle(bangle as u32), MISSILERANGE)
        .slope
        .0;
    let angle: i32 = bangle + ((P_Random(g) - P_Random(g)) << 20);
    let damage: i32 = (P_Random(g) % 5 + 1) * 3;
    P_LineAttack(
        g,
        actor,
        Angle(angle as u32),
        MISSILERANGE,
        Fixed(slope),
        damage,
    );
}
pub fn A_CPosRefire(g: &mut GameState, actor: MobjRef) {
    A_FaceTarget(g, actor);
    if P_Random(g) < 40 {
        return;
    }
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target)
        || g.world
            .thinkers
            .mobj(g.world.thinkers.mobj(actor).target)
            .health
            <= 0
        || !P_CheckSight(g, actor, g.world.thinkers.mobj(actor).target)
    {
        P_SetMobjState(
            g,
            actor,
            g.world.thinkers.mobj(actor).info.get(&g.info).seestate,
        );
    }
}
pub fn A_SpidRefire(g: &mut GameState, actor: MobjRef) {
    A_FaceTarget(g, actor);
    if P_Random(g) < 10 {
        return;
    }
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target)
        || g.world
            .thinkers
            .mobj(g.world.thinkers.mobj(actor).target)
            .health
            <= 0
        || !P_CheckSight(g, actor, g.world.thinkers.mobj(actor).target)
    {
        P_SetMobjState(
            g,
            actor,
            g.world.thinkers.mobj(actor).info.get(&g.info).seestate,
        );
    }
}
pub fn A_BspiAttack(g: &mut GameState, actor: MobjRef) {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    A_FaceTarget(g, actor);
    P_SpawnMissile(g, actor, g.world.thinkers.mobj(actor).target, MT_ARACHPLAZ);
}
pub fn A_TroopAttack(g: &mut GameState, actor: MobjRef) {
    let damage: i32;
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    A_FaceTarget(g, actor);
    if P_CheckMeleeRange(g, actor) {
        S_StartSound(g, SoundOrigin::Mobj(actor), sfx_claw);
        damage = (P_Random(g) % 8 + 1) * 3;
        P_DamageMobj(g, g.world.thinkers.mobj(actor).target, actor, actor, damage);
        return;
    }
    P_SpawnMissile(g, actor, g.world.thinkers.mobj(actor).target, MT_TROOPSHOT);
}
pub fn A_SargAttack(g: &mut GameState, actor: MobjRef) {
    let damage: i32;
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    A_FaceTarget(g, actor);
    if P_CheckMeleeRange(g, actor) {
        damage = (P_Random(g) % 10 + 1) * 4;
        P_DamageMobj(g, g.world.thinkers.mobj(actor).target, actor, actor, damage);
    }
}
pub fn A_HeadAttack(g: &mut GameState, actor: MobjRef) {
    let damage: i32;
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    A_FaceTarget(g, actor);
    if P_CheckMeleeRange(g, actor) {
        damage = (P_Random(g) % 6 + 1) * 10;
        P_DamageMobj(g, g.world.thinkers.mobj(actor).target, actor, actor, damage);
        return;
    }
    P_SpawnMissile(g, actor, g.world.thinkers.mobj(actor).target, MT_HEADSHOT);
}
pub fn A_CyberAttack(g: &mut GameState, actor: MobjRef) {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    A_FaceTarget(g, actor);
    P_SpawnMissile(g, actor, g.world.thinkers.mobj(actor).target, MT_ROCKET);
}
pub fn A_BruisAttack(g: &mut GameState, actor: MobjRef) {
    let damage: i32;
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    if P_CheckMeleeRange(g, actor) {
        S_StartSound(g, SoundOrigin::Mobj(actor), sfx_claw);
        damage = (P_Random(g) % 8 + 1) * 10;
        P_DamageMobj(g, g.world.thinkers.mobj(actor).target, actor, actor, damage);
        return;
    }
    P_SpawnMissile(
        g,
        actor,
        g.world.thinkers.mobj(actor).target,
        MT_BRUISERSHOT,
    );
}
pub fn A_SkelMissile(g: &mut GameState, actor: MobjRef) {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    A_FaceTarget(g, actor);
    g.world.thinkers.mobj_mut(actor).z += 16 * FRACUNIT;
    let mo: MobjRef = P_SpawnMissile(g, actor, g.world.thinkers.mobj(actor).target, MT_TRACER);
    g.world.thinkers.mobj_mut(actor).z -= 16 * FRACUNIT;
    let (momx, momy) = (
        g.world.thinkers.mobj(mo).momx,
        g.world.thinkers.mobj(mo).momy,
    );
    g.world.thinkers.mobj_mut(mo).x += momx;
    g.world.thinkers.mobj_mut(mo).y += momy;
    g.world.thinkers.mobj_mut(mo).tracer = g.world.thinkers.mobj(actor).target;
}
pub fn A_Tracer(g: &mut GameState, actor: MobjRef) {
    let exact: Angle;
    let mut dist: Fixed;

    if g.d_loop.gametic & 3 != 0 {
        return;
    }
    P_SpawnPuff(
        g,
        g.world.thinkers.mobj(actor).x,
        g.world.thinkers.mobj(actor).y,
        g.world.thinkers.mobj(actor).z,
    );
    let th: MobjRef = P_SpawnMobj(
        g,
        g.world.thinkers.mobj(actor).x - g.world.thinkers.mobj(actor).momx,
        g.world.thinkers.mobj(actor).y - g.world.thinkers.mobj(actor).momy,
        g.world.thinkers.mobj(actor).z,
        MT_SMOKE,
    );
    g.world.thinkers.mobj_mut(th).momz = FRACUNIT;
    g.world.thinkers.mobj_mut(th).tics -= P_Random(g) & 3;
    if g.world.thinkers.mobj(th).tics < 1 {
        g.world.thinkers.mobj_mut(th).tics = 1;
    }
    let dest: MobjRef = g.world.thinkers.mobj(actor).tracer;
    if dest.is_none() || g.world.thinkers.mobj(dest).health <= 0 {
        return;
    }
    exact = R_PointToAngle2(
        g.world.thinkers.mobj(actor).x,
        g.world.thinkers.mobj(actor).y,
        g.world.thinkers.mobj(dest).x,
        g.world.thinkers.mobj(dest).y,
    );
    if exact != g.world.thinkers.mobj(actor).angle {
        if exact.wrapping_sub(g.world.thinkers.mobj(actor).angle) > ANG180 {
            g.world.thinkers.mobj_mut(actor).angle = g
                .world
                .thinkers
                .mobj(actor)
                .angle
                .wrapping_sub(Angle(TRACEANGLE as u32));
            if exact.wrapping_sub(g.world.thinkers.mobj(actor).angle) < ANG180 {
                g.world.thinkers.mobj_mut(actor).angle = exact;
            }
        } else {
            g.world.thinkers.mobj_mut(actor).angle = g
                .world
                .thinkers
                .mobj(actor)
                .angle
                .wrapping_add(Angle(TRACEANGLE as u32));
            if exact.wrapping_sub(g.world.thinkers.mobj(actor).angle) > ANG180 {
                g.world.thinkers.mobj_mut(actor).angle = exact;
            }
        }
    }
    let fine: Angle = g.world.thinkers.mobj(actor).angle;
    g.world.thinkers.mobj_mut(actor).momx =
        Fixed(g.world.thinkers.mobj(actor).info.get(&g.info).speed) * fine.cos();
    g.world.thinkers.mobj_mut(actor).momy =
        Fixed(g.world.thinkers.mobj(actor).info.get(&g.info).speed) * fine.sin();
    dist = P_AproxDistance(
        g.world.thinkers.mobj(dest).x - g.world.thinkers.mobj(actor).x,
        g.world.thinkers.mobj(dest).y - g.world.thinkers.mobj(actor).y,
    );
    dist /= g.world.thinkers.mobj(actor).info.get(&g.info).speed;
    if dist < Fixed(1) {
        dist = Fixed(1);
    }
    let slope: Fixed = (g.world.thinkers.mobj(dest).z + Fixed(40) * FRACUNIT.0
        - g.world.thinkers.mobj(actor).z)
        / dist.0;
    if slope < g.world.thinkers.mobj(actor).momz {
        g.world.thinkers.mobj_mut(actor).momz -= FRACUNIT / 8;
    } else {
        g.world.thinkers.mobj_mut(actor).momz += FRACUNIT / 8;
    };
}
pub fn A_SkelWhoosh(g: &mut GameState, actor: MobjRef) {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    A_FaceTarget(g, actor);
    S_StartSound(g, SoundOrigin::Mobj(actor), sfx_skeswg);
}
pub fn A_SkelFist(g: &mut GameState, actor: MobjRef) {
    let damage: i32;
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    A_FaceTarget(g, actor);
    if P_CheckMeleeRange(g, actor) {
        damage = (P_Random(g) % 10 + 1) * 6;
        S_StartSound(g, SoundOrigin::Mobj(actor), sfx_skepch);
        P_DamageMobj(g, g.world.thinkers.mobj(actor).target, actor, actor, damage);
    }
}
/// Whether an Arch-vile about to step to `(x, y)` can raise the corpse `thing` there.
fn vile_can_raise(g: &mut GameState, thing: MobjRef, x: Fixed, y: Fixed) -> bool {
    if g.world.thinkers.mobj(thing).flags & MF_CORPSE == 0 {
        return false;
    }
    if g.world.thinkers.mobj(thing).tics != -1 {
        return false;
    }
    if g.world.thinkers.mobj(thing).info.get(&g.info).raisestate == S_NULL {
        return false;
    }
    let maxdist: i32 = (g.world.thinkers.mobj(thing).info.get(&g.info).radius
        + g.info.mobjinfo[MT_VILE as i32 as usize].radius)
        .0;
    if (g.world.thinkers.mobj(thing).x - x).wrapping_abs() > Fixed(maxdist)
        || (g.world.thinkers.mobj(thing).y - y).wrapping_abs() > Fixed(maxdist)
    {
        return false;
    }
    g.world.thinkers.mobj_mut(thing).momy = Fixed(0);
    g.world.thinkers.mobj_mut(thing).momx = g.world.thinkers.mobj(thing).momy;
    g.world.thinkers.mobj_mut(thing).height <<= 2;
    let check: bool = {
        let __a0 = thing;
        let __a1 = g.world.thinkers.mobj(thing).x;
        let __a2 = g.world.thinkers.mobj(thing).y;
        P_CheckPosition(g, __a0, __a1, __a2).0
    };
    g.world.thinkers.mobj_mut(thing).height >>= 2;
    check
}
pub fn A_VileChase(g: &mut GameState, actor: MobjRef) {
    let xl: i32;
    let xh: i32;
    let yl: i32;
    let yh: i32;
    let mut bx: i32;
    let mut by: i32;
    let info: InfoRef;
    let temp: MobjRef;
    if g.world.thinkers.mobj(actor).movedir != DI_NODIR as i32 {
        let try_x = g.world.thinkers.mobj(actor).x
            + (g.world.thinkers.mobj(actor).info.get(&g.info).speed)
                * XSPEED[g.world.thinkers.mobj(actor).movedir as usize];
        let try_y = g.world.thinkers.mobj(actor).y
            + (g.world.thinkers.mobj(actor).info.get(&g.info).speed)
                * YSPEED[g.world.thinkers.mobj(actor).movedir as usize];
        xl = (try_x - g.world.level.bmaporgx - 32 * FRACUNIT * 2) >> MAPBLOCKSHIFT;
        xh = (try_x - g.world.level.bmaporgx + 32 * FRACUNIT * 2) >> MAPBLOCKSHIFT;
        yl = (try_y - g.world.level.bmaporgy - 32 * FRACUNIT * 2) >> MAPBLOCKSHIFT;
        yh = (try_y - g.world.level.bmaporgy + 32 * FRACUNIT * 2) >> MAPBLOCKSHIFT;
        bx = xl;
        while bx <= xh {
            by = yl;
            while by <= yh {
                let mut corpse = None;
                P_BlockThingsIterator(g, bx, by, |g, thing| {
                    let found = vile_can_raise(g, thing, try_x, try_y);
                    if found {
                        corpse = Some(thing);
                    }
                    !found
                });
                if let Some(corpse) = corpse {
                    temp = g.world.thinkers.mobj(actor).target;
                    g.world.thinkers.mobj_mut(actor).target = corpse;
                    A_FaceTarget(g, actor);
                    g.world.thinkers.mobj_mut(actor).target = temp;
                    P_SetMobjState(g, actor, S_VILE_HEAL1);
                    {
                        let __a0 = SoundOrigin::mobj(corpse);
                        S_StartSound(g, __a0, sfx_slop);
                    };
                    info = g.world.thinkers.mobj(corpse).info;
                    {
                        let __a0 = corpse;
                        P_SetMobjState(g, __a0, info.get(&g.info).raisestate);
                    };
                    g.world.thinkers.mobj_mut(corpse).height <<= 2;
                    g.world.thinkers.mobj_mut(corpse).flags = info.get(&g.info).flags;
                    g.world.thinkers.mobj_mut(corpse).health = info.get(&g.info).spawnhealth;
                    g.world.thinkers.mobj_mut(corpse).target = MobjRef::NONE;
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
    S_StartSound(g, SoundOrigin::Mobj(actor), sfx_vilatk);
}
pub fn A_StartFire(g: &mut GameState, actor: MobjRef) {
    S_StartSound(g, SoundOrigin::Mobj(actor), sfx_flamst);
    A_Fire(g, actor);
}
pub fn A_FireCrackle(g: &mut GameState, actor: MobjRef) {
    S_StartSound(g, SoundOrigin::Mobj(actor), sfx_flame);
    A_Fire(g, actor);
}
pub fn A_Fire(g: &mut GameState, actor: MobjRef) {
    let dest: MobjRef = g.world.thinkers.mobj(actor).tracer;
    if dest.is_none() {
        return;
    }
    let target: MobjRef = P_SubstNullMobj(g, g.world.thinkers.mobj(actor).target);
    if !P_CheckSight(g, target, dest) {
        return;
    }
    let an: Angle = g.world.thinkers.mobj(dest).angle;
    P_UnsetThingPosition(g, actor);
    g.world.thinkers.mobj_mut(actor).x =
        g.world.thinkers.mobj(dest).x + ((Fixed(24) * FRACUNIT.0) * an.cos());
    g.world.thinkers.mobj_mut(actor).y =
        g.world.thinkers.mobj(dest).y + ((Fixed(24) * FRACUNIT.0) * an.sin());
    g.world.thinkers.mobj_mut(actor).z = g.world.thinkers.mobj(dest).z;
    P_SetThingPosition(g, actor);
}
pub fn A_VileTarget(g: &mut GameState, actor: MobjRef) {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    A_FaceTarget(g, actor);
    let fog: MobjRef = P_SpawnMobj(
        g,
        g.world.thinkers.mobj(g.world.thinkers.mobj(actor).target).x,
        g.world.thinkers.mobj(g.world.thinkers.mobj(actor).target).x,
        g.world.thinkers.mobj(g.world.thinkers.mobj(actor).target).z,
        MT_FIRE,
    );
    g.world.thinkers.mobj_mut(actor).tracer = fog;
    g.world.thinkers.mobj_mut(fog).target = actor;
    g.world.thinkers.mobj_mut(fog).tracer = g.world.thinkers.mobj(actor).target;
    A_Fire(g, fog);
}
pub fn A_VileAttack(g: &mut GameState, actor: MobjRef) {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    A_FaceTarget(g, actor);
    if !P_CheckSight(g, actor, g.world.thinkers.mobj(actor).target) {
        return;
    }
    S_StartSound(g, SoundOrigin::Mobj(actor), sfx_barexp);
    P_DamageMobj(g, g.world.thinkers.mobj(actor).target, actor, actor, 20);
    g.world
        .thinkers
        .mobj_mut(g.world.thinkers.mobj(actor).target)
        .momz = 1000 * FRACUNIT
        / g.world
            .thinkers
            .mobj(g.world.thinkers.mobj(actor).target)
            .info
            .get(&g.info)
            .mass;
    let an: Angle = g.world.thinkers.mobj(actor).angle;
    let fire: MobjRef = g.world.thinkers.mobj(actor).tracer;
    if fire.is_none() {
        return;
    }
    g.world.thinkers.mobj_mut(fire).x =
        g.world.thinkers.mobj(g.world.thinkers.mobj(actor).target).x
            - ((Fixed(24) * FRACUNIT.0) * an.cos());
    g.world.thinkers.mobj_mut(fire).y =
        g.world.thinkers.mobj(g.world.thinkers.mobj(actor).target).y
            - ((Fixed(24) * FRACUNIT.0) * an.sin());
    P_RadiusAttack(g, fire, actor, 70);
}
pub fn A_FatRaise(g: &mut GameState, actor: MobjRef) {
    A_FaceTarget(g, actor);
    S_StartSound(g, SoundOrigin::Mobj(actor), sfx_manatk);
}
pub fn A_FatAttack1(g: &mut GameState, actor: MobjRef) {
    A_FaceTarget(g, actor);
    g.world.thinkers.mobj_mut(actor).angle =
        g.world.thinkers.mobj(actor).angle.wrapping_add(FATSPREAD);
    let target: MobjRef = P_SubstNullMobj(g, g.world.thinkers.mobj(actor).target);
    P_SpawnMissile(g, actor, target, MT_FATSHOT);
    let mo: MobjRef = P_SpawnMissile(g, actor, target, MT_FATSHOT);
    g.world.thinkers.mobj_mut(mo).angle = g.world.thinkers.mobj(mo).angle.wrapping_add(FATSPREAD);
    let an: Angle = g.world.thinkers.mobj(mo).angle;
    g.world.thinkers.mobj_mut(mo).momx =
        Fixed(g.world.thinkers.mobj(mo).info.get(&g.info).speed) * an.cos();
    g.world.thinkers.mobj_mut(mo).momy =
        Fixed(g.world.thinkers.mobj(mo).info.get(&g.info).speed) * an.sin();
}
pub fn A_FatAttack2(g: &mut GameState, actor: MobjRef) {
    A_FaceTarget(g, actor);
    g.world.thinkers.mobj_mut(actor).angle =
        g.world.thinkers.mobj(actor).angle.wrapping_sub(FATSPREAD);
    let target: MobjRef = P_SubstNullMobj(g, g.world.thinkers.mobj(actor).target);
    P_SpawnMissile(g, actor, target, MT_FATSHOT);
    let mo: MobjRef = P_SpawnMissile(g, actor, target, MT_FATSHOT);
    g.world.thinkers.mobj_mut(mo).angle =
        g.world.thinkers.mobj(mo).angle.wrapping_sub(FATSPREAD * 2);
    let an: Angle = g.world.thinkers.mobj(mo).angle;
    g.world.thinkers.mobj_mut(mo).momx =
        Fixed(g.world.thinkers.mobj(mo).info.get(&g.info).speed) * an.cos();
    g.world.thinkers.mobj_mut(mo).momy =
        Fixed(g.world.thinkers.mobj(mo).info.get(&g.info).speed) * an.sin();
}
pub fn A_FatAttack3(g: &mut GameState, actor: MobjRef) {
    let mut mo: MobjRef;

    let mut an: Angle;
    A_FaceTarget(g, actor);
    let target: MobjRef = P_SubstNullMobj(g, g.world.thinkers.mobj(actor).target);
    mo = P_SpawnMissile(g, actor, target, MT_FATSHOT);
    g.world.thinkers.mobj_mut(mo).angle =
        g.world.thinkers.mobj(mo).angle.wrapping_sub(FATSPREAD / 2);
    an = g.world.thinkers.mobj(mo).angle;
    g.world.thinkers.mobj_mut(mo).momx =
        Fixed(g.world.thinkers.mobj(mo).info.get(&g.info).speed) * an.cos();
    g.world.thinkers.mobj_mut(mo).momy =
        Fixed(g.world.thinkers.mobj(mo).info.get(&g.info).speed) * an.sin();
    mo = P_SpawnMissile(g, actor, target, MT_FATSHOT);
    g.world.thinkers.mobj_mut(mo).angle =
        g.world.thinkers.mobj(mo).angle.wrapping_add(FATSPREAD / 2);
    an = g.world.thinkers.mobj(mo).angle;
    g.world.thinkers.mobj_mut(mo).momx =
        Fixed(g.world.thinkers.mobj(mo).info.get(&g.info).speed) * an.cos();
    g.world.thinkers.mobj_mut(mo).momy =
        Fixed(g.world.thinkers.mobj(mo).info.get(&g.info).speed) * an.sin();
}
pub fn A_SkullAttack(g: &mut GameState, actor: MobjRef) {
    let mut dist: i32;
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    let dest: MobjRef = g.world.thinkers.mobj(actor).target;
    g.world.thinkers.mobj_mut(actor).flags |= MF_SKULLFLY;
    S_StartSound(
        g,
        SoundOrigin::Mobj(actor),
        g.world.thinkers.mobj(actor).info.get(&g.info).attacksound,
    );
    A_FaceTarget(g, actor);
    let an: Angle = g.world.thinkers.mobj(actor).angle;
    g.world.thinkers.mobj_mut(actor).momx = SKULLSPEED * an.cos();
    g.world.thinkers.mobj_mut(actor).momy = SKULLSPEED * an.sin();
    dist = (P_AproxDistance(
        g.world.thinkers.mobj(dest).x - g.world.thinkers.mobj(actor).x,
        g.world.thinkers.mobj(dest).y - g.world.thinkers.mobj(actor).y,
    ))
    .0;
    dist /= SKULLSPEED.0;
    if dist < 1 {
        dist = 1;
    }
    g.world.thinkers.mobj_mut(actor).momz = (g.world.thinkers.mobj(dest).z
        + Fixed(g.world.thinkers.mobj(dest).height >> 1)
        - g.world.thinkers.mobj(actor).z)
        / dist;
}
pub fn A_PainShootSkull(g: &mut GameState, actor: MobjRef, angle: Angle) {
    let mut count: i32;
    let mut currentthinker: MobjRef;
    count = 0;
    let mut ti_currentthinker: usize = 0;
    while ti_currentthinker < g.world.thinkers.thinkers.len() {
        currentthinker = g.world.thinkers.thinker_mobj(ti_currentthinker);
        ti_currentthinker += 1;
        if currentthinker.is_none() {
            continue;
        }
        if g.world.thinkers.mobj(currentthinker).type_0 == MT_SKULL as i32 as u32 {
            count += 1;
        }
    }
    if count > 20 {
        return;
    }
    let an: Angle = angle;
    let prestep: i32 = (4 * FRACUNIT
        + Fixed(
            (3 * (g.world.thinkers.mobj(actor).info.get(&g.info).radius
                + g.info.mobjinfo[MT_SKULL as i32 as usize].radius)
                / 2)
            .0,
        ))
    .0;
    let x: Fixed = g.world.thinkers.mobj(actor).x + (Fixed(prestep) * an.cos());
    let y: Fixed = g.world.thinkers.mobj(actor).y + (Fixed(prestep) * an.sin());
    let z: Fixed = g.world.thinkers.mobj(actor).z + 8 * FRACUNIT;
    let newmobj: MobjRef = P_SpawnMobj(g, x, y, z, MT_SKULL);
    if !P_TryMove(
        g,
        newmobj,
        g.world.thinkers.mobj(newmobj).x,
        g.world.thinkers.mobj(newmobj).y,
    )
    .moved
    {
        P_DamageMobj(g, newmobj, actor, actor, 10000);
        return;
    }
    g.world.thinkers.mobj_mut(newmobj).target = g.world.thinkers.mobj(actor).target;
    A_SkullAttack(g, newmobj);
}
pub fn A_PainAttack(g: &mut GameState, actor: MobjRef) {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    A_FaceTarget(g, actor);
    A_PainShootSkull(g, actor, g.world.thinkers.mobj(actor).angle);
}
pub fn A_PainDie(g: &mut GameState, actor: MobjRef) {
    A_Fall(g, actor);
    A_PainShootSkull(
        g,
        actor,
        g.world.thinkers.mobj(actor).angle.wrapping_add(ANG90),
    );
    A_PainShootSkull(
        g,
        actor,
        g.world.thinkers.mobj(actor).angle.wrapping_add(ANG180),
    );
    A_PainShootSkull(
        g,
        actor,
        g.world.thinkers.mobj(actor).angle.wrapping_add(ANG270),
    );
}
pub fn A_Scream(g: &mut GameState, actor: MobjRef) {
    let sound: sfxenum_t = match g.world.thinkers.mobj(actor).info.get(&g.info).deathsound {
        0 => return,
        59..=61 => [sfx_podth1, sfx_podth2, sfx_podth3][P_Random(g) as usize % 3],
        62 | 63 => [sfx_bgdth1, sfx_bgdth2][P_Random(g) as usize % 2],
        _ => g.world.thinkers.mobj(actor).info.get(&g.info).deathsound,
    };
    if g.world.thinkers.mobj(actor).type_0 == MT_SPIDER as i32 as u32
        || g.world.thinkers.mobj(actor).type_0 == MT_CYBORG as i32 as u32
    {
        S_StartSound(g, SoundOrigin::None, sound);
    } else {
        S_StartSound(g, SoundOrigin::Mobj(actor), sound);
    };
}
pub fn A_XScream(g: &mut GameState, actor: MobjRef) {
    S_StartSound(g, SoundOrigin::Mobj(actor), sfx_slop);
}
pub fn A_Pain(g: &mut GameState, actor: MobjRef) {
    if g.world.thinkers.mobj(actor).info.get(&g.info).painsound != 0 {
        S_StartSound(
            g,
            SoundOrigin::Mobj(actor),
            g.world.thinkers.mobj(actor).info.get(&g.info).painsound,
        );
    }
}
pub fn A_Fall(g: &mut GameState, actor: MobjRef) {
    g.world.thinkers.mobj_mut(actor).flags &= !(MF_SOLID);
}
pub fn A_Explode(g: &mut GameState, thingy: MobjRef) {
    P_RadiusAttack(g, thingy, g.world.thinkers.mobj(thingy).target, 128);
}
fn CheckBossEnd(g: &mut GameState, motype: mobjtype_t) -> bool {
    if g.doomstat.gameversion < exe_ultimate {
        if g.g_game.gamemap != 8 {
            return false;
        }
        if motype == MT_BRUISER as i32 as u32 && g.g_game.gameepisode != 1 {
            return false;
        }
        true
    } else {
        match g.g_game.gameepisode {
            1 => g.g_game.gamemap == 8 && motype == MT_BRUISER as i32 as u32,
            2 => g.g_game.gamemap == 8 && motype == MT_CYBORG as i32 as u32,
            3 => g.g_game.gamemap == 8 && motype == MT_SPIDER as i32 as u32,
            4 => {
                g.g_game.gamemap == 6 && motype == MT_CYBORG as i32 as u32
                    || g.g_game.gamemap == 8 && motype == MT_SPIDER as i32 as u32
            }
            _ => g.g_game.gamemap == 8,
        }
    }
}
pub fn A_BossDeath(g: &mut GameState, mo: MobjRef) {
    let mut th: MobjRef;
    let mut mo2: MobjRef;
    let mut junk: line_t = line_s {
        v1: VertexRef::NONE,
        v2: VertexRef::NONE,
        dx: Fixed(0),
        dy: Fixed(0),
        flags: 0,
        special: 0,
        tag: 0,
        sidenum: [0; 2],
        bbox: [Fixed(0); 4],
        slopetype: ST_HORIZONTAL,
        frontsector: SectorRef::NONE,
        backsector: SectorRef::NONE,
        validcount: 0,
    };
    if g.doomstat.gamemode == commercial {
        if g.g_game.gamemap != 7 {
            return;
        }
        if g.world.thinkers.mobj(mo).type_0 != MT_FATSO as i32 as u32
            && g.world.thinkers.mobj(mo).type_0 != MT_BABY as i32 as u32
        {
            return;
        }
    } else if !CheckBossEnd(g, g.world.thinkers.mobj(mo).type_0) {
        return;
    }
    if !(0..MAXPLAYERS).any(|i| g.g_game.playeringame[i] && g.g_game.players[i].health > 0) {
        return;
    }
    let mut ti_th: usize = 0;
    while ti_th < g.world.thinkers.thinkers.len() {
        th = g.world.thinkers.thinker_mobj(ti_th);
        ti_th += 1;
        if th.is_none() {
            continue;
        }
        if !th.is_none() {
            mo2 = th;
            if mo2 != mo
                && g.world.thinkers.mobj(mo2).type_0 == g.world.thinkers.mobj(mo).type_0
                && g.world.thinkers.mobj(mo2).health > 0
            {
                return;
            }
        }
    }
    if g.doomstat.gamemode == commercial {
        if g.g_game.gamemap == 7 {
            if g.world.thinkers.mobj(mo).type_0 == MT_FATSO as i32 as u32 {
                junk.tag = 666_i16;
                {
                    let __j = scratch_line(&mut g.world.level, junk);
                    EV_DoFloor(g, __j, lowerFloorToLowest);
                }
                return;
            }
            if g.world.thinkers.mobj(mo).type_0 == MT_BABY as i32 as u32 {
                junk.tag = 667_i16;
                {
                    let __j = scratch_line(&mut g.world.level, junk);
                    EV_DoFloor(g, __j, raiseToTexture);
                }
                return;
            }
        }
    } else {
        match g.g_game.gameepisode {
            1 => {
                junk.tag = 666_i16;
                {
                    let __j = scratch_line(&mut g.world.level, junk);
                    EV_DoFloor(g, __j, lowerFloorToLowest);
                }
                return;
            }
            4 => match g.g_game.gamemap {
                6 => {
                    junk.tag = 666_i16;
                    {
                        let __j = scratch_line(&mut g.world.level, junk);
                        EV_DoDoor(g, __j, vld_blazeOpen);
                    }
                    return;
                }
                8 => {
                    junk.tag = 666_i16;
                    {
                        let __j = scratch_line(&mut g.world.level, junk);
                        EV_DoFloor(g, __j, lowerFloorToLowest);
                    }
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
    S_StartSound(g, SoundOrigin::Mobj(mo), sfx_hoof);
    A_Chase(g, mo);
}
pub fn A_Metal(g: &mut GameState, mo: MobjRef) {
    S_StartSound(g, SoundOrigin::Mobj(mo), sfx_metal);
    A_Chase(g, mo);
}
pub fn A_BabyMetal(g: &mut GameState, mo: MobjRef) {
    S_StartSound(g, SoundOrigin::Mobj(mo), sfx_bspwlk);
    A_Chase(g, mo);
}
pub fn A_OpenShotgun2(g: &mut GameState, player: PlayerRef, _psp: usize) {
    S_StartSound(g, SoundOrigin::mobj(player.get(&g.g_game).mo), sfx_dbopn);
}
pub fn A_LoadShotgun2(g: &mut GameState, player: PlayerRef, _psp: usize) {
    S_StartSound(g, SoundOrigin::mobj(player.get(&g.g_game).mo), sfx_dbload);
}
pub fn A_CloseShotgun2(g: &mut GameState, player: PlayerRef, psp: usize) {
    S_StartSound(g, SoundOrigin::mobj(player.get(&g.g_game).mo), sfx_dbcls);
    A_ReFire(g, player, psp);
}
pub fn A_BrainAwake(g: &mut GameState, _mo: MobjRef) {
    let mut thinker: MobjRef;
    let mut m: MobjRef;
    g.world.monsters.numbraintargets = 0;
    g.world.monsters.braintargeton = 0;
    let mut ti_thinker: usize = 0;
    while ti_thinker < g.world.thinkers.thinkers.len() {
        thinker = g.world.thinkers.thinker_mobj(ti_thinker);
        ti_thinker += 1;
        if thinker.is_none() {
            continue;
        }
        if !thinker.is_none() {
            m = thinker;
            if g.world.thinkers.mobj(m).type_0 == MT_BOSSTARGET as i32 as u32 {
                g.world.monsters.braintargets[g.world.monsters.numbraintargets as usize] = m;
                g.world.monsters.numbraintargets += 1;
            }
        }
    }
    S_StartSound(g, SoundOrigin::None, sfx_bossit);
}
pub fn A_BrainPain(g: &mut GameState, _mo: MobjRef) {
    S_StartSound(g, SoundOrigin::None, sfx_bospn);
}
pub fn A_BrainScream(g: &mut GameState, mo: MobjRef) {
    let mut x: i32;
    let mut y: i32;
    let mut z: i32;
    let mut th: MobjRef;
    x = (g.world.thinkers.mobj(mo).x - 196 * FRACUNIT).0;
    while x < (g.world.thinkers.mobj(mo).x + 320 * FRACUNIT).0 {
        y = (g.world.thinkers.mobj(mo).y - 320 * FRACUNIT).0;
        z = 128 + P_Random(g) * 2 * FRACUNIT.0;
        th = P_SpawnMobj(g, Fixed(x), Fixed(y), Fixed(z), MT_ROCKET);
        g.world.thinkers.mobj_mut(th).momz = Fixed(P_Random(g) * 512);
        P_SetMobjState(g, th, S_BRAINEXPLODE1);
        g.world.thinkers.mobj_mut(th).tics -= P_Random(g) & 7;
        if g.world.thinkers.mobj(th).tics < 1 {
            g.world.thinkers.mobj_mut(th).tics = 1;
        }
        x += (FRACUNIT * 8).0;
    }
    S_StartSound(g, SoundOrigin::None, sfx_bosdth);
}
pub fn A_BrainExplode(g: &mut GameState, mo: MobjRef) {
    let x: i32 = (g.world.thinkers.mobj(mo).x + Fixed((P_Random(g) - P_Random(g)) * 2048)).0;
    let y: i32 = g.world.thinkers.mobj(mo).y.0;
    let z: i32 = 128 + P_Random(g) * 2 * FRACUNIT.0;
    let th: MobjRef = P_SpawnMobj(g, Fixed(x), Fixed(y), Fixed(z), MT_ROCKET);
    g.world.thinkers.mobj_mut(th).momz = Fixed(P_Random(g) * 512);
    P_SetMobjState(g, th, S_BRAINEXPLODE1);
    g.world.thinkers.mobj_mut(th).tics -= P_Random(g) & 7;
    if g.world.thinkers.mobj(th).tics < 1 {
        g.world.thinkers.mobj_mut(th).tics = 1;
    }
}
pub fn A_BrainDie(g: &mut GameState, _mo: MobjRef) {
    G_ExitLevel(g);
}
pub fn A_BrainSpit(g: &mut GameState, mo: MobjRef) {
    g.world.monsters.easy ^= 1;
    if g.g_game.gameskill <= sk_easy && g.world.monsters.easy == 0 {
        return;
    }
    let targ: MobjRef = g.world.monsters.braintargets[g.world.monsters.braintargeton as usize];
    g.world.monsters.braintargeton =
        (g.world.monsters.braintargeton + 1) % g.world.monsters.numbraintargets;
    let newmobj: MobjRef = P_SpawnMissile(g, mo, targ, MT_SPAWNSHOT);
    g.world.thinkers.mobj_mut(newmobj).target = targ;
    g.world.thinkers.mobj_mut(newmobj).reactiontime = ((g.world.thinkers.mobj(targ).y
        - g.world.thinkers.mobj(mo).y)
        / g.world.thinkers.mobj(newmobj).momy.0
        / g.world.thinkers.mobj(newmobj).state.get(&g.info).tics)
        .0;
    S_StartSound(g, SoundOrigin::None, sfx_bospit);
}
pub fn A_SpawnSound(g: &mut GameState, mo: MobjRef) {
    S_StartSound(g, SoundOrigin::Mobj(mo), sfx_boscub);
    A_SpawnFly(g, mo);
}
pub fn A_SpawnFly(g: &mut GameState, mo: MobjRef) {
    g.world.thinkers.mobj_mut(mo).reactiontime -= 1;
    if g.world.thinkers.mobj(mo).reactiontime != 0 {
        return;
    }
    let targ: MobjRef = P_SubstNullMobj(g, g.world.thinkers.mobj(mo).target);
    let fog: MobjRef = P_SpawnMobj(
        g,
        g.world.thinkers.mobj(targ).x,
        g.world.thinkers.mobj(targ).y,
        g.world.thinkers.mobj(targ).z,
        MT_SPAWNFIRE,
    );
    S_StartSound(g, SoundOrigin::Mobj(fog), sfx_telept);
    let r: i32 = P_Random(g);
    let type_0: mobjtype_t = if r < 50 {
        MT_TROOP
    } else if r < 90 {
        MT_SERGEANT
    } else if r < 120 {
        MT_SHADOWS
    } else if r < 130 {
        MT_PAIN
    } else if r < 160 {
        MT_HEAD
    } else if r < 162 {
        MT_VILE
    } else if r < 172 {
        MT_UNDEAD
    } else if r < 192 {
        MT_BABY
    } else if r < 222 {
        MT_FATSO
    } else if r < 246 {
        MT_KNIGHT
    } else {
        MT_BRUISER
    };
    let newmobj: MobjRef = P_SpawnMobj(
        g,
        g.world.thinkers.mobj(targ).x,
        g.world.thinkers.mobj(targ).y,
        g.world.thinkers.mobj(targ).z,
        type_0,
    );
    if P_LookForPlayers(g, newmobj, true) {
        P_SetMobjState(
            g,
            newmobj,
            g.world.thinkers.mobj(newmobj).info.get(&g.info).seestate,
        );
    }
    P_TeleportMove(
        g,
        newmobj,
        g.world.thinkers.mobj(newmobj).x,
        g.world.thinkers.mobj(newmobj).y,
    );
    P_RemoveMobj(g, mo);
}
pub fn A_PlayerScream(g: &mut GameState, mo: MobjRef) {
    let mut sound: sfxenum_t = sfx_pldeth;
    if g.doomstat.gamemode == commercial && g.world.thinkers.mobj(mo).health < -50 {
        sound = sfx_pdiehi;
    }
    S_StartSound(g, SoundOrigin::Mobj(mo), sound);
}

pub struct PEnemyState {
    pub easy: i32,
    pub braintargets: [MobjRef; 32],
    pub numbraintargets: i32,
    pub braintargeton: i32,
}
impl PEnemyState {
    pub const fn new() -> Self {
        Self {
            easy: 0,
            braintargets: [MobjRef::NONE; 32],
            numbraintargets: 0,
            braintargeton: 0,
        }
    }
}

pub static OPPOSITE: [dirtype_t; 9] = [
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
pub static DIAGS: [dirtype_t; 4] = [DI_NORTHWEST, DI_NORTHEAST, DI_SOUTHWEST, DI_SOUTHEAST];
pub static XSPEED: [Fixed; 8] = [
    FRACUNIT,
    Fixed(47000),
    Fixed(0),
    Fixed(-47000),
    Fixed(-FRACUNIT.0),
    Fixed(-47000),
    Fixed(0),
    Fixed(47000),
];
pub static YSPEED: [Fixed; 8] = [
    Fixed(0),
    Fixed(47000),
    FRACUNIT,
    Fixed(47000),
    Fixed(0),
    Fixed(-47000),
    Fixed(-FRACUNIT.0),
    Fixed(-47000),
];
pub const TRACEANGLE: i32 = 0xc000000_i32;
