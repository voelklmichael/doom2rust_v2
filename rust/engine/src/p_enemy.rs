//! Monster AI: look, chase, attack and special death actions (C: p_enemy.c).
use crate::g_game::exit_level;
use crate::m_random::p_random;
use crate::p_doors::ev_do_door;
use crate::p_floor::ev_do_floor;
use crate::p_inter::damage_mobj;
use crate::p_map::{
    aim_line_attack, check_position, line_attack, radius_attack, teleport_move, try_move,
};
use crate::p_maputl::{
    aprox_distance, block_things_iterator, set_thing_position, unset_thing_position,
};
use crate::p_mobj::{
    remove_mobj, set_mobj_state, spawn_missile, spawn_mobj, spawn_puff, subst_null_mobj,
};
use crate::p_pspr::action_re_fire;
use crate::sim::Sim;
use crate::types::LineRef;
use crate::types::MobjRef;
use crate::types::SectorRef;
use crate::types::VertexRef;
use crate::types::*;
use serde::{Deserialize, Serialize};

use crate::p_sight::check_sight;
use crate::p_switch::use_special_line;
use crate::r_main::point_to_angle2;
use crate::s_sound::{s_start_sound, SoundOrigin};
pub fn recursive_sound(g: &mut Sim, target: MobjRef, sec: SectorRef, soundblocks: i32) {
    if sec.get(&g.world.level).validcount == g.world.level.validcount
        && sec.get(&g.world.level).soundtraversed <= soundblocks + 1
    {
        return;
    }
    sec.get_mut(&mut g.world.level).validcount = g.world.level.validcount;
    sec.get_mut(&mut g.world.level).soundtraversed = soundblocks + 1;
    sec.get_mut(&mut g.world.level).soundtarget = target;
    for i in 0..sec.get(&g.world.level).linecount {
        let check: LineRef = sec.line(&g.world.level, i);
        if check
            .get(&g.world.level)
            .flags
            .intersects(LineFlags::TWOSIDED)
        {
            let open = g.world.level.line_opening(&mut g.world.traversal, check);
            if open.range > Fixed(0) {
                let other: SectorRef =
                    if g.world.level.sides[check.get(&g.world.level).side(0_usize)].sector == sec {
                        g.world.level.sides[check.get(&g.world.level).side(1)].sector
                    } else {
                        g.world.level.sides[check.get(&g.world.level).side(0)].sector
                    };
                if check
                    .get(&g.world.level)
                    .flags
                    .intersects(LineFlags::SOUNDBLOCK)
                {
                    if soundblocks == 0 {
                        recursive_sound(g, target, other, 1);
                    }
                } else {
                    recursive_sound(g, target, other, soundblocks);
                }
            }
        }
    }
}
pub fn noise_alert(g: &mut Sim, target: MobjRef, emmiter: MobjRef) {
    g.world.level.validcount += 1;
    recursive_sound(
        g,
        target,
        g.world
            .thinkers
            .mobj(emmiter)
            .subsector
            .get(&g.world.level)
            .sector,
        0,
    );
}
pub fn check_melee_range(g: &mut Sim, actor: MobjRef) -> bool {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return false;
    }
    let pl: MobjRef = g.world.thinkers.mobj(actor).target;
    let dist: Fixed = aprox_distance(
        g.world.thinkers.mobj(pl).x - g.world.thinkers.mobj(actor).x,
        g.world.thinkers.mobj(pl).y - g.world.thinkers.mobj(actor).y,
    );
    if dist >= MELEERANGE - 20 * FRACUNIT + g.world.thinkers.mobj(pl).info.get(g.info).radius {
        return false;
    }
    if !check_sight(g, actor, g.world.thinkers.mobj(actor).target) {
        return false;
    }
    true
}
pub fn check_missile_range(g: &mut Sim, actor: MobjRef) -> bool {
    if !check_sight(g, actor, g.world.thinkers.mobj(actor).target) {
        return false;
    }
    if g.world
        .thinkers
        .mobj(actor)
        .flags
        .intersects(MobjFlags::JUSTHIT)
    {
        g.world
            .thinkers
            .mobj_mut(actor)
            .flags
            .remove(MobjFlags::JUSTHIT);
        return true;
    }
    if g.world.thinkers.mobj(actor).reactiontime != 0 {
        return false;
    }
    let mut dist: Fixed = (aprox_distance(
        g.world.thinkers.mobj(actor).x
            - g.world.thinkers.mobj(g.world.thinkers.mobj(actor).target).x,
        g.world.thinkers.mobj(actor).y
            - g.world.thinkers.mobj(g.world.thinkers.mobj(actor).target).y,
    )) - 64 * FRACUNIT;
    if g.world.thinkers.mobj(actor).info.get(g.info).meleestate == 0 {
        dist -= 128 * FRACUNIT;
    }
    dist >>= 16;
    if g.world.thinkers.mobj(actor).type_0 == MobjKind::Vile && dist > Fixed(14 * 64) {
        return false;
    }
    if g.world.thinkers.mobj(actor).type_0 == MobjKind::Undead {
        if dist < Fixed(196) {
            return false;
        }
        dist >>= 1;
    }
    if g.world.thinkers.mobj(actor).type_0 == MobjKind::Cyborg
        || g.world.thinkers.mobj(actor).type_0 == MobjKind::Spider
        || g.world.thinkers.mobj(actor).type_0 == MobjKind::Skull
    {
        dist >>= 1;
    }
    if dist > Fixed(200) {
        dist = Fixed(200);
    }
    if g.world.thinkers.mobj(actor).type_0 == MobjKind::Cyborg && dist > Fixed(160) {
        dist = Fixed(160);
    }
    p_random(g) >= dist.0
}
pub fn p_move(g: &mut Sim, actor: MobjRef) -> bool {
    let movedir = g.world.thinkers.mobj(actor).movedir;
    if movedir == Dirtype::Nodir {
        return false;
    }
    let tryx: Fixed = g.world.thinkers.mobj(actor).x
        + (g.world.thinkers.mobj(actor).info.get(g.info).speed) * XSPEED[movedir as usize];
    let tryy: Fixed = g.world.thinkers.mobj(actor).y
        + (g.world.thinkers.mobj(actor).info.get(g.info).speed) * YSPEED[movedir as usize];
    let mut attempt = try_move(g, actor, tryx, tryy);
    let try_ok = attempt.moved;
    if !try_ok {
        if g.world
            .thinkers
            .mobj(actor)
            .flags
            .intersects(MobjFlags::FLOAT)
            && attempt.floatok
        {
            if g.world.thinkers.mobj(actor).z < attempt.clip.floorz {
                g.world.thinkers.mobj_mut(actor).z += FLOATSPEED;
            } else {
                g.world.thinkers.mobj_mut(actor).z -= FLOATSPEED;
            }
            g.world.thinkers.mobj_mut(actor).flags |= MobjFlags::INFLOAT;
            return true;
        }
        if attempt.clip.numspechit == 0 {
            return false;
        }
        g.world.thinkers.mobj_mut(actor).movedir = Dirtype::Nodir;
        let mut good: bool = false;
        while attempt.clip.numspechit != 0 {
            attempt.clip.numspechit -= 1;
            let ld: LineRef = attempt.clip.spechit[attempt.clip.numspechit as usize];
            if use_special_line(g, actor, ld, 0) {
                good = true;
            }
        }
        return good;
    } else {
        g.world
            .thinkers
            .mobj_mut(actor)
            .flags
            .remove(MobjFlags::INFLOAT);
    }
    if !g
        .world
        .thinkers
        .mobj(actor)
        .flags
        .intersects(MobjFlags::FLOAT)
    {
        g.world.thinkers.mobj_mut(actor).z = g.world.thinkers.mobj(actor).floorz;
    }
    true
}
pub fn try_walk(g: &mut Sim, actor: MobjRef) -> bool {
    if !p_move(g, actor) {
        return false;
    }
    g.world.thinkers.mobj_mut(actor).movecount = p_random(g) & 15;
    true
}
pub fn new_chase_dir(g: &mut Sim, actor: MobjRef) {
    let mut d: [Dirtype; 3] = [Dirtype::East; 3];
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        panic!("P_NewChaseDir: called with no target");
    }
    let olddir: Dirtype = g.world.thinkers.mobj(actor).movedir;
    let turnaround: Dirtype = OPPOSITE[olddir as usize];
    let deltax: Fixed = g.world.thinkers.mobj(g.world.thinkers.mobj(actor).target).x
        - g.world.thinkers.mobj(actor).x;
    let deltay: Fixed = g.world.thinkers.mobj(g.world.thinkers.mobj(actor).target).y
        - g.world.thinkers.mobj(actor).y;
    if deltax > 10 * FRACUNIT {
        d[1_usize] = Dirtype::East;
    } else if deltax < -10 * FRACUNIT {
        d[1_usize] = Dirtype::West;
    } else {
        d[1_usize] = Dirtype::Nodir;
    }
    if deltay < -10 * FRACUNIT {
        d[2_usize] = Dirtype::South;
    } else if deltay > 10 * FRACUNIT {
        d[2_usize] = Dirtype::North;
    } else {
        d[2_usize] = Dirtype::Nodir;
    }
    if d[1_usize] != Dirtype::Nodir && d[2_usize] != Dirtype::Nodir {
        let south = usize::from(deltay < Fixed(0));
        let east = usize::from(deltax > Fixed(0));
        g.world.thinkers.mobj_mut(actor).movedir = DIAGS[(south << 1) + east];
        if g.world.thinkers.mobj(actor).movedir != turnaround && try_walk(g, actor) {
            return;
        }
    }
    if p_random(g) > 200 || deltay.0.wrapping_abs() > deltax.0.wrapping_abs() {
        d.swap(1, 2);
    }
    if d[1_usize] == turnaround {
        d[1_usize] = Dirtype::Nodir;
    }
    if d[2_usize] == turnaround {
        d[2_usize] = Dirtype::Nodir;
    }
    if d[1_usize] != Dirtype::Nodir {
        g.world.thinkers.mobj_mut(actor).movedir = d[1_usize];
        if try_walk(g, actor) {
            return;
        }
    }
    if d[2_usize] != Dirtype::Nodir {
        g.world.thinkers.mobj_mut(actor).movedir = d[2_usize];
        if try_walk(g, actor) {
            return;
        }
    }
    if olddir != Dirtype::Nodir {
        g.world.thinkers.mobj_mut(actor).movedir = olddir;
        if try_walk(g, actor) {
            return;
        }
    }
    let mut order = COMPASS;
    if p_random(g) & 1 == 0 {
        order.reverse();
    }
    for tdir in order {
        if tdir != turnaround {
            g.world.thinkers.mobj_mut(actor).movedir = tdir;
            if try_walk(g, actor) {
                return;
            }
        }
    }
    if turnaround != Dirtype::Nodir {
        g.world.thinkers.mobj_mut(actor).movedir = turnaround;
        if try_walk(g, actor) {
            return;
        }
    }
    g.world.thinkers.mobj_mut(actor).movedir = Dirtype::Nodir;
}
pub fn look_for_players(g: &mut Sim, actor: MobjRef, allaround: bool) -> bool {
    let mut c: i32 = 0;
    let stop = g.world.thinkers.mobj(actor).lastlook.wrapping_sub(1) & 3;
    loop {
        if g.world.roster.playeringame[g.world.thinkers.mobj(actor).lastlook] {
            c += 1;
            if c - 1 == 2 || g.world.thinkers.mobj(actor).lastlook == stop {
                return false;
            }
            let player: PlayerRef = PlayerRef::from_index(g.world.thinkers.mobj(actor).lastlook);
            if player.get(&g.world.roster).health > 0
                && check_sight(g, actor, player.get(&g.world.roster).mo)
            {
                // a player behind the monster goes unnoticed unless very close
                let mut unnoticed = false;
                if !allaround {
                    let looker = g.world.thinkers.mobj(actor);
                    let target = g.world.thinkers.mobj(player.get(&g.world.roster).mo);
                    let an = point_to_angle2(looker.x, looker.y, target.x, target.y)
                        .wrapping_sub(looker.angle);
                    unnoticed = an > ANG90
                        && an < ANG270
                        && aprox_distance(target.x - looker.x, target.y - looker.y) > MELEERANGE;
                }
                if !unnoticed {
                    g.world.thinkers.mobj_mut(actor).target = player.get(&g.world.roster).mo;
                    return true;
                }
            }
        }
        g.world.thinkers.mobj_mut(actor).lastlook = (g.world.thinkers.mobj(actor).lastlook + 1) & 3;
    }
}
pub fn action_keen_die(g: &mut Sim, mo: MobjRef) {
    let mut junk: Line = Line {
        v1: VertexRef::NONE,
        v2: VertexRef::NONE,
        dx: Fixed(0),
        dy: Fixed(0),
        flags: LineFlags::empty(),
        special: LineSpecial::NONE,
        tag: 0,
        sidenum: [Some(0); 2],
        bbox: [Fixed(0); 4],
        slopetype: Slopetype::Horizontal,
        frontsector: SectorRef::NONE,
        backsector: SectorRef::NONE,
        validcount: 0,
    };
    action_fall(&mut g.world.thinkers, mo);
    let mut ti_th: usize = 0;
    while ti_th < g.world.thinkers.thinkers.len() {
        let th: MobjRef = g.world.thinkers.thinker_mobj(ti_th);
        ti_th += 1;
        if th.is_none() {
            continue;
        }
        if !th.is_none() {
            let mo2: MobjRef = th;
            if mo2 != mo
                && g.world.thinkers.mobj(mo2).type_0 == g.world.thinkers.mobj(mo).type_0
                && g.world.thinkers.mobj(mo2).health > 0
            {
                return;
            }
        }
    }
    junk.tag = 666;
    {
        let line = g.world.level.scratch_line(junk);
        ev_do_door(g, line, DoorKind::Open);
    }
}
pub fn action_look(g: &mut Sim, actor: MobjRef) {
    g.world.thinkers.mobj_mut(actor).threshold = 0;
    let targ: MobjRef = (g
        .world
        .thinkers
        .mobj(actor)
        .subsector
        .get(&g.world.level)
        .sector)
        .get(&g.world.level)
        .soundtarget;
    // a monster waiting in ambush only reacts to a sound if it also sees who made it
    let mut heard = false;
    if !targ.is_none()
        && g.world
            .thinkers
            .mobj(targ)
            .flags
            .intersects(MobjFlags::SHOOTABLE)
    {
        g.world.thinkers.mobj_mut(actor).target = targ;
        heard = !g
            .world
            .thinkers
            .mobj(actor)
            .flags
            .intersects(MobjFlags::AMBUSH)
            || check_sight(g, actor, targ);
    }
    if !heard && !look_for_players(g, actor, false) {
        return;
    }
    if g.world.thinkers.mobj(actor).info.get(g.info).seesound != 0 {
        let sound: SfxId = match g.world.thinkers.mobj(actor).info.get(g.info).seesound {
            36..=38 => [SFX_POSIT1, SFX_POSIT2, SFX_POSIT3][p_random(g) as usize % 3],
            39 | 40 => [SFX_BGSIT1, SFX_BGSIT2][p_random(g) as usize % 2],
            _ => g.world.thinkers.mobj(actor).info.get(g.info).seesound,
        };
        if g.world.thinkers.mobj(actor).type_0 == MobjKind::Spider
            || g.world.thinkers.mobj(actor).type_0 == MobjKind::Cyborg
        {
            s_start_sound(g, SoundOrigin::None, sound);
        } else {
            s_start_sound(g, SoundOrigin::Mobj(actor), sound);
        }
    }
    set_mobj_state(
        g,
        actor,
        g.world.thinkers.mobj(actor).info.get(g.info).seestate,
    );
}
pub fn action_chase(g: &mut Sim, actor: MobjRef) {
    if g.world.thinkers.mobj(actor).reactiontime != 0 {
        g.world.thinkers.mobj_mut(actor).reactiontime -= 1;
    }
    if g.world.thinkers.mobj(actor).threshold != 0 {
        if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target)
            || g.world
                .thinkers
                .mobj(g.world.thinkers.mobj(actor).target)
                .health
                <= 0
        {
            g.world.thinkers.mobj_mut(actor).threshold = 0;
        } else {
            g.world.thinkers.mobj_mut(actor).threshold -= 1;
        }
    }
    let movedir = g.world.thinkers.mobj(actor).movedir;
    if movedir != Dirtype::Nodir {
        g.world.thinkers.mobj_mut(actor).angle &= 7 << 29;
        let delta: i32 = g
            .world
            .thinkers
            .mobj(actor)
            .angle
            .wrapping_sub(Angle((movedir as u32) << 29))
            .signed();
        if delta > 0 {
            g.world.thinkers.mobj_mut(actor).angle =
                g.world.thinkers.mobj(actor).angle.wrapping_sub(ANG90 / 2);
        } else if delta < 0 {
            g.world.thinkers.mobj_mut(actor).angle =
                g.world.thinkers.mobj(actor).angle.wrapping_add(ANG90 / 2);
        }
    }
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target)
        || !g
            .world
            .thinkers
            .mobj(g.world.thinkers.mobj(actor).target)
            .flags
            .intersects(MobjFlags::SHOOTABLE)
    {
        if look_for_players(g, actor, true) {
            return;
        }
        set_mobj_state(
            g,
            actor,
            g.world.thinkers.mobj(actor).info.get(g.info).spawnstate,
        );
        return;
    }
    if g.world
        .thinkers
        .mobj(actor)
        .flags
        .intersects(MobjFlags::JUSTATTACKED)
    {
        g.world
            .thinkers
            .mobj_mut(actor)
            .flags
            .remove(MobjFlags::JUSTATTACKED);
        if g.rules.gameskill != Skill::Nightmare && !g.d_main.fastparm {
            new_chase_dir(g, actor);
        }
        return;
    }
    if g.world.thinkers.mobj(actor).info.get(g.info).meleestate != 0 && check_melee_range(g, actor)
    {
        if g.world.thinkers.mobj(actor).info.get(g.info).attacksound != 0 {
            s_start_sound(
                g,
                SoundOrigin::Mobj(actor),
                g.world.thinkers.mobj(actor).info.get(g.info).attacksound,
            );
        }
        set_mobj_state(
            g,
            actor,
            g.world.thinkers.mobj(actor).info.get(g.info).meleestate,
        );
        return;
    }
    if g.world.thinkers.mobj(actor).info.get(g.info).missilestate != 0
        && !(g.rules.gameskill < Skill::Nightmare
            && !g.d_main.fastparm
            && g.world.thinkers.mobj(actor).movecount != 0)
        && !(!check_missile_range(g, actor))
    {
        set_mobj_state(
            g,
            actor,
            g.world.thinkers.mobj(actor).info.get(g.info).missilestate,
        );
        g.world.thinkers.mobj_mut(actor).flags |= MobjFlags::JUSTATTACKED;
        return;
    }
    if g.rules.netgame
        && g.world.thinkers.mobj(actor).threshold == 0
        && !check_sight(g, actor, g.world.thinkers.mobj(actor).target)
        && look_for_players(g, actor, true)
    {
        return;
    }
    g.world.thinkers.mobj_mut(actor).movecount -= 1;
    if g.world.thinkers.mobj(actor).movecount < 0 || !p_move(g, actor) {
        new_chase_dir(g, actor);
    }
    if g.world.thinkers.mobj(actor).info.get(g.info).activesound != 0 && p_random(g) < 3 {
        s_start_sound(
            g,
            SoundOrigin::Mobj(actor),
            g.world.thinkers.mobj(actor).info.get(g.info).activesound,
        );
    }
}
pub fn action_face_target(g: &mut Sim, actor: MobjRef) {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    g.world
        .thinkers
        .mobj_mut(actor)
        .flags
        .remove(MobjFlags::AMBUSH);
    g.world.thinkers.mobj_mut(actor).angle = point_to_angle2(
        g.world.thinkers.mobj(actor).x,
        g.world.thinkers.mobj(actor).y,
        g.world.thinkers.mobj(g.world.thinkers.mobj(actor).target).x,
        g.world.thinkers.mobj(g.world.thinkers.mobj(actor).target).y,
    );
    if g.world
        .thinkers
        .mobj(g.world.thinkers.mobj(actor).target)
        .flags
        .intersects(MobjFlags::SHADOW)
    {
        g.world.thinkers.mobj_mut(actor).angle = g
            .world
            .thinkers
            .mobj(actor)
            .angle
            .wrapping_add(Angle(((p_random(g) - p_random(g)) << 21) as u32));
    }
}
pub fn action_pos_attack(g: &mut Sim, actor: MobjRef) {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    action_face_target(g, actor);
    let mut angle: i32 = g.world.thinkers.mobj(actor).angle.signed();
    let slope: i32 = aim_line_attack(g, actor, Angle(angle as u32), MISSILERANGE)
        .slope
        .0;
    s_start_sound(g, SoundOrigin::Mobj(actor), SFX_PISTOL);
    angle += (p_random(g) - p_random(g)) << 20;
    let damage: i32 = (p_random(g) % 5 + 1) * 3;
    line_attack(
        g,
        actor,
        Angle(angle as u32),
        MISSILERANGE,
        Fixed(slope),
        damage,
    );
}
pub fn action_s_pos_attack(g: &mut Sim, actor: MobjRef) {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    s_start_sound(g, SoundOrigin::Mobj(actor), SFX_SHOTGN);
    action_face_target(g, actor);
    let bangle: i32 = g.world.thinkers.mobj(actor).angle.signed();
    let slope: i32 = aim_line_attack(g, actor, Angle(bangle as u32), MISSILERANGE)
        .slope
        .0;
    for _ in 0..3 {
        let angle: i32 = bangle + ((p_random(g) - p_random(g)) << 20);
        let damage: i32 = (p_random(g) % 5 + 1) * 3;
        line_attack(
            g,
            actor,
            Angle(angle as u32),
            MISSILERANGE,
            Fixed(slope),
            damage,
        );
    }
}
pub fn action_c_pos_attack(g: &mut Sim, actor: MobjRef) {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    s_start_sound(g, SoundOrigin::Mobj(actor), SFX_SHOTGN);
    action_face_target(g, actor);
    let bangle: i32 = g.world.thinkers.mobj(actor).angle.signed();
    let slope: i32 = aim_line_attack(g, actor, Angle(bangle as u32), MISSILERANGE)
        .slope
        .0;
    let angle: i32 = bangle + ((p_random(g) - p_random(g)) << 20);
    let damage: i32 = (p_random(g) % 5 + 1) * 3;
    line_attack(
        g,
        actor,
        Angle(angle as u32),
        MISSILERANGE,
        Fixed(slope),
        damage,
    );
}
pub fn action_c_pos_refire(g: &mut Sim, actor: MobjRef) {
    action_face_target(g, actor);
    if p_random(g) < 40 {
        return;
    }
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target)
        || g.world
            .thinkers
            .mobj(g.world.thinkers.mobj(actor).target)
            .health
            <= 0
        || !check_sight(g, actor, g.world.thinkers.mobj(actor).target)
    {
        set_mobj_state(
            g,
            actor,
            g.world.thinkers.mobj(actor).info.get(g.info).seestate,
        );
    }
}
pub fn action_spid_refire(g: &mut Sim, actor: MobjRef) {
    action_face_target(g, actor);
    if p_random(g) < 10 {
        return;
    }
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target)
        || g.world
            .thinkers
            .mobj(g.world.thinkers.mobj(actor).target)
            .health
            <= 0
        || !check_sight(g, actor, g.world.thinkers.mobj(actor).target)
    {
        set_mobj_state(
            g,
            actor,
            g.world.thinkers.mobj(actor).info.get(g.info).seestate,
        );
    }
}
pub fn action_bspi_attack(g: &mut Sim, actor: MobjRef) {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    action_face_target(g, actor);
    spawn_missile(
        g,
        actor,
        g.world.thinkers.mobj(actor).target,
        MobjKind::Arachplaz,
    );
}
pub fn action_troop_attack(g: &mut Sim, actor: MobjRef) {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    action_face_target(g, actor);
    if check_melee_range(g, actor) {
        s_start_sound(g, SoundOrigin::Mobj(actor), SFX_CLAW);
        let damage: i32 = (p_random(g) % 8 + 1) * 3;
        damage_mobj(g, g.world.thinkers.mobj(actor).target, actor, actor, damage);
        return;
    }
    spawn_missile(
        g,
        actor,
        g.world.thinkers.mobj(actor).target,
        MobjKind::Troopshot,
    );
}
pub fn action_sarg_attack(g: &mut Sim, actor: MobjRef) {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    action_face_target(g, actor);
    if check_melee_range(g, actor) {
        let damage: i32 = (p_random(g) % 10 + 1) * 4;
        damage_mobj(g, g.world.thinkers.mobj(actor).target, actor, actor, damage);
    }
}
pub fn action_head_attack(g: &mut Sim, actor: MobjRef) {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    action_face_target(g, actor);
    if check_melee_range(g, actor) {
        let damage: i32 = (p_random(g) % 6 + 1) * 10;
        damage_mobj(g, g.world.thinkers.mobj(actor).target, actor, actor, damage);
        return;
    }
    spawn_missile(
        g,
        actor,
        g.world.thinkers.mobj(actor).target,
        MobjKind::Headshot,
    );
}
pub fn action_cyber_attack(g: &mut Sim, actor: MobjRef) {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    action_face_target(g, actor);
    spawn_missile(
        g,
        actor,
        g.world.thinkers.mobj(actor).target,
        MobjKind::Rocket,
    );
}
pub fn action_bruis_attack(g: &mut Sim, actor: MobjRef) {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    if check_melee_range(g, actor) {
        s_start_sound(g, SoundOrigin::Mobj(actor), SFX_CLAW);
        let damage: i32 = (p_random(g) % 8 + 1) * 10;
        damage_mobj(g, g.world.thinkers.mobj(actor).target, actor, actor, damage);
        return;
    }
    spawn_missile(
        g,
        actor,
        g.world.thinkers.mobj(actor).target,
        MobjKind::Bruisershot,
    );
}
pub fn action_skel_missile(g: &mut Sim, actor: MobjRef) {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    action_face_target(g, actor);
    g.world.thinkers.mobj_mut(actor).z += 16 * FRACUNIT;
    let mo: MobjRef = spawn_missile(
        g,
        actor,
        g.world.thinkers.mobj(actor).target,
        MobjKind::Tracer,
    );
    g.world.thinkers.mobj_mut(actor).z -= 16 * FRACUNIT;
    let (momx, momy) = (
        g.world.thinkers.mobj(mo).momx,
        g.world.thinkers.mobj(mo).momy,
    );
    g.world.thinkers.mobj_mut(mo).x += momx;
    g.world.thinkers.mobj_mut(mo).y += momy;
    g.world.thinkers.mobj_mut(mo).tracer = g.world.thinkers.mobj(actor).target;
}
pub fn action_tracer(g: &mut Sim, actor: MobjRef) {
    if g.d_loop.gametic & 3 != 0 {
        return;
    }
    spawn_puff(
        g,
        g.world.thinkers.mobj(actor).x,
        g.world.thinkers.mobj(actor).y,
        g.world.thinkers.mobj(actor).z,
    );
    let th: MobjRef = spawn_mobj(
        g,
        g.world.thinkers.mobj(actor).x - g.world.thinkers.mobj(actor).momx,
        g.world.thinkers.mobj(actor).y - g.world.thinkers.mobj(actor).momy,
        g.world.thinkers.mobj(actor).z,
        MobjKind::Smoke,
    );
    g.world.thinkers.mobj_mut(th).momz = FRACUNIT;
    g.world.thinkers.mobj_mut(th).tics -= p_random(g) & 3;
    if g.world.thinkers.mobj(th).tics < 1 {
        g.world.thinkers.mobj_mut(th).tics = 1;
    }
    let dest: MobjRef = g.world.thinkers.mobj(actor).tracer;
    if dest.is_none() || g.world.thinkers.mobj(dest).health <= 0 {
        return;
    }
    let exact: Angle = point_to_angle2(
        g.world.thinkers.mobj(actor).x,
        g.world.thinkers.mobj(actor).y,
        g.world.thinkers.mobj(dest).x,
        g.world.thinkers.mobj(dest).y,
    );
    if exact != g.world.thinkers.mobj(actor).angle {
        if exact.wrapping_sub(g.world.thinkers.mobj(actor).angle) > ANG180 {
            g.world.thinkers.mobj_mut(actor).angle = g
                .world
                .thinkers
                .mobj(actor)
                .angle
                .wrapping_sub(Angle(TRACEANGLE as u32));
            if exact.wrapping_sub(g.world.thinkers.mobj(actor).angle) < ANG180 {
                g.world.thinkers.mobj_mut(actor).angle = exact;
            }
        } else {
            g.world.thinkers.mobj_mut(actor).angle = g
                .world
                .thinkers
                .mobj(actor)
                .angle
                .wrapping_add(Angle(TRACEANGLE as u32));
            if exact.wrapping_sub(g.world.thinkers.mobj(actor).angle) > ANG180 {
                g.world.thinkers.mobj_mut(actor).angle = exact;
            }
        }
    }
    let fine: Angle = g.world.thinkers.mobj(actor).angle;
    g.world.thinkers.mobj_mut(actor).momx =
        Fixed(g.world.thinkers.mobj(actor).info.get(g.info).speed) * fine.cos();
    g.world.thinkers.mobj_mut(actor).momy =
        Fixed(g.world.thinkers.mobj(actor).info.get(g.info).speed) * fine.sin();
    let mut dist: Fixed = aprox_distance(
        g.world.thinkers.mobj(dest).x - g.world.thinkers.mobj(actor).x,
        g.world.thinkers.mobj(dest).y - g.world.thinkers.mobj(actor).y,
    );
    dist /= g.world.thinkers.mobj(actor).info.get(g.info).speed;
    if dist < Fixed(1) {
        dist = Fixed(1);
    }
    let slope: Fixed = (g.world.thinkers.mobj(dest).z + Fixed(40) * FRACUNIT.0
        - g.world.thinkers.mobj(actor).z)
        / dist.0;
    if slope < g.world.thinkers.mobj(actor).momz {
        g.world.thinkers.mobj_mut(actor).momz -= FRACUNIT / 8;
    } else {
        g.world.thinkers.mobj_mut(actor).momz += FRACUNIT / 8;
    };
}
pub fn action_skel_whoosh(g: &mut Sim, actor: MobjRef) {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    action_face_target(g, actor);
    s_start_sound(g, SoundOrigin::Mobj(actor), SFX_SKESWG);
}
pub fn action_skel_fist(g: &mut Sim, actor: MobjRef) {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    action_face_target(g, actor);
    if check_melee_range(g, actor) {
        let damage: i32 = (p_random(g) % 10 + 1) * 6;
        s_start_sound(g, SoundOrigin::Mobj(actor), SFX_SKEPCH);
        damage_mobj(g, g.world.thinkers.mobj(actor).target, actor, actor, damage);
    }
}
/// Whether an Arch-vile about to step to `(x, y)` can raise the corpse `thing` there.
fn vile_can_raise(g: &mut Sim, thing: MobjRef, x: Fixed, y: Fixed) -> bool {
    if !g
        .world
        .thinkers
        .mobj(thing)
        .flags
        .intersects(MobjFlags::CORPSE)
    {
        return false;
    }
    if g.world.thinkers.mobj(thing).tics != -1 {
        return false;
    }
    if g.world.thinkers.mobj(thing).info.get(g.info).raisestate == S_NULL {
        return false;
    }
    let maxdist: i32 = (g.world.thinkers.mobj(thing).info.get(g.info).radius
        + g.info.mobjinfo[MobjKind::Vile].radius)
        .0;
    if (g.world.thinkers.mobj(thing).x - x).wrapping_abs() > Fixed(maxdist)
        || (g.world.thinkers.mobj(thing).y - y).wrapping_abs() > Fixed(maxdist)
    {
        return false;
    }
    g.world.thinkers.mobj_mut(thing).momy = Fixed(0);
    g.world.thinkers.mobj_mut(thing).momx = g.world.thinkers.mobj(thing).momy;
    g.world.thinkers.mobj_mut(thing).height <<= 2;
    let check: bool = check_position(
        g,
        thing,
        g.world.thinkers.mobj(thing).x,
        g.world.thinkers.mobj(thing).y,
    )
    .0;
    g.world.thinkers.mobj_mut(thing).height >>= 2;
    check
}
pub fn action_vile_chase(g: &mut Sim, actor: MobjRef) {
    if g.world.thinkers.mobj(actor).movedir != Dirtype::Nodir {
        let try_x = g.world.thinkers.mobj(actor).x
            + (g.world.thinkers.mobj(actor).info.get(g.info).speed)
                * XSPEED[g.world.thinkers.mobj(actor).movedir as usize];
        let try_y = g.world.thinkers.mobj(actor).y
            + (g.world.thinkers.mobj(actor).info.get(g.info).speed)
                * YSPEED[g.world.thinkers.mobj(actor).movedir as usize];
        let xl: i32 = (try_x - g.world.level.bmaporgx - 32 * FRACUNIT * 2) >> MAPBLOCKSHIFT;
        let xh: i32 = (try_x - g.world.level.bmaporgx + 32 * FRACUNIT * 2) >> MAPBLOCKSHIFT;
        let yl: i32 = (try_y - g.world.level.bmaporgy - 32 * FRACUNIT * 2) >> MAPBLOCKSHIFT;
        let yh: i32 = (try_y - g.world.level.bmaporgy + 32 * FRACUNIT * 2) >> MAPBLOCKSHIFT;
        for bx in xl..=xh {
            for by in yl..=yh {
                let mut corpse = None;
                block_things_iterator(g, bx, by, |g, thing| {
                    let found = vile_can_raise(g, thing, try_x, try_y);
                    if found {
                        corpse = Some(thing);
                    }
                    !found
                });
                if let Some(corpse) = corpse {
                    let temp: MobjRef = g.world.thinkers.mobj(actor).target;
                    g.world.thinkers.mobj_mut(actor).target = corpse;
                    action_face_target(g, actor);
                    g.world.thinkers.mobj_mut(actor).target = temp;
                    set_mobj_state(g, actor, S_VILE_HEAL1);
                    s_start_sound(g, SoundOrigin::mobj(corpse), SFX_SLOP);
                    let info: InfoRef = g.world.thinkers.mobj(corpse).info;
                    set_mobj_state(g, corpse, info.get(g.info).raisestate);
                    g.world.thinkers.mobj_mut(corpse).height <<= 2;
                    g.world.thinkers.mobj_mut(corpse).flags = info.get(g.info).flags;
                    g.world.thinkers.mobj_mut(corpse).health = info.get(g.info).spawnhealth;
                    g.world.thinkers.mobj_mut(corpse).target = MobjRef::NONE;
                    return;
                }
            }
        }
    }
    action_chase(g, actor);
}
pub fn action_vile_start(g: &mut Sim, actor: MobjRef) {
    s_start_sound(g, SoundOrigin::Mobj(actor), SFX_VILATK);
}
pub fn action_start_fire(g: &mut Sim, actor: MobjRef) {
    s_start_sound(g, SoundOrigin::Mobj(actor), SFX_FLAMST);
    action_fire(g, actor);
}
pub fn action_fire_crackle(g: &mut Sim, actor: MobjRef) {
    s_start_sound(g, SoundOrigin::Mobj(actor), SFX_FLAME);
    action_fire(g, actor);
}
pub fn action_fire(g: &mut Sim, actor: MobjRef) {
    let dest: MobjRef = g.world.thinkers.mobj(actor).tracer;
    if dest.is_none() {
        return;
    }
    let target: MobjRef = subst_null_mobj(g, g.world.thinkers.mobj(actor).target);
    if !check_sight(g, target, dest) {
        return;
    }
    let an: Angle = g.world.thinkers.mobj(dest).angle;
    unset_thing_position(g, actor);
    g.world.thinkers.mobj_mut(actor).x =
        g.world.thinkers.mobj(dest).x + ((Fixed(24) * FRACUNIT.0) * an.cos());
    g.world.thinkers.mobj_mut(actor).y =
        g.world.thinkers.mobj(dest).y + ((Fixed(24) * FRACUNIT.0) * an.sin());
    g.world.thinkers.mobj_mut(actor).z = g.world.thinkers.mobj(dest).z;
    set_thing_position(g, actor);
}
pub fn action_vile_target(g: &mut Sim, actor: MobjRef) {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    action_face_target(g, actor);
    let fog: MobjRef = spawn_mobj(
        g,
        g.world.thinkers.mobj(g.world.thinkers.mobj(actor).target).x,
        g.world.thinkers.mobj(g.world.thinkers.mobj(actor).target).x,
        g.world.thinkers.mobj(g.world.thinkers.mobj(actor).target).z,
        MobjKind::Fire,
    );
    g.world.thinkers.mobj_mut(actor).tracer = fog;
    g.world.thinkers.mobj_mut(fog).target = actor;
    g.world.thinkers.mobj_mut(fog).tracer = g.world.thinkers.mobj(actor).target;
    action_fire(g, fog);
}
pub fn action_vile_attack(g: &mut Sim, actor: MobjRef) {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    action_face_target(g, actor);
    if !check_sight(g, actor, g.world.thinkers.mobj(actor).target) {
        return;
    }
    s_start_sound(g, SoundOrigin::Mobj(actor), SFX_BAREXP);
    damage_mobj(g, g.world.thinkers.mobj(actor).target, actor, actor, 20);
    g.world
        .thinkers
        .mobj_mut(g.world.thinkers.mobj(actor).target)
        .momz = 1000 * FRACUNIT
        / g.world
            .thinkers
            .mobj(g.world.thinkers.mobj(actor).target)
            .info
            .get(g.info)
            .mass;
    let an: Angle = g.world.thinkers.mobj(actor).angle;
    let fire: MobjRef = g.world.thinkers.mobj(actor).tracer;
    if fire.is_none() {
        return;
    }
    g.world.thinkers.mobj_mut(fire).x =
        g.world.thinkers.mobj(g.world.thinkers.mobj(actor).target).x
            - ((Fixed(24) * FRACUNIT.0) * an.cos());
    g.world.thinkers.mobj_mut(fire).y =
        g.world.thinkers.mobj(g.world.thinkers.mobj(actor).target).y
            - ((Fixed(24) * FRACUNIT.0) * an.sin());
    radius_attack(g, fire, actor, 70);
}
pub fn action_fat_raise(g: &mut Sim, actor: MobjRef) {
    action_face_target(g, actor);
    s_start_sound(g, SoundOrigin::Mobj(actor), SFX_MANATK);
}
pub fn action_fat_attack1(g: &mut Sim, actor: MobjRef) {
    action_face_target(g, actor);
    g.world.thinkers.mobj_mut(actor).angle =
        g.world.thinkers.mobj(actor).angle.wrapping_add(FATSPREAD);
    let target: MobjRef = subst_null_mobj(g, g.world.thinkers.mobj(actor).target);
    spawn_missile(g, actor, target, MobjKind::Fatshot);
    let mo: MobjRef = spawn_missile(g, actor, target, MobjKind::Fatshot);
    g.world.thinkers.mobj_mut(mo).angle = g.world.thinkers.mobj(mo).angle.wrapping_add(FATSPREAD);
    let an: Angle = g.world.thinkers.mobj(mo).angle;
    g.world.thinkers.mobj_mut(mo).momx =
        Fixed(g.world.thinkers.mobj(mo).info.get(g.info).speed) * an.cos();
    g.world.thinkers.mobj_mut(mo).momy =
        Fixed(g.world.thinkers.mobj(mo).info.get(g.info).speed) * an.sin();
}
pub fn action_fat_attack2(g: &mut Sim, actor: MobjRef) {
    action_face_target(g, actor);
    g.world.thinkers.mobj_mut(actor).angle =
        g.world.thinkers.mobj(actor).angle.wrapping_sub(FATSPREAD);
    let target: MobjRef = subst_null_mobj(g, g.world.thinkers.mobj(actor).target);
    spawn_missile(g, actor, target, MobjKind::Fatshot);
    let mo: MobjRef = spawn_missile(g, actor, target, MobjKind::Fatshot);
    g.world.thinkers.mobj_mut(mo).angle =
        g.world.thinkers.mobj(mo).angle.wrapping_sub(FATSPREAD * 2);
    let an: Angle = g.world.thinkers.mobj(mo).angle;
    g.world.thinkers.mobj_mut(mo).momx =
        Fixed(g.world.thinkers.mobj(mo).info.get(g.info).speed) * an.cos();
    g.world.thinkers.mobj_mut(mo).momy =
        Fixed(g.world.thinkers.mobj(mo).info.get(g.info).speed) * an.sin();
}
pub fn action_fat_attack3(g: &mut Sim, actor: MobjRef) {
    action_face_target(g, actor);
    let target: MobjRef = subst_null_mobj(g, g.world.thinkers.mobj(actor).target);
    let mut mo: MobjRef = spawn_missile(g, actor, target, MobjKind::Fatshot);
    g.world.thinkers.mobj_mut(mo).angle =
        g.world.thinkers.mobj(mo).angle.wrapping_sub(FATSPREAD / 2);
    let mut an: Angle = g.world.thinkers.mobj(mo).angle;
    g.world.thinkers.mobj_mut(mo).momx =
        Fixed(g.world.thinkers.mobj(mo).info.get(g.info).speed) * an.cos();
    g.world.thinkers.mobj_mut(mo).momy =
        Fixed(g.world.thinkers.mobj(mo).info.get(g.info).speed) * an.sin();
    mo = spawn_missile(g, actor, target, MobjKind::Fatshot);
    g.world.thinkers.mobj_mut(mo).angle =
        g.world.thinkers.mobj(mo).angle.wrapping_add(FATSPREAD / 2);
    an = g.world.thinkers.mobj(mo).angle;
    g.world.thinkers.mobj_mut(mo).momx =
        Fixed(g.world.thinkers.mobj(mo).info.get(g.info).speed) * an.cos();
    g.world.thinkers.mobj_mut(mo).momy =
        Fixed(g.world.thinkers.mobj(mo).info.get(g.info).speed) * an.sin();
}
pub fn action_skull_attack(g: &mut Sim, actor: MobjRef) {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    let dest: MobjRef = g.world.thinkers.mobj(actor).target;
    g.world.thinkers.mobj_mut(actor).flags |= MobjFlags::SKULLFLY;
    s_start_sound(
        g,
        SoundOrigin::Mobj(actor),
        g.world.thinkers.mobj(actor).info.get(g.info).attacksound,
    );
    action_face_target(g, actor);
    let an: Angle = g.world.thinkers.mobj(actor).angle;
    g.world.thinkers.mobj_mut(actor).momx = SKULLSPEED * an.cos();
    g.world.thinkers.mobj_mut(actor).momy = SKULLSPEED * an.sin();
    let mut dist: i32 = (aprox_distance(
        g.world.thinkers.mobj(dest).x - g.world.thinkers.mobj(actor).x,
        g.world.thinkers.mobj(dest).y - g.world.thinkers.mobj(actor).y,
    ))
    .0;
    dist /= SKULLSPEED.0;
    if dist < 1 {
        dist = 1;
    }
    g.world.thinkers.mobj_mut(actor).momz = (g.world.thinkers.mobj(dest).z
        + Fixed(g.world.thinkers.mobj(dest).height >> 1)
        - g.world.thinkers.mobj(actor).z)
        / dist;
}
pub fn action_pain_shoot_skull(g: &mut Sim, actor: MobjRef, angle: Angle) {
    let mut count: i32 = 0;
    let mut ti_currentthinker: usize = 0;
    while ti_currentthinker < g.world.thinkers.thinkers.len() {
        let currentthinker: MobjRef = g.world.thinkers.thinker_mobj(ti_currentthinker);
        ti_currentthinker += 1;
        if currentthinker.is_none() {
            continue;
        }
        if g.world.thinkers.mobj(currentthinker).type_0 == MobjKind::Skull {
            count += 1;
        }
    }
    if count > 20 {
        return;
    }
    let an: Angle = angle;
    let prestep: i32 = (4 * FRACUNIT
        + Fixed(
            (3 * (g.world.thinkers.mobj(actor).info.get(g.info).radius
                + g.info.mobjinfo[MobjKind::Skull].radius)
                / 2)
            .0,
        ))
    .0;
    let x: Fixed = g.world.thinkers.mobj(actor).x + (Fixed(prestep) * an.cos());
    let y: Fixed = g.world.thinkers.mobj(actor).y + (Fixed(prestep) * an.sin());
    let z: Fixed = g.world.thinkers.mobj(actor).z + 8 * FRACUNIT;
    let newmobj: MobjRef = spawn_mobj(g, x, y, z, MobjKind::Skull);
    if !try_move(
        g,
        newmobj,
        g.world.thinkers.mobj(newmobj).x,
        g.world.thinkers.mobj(newmobj).y,
    )
    .moved
    {
        damage_mobj(g, newmobj, actor, actor, 10000);
        return;
    }
    g.world.thinkers.mobj_mut(newmobj).target = g.world.thinkers.mobj(actor).target;
    action_skull_attack(g, newmobj);
}
pub fn action_pain_attack(g: &mut Sim, actor: MobjRef) {
    if !g.world.thinkers.alive(g.world.thinkers.mobj(actor).target) {
        return;
    }
    action_face_target(g, actor);
    action_pain_shoot_skull(g, actor, g.world.thinkers.mobj(actor).angle);
}
pub fn action_pain_die(g: &mut Sim, actor: MobjRef) {
    action_fall(&mut g.world.thinkers, actor);
    action_pain_shoot_skull(
        g,
        actor,
        g.world.thinkers.mobj(actor).angle.wrapping_add(ANG90),
    );
    action_pain_shoot_skull(
        g,
        actor,
        g.world.thinkers.mobj(actor).angle.wrapping_add(ANG180),
    );
    action_pain_shoot_skull(
        g,
        actor,
        g.world.thinkers.mobj(actor).angle.wrapping_add(ANG270),
    );
}
pub fn action_scream(g: &mut Sim, actor: MobjRef) {
    let sound: SfxId = match g.world.thinkers.mobj(actor).info.get(g.info).deathsound {
        0 => return,
        59..=61 => [SFX_PODTH1, SFX_PODTH2, SFX_PODTH3][p_random(g) as usize % 3],
        62 | 63 => [SFX_BGDTH1, SFX_BGDTH2][p_random(g) as usize % 2],
        _ => g.world.thinkers.mobj(actor).info.get(g.info).deathsound,
    };
    if g.world.thinkers.mobj(actor).type_0 == MobjKind::Spider
        || g.world.thinkers.mobj(actor).type_0 == MobjKind::Cyborg
    {
        s_start_sound(g, SoundOrigin::None, sound);
    } else {
        s_start_sound(g, SoundOrigin::Mobj(actor), sound);
    };
}
pub fn action_x_scream(g: &mut Sim, actor: MobjRef) {
    s_start_sound(g, SoundOrigin::Mobj(actor), SFX_SLOP);
}
pub fn action_pain(g: &mut Sim, actor: MobjRef) {
    if g.world.thinkers.mobj(actor).info.get(g.info).painsound != 0 {
        s_start_sound(
            g,
            SoundOrigin::Mobj(actor),
            g.world.thinkers.mobj(actor).info.get(g.info).painsound,
        );
    }
}
pub fn action_fall(thinkers: &mut crate::p_tick::Thinkers, actor: MobjRef) {
    thinkers.mobj_mut(actor).flags.remove(MobjFlags::SOLID);
}
pub fn action_explode(g: &mut Sim, thingy: MobjRef) {
    radius_attack(g, thingy, g.world.thinkers.mobj(thingy).target, 128);
}
fn check_boss_end(
    doomstat: &crate::doomstat::DoomstatState,
    rules: &crate::rules::GameRules,
    motype: MobjKind,
) -> bool {
    if doomstat.gameversion < GameVersion::Ultimate {
        if rules.gamemap != 8 {
            return false;
        }
        if motype == MobjKind::Bruiser && rules.gameepisode != 1 {
            return false;
        }
        true
    } else {
        match rules.gameepisode {
            1 => rules.gamemap == 8 && motype == MobjKind::Bruiser,
            2 => rules.gamemap == 8 && motype == MobjKind::Cyborg,
            3 => rules.gamemap == 8 && motype == MobjKind::Spider,
            4 => {
                rules.gamemap == 6 && motype == MobjKind::Cyborg
                    || rules.gamemap == 8 && motype == MobjKind::Spider
            }
            _ => rules.gamemap == 8,
        }
    }
}
pub fn action_boss_death(g: &mut Sim, mo: MobjRef) {
    let mut junk: Line = Line {
        v1: VertexRef::NONE,
        v2: VertexRef::NONE,
        dx: Fixed(0),
        dy: Fixed(0),
        flags: LineFlags::empty(),
        special: LineSpecial::NONE,
        tag: 0,
        sidenum: [Some(0); 2],
        bbox: [Fixed(0); 4],
        slopetype: Slopetype::Horizontal,
        frontsector: SectorRef::NONE,
        backsector: SectorRef::NONE,
        validcount: 0,
    };
    if g.doomstat.gamemode == GameMode::Commercial {
        if g.rules.gamemap != 7 {
            return;
        }
        if g.world.thinkers.mobj(mo).type_0 != MobjKind::Fatso
            && g.world.thinkers.mobj(mo).type_0 != MobjKind::Baby
        {
            return;
        }
    } else if !check_boss_end(g.doomstat, g.rules, g.world.thinkers.mobj(mo).type_0) {
        return;
    }
    if !(0..MAXPLAYERS)
        .any(|i| g.world.roster.playeringame[i] && g.world.roster.players[i].health > 0)
    {
        return;
    }
    let mut ti_th: usize = 0;
    while ti_th < g.world.thinkers.thinkers.len() {
        let th: MobjRef = g.world.thinkers.thinker_mobj(ti_th);
        ti_th += 1;
        if th.is_none() {
            continue;
        }
        if !th.is_none() {
            let mo2: MobjRef = th;
            if mo2 != mo
                && g.world.thinkers.mobj(mo2).type_0 == g.world.thinkers.mobj(mo).type_0
                && g.world.thinkers.mobj(mo2).health > 0
            {
                return;
            }
        }
    }
    if g.doomstat.gamemode == GameMode::Commercial {
        if g.rules.gamemap == 7 {
            if g.world.thinkers.mobj(mo).type_0 == MobjKind::Fatso {
                junk.tag = 666;
                {
                    let line = g.world.level.scratch_line(junk);
                    ev_do_floor(g, line, FloorKind::LowerFloorToLowest);
                }
                return;
            }
            if g.world.thinkers.mobj(mo).type_0 == MobjKind::Baby {
                junk.tag = 667;
                {
                    let line = g.world.level.scratch_line(junk);
                    ev_do_floor(g, line, FloorKind::RaiseToTexture);
                }
                return;
            }
        }
    } else {
        match g.rules.gameepisode {
            1 => {
                junk.tag = 666;
                {
                    let line = g.world.level.scratch_line(junk);
                    ev_do_floor(g, line, FloorKind::LowerFloorToLowest);
                }
                return;
            }
            4 => match g.rules.gamemap {
                6 => {
                    junk.tag = 666;
                    {
                        let line = g.world.level.scratch_line(junk);
                        ev_do_door(g, line, DoorKind::BlazeOpen);
                    }
                    return;
                }
                8 => {
                    junk.tag = 666;
                    {
                        let line = g.world.level.scratch_line(junk);
                        ev_do_floor(g, line, FloorKind::LowerFloorToLowest);
                    }
                    return;
                }
                _ => {}
            },
            _ => {}
        }
    }
    exit_level(g.requests);
}
pub fn action_hoof(g: &mut Sim, mo: MobjRef) {
    s_start_sound(g, SoundOrigin::Mobj(mo), SFX_HOOF);
    action_chase(g, mo);
}
pub fn action_metal(g: &mut Sim, mo: MobjRef) {
    s_start_sound(g, SoundOrigin::Mobj(mo), SFX_METAL);
    action_chase(g, mo);
}
pub fn action_baby_metal(g: &mut Sim, mo: MobjRef) {
    s_start_sound(g, SoundOrigin::Mobj(mo), SFX_BSPWLK);
    action_chase(g, mo);
}
pub fn action_open_shotgun2(g: &mut Sim, player: PlayerRef, _psp: usize) {
    s_start_sound(
        g,
        SoundOrigin::mobj(player.get(&g.world.roster).mo),
        SFX_DBOPN,
    );
}
pub fn action_load_shotgun2(g: &mut Sim, player: PlayerRef, _psp: usize) {
    s_start_sound(
        g,
        SoundOrigin::mobj(player.get(&g.world.roster).mo),
        SFX_DBLOAD,
    );
}
pub fn action_close_shotgun2(g: &mut Sim, player: PlayerRef, psp: usize) {
    s_start_sound(
        g,
        SoundOrigin::mobj(player.get(&g.world.roster).mo),
        SFX_DBCLS,
    );
    action_re_fire(g, player, psp);
}
pub fn action_brain_awake(g: &mut Sim, _mo: MobjRef) {
    g.world.monsters.numbraintargets = 0;
    g.world.monsters.braintargeton = 0;
    let mut ti_thinker: usize = 0;
    while ti_thinker < g.world.thinkers.thinkers.len() {
        let thinker: MobjRef = g.world.thinkers.thinker_mobj(ti_thinker);
        ti_thinker += 1;
        if thinker.is_none() {
            continue;
        }
        if !thinker.is_none() {
            let m: MobjRef = thinker;
            if g.world.thinkers.mobj(m).type_0 == MobjKind::Bosstarget {
                g.world.monsters.braintargets[g.world.monsters.numbraintargets as usize] = m;
                g.world.monsters.numbraintargets += 1;
            }
        }
    }
    s_start_sound(g, SoundOrigin::None, SFX_BOSSIT);
}
pub fn action_brain_pain(g: &mut Sim, _mo: MobjRef) {
    s_start_sound(g, SoundOrigin::None, SFX_BOSPN);
}
pub fn action_brain_scream(g: &mut Sim, mo: MobjRef) {
    let mut x: i32 = (g.world.thinkers.mobj(mo).x - 196 * FRACUNIT).0;
    while x < (g.world.thinkers.mobj(mo).x + 320 * FRACUNIT).0 {
        let y: i32 = (g.world.thinkers.mobj(mo).y - 320 * FRACUNIT).0;
        let z: i32 = 128 + p_random(g) * 2 * FRACUNIT.0;
        let th: MobjRef = spawn_mobj(g, Fixed(x), Fixed(y), Fixed(z), MobjKind::Rocket);
        g.world.thinkers.mobj_mut(th).momz = Fixed(p_random(g) * 512);
        set_mobj_state(g, th, S_BRAINEXPLODE1);
        g.world.thinkers.mobj_mut(th).tics -= p_random(g) & 7;
        if g.world.thinkers.mobj(th).tics < 1 {
            g.world.thinkers.mobj_mut(th).tics = 1;
        }
        x += (FRACUNIT * 8).0;
    }
    s_start_sound(g, SoundOrigin::None, SFX_BOSDTH);
}
pub fn action_brain_explode(g: &mut Sim, mo: MobjRef) {
    let x: i32 = (g.world.thinkers.mobj(mo).x + Fixed((p_random(g) - p_random(g)) * 2048)).0;
    let y: i32 = g.world.thinkers.mobj(mo).y.0;
    let z: i32 = 128 + p_random(g) * 2 * FRACUNIT.0;
    let th: MobjRef = spawn_mobj(g, Fixed(x), Fixed(y), Fixed(z), MobjKind::Rocket);
    g.world.thinkers.mobj_mut(th).momz = Fixed(p_random(g) * 512);
    set_mobj_state(g, th, S_BRAINEXPLODE1);
    g.world.thinkers.mobj_mut(th).tics -= p_random(g) & 7;
    if g.world.thinkers.mobj(th).tics < 1 {
        g.world.thinkers.mobj_mut(th).tics = 1;
    }
}
pub fn action_brain_die(g: &mut Sim, _mo: MobjRef) {
    exit_level(g.requests);
}
pub fn action_brain_spit(g: &mut Sim, mo: MobjRef) {
    g.world.monsters.easy = !g.world.monsters.easy;
    if g.rules.gameskill <= Skill::Easy && !g.world.monsters.easy {
        return;
    }
    let targ: MobjRef = g.world.monsters.braintargets[g.world.monsters.braintargeton as usize];
    g.world.monsters.braintargeton =
        (g.world.monsters.braintargeton + 1) % g.world.monsters.numbraintargets;
    let newmobj: MobjRef = spawn_missile(g, mo, targ, MobjKind::Spawnshot);
    g.world.thinkers.mobj_mut(newmobj).target = targ;
    g.world.thinkers.mobj_mut(newmobj).reactiontime = ((g.world.thinkers.mobj(targ).y
        - g.world.thinkers.mobj(mo).y)
        / g.world.thinkers.mobj(newmobj).momy.0
        / g.world.thinkers.mobj(newmobj).state.get(g.info).tics)
        .0;
    s_start_sound(g, SoundOrigin::None, SFX_BOSPIT);
}
pub fn action_spawn_sound(g: &mut Sim, mo: MobjRef) {
    s_start_sound(g, SoundOrigin::Mobj(mo), SFX_BOSCUB);
    action_spawn_fly(g, mo);
}
pub fn action_spawn_fly(g: &mut Sim, mo: MobjRef) {
    g.world.thinkers.mobj_mut(mo).reactiontime -= 1;
    if g.world.thinkers.mobj(mo).reactiontime != 0 {
        return;
    }
    let targ: MobjRef = subst_null_mobj(g, g.world.thinkers.mobj(mo).target);
    let fog: MobjRef = spawn_mobj(
        g,
        g.world.thinkers.mobj(targ).x,
        g.world.thinkers.mobj(targ).y,
        g.world.thinkers.mobj(targ).z,
        MobjKind::Spawnfire,
    );
    s_start_sound(g, SoundOrigin::Mobj(fog), SFX_TELEPT);
    let r: i32 = p_random(g);
    let type_0: MobjKind = if r < 50 {
        MobjKind::Troop
    } else if r < 90 {
        MobjKind::Sergeant
    } else if r < 120 {
        MobjKind::Shadows
    } else if r < 130 {
        MobjKind::Pain
    } else if r < 160 {
        MobjKind::Head
    } else if r < 162 {
        MobjKind::Vile
    } else if r < 172 {
        MobjKind::Undead
    } else if r < 192 {
        MobjKind::Baby
    } else if r < 222 {
        MobjKind::Fatso
    } else if r < 246 {
        MobjKind::Knight
    } else {
        MobjKind::Bruiser
    };
    let newmobj: MobjRef = spawn_mobj(
        g,
        g.world.thinkers.mobj(targ).x,
        g.world.thinkers.mobj(targ).y,
        g.world.thinkers.mobj(targ).z,
        type_0,
    );
    if look_for_players(g, newmobj, true) {
        set_mobj_state(
            g,
            newmobj,
            g.world.thinkers.mobj(newmobj).info.get(g.info).seestate,
        );
    }
    teleport_move(
        g,
        newmobj,
        g.world.thinkers.mobj(newmobj).x,
        g.world.thinkers.mobj(newmobj).y,
    );
    remove_mobj(g, mo);
}
pub fn action_player_scream(g: &mut Sim, mo: MobjRef) {
    let mut sound: SfxId = SFX_PLDETH;
    if g.doomstat.gamemode == GameMode::Commercial && g.world.thinkers.mobj(mo).health < -50 {
        sound = SFX_PDIEHI;
    }
    s_start_sound(g, SoundOrigin::Mobj(mo), sound);
}

pub struct Monsters {
    pub easy: bool,
    pub braintargets: [MobjRef; 32],
    pub numbraintargets: i32,
    pub braintargeton: i32,
}
impl Monsters {
    pub const fn new() -> Self {
        Self {
            easy: false,
            braintargets: [MobjRef::NONE; 32],
            numbraintargets: 0,
            braintargeton: 0,
        }
    }
}

pub static OPPOSITE: [Dirtype; 9] = [
    Dirtype::West,
    Dirtype::Southwest,
    Dirtype::South,
    Dirtype::Southeast,
    Dirtype::East,
    Dirtype::Northeast,
    Dirtype::North,
    Dirtype::Northwest,
    Dirtype::Nodir,
];
/// The eight directions, counterclockwise from east.
pub const COMPASS: [Dirtype; 8] = [
    Dirtype::East,
    Dirtype::Northeast,
    Dirtype::North,
    Dirtype::Northwest,
    Dirtype::West,
    Dirtype::Southwest,
    Dirtype::South,
    Dirtype::Southeast,
];
pub static DIAGS: [Dirtype; 4] = [
    Dirtype::Northwest,
    Dirtype::Northeast,
    Dirtype::Southwest,
    Dirtype::Southeast,
];
pub static XSPEED: [Fixed; 8] = [
    FRACUNIT,
    Fixed(47000),
    Fixed(0),
    Fixed(-47000),
    Fixed(-FRACUNIT.0),
    Fixed(-47000),
    Fixed(0),
    Fixed(47000),
];
pub static YSPEED: [Fixed; 8] = [
    Fixed(0),
    Fixed(47000),
    FRACUNIT,
    Fixed(47000),
    Fixed(0),
    Fixed(-47000),
    Fixed(-FRACUNIT.0),
    Fixed(-47000),
];
pub const TRACEANGLE: i32 = 0xc000000_i32;

pub const S_BRAINEXPLODE1: StateId = 799;
pub const S_VILE_HEAL1: StateId = 266;
pub const SFX_MANATK: SfxId = 99;
pub const SFX_BOSSIT: SfxId = 96;
pub const SFX_FLAMST: SfxId = 92;
pub const SFX_FLAME: SfxId = 91;
pub const SFX_METAL: SfxId = 85;
pub const SFX_HOOF: SfxId = 84;
pub const SFX_BSPWLK: SfxId = 79;
pub const SFX_BGDTH2: SfxId = 63;
pub const SFX_PODTH3: SfxId = 61;
pub const SFX_PDIEHI: SfxId = 58;
pub const SFX_BGSIT2: SfxId = 40;
pub const SFX_DBLOAD: SfxId = 7;
pub const SFX_DBCLS: SfxId = 6;
pub const SFX_DBOPN: SfxId = 5;
/// Where a walking monster is heading; the numbers count eighths of a turn.
#[derive(
    Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Serialize, Deserialize,
)]
pub enum Dirtype {
    #[default]
    East = 0,
    Northeast = 1,
    North = 2,
    Northwest = 3,
    West = 4,
    Southwest = 5,
    South = 6,
    Southeast = 7,
    Nodir = 8,
}
pub const FATSPREAD: Angle = Angle(ANG90.0 / 8);
pub const SKULLSPEED: Fixed = Fixed::from_int(20);
