//! Teleporters (C: p_telept.c).
use crate::p_map::teleport_move;
use crate::p_mobj::spawn_mobj;
use crate::s_sound::{s_start_sound, SoundOrigin};
use crate::sim::Sim;
use crate::types::MobjRef;
use crate::types::*;
use crate::types::{LineRef, SectorRef};
pub fn ev_teleport(g: &mut Sim, line: LineRef, side: i32, thing: MobjRef) -> bool {
    if g.world
        .thinkers
        .mobj(thing)
        .flags
        .intersects(MobjFlags::MISSILE)
    {
        return false;
    }
    if side == 1 {
        return false;
    }
    let tag: i32 = line.get(&g.world.level).tag;
    let mut i: usize = 0;
    while i < g.world.level.numsectors {
        if g.world.level.sectors[i].tag == tag {
            let mut ti_thinker: usize = 0;
            while ti_thinker < g.world.thinkers.thinkers.len() {
                let thinker: MobjRef = g.world.thinkers.thinker_mobj(ti_thinker);
                ti_thinker += 1;
                if thinker.is_none() {
                    continue;
                }
                if !thinker.is_none() {
                    let m: MobjRef = thinker;
                    if g.world.thinkers.mobj(m).type_0 == MobjKind::Teleportman {
                        let sector: SectorRef = g
                            .world
                            .thinkers
                            .mobj(m)
                            .subsector
                            .get(&g.world.level)
                            .sector;
                        if sector.0 == i {
                            let oldx: Fixed = g.world.thinkers.mobj(thing).x;
                            let oldy: Fixed = g.world.thinkers.mobj(thing).y;
                            let oldz: Fixed = g.world.thinkers.mobj(thing).z;
                            if !teleport_move(
                                g,
                                thing,
                                g.world.thinkers.mobj(m).x,
                                g.world.thinkers.mobj(m).y,
                            ) {
                                return false;
                            }
                            if g.doomstat.gameversion != GameVersion::Final {
                                g.world.thinkers.mobj_mut(thing).z =
                                    g.world.thinkers.mobj(thing).floorz;
                            }
                            if !g.world.thinkers.mobj(thing).player.is_none() {
                                g.world
                                    .thinkers
                                    .mobj(thing)
                                    .player
                                    .get_mut(&mut g.world.roster)
                                    .viewz = g.world.thinkers.mobj(thing).z
                                    + g.world
                                        .thinkers
                                        .mobj(thing)
                                        .player
                                        .get(&g.world.roster)
                                        .viewheight;
                            }
                            let mut fog: MobjRef = spawn_mobj(g, oldx, oldy, oldz, MobjKind::Tfog);
                            s_start_sound(g, SoundOrigin::Mobj(fog), SFX_TELEPT);
                            let an: Angle = g.world.thinkers.mobj(m).angle;
                            fog = spawn_mobj(
                                g,
                                g.world.thinkers.mobj(m).x + an.cos() * 20,
                                g.world.thinkers.mobj(m).y + an.sin() * 20,
                                g.world.thinkers.mobj(thing).z,
                                MobjKind::Tfog,
                            );
                            s_start_sound(g, SoundOrigin::Mobj(fog), SFX_TELEPT);
                            if !g.world.thinkers.mobj(thing).player.is_none() {
                                g.world.thinkers.mobj_mut(thing).reactiontime = 18;
                            }
                            g.world.thinkers.mobj_mut(thing).angle = g.world.thinkers.mobj(m).angle;
                            g.world.thinkers.mobj_mut(thing).momz = Fixed(0);
                            g.world.thinkers.mobj_mut(thing).momy =
                                g.world.thinkers.mobj(thing).momz;
                            g.world.thinkers.mobj_mut(thing).momx =
                                g.world.thinkers.mobj(thing).momy;
                            return true;
                        }
                    }
                }
            }
        }
        i += 1;
    }
    false
}
