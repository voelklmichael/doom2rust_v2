//! Teleporters (C: p_telept.c).
use crate::play::mobj::spawn_mobj;
use crate::play::movement::teleport_move;
use crate::play::sim::Sim;
use crate::play::specials::TaggedSectors;
use crate::play::world::World;
use crate::sound::channels::{SoundOrigin, s_start_sound};
use crate::types::*;

/// Where teleporters with `tag` lead: the first teleport destination thing in the first of those
/// sectors that has one.
fn destination(world: &World, tag: i32) -> Option<MobjRef> {
    let mut tagged = TaggedSectors::new(tag);
    while let Some(sector) = tagged.next(&world.level) {
        let exit = world.thinkers.live_mobjs().find(|(_, mobj)| {
            mobj.kind == MobjKind::Teleportman && world.level[mobj.subsector].sector == sector
        });
        if let Some((exit, _)) = exit {
            return Some(exit);
        }
    }
    None
}

/// Teleports `thing`, which crosses a line with `tag`; false if it stays.
pub fn ev_teleport(g: &mut Sim, tag: i32, from_behind: bool, thing: MobjRef) -> bool {
    // missiles fly over teleporters, and the back side lets one step off them
    if g.world.thinkers[thing].flags.intersects(MobjFlags::MISSILE) || from_behind {
        return false;
    }
    let Some(exit) = destination(g.world, tag) else {
        return false;
    };
    let &Mobj {
        x: oldx,
        y: oldy,
        z: oldz,
        ..
    } = &g.world.thinkers[thing];
    let &Mobj { x, y, .. } = &g.world.thinkers[exit];
    if !teleport_move(g, thing, x, y) {
        return false;
    }
    let mobj = &mut g.world.thinkers[thing];
    if g.edition.version != GameVersion::Final {
        mobj.z = mobj.floorz;
    }
    if let Some(player) = mobj.player {
        let z = mobj.z;
        let player = &mut g.world.roster[player];
        player.viewz = z + player.viewheight;
    }
    let fog = spawn_mobj(g, oldx, oldy, oldz, MobjKind::Tfog);
    s_start_sound(g, SoundOrigin::Mobj(fog), Sfx::Telept);
    let &Mobj { x, y, angle, .. } = &g.world.thinkers[exit];
    let z = g.world.thinkers[thing].z;
    let fog = spawn_mobj(
        g,
        x + angle.cos() * 20,
        y + angle.sin() * 20,
        z,
        MobjKind::Tfog,
    );
    s_start_sound(g, SoundOrigin::Mobj(fog), Sfx::Telept);
    let angle = g.world.thinkers[exit].angle;
    let mobj = &mut g.world.thinkers[thing];
    if mobj.player.is_some() {
        mobj.reactiontime = 18;
    }
    mobj.angle = angle;
    mobj.momx = Fixed(0);
    mobj.momy = Fixed(0);
    mobj.momz = Fixed(0);
    true
}
