use crate::types::*;
use crate::src::game::{GameState};
use crate::src::p_tick::Thinker;
fn mix(h: &mut uint64_t, v: uint32_t) {
    for i in 0..4 {
        *h ^= (v >> (8 * i) & 0xff) as uint64_t;
        *h = h.wrapping_mul(1099511628211);
    }
}
#[no_mangle]
pub extern "C" fn Oracle_StateHash(g: &mut GameState) -> uint64_t {
    let mut h: uint64_t = 1469598103934665603;
    mix(&mut h, g.g_game.gamestate as uint32_t);
    mix(&mut h, g.g_game.gamemap as uint32_t);
    mix(&mut h, g.g_game.gameepisode as uint32_t);
    mix(&mut h, g.p_tick.leveltime as uint32_t);
    mix(&mut h, g.m_random.prndindex as uint32_t);
    mix(&mut h, g.m_random.rndindex as uint32_t);
    if g.g_game.gamestate as ::core::ffi::c_uint != GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint {
        return h;
    }
    let states_base = &raw const g.info.states as usize;
    let state_size = ::core::mem::size_of::<state_t>();
    // Mobjs in thinker-list order (removed ones are skipped).
    for slot in g.p_tick.thinkers.iter() {
        if let Thinker::Mobj(id) = slot.kind {
            let m = &*g.p_tick.mobjs[id.0 as usize].mobj;
            if m.thinker.removed != 0 {
                continue;
            }
            mix(&mut h, m.x as uint32_t);
            mix(&mut h, m.y as uint32_t);
            mix(&mut h, m.z as uint32_t);
            mix(&mut h, m.angle as uint32_t);
            mix(&mut h, m.momx as uint32_t);
            mix(&mut h, m.momy as uint32_t);
            mix(&mut h, m.momz as uint32_t);
            mix(&mut h, m.type_0 as uint32_t);
            mix(&mut h, m.health as uint32_t);
            mix(&mut h, m.flags as uint32_t);
            mix(&mut h, ((m.state as usize).wrapping_sub(states_base) / state_size) as ::core::ffi::c_long as uint32_t);
            mix(&mut h, m.tics as uint32_t);
            mix(&mut h, m.movedir as uint32_t);
            mix(&mut h, m.movecount as uint32_t);
            mix(&mut h, m.reactiontime as uint32_t);
        }
    }
    for i in 0..MAXPLAYERS as usize {
        if g.g_game.playeringame[i] == 0 {
            continue;
        }
        let p = &g.g_game.players[i];
        mix(&mut h, p.playerstate as uint32_t);
        mix(&mut h, p.health as uint32_t);
        mix(&mut h, p.armorpoints as uint32_t);
        mix(&mut h, p.armortype as uint32_t);
        mix(&mut h, p.readyweapon as uint32_t);
        mix(&mut h, p.pendingweapon as uint32_t);
        mix(&mut h, p.killcount as uint32_t);
        mix(&mut h, p.itemcount as uint32_t);
        mix(&mut h, p.secretcount as uint32_t);
        mix(&mut h, p.damagecount as uint32_t);
        mix(&mut h, p.bonuscount as uint32_t);
        for j in 0..NUMAMMO as usize {
            mix(&mut h, p.ammo[j] as uint32_t);
        }
        for j in 0..NUMWEAPONS as usize {
            mix(&mut h, p.weaponowned[j]);
        }
        for j in 0..NUMPOWERS as usize {
            mix(&mut h, p.powers[j] as uint32_t);
        }
        for j in 0..NUMCARDS as usize {
            mix(&mut h, p.cards[j]);
        }
    }
    h
}

pub struct OracleStateState {
    pub h: uint64_t,
}
impl OracleStateState {
    pub const fn new() -> Self {
        Self {
            h: 0,
        }
    }
}
