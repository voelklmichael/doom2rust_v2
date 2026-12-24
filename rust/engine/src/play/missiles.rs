//! Launching missiles (C: p_mobj.c).
use crate::game::random::{play_random, random_difference};
use crate::play::blockmap::aprox_distance;
use crate::play::mobj::{Mobj, MobjFlags, explode_missile};
use crate::play::movement::try_move;
use crate::play::shooting::aim_line_attack;
use crate::play::sim::Sim;
use crate::play::spawning::spawn_mobj;
use crate::prelude::*;
use crate::render::view::point_to_angle2;
use crate::sound::channels::{SoundOrigin, start_sound};

/// How far a player's missile looks for a target.
pub const AIM_RANGE: Fixed = Fixed::from_int(16 * 64);

/// How far to the side it looks if there is none straight ahead.
const AIM_SIDE: Angle = Angle(1 << 26);

/// Moves a new missile a bit forward, so that it explodes if it starts in something.
pub fn check_missile_spawn(g: &mut Sim, mo: MobjRef) {
    let tics = play_random(g) & 3;
    let missile = &mut g.world[mo];
    missile.shorten_state(tics);
    missile.x += missile.mom_x.sar(1);
    missile.y += missile.mom_y.sar(1);
    missile.z += missile.mom_z.sar(1);
    let (x, y) = (missile.x, missile.y);
    if !try_move(g, mo, x, y).moved {
        explode_missile(g, mo);
    }
}

/// A mobj to stand in for a missing target (position 0/0/0, no flags), like vanilla's static `dummy_mobj`.
#[allow(deprecated)]
pub fn subst_null_mobj(g: &mut Sim, mo: Option<MobjRef>) -> MobjRef {
    if let Some(mo) = g.world.thinkers.current(mo) {
        return mo;
    }
    let dummy = g.world.thinkers.current(g.world.thinkers.dummy_mobj);
    let dummy = dummy.unwrap_or_else(|| g.world.thinkers.store_mobj(Mobj::default()));
    g.world.thinkers.dummy_mobj = Some(dummy);
    let thing = &mut g.world[dummy];
    thing.x = Fixed(0);
    thing.y = Fixed(0);
    thing.z = Fixed(0);
    thing.flags = MobjFlags::empty();
    dummy
}

/// A missile that leaves `source` at the height of its hands, with its sound.
fn launch(g: &mut Sim, source: MobjRef, kind: MobjKind) -> MobjRef {
    let Mobj { x, y, z, .. } = g.world[source];
    let mo = spawn_mobj(g, x, y, z + 32 * FRACUNIT, kind);
    if let Some(sound) = kind.info().see_sound {
        start_sound(g, SoundOrigin::Mobj(mo), sound);
    }
    g.world[mo].target = Some(source);
    mo
}

/// A monster fires at `dest`.
pub fn spawn_missile(g: &mut Sim, source: MobjRef, dest: MobjRef, kind: MobjKind) -> MobjRef {
    let mo = launch(g, source, kind);
    let (from, to) = (g.world[source], g.world[dest]);
    let mut angle = point_to_angle2(from.x, from.y, to.x, to.y);
    if to.has(MobjFlags::SHADOW) {
        // hard to see, hard to hit
        angle = angle.wrapping_add(Angle((random_difference(g) << 20) as u32));
    }
    let speed = kind.missile_speed(g.rules.fast_monsters);
    let distance = aprox_distance(to.x - from.x, to.y - from.y);
    let tics = (distance.0 / speed.0).max(1);
    let missile = &mut g.world[mo];
    missile.angle = angle;
    missile.thrust_to(angle, speed);
    missile.mom_z = (to.z - from.z) / tics;
    check_missile_spawn(g, mo);
    mo
}

/// Where a player's shot looks for a target: ahead, and a bit to either side.
pub fn aim_angles(ahead: Angle) -> [Angle; 3] {
    [ahead, ahead + AIM_SIDE, ahead - AIM_SIDE]
}

/// A player fires ahead, or at something a bit to the side of that.
pub fn spawn_player_missile(g: &mut Sim, source: MobjRef, kind: MobjKind) {
    let ahead = g.world[source].angle;
    let mut aimed = None;
    for angle in aim_angles(ahead) {
        let aim = aim_line_attack(g, source, angle, AIM_RANGE);
        if aim.target.is_some() {
            aimed = Some((angle, aim.slope));
            break;
        }
    }
    let (angle, slope) = aimed.unwrap_or((ahead, Fixed(0)));

    let mo = launch(g, source, kind);
    let speed = Fixed(kind.info().speed);
    let missile = &mut g.world[mo];
    missile.angle = angle;
    missile.thrust_to(angle, speed);
    missile.mom_z = speed * slope;
    check_missile_spawn(g, mo);
}
