//! Map object spawning, removal, state changes and movement (C: p_mobj.c).
use crate::g_game::G_PlayerReborn;
use crate::hu_stuff::HU_Start;
use crate::i_system::I_Error;
use crate::m_random::P_Random;
use crate::p_map::{AimTarget, P_AimLineAttack, P_CheckPosition, P_SlideMove, P_TryMove};
use crate::p_maputl::{P_AproxDistance, P_SetThingPosition, P_UnsetThingPosition};
use crate::p_pspr::P_SetupPsprites;
use crate::sim::AsSim;
use crate::sim::Sim;
use crate::types::MobjRef;
use crate::types::SubsectorRef;
use crate::types::*;

use crate::game::GameState;
use crate::p_tick::{P_AddThinker, P_NewMobj};
use crate::r_main::{R_PointInSubsector, R_PointToAngle2};
use crate::s_sound::{S_StartSound, S_StopSound, SoundOrigin};
use crate::st_stuff::ST_Start;
pub fn P_SetMobjState(g: &mut Sim, mobj: MobjRef, mut state: statenum_t) -> bool {
    let mut st: state_t;
    loop {
        if state == S_NULL {
            g.world.thinkers.mobj_mut(mobj).state = StateRef::NONE;
            P_RemoveMobj(g, mobj);
            return false;
        }
        st = g.info.states[(state) as usize];
        g.world.thinkers.mobj_mut(mobj).state = StateRef::from_index(state);
        g.world.thinkers.mobj_mut(mobj).tics = st.tics;
        g.world.thinkers.mobj_mut(mobj).sprite = st.sprite;
        g.world.thinkers.mobj_mut(mobj).frame = st.frame;
        st.action.call_mobj(g, mobj);
        state = st.nextstate;
        if g.world.thinkers.mobj(mobj).tics != 0 {
            break;
        }
    }
    true
}
pub fn P_ExplodeMissile(g: &mut Sim, mo: MobjRef) {
    g.world.thinkers.mobj_mut(mo).momz = Fixed(0);
    g.world.thinkers.mobj_mut(mo).momy = g.world.thinkers.mobj(mo).momz;
    g.world.thinkers.mobj_mut(mo).momx = g.world.thinkers.mobj(mo).momy;
    {
        let __a1 = g.info.mobjinfo[g.world.thinkers.mobj(mo).type_0 as usize].deathstate;
        P_SetMobjState(g, mo, __a1);
    };
    g.world.thinkers.mobj_mut(mo).tics -= P_Random(g) & 3;
    if g.world.thinkers.mobj(mo).tics < 1 {
        g.world.thinkers.mobj_mut(mo).tics = 1;
    }
    g.world.thinkers.mobj_mut(mo).flags &= !(MF_MISSILE);
    if g.world.thinkers.mobj(mo).info.get(&g.info).deathsound != 0 {
        S_StartSound(
            g,
            SoundOrigin::Mobj(mo),
            g.world.thinkers.mobj(mo).info.get(&g.info).deathsound,
        );
    }
}
pub fn P_XYMovement(g: &mut Sim, mo: MobjRef) {
    let mut ptryx: Fixed;
    let mut ptryy: Fixed;

    let mut xmove: Fixed;
    let mut ymove: Fixed;
    if g.world.thinkers.mobj(mo).momx == Fixed(0) && g.world.thinkers.mobj(mo).momy == Fixed(0) {
        if g.world.thinkers.mobj(mo).flags & MF_SKULLFLY != 0 {
            g.world.thinkers.mobj_mut(mo).flags &= !(MF_SKULLFLY);
            g.world.thinkers.mobj_mut(mo).momz = Fixed(0);
            g.world.thinkers.mobj_mut(mo).momy = g.world.thinkers.mobj(mo).momz;
            g.world.thinkers.mobj_mut(mo).momx = g.world.thinkers.mobj(mo).momy;
            P_SetMobjState(
                g,
                mo,
                g.world.thinkers.mobj(mo).info.get(&g.info).spawnstate,
            );
        }
        return;
    }
    let player: PlayerRef = g.world.thinkers.mobj(mo).player;
    if g.world.thinkers.mobj(mo).momx > MAXMOVE {
        g.world.thinkers.mobj_mut(mo).momx = MAXMOVE;
    } else if g.world.thinkers.mobj(mo).momx < Fixed((-MAXMOVE).0) {
        g.world.thinkers.mobj_mut(mo).momx = Fixed((-MAXMOVE).0);
    }
    if g.world.thinkers.mobj(mo).momy > MAXMOVE {
        g.world.thinkers.mobj_mut(mo).momy = MAXMOVE;
    } else if g.world.thinkers.mobj(mo).momy < Fixed((-MAXMOVE).0) {
        g.world.thinkers.mobj_mut(mo).momy = Fixed((-MAXMOVE).0);
    }
    xmove = g.world.thinkers.mobj(mo).momx;
    ymove = g.world.thinkers.mobj(mo).momy;
    loop {
        if xmove > Fixed((MAXMOVE / 2).0) || ymove > Fixed((MAXMOVE / 2).0) {
            ptryx = g.world.thinkers.mobj(mo).x + xmove / 2;
            ptryy = g.world.thinkers.mobj(mo).y + ymove / 2;
            xmove >>= 1;
            ymove >>= 1;
        } else {
            ptryx = g.world.thinkers.mobj(mo).x + xmove;
            ptryy = g.world.thinkers.mobj(mo).y + ymove;
            ymove = Fixed(0);
            xmove = ymove;
        }
        let attempt = P_TryMove(g, mo, ptryx, ptryy);
        if !attempt.moved {
            if !g.world.thinkers.mobj(mo).player.is_none() {
                P_SlideMove(g, mo);
            } else if g.world.thinkers.mobj(mo).flags & MF_MISSILE != 0 {
                if !attempt.clip.ceilingline.is_none()
                    && !attempt
                        .clip
                        .ceilingline
                        .get(&g.world.level)
                        .backsector
                        .is_none()
                    && (attempt.clip.ceilingline.get(&g.world.level).backsector)
                        .get(&g.world.level)
                        .ceilingpic as i32
                        == g.sky.skyflatnum
                {
                    P_RemoveMobj(g, mo);
                    return;
                }
                P_ExplodeMissile(g, mo);
            } else {
                g.world.thinkers.mobj_mut(mo).momy = Fixed(0);
                g.world.thinkers.mobj_mut(mo).momx = g.world.thinkers.mobj(mo).momy;
            }
        }
        if !(xmove != Fixed(0) || ymove != Fixed(0)) {
            break;
        }
    }
    if !player.is_none() && player.get(&g.world.roster).cheats & CF_NOMOMENTUM != 0 {
        g.world.thinkers.mobj_mut(mo).momy = Fixed(0);
        g.world.thinkers.mobj_mut(mo).momx = g.world.thinkers.mobj(mo).momy;
        return;
    }
    if g.world.thinkers.mobj(mo).flags & (MF_MISSILE | MF_SKULLFLY) != 0 {
        return;
    }
    if g.world.thinkers.mobj(mo).z > g.world.thinkers.mobj(mo).floorz {
        return;
    }
    if g.world.thinkers.mobj(mo).flags & MF_CORPSE != 0
        && (g.world.thinkers.mobj(mo).momx > FRACUNIT / 4
            || g.world.thinkers.mobj(mo).momx < -FRACUNIT / 4
            || g.world.thinkers.mobj(mo).momy > FRACUNIT / 4
            || g.world.thinkers.mobj(mo).momy < -FRACUNIT / 4)
        && g.world.thinkers.mobj(mo).floorz
            != ((g.world.thinkers.mobj(mo).subsector)
                .get(&g.world.level)
                .sector)
                .get(&g.world.level)
                .floorheight
    {
        return;
    }
    if g.world.thinkers.mobj(mo).momx > Fixed(-STOPSPEED)
        && g.world.thinkers.mobj(mo).momx < Fixed(STOPSPEED)
        && g.world.thinkers.mobj(mo).momy > Fixed(-STOPSPEED)
        && g.world.thinkers.mobj(mo).momy < Fixed(STOPSPEED)
        && (player.is_none()
            || player.get(&g.world.roster).cmd.forwardmove as i32 == 0
                && player.get(&g.world.roster).cmd.sidemove as i32 == 0)
    {
        if !player.is_none()
            && (g
                .world
                .thinkers
                .mobj(player.get(&g.world.roster).mo)
                .state
                .index()
                .wrapping_sub(S_PLAY_RUN1))
                < 4
        {
            P_SetMobjState(g, player.get(&g.world.roster).mo, S_PLAY);
        }
        g.world.thinkers.mobj_mut(mo).momx = Fixed(0);
        g.world.thinkers.mobj_mut(mo).momy = Fixed(0);
    } else {
        g.world.thinkers.mobj_mut(mo).momx = g.world.thinkers.mobj(mo).momx * Fixed(FRICTION);
        g.world.thinkers.mobj_mut(mo).momy = g.world.thinkers.mobj(mo).momy * Fixed(FRICTION);
    };
}
pub fn P_ZMovement(g: &mut Sim, mo: MobjRef) {
    let dist: Fixed;
    let delta: Fixed;
    if !g.world.thinkers.mobj(mo).player.is_none()
        && g.world.thinkers.mobj(mo).z < g.world.thinkers.mobj(mo).floorz
    {
        (g.world.thinkers.mobj(mo).player)
            .get_mut(&mut g.world.roster)
            .viewheight -= g.world.thinkers.mobj(mo).floorz - g.world.thinkers.mobj(mo).z;
        (g.world.thinkers.mobj(mo).player)
            .get_mut(&mut g.world.roster)
            .deltaviewheight = Fixed(
            (VIEWHEIGHT
                - (g.world.thinkers.mobj(mo).player)
                    .get(&g.world.roster)
                    .viewheight)
                >> 3,
        );
    }
    let momz = g.world.thinkers.mobj(mo).momz;
    g.world.thinkers.mobj_mut(mo).z += momz;
    if g.world.thinkers.mobj(mo).flags & MF_FLOAT != 0
        && !!g.world.thinkers.alive(g.world.thinkers.mobj(mo).target)
        && g.world.thinkers.mobj(mo).flags & MF_SKULLFLY == 0
        && g.world.thinkers.mobj(mo).flags & MF_INFLOAT == 0
    {
        dist = P_AproxDistance(
            g.world.thinkers.mobj(mo).x - g.world.thinkers.mobj(g.world.thinkers.mobj(mo).target).x,
            g.world.thinkers.mobj(mo).y - g.world.thinkers.mobj(g.world.thinkers.mobj(mo).target).y,
        );
        delta = g.world.thinkers.mobj(g.world.thinkers.mobj(mo).target).z
            + Fixed(g.world.thinkers.mobj(mo).height >> 1)
            - g.world.thinkers.mobj(mo).z;
        if delta < Fixed(0) && dist < -(delta * 3) {
            g.world.thinkers.mobj_mut(mo).z -= FLOATSPEED;
        } else if delta > Fixed(0) && dist < delta * 3 {
            g.world.thinkers.mobj_mut(mo).z += FLOATSPEED;
        }
    }
    if g.world.thinkers.mobj(mo).z <= g.world.thinkers.mobj(mo).floorz {
        let correct_lost_soul_bounce: i32 = (g.doomstat.gameversion >= exe_ultimate) as i32;
        if correct_lost_soul_bounce != 0 && g.world.thinkers.mobj(mo).flags & MF_SKULLFLY != 0 {
            g.world.thinkers.mobj_mut(mo).momz = -g.world.thinkers.mobj(mo).momz;
        }
        if g.world.thinkers.mobj(mo).momz < Fixed(0) {
            if !g.world.thinkers.mobj(mo).player.is_none()
                && g.world.thinkers.mobj(mo).momz < Fixed(-GRAVITY * 8)
            {
                (g.world.thinkers.mobj(mo).player)
                    .get_mut(&mut g.world.roster)
                    .deltaviewheight = Fixed(g.world.thinkers.mobj(mo).momz >> 3);
                S_StartSound(g, SoundOrigin::Mobj(mo), sfx_oof);
            }
            g.world.thinkers.mobj_mut(mo).momz = Fixed(0);
        }
        g.world.thinkers.mobj_mut(mo).z = g.world.thinkers.mobj(mo).floorz;
        if correct_lost_soul_bounce == 0 && g.world.thinkers.mobj(mo).flags & MF_SKULLFLY != 0 {
            g.world.thinkers.mobj_mut(mo).momz = -g.world.thinkers.mobj(mo).momz;
        }
        if g.world.thinkers.mobj(mo).flags & MF_MISSILE != 0
            && g.world.thinkers.mobj(mo).flags & MF_NOCLIP == 0
        {
            P_ExplodeMissile(g, mo);
            return;
        }
    } else if g.world.thinkers.mobj(mo).flags & MF_NOGRAVITY == 0 {
        if g.world.thinkers.mobj(mo).momz == Fixed(0) {
            g.world.thinkers.mobj_mut(mo).momz = Fixed(-GRAVITY * 2);
        } else {
            g.world.thinkers.mobj_mut(mo).momz -= Fixed(GRAVITY);
        }
    }
    if g.world.thinkers.mobj(mo).z + g.world.thinkers.mobj(mo).height
        > g.world.thinkers.mobj(mo).ceilingz
    {
        if g.world.thinkers.mobj(mo).momz > Fixed(0) {
            g.world.thinkers.mobj_mut(mo).momz = Fixed(0);
        }
        g.world.thinkers.mobj_mut(mo).z =
            g.world.thinkers.mobj(mo).ceilingz - g.world.thinkers.mobj(mo).height;
        if g.world.thinkers.mobj(mo).flags & MF_SKULLFLY != 0 {
            g.world.thinkers.mobj_mut(mo).momz = -g.world.thinkers.mobj(mo).momz;
        }
        if g.world.thinkers.mobj(mo).flags & MF_MISSILE != 0
            && g.world.thinkers.mobj(mo).flags & MF_NOCLIP == 0
        {
            P_ExplodeMissile(g, mo);
        }
    }
}
pub fn P_NightmareRespawn(g: &mut Sim, mobj: MobjRef) {
    let mut mo: MobjRef;

    let x: Fixed = Fixed((g.world.thinkers.mobj(mobj).spawnpoint.x as i32) << FRACBITS);
    let y: Fixed = Fixed((g.world.thinkers.mobj(mobj).spawnpoint.y as i32) << FRACBITS);
    if !P_CheckPosition(g, mobj, x, y).0 {
        return;
    }
    mo = P_SpawnMobj(
        g,
        g.world.thinkers.mobj(mobj).x,
        g.world.thinkers.mobj(mobj).y,
        ((g.world.thinkers.mobj(mobj).subsector)
            .get(&g.world.level)
            .sector)
            .get(&g.world.level)
            .floorheight,
        MT_TFOG,
    );
    S_StartSound(g, SoundOrigin::Mobj(mo), sfx_telept);
    let ss: SubsectorRef = R_PointInSubsector(&g.world.level, x, y);
    mo = P_SpawnMobj(
        g,
        x,
        y,
        (ss.get(&g.world.level).sector)
            .get(&g.world.level)
            .floorheight,
        MT_TFOG,
    );
    S_StartSound(g, SoundOrigin::Mobj(mo), sfx_telept);
    let mthing: mapthing_t = g.world.thinkers.mobj(mobj).spawnpoint;
    let z: Fixed = if g.world.thinkers.mobj(mobj).info.get(&g.info).flags & MF_SPAWNCEILING != 0 {
        Fixed(ONCEILINGZ)
    } else {
        Fixed(ONFLOORZ)
    };
    mo = P_SpawnMobj(g, x, y, z, g.world.thinkers.mobj(mobj).type_0);
    g.world.thinkers.mobj_mut(mo).spawnpoint = g.world.thinkers.mobj(mobj).spawnpoint;
    g.world.thinkers.mobj_mut(mo).angle = ANG45 * ((mthing.angle as i32 / 45) as u32);
    if mthing.options as i32 & MTF_AMBUSH != 0 {
        g.world.thinkers.mobj_mut(mo).flags |= MF_AMBUSH;
    }
    g.world.thinkers.mobj_mut(mo).reactiontime = 18;
    P_RemoveMobj(g, mobj);
}
pub fn P_MobjThinker(g: &mut Sim, mobj: MobjRef) {
    if g.world.thinkers.mobj(mobj).momx != Fixed(0)
        || g.world.thinkers.mobj(mobj).momy != Fixed(0)
        || g.world.thinkers.mobj(mobj).flags & MF_SKULLFLY != 0
    {
        P_XYMovement(g, mobj);
        if g.world.thinkers.mobj(mobj).thinker.removed != 0 {
            return;
        }
    }
    if g.world.thinkers.mobj(mobj).z != g.world.thinkers.mobj(mobj).floorz
        || g.world.thinkers.mobj(mobj).momz != Fixed(0)
    {
        P_ZMovement(g, mobj);
        if g.world.thinkers.mobj(mobj).thinker.removed != 0 {
            return;
        }
    }
    if g.world.thinkers.mobj(mobj).tics != -1 {
        g.world.thinkers.mobj_mut(mobj).tics -= 1;
        if g.world.thinkers.mobj(mobj).tics == 0
            && !P_SetMobjState(
                g,
                mobj,
                g.world.thinkers.mobj(mobj).state.get(&g.info).nextstate,
            )
        {}
    } else {
        if g.world.thinkers.mobj(mobj).flags & MF_COUNTKILL == 0 {
            return;
        }
        if !g.rules.respawnmonsters {
            return;
        }
        g.world.thinkers.mobj_mut(mobj).movecount += 1;
        if g.world.thinkers.mobj(mobj).movecount < 12 * TICRATE {
            return;
        }
        if g.world.thinkers.leveltime & 31 != 0 {
            return;
        }
        if P_Random(g) > 4 {
            return;
        }
        P_NightmareRespawn(g, mobj);
    }
}
pub fn P_SpawnMobj(g: &mut Sim, x: Fixed, y: Fixed, z: Fixed, type_0: mobjtype_t) -> MobjRef {
    let mobj: MobjRef = P_NewMobj(g);
    let info: mobjinfo_t = g.info.mobjinfo[(type_0) as usize];
    g.world.thinkers.mobj_mut(mobj).type_0 = type_0;
    g.world.thinkers.mobj_mut(mobj).info = InfoRef::from_index(type_0 as i64);
    g.world.thinkers.mobj_mut(mobj).x = x;
    g.world.thinkers.mobj_mut(mobj).y = y;
    g.world.thinkers.mobj_mut(mobj).radius = Fixed(info.radius.0);
    g.world.thinkers.mobj_mut(mobj).height = Fixed(info.height.0);
    g.world.thinkers.mobj_mut(mobj).flags = info.flags;
    g.world.thinkers.mobj_mut(mobj).health = info.spawnhealth;
    if g.rules.gameskill != sk_nightmare {
        g.world.thinkers.mobj_mut(mobj).reactiontime = info.reactiontime;
    }
    g.world.thinkers.mobj_mut(mobj).lastlook = P_Random(g) as usize % MAXPLAYERS;
    let st: state_t = g.info.states[(info.spawnstate) as usize];
    g.world.thinkers.mobj_mut(mobj).state = StateRef::from_index(info.spawnstate);
    g.world.thinkers.mobj_mut(mobj).tics = st.tics;
    g.world.thinkers.mobj_mut(mobj).sprite = st.sprite;
    g.world.thinkers.mobj_mut(mobj).frame = st.frame;
    P_SetThingPosition(g, mobj);
    g.world.thinkers.mobj_mut(mobj).floorz = ((g.world.thinkers.mobj(mobj).subsector)
        .get(&g.world.level)
        .sector)
        .get(&g.world.level)
        .floorheight;
    g.world.thinkers.mobj_mut(mobj).ceilingz = ((g.world.thinkers.mobj(mobj).subsector)
        .get(&g.world.level)
        .sector)
        .get(&g.world.level)
        .ceilingheight;
    if z == Fixed(ONFLOORZ) {
        g.world.thinkers.mobj_mut(mobj).z = g.world.thinkers.mobj(mobj).floorz;
    } else if z == Fixed(ONCEILINGZ) {
        g.world.thinkers.mobj_mut(mobj).z = g.world.thinkers.mobj(mobj).ceilingz
            - Fixed(g.world.thinkers.mobj(mobj).info.get(&g.info).height.0);
    } else {
        g.world.thinkers.mobj_mut(mobj).z = z;
    }
    P_AddThinker(g, mobj);
    mobj
}
pub fn P_RemoveMobj(g: &mut Sim, mobj: MobjRef) {
    if g.world.thinkers.mobj(mobj).flags & MF_SPECIAL != 0
        && g.world.thinkers.mobj(mobj).flags & MF_DROPPED == 0
        && g.world.thinkers.mobj(mobj).type_0 != MT_INV as i32 as u32
        && g.world.thinkers.mobj(mobj).type_0 != MT_INS as i32 as u32
    {
        g.world.respawn.itemrespawnque[g.world.respawn.iquehead as usize] =
            g.world.thinkers.mobj(mobj).spawnpoint;
        g.world.respawn.itemrespawntime[g.world.respawn.iquehead as usize] =
            g.world.thinkers.leveltime;
        g.world.respawn.iquehead = (g.world.respawn.iquehead + 1) & (ITEMQUESIZE - 1);
        if g.world.respawn.iquehead == g.world.respawn.iquetail {
            g.world.respawn.iquetail = (g.world.respawn.iquetail + 1) & (ITEMQUESIZE - 1);
        }
    }
    P_UnsetThingPosition(g, mobj);
    S_StopSound(g, SoundOrigin::Mobj(mobj));
    g.world.thinkers.mobj_mut(mobj).thinker.removed = 1;
}
pub fn P_RespawnSpecials(g: &mut Sim) {
    let mut mo: MobjRef;

    let mut i: i32;
    if g.rules.deathmatch != 2 {
        return;
    }
    if g.world.respawn.iquehead == g.world.respawn.iquetail {
        return;
    }
    if g.world.thinkers.leveltime
        - g.world.respawn.itemrespawntime[g.world.respawn.iquetail as usize]
        < 30 * TICRATE
    {
        return;
    }
    let mthing: mapthing_t = g.world.respawn.itemrespawnque[g.world.respawn.iquetail as usize];
    let x: Fixed = Fixed((mthing.x as i32) << FRACBITS);
    let y: Fixed = Fixed((mthing.y as i32) << FRACBITS);
    let ss: SubsectorRef = R_PointInSubsector(&g.world.level, x, y);
    mo = P_SpawnMobj(
        g,
        x,
        y,
        (ss.get(&g.world.level).sector)
            .get(&g.world.level)
            .floorheight,
        MT_IFOG,
    );
    S_StartSound(g, SoundOrigin::Mobj(mo), sfx_itmbk);
    i = 0;
    while i < NUMMOBJTYPES as i32 {
        if mthing.type_0 as i32 == g.info.mobjinfo[i as usize].doomednum {
            break;
        }
        i += 1;
    }
    let z: Fixed = if g.info.mobjinfo[i as usize].flags & MF_SPAWNCEILING != 0 {
        Fixed(ONCEILINGZ)
    } else {
        Fixed(ONFLOORZ)
    };
    mo = P_SpawnMobj(g, x, y, z, i as mobjtype_t);
    g.world.thinkers.mobj_mut(mo).spawnpoint = mthing;
    g.world.thinkers.mobj_mut(mo).angle = ANG45 * ((mthing.angle as i32 / 45) as u32);
    g.world.respawn.iquetail = (g.world.respawn.iquetail + 1) & (ITEMQUESIZE - 1);
}
pub fn P_SpawnPlayer(g: &mut GameState, mthing: mapthing_t) {
    if mthing.type_0 as i32 == 0 {
        return;
    }
    let n = mthing.type_0 as usize - 1;
    if !g.world.roster.playeringame[n] {
        return;
    }
    let p: PlayerRef = PlayerRef::from_index(n as i64);
    if p.get(&g.world.roster).playerstate == PST_REBORN {
        G_PlayerReborn(g, n);
    }
    let x: Fixed = Fixed((mthing.x as i32) << FRACBITS);
    let y: Fixed = Fixed((mthing.y as i32) << FRACBITS);
    let z: Fixed = Fixed(ONFLOORZ);
    let mobj: MobjRef = P_SpawnMobj(&mut g.sim(), x, y, z, MT_PLAYER);
    if mthing.type_0 as i32 > 1 {
        g.world.thinkers.mobj_mut(mobj).flags |= (mthing.type_0 as i32 - 1) << MF_TRANSSHIFT;
    }
    g.world.thinkers.mobj_mut(mobj).angle = ANG45 * ((mthing.angle as i32 / 45) as u32);
    g.world.thinkers.mobj_mut(mobj).player = p;
    g.world.thinkers.mobj_mut(mobj).health = p.get(&g.world.roster).health;
    p.get_mut(&mut g.world.roster).mo = mobj;
    p.get_mut(&mut g.world.roster).playerstate = PST_LIVE;
    p.get_mut(&mut g.world.roster).refire = 0;
    p.get_mut(&mut g.world.roster).message = None;
    p.get_mut(&mut g.world.roster).damagecount = 0;
    p.get_mut(&mut g.world.roster).bonuscount = 0;
    p.get_mut(&mut g.world.roster).extralight = 0;
    p.get_mut(&mut g.world.roster).fixedcolormap = 0;
    p.get_mut(&mut g.world.roster).viewheight = VIEWHEIGHT;
    P_SetupPsprites(&mut g.sim(), p);
    if g.rules.deathmatch != 0 {
        for i in 0..CARD_COUNT {
            p.get_mut(&mut g.world.roster).cards[i] = true;
        }
    }
    if mthing.type_0 as usize == g.rules.consoleplayer + 1 {
        ST_Start(&mut g.overlay());
        HU_Start(&mut g.overlay());
    }
}
pub fn P_SpawnMapThing(g: &mut GameState, mthing: mapthing_t) {
    let mut i: i32;

    if mthing.type_0 as i32 == 11 {
        if g.world.level.deathmatch_n < 10 {
            g.world.level.deathmatchstarts[g.world.level.deathmatch_n] = mthing;
            g.world.level.deathmatch_n += 1;
        }
        return;
    }
    if mthing.type_0 as i32 <= 0 {
        return;
    }
    if mthing.type_0 as i32 <= 4 {
        g.world.level.playerstarts[(mthing.type_0 as i32 - 1) as usize] = mthing;
        if g.rules.deathmatch == 0 {
            P_SpawnPlayer(g, mthing);
        }
        return;
    }
    if !g.rules.netgame && mthing.options as i32 & 16 != 0 {
        return;
    }
    let bit: i32 = if g.rules.gameskill == sk_baby {
        1
    } else if g.rules.gameskill == sk_nightmare {
        4
    } else {
        1 << (g.rules.gameskill as i32 - 1)
    };
    if mthing.options as i32 & bit == 0 {
        return;
    }
    i = 0;
    while i < NUMMOBJTYPES as i32 {
        if mthing.type_0 as i32 == g.info.mobjinfo[i as usize].doomednum {
            break;
        }
        i += 1;
    }
    if i == NUMMOBJTYPES as i32 {
        I_Error(
            g,
            &::alloc::format!(
                "P_SpawnMapThing: Unknown type {} at ({}, {})",
                mthing.type_0 as i32,
                mthing.x as i32,
                mthing.y as i32
            ),
        );
    }
    if g.rules.deathmatch != 0 && g.info.mobjinfo[i as usize].flags & MF_NOTDMATCH != 0 {
        return;
    }
    if g.d_main.nomonsters
        && (i == MT_SKULL as i32 || g.info.mobjinfo[i as usize].flags & MF_COUNTKILL != 0)
    {
        return;
    }
    let x: Fixed = Fixed((mthing.x as i32) << FRACBITS);
    let y: Fixed = Fixed((mthing.y as i32) << FRACBITS);
    let z: Fixed = if g.info.mobjinfo[i as usize].flags & MF_SPAWNCEILING != 0 {
        Fixed(ONCEILINGZ)
    } else {
        Fixed(ONFLOORZ)
    };
    let mobj: MobjRef = P_SpawnMobj(&mut g.sim(), x, y, z, i as mobjtype_t);
    g.world.thinkers.mobj_mut(mobj).spawnpoint = mthing;
    if g.world.thinkers.mobj(mobj).tics > 0 {
        g.world.thinkers.mobj_mut(mobj).tics =
            1 + P_Random(&mut g.sim()) % g.world.thinkers.mobj(mobj).tics;
    }
    if g.world.thinkers.mobj(mobj).flags & MF_COUNTKILL != 0 {
        g.world.roster.totalkills += 1;
    }
    if g.world.thinkers.mobj(mobj).flags & MF_COUNTITEM != 0 {
        g.world.roster.totalitems += 1;
    }
    g.world.thinkers.mobj_mut(mobj).angle = ANG45 * ((mthing.angle as i32 / 45) as u32);
    if mthing.options as i32 & MTF_AMBUSH != 0 {
        g.world.thinkers.mobj_mut(mobj).flags |= MF_AMBUSH;
    }
}
#[allow(deprecated)]
pub fn P_SpawnPuff(g: &mut Sim, x: Fixed, y: Fixed, mut z: Fixed) {
    z += Fixed((P_Random(g) - P_Random(g)) << 10);
    let th: MobjRef = P_SpawnMobj(g, x, y, z, MT_PUFF);
    g.world.thinkers.mobj_mut(th).momz = FRACUNIT;
    g.world.thinkers.mobj_mut(th).tics -= P_Random(g) & 3;
    if g.world.thinkers.mobj(th).tics < 1 {
        g.world.thinkers.mobj_mut(th).tics = 1;
    }
    if g.world.movement.attackrange == MELEERANGE {
        P_SetMobjState(g, th, S_PUFF3);
    }
}
pub fn P_SpawnBlood(g: &mut Sim, x: Fixed, y: Fixed, mut z: Fixed, damage: i32) {
    z += Fixed((P_Random(g) - P_Random(g)) << 10);
    let th: MobjRef = P_SpawnMobj(g, x, y, z, MT_BLOOD);
    g.world.thinkers.mobj_mut(th).momz = FRACUNIT * 2;
    g.world.thinkers.mobj_mut(th).tics -= P_Random(g) & 3;
    if g.world.thinkers.mobj(th).tics < 1 {
        g.world.thinkers.mobj_mut(th).tics = 1;
    }
    if (9..=12).contains(&damage) {
        P_SetMobjState(g, th, S_BLOOD2);
    } else if damage < 9 {
        P_SetMobjState(g, th, S_BLOOD3);
    }
}
pub fn P_CheckMissileSpawn(g: &mut Sim, th: MobjRef) {
    g.world.thinkers.mobj_mut(th).tics -= P_Random(g) & 3;
    if g.world.thinkers.mobj(th).tics < 1 {
        g.world.thinkers.mobj_mut(th).tics = 1;
    }
    let (mx, my, mz) = (
        g.world.thinkers.mobj(th).momx,
        g.world.thinkers.mobj(th).momy,
        g.world.thinkers.mobj(th).momz,
    );
    g.world.thinkers.mobj_mut(th).x += mx.sar(1);
    g.world.thinkers.mobj_mut(th).y += my.sar(1);
    g.world.thinkers.mobj_mut(th).z += mz.sar(1);
    if !P_TryMove(
        g,
        th,
        g.world.thinkers.mobj(th).x,
        g.world.thinkers.mobj(th).y,
    )
    .moved
    {
        P_ExplodeMissile(g, th);
    }
}
/// All-zero mobj (what a freshly allocated zone block was).
pub fn mobj_zero() -> mobj_t {
    mobj_t {
        thinker: thinker_s { removed: 0, id: 0 },
        x: Fixed(0),
        y: Fixed(0),
        z: Fixed(0),
        snext: MobjRef::NONE,
        sprev: MobjRef::NONE,
        angle: Angle(0),
        sprite: SPR_TROO,
        frame: 0,
        bnext: MobjRef::NONE,
        bprev: MobjRef::NONE,
        subsector: SubsectorRef(0),
        floorz: Fixed(0),
        ceilingz: Fixed(0),
        radius: Fixed(0),
        height: Fixed(0),
        momx: Fixed(0),
        momy: Fixed(0),
        momz: Fixed(0),
        validcount: 0,
        type_0: MT_PLAYER,
        info: InfoRef::NONE,
        tics: 0,
        state: StateRef::NONE,
        flags: 0,
        health: 0,
        movedir: 0,
        movecount: 0,
        target: MobjRef::NONE,
        reactiontime: 0,
        threshold: 0,
        player: PlayerRef::NONE,
        lastlook: 0,
        spawnpoint: mapthing_t {
            x: 0,
            y: 0,
            angle: 0,
            type_0: 0,
            options: 0,
        },
        tracer: MobjRef::NONE,
    }
}
/// A mobj to stand in for a missing target (position 0/0/0, no flags), like vanilla's static `dummy_mobj`.
#[allow(deprecated)]
pub fn P_SubstNullMobj(g: &mut Sim, mobj: MobjRef) -> MobjRef {
    if !g.world.thinkers.mobj_ptr(mobj).is_null() {
        return mobj;
    }
    if g.world
        .thinkers
        .mobj_ptr(g.world.thinkers.dummy_mobj)
        .is_null()
    {
        g.world.thinkers.dummy_mobj = P_NewMobj(g);
    }
    let d = g.world.thinkers.dummy_mobj;
    let dm = g.world.thinkers.mobj_mut(d);
    dm.x = Fixed(0);
    dm.y = Fixed(0);
    dm.z = Fixed(0);
    dm.flags = 0;
    d
}
pub fn P_SpawnMissile(g: &mut Sim, source: MobjRef, dest: MobjRef, type_0: mobjtype_t) -> MobjRef {
    let mut an: Angle;
    let mut dist: i32;
    let th: MobjRef = P_SpawnMobj(
        g,
        g.world.thinkers.mobj(source).x,
        g.world.thinkers.mobj(source).y,
        g.world.thinkers.mobj(source).z + 4 * 8 * FRACUNIT,
        type_0,
    );
    if g.world.thinkers.mobj(th).info.get(&g.info).seesound != 0 {
        S_StartSound(
            g,
            SoundOrigin::Mobj(th),
            g.world.thinkers.mobj(th).info.get(&g.info).seesound,
        );
    }
    g.world.thinkers.mobj_mut(th).target = source;
    an = R_PointToAngle2(
        g.world.thinkers.mobj(source).x,
        g.world.thinkers.mobj(source).y,
        g.world.thinkers.mobj(dest).x,
        g.world.thinkers.mobj(dest).y,
    );
    if g.world.thinkers.mobj(dest).flags & MF_SHADOW != 0 {
        an = an.wrapping_add(Angle(((P_Random(g) - P_Random(g)) << 20) as u32));
    }
    g.world.thinkers.mobj_mut(th).angle = an;
    g.world.thinkers.mobj_mut(th).momx =
        Fixed(g.world.thinkers.mobj(th).info.get(&g.info).speed) * an.cos();
    g.world.thinkers.mobj_mut(th).momy =
        Fixed(g.world.thinkers.mobj(th).info.get(&g.info).speed) * an.sin();
    dist = (P_AproxDistance(
        g.world.thinkers.mobj(dest).x - g.world.thinkers.mobj(source).x,
        g.world.thinkers.mobj(dest).y - g.world.thinkers.mobj(source).y,
    ))
    .0;
    dist /= g.world.thinkers.mobj(th).info.get(&g.info).speed;
    if dist < 1 {
        dist = 1;
    }
    g.world.thinkers.mobj_mut(th).momz =
        (g.world.thinkers.mobj(dest).z - g.world.thinkers.mobj(source).z) / dist;
    P_CheckMissileSpawn(g, th);
    th
}
pub fn P_SpawnPlayerMissile(g: &mut Sim, source: MobjRef, type_0: mobjtype_t) {
    let mut an: Angle;

    let mut aim: AimTarget;
    an = g.world.thinkers.mobj(source).angle;
    aim = P_AimLineAttack(g, source, an, Fixed(16) * Fixed(64).0 * FRACUNIT.0);
    if !g.world.thinkers.alive(aim.target) {
        an = an.wrapping_add(Angle((1 << 26) as u32));
        aim = P_AimLineAttack(g, source, an, Fixed(16) * Fixed(64).0 * FRACUNIT.0);
        if !g.world.thinkers.alive(aim.target) {
            an = an.wrapping_sub(Angle((2 << 26) as u32));
            aim = P_AimLineAttack(g, source, an, Fixed(16) * Fixed(64).0 * FRACUNIT.0);
        }
        if !g.world.thinkers.alive(aim.target) {
            an = g.world.thinkers.mobj(source).angle;
            aim.slope = Fixed(0);
        }
    }
    let slope = aim.slope;
    let x: Fixed = g.world.thinkers.mobj(source).x;
    let y: Fixed = g.world.thinkers.mobj(source).y;
    let z: Fixed = g.world.thinkers.mobj(source).z + 4 * 8 * FRACUNIT;
    let th: MobjRef = P_SpawnMobj(g, x, y, z, type_0);
    if g.world.thinkers.mobj(th).info.get(&g.info).seesound != 0 {
        S_StartSound(
            g,
            SoundOrigin::Mobj(th),
            g.world.thinkers.mobj(th).info.get(&g.info).seesound,
        );
    }
    g.world.thinkers.mobj_mut(th).target = source;
    g.world.thinkers.mobj_mut(th).angle = an;
    g.world.thinkers.mobj_mut(th).momx =
        Fixed(g.world.thinkers.mobj(th).info.get(&g.info).speed) * an.cos();
    g.world.thinkers.mobj_mut(th).momy =
        Fixed(g.world.thinkers.mobj(th).info.get(&g.info).speed) * an.sin();
    g.world.thinkers.mobj_mut(th).momz =
        Fixed(g.world.thinkers.mobj(th).info.get(&g.info).speed) * slope;
    P_CheckMissileSpawn(g, th);
}

pub struct PMobjState {
    pub itemrespawnque: [mapthing_t; 128],
    pub itemrespawntime: [i32; 128],
    pub iquehead: i32,
    pub iquetail: i32,
}
impl PMobjState {
    pub const fn new() -> Self {
        Self {
            itemrespawnque: [mapthing_t {
                x: 0,
                y: 0,
                angle: 0,
                type_0: 0,
                options: 0,
            }; 128],
            itemrespawntime: [0; 128],
            iquehead: 0,
            iquetail: 0,
        }
    }
}
