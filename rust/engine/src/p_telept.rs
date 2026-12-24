//! Teleporters (C: p_telept.c).
use crate::p_map::teleport_move;
use crate::p_mobj::spawn_mobj;
use crate::s_sound::{s_start_sound, SoundOrigin};
use crate::sim::Sim;
use crate::types::MobjRef;
use crate::types::*;
use crate::types::{LineRef, SectorRef};
pub fn ev_teleport(g: &mut Sim, line: LineRef, side: i32, thing: MobjRef) -> bool {
    if g.world.thinkers[thing].flags.intersects(MobjFlags::MISSILE) {
        return false;
    }
    if side == 1 {
        return false;
    }
    let tag: i32 = g.world.level[line].tag;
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
                    if g.world.thinkers[m].type_0 == MobjKind::Teleportman {
                        let sector: SectorRef = g.world.level[g.world.thinkers[m].subsector].sector;
                        if sector.0 == i {
                            let oldx: Fixed = g.world.thinkers[thing].x;
                            let oldy: Fixed = g.world.thinkers[thing].y;
                            let oldz: Fixed = g.world.thinkers[thing].z;
                            if !teleport_move(
                                g,
                                thing,
                                g.world.thinkers[m].x,
                                g.world.thinkers[m].y,
                            ) {
                                return false;
                            }
                            if g.doomstat.gameversion != GameVersion::Final {
                                g.world.thinkers[thing].z = g.world.thinkers[thing].floorz;
                            }
                            if !g.world.thinkers[thing].player.is_none() {
                                g.world.roster[g.world.thinkers[thing].player].viewz =
                                    g.world.thinkers[thing].z
                                        + g.world.roster[g.world.thinkers[thing].player].viewheight;
                            }
                            let mut fog: MobjRef = spawn_mobj(g, oldx, oldy, oldz, MobjKind::Tfog);
                            s_start_sound(g, SoundOrigin::Mobj(fog), SFX_TELEPT);
                            let an: Angle = g.world.thinkers[m].angle;
                            fog = spawn_mobj(
                                g,
                                g.world.thinkers[m].x + an.cos() * 20,
                                g.world.thinkers[m].y + an.sin() * 20,
                                g.world.thinkers[thing].z,
                                MobjKind::Tfog,
                            );
                            s_start_sound(g, SoundOrigin::Mobj(fog), SFX_TELEPT);
                            if !g.world.thinkers[thing].player.is_none() {
                                g.world.thinkers[thing].reactiontime = 18;
                            }
                            g.world.thinkers[thing].angle = g.world.thinkers[m].angle;
                            g.world.thinkers[thing].momz = Fixed(0);
                            g.world.thinkers[thing].momy = g.world.thinkers[thing].momz;
                            g.world.thinkers[thing].momx = g.world.thinkers[thing].momy;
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
