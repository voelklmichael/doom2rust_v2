//! Hashes of game state used by the oracle test harness (no C counterpart).
use crate::game::GameState;
use crate::play::player::AMMO_COUNT;
use crate::play::player::CARD_COUNT;
use crate::play::player::WEAPON_COUNT;
use crate::prelude::*;
fn mix(h: &mut u64, v: u32) {
    for i in 0..4 {
        *h ^= (v >> (8 * i) & 0xff) as u64;
        *h = h.wrapping_mul(1099511628211);
    }
}
pub extern "C" fn oracle_state_hash(g: &mut GameState) -> u64 {
    let mut h: u64 = 1469598103934665603;
    mix(&mut h, g.flow.state as i32 as u32);
    mix(&mut h, g.rules.map as u32);
    mix(&mut h, g.rules.episode as u32);
    mix(&mut h, g.world.thinkers.level_time as u32);
    mix(&mut h, g.random.play as u32);
    mix(&mut h, g.random.show as u32);
    if g.flow.state != Showing::Level {
        return h;
    }
    // Number of live mobjs only (not the walk over them).
    let mobj_count = g.world.thinkers.live_mobjs().count();
    mix(&mut h, mobj_count as u32);
    for i in 0..MAX_PLAYERS {
        if !g.world.roster.in_game[i] {
            continue;
        }
        let p = &g.world.roster.players[i];
        mix(&mut h, p.player_state as u32);
        if let Some(m) = g.world.thinkers.get(p.mo) {
            mix(&mut h, m.x.0 as u32);
            mix(&mut h, m.y.0 as u32);
            mix(&mut h, m.z.0 as u32);
            mix(&mut h, m.angle.0);
            mix(&mut h, m.mom_x.0 as u32);
            mix(&mut h, m.mom_y.0 as u32);
            mix(&mut h, m.mom_z.0 as u32);
        }
        mix(&mut h, p.health as u32);
        mix(&mut h, p.armor_points as u32);
        mix(&mut h, p.armor.map_or(0, |armor| armor as u32));
        mix(&mut h, p.ready_weapon as u32);
        mix(&mut h, p.pending_weapon.map_or(10, |weapon| weapon as u32));
        mix(&mut h, p.kill_count as u32);
        mix(&mut h, p.item_count as u32);
        mix(&mut h, p.secret_count as u32);
        mix(&mut h, p.damage_count as u32);
        mix(&mut h, p.bonus_count as u32);
        for v in p.ammo.iter().take(AMMO_COUNT) {
            mix(&mut h, *v as u32);
        }
        for v in p.owned_weapons.iter().take(WEAPON_COUNT) {
            mix(&mut h, *v as u32);
        }
        for v in p.powers.iter().take(POWER_COUNT) {
            mix(&mut h, *v as u32);
        }
        for v in p.cards.iter().take(CARD_COUNT) {
            mix(&mut h, *v as u32);
        }
    }
    h
}

const POWER_COUNT: usize = 6;
