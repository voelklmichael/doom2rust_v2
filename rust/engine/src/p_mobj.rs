//! Map object spawning, removal, state changes and movement (C: p_mobj.c).
use crate::g_game::player_reborn;
use crate::hu_stuff::hu_start;
use crate::i_system::i_error;
use crate::m_random::p_random;
use crate::p_enemy::Dirtype;
use crate::p_map::{aim_line_attack, check_position, slide_move, try_move, AimTarget};
use crate::p_maputl::{aprox_distance, set_thing_position, unset_thing_position};
use crate::p_pspr::setup_psprites;
use crate::sim::AsSim;
use crate::sim::Sim;
use crate::types::MobjRef;
use crate::types::SubsectorRef;
use crate::types::*;

use crate::game::GameState;
use crate::p_tick::{add_thinker, new_mobj};
use crate::r_main::point_to_angle2;
use crate::s_sound::{s_start_sound, s_stop_sound, SoundOrigin};
use crate::st_stuff::st_start;
pub fn set_mobj_state(g: &mut Sim, mobj: MobjRef, mut state: StateId) -> bool {
    loop {
        if state == S_NULL {
            g.world.thinkers.mobj_mut(mobj).state = StateRef::NONE;
            remove_mobj(g, mobj);
            return false;
        }
        let st: State = g.info.states[state];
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
pub fn explode_missile(g: &mut Sim, mo: MobjRef) {
    g.world.thinkers.mobj_mut(mo).momz = Fixed(0);
    g.world.thinkers.mobj_mut(mo).momy = g.world.thinkers.mobj(mo).momz;
    g.world.thinkers.mobj_mut(mo).momx = g.world.thinkers.mobj(mo).momy;
    set_mobj_state(
        g,
        mo,
        g.info.mobjinfo[g.world.thinkers.mobj(mo).type_0].deathstate,
    );
    g.world.thinkers.mobj_mut(mo).tics -= p_random(g) & 3;
    if g.world.thinkers.mobj(mo).tics < 1 {
        g.world.thinkers.mobj_mut(mo).tics = 1;
    }
    g.world
        .thinkers
        .mobj_mut(mo)
        .flags
        .remove(MobjFlags::MISSILE);
    if g.world.thinkers.mobj(mo).info.get(g.info).deathsound != 0 {
        s_start_sound(
            g,
            SoundOrigin::Mobj(mo),
            g.world.thinkers.mobj(mo).info.get(g.info).deathsound,
        );
    }
}
pub fn xy_movement(g: &mut Sim, mo: MobjRef) {
    if g.world.thinkers.mobj(mo).momx == Fixed(0) && g.world.thinkers.mobj(mo).momy == Fixed(0) {
        if g.world
            .thinkers
            .mobj(mo)
            .flags
            .intersects(MobjFlags::SKULLFLY)
        {
            g.world
                .thinkers
                .mobj_mut(mo)
                .flags
                .remove(MobjFlags::SKULLFLY);
            g.world.thinkers.mobj_mut(mo).momz = Fixed(0);
            g.world.thinkers.mobj_mut(mo).momy = g.world.thinkers.mobj(mo).momz;
            g.world.thinkers.mobj_mut(mo).momx = g.world.thinkers.mobj(mo).momy;
            set_mobj_state(g, mo, g.world.thinkers.mobj(mo).info.get(g.info).spawnstate);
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
    let mut xmove: Fixed = g.world.thinkers.mobj(mo).momx;
    let mut ymove: Fixed = g.world.thinkers.mobj(mo).momy;
    loop {
        let ptryy: Fixed;
        let ptryx: Fixed;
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
        let attempt = try_move(g, mo, ptryx, ptryy);
        if !attempt.moved {
            if !g.world.thinkers.mobj(mo).player.is_none() {
                slide_move(g, mo);
            } else if g
                .world
                .thinkers
                .mobj(mo)
                .flags
                .intersects(MobjFlags::MISSILE)
            {
                if !attempt.clip.ceilingline.is_none()
                    && !attempt
                        .clip
                        .ceilingline
                        .get(&g.world.level)
                        .backsector
                        .is_none()
                    && (attempt.clip.ceilingline.get(&g.world.level).backsector)
                        .get(&g.world.level)
                        .ceilingpic
                        == g.sky.skyflatnum
                {
                    remove_mobj(g, mo);
                    return;
                }
                explode_missile(g, mo);
            } else {
                g.world.thinkers.mobj_mut(mo).momy = Fixed(0);
                g.world.thinkers.mobj_mut(mo).momx = g.world.thinkers.mobj(mo).momy;
            }
        }
        if !(xmove != Fixed(0) || ymove != Fixed(0)) {
            break;
        }
    }
    if !player.is_none()
        && player
            .get(&g.world.roster)
            .cheats
            .intersects(CheatFlags::NOMOMENTUM)
    {
        g.world.thinkers.mobj_mut(mo).momy = Fixed(0);
        g.world.thinkers.mobj_mut(mo).momx = g.world.thinkers.mobj(mo).momy;
        return;
    }
    if g.world
        .thinkers
        .mobj(mo)
        .flags
        .intersects(MobjFlags::MISSILE | MobjFlags::SKULLFLY)
    {
        return;
    }
    if g.world.thinkers.mobj(mo).z > g.world.thinkers.mobj(mo).floorz {
        return;
    }
    if g.world
        .thinkers
        .mobj(mo)
        .flags
        .intersects(MobjFlags::CORPSE)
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
            set_mobj_state(g, player.get(&g.world.roster).mo, S_PLAY);
        }
        g.world.thinkers.mobj_mut(mo).momx = Fixed(0);
        g.world.thinkers.mobj_mut(mo).momy = Fixed(0);
    } else {
        g.world.thinkers.mobj_mut(mo).momx = g.world.thinkers.mobj(mo).momx * Fixed(FRICTION);
        g.world.thinkers.mobj_mut(mo).momy = g.world.thinkers.mobj(mo).momy * Fixed(FRICTION);
    };
}
pub fn z_movement(g: &mut Sim, mo: MobjRef) {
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
    if g.world.thinkers.mobj(mo).flags.intersects(MobjFlags::FLOAT)
        && !!g.world.thinkers.alive(g.world.thinkers.mobj(mo).target)
        && !g
            .world
            .thinkers
            .mobj(mo)
            .flags
            .intersects(MobjFlags::SKULLFLY)
        && !g
            .world
            .thinkers
            .mobj(mo)
            .flags
            .intersects(MobjFlags::INFLOAT)
    {
        let dist: Fixed = aprox_distance(
            g.world.thinkers.mobj(mo).x - g.world.thinkers.mobj(g.world.thinkers.mobj(mo).target).x,
            g.world.thinkers.mobj(mo).y - g.world.thinkers.mobj(g.world.thinkers.mobj(mo).target).y,
        );
        let delta: Fixed = g.world.thinkers.mobj(g.world.thinkers.mobj(mo).target).z
            + Fixed(g.world.thinkers.mobj(mo).height >> 1)
            - g.world.thinkers.mobj(mo).z;
        if delta < Fixed(0) && dist < -(delta * 3) {
            g.world.thinkers.mobj_mut(mo).z -= FLOATSPEED;
        } else if delta > Fixed(0) && dist < delta * 3 {
            g.world.thinkers.mobj_mut(mo).z += FLOATSPEED;
        }
    }
    if g.world.thinkers.mobj(mo).z <= g.world.thinkers.mobj(mo).floorz {
        let correct_lost_soul_bounce: i32 =
            (g.doomstat.gameversion >= GameVersion::Ultimate) as i32;
        if correct_lost_soul_bounce != 0
            && g.world
                .thinkers
                .mobj(mo)
                .flags
                .intersects(MobjFlags::SKULLFLY)
        {
            g.world.thinkers.mobj_mut(mo).momz = -g.world.thinkers.mobj(mo).momz;
        }
        if g.world.thinkers.mobj(mo).momz < Fixed(0) {
            if !g.world.thinkers.mobj(mo).player.is_none()
                && g.world.thinkers.mobj(mo).momz < Fixed(-GRAVITY * 8)
            {
                (g.world.thinkers.mobj(mo).player)
                    .get_mut(&mut g.world.roster)
                    .deltaviewheight = Fixed(g.world.thinkers.mobj(mo).momz >> 3);
                s_start_sound(g, SoundOrigin::Mobj(mo), SFX_OOF);
            }
            g.world.thinkers.mobj_mut(mo).momz = Fixed(0);
        }
        g.world.thinkers.mobj_mut(mo).z = g.world.thinkers.mobj(mo).floorz;
        if correct_lost_soul_bounce == 0
            && g.world
                .thinkers
                .mobj(mo)
                .flags
                .intersects(MobjFlags::SKULLFLY)
        {
            g.world.thinkers.mobj_mut(mo).momz = -g.world.thinkers.mobj(mo).momz;
        }
        if g.world
            .thinkers
            .mobj(mo)
            .flags
            .intersects(MobjFlags::MISSILE)
            && !g
                .world
                .thinkers
                .mobj(mo)
                .flags
                .intersects(MobjFlags::NOCLIP)
        {
            explode_missile(g, mo);
            return;
        }
    } else if !g
        .world
        .thinkers
        .mobj(mo)
        .flags
        .intersects(MobjFlags::NOGRAVITY)
    {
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
        if g.world
            .thinkers
            .mobj(mo)
            .flags
            .intersects(MobjFlags::SKULLFLY)
        {
            g.world.thinkers.mobj_mut(mo).momz = -g.world.thinkers.mobj(mo).momz;
        }
        if g.world
            .thinkers
            .mobj(mo)
            .flags
            .intersects(MobjFlags::MISSILE)
            && !g
                .world
                .thinkers
                .mobj(mo)
                .flags
                .intersects(MobjFlags::NOCLIP)
        {
            explode_missile(g, mo);
        }
    }
}
pub fn nightmare_respawn(g: &mut Sim, mobj: MobjRef) {
    let x: Fixed = Fixed::from_map(g.world.thinkers.mobj(mobj).spawnpoint.x);
    let y: Fixed = Fixed::from_map(g.world.thinkers.mobj(mobj).spawnpoint.y);
    if !check_position(g, mobj, x, y).0 {
        return;
    }
    let mut mo: MobjRef = spawn_mobj(
        g,
        g.world.thinkers.mobj(mobj).x,
        g.world.thinkers.mobj(mobj).y,
        ((g.world.thinkers.mobj(mobj).subsector)
            .get(&g.world.level)
            .sector)
            .get(&g.world.level)
            .floorheight,
        MobjKind::Tfog,
    );
    s_start_sound(g, SoundOrigin::Mobj(mo), SFX_TELEPT);
    let ss: SubsectorRef = g.world.level.point_in_subsector(x, y);
    mo = spawn_mobj(
        g,
        x,
        y,
        (ss.get(&g.world.level).sector)
            .get(&g.world.level)
            .floorheight,
        MobjKind::Tfog,
    );
    s_start_sound(g, SoundOrigin::Mobj(mo), SFX_TELEPT);
    let mthing: Mapthing = g.world.thinkers.mobj(mobj).spawnpoint;
    let z: Fixed = if g
        .world
        .thinkers
        .mobj(mobj)
        .info
        .get(g.info)
        .flags
        .intersects(MobjFlags::SPAWNCEILING)
    {
        Fixed(ONCEILINGZ)
    } else {
        Fixed(ONFLOORZ)
    };
    mo = spawn_mobj(g, x, y, z, g.world.thinkers.mobj(mobj).type_0);
    g.world.thinkers.mobj_mut(mo).spawnpoint = g.world.thinkers.mobj(mobj).spawnpoint;
    g.world.thinkers.mobj_mut(mo).angle = ANG45 * ((mthing.angle / 45) as u32);
    if mthing.options & MTF_AMBUSH != 0 {
        g.world.thinkers.mobj_mut(mo).flags |= MobjFlags::AMBUSH;
    }
    g.world.thinkers.mobj_mut(mo).reactiontime = 18;
    remove_mobj(g, mobj);
}
pub fn mobj_thinker(g: &mut Sim, mobj: MobjRef) {
    if g.world.thinkers.mobj(mobj).momx != Fixed(0)
        || g.world.thinkers.mobj(mobj).momy != Fixed(0)
        || g.world
            .thinkers
            .mobj(mobj)
            .flags
            .intersects(MobjFlags::SKULLFLY)
    {
        xy_movement(g, mobj);
        if g.world.thinkers.mobj(mobj).thinker.removed != 0 {
            return;
        }
    }
    if g.world.thinkers.mobj(mobj).z != g.world.thinkers.mobj(mobj).floorz
        || g.world.thinkers.mobj(mobj).momz != Fixed(0)
    {
        z_movement(g, mobj);
        if g.world.thinkers.mobj(mobj).thinker.removed != 0 {
            return;
        }
    }
    if g.world.thinkers.mobj(mobj).tics != -1 {
        g.world.thinkers.mobj_mut(mobj).tics -= 1;
        if g.world.thinkers.mobj(mobj).tics == 0
            && !set_mobj_state(
                g,
                mobj,
                g.world.thinkers.mobj(mobj).state.get(g.info).nextstate,
            )
        {}
    } else {
        if !g
            .world
            .thinkers
            .mobj(mobj)
            .flags
            .intersects(MobjFlags::COUNTKILL)
        {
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
        if p_random(g) > 4 {
            return;
        }
        nightmare_respawn(g, mobj);
    }
}
pub fn spawn_mobj(g: &mut Sim, x: Fixed, y: Fixed, z: Fixed, type_0: MobjKind) -> MobjRef {
    let mobj: MobjRef = new_mobj(g);
    let info: MobjInfo = g.info.mobjinfo[type_0];
    g.world.thinkers.mobj_mut(mobj).type_0 = type_0;
    g.world.thinkers.mobj_mut(mobj).info = InfoRef::from_index(type_0 as usize);
    g.world.thinkers.mobj_mut(mobj).x = x;
    g.world.thinkers.mobj_mut(mobj).y = y;
    g.world.thinkers.mobj_mut(mobj).radius = Fixed(info.radius.0);
    g.world.thinkers.mobj_mut(mobj).height = Fixed(info.height.0);
    g.world.thinkers.mobj_mut(mobj).flags = info.flags;
    g.world.thinkers.mobj_mut(mobj).health = info.spawnhealth;
    if g.rules.gameskill != Skill::Nightmare {
        g.world.thinkers.mobj_mut(mobj).reactiontime = info.reactiontime;
    }
    g.world.thinkers.mobj_mut(mobj).lastlook = p_random(g) as usize % MAXPLAYERS;
    let st: State = g.info.states[info.spawnstate];
    g.world.thinkers.mobj_mut(mobj).state = StateRef::from_index(info.spawnstate);
    g.world.thinkers.mobj_mut(mobj).tics = st.tics;
    g.world.thinkers.mobj_mut(mobj).sprite = st.sprite;
    g.world.thinkers.mobj_mut(mobj).frame = st.frame;
    set_thing_position(g, mobj);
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
            - Fixed(g.world.thinkers.mobj(mobj).info.get(g.info).height.0);
    } else {
        g.world.thinkers.mobj_mut(mobj).z = z;
    }
    add_thinker(g, mobj);
    mobj
}
pub fn remove_mobj(g: &mut Sim, mobj: MobjRef) {
    if g.world
        .thinkers
        .mobj(mobj)
        .flags
        .intersects(MobjFlags::SPECIAL)
        && !g
            .world
            .thinkers
            .mobj(mobj)
            .flags
            .intersects(MobjFlags::DROPPED)
        && g.world.thinkers.mobj(mobj).type_0 != MobjKind::Inv
        && g.world.thinkers.mobj(mobj).type_0 != MobjKind::Ins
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
    unset_thing_position(g, mobj);
    s_stop_sound(g, SoundOrigin::Mobj(mobj));
    g.world.thinkers.mobj_mut(mobj).thinker.removed = 1;
}
pub fn respawn_specials(g: &mut Sim) {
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
    let mthing: Mapthing = g.world.respawn.itemrespawnque[g.world.respawn.iquetail as usize];
    let x: Fixed = Fixed::from_map(mthing.x);
    let y: Fixed = Fixed::from_map(mthing.y);
    let ss: SubsectorRef = g.world.level.point_in_subsector(x, y);
    let mut mo: MobjRef = spawn_mobj(
        g,
        x,
        y,
        (ss.get(&g.world.level).sector)
            .get(&g.world.level)
            .floorheight,
        MobjKind::Ifog,
    );
    s_start_sound(g, SoundOrigin::Mobj(mo), SFX_ITMBK);
    let kind = MobjKind::ALL
        .into_iter()
        .find(|&k| g.info.mobjinfo[k].doomednum == mthing.type_0)
        .expect("P_RespawnSpecials: unknown thing type");
    let z: Fixed = if g.info.mobjinfo[kind]
        .flags
        .intersects(MobjFlags::SPAWNCEILING)
    {
        Fixed(ONCEILINGZ)
    } else {
        Fixed(ONFLOORZ)
    };
    mo = spawn_mobj(g, x, y, z, kind);
    g.world.thinkers.mobj_mut(mo).spawnpoint = mthing;
    g.world.thinkers.mobj_mut(mo).angle = ANG45 * ((mthing.angle / 45) as u32);
    g.world.respawn.iquetail = (g.world.respawn.iquetail + 1) & (ITEMQUESIZE - 1);
}
pub fn spawn_player(g: &mut GameState, mthing: Mapthing) {
    if mthing.type_0 == 0 {
        return;
    }
    let n = mthing.type_0 as usize - 1;
    if !g.world.roster.playeringame[n] {
        return;
    }
    let p: PlayerRef = PlayerRef::from_index(n);
    if p.get(&g.world.roster).playerstate == PlayerState::Reborn {
        player_reborn(&mut g.world.roster, n);
    }
    let x: Fixed = Fixed::from_map(mthing.x);
    let y: Fixed = Fixed::from_map(mthing.y);
    let z: Fixed = Fixed(ONFLOORZ);
    let mobj: MobjRef = spawn_mobj(&mut g.sim(), x, y, z, MobjKind::Player);
    if mthing.type_0 > 1 {
        g.world.thinkers.mobj_mut(mobj).flags |=
            MobjFlags::from_bits_retain((mthing.type_0 - 1) << MF_TRANSSHIFT);
    }
    g.world.thinkers.mobj_mut(mobj).angle = ANG45 * ((mthing.angle / 45) as u32);
    g.world.thinkers.mobj_mut(mobj).player = p;
    g.world.thinkers.mobj_mut(mobj).health = p.get(&g.world.roster).health;
    p.get_mut(&mut g.world.roster).mo = mobj;
    p.get_mut(&mut g.world.roster).playerstate = PlayerState::Live;
    p.get_mut(&mut g.world.roster).refire = 0;
    p.get_mut(&mut g.world.roster).message = None;
    p.get_mut(&mut g.world.roster).damagecount = 0;
    p.get_mut(&mut g.world.roster).bonuscount = 0;
    p.get_mut(&mut g.world.roster).extralight = 0;
    p.get_mut(&mut g.world.roster).fixedcolormap = 0;
    p.get_mut(&mut g.world.roster).viewheight = VIEWHEIGHT;
    setup_psprites(&mut g.sim(), p);
    if g.rules.deathmatch != 0 {
        for i in 0..CARD_COUNT {
            p.get_mut(&mut g.world.roster).cards[i] = true;
        }
    }
    if mthing.type_0 as usize == g.rules.consoleplayer + 1 {
        st_start(&mut g.overlay());
        hu_start(&mut g.overlay());
    }
}
pub fn spawn_map_thing(g: &mut GameState, mthing: Mapthing) {
    if mthing.type_0 == 11 {
        if g.world.level.deathmatch_n < 10 {
            g.world.level.deathmatchstarts[g.world.level.deathmatch_n] = mthing;
            g.world.level.deathmatch_n += 1;
        }
        return;
    }
    if mthing.type_0 <= 0 {
        return;
    }
    if mthing.type_0 <= 4 {
        g.world.level.playerstarts[(mthing.type_0 - 1) as usize] = mthing;
        if g.rules.deathmatch == 0 {
            spawn_player(g, mthing);
        }
        return;
    }
    if !g.rules.netgame && mthing.options & 16 != 0 {
        return;
    }
    let bit: i32 = if g.rules.gameskill == Skill::Baby {
        1
    } else if g.rules.gameskill == Skill::Nightmare {
        4
    } else {
        1 << (g.rules.gameskill as i32 - 1)
    };
    if mthing.options & bit == 0 {
        return;
    }
    let found = MobjKind::ALL
        .into_iter()
        .find(|&k| g.info.mobjinfo[k].doomednum == mthing.type_0);
    let Some(kind) = found else {
        i_error(
            g,
            &::alloc::format!(
                "P_SpawnMapThing: Unknown type {} at ({}, {})",
                mthing.type_0,
                mthing.x,
                mthing.y
            ),
        );
    };
    if g.rules.deathmatch != 0 && g.info.mobjinfo[kind].flags.intersects(MobjFlags::NOTDMATCH) {
        return;
    }
    if g.d_main.nomonsters
        && (kind == MobjKind::Skull || g.info.mobjinfo[kind].flags.intersects(MobjFlags::COUNTKILL))
    {
        return;
    }
    let x: Fixed = Fixed::from_map(mthing.x);
    let y: Fixed = Fixed::from_map(mthing.y);
    let z: Fixed = if g.info.mobjinfo[kind]
        .flags
        .intersects(MobjFlags::SPAWNCEILING)
    {
        Fixed(ONCEILINGZ)
    } else {
        Fixed(ONFLOORZ)
    };
    let mobj: MobjRef = spawn_mobj(&mut g.sim(), x, y, z, kind);
    g.world.thinkers.mobj_mut(mobj).spawnpoint = mthing;
    if g.world.thinkers.mobj(mobj).tics > 0 {
        g.world.thinkers.mobj_mut(mobj).tics =
            1 + p_random(&mut g.sim()) % g.world.thinkers.mobj(mobj).tics;
    }
    if g.world
        .thinkers
        .mobj(mobj)
        .flags
        .intersects(MobjFlags::COUNTKILL)
    {
        g.world.roster.totalkills += 1;
    }
    if g.world
        .thinkers
        .mobj(mobj)
        .flags
        .intersects(MobjFlags::COUNTITEM)
    {
        g.world.roster.totalitems += 1;
    }
    g.world.thinkers.mobj_mut(mobj).angle = ANG45 * ((mthing.angle / 45) as u32);
    if mthing.options & MTF_AMBUSH != 0 {
        g.world.thinkers.mobj_mut(mobj).flags |= MobjFlags::AMBUSH;
    }
}
#[allow(deprecated)]
pub fn spawn_puff(g: &mut Sim, x: Fixed, y: Fixed, mut z: Fixed) {
    z += Fixed((p_random(g) - p_random(g)) << 10);
    let th: MobjRef = spawn_mobj(g, x, y, z, MobjKind::Puff);
    g.world.thinkers.mobj_mut(th).momz = FRACUNIT;
    g.world.thinkers.mobj_mut(th).tics -= p_random(g) & 3;
    if g.world.thinkers.mobj(th).tics < 1 {
        g.world.thinkers.mobj_mut(th).tics = 1;
    }
    if g.world.movement.attackrange == MELEERANGE {
        set_mobj_state(g, th, S_PUFF3);
    }
}
pub fn spawn_blood(g: &mut Sim, x: Fixed, y: Fixed, mut z: Fixed, damage: i32) {
    z += Fixed((p_random(g) - p_random(g)) << 10);
    let th: MobjRef = spawn_mobj(g, x, y, z, MobjKind::Blood);
    g.world.thinkers.mobj_mut(th).momz = FRACUNIT * 2;
    g.world.thinkers.mobj_mut(th).tics -= p_random(g) & 3;
    if g.world.thinkers.mobj(th).tics < 1 {
        g.world.thinkers.mobj_mut(th).tics = 1;
    }
    if (9..=12).contains(&damage) {
        set_mobj_state(g, th, S_BLOOD2);
    } else if damage < 9 {
        set_mobj_state(g, th, S_BLOOD3);
    }
}
pub fn check_missile_spawn(g: &mut Sim, th: MobjRef) {
    g.world.thinkers.mobj_mut(th).tics -= p_random(g) & 3;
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
    if !try_move(
        g,
        th,
        g.world.thinkers.mobj(th).x,
        g.world.thinkers.mobj(th).y,
    )
    .moved
    {
        explode_missile(g, th);
    }
}
/// All-zero mobj (what a freshly allocated zone block was).
pub fn mobj_zero() -> Mobj {
    Mobj {
        thinker: ThinkerHeader { removed: 0, id: 0 },
        x: Fixed(0),
        y: Fixed(0),
        z: Fixed(0),
        snext: MobjRef::NONE,
        sprev: MobjRef::NONE,
        angle: Angle(0),
        sprite: SpriteNum::Troo,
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
        type_0: MobjKind::Player,
        info: InfoRef::NONE,
        tics: 0,
        state: StateRef::NONE,
        flags: MobjFlags::empty(),
        health: 0,
        movedir: Dirtype::East,
        movecount: 0,
        target: MobjRef::NONE,
        reactiontime: 0,
        threshold: 0,
        player: PlayerRef::NONE,
        lastlook: 0,
        spawnpoint: Mapthing {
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
pub fn subst_null_mobj(g: &mut Sim, mobj: MobjRef) -> MobjRef {
    if !g.world.thinkers.mobj_ptr(mobj).is_null() {
        return mobj;
    }
    if g.world
        .thinkers
        .mobj_ptr(g.world.thinkers.dummy_mobj)
        .is_null()
    {
        g.world.thinkers.dummy_mobj = new_mobj(g);
    }
    let d = g.world.thinkers.dummy_mobj;
    let dm = g.world.thinkers.mobj_mut(d);
    dm.x = Fixed(0);
    dm.y = Fixed(0);
    dm.z = Fixed(0);
    dm.flags = MobjFlags::empty();
    d
}
pub fn spawn_missile(g: &mut Sim, source: MobjRef, dest: MobjRef, type_0: MobjKind) -> MobjRef {
    let th: MobjRef = spawn_mobj(
        g,
        g.world.thinkers.mobj(source).x,
        g.world.thinkers.mobj(source).y,
        g.world.thinkers.mobj(source).z + 4 * 8 * FRACUNIT,
        type_0,
    );
    if g.world.thinkers.mobj(th).info.get(g.info).seesound != 0 {
        s_start_sound(
            g,
            SoundOrigin::Mobj(th),
            g.world.thinkers.mobj(th).info.get(g.info).seesound,
        );
    }
    g.world.thinkers.mobj_mut(th).target = source;
    let mut an: Angle = point_to_angle2(
        g.world.thinkers.mobj(source).x,
        g.world.thinkers.mobj(source).y,
        g.world.thinkers.mobj(dest).x,
        g.world.thinkers.mobj(dest).y,
    );
    if g.world
        .thinkers
        .mobj(dest)
        .flags
        .intersects(MobjFlags::SHADOW)
    {
        an = an.wrapping_add(Angle(((p_random(g) - p_random(g)) << 20) as u32));
    }
    g.world.thinkers.mobj_mut(th).angle = an;
    g.world.thinkers.mobj_mut(th).momx =
        Fixed(g.world.thinkers.mobj(th).info.get(g.info).speed) * an.cos();
    g.world.thinkers.mobj_mut(th).momy =
        Fixed(g.world.thinkers.mobj(th).info.get(g.info).speed) * an.sin();
    let mut dist: i32 = (aprox_distance(
        g.world.thinkers.mobj(dest).x - g.world.thinkers.mobj(source).x,
        g.world.thinkers.mobj(dest).y - g.world.thinkers.mobj(source).y,
    ))
    .0;
    dist /= g.world.thinkers.mobj(th).info.get(g.info).speed;
    if dist < 1 {
        dist = 1;
    }
    g.world.thinkers.mobj_mut(th).momz =
        (g.world.thinkers.mobj(dest).z - g.world.thinkers.mobj(source).z) / dist;
    check_missile_spawn(g, th);
    th
}
pub fn spawn_player_missile(g: &mut Sim, source: MobjRef, type_0: MobjKind) {
    let mut an: Angle = g.world.thinkers.mobj(source).angle;
    let mut aim: AimTarget = aim_line_attack(g, source, an, Fixed(16) * Fixed(64).0 * FRACUNIT.0);
    if !g.world.thinkers.alive(aim.target) {
        an = an.wrapping_add(Angle((1 << 26) as u32));
        aim = aim_line_attack(g, source, an, Fixed(16) * Fixed(64).0 * FRACUNIT.0);
        if !g.world.thinkers.alive(aim.target) {
            an = an.wrapping_sub(Angle((2 << 26) as u32));
            aim = aim_line_attack(g, source, an, Fixed(16) * Fixed(64).0 * FRACUNIT.0);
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
    let th: MobjRef = spawn_mobj(g, x, y, z, type_0);
    if g.world.thinkers.mobj(th).info.get(g.info).seesound != 0 {
        s_start_sound(
            g,
            SoundOrigin::Mobj(th),
            g.world.thinkers.mobj(th).info.get(g.info).seesound,
        );
    }
    g.world.thinkers.mobj_mut(th).target = source;
    g.world.thinkers.mobj_mut(th).angle = an;
    g.world.thinkers.mobj_mut(th).momx =
        Fixed(g.world.thinkers.mobj(th).info.get(g.info).speed) * an.cos();
    g.world.thinkers.mobj_mut(th).momy =
        Fixed(g.world.thinkers.mobj(th).info.get(g.info).speed) * an.sin();
    g.world.thinkers.mobj_mut(th).momz =
        Fixed(g.world.thinkers.mobj(th).info.get(g.info).speed) * slope;
    check_missile_spawn(g, th);
}

pub struct Respawn {
    pub itemrespawnque: [Mapthing; 128],
    pub itemrespawntime: [i32; 128],
    pub iquehead: i32,
    pub iquetail: i32,
}
impl Respawn {
    pub const fn new() -> Self {
        Self {
            itemrespawnque: [Mapthing {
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

pub const SFX_ITMBK: SfxId = 90;
pub const MTF_AMBUSH: i32 = 8;
pub const GRAVITY: i32 = FRACUNIT.0;
pub const MAXMOVE: Fixed = Fixed::from_int(30);
pub const ONCEILINGZ: i32 = INT_MAX;
pub const ITEMQUESIZE: i32 = 128;
pub const STOPSPEED: i32 = 0x1000_i32;
pub const FRICTION: i32 = 0xe800_i32;
