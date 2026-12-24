//! Teleporters (C: p_telept.c).
use crate::p_map::teleport_move;
use crate::p_mobj::spawn_mobj;
use crate::s_sound::{s_start_sound, SoundOrigin};
use crate::sim::Sim;
use crate::types::*;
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
            let exit = g.world.thinkers.live_mobjs().find(|(_, mobj)| {
                mobj.type_0 == MobjKind::Teleportman && g.world.level[mobj.subsector].sector.0 == i
            });
            if let Some((m, _)) = exit {
                let oldx: Fixed = g.world.thinkers[thing].x;
                let oldy: Fixed = g.world.thinkers[thing].y;
                let oldz: Fixed = g.world.thinkers[thing].z;
                if !teleport_move(g, thing, g.world.thinkers[m].x, g.world.thinkers[m].y) {
                    return false;
                }
                if g.doomstat.gameversion != GameVersion::Final {
                    g.world.thinkers[thing].z = g.world.thinkers[thing].floorz;
                }
                if let Some(player) = g.world.thinkers[thing].player {
                    let player = &mut g.world.roster[player];
                    player.viewz = g.world.thinkers[thing].z + player.viewheight;
                }
                let mut fog: MobjRef = spawn_mobj(g, oldx, oldy, oldz, MobjKind::Tfog);
                s_start_sound(g, SoundOrigin::Mobj(fog), Sfx::Telept);
                let an: Angle = g.world.thinkers[m].angle;
                fog = spawn_mobj(
                    g,
                    g.world.thinkers[m].x + an.cos() * 20,
                    g.world.thinkers[m].y + an.sin() * 20,
                    g.world.thinkers[thing].z,
                    MobjKind::Tfog,
                );
                s_start_sound(g, SoundOrigin::Mobj(fog), Sfx::Telept);
                if g.world.thinkers[thing].player.is_some() {
                    g.world.thinkers[thing].reactiontime = 18;
                }
                g.world.thinkers[thing].angle = g.world.thinkers[m].angle;
                g.world.thinkers[thing].momz = Fixed(0);
                g.world.thinkers[thing].momy = g.world.thinkers[thing].momz;
                g.world.thinkers[thing].momx = g.world.thinkers[thing].momy;
                return true;
            }
        }
        i += 1;
    }
    false
}
