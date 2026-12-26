//! Damage, death and kills (C: p_inter.c).
use crate::math::geometry::point_to_angle2;
use crate::play::mobj::set_mobj_state;
use crate::play::random::play_random;
use crate::play::sim::Sim;
use crate::play::spawning::spawn_on_floor;
use crate::play::weapons::drop_weapon;
use crate::play::world::World;
use crate::prelude::*;

/// The two kinds of armor.
/// How long a monster stays angry at who hurt it.
const BASE_THRESHOLD: i32 = 100;

/// Counts a kill for the player who did it. Alone, a player gets the credit for all monsters.
fn count_kill(g: &mut Sim, source: Option<MobjRef>, victim: &Mobj) {
    let killer = source.and_then(|source| g.world[source].player);
    let roster = &mut g.world.roster;
    let is_monster = victim.has(MobjFlags::COUNT_KILL);
    if let Some(killer) = killer {
        let killer = &mut roster[killer];
        killer.kill_count += is_monster as i32;
        if let Some(player) = victim.player {
            killer.frags[player.0] += 1;
        }
    } else if !g.rules.netgame && is_monster {
        roster.players[0].kill_count += 1;
    }
    if let Some(player) = victim.player
        && source.is_none()
    {
        roster[player].frags[player.0] += 1;
    }
}

fn kill_mobj(g: &mut Sim, source: Option<MobjRef>, target: MobjRef) {
    let thing = &mut g.world[target];
    let info = thing.info();
    thing
        .flags
        .remove(MobjFlags::SHOOTABLE | MobjFlags::FLOAT | MobjFlags::SKULL_FLY);
    if thing.kind != MobjKind::Skull {
        thing.flags.remove(MobjFlags::NO_GRAVITY);
    }
    thing.flags |= MobjFlags::CORPSE | MobjFlags::DROP_OFF;
    thing.height >>= 2;
    let victim = *thing;
    count_kill(g, source, &victim);
    if let Some(player) = victim.player {
        g.world[target].flags.remove(MobjFlags::SOLID);
        g.world[player].player_state = PlayerState::Dead;
        drop_weapon(g, player);
        if player.0 == g.rules.console_player {
            // the game ticker closes the automap after this tic
            g.requests.stop_automap = true;
        }
    }
    let is_gibbed = victim.health < -info.spawn_health && info.gib_state.is_some();
    let state = if is_gibbed {
        info.gib_state
    } else {
        info.death_state
    };
    set_mobj_state(g, target, state);
    let tics = play_random(g) & 3;
    let thing = &mut g.world[target];
    thing.shorten_state(tics);
    let (x, y) = (thing.x, thing.y);

    let item = match victim.kind {
        _ if g.edition.version == GameVersion::Chex => return,
        MobjKind::Wolfss | MobjKind::Possessed => MobjKind::Clip,
        MobjKind::Shotguy => MobjKind::Shotgun,
        MobjKind::Chainguy => MobjKind::Chaingun,
        _ => return,
    };
    let item = spawn_on_floor(g, x, y, item);
    g.world[item].flags |= MobjFlags::DROPPED;
}

/// Pushes `target` away from what hit it.
fn push_back(g: &mut Sim, target: MobjRef, inflictor: MobjRef, damage: i32) {
    let (thing, from) = (&g.world[target], &g.world[inflictor]);
    let mut angle = point_to_angle2(from.x, from.y, thing.x, thing.y);
    let mut thrust = FRACUNIT / 8 * 100 * damage / thing.info().mass;
    if damage < 40
        && damage > thing.health
        && thing.z - from.z > Fixed::from_int(64)
        && play_random(g) & 1 != 0
    {
        // sometimes falls forward from a height
        angle += ANG180;
        thrust *= 4;
    }
    g.world[target].push(angle, thrust);
}

/// The damage that is left for a player after cheats, powers and armor; `None` if it is prevented.
fn hurt_player(
    world: &mut World,
    player: PlayerRef,
    source: Option<MobjRef>,
    mut damage: i32,
) -> Option<i32> {
    let body = world.player_mobj(player);
    let sector = world.level.sector_at(body.subsector);
    if sector.special == SectorSpecial::DAMAGE_20_AND_EXIT {
        // this sector ends the level, the player must survive until then
        damage = damage.min(body.health - 1);
    }
    let p = &mut world[player];
    let is_protected =
        p.cheats.intersects(CheatFlags::GOD_MODE) || p.powers[PowerType::Invulnerability] != 0;
    if is_protected && damage < 1000 {
        return None;
    }
    let damage = p.absorb(damage);
    p.health = (p.health - damage).max(0);
    p.attacker = source;
    p.damage_count = (p.damage_count + damage).min(100);
    Some(damage)
}

/// Hurts `target`. `inflictor` is what hit it (the attacker or a missile) and `source` who is to blame; both are
/// none for damage by the level.
pub fn damage_mobj(
    g: &mut Sim,
    target: MobjRef,
    inflictor: Option<MobjRef>,
    source: Option<MobjRef>,
    mut damage: i32,
) {
    let thing = &mut g.world[target];
    if !thing.has(MobjFlags::SHOOTABLE) || thing.health <= 0 {
        return;
    }
    if thing.has(MobjFlags::SKULL_FLY) {
        thing.stop();
    }
    let player = thing.player;
    let is_pushed = !thing.has(MobjFlags::NO_CLIP);
    if player.is_some() && g.rules.skill == Skill::Baby {
        damage >>= 1;
    }
    let attacker = source.and_then(|source| g.world[source].player);
    // a chainsaw does not push its victims away
    let is_sawed = attacker.is_some_and(|p| g.world[p].ready_weapon == WeaponType::Chainsaw);
    if let Some(inflictor) = inflictor
        && is_pushed
        && !is_sawed
    {
        push_back(g, target, inflictor, damage);
    }
    if let Some(player) = player {
        match hurt_player(g.world, player, source, damage) {
            Some(left) => damage = left,
            None => return,
        }
    }
    let thing = &mut g.world[target];
    let info = thing.info();
    thing.health -= damage;
    if thing.health <= 0 {
        kill_mobj(g, source, target);
        return;
    }
    if play_random(g) < info.pain_chance && !g.world[target].has(MobjFlags::SKULL_FLY) {
        g.world[target].flags |= MobjFlags::JUST_HIT;
        set_mobj_state(g, target, info.pain_state);
    }
    g.world[target].reaction_time = 0;
    if let Some(source) = source {
        turn_against(g, target, source);
    }
}

/// Makes a thing go after who hurt it, unless it is still angry at someone else.
fn turn_against(g: &mut Sim, mo: MobjRef, attacker: MobjRef) {
    let is_vile = g.world[attacker].kind == MobjKind::Vile;
    let thing = &mut g.world[mo];
    let is_free = thing.threshold == 0 || thing.kind == MobjKind::Vile;
    if !is_free || attacker == mo || is_vile {
        return;
    }
    thing.target = Some(attacker);
    thing.threshold = BASE_THRESHOLD;
    let info = thing.info();
    if thing.state == info.spawn_state && info.see_state.is_some() {
        set_mobj_state(g, mo, info.see_state);
    }
}
