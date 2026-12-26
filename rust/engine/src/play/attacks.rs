//! The attacks of monsters (C: p_enemy.c).
use crate::game::random::{play_random, random_difference};
use crate::play::blockmap::{approximate_distance, block_things_iterator};
use crate::play::damage::damage_mobj;
use crate::play::missiles::spawn_missile;
use crate::play::mobj::set_mobj_state;
use crate::play::monsters::{chase, face, face_target, fall, is_in_melee_range};
use crate::play::movement::{MAX_RADIUS, check_position, try_move};
use crate::play::shooting::{MISSILE_RANGE, aim_line_attack, line_attack, radius_attack};
use crate::play::sight::check_sight;
use crate::play::sim::Sim;
use crate::play::spawning::{spawn_mobj, spawn_puff};
use crate::prelude::*;
use crate::render::view::point_to_angle2;
use crate::sound::channels::mobj_sound;

/// How far the missile of a Revenant turns in a step.
const TRACE_ANGLE: Angle = Angle(0xc000000);
/// The angle between the shots of a Mancubus.
const FAT_SPREAD: Angle = Angle(ANG90.0 / 8);
const SKULL_SPEED: Fixed = Fixed::from_int(20);
/// With more skulls than this in the level, a Pain Elemental spits no new ones.
const MAX_SKULLS: usize = 20;
/// How far the fire of an Arch-vile is from its victim.
const FIRE_DISTANCE: Fixed = Fixed::from_int(24);

/// Fires a bullet, not quite in the direction of `angle`.
fn shoot(g: &mut Sim, mo: MobjRef, angle: Angle, slope: Fixed) {
    let angle = angle + Angle((random_difference(g) << 20) as u32);
    let damage = (play_random(g) % 5 + 1) * 3;
    line_attack(g, mo, angle, MISSILE_RANGE, slope, damage);
}
/// Bites or hits: a throw of a die with so many sides, times `strength`.
fn hit(g: &mut Sim, mo: MobjRef, target: MobjRef, sides: i32, strength: i32) {
    let damage = (play_random(g) % sides + 1) * strength;
    damage_mobj(g, target, Some(mo), Some(mo), damage);
}
/// Turns to the target and fires a missile at it.
pub fn fire_missile(g: &mut Sim, mo: MobjRef, kind: MobjKind) {
    if let Some(target) = g.world.thinkers.target_of(mo) {
        face(g, mo, target);
        spawn_missile(g, mo, target, kind);
    }
}

/// The pistol of a zombie.
pub fn pos_attack(g: &mut Sim, mo: MobjRef) {
    let Some(target) = g.world.thinkers.target_of(mo) else {
        return;
    };
    face(g, mo, target);
    let angle = g.world[mo].angle;
    let slope = aim_line_attack(g, mo, angle, MISSILE_RANGE).slope;
    mobj_sound(g, mo, Sfx::Pistol);
    shoot(g, mo, angle, slope);
}
/// A shotgun with so many bullets; the chaingun has one.
pub fn shotgun_attack(g: &mut Sim, mo: MobjRef, bullets: usize) {
    let Some(target) = g.world.thinkers.target_of(mo) else {
        return;
    };
    mobj_sound(g, mo, Sfx::Shotgn);
    face(g, mo, target);
    let angle = g.world[mo].angle;
    let slope = aim_line_attack(g, mo, angle, MISSILE_RANGE).slope;
    for _ in 0..bullets {
        shoot(g, mo, angle, slope);
    }
}
/// Goes on shooting while the target can be seen, and with a chance of `chance` in 256 anyway.
pub fn refire(g: &mut Sim, mo: MobjRef, chance: i32) {
    face_target(g, mo);
    if play_random(g) < chance {
        return;
    }
    let target = g.world.thinkers.target_of(mo);
    if !target.is_some_and(|target| g.world[target].health > 0 && check_sight(g, mo, target)) {
        set_mobj_state(g, mo, g.world[mo].info().see_state);
    }
}

pub fn troop_attack(g: &mut Sim, mo: MobjRef) {
    let Some(target) = g.world.thinkers.target_of(mo) else {
        return;
    };
    face(g, mo, target);
    if is_in_melee_range(g, mo) {
        mobj_sound(g, mo, Sfx::Claw);
        hit(g, mo, target, 8, 3);
    } else {
        spawn_missile(g, mo, target, MobjKind::Troopshot);
    }
}
pub fn sarg_attack(g: &mut Sim, mo: MobjRef) {
    let Some(target) = g.world.thinkers.target_of(mo) else {
        return;
    };
    face(g, mo, target);
    if is_in_melee_range(g, mo) {
        hit(g, mo, target, 10, 4);
    }
}
pub fn head_attack(g: &mut Sim, mo: MobjRef) {
    let Some(target) = g.world.thinkers.target_of(mo) else {
        return;
    };
    face(g, mo, target);
    if is_in_melee_range(g, mo) {
        hit(g, mo, target, 6, 10);
    } else {
        spawn_missile(g, mo, target, MobjKind::Headshot);
    }
}
pub fn bruiser_attack(g: &mut Sim, mo: MobjRef) {
    let Some(target) = g.world.thinkers.target_of(mo) else {
        return;
    };
    if is_in_melee_range(g, mo) {
        mobj_sound(g, mo, Sfx::Claw);
        hit(g, mo, target, 8, 10);
    } else {
        spawn_missile(g, mo, target, MobjKind::Bruisershot);
    }
}

pub fn skel_missile(g: &mut Sim, mo: MobjRef) {
    let Some(target) = g.world.thinkers.target_of(mo) else {
        return;
    };
    face(g, mo, target);
    // the missile starts higher than others
    let raise = Fixed::from_int(16);
    g.world[mo].z += raise;
    let missile = spawn_missile(g, mo, target, MobjKind::Tracer);
    g.world[mo].z -= raise;
    let missile = &mut g.world[missile];
    missile.x += missile.mom_x;
    missile.y += missile.mom_y;
    missile.tracer = Some(target);
}
/// A Revenant's missile leaves smoke, and turns after its target.
pub fn trace(g: &mut Sim, mo: MobjRef) {
    if g.world.gametic & 3 != 0 {
        return;
    }
    let missile = g.world[mo];
    spawn_puff(g, missile.x, missile.y, missile.z, false);
    let (x, y) = (missile.x - missile.mom_x, missile.y - missile.mom_y);
    let smoke = spawn_mobj(g, x, y, missile.z, MobjKind::Smoke);
    let tics = play_random(g) & 3;
    let smoke = &mut g.world[smoke];
    smoke.mom_z = FRACUNIT;
    smoke.shorten_state(tics);

    let Some(target) = missile.tracer.map(|target| g.world[target]) else {
        return;
    };
    if target.health <= 0 {
        return;
    }
    let exact = point_to_angle2(missile.x, missile.y, target.x, target.y);
    let mut angle = missile.angle;
    if exact != angle {
        if exact - angle > ANG180 {
            angle = angle - TRACE_ANGLE;
            if exact - angle < ANG180 {
                angle = exact;
            }
        } else {
            angle += TRACE_ANGLE;
            if exact - angle > ANG180 {
                angle = exact;
            }
        }
    }
    let speed = missile.info().speed;
    let distance = approximate_distance(target.x - missile.x, target.y - missile.y);
    let tics = (distance / speed).0.max(1);
    let slope = (target.z + Fixed::from_int(40) - missile.z) / tics;
    let missile = &mut g.world[mo];
    missile.angle = angle;
    missile.thrust_to(angle, Fixed(speed));
    if slope < missile.mom_z {
        missile.mom_z -= FRACUNIT / 8;
    } else {
        missile.mom_z += FRACUNIT / 8;
    }
}
pub fn skel_whoosh(g: &mut Sim, mo: MobjRef) {
    if let Some(target) = g.world.thinkers.target_of(mo) {
        face(g, mo, target);
        mobj_sound(g, mo, Sfx::Skeswg);
    }
}
pub fn skel_fist(g: &mut Sim, mo: MobjRef) {
    let Some(target) = g.world.thinkers.target_of(mo) else {
        return;
    };
    face(g, mo, target);
    if is_in_melee_range(g, mo) {
        mobj_sound(g, mo, Sfx::Skepch);
        hit(g, mo, target, 10, 6);
    }
}

/// Whether an Arch-vile about to step to `(x, y)` can raise the thing: a corpse that has room to stand up.
fn can_raise(g: &mut Sim, mo: MobjRef, x: Fixed, y: Fixed) -> bool {
    let corpse = &mut g.world[mo];
    let info = corpse.info();
    if !corpse.has(MobjFlags::CORPSE) || corpse.tics != -1 || info.raise_state.is_none() {
        return false;
    }
    let reach = info.radius + MobjKind::Vile.info().radius;
    if (corpse.x - x).abs() > reach || (corpse.y - y).abs() > reach {
        return false;
    }
    corpse.stop_sliding();
    corpse.height <<= 2;
    let (x, y) = (corpse.x, corpse.y);
    let (fits, _) = check_position(g, mo, x, y);
    g.world[mo].height >>= 2;
    fits
}
fn find_corpse(g: &mut Sim, x: Fixed, y: Fixed) -> Option<MobjRef> {
    let reach = MAX_RADIUS * 2;
    let level = &g.world.level;
    let columns = level.block_column(x - reach)..=level.block_column(x + reach);
    let rows = level.block_row(y - reach)..=level.block_row(y + reach);
    let mut corpse = None;
    for column in columns {
        for row in rows.clone() {
            block_things_iterator(g, column, row, |g, mo| {
                if can_raise(g, mo, x, y) {
                    corpse = Some(mo);
                }
                corpse.is_none()
            });
            if corpse.is_some() {
                return corpse;
            }
        }
    }
    None
}
/// Chases, but stops to raise the dead.
pub fn vile_chase(g: &mut Sim, mo: MobjRef) {
    let thing = g.world[mo];
    let corpse = thing.move_dir.and_then(|direction| {
        let (dx, dy) = direction.step(thing.info().speed);
        let (x, y) = (thing.x + dx, thing.y + dy);
        find_corpse(g, x, y)
    });
    let Some(corpse) = corpse else {
        chase(g, mo);
        return;
    };
    face(g, mo, corpse);
    set_mobj_state(g, mo, Some(StateId::VileHeal1));
    mobj_sound(g, corpse, Sfx::Slop);
    let info = g.world[corpse].info();
    set_mobj_state(g, corpse, info.raise_state);
    let monster = &mut g.world[corpse];
    monster.height <<= 2;
    monster.flags = info.flags;
    monster.health = info.spawn_health;
    monster.target = None;
}
/// The Arch-vile's fire, with its sound.
pub fn burn(g: &mut Sim, mo: MobjRef, sound: Sfx) {
    mobj_sound(g, mo, sound);
    fire(g, mo);
}
/// Keeps the fire in front of the victim while the Arch-vile sees it.
pub fn fire(g: &mut Sim, mo: MobjRef) {
    let Some(victim) = g.world[mo].tracer else {
        return;
    };
    let Some(vile) = g.world.thinkers.target_of(mo) else {
        return;
    };
    if !check_sight(g, vile, victim) {
        return;
    }
    let victim = g.world[victim];
    g.world.unlink_mobj(mo);
    let fire = &mut g.world[mo];
    fire.x = victim.x + FIRE_DISTANCE * victim.angle.cos();
    fire.y = victim.y + FIRE_DISTANCE * victim.angle.sin();
    fire.z = victim.z;
    g.world.link_mobj(mo);
}
pub fn vile_target(g: &mut Sim, mo: MobjRef) {
    let Some(target) = g.world.thinkers.target_of(mo) else {
        return;
    };
    face(g, mo, target);
    let Mobj { x, z, .. } = g.world[target];
    // vanilla bug, kept: the fire starts at (x, x)
    let flame = spawn_mobj(g, x, x, z, MobjKind::Fire);
    g.world[mo].tracer = Some(flame);
    g.world[flame].target = Some(mo);
    g.world[flame].tracer = Some(target);
    fire(g, flame);
}
pub fn vile_attack(g: &mut Sim, mo: MobjRef) {
    let Some(target) = g.world.thinkers.target_of(mo) else {
        return;
    };
    face(g, mo, target);
    if !check_sight(g, mo, target) {
        return;
    }
    mobj_sound(g, mo, Sfx::Barexp);
    damage_mobj(g, target, Some(mo), Some(mo), 20);
    let victim = &mut g.world[target];
    victim.mom_z = Fixed::from_int(1000) / victim.info().mass;
    let (x, y) = (victim.x, victim.y);
    let Mobj { angle, tracer, .. } = g.world[mo];
    let Some(flame) = tracer else {
        return;
    };
    let fire = &mut g.world[flame];
    fire.x = x - FIRE_DISTANCE * angle.cos();
    fire.y = y - FIRE_DISTANCE * angle.sin();
    radius_attack(g, flame, Some(mo), 70);
}

/// Fires a missile of a Mancubus that goes past the target, by the angle `turn`.
fn fire_beside(g: &mut Sim, mo: MobjRef, target: MobjRef, turn: Angle) {
    let missile = spawn_missile(g, mo, target, MobjKind::Fatshot);
    let missile = &mut g.world[missile];
    missile.angle += turn;
    missile.thrust_to(missile.angle, Fixed(missile.info().speed));
}
pub fn fat_raise(g: &mut Sim, mo: MobjRef) {
    face_target(g, mo);
    mobj_sound(g, mo, Sfx::Manatk);
}
/// Turns by `turn`, and fires at the target and beside it.
fn fat_attack(g: &mut Sim, mo: MobjRef, turn: Angle, beside: Angle) {
    face_target(g, mo);
    let thing = &mut g.world[mo];
    thing.angle += turn;
    let Some(target) = g.world.thinkers.target_of(mo) else {
        return;
    };
    spawn_missile(g, mo, target, MobjKind::Fatshot);
    fire_beside(g, mo, target, beside);
}
pub fn fat_attack1(g: &mut Sim, mo: MobjRef) {
    fat_attack(g, mo, FAT_SPREAD, FAT_SPREAD);
}
pub fn fat_attack2(g: &mut Sim, mo: MobjRef) {
    fat_attack(g, mo, -FAT_SPREAD, -(FAT_SPREAD * 2));
}
/// Fires on both sides of the target.
pub fn fat_attack3(g: &mut Sim, mo: MobjRef) {
    face_target(g, mo);
    let Some(target) = g.world.thinkers.target_of(mo) else {
        return;
    };
    fire_beside(g, mo, target, -(FAT_SPREAD / 2));
    fire_beside(g, mo, target, FAT_SPREAD / 2);
}

/// A skull flies at its target.
pub fn skull_attack(g: &mut Sim, mo: MobjRef) {
    let Some(target) = g.world.thinkers.target_of(mo) else {
        return;
    };
    let skull = &mut g.world[mo];
    skull.flags |= MobjFlags::SKULL_FLY;
    if let Some(sound) = skull.info().attack_sound {
        mobj_sound(g, mo, sound);
    }
    face(g, mo, target);
    let target = g.world[target];
    let skull = &mut g.world[mo];
    skull.thrust_to(skull.angle, SKULL_SPEED);
    let distance = approximate_distance(target.x - skull.x, target.y - skull.y);
    let tics = (distance.0 / SKULL_SPEED.0).max(1);
    skull.mom_z = (target.z + target.height.sar(1) - skull.z) / tics;
}
/// A Pain Elemental spits a skull, which dies at once if there is no room for it.
fn spit_skull(g: &mut Sim, mo: MobjRef, angle: Angle) {
    let mobjs = g.world.thinkers.live_mobjs();
    let skulls = mobjs.filter(|(_, mobj)| mobj.kind == MobjKind::Skull);
    if skulls.count() > MAX_SKULLS {
        return;
    }
    let thing = &g.world[mo];
    let radii = thing.info().radius + MobjKind::Skull.info().radius;
    let distance = Fixed::from_int(4) + radii * 3 / 2;
    let x = thing.x + distance * angle.cos();
    let y = thing.y + distance * angle.sin();
    let z = thing.z + Fixed::from_int(8);
    let target = thing.target;
    let skull = spawn_mobj(g, x, y, z, MobjKind::Skull);
    if !try_move(g, skull, x, y).moved {
        damage_mobj(g, skull, Some(mo), Some(mo), 10000);
        return;
    }
    g.world[skull].target = target;
    skull_attack(g, skull);
}
pub fn pain_attack(g: &mut Sim, mo: MobjRef) {
    if let Some(target) = g.world.thinkers.target_of(mo) {
        face(g, mo, target);
        spit_skull(g, mo, g.world[mo].angle);
    }
}
pub fn pain_die(g: &mut Sim, mo: MobjRef) {
    fall(g, mo);
    for turn in [ANG90, ANG180, ANG270] {
        spit_skull(g, mo, g.world[mo].angle + turn);
    }
}

pub fn explode(g: &mut Sim, mo: MobjRef) {
    radius_attack(g, mo, g.world[mo].target, 128);
}
