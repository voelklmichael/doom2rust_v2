use crate::types::MobjRef;
use crate::types::*;
use crate::src::g_game::{G_PlayerReborn};
use crate::src::hu_stuff::{HU_Start};
use crate::src::i_system::{I_Error};
use crate::src::m_fixed::{FixedMul};
use crate::src::m_random::{P_Random};
use crate::src::p_map::{P_AimLineAttack, P_CheckPosition, P_SlideMove, P_TryMove};
use crate::src::p_maputl::{P_AproxDistance, P_SetThingPosition, P_UnsetThingPosition};
use crate::src::p_pspr::{P_SetupPsprites};
use crate::src::p_setup::{playerstarts};
use crate::src::p_tick::{P_AddThinker, P_NewMobj};
use crate::src::r_main::{R_PointInSubsector, R_PointToAngle2};
use crate::src::s_sound::{SoundOrigin, S_StartSound, S_StopSound};
use crate::src::st_stuff::{ST_Start};
use crate::src::game::{GameState};
#[no_mangle]
pub unsafe extern "C" fn P_SetMobjState(g: &mut GameState, mobj: MobjRef, mut state: statenum_t) -> boolean {
    let mut st: *mut state_t = ::core::ptr::null_mut::<state_t>();
    loop {
        if state as ::core::ffi::c_uint == S_NULL as ::core::ffi::c_int as ::core::ffi::c_uint {
            g.p_tick.mobj_mut(mobj).state = StateRef::of(&g.info, ::core::ptr::null_mut::<state_t>());
            P_RemoveMobj(g, mobj);
            return false_0 as boolean;
        }
        st = (&raw mut g.info.states as *mut state_t).offset(state as isize) as *mut state_t;
        g.p_tick.mobj_mut(mobj).state = StateRef::of(&g.info, st);
        g.p_tick.mobj_mut(mobj).tics = (*st).tics;
        g.p_tick.mobj_mut(mobj).sprite = (*st).sprite;
        g.p_tick.mobj_mut(mobj).frame = (*st).frame;
        (*st).action.call_mobj(g, mobj);
        state = (*st).nextstate;
        if !(g.p_tick.mobj(mobj).tics == 0) {
            break;
        }
    }
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_ExplodeMissile(g: &mut GameState, mo: MobjRef) {
    g.p_tick.mobj_mut(mo).momz = 0 as ::core::ffi::c_int as fixed_t;
    g.p_tick.mobj_mut(mo).momy = g.p_tick.mobj(mo).momz;
    g.p_tick.mobj_mut(mo).momx = g.p_tick.mobj(mo).momy;
    { let __a1 = g.info.mobjinfo[g.p_tick.mobj(mo).type_0 as usize].deathstate as statenum_t; P_SetMobjState(g, mo, __a1); };
    g.p_tick.mobj_mut(mo).tics -= P_Random(g) & 3 as ::core::ffi::c_int;
    if g.p_tick.mobj(mo).tics < 1 as ::core::ffi::c_int {
        g.p_tick.mobj_mut(mo).tics = 1 as ::core::ffi::c_int;
    }
    g.p_tick.mobj_mut(mo).flags &= !(MF_MISSILE as ::core::ffi::c_int);
    if (*g.p_tick.mobj(mo).info.ptr(&g.info)).deathsound != 0 {
        S_StartSound(g, SoundOrigin::Mobj(mo), (*g.p_tick.mobj(mo).info.ptr(&g.info)).deathsound);
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_XYMovement(g: &mut GameState, mo: MobjRef) {
    let mut ptryx: fixed_t = 0;
    let mut ptryy: fixed_t = 0;
    let mut player: PlayerRef = PlayerRef::NONE;
    let mut xmove: fixed_t = 0;
    let mut ymove: fixed_t = 0;
    if g.p_tick.mobj(mo).momx == 0 && g.p_tick.mobj(mo).momy == 0 {
        if g.p_tick.mobj(mo).flags & MF_SKULLFLY as ::core::ffi::c_int != 0 {
            g.p_tick.mobj_mut(mo).flags &= !(MF_SKULLFLY as ::core::ffi::c_int);
            g.p_tick.mobj_mut(mo).momz = 0 as ::core::ffi::c_int as fixed_t;
            g.p_tick.mobj_mut(mo).momy = g.p_tick.mobj(mo).momz;
            g.p_tick.mobj_mut(mo).momx = g.p_tick.mobj(mo).momy;
            P_SetMobjState(g, mo, (*g.p_tick.mobj(mo).info.ptr(&g.info)).spawnstate as statenum_t);
        }
        return;
    }
    player = g.p_tick.mobj(mo).player;
    if g.p_tick.mobj(mo).momx > MAXMOVE {
        g.p_tick.mobj_mut(mo).momx = MAXMOVE as fixed_t;
    } else if g.p_tick.mobj(mo).momx < -MAXMOVE {
        g.p_tick.mobj_mut(mo).momx = -MAXMOVE as fixed_t;
    }
    if g.p_tick.mobj(mo).momy > MAXMOVE {
        g.p_tick.mobj_mut(mo).momy = MAXMOVE as fixed_t;
    } else if g.p_tick.mobj(mo).momy < -MAXMOVE {
        g.p_tick.mobj_mut(mo).momy = -MAXMOVE as fixed_t;
    }
    xmove = g.p_tick.mobj(mo).momx;
    ymove = g.p_tick.mobj(mo).momy;
    loop {
        if xmove > MAXMOVE / 2 as ::core::ffi::c_int || ymove > MAXMOVE / 2 as ::core::ffi::c_int {
            ptryx = (g.p_tick.mobj(mo).x as ::core::ffi::c_int
                + xmove as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
                as fixed_t;
            ptryy = (g.p_tick.mobj(mo).y as ::core::ffi::c_int
                + ymove as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
                as fixed_t;
            xmove >>= 1 as ::core::ffi::c_int;
            ymove >>= 1 as ::core::ffi::c_int;
        } else {
            ptryx = g.p_tick.mobj(mo).x + xmove;
            ptryy = g.p_tick.mobj(mo).y + ymove;
            ymove = 0 as ::core::ffi::c_int as fixed_t;
            xmove = ymove;
        }
        if P_TryMove(g, mo, ptryx, ptryy) == 0 {
            if !g.p_tick.mobj(mo).player.is_none() {
                P_SlideMove(g, mo);
            } else if g.p_tick.mobj(mo).flags & MF_MISSILE as ::core::ffi::c_int != 0 {
                if !g.p_map.ceilingline.is_null()
                    && !(*g.p_map.ceilingline).backsector.ptr(&g.p_setup).is_null()
                    && (*(*g.p_map.ceilingline).backsector.ptr(&g.p_setup)).ceilingpic as ::core::ffi::c_int == g.r_sky.skyflatnum
                {
                    P_RemoveMobj(g, mo);
                    return;
                }
                P_ExplodeMissile(g, mo);
            } else {
                g.p_tick.mobj_mut(mo).momy = 0 as ::core::ffi::c_int as fixed_t;
                g.p_tick.mobj_mut(mo).momx = g.p_tick.mobj(mo).momy;
            }
        }
        if !(xmove != 0 || ymove != 0) {
            break;
        }
    }
    if !player.is_none() && player.get(&g.g_game).cheats & CF_NOMOMENTUM as ::core::ffi::c_int != 0 {
        g.p_tick.mobj_mut(mo).momy = 0 as ::core::ffi::c_int as fixed_t;
        g.p_tick.mobj_mut(mo).momx = g.p_tick.mobj(mo).momy;
        return;
    }
    if g.p_tick.mobj(mo).flags & (MF_MISSILE as ::core::ffi::c_int | MF_SKULLFLY as ::core::ffi::c_int) != 0 {
        return;
    }
    if g.p_tick.mobj(mo).z > g.p_tick.mobj(mo).floorz {
        return;
    }
    if g.p_tick.mobj(mo).flags & MF_CORPSE as ::core::ffi::c_int != 0 {
        if g.p_tick.mobj(mo).momx > FRACUNIT / 4 as ::core::ffi::c_int
            || g.p_tick.mobj(mo).momx < -FRACUNIT / 4 as ::core::ffi::c_int
            || g.p_tick.mobj(mo).momy > FRACUNIT / 4 as ::core::ffi::c_int
            || g.p_tick.mobj(mo).momy < -FRACUNIT / 4 as ::core::ffi::c_int
        {
            if g.p_tick.mobj(mo).floorz != (*(*g.p_tick.mobj(mo).subsector.ptr(&g.p_setup)).sector.ptr(&g.p_setup)).floorheight {
                return;
            }
        }
    }
    if g.p_tick.mobj(mo).momx > -STOPSPEED
        && g.p_tick.mobj(mo).momx < STOPSPEED
        && g.p_tick.mobj(mo).momy > -STOPSPEED
        && g.p_tick.mobj(mo).momy < STOPSPEED
        && (player.is_none()
            || player.get(&g.g_game).cmd.forwardmove as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                && player.get(&g.g_game).cmd.sidemove as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
    {
        if !player.is_none()
            && ((g.p_tick.mobj(player.get(&g.g_game).mo)
                .state
                .index()
                as ::core::ffi::c_long
                - S_PLAY_RUN1 as ::core::ffi::c_int as ::core::ffi::c_long)
                as ::core::ffi::c_uint)
                < 4 as ::core::ffi::c_uint
        {
            P_SetMobjState(g, player.get(&g.g_game).mo, S_PLAY);
        }
        g.p_tick.mobj_mut(mo).momx = 0 as ::core::ffi::c_int as fixed_t;
        g.p_tick.mobj_mut(mo).momy = 0 as ::core::ffi::c_int as fixed_t;
    } else {
        g.p_tick.mobj_mut(mo).momx = FixedMul(g.p_tick.mobj(mo).momx, FRICTION);
        g.p_tick.mobj_mut(mo).momy = FixedMul(g.p_tick.mobj(mo).momy, FRICTION);
    };
}
#[no_mangle]
pub unsafe extern "C" fn P_ZMovement(g: &mut GameState, mo: MobjRef) {
    let mut dist: fixed_t = 0;
    let mut delta: fixed_t = 0;
    if !g.p_tick.mobj(mo).player.is_none() && g.p_tick.mobj(mo).z < g.p_tick.mobj(mo).floorz {
        (g.p_tick.mobj(mo).player).get_mut(&mut g.g_game).viewheight -= g.p_tick.mobj(mo).floorz - g.p_tick.mobj(mo).z;
        (g.p_tick.mobj(mo).player).get_mut(&mut g.g_game).deltaviewheight =
            VIEWHEIGHT - (g.p_tick.mobj(mo).player).get(&g.g_game).viewheight >> 3 as ::core::ffi::c_int;
    }
    g.p_tick.mobj_mut(mo).z += g.p_tick.mobj(mo).momz;
    if g.p_tick.mobj(mo).flags & MF_FLOAT as ::core::ffi::c_int != 0 && !!g.p_tick.alive(g.p_tick.mobj(mo).target) {
        if g.p_tick.mobj(mo).flags & MF_SKULLFLY as ::core::ffi::c_int == 0
            && g.p_tick.mobj(mo).flags & MF_INFLOAT as ::core::ffi::c_int == 0
        {
            dist = P_AproxDistance(g.p_tick.mobj(mo).x - g.p_tick.mobj(g.p_tick.mobj(mo).target).x, g.p_tick.mobj(mo).y - g.p_tick.mobj(g.p_tick.mobj(mo).target).y);
            delta = g.p_tick.mobj(g.p_tick.mobj(mo).target).z + (g.p_tick.mobj(mo).height >> 1 as ::core::ffi::c_int) - g.p_tick.mobj(mo).z;
            if delta < 0 as ::core::ffi::c_int
                && dist < -(delta as ::core::ffi::c_int * 3 as ::core::ffi::c_int)
            {
                g.p_tick.mobj_mut(mo).z -= FLOATSPEED;
            } else if delta > 0 as ::core::ffi::c_int
                && dist < delta as ::core::ffi::c_int * 3 as ::core::ffi::c_int
            {
                g.p_tick.mobj_mut(mo).z += FLOATSPEED;
            }
        }
    }
    if g.p_tick.mobj(mo).z <= g.p_tick.mobj(mo).floorz {
        let mut correct_lost_soul_bounce: ::core::ffi::c_int = (g.doomstat.gameversion as ::core::ffi::c_uint
            >= exe_ultimate as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int;
        if correct_lost_soul_bounce != 0 && g.p_tick.mobj(mo).flags & MF_SKULLFLY as ::core::ffi::c_int != 0 {
            g.p_tick.mobj_mut(mo).momz = -g.p_tick.mobj(mo).momz;
        }
        if g.p_tick.mobj(mo).momz < 0 as ::core::ffi::c_int {
            if !g.p_tick.mobj(mo).player.is_none() && g.p_tick.mobj(mo).momz < -GRAVITY * 8 as ::core::ffi::c_int {
                (g.p_tick.mobj(mo).player).get_mut(&mut g.g_game).deltaviewheight = g.p_tick.mobj(mo).momz >> 3 as ::core::ffi::c_int;
                S_StartSound(g, SoundOrigin::Mobj(mo),
                    sfx_oof as ::core::ffi::c_int,
                );
            }
            g.p_tick.mobj_mut(mo).momz = 0 as ::core::ffi::c_int as fixed_t;
        }
        g.p_tick.mobj_mut(mo).z = g.p_tick.mobj(mo).floorz;
        if correct_lost_soul_bounce == 0 && g.p_tick.mobj(mo).flags & MF_SKULLFLY as ::core::ffi::c_int != 0 {
            g.p_tick.mobj_mut(mo).momz = -g.p_tick.mobj(mo).momz;
        }
        if g.p_tick.mobj(mo).flags & MF_MISSILE as ::core::ffi::c_int != 0
            && g.p_tick.mobj(mo).flags & MF_NOCLIP as ::core::ffi::c_int == 0
        {
            P_ExplodeMissile(g, mo);
            return;
        }
    } else if g.p_tick.mobj(mo).flags & MF_NOGRAVITY as ::core::ffi::c_int == 0 {
        if g.p_tick.mobj(mo).momz == 0 as ::core::ffi::c_int {
            g.p_tick.mobj_mut(mo).momz = (-GRAVITY * 2 as ::core::ffi::c_int) as fixed_t;
        } else {
            g.p_tick.mobj_mut(mo).momz -= GRAVITY;
        }
    }
    if g.p_tick.mobj(mo).z + g.p_tick.mobj(mo).height > g.p_tick.mobj(mo).ceilingz {
        if g.p_tick.mobj(mo).momz > 0 as ::core::ffi::c_int {
            g.p_tick.mobj_mut(mo).momz = 0 as ::core::ffi::c_int as fixed_t;
        }
        g.p_tick.mobj_mut(mo).z = g.p_tick.mobj(mo).ceilingz - g.p_tick.mobj(mo).height;
        if g.p_tick.mobj(mo).flags & MF_SKULLFLY as ::core::ffi::c_int != 0 {
            g.p_tick.mobj_mut(mo).momz = -g.p_tick.mobj(mo).momz;
        }
        if g.p_tick.mobj(mo).flags & MF_MISSILE as ::core::ffi::c_int != 0
            && g.p_tick.mobj(mo).flags & MF_NOCLIP as ::core::ffi::c_int == 0
        {
            P_ExplodeMissile(g, mo);
            return;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_NightmareRespawn(g: &mut GameState, mobj: MobjRef) {
    let mut x: fixed_t = 0;
    let mut y: fixed_t = 0;
    let mut z: fixed_t = 0;
    let mut ss: *mut subsector_t = ::core::ptr::null_mut::<subsector_t>();
    let mut mo: MobjRef = MobjRef::NONE;
    let mut mthing: *mut mapthing_t = ::core::ptr::null_mut::<mapthing_t>();
    x = ((g.p_tick.mobj(mobj).spawnpoint.x as ::core::ffi::c_int) << FRACBITS) as fixed_t;
    y = ((g.p_tick.mobj(mobj).spawnpoint.y as ::core::ffi::c_int) << FRACBITS) as fixed_t;
    if P_CheckPosition(g, mobj, x, y) == 0 {
        return;
    }
    mo = P_SpawnMobj(g, 
        g.p_tick.mobj(mobj).x,
        g.p_tick.mobj(mobj).y,
        (*(*g.p_tick.mobj(mobj).subsector.ptr(&g.p_setup)).sector.ptr(&g.p_setup)).floorheight,
        MT_TFOG,
    );
    S_StartSound(g, SoundOrigin::Mobj(mo),
        sfx_telept as ::core::ffi::c_int,
    );
    ss = R_PointInSubsector(g, x, y);
    mo = P_SpawnMobj(g, x, y, (*(*ss).sector.ptr(&g.p_setup)).floorheight, MT_TFOG);
    S_StartSound(g, SoundOrigin::Mobj(mo),
        sfx_telept as ::core::ffi::c_int,
    );
    mthing = &raw mut g.p_tick.mobj_mut(mobj).spawnpoint;
    if (*g.p_tick.mobj(mobj).info.ptr(&g.info)).flags & MF_SPAWNCEILING as ::core::ffi::c_int != 0 {
        z = ONCEILINGZ as fixed_t;
    } else {
        z = ONFLOORZ as fixed_t;
    }
    mo = P_SpawnMobj(g, x, y, z, g.p_tick.mobj(mobj).type_0);
    g.p_tick.mobj_mut(mo).spawnpoint = g.p_tick.mobj(mobj).spawnpoint;
    g.p_tick.mobj_mut(mo).angle =
        (ANG45 * ((*mthing).angle as ::core::ffi::c_int / 45 as ::core::ffi::c_int)) as angle_t;
    if (*mthing).options as ::core::ffi::c_int & MTF_AMBUSH != 0 {
        g.p_tick.mobj_mut(mo).flags |= MF_AMBUSH as ::core::ffi::c_int;
    }
    g.p_tick.mobj_mut(mo).reactiontime = 18 as ::core::ffi::c_int;
    P_RemoveMobj(g, mobj);
}
#[no_mangle]
pub unsafe extern "C" fn P_MobjThinker(g: &mut GameState, mobj: MobjRef) {
    if g.p_tick.mobj(mobj).momx != 0
        || g.p_tick.mobj(mobj).momy != 0
        || g.p_tick.mobj(mobj).flags & MF_SKULLFLY as ::core::ffi::c_int != 0
    {
        P_XYMovement(g, mobj);
        if g.p_tick.mobj(mobj).thinker.removed != 0 {
            return;
        }
    }
    if g.p_tick.mobj(mobj).z != g.p_tick.mobj(mobj).floorz || g.p_tick.mobj(mobj).momz != 0 {
        P_ZMovement(g, mobj);
        if g.p_tick.mobj(mobj).thinker.removed != 0 {
            return;
        }
    }
    if g.p_tick.mobj(mobj).tics != -(1 as ::core::ffi::c_int) {
        g.p_tick.mobj_mut(mobj).tics -= 1;
        if g.p_tick.mobj(mobj).tics == 0 {
            if P_SetMobjState(g, mobj, (*g.p_tick.mobj(mobj).state.ptr(&g.info)).nextstate) == 0 {
                return;
            }
        }
    } else {
        if g.p_tick.mobj(mobj).flags & MF_COUNTKILL as ::core::ffi::c_int == 0 {
            return;
        }
        if g.g_game.respawnmonsters == 0 {
            return;
        }
        g.p_tick.mobj_mut(mobj).movecount += 1;
        if g.p_tick.mobj(mobj).movecount < 12 as ::core::ffi::c_int * TICRATE {
            return;
        }
        if g.p_tick.leveltime & 31 as ::core::ffi::c_int != 0 {
            return;
        }
        if P_Random(g) > 4 as ::core::ffi::c_int {
            return;
        }
        P_NightmareRespawn(g, mobj);
    };
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnMobj(g: &mut GameState, 
    mut x: fixed_t,
    mut y: fixed_t,
    mut z: fixed_t,
    mut type_0: mobjtype_t,
) -> MobjRef {
    let mut mobj: MobjRef = MobjRef::NONE;
    let mut st: *mut state_t = ::core::ptr::null_mut::<state_t>();
    let mut info: *mut mobjinfo_t = ::core::ptr::null_mut::<mobjinfo_t>();
    mobj = MobjRef::of(P_NewMobj(g, PU_LEVEL as ::core::ffi::c_int));
    info = (&raw mut g.info.mobjinfo as *mut mobjinfo_t).offset(type_0 as isize) as *mut mobjinfo_t;
    g.p_tick.mobj_mut(mobj).type_0 = type_0;
    g.p_tick.mobj_mut(mobj).info = InfoRef::of(&g.info, info);
    g.p_tick.mobj_mut(mobj).x = x;
    g.p_tick.mobj_mut(mobj).y = y;
    g.p_tick.mobj_mut(mobj).radius = (*info).radius as fixed_t;
    g.p_tick.mobj_mut(mobj).height = (*info).height as fixed_t;
    g.p_tick.mobj_mut(mobj).flags = (*info).flags;
    g.p_tick.mobj_mut(mobj).health = (*info).spawnhealth;
    if g.g_game.gameskill as ::core::ffi::c_int != sk_nightmare as ::core::ffi::c_int {
        g.p_tick.mobj_mut(mobj).reactiontime = (*info).reactiontime;
    }
    g.p_tick.mobj_mut(mobj).lastlook = P_Random(g) % MAXPLAYERS;
    st = (&raw mut g.info.states as *mut state_t).offset((*info).spawnstate as isize) as *mut state_t;
    g.p_tick.mobj_mut(mobj).state = StateRef::of(&g.info, st);
    g.p_tick.mobj_mut(mobj).tics = (*st).tics;
    g.p_tick.mobj_mut(mobj).sprite = (*st).sprite;
    g.p_tick.mobj_mut(mobj).frame = (*st).frame;
    P_SetThingPosition(g, mobj);
    g.p_tick.mobj_mut(mobj).floorz = (*(*g.p_tick.mobj(mobj).subsector.ptr(&g.p_setup)).sector.ptr(&g.p_setup)).floorheight;
    g.p_tick.mobj_mut(mobj).ceilingz = (*(*g.p_tick.mobj(mobj).subsector.ptr(&g.p_setup)).sector.ptr(&g.p_setup)).ceilingheight;
    if z == ONFLOORZ {
        g.p_tick.mobj_mut(mobj).z = g.p_tick.mobj(mobj).floorz;
    } else if z == ONCEILINGZ {
        g.p_tick.mobj_mut(mobj).z = (g.p_tick.mobj(mobj).ceilingz as ::core::ffi::c_int - (*g.p_tick.mobj(mobj).info.ptr(&g.info)).height) as fixed_t;
    } else {
        g.p_tick.mobj_mut(mobj).z = z;
    }
    { let __th = &raw mut g.p_tick.mobj_mut(mobj).thinker; P_AddThinker(g, __th); }
    return mobj;
}
#[no_mangle]
pub unsafe extern "C" fn P_RemoveMobj(g: &mut GameState, mobj: MobjRef) {
    if g.p_tick.mobj(mobj).flags & MF_SPECIAL as ::core::ffi::c_int != 0
        && g.p_tick.mobj(mobj).flags & MF_DROPPED as ::core::ffi::c_int == 0
        && g.p_tick.mobj(mobj).type_0 as ::core::ffi::c_uint
            != MT_INV as ::core::ffi::c_int as ::core::ffi::c_uint
        && g.p_tick.mobj(mobj).type_0 as ::core::ffi::c_uint
            != MT_INS as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        g.p_mobj.itemrespawnque[g.p_mobj.iquehead as usize] = g.p_tick.mobj(mobj).spawnpoint;
        g.p_mobj.itemrespawntime[g.p_mobj.iquehead as usize] = g.p_tick.leveltime;
        g.p_mobj.iquehead = g.p_mobj.iquehead + 1 as ::core::ffi::c_int & ITEMQUESIZE - 1 as ::core::ffi::c_int;
        if g.p_mobj.iquehead == g.p_mobj.iquetail {
            g.p_mobj.iquetail = g.p_mobj.iquetail + 1 as ::core::ffi::c_int & ITEMQUESIZE - 1 as ::core::ffi::c_int;
        }
    }
    P_UnsetThingPosition(g, mobj);
    S_StopSound(g, SoundOrigin::Mobj(mobj));
    g.p_tick.mobj_mut(mobj).thinker.removed = 1;
}
#[no_mangle]
pub unsafe extern "C" fn P_RespawnSpecials(g: &mut GameState) {
    let mut x: fixed_t = 0;
    let mut y: fixed_t = 0;
    let mut z: fixed_t = 0;
    let mut ss: *mut subsector_t = ::core::ptr::null_mut::<subsector_t>();
    let mut mo: MobjRef = MobjRef::NONE;
    let mut mthing: *mut mapthing_t = ::core::ptr::null_mut::<mapthing_t>();
    let mut i: ::core::ffi::c_int = 0;
    if g.g_game.deathmatch != 2 as ::core::ffi::c_int {
        return;
    }
    if g.p_mobj.iquehead == g.p_mobj.iquetail {
        return;
    }
    if g.p_tick.leveltime - g.p_mobj.itemrespawntime[g.p_mobj.iquetail as usize] < 30 as ::core::ffi::c_int * TICRATE {
        return;
    }
    mthing =
        (&raw mut g.p_mobj.itemrespawnque as *mut mapthing_t).offset(g.p_mobj.iquetail as isize) as *mut mapthing_t;
    x = (((*mthing).x as ::core::ffi::c_int) << FRACBITS) as fixed_t;
    y = (((*mthing).y as ::core::ffi::c_int) << FRACBITS) as fixed_t;
    ss = R_PointInSubsector(g, x, y);
    mo = P_SpawnMobj(g, x, y, (*(*ss).sector.ptr(&g.p_setup)).floorheight, MT_IFOG);
    S_StartSound(g, SoundOrigin::Mobj(mo),
        sfx_itmbk as ::core::ffi::c_int,
    );
    i = 0 as ::core::ffi::c_int;
    while i < NUMMOBJTYPES as ::core::ffi::c_int {
        if (*mthing).type_0 as ::core::ffi::c_int == g.info.mobjinfo[i as usize].doomednum {
            break;
        }
        i += 1;
    }
    if g.info.mobjinfo[i as usize].flags & MF_SPAWNCEILING as ::core::ffi::c_int != 0 {
        z = ONCEILINGZ as fixed_t;
    } else {
        z = ONFLOORZ as fixed_t;
    }
    mo = P_SpawnMobj(g, x, y, z, i as mobjtype_t);
    g.p_tick.mobj_mut(mo).spawnpoint = *mthing;
    g.p_tick.mobj_mut(mo).angle =
        (ANG45 * ((*mthing).angle as ::core::ffi::c_int / 45 as ::core::ffi::c_int)) as angle_t;
    g.p_mobj.iquetail = g.p_mobj.iquetail + 1 as ::core::ffi::c_int & ITEMQUESIZE - 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnPlayer(g: &mut GameState, mut mthing: *mut mapthing_t) {
    let mut p: PlayerRef = PlayerRef::NONE;
    let mut x: fixed_t = 0;
    let mut y: fixed_t = 0;
    let mut z: fixed_t = 0;
    let mut mobj: MobjRef = MobjRef::NONE;
    let mut i: ::core::ffi::c_int = 0;
    if (*mthing).type_0 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        return;
    }
    if g.g_game.playeringame[((*mthing).type_0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize]
        == 0
    {
        return;
    }
    p = PlayerRef::from_index(((*mthing).type_0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as i64);
    if p.get(&g.g_game).playerstate as ::core::ffi::c_uint
        == PST_REBORN as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        G_PlayerReborn(g, (*mthing).type_0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int);
    }
    x = (((*mthing).x as ::core::ffi::c_int) << FRACBITS) as fixed_t;
    y = (((*mthing).y as ::core::ffi::c_int) << FRACBITS) as fixed_t;
    z = ONFLOORZ as fixed_t;
    mobj = P_SpawnMobj(g, x, y, z, MT_PLAYER);
    if (*mthing).type_0 as ::core::ffi::c_int > 1 as ::core::ffi::c_int {
        g.p_tick.mobj_mut(mobj).flags |= ((*mthing).type_0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
            << MF_TRANSSHIFT as ::core::ffi::c_int;
    }
    g.p_tick.mobj_mut(mobj).angle =
        (ANG45 * ((*mthing).angle as ::core::ffi::c_int / 45 as ::core::ffi::c_int)) as angle_t;
    g.p_tick.mobj_mut(mobj).player = p;
    g.p_tick.mobj_mut(mobj).health = p.get(&g.g_game).health;
    p.get_mut(&mut g.g_game).mo = mobj;
    p.get_mut(&mut g.g_game).playerstate = PST_LIVE;
    p.get_mut(&mut g.g_game).refire = 0 as ::core::ffi::c_int;
    p.get_mut(&mut g.g_game).message = None;
    p.get_mut(&mut g.g_game).damagecount = 0 as ::core::ffi::c_int;
    p.get_mut(&mut g.g_game).bonuscount = 0 as ::core::ffi::c_int;
    p.get_mut(&mut g.g_game).extralight = 0 as ::core::ffi::c_int;
    p.get_mut(&mut g.g_game).fixedcolormap = 0 as ::core::ffi::c_int;
    p.get_mut(&mut g.g_game).viewheight = VIEWHEIGHT as fixed_t;
    P_SetupPsprites(g, p);
    if g.g_game.deathmatch != 0 {
        i = 0 as ::core::ffi::c_int;
        while i < NUMCARDS as ::core::ffi::c_int {
            p.get_mut(&mut g.g_game).cards[i as usize] = true_0 as boolean;
            i += 1;
        }
    }
    if (*mthing).type_0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int == g.g_game.consoleplayer {
        ST_Start(g);
        HU_Start(g);
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnMapThing(g: &mut GameState, mut mthing: *mut mapthing_t) {
    let mut i: ::core::ffi::c_int = 0;
    let mut bit: ::core::ffi::c_int = 0;
    let mut mobj: MobjRef = MobjRef::NONE;
    let mut x: fixed_t = 0;
    let mut y: fixed_t = 0;
    let mut z: fixed_t = 0;
    if (*mthing).type_0 as ::core::ffi::c_int == 11 as ::core::ffi::c_int {
        if g.p_setup.deathmatch_p
            < (&raw mut g.p_setup.deathmatchstarts as *mut mapthing_t)
                .offset(10 as ::core::ffi::c_int as isize) as *mut mapthing_t
        {
            ::core::ptr::copy_nonoverlapping((mthing as *const ::core::ffi::c_void) as *const u8, (g.p_setup.deathmatch_p as *mut ::core::ffi::c_void) as *mut u8, (::core::mem::size_of::<mapthing_t>() as size_t) as usize);
            g.p_setup.deathmatch_p = g.p_setup.deathmatch_p.offset(1);
        }
        return;
    }
    if (*mthing).type_0 as ::core::ffi::c_int <= 0 as ::core::ffi::c_int {
        return;
    }
    if (*mthing).type_0 as ::core::ffi::c_int <= 4 as ::core::ffi::c_int {
        playerstarts[((*mthing).type_0 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as usize] =
            *mthing;
        if g.g_game.deathmatch == 0 {
            P_SpawnPlayer(g, mthing);
        }
        return;
    }
    if g.g_game.netgame == 0 && (*mthing).options as ::core::ffi::c_int & 16 as ::core::ffi::c_int != 0 {
        return;
    }
    if g.g_game.gameskill as ::core::ffi::c_int == sk_baby as ::core::ffi::c_int {
        bit = 1 as ::core::ffi::c_int;
    } else if g.g_game.gameskill as ::core::ffi::c_int == sk_nightmare as ::core::ffi::c_int {
        bit = 4 as ::core::ffi::c_int;
    } else {
        bit =
            (1 as ::core::ffi::c_int) << g.g_game.gameskill as ::core::ffi::c_int - 1 as ::core::ffi::c_int;
    }
    if (*mthing).options as ::core::ffi::c_int & bit == 0 {
        return;
    }
    i = 0 as ::core::ffi::c_int;
    while i < NUMMOBJTYPES as ::core::ffi::c_int {
        if (*mthing).type_0 as ::core::ffi::c_int == g.info.mobjinfo[i as usize].doomednum {
            break;
        }
        i += 1;
    }
    if i == NUMMOBJTYPES as ::core::ffi::c_int {
        I_Error(g, &::std::format!("P_SpawnMapThing: Unknown type {} at ({}, {})", (*mthing).type_0 as ::core::ffi::c_int, (*mthing).x as ::core::ffi::c_int, (*mthing).y as ::core::ffi::c_int));
    }
    if g.g_game.deathmatch != 0 && g.info.mobjinfo[i as usize].flags & MF_NOTDMATCH as ::core::ffi::c_int != 0 {
        return;
    }
    if g.d_main.nomonsters != 0
        && (i == MT_SKULL as ::core::ffi::c_int
            || g.info.mobjinfo[i as usize].flags & MF_COUNTKILL as ::core::ffi::c_int != 0)
    {
        return;
    }
    x = (((*mthing).x as ::core::ffi::c_int) << FRACBITS) as fixed_t;
    y = (((*mthing).y as ::core::ffi::c_int) << FRACBITS) as fixed_t;
    if g.info.mobjinfo[i as usize].flags & MF_SPAWNCEILING as ::core::ffi::c_int != 0 {
        z = ONCEILINGZ as fixed_t;
    } else {
        z = ONFLOORZ as fixed_t;
    }
    mobj = P_SpawnMobj(g, x, y, z, i as mobjtype_t);
    g.p_tick.mobj_mut(mobj).spawnpoint = *mthing;
    if g.p_tick.mobj(mobj).tics > 0 as ::core::ffi::c_int {
        g.p_tick.mobj_mut(mobj).tics = 1 as ::core::ffi::c_int + P_Random(g) % g.p_tick.mobj(mobj).tics;
    }
    if g.p_tick.mobj(mobj).flags & MF_COUNTKILL as ::core::ffi::c_int != 0 {
        g.g_game.totalkills += 1;
    }
    if g.p_tick.mobj(mobj).flags & MF_COUNTITEM as ::core::ffi::c_int != 0 {
        g.g_game.totalitems += 1;
    }
    g.p_tick.mobj_mut(mobj).angle =
        (ANG45 * ((*mthing).angle as ::core::ffi::c_int / 45 as ::core::ffi::c_int)) as angle_t;
    if (*mthing).options as ::core::ffi::c_int & MTF_AMBUSH != 0 {
        g.p_tick.mobj_mut(mobj).flags |= MF_AMBUSH as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnPuff(g: &mut GameState, mut x: fixed_t, mut y: fixed_t, mut z: fixed_t) {
    let mut th: MobjRef = MobjRef::NONE;
    z += P_Random(g) - P_Random(g) << 10 as ::core::ffi::c_int;
    th = P_SpawnMobj(g, x, y, z, MT_PUFF);
    g.p_tick.mobj_mut(th).momz = FRACUNIT as fixed_t;
    g.p_tick.mobj_mut(th).tics -= P_Random(g) & 3 as ::core::ffi::c_int;
    if g.p_tick.mobj(th).tics < 1 as ::core::ffi::c_int {
        g.p_tick.mobj_mut(th).tics = 1 as ::core::ffi::c_int;
    }
    if g.p_map.attackrange == MELEERANGE {
        P_SetMobjState(g, th, S_PUFF3);
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnBlood(g: &mut GameState, 
    mut x: fixed_t,
    mut y: fixed_t,
    mut z: fixed_t,
    mut damage: ::core::ffi::c_int,
) {
    let mut th: MobjRef = MobjRef::NONE;
    z += P_Random(g) - P_Random(g) << 10 as ::core::ffi::c_int;
    th = P_SpawnMobj(g, x, y, z, MT_BLOOD);
    g.p_tick.mobj_mut(th).momz = (FRACUNIT * 2 as ::core::ffi::c_int) as fixed_t;
    g.p_tick.mobj_mut(th).tics -= P_Random(g) & 3 as ::core::ffi::c_int;
    if g.p_tick.mobj(th).tics < 1 as ::core::ffi::c_int {
        g.p_tick.mobj_mut(th).tics = 1 as ::core::ffi::c_int;
    }
    if damage <= 12 as ::core::ffi::c_int && damage >= 9 as ::core::ffi::c_int {
        P_SetMobjState(g, th, S_BLOOD2);
    } else if damage < 9 as ::core::ffi::c_int {
        P_SetMobjState(g, th, S_BLOOD3);
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_CheckMissileSpawn(g: &mut GameState, th: MobjRef) {
    g.p_tick.mobj_mut(th).tics -= P_Random(g) & 3 as ::core::ffi::c_int;
    if g.p_tick.mobj(th).tics < 1 as ::core::ffi::c_int {
        g.p_tick.mobj_mut(th).tics = 1 as ::core::ffi::c_int;
    }
    g.p_tick.mobj_mut(th).x += g.p_tick.mobj(th).momx >> 1 as ::core::ffi::c_int;
    g.p_tick.mobj_mut(th).y += g.p_tick.mobj(th).momy >> 1 as ::core::ffi::c_int;
    g.p_tick.mobj_mut(th).z += g.p_tick.mobj(th).momz >> 1 as ::core::ffi::c_int;
    if P_TryMove(g, th, g.p_tick.mobj(th).x, g.p_tick.mobj(th).y) == 0 {
        P_ExplodeMissile(g, th);
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_SubstNullMobj(mut mobj: *mut mobj_t) -> *mut mobj_t {
    if mobj.is_null() {
        static mut dummy_mobj: mobj_t = mobj_s {
            thinker: thinker_s { removed: 0, id: 0 },
            x: 0,
            y: 0,
            z: 0,
            snext: MobjRef::NONE,
            sprev: MobjRef::NONE,
            angle: 0,
            sprite: SPR_TROO,
            frame: 0,
            bnext: MobjRef::NONE,
            bprev: MobjRef::NONE,
            subsector: SubsectorRef::NONE,
            floorz: 0,
            ceilingz: 0,
            radius: 0,
            height: 0,
            momx: 0,
            momy: 0,
            momz: 0,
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
        };
        dummy_mobj.x = 0 as ::core::ffi::c_int as fixed_t;
        dummy_mobj.y = 0 as ::core::ffi::c_int as fixed_t;
        dummy_mobj.z = 0 as ::core::ffi::c_int as fixed_t;
        dummy_mobj.flags = 0 as ::core::ffi::c_int;
        mobj = &raw mut dummy_mobj;
    }
    return mobj;
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnMissile(g: &mut GameState, 
    source: MobjRef,
    dest: MobjRef,
    mut type_0: mobjtype_t,
) -> MobjRef {
    let mut th: MobjRef = MobjRef::NONE;
    let mut an: angle_t = 0;
    let mut dist: ::core::ffi::c_int = 0;
    th = P_SpawnMobj(g, 
        g.p_tick.mobj(source).x,
        g.p_tick.mobj(source).y,
        g.p_tick.mobj(source).z + 4 as fixed_t * 8 as fixed_t * FRACUNIT,
        type_0,
    );
    if (*g.p_tick.mobj(th).info.ptr(&g.info)).seesound != 0 {
        S_StartSound(g, SoundOrigin::Mobj(th), (*g.p_tick.mobj(th).info.ptr(&g.info)).seesound);
    }
    g.p_tick.mobj_mut(th).target = source;
    an = R_PointToAngle2(g, g.p_tick.mobj(source).x, g.p_tick.mobj(source).y, g.p_tick.mobj(dest).x, g.p_tick.mobj(dest).y);
    if g.p_tick.mobj(dest).flags & MF_SHADOW as ::core::ffi::c_int != 0 {
        an = an.wrapping_add((P_Random(g) - P_Random(g) << 20 as ::core::ffi::c_int) as angle_t);
    }
    g.p_tick.mobj_mut(th).angle = an;
    an >>= ANGLETOFINESHIFT;
    g.p_tick.mobj_mut(th).momx = FixedMul(
        (*g.p_tick.mobj(th).info.ptr(&g.info)).speed as fixed_t,
        *g.tables.finecosine.offset(an as isize),
    );
    g.p_tick.mobj_mut(th).momy = FixedMul((*g.p_tick.mobj(th).info.ptr(&g.info)).speed as fixed_t, g.tables.finesine[an as usize]);
    dist = P_AproxDistance(g.p_tick.mobj(dest).x - g.p_tick.mobj(source).x, g.p_tick.mobj(dest).y - g.p_tick.mobj(source).y) as ::core::ffi::c_int;
    dist = dist / (*g.p_tick.mobj(th).info.ptr(&g.info)).speed;
    if dist < 1 as ::core::ffi::c_int {
        dist = 1 as ::core::ffi::c_int;
    }
    g.p_tick.mobj_mut(th).momz =
        ((g.p_tick.mobj(dest).z as ::core::ffi::c_int - g.p_tick.mobj(source).z as ::core::ffi::c_int) / dist) as fixed_t;
    P_CheckMissileSpawn(g, th);
    return th;
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnPlayerMissile(g: &mut GameState, source: MobjRef, mut type_0: mobjtype_t) {
    let mut th: MobjRef = MobjRef::NONE;
    let mut an: angle_t = 0;
    let mut x: fixed_t = 0;
    let mut y: fixed_t = 0;
    let mut z: fixed_t = 0;
    let mut slope: fixed_t = 0;
    an = g.p_tick.mobj(source).angle;
    slope = P_AimLineAttack(g, source, an, 16 as fixed_t * 64 as fixed_t * FRACUNIT);
    if !g.p_tick.alive(g.p_map.linetarget) {
        an = an.wrapping_add(((1 as ::core::ffi::c_int) << 26 as ::core::ffi::c_int) as angle_t);
        slope = P_AimLineAttack(g, source, an, 16 as fixed_t * 64 as fixed_t * FRACUNIT);
        if !g.p_tick.alive(g.p_map.linetarget) {
            an =
                an.wrapping_sub(((2 as ::core::ffi::c_int) << 26 as ::core::ffi::c_int) as angle_t);
            slope = P_AimLineAttack(g, source, an, 16 as fixed_t * 64 as fixed_t * FRACUNIT);
        }
        if !g.p_tick.alive(g.p_map.linetarget) {
            an = g.p_tick.mobj(source).angle;
            slope = 0 as ::core::ffi::c_int as fixed_t;
        }
    }
    x = g.p_tick.mobj(source).x;
    y = g.p_tick.mobj(source).y;
    z = (g.p_tick.mobj(source).z as ::core::ffi::c_int
        + 4 as ::core::ffi::c_int * 8 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    th = P_SpawnMobj(g, x, y, z, type_0);
    if (*g.p_tick.mobj(th).info.ptr(&g.info)).seesound != 0 {
        S_StartSound(g, SoundOrigin::Mobj(th), (*g.p_tick.mobj(th).info.ptr(&g.info)).seesound);
    }
    g.p_tick.mobj_mut(th).target = source;
    g.p_tick.mobj_mut(th).angle = an;
    g.p_tick.mobj_mut(th).momx = FixedMul(
        (*g.p_tick.mobj(th).info.ptr(&g.info)).speed as fixed_t,
        *g.tables.finecosine.offset((an >> ANGLETOFINESHIFT) as isize),
    );
    g.p_tick.mobj_mut(th).momy = FixedMul(
        (*g.p_tick.mobj(th).info.ptr(&g.info)).speed as fixed_t,
        g.tables.finesine[(an >> ANGLETOFINESHIFT) as usize],
    );
    g.p_tick.mobj_mut(th).momz = FixedMul((*g.p_tick.mobj(th).info.ptr(&g.info)).speed as fixed_t, slope);
    P_CheckMissileSpawn(g, th);
}

pub struct PMobjState {
    pub test: ::core::ffi::c_int,
    pub itemrespawnque: [mapthing_t; 128],
    pub itemrespawntime: [::core::ffi::c_int; 128],
    pub iquehead: ::core::ffi::c_int,
    pub iquetail: ::core::ffi::c_int,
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
