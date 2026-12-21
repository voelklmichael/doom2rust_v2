//! Hashes of game state used by the oracle test harness (no C counterpart).
use crate::game::GameState;
use crate::p_tick::Thinker;
#[allow(unused_imports)]
use crate::prelude::*;
use crate::types::*;
fn mix(h: &mut u64, v: u32) {
    for i in 0..4 {
        *h ^= (v >> (8 * i) & 0xff) as u64;
        *h = h.wrapping_mul(1099511628211);
    }
}
pub extern "C" fn Oracle_StateHash(g: &mut GameState) -> u64 {
    let mut h: u64 = 1469598103934665603;
    mix(&mut h, g.g_game.gamestate as i32 as u32);
    mix(&mut h, g.g_game.gamemap as u32);
    mix(&mut h, g.g_game.gameepisode as u32);
    mix(&mut h, g.p_tick.leveltime as u32);
    mix(&mut h, g.m_random.prndindex as u32);
    mix(&mut h, g.m_random.rndindex as u32);
    if g.g_game.gamestate != GS_LEVEL {
        return h;
    }
    let _states_base = &raw const g.info.states as usize;
    let _state_size = ::core::mem::size_of::<state_t>();
    // Mobjs in thinker-list order (removed ones are skipped).
    for slot in g.p_tick.thinkers.iter() {
        if let Thinker::Mobj(id) = slot.kind {
            let m = &*g.p_tick.mobjs[id.0 as usize].mobj;
            if m.thinker.removed != 0 {
                continue;
            }
            mix(&mut h, m.x as u32);
            mix(&mut h, m.y as u32);
            mix(&mut h, m.z as u32);
            mix(&mut h, m.angle);
            mix(&mut h, m.momx as u32);
            mix(&mut h, m.momy as u32);
            mix(&mut h, m.momz as u32);
            mix(&mut h, m.type_0);
            mix(&mut h, m.health as u32);
            mix(&mut h, m.flags as u32);
            mix(&mut h, m.state.index() as u32);
            mix(&mut h, m.tics as u32);
            mix(&mut h, m.movedir as u32);
            mix(&mut h, m.movecount as u32);
            mix(&mut h, m.reactiontime as u32);
        }
    }
    for i in 0..MAXPLAYERS as usize {
        if !g.g_game.playeringame[i] {
            continue;
        }
        let p = &g.g_game.players[i];
        mix(&mut h, p.playerstate as u32);
        mix(&mut h, p.health as u32);
        mix(&mut h, p.armorpoints as u32);
        mix(&mut h, p.armortype as u32);
        mix(&mut h, p.readyweapon as u32);
        mix(&mut h, p.pendingweapon as u32);
        mix(&mut h, p.killcount as u32);
        mix(&mut h, p.itemcount as u32);
        mix(&mut h, p.secretcount as u32);
        mix(&mut h, p.damagecount as u32);
        mix(&mut h, p.bonuscount as u32);
        for v in p.ammo.iter().take(NUMAMMO as usize) {
            mix(&mut h, *v as u32);
        }
        for v in p.weaponowned.iter().take(NUMWEAPONS as usize) {
            mix(&mut h, *v as u32);
        }
        for v in p.powers.iter().take(NUMPOWERS as usize) {
            mix(&mut h, *v as u32);
        }
        for v in p.cards.iter().take(NUMCARDS as usize) {
            mix(&mut h, *v as u32);
        }
    }
    h
}

pub struct OracleStateState {
    pub h: u64,
}
impl OracleStateState {
    pub const fn new() -> Self {
        Self { h: 0 }
    }
}

impl Default for OracleStateState {
    fn default() -> Self {
        Self::new()
    }
}
