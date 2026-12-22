//! Teleporters (C: p_telept.c).
use crate::game::GameState;
use crate::p_map::P_TeleportMove;
use crate::p_mobj::P_SpawnMobj;
use crate::s_sound::{S_StartSound, SoundOrigin};
use crate::types::MobjRef;
use crate::types::*;
use crate::types::{LineRef, SectorRef};
pub fn EV_Teleport(g: &mut GameState, line: LineRef, side: i32, thing: MobjRef) -> i32 {
    let mut i: i32;

    let mut m: MobjRef;
    let mut fog: MobjRef;
    let an: Angle;
    let mut thinker: MobjRef;
    let mut sector: SectorRef;
    let oldx: Fixed;
    let oldy: Fixed;
    let oldz: Fixed;
    if g.world.thinkers.mobj(thing).flags & MF_MISSILE != 0 {
        return 0;
    }
    if side == 1 {
        return 0;
    }
    let tag: i32 = line.get(&g.world.level).tag as i32;
    i = 0;
    while i < g.world.level.numsectors {
        if g.world.level.sectors[(i) as usize].tag as i32 == tag {
            let mut ti_thinker: usize = 0;
            while ti_thinker < g.world.thinkers.thinkers.len() {
                thinker = g.world.thinkers.thinker_mobj(ti_thinker);
                ti_thinker += 1;
                if thinker.is_none() {
                    continue;
                }
                if !thinker.is_none() {
                    m = thinker;
                    if g.world.thinkers.mobj(m).type_0 == MT_TELEPORTMAN as i32 as u32 {
                        sector = g
                            .world
                            .thinkers
                            .mobj(m)
                            .subsector
                            .get(&g.world.level)
                            .sector;
                        if sector.0 == i as i64 {
                            oldx = g.world.thinkers.mobj(thing).x;
                            oldy = g.world.thinkers.mobj(thing).y;
                            oldz = g.world.thinkers.mobj(thing).z;
                            if !P_TeleportMove(
                                g,
                                thing,
                                g.world.thinkers.mobj(m).x,
                                g.world.thinkers.mobj(m).y,
                            ) {
                                return 0;
                            }
                            if g.doomstat.gameversion != exe_final {
                                g.world.thinkers.mobj_mut(thing).z =
                                    g.world.thinkers.mobj(thing).floorz;
                            }
                            if !g.world.thinkers.mobj(thing).player.is_none() {
                                g.world
                                    .thinkers
                                    .mobj(thing)
                                    .player
                                    .get_mut(&mut g.g_game)
                                    .viewz = g.world.thinkers.mobj(thing).z
                                    + g.world
                                        .thinkers
                                        .mobj(thing)
                                        .player
                                        .get(&g.g_game)
                                        .viewheight;
                            }
                            fog = P_SpawnMobj(g, oldx, oldy, oldz, MT_TFOG);
                            S_StartSound(g, SoundOrigin::Mobj(fog), sfx_telept);
                            an = g.world.thinkers.mobj(m).angle;
                            fog = {
                                let __a0 = g.world.thinkers.mobj(m).x + an.cos() * 20;
                                let __a1 = g.world.thinkers.mobj(m).y + an.sin() * 20;
                                P_SpawnMobj(g, __a0, __a1, g.world.thinkers.mobj(thing).z, MT_TFOG)
                            };
                            S_StartSound(g, SoundOrigin::Mobj(fog), sfx_telept);
                            if !g.world.thinkers.mobj(thing).player.is_none() {
                                g.world.thinkers.mobj_mut(thing).reactiontime = 18;
                            }
                            g.world.thinkers.mobj_mut(thing).angle = g.world.thinkers.mobj(m).angle;
                            g.world.thinkers.mobj_mut(thing).momz = Fixed(0);
                            g.world.thinkers.mobj_mut(thing).momy =
                                g.world.thinkers.mobj(thing).momz;
                            g.world.thinkers.mobj_mut(thing).momx =
                                g.world.thinkers.mobj(thing).momy;
                            return 1;
                        }
                    }
                }
            }
        }
        i += 1;
    }
    0
}
