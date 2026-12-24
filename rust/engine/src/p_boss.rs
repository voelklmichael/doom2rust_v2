//! What the death of bosses does to a level, and the last boss of Doom 2 (C: p_enemy.c).
use crate::doomstat::DoomstatState;
use crate::g_game::exit_level;
use crate::m_random::{p_random, random_difference};
use crate::p_doors::ev_do_door;
use crate::p_enemy::{fall, look_for_players};
use crate::p_floor::ev_do_floor;
use crate::p_map::teleport_move;
use crate::p_mobj::{remove_mobj, set_mobj_state, spawn_missile, spawn_mobj, subst_null_mobj};
use crate::p_tick::Thinkers;
use crate::prelude::*;
use crate::rules::GameRules;
use crate::s_sound::{SoundOrigin, mobj_sound, s_start_sound};
use crate::sim::Sim;
use crate::types::*;

/// Whether another thing of the kind of `mo` is still alive.
fn others_alive(thinkers: &Thinkers, mo: MobjRef) -> bool {
    let kind = thinkers[mo].kind;
    thinkers
        .live_mobjs()
        .any(|(r, other)| r != mo && other.kind == kind && other.health > 0)
}
/// The last Commander Keen opens a door.
pub fn keen_die(g: &mut Sim, mo: MobjRef) {
    fall(g, mo);
    if !others_alive(&g.world.thinkers, mo) {
        let line = g.world.level.scratch_line(666);
        ev_do_door(g, line, DoorKind::Open);
    }
}

/// What happens when the last boss of a level dies. The sectors have tag 666, or 667.
enum Reward {
    LowerFloor,
    RaiseFloor,
    OpenDoor,
    ExitLevel,
}
/// The reward for killing all things of `kind`, if they are the bosses of this level.
fn boss_reward(doomstat: &DoomstatState, rules: &GameRules, kind: MobjKind) -> Option<Reward> {
    if doomstat.gamemode == GameMode::Commercial {
        return match (rules.gamemap, kind) {
            (7, MobjKind::Fatso) => Some(Reward::LowerFloor),
            (7, MobjKind::Baby) => Some(Reward::RaiseFloor),
            _ => None,
        };
    }
    let level = (rules.gameepisode, rules.gamemap);
    let is_boss = if doomstat.gameversion < GameVersion::Ultimate {
        // any boss will do, but Barons only in the first episode
        rules.gamemap == 8 && (kind != MobjKind::Bruiser || rules.gameepisode == 1)
    } else {
        match level {
            (1, 8) => kind == MobjKind::Bruiser,
            (2, 8) | (4, 6) => kind == MobjKind::Cyborg,
            (3, 8) | (4, 8) => kind == MobjKind::Spider,
            (1..=4, _) => false,
            (_, map) => map == 8,
        }
    };
    let reward = match level {
        (1, _) | (4, 8) => Reward::LowerFloor,
        (4, 6) => Reward::OpenDoor,
        _ => Reward::ExitLevel,
    };
    is_boss.then_some(reward)
}
pub fn boss_death(g: &mut Sim, mo: MobjRef) {
    let Some(reward) = boss_reward(g.doomstat, g.rules, g.world[mo].kind) else {
        return;
    };
    let roster = &g.world.roster;
    let mut players = roster.players.iter().zip(roster.playeringame);
    let survived = players.any(|(player, in_game)| in_game && player.health > 0);
    if !survived || others_alive(&g.world.thinkers, mo) {
        return;
    }
    match reward {
        Reward::LowerFloor => {
            let line = g.world.level.scratch_line(666);
            ev_do_floor(g, line, FloorKind::LowerFloorToLowest);
        }
        Reward::RaiseFloor => {
            let line = g.world.level.scratch_line(667);
            ev_do_floor(g, line, FloorKind::RaiseToTexture);
        }
        Reward::OpenDoor => {
            let line = g.world.level.scratch_line(666);
            ev_do_door(g, line, DoorKind::BlazeOpen);
        }
        Reward::ExitLevel => exit_level(g.requests),
    }
}

/// The brain finds the places it spits monsters to.
pub fn brain_awake(g: &mut Sim) {
    let mobjs = g.world.thinkers.live_mobjs();
    let targets = mobjs.filter(|(_, mobj)| mobj.kind == MobjKind::Bosstarget);
    g.world.monsters.braintargets = targets.map(|(r, _)| r).collect();
    g.world.monsters.braintargeton = 0;
    s_start_sound(g, SoundOrigin::None, Sfx::Bossit);
}
pub fn brain_pain(g: &mut Sim) {
    s_start_sound(g, SoundOrigin::None, Sfx::Bospn);
}
/// An explosion at some height in front of the brain.
fn brain_explosion(g: &mut Sim, x: Fixed, y: Fixed) {
    let z = Fixed(128) + Fixed::from_int(p_random(g) * 2);
    let rocket = spawn_mobj(g, x, y, z, MobjKind::Rocket);
    g.world[rocket].momz = Fixed(p_random(g) * 512);
    set_mobj_state(g, rocket, Some(StateId::Brainexplode1));
    let tics = p_random(g) & 7;
    g.world[rocket].shorten_state(tics);
}
/// The brain dies in a row of explosions.
pub fn brain_scream(g: &mut Sim, mo: MobjRef) {
    let Mobj { x, y, .. } = g.world[mo];
    let mut next = x - Fixed::from_int(196);
    while next < x + Fixed::from_int(320) {
        brain_explosion(g, next, y - Fixed::from_int(320));
        next += Fixed::from_int(8);
    }
    s_start_sound(g, SoundOrigin::None, Sfx::Bosdth);
}
/// One explosion goes on as another, a bit to the side.
pub fn brain_explode(g: &mut Sim, mo: MobjRef) {
    let Mobj { x, y, .. } = g.world[mo];
    let x = x + Fixed(random_difference(g) * 2048);
    brain_explosion(g, x, y);
}
/// The brain spits a cube to the next of its targets.
pub fn brain_spit(g: &mut Sim, mo: MobjRef) {
    let monsters = &mut g.world.monsters;
    monsters.easy = !monsters.easy;
    if g.rules.gameskill <= Skill::Easy && !monsters.easy {
        return;
    }
    let target = monsters.braintargets[monsters.braintargeton];
    monsters.braintargeton = (monsters.braintargeton + 1) % monsters.braintargets.len();
    let cube = spawn_missile(g, mo, target, MobjKind::Spawnshot);
    let distance = g.world[target].y - g.world[mo].y;
    let cube = &mut g.world[cube];
    cube.target = Some(target);
    let state = cube.state.expect("a missile starts in a state");
    // it arrives after so many of its states
    cube.reactiontime = distance.0 / cube.momy.0 / state.tics(g.rules.fast_monsters);
    s_start_sound(g, SoundOrigin::None, Sfx::Bospit);
}
pub fn spawn_sound(g: &mut Sim, mo: MobjRef) {
    mobj_sound(g, mo, Sfx::Boscub);
    spawn_fly(g, mo);
}
/// The cube flies, and becomes a monster when it arrives.
pub fn spawn_fly(g: &mut Sim, mo: MobjRef) {
    let cube = &mut g.world[mo];
    cube.reactiontime -= 1;
    if cube.reactiontime != 0 {
        return;
    }
    let target = cube.target;
    let target = subst_null_mobj(g, target);
    let Mobj { x, y, z, .. } = g.world[target];
    let fog = spawn_mobj(g, x, y, z, MobjKind::Spawnfire);
    mobj_sound(g, fog, Sfx::Telept);
    let kind = match p_random(g) {
        ..50 => MobjKind::Troop,
        50..90 => MobjKind::Sergeant,
        90..120 => MobjKind::Shadows,
        120..130 => MobjKind::Pain,
        130..160 => MobjKind::Head,
        160..162 => MobjKind::Vile,
        162..172 => MobjKind::Undead,
        172..192 => MobjKind::Baby,
        192..222 => MobjKind::Fatso,
        222..246 => MobjKind::Knight,
        246.. => MobjKind::Bruiser,
    };
    let monster = spawn_mobj(g, x, y, z, kind);
    if look_for_players(g, monster, true) {
        set_mobj_state(g, monster, kind.info().seestate);
    }
    let Mobj { x, y, .. } = g.world[monster];
    teleport_move(g, monster, x, y);
    remove_mobj(g, mo);
}

pub struct Monsters {
    /// Whether the brain spits this time: on easy skills it does only every other time.
    pub easy: bool,
    /// Where the boss brain spits monsters, and the next one of them.
    pub braintargets: Vec<MobjRef>,
    pub braintargeton: usize,
}
impl Monsters {
    pub const fn new() -> Self {
        Self {
            easy: false,
            braintargets: Vec::new(),
            braintargeton: 0,
        }
    }
}
