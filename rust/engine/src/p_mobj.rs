//! Map object spawning, removal, state changes and movement (C: p_mobj.c).
use crate::g_game::G_PlayerReborn;
use crate::hu_stuff::HU_Start;
use crate::i_system::I_Error;
use crate::m_random::P_Random;
use crate::p_map::{P_AimLineAttack, P_CheckPosition, P_SlideMove, P_TryMove};
use crate::p_maputl::{P_AproxDistance, P_SetThingPosition, P_UnsetThingPosition};
use crate::p_pspr::P_SetupPsprites;
use crate::types::MobjRef;
use crate::types::SubsectorRef;
use crate::types::*;

use crate::game::GameState;
use crate::p_tick::{P_AddThinker, P_NewMobj};
use crate::r_main::{R_PointInSubsector, R_PointToAngle2};
use crate::s_sound::{S_StartSound, S_StopSound, SoundOrigin};
use crate::st_stuff::ST_Start;
pub fn P_SetMobjState(g: &mut GameState, mobj: MobjRef, mut state: statenum_t) -> bool {
    let mut st: state_t;
    loop {
        if state == S_NULL as i32 as u32 {
            g.p_tick.mobj_mut(mobj).state = StateRef::NONE;
            P_RemoveMobj(g, mobj);
            return false;
        }
        st = g.info.states[(state) as usize];
        g.p_tick.mobj_mut(mobj).state = StateRef::from_index(state as i64);
        g.p_tick.mobj_mut(mobj).tics = st.tics;
        g.p_tick.mobj_mut(mobj).sprite = st.sprite;
        g.p_tick.mobj_mut(mobj).frame = st.frame;
        st.action.call_mobj(g, mobj);
        state = st.nextstate;
        if g.p_tick.mobj(mobj).tics != 0 {
            break;
        }
    }
    true
}
pub fn P_ExplodeMissile(g: &mut GameState, mo: MobjRef) {
    g.p_tick.mobj_mut(mo).momz = Fixed(0);
    g.p_tick.mobj_mut(mo).momy = g.p_tick.mobj(mo).momz;
    g.p_tick.mobj_mut(mo).momx = g.p_tick.mobj(mo).momy;
    {
        let __a1 = g.info.mobjinfo[g.p_tick.mobj(mo).type_0 as usize].deathstate as statenum_t;
        P_SetMobjState(g, mo, __a1);
    };
    g.p_tick.mobj_mut(mo).tics -= P_Random(g) & 3;
    if g.p_tick.mobj(mo).tics < 1 {
        g.p_tick.mobj_mut(mo).tics = 1;
    }
    g.p_tick.mobj_mut(mo).flags &= !(MF_MISSILE as i32);
    if g.p_tick.mobj(mo).info.get(&g.info).deathsound != 0 {
        S_StartSound(
            g,
            SoundOrigin::Mobj(mo),
            g.p_tick.mobj(mo).info.get(&g.info).deathsound,
        );
    }
}
pub fn P_XYMovement(g: &mut GameState, mo: MobjRef) {
    let mut ptryx: Fixed;
    let mut ptryy: Fixed;

    let mut xmove: Fixed;
    let mut ymove: Fixed;
    if g.p_tick.mobj(mo).momx == Fixed(0) && g.p_tick.mobj(mo).momy == Fixed(0) {
        if g.p_tick.mobj(mo).flags & MF_SKULLFLY as i32 != 0 {
            g.p_tick.mobj_mut(mo).flags &= !(MF_SKULLFLY as i32);
            g.p_tick.mobj_mut(mo).momz = Fixed(0);
            g.p_tick.mobj_mut(mo).momy = g.p_tick.mobj(mo).momz;
            g.p_tick.mobj_mut(mo).momx = g.p_tick.mobj(mo).momy;
            P_SetMobjState(
                g,
                mo,
                g.p_tick.mobj(mo).info.get(&g.info).spawnstate as statenum_t,
            );
        }
        return;
    }
    let player: PlayerRef = g.p_tick.mobj(mo).player;
    if g.p_tick.mobj(mo).momx > MAXMOVE {
        g.p_tick.mobj_mut(mo).momx = MAXMOVE;
    } else if g.p_tick.mobj(mo).momx < Fixed((-MAXMOVE).0) {
        g.p_tick.mobj_mut(mo).momx = Fixed((-MAXMOVE).0);
    }
    if g.p_tick.mobj(mo).momy > MAXMOVE {
        g.p_tick.mobj_mut(mo).momy = MAXMOVE;
    } else if g.p_tick.mobj(mo).momy < Fixed((-MAXMOVE).0) {
        g.p_tick.mobj_mut(mo).momy = Fixed((-MAXMOVE).0);
    }
    xmove = g.p_tick.mobj(mo).momx;
    ymove = g.p_tick.mobj(mo).momy;
    loop {
        if xmove > Fixed((MAXMOVE / 2).0) || ymove > Fixed((MAXMOVE / 2).0) {
            ptryx = g.p_tick.mobj(mo).x + xmove / 2;
            ptryy = g.p_tick.mobj(mo).y + ymove / 2;
            xmove >>= 1;
            ymove >>= 1;
        } else {
            ptryx = g.p_tick.mobj(mo).x + xmove;
            ptryy = g.p_tick.mobj(mo).y + ymove;
            ymove = Fixed(0);
            xmove = ymove;
        }
        if !P_TryMove(g, mo, ptryx, ptryy) {
            if !g.p_tick.mobj(mo).player.is_none() {
                P_SlideMove(g, mo);
            } else if g.p_tick.mobj(mo).flags & MF_MISSILE as i32 != 0 {
                if !g.p_map.ceilingline.is_none()
                    && !g.p_map.ceilingline.get(&g.p_setup).backsector.is_none()
                    && (g.p_map.ceilingline.get(&g.p_setup).backsector)
                        .get(&g.p_setup)
                        .ceilingpic as i32
                        == g.r_sky.skyflatnum
                {
                    P_RemoveMobj(g, mo);
                    return;
                }
                P_ExplodeMissile(g, mo);
            } else {
                g.p_tick.mobj_mut(mo).momy = Fixed(0);
                g.p_tick.mobj_mut(mo).momx = g.p_tick.mobj(mo).momy;
            }
        }
        if !(xmove != Fixed(0) || ymove != Fixed(0)) {
            break;
        }
    }
    if !player.is_none() && player.get(&g.g_game).cheats & CF_NOMOMENTUM as i32 != 0 {
        g.p_tick.mobj_mut(mo).momy = Fixed(0);
        g.p_tick.mobj_mut(mo).momx = g.p_tick.mobj(mo).momy;
        return;
    }
    if g.p_tick.mobj(mo).flags & (MF_MISSILE as i32 | MF_SKULLFLY as i32) != 0 {
        return;
    }
    if g.p_tick.mobj(mo).z > g.p_tick.mobj(mo).floorz {
        return;
    }
    if g.p_tick.mobj(mo).flags & MF_CORPSE as i32 != 0
        && (g.p_tick.mobj(mo).momx > FRACUNIT / 4
            || g.p_tick.mobj(mo).momx < -FRACUNIT / 4
            || g.p_tick.mobj(mo).momy > FRACUNIT / 4
            || g.p_tick.mobj(mo).momy < -FRACUNIT / 4)
        && g.p_tick.mobj(mo).floorz
            != ((g.p_tick.mobj(mo).subsector).get(&g.p_setup).sector)
                .get(&g.p_setup)
                .floorheight
    {
        return;
    }
    if g.p_tick.mobj(mo).momx > Fixed(-STOPSPEED)
        && g.p_tick.mobj(mo).momx < Fixed(STOPSPEED)
        && g.p_tick.mobj(mo).momy > Fixed(-STOPSPEED)
        && g.p_tick.mobj(mo).momy < Fixed(STOPSPEED)
        && (player.is_none()
            || player.get(&g.g_game).cmd.forwardmove as i32 == 0
                && player.get(&g.g_game).cmd.sidemove as i32 == 0)
    {
        if !player.is_none()
            && ((g.p_tick.mobj(player.get(&g.g_game).mo).state.index() - S_PLAY_RUN1 as i32 as i64)
                as u32)
                < 4_u32
        {
            P_SetMobjState(g, player.get(&g.g_game).mo, S_PLAY);
        }
        g.p_tick.mobj_mut(mo).momx = Fixed(0);
        g.p_tick.mobj_mut(mo).momy = Fixed(0);
    } else {
        g.p_tick.mobj_mut(mo).momx = g.p_tick.mobj(mo).momx * Fixed(FRICTION);
        g.p_tick.mobj_mut(mo).momy = g.p_tick.mobj(mo).momy * Fixed(FRICTION);
    };
}
pub fn P_ZMovement(g: &mut GameState, mo: MobjRef) {
    let dist: Fixed;
    let delta: Fixed;
    if !g.p_tick.mobj(mo).player.is_none() && g.p_tick.mobj(mo).z < g.p_tick.mobj(mo).floorz {
        (g.p_tick.mobj(mo).player).get_mut(&mut g.g_game).viewheight -=
            g.p_tick.mobj(mo).floorz - g.p_tick.mobj(mo).z;
        (g.p_tick.mobj(mo).player)
            .get_mut(&mut g.g_game)
            .deltaviewheight =
            Fixed((VIEWHEIGHT - (g.p_tick.mobj(mo).player).get(&g.g_game).viewheight) >> 3);
    }
    let momz = g.p_tick.mobj(mo).momz;
    g.p_tick.mobj_mut(mo).z += momz;
    if g.p_tick.mobj(mo).flags & MF_FLOAT as i32 != 0
        && !!g.p_tick.alive(g.p_tick.mobj(mo).target)
        && g.p_tick.mobj(mo).flags & MF_SKULLFLY as i32 == 0
        && g.p_tick.mobj(mo).flags & MF_INFLOAT as i32 == 0
    {
        dist = P_AproxDistance(
            g.p_tick.mobj(mo).x - g.p_tick.mobj(g.p_tick.mobj(mo).target).x,
            g.p_tick.mobj(mo).y - g.p_tick.mobj(g.p_tick.mobj(mo).target).y,
        );
        delta = g.p_tick.mobj(g.p_tick.mobj(mo).target).z + Fixed(g.p_tick.mobj(mo).height >> 1)
            - g.p_tick.mobj(mo).z;
        if delta < Fixed(0) && dist < -(delta * 3) {
            g.p_tick.mobj_mut(mo).z -= FLOATSPEED;
        } else if delta > Fixed(0) && dist < delta * 3 {
            g.p_tick.mobj_mut(mo).z += FLOATSPEED;
        }
    }
    if g.p_tick.mobj(mo).z <= g.p_tick.mobj(mo).floorz {
        let correct_lost_soul_bounce: i32 = (g.doomstat.gameversion >= exe_ultimate) as i32;
        if correct_lost_soul_bounce != 0 && g.p_tick.mobj(mo).flags & MF_SKULLFLY as i32 != 0 {
            g.p_tick.mobj_mut(mo).momz = -g.p_tick.mobj(mo).momz;
        }
        if g.p_tick.mobj(mo).momz < Fixed(0) {
            if !g.p_tick.mobj(mo).player.is_none() && g.p_tick.mobj(mo).momz < Fixed(-GRAVITY * 8) {
                (g.p_tick.mobj(mo).player)
                    .get_mut(&mut g.g_game)
                    .deltaviewheight = Fixed(g.p_tick.mobj(mo).momz >> 3);
                S_StartSound(g, SoundOrigin::Mobj(mo), sfx_oof as i32);
            }
            g.p_tick.mobj_mut(mo).momz = Fixed(0);
        }
        g.p_tick.mobj_mut(mo).z = g.p_tick.mobj(mo).floorz;
        if correct_lost_soul_bounce == 0 && g.p_tick.mobj(mo).flags & MF_SKULLFLY as i32 != 0 {
            g.p_tick.mobj_mut(mo).momz = -g.p_tick.mobj(mo).momz;
        }
        if g.p_tick.mobj(mo).flags & MF_MISSILE as i32 != 0
            && g.p_tick.mobj(mo).flags & MF_NOCLIP as i32 == 0
        {
            P_ExplodeMissile(g, mo);
            return;
        }
    } else if g.p_tick.mobj(mo).flags & MF_NOGRAVITY as i32 == 0 {
        if g.p_tick.mobj(mo).momz == Fixed(0) {
            g.p_tick.mobj_mut(mo).momz = Fixed(-GRAVITY * 2);
        } else {
            g.p_tick.mobj_mut(mo).momz -= Fixed(GRAVITY);
        }
    }
    if g.p_tick.mobj(mo).z + g.p_tick.mobj(mo).height > g.p_tick.mobj(mo).ceilingz {
        if g.p_tick.mobj(mo).momz > Fixed(0) {
            g.p_tick.mobj_mut(mo).momz = Fixed(0);
        }
        g.p_tick.mobj_mut(mo).z = g.p_tick.mobj(mo).ceilingz - g.p_tick.mobj(mo).height;
        if g.p_tick.mobj(mo).flags & MF_SKULLFLY as i32 != 0 {
            g.p_tick.mobj_mut(mo).momz = -g.p_tick.mobj(mo).momz;
        }
        if g.p_tick.mobj(mo).flags & MF_MISSILE as i32 != 0
            && g.p_tick.mobj(mo).flags & MF_NOCLIP as i32 == 0
        {
            P_ExplodeMissile(g, mo);
        }
    }
}
pub fn P_NightmareRespawn(g: &mut GameState, mobj: MobjRef) {
    let mut mo: MobjRef;

    let x: Fixed = Fixed((g.p_tick.mobj(mobj).spawnpoint.x as i32) << FRACBITS);
    let y: Fixed = Fixed((g.p_tick.mobj(mobj).spawnpoint.y as i32) << FRACBITS);
    if !P_CheckPosition(g, mobj, x, y) {
        return;
    }
    mo = P_SpawnMobj(
        g,
        g.p_tick.mobj(mobj).x,
        g.p_tick.mobj(mobj).y,
        ((g.p_tick.mobj(mobj).subsector).get(&g.p_setup).sector)
            .get(&g.p_setup)
            .floorheight,
        MT_TFOG,
    );
    S_StartSound(g, SoundOrigin::Mobj(mo), sfx_telept as i32);
    let ss: SubsectorRef = R_PointInSubsector(g, x, y);
    mo = P_SpawnMobj(
        g,
        x,
        y,
        (ss.get(&g.p_setup).sector).get(&g.p_setup).floorheight,
        MT_TFOG,
    );
    S_StartSound(g, SoundOrigin::Mobj(mo), sfx_telept as i32);
    let mthing: mapthing_t = g.p_tick.mobj(mobj).spawnpoint;
    let z: Fixed = if g.p_tick.mobj(mobj).info.get(&g.info).flags & MF_SPAWNCEILING as i32 != 0 {
        Fixed(ONCEILINGZ)
    } else {
        Fixed(ONFLOORZ)
    };
    mo = P_SpawnMobj(g, x, y, z, g.p_tick.mobj(mobj).type_0);
    g.p_tick.mobj_mut(mo).spawnpoint = g.p_tick.mobj(mobj).spawnpoint;
    g.p_tick.mobj_mut(mo).angle = ANG45 * ((mthing.angle as i32 / 45) as u32);
    if mthing.options as i32 & MTF_AMBUSH != 0 {
        g.p_tick.mobj_mut(mo).flags |= MF_AMBUSH as i32;
    }
    g.p_tick.mobj_mut(mo).reactiontime = 18;
    P_RemoveMobj(g, mobj);
}
pub fn P_MobjThinker(g: &mut GameState, mobj: MobjRef) {
    if g.p_tick.mobj(mobj).momx != Fixed(0)
        || g.p_tick.mobj(mobj).momy != Fixed(0)
        || g.p_tick.mobj(mobj).flags & MF_SKULLFLY as i32 != 0
    {
        P_XYMovement(g, mobj);
        if g.p_tick.mobj(mobj).thinker.removed != 0 {
            return;
        }
    }
    if g.p_tick.mobj(mobj).z != g.p_tick.mobj(mobj).floorz || g.p_tick.mobj(mobj).momz != Fixed(0) {
        P_ZMovement(g, mobj);
        if g.p_tick.mobj(mobj).thinker.removed != 0 {
            return;
        }
    }
    if g.p_tick.mobj(mobj).tics != -1 {
        g.p_tick.mobj_mut(mobj).tics -= 1;
        if g.p_tick.mobj(mobj).tics == 0
            && !P_SetMobjState(g, mobj, g.p_tick.mobj(mobj).state.get(&g.info).nextstate)
        {}
    } else {
        if g.p_tick.mobj(mobj).flags & MF_COUNTKILL as i32 == 0 {
            return;
        }
        if !g.g_game.respawnmonsters {
            return;
        }
        g.p_tick.mobj_mut(mobj).movecount += 1;
        if g.p_tick.mobj(mobj).movecount < 12 * TICRATE {
            return;
        }
        if g.p_tick.leveltime & 31 != 0 {
            return;
        }
        if P_Random(g) > 4 {
            return;
        }
        P_NightmareRespawn(g, mobj);
    }
}
pub fn P_SpawnMobj(g: &mut GameState, x: Fixed, y: Fixed, z: Fixed, type_0: mobjtype_t) -> MobjRef {
    let mobj: MobjRef = P_NewMobj(g, PU_LEVEL as i32);
    let info: mobjinfo_t = g.info.mobjinfo[(type_0) as usize];
    g.p_tick.mobj_mut(mobj).type_0 = type_0;
    g.p_tick.mobj_mut(mobj).info = InfoRef::from_index(type_0 as i64);
    g.p_tick.mobj_mut(mobj).x = x;
    g.p_tick.mobj_mut(mobj).y = y;
    g.p_tick.mobj_mut(mobj).radius = Fixed(info.radius.0);
    g.p_tick.mobj_mut(mobj).height = Fixed(info.height.0);
    g.p_tick.mobj_mut(mobj).flags = info.flags;
    g.p_tick.mobj_mut(mobj).health = info.spawnhealth;
    if g.g_game.gameskill != sk_nightmare {
        g.p_tick.mobj_mut(mobj).reactiontime = info.reactiontime;
    }
    g.p_tick.mobj_mut(mobj).lastlook = P_Random(g) % MAXPLAYERS;
    let st: state_t = g.info.states[(info.spawnstate) as usize];
    g.p_tick.mobj_mut(mobj).state = StateRef::from_index(info.spawnstate as i64);
    g.p_tick.mobj_mut(mobj).tics = st.tics;
    g.p_tick.mobj_mut(mobj).sprite = st.sprite;
    g.p_tick.mobj_mut(mobj).frame = st.frame;
    P_SetThingPosition(g, mobj);
    g.p_tick.mobj_mut(mobj).floorz = ((g.p_tick.mobj(mobj).subsector).get(&g.p_setup).sector)
        .get(&g.p_setup)
        .floorheight;
    g.p_tick.mobj_mut(mobj).ceilingz = ((g.p_tick.mobj(mobj).subsector).get(&g.p_setup).sector)
        .get(&g.p_setup)
        .ceilingheight;
    if z == Fixed(ONFLOORZ) {
        g.p_tick.mobj_mut(mobj).z = g.p_tick.mobj(mobj).floorz;
    } else if z == Fixed(ONCEILINGZ) {
        g.p_tick.mobj_mut(mobj).z =
            g.p_tick.mobj(mobj).ceilingz - Fixed(g.p_tick.mobj(mobj).info.get(&g.info).height.0);
    } else {
        g.p_tick.mobj_mut(mobj).z = z;
    }
    P_AddThinker(g, mobj);
    mobj
}
pub fn P_RemoveMobj(g: &mut GameState, mobj: MobjRef) {
    if g.p_tick.mobj(mobj).flags & MF_SPECIAL as i32 != 0
        && g.p_tick.mobj(mobj).flags & MF_DROPPED as i32 == 0
        && g.p_tick.mobj(mobj).type_0 != MT_INV as i32 as u32
        && g.p_tick.mobj(mobj).type_0 != MT_INS as i32 as u32
    {
        g.p_mobj.itemrespawnque[g.p_mobj.iquehead as usize] = g.p_tick.mobj(mobj).spawnpoint;
        g.p_mobj.itemrespawntime[g.p_mobj.iquehead as usize] = g.p_tick.leveltime;
        g.p_mobj.iquehead = (g.p_mobj.iquehead + 1) & (ITEMQUESIZE - 1);
        if g.p_mobj.iquehead == g.p_mobj.iquetail {
            g.p_mobj.iquetail = (g.p_mobj.iquetail + 1) & (ITEMQUESIZE - 1);
        }
    }
    P_UnsetThingPosition(g, mobj);
    S_StopSound(g, SoundOrigin::Mobj(mobj));
    g.p_tick.mobj_mut(mobj).thinker.removed = 1;
}
pub fn P_RespawnSpecials(g: &mut GameState) {
    let mut mo: MobjRef;

    let mut i: i32;
    if g.g_game.deathmatch != 2 {
        return;
    }
    if g.p_mobj.iquehead == g.p_mobj.iquetail {
        return;
    }
    if g.p_tick.leveltime - g.p_mobj.itemrespawntime[g.p_mobj.iquetail as usize] < 30 * TICRATE {
        return;
    }
    let mthing: mapthing_t = g.p_mobj.itemrespawnque[g.p_mobj.iquetail as usize];
    let x: Fixed = Fixed((mthing.x as i32) << FRACBITS);
    let y: Fixed = Fixed((mthing.y as i32) << FRACBITS);
    let ss: SubsectorRef = R_PointInSubsector(g, x, y);
    mo = P_SpawnMobj(
        g,
        x,
        y,
        (ss.get(&g.p_setup).sector).get(&g.p_setup).floorheight,
        MT_IFOG,
    );
    S_StartSound(g, SoundOrigin::Mobj(mo), sfx_itmbk as i32);
    i = 0;
    while i < NUMMOBJTYPES as i32 {
        if mthing.type_0 as i32 == g.info.mobjinfo[i as usize].doomednum {
            break;
        }
        i += 1;
    }
    let z: Fixed = if g.info.mobjinfo[i as usize].flags & MF_SPAWNCEILING as i32 != 0 {
        Fixed(ONCEILINGZ)
    } else {
        Fixed(ONFLOORZ)
    };
    mo = P_SpawnMobj(g, x, y, z, i as mobjtype_t);
    g.p_tick.mobj_mut(mo).spawnpoint = mthing;
    g.p_tick.mobj_mut(mo).angle = ANG45 * ((mthing.angle as i32 / 45) as u32);
    g.p_mobj.iquetail = (g.p_mobj.iquetail + 1) & (ITEMQUESIZE - 1);
}
pub fn P_SpawnPlayer(g: &mut GameState, mthing: mapthing_t) {
    let mut i: i32;
    if mthing.type_0 as i32 == 0 {
        return;
    }
    if !g.g_game.playeringame[(mthing.type_0 as i32 - 1) as usize] {
        return;
    }
    let p: PlayerRef = PlayerRef::from_index((mthing.type_0 as i32 - 1) as i64);
    if p.get(&g.g_game).playerstate == PST_REBORN {
        G_PlayerReborn(g, mthing.type_0 as i32 - 1);
    }
    let x: Fixed = Fixed((mthing.x as i32) << FRACBITS);
    let y: Fixed = Fixed((mthing.y as i32) << FRACBITS);
    let z: Fixed = Fixed(ONFLOORZ);
    let mobj: MobjRef = P_SpawnMobj(g, x, y, z, MT_PLAYER);
    if mthing.type_0 as i32 > 1 {
        g.p_tick.mobj_mut(mobj).flags |= (mthing.type_0 as i32 - 1) << MF_TRANSSHIFT as i32;
    }
    g.p_tick.mobj_mut(mobj).angle = ANG45 * ((mthing.angle as i32 / 45) as u32);
    g.p_tick.mobj_mut(mobj).player = p;
    g.p_tick.mobj_mut(mobj).health = p.get(&g.g_game).health;
    p.get_mut(&mut g.g_game).mo = mobj;
    p.get_mut(&mut g.g_game).playerstate = PST_LIVE;
    p.get_mut(&mut g.g_game).refire = 0;
    p.get_mut(&mut g.g_game).message = None;
    p.get_mut(&mut g.g_game).damagecount = 0;
    p.get_mut(&mut g.g_game).bonuscount = 0;
    p.get_mut(&mut g.g_game).extralight = 0;
    p.get_mut(&mut g.g_game).fixedcolormap = 0;
    p.get_mut(&mut g.g_game).viewheight = VIEWHEIGHT;
    P_SetupPsprites(g, p);
    if g.g_game.deathmatch != 0 {
        i = 0;
        while i < NUMCARDS as i32 {
            p.get_mut(&mut g.g_game).cards[i as usize] = true;
            i += 1;
        }
    }
    if mthing.type_0 as i32 - 1 == g.g_game.consoleplayer {
        ST_Start(g);
        HU_Start(g);
    }
}
pub fn P_SpawnMapThing(g: &mut GameState, mthing: mapthing_t) {
    let mut i: i32;

    if mthing.type_0 as i32 == 11 {
        if g.p_setup.deathmatch_n < 10 {
            g.p_setup.deathmatchstarts[g.p_setup.deathmatch_n] = mthing;
            g.p_setup.deathmatch_n += 1;
        }
        return;
    }
    if mthing.type_0 as i32 <= 0 {
        return;
    }
    if mthing.type_0 as i32 <= 4 {
        g.p_setup.playerstarts[(mthing.type_0 as i32 - 1) as usize] = mthing;
        if g.g_game.deathmatch == 0 {
            P_SpawnPlayer(g, mthing);
        }
        return;
    }
    if !g.g_game.netgame && mthing.options as i32 & 16 != 0 {
        return;
    }
    let bit: i32 = if g.g_game.gameskill == sk_baby {
        1
    } else if g.g_game.gameskill == sk_nightmare {
        4
    } else {
        1 << (g.g_game.gameskill as i32 - 1)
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
    if g.g_game.deathmatch != 0 && g.info.mobjinfo[i as usize].flags & MF_NOTDMATCH as i32 != 0 {
        return;
    }
    if g.d_main.nomonsters
        && (i == MT_SKULL as i32 || g.info.mobjinfo[i as usize].flags & MF_COUNTKILL as i32 != 0)
    {
        return;
    }
    let x: Fixed = Fixed((mthing.x as i32) << FRACBITS);
    let y: Fixed = Fixed((mthing.y as i32) << FRACBITS);
    let z: Fixed = if g.info.mobjinfo[i as usize].flags & MF_SPAWNCEILING as i32 != 0 {
        Fixed(ONCEILINGZ)
    } else {
        Fixed(ONFLOORZ)
    };
    let mobj: MobjRef = P_SpawnMobj(g, x, y, z, i as mobjtype_t);
    g.p_tick.mobj_mut(mobj).spawnpoint = mthing;
    if g.p_tick.mobj(mobj).tics > 0 {
        g.p_tick.mobj_mut(mobj).tics = 1 + P_Random(g) % g.p_tick.mobj(mobj).tics;
    }
    if g.p_tick.mobj(mobj).flags & MF_COUNTKILL as i32 != 0 {
        g.g_game.totalkills += 1;
    }
    if g.p_tick.mobj(mobj).flags & MF_COUNTITEM as i32 != 0 {
        g.g_game.totalitems += 1;
    }
    g.p_tick.mobj_mut(mobj).angle = ANG45 * ((mthing.angle as i32 / 45) as u32);
    if mthing.options as i32 & MTF_AMBUSH != 0 {
        g.p_tick.mobj_mut(mobj).flags |= MF_AMBUSH as i32;
    }
}
pub fn P_SpawnPuff(g: &mut GameState, x: Fixed, y: Fixed, mut z: Fixed) {
    z += Fixed((P_Random(g) - P_Random(g)) << 10);
    let th: MobjRef = P_SpawnMobj(g, x, y, z, MT_PUFF);
    g.p_tick.mobj_mut(th).momz = FRACUNIT;
    g.p_tick.mobj_mut(th).tics -= P_Random(g) & 3;
    if g.p_tick.mobj(th).tics < 1 {
        g.p_tick.mobj_mut(th).tics = 1;
    }
    if g.p_map.attackrange == MELEERANGE {
        P_SetMobjState(g, th, S_PUFF3);
    }
}
pub fn P_SpawnBlood(g: &mut GameState, x: Fixed, y: Fixed, mut z: Fixed, damage: i32) {
    z += Fixed((P_Random(g) - P_Random(g)) << 10);
    let th: MobjRef = P_SpawnMobj(g, x, y, z, MT_BLOOD);
    g.p_tick.mobj_mut(th).momz = FRACUNIT * 2;
    g.p_tick.mobj_mut(th).tics -= P_Random(g) & 3;
    if g.p_tick.mobj(th).tics < 1 {
        g.p_tick.mobj_mut(th).tics = 1;
    }
    if (9..=12).contains(&damage) {
        P_SetMobjState(g, th, S_BLOOD2);
    } else if damage < 9 {
        P_SetMobjState(g, th, S_BLOOD3);
    }
}
pub fn P_CheckMissileSpawn(g: &mut GameState, th: MobjRef) {
    g.p_tick.mobj_mut(th).tics -= P_Random(g) & 3;
    if g.p_tick.mobj(th).tics < 1 {
        g.p_tick.mobj_mut(th).tics = 1;
    }
    let (mx, my, mz) = (
        g.p_tick.mobj(th).momx,
        g.p_tick.mobj(th).momy,
        g.p_tick.mobj(th).momz,
    );
    g.p_tick.mobj_mut(th).x += mx.sar(1);
    g.p_tick.mobj_mut(th).y += my.sar(1);
    g.p_tick.mobj_mut(th).z += mz.sar(1);
    if !P_TryMove(g, th, g.p_tick.mobj(th).x, g.p_tick.mobj(th).y) {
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
pub fn P_SubstNullMobj(g: &mut GameState, mobj: MobjRef) -> MobjRef {
    if !g.p_tick.mobj_ptr(mobj).is_null() {
        return mobj;
    }
    if g.p_tick.mobj_ptr(g.p_tick.dummy_mobj).is_null() {
        g.p_tick.dummy_mobj = P_NewMobj(g, PU_LEVEL as i32);
    }
    let d = g.p_tick.dummy_mobj;
    let dm = g.p_tick.mobj_mut(d);
    dm.x = Fixed(0);
    dm.y = Fixed(0);
    dm.z = Fixed(0);
    dm.flags = 0;
    d
}
pub fn P_SpawnMissile(
    g: &mut GameState,
    source: MobjRef,
    dest: MobjRef,
    type_0: mobjtype_t,
) -> MobjRef {
    let mut an: Angle;
    let mut dist: i32;
    let th: MobjRef = P_SpawnMobj(
        g,
        g.p_tick.mobj(source).x,
        g.p_tick.mobj(source).y,
        g.p_tick.mobj(source).z + 4 * 8 * FRACUNIT,
        type_0,
    );
    if g.p_tick.mobj(th).info.get(&g.info).seesound != 0 {
        S_StartSound(
            g,
            SoundOrigin::Mobj(th),
            g.p_tick.mobj(th).info.get(&g.info).seesound,
        );
    }
    g.p_tick.mobj_mut(th).target = source;
    an = R_PointToAngle2(
        g,
        g.p_tick.mobj(source).x,
        g.p_tick.mobj(source).y,
        g.p_tick.mobj(dest).x,
        g.p_tick.mobj(dest).y,
    );
    if g.p_tick.mobj(dest).flags & MF_SHADOW as i32 != 0 {
        an = an.wrapping_add(Angle(((P_Random(g) - P_Random(g)) << 20) as u32));
    }
    g.p_tick.mobj_mut(th).angle = an;
    g.p_tick.mobj_mut(th).momx =
        Fixed(g.p_tick.mobj(th).info.get(&g.info).speed) * Fixed(an.cos(&g.tables));
    g.p_tick.mobj_mut(th).momy =
        Fixed(g.p_tick.mobj(th).info.get(&g.info).speed) * Fixed(an.sin(&g.tables));
    dist = (P_AproxDistance(
        g.p_tick.mobj(dest).x - g.p_tick.mobj(source).x,
        g.p_tick.mobj(dest).y - g.p_tick.mobj(source).y,
    ))
    .0;
    dist /= g.p_tick.mobj(th).info.get(&g.info).speed;
    if dist < 1 {
        dist = 1;
    }
    g.p_tick.mobj_mut(th).momz = (g.p_tick.mobj(dest).z - g.p_tick.mobj(source).z) / dist;
    P_CheckMissileSpawn(g, th);
    th
}
pub fn P_SpawnPlayerMissile(g: &mut GameState, source: MobjRef, type_0: mobjtype_t) {
    let mut an: Angle;

    let mut slope: Fixed;
    an = g.p_tick.mobj(source).angle;
    slope = P_AimLineAttack(g, source, an, Fixed(16) * Fixed(64).0 * FRACUNIT.0);
    if !g.p_tick.alive(g.p_map.linetarget) {
        an = an.wrapping_add(Angle((1 << 26) as u32));
        slope = P_AimLineAttack(g, source, an, Fixed(16) * Fixed(64).0 * FRACUNIT.0);
        if !g.p_tick.alive(g.p_map.linetarget) {
            an = an.wrapping_sub(Angle((2 << 26) as u32));
            slope = P_AimLineAttack(g, source, an, Fixed(16) * Fixed(64).0 * FRACUNIT.0);
        }
        if !g.p_tick.alive(g.p_map.linetarget) {
            an = g.p_tick.mobj(source).angle;
            slope = Fixed(0);
        }
    }
    let x: Fixed = g.p_tick.mobj(source).x;
    let y: Fixed = g.p_tick.mobj(source).y;
    let z: Fixed = g.p_tick.mobj(source).z + 4 * 8 * FRACUNIT;
    let th: MobjRef = P_SpawnMobj(g, x, y, z, type_0);
    if g.p_tick.mobj(th).info.get(&g.info).seesound != 0 {
        S_StartSound(
            g,
            SoundOrigin::Mobj(th),
            g.p_tick.mobj(th).info.get(&g.info).seesound,
        );
    }
    g.p_tick.mobj_mut(th).target = source;
    g.p_tick.mobj_mut(th).angle = an;
    g.p_tick.mobj_mut(th).momx =
        Fixed(g.p_tick.mobj(th).info.get(&g.info).speed) * Fixed(an.cos(&g.tables));
    g.p_tick.mobj_mut(th).momy =
        Fixed(g.p_tick.mobj(th).info.get(&g.info).speed) * Fixed(an.sin(&g.tables));
    g.p_tick.mobj_mut(th).momz = Fixed(g.p_tick.mobj(th).info.get(&g.info).speed) * slope;
    P_CheckMissileSpawn(g, th);
}

pub struct PMobjState {
    pub test: i32,
    pub itemrespawnque: [mapthing_t; 128],
    pub itemrespawntime: [i32; 128],
    pub iquehead: i32,
    pub iquetail: i32,
}
impl PMobjState {
    pub const fn new() -> Self {
        Self {
            test: 0,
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

impl Default for PMobjState {
    fn default() -> Self {
        Self::new()
    }
}
