//! Bringing players into the level at their starts, again and again if they die (C: flow.c).
use crate::error::DoomError;
use crate::game::GameState;
use crate::game::random::play_random;
use crate::math::tables::{FINESINE, FINETANGENT};
use crate::play::level::MapThing;
use crate::play::movement::check_position;
use crate::play::pickups::MAX_AMMO;
use crate::play::requests::GameAction;
use crate::play::sim::AsSim;
use crate::play::spawning::{remove_mobj, spawn_mobj, spawn_player};
use crate::prelude::*;
use crate::sound::channels::{SoundOrigin, start_sound};

/// How many bodies of players lie around before the oldest one vanishes.
const MAX_BODIES: usize = 32;
const MIN_DEATHMATCH_STARTS: usize = 4;
/// How often a random start is tried in a deathmatch before the player's own one is used.
const DEATHMATCH_TRIES: i32 = 20;
/// How far in front of the start the teleport fog appears.
const FOG_DISTANCE: i32 = 20;

const INITIAL_HEALTH: i32 = 100;
const INITIAL_BULLETS: i32 = 50;

impl Player {
    /// Takes everything from a dead player but what is counted, and gives the first weapons.
    pub fn start_new_life(&mut self) {
        let mut new = Self {
            frags: self.frags,
            kill_count: self.kill_count,
            item_count: self.item_count,
            secret_count: self.secret_count,
            // a button that is still held does nothing
            attack_down: true,
            use_down: true,
            player_state: PlayerState::Live,
            health: INITIAL_HEALTH,
            ready_weapon: WeaponType::Pistol,
            pending_weapon: Some(WeaponType::Pistol),
            max_ammo: MAX_AMMO,
            ..Self::zeroed()
        };
        new.owned_weapons[WeaponType::Fist] = true;
        new.owned_weapons[WeaponType::Pistol] = true;
        new.ammo[AmmoType::Clip] = INITIAL_BULLETS;
        *self = new;
    }
}

/// The direction from a start to its teleport fog, for an angle in steps of 45 degrees. Vanilla looks
/// it up beyond the end of the sine table for the last four, where the tangents are.
fn fog_direction(angle: i32) -> Option<(Fixed, Fixed)> {
    Some(match angle {
        0..4 => {
            let angle = ANG45 * angle as u32;
            (angle.cos(), angle.sin())
        }
        4 => (FINETANGENT[2048], FINETANGENT[0]),
        5 => (FINETANGENT[3072], FINETANGENT[1024]),
        6 => (FINESINE[0], FINETANGENT[2048]),
        7 => (FINESINE[1024], FINETANGENT[3072]),
        _ => return None,
    })
}

/// Whether the player can appear at this start. If so, the old body is left behind, and there is fog.
fn clear_start(g: &mut GameState, player: usize, start: MapThing) -> Result<bool, DoomError> {
    let (x, y) = start.position();
    let roster = &g.world.roster;
    let Some(body) = g.world.thinkers.current(roster.players[player].mo) else {
        // The level has just begun: only the players before this one are there.
        let mut others = roster.players[..player].iter().filter_map(|p| p.mo);
        return Ok(!others.any(|other| {
            let other = &g.world.thinkers[other];
            other.x == x && other.y == y
        }));
    };
    if !check_position(&mut g.sim(), body, x, y).0 {
        return Ok(false);
    }

    let bodies = &mut g.world.roster.bodies;
    bodies.push_back(body);
    if bodies.len() > MAX_BODIES
        && let Some(oldest) = bodies.pop_front()
    {
        remove_mobj(&mut g.sim(), oldest);
    }

    let (dx, dy) = fog_direction(start.angle / 45).ok_or(DoomError::BadStartAngle(start.angle))?;
    let subsector = g.world.level.point_in_subsector(x, y);
    let floor = g.world[g.world[subsector].sector].floor_height;
    let (x, y) = (x + FOG_DISTANCE * dx, y + FOG_DISTANCE * dy);
    let fog = spawn_mobj(&mut g.sim(), x, y, floor, MobjKind::Tfog);
    // no sound in the first tic of a level
    if g.world.roster.players[g.rules.console_player].view_z != Fixed(1) {
        start_sound(&mut g.sim(), SoundOrigin::Mobj(fog), Sfx::Telept);
    }
    Ok(true)
}

/// Puts the player at a random start of a deathmatch.
pub fn spawn_deathmatch_player(g: &mut GameState, player: usize) -> Result<(), DoomError> {
    let count = g.world.level.deathmatch_starts.len();
    if count < MIN_DEATHMATCH_STARTS {
        return Err(DoomError::FewDeathmatchStarts(count));
    }
    let mut chosen = g.world.level.player_starts[player];
    for _ in 0..DEATHMATCH_TRIES {
        let number = play_random(&mut g.sim()) as usize % count;
        let start = g.world.level.deathmatch_starts[number];
        if clear_start(g, player, start)? {
            chosen = start.of_player(player);
            break;
        }
    }
    spawn_player(g, chosen);
    Ok(())
}

/// Brings back a player who died. Without other players, the level starts again.
pub fn revive_player(g: &mut GameState, player: usize) -> Result<(), DoomError> {
    if !g.rules.netgame {
        g.requests.action = Some(GameAction::LoadLevel);
        return Ok(());
    }
    // the old body is nobody's
    g.world.player_mobj_mut(PlayerRef(player)).player = None;
    if g.rules.deathmatch != 0 {
        return spawn_deathmatch_player(g, player);
    }
    let starts = g.world.level.player_starts;
    let own = starts[player];
    let mut chosen = own;
    // if the own start is taken, the one of another player will do
    for start in [own].into_iter().chain(starts) {
        if clear_start(g, player, start)? {
            chosen = start.of_player(player);
            break;
        }
    }
    spawn_player(g, chosen);
    Ok(())
}
