use crate::types::*;
use crate::src::p_mobj::{P_MobjThinker};
use crate::src::game::{GameState};
unsafe extern "C" fn mix(g: &mut GameState, mut v: uint32_t) {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < 4 as ::core::ffi::c_int {
        g.oracle_state.h ^= (v >> 8 as ::core::ffi::c_int * i & 0xff as uint32_t) as uint64_t;
        g.oracle_state.h = (g.oracle_state.h as ::core::ffi::c_ulonglong).wrapping_mul(1099511628211 as ::core::ffi::c_ulonglong)
            as uint64_t as uint64_t;
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn Oracle_StateHash(g: &mut GameState) -> uint64_t {
    g.oracle_state.h = 1469598103934665603 as uint64_t;
    mix(g.alias(), g.g_game.gamestate as uint32_t);
    mix(g.alias(), g.g_game.gamemap as uint32_t);
    mix(g.alias(), g.g_game.gameepisode as uint32_t);
    mix(g.alias(), g.p_tick.leveltime as uint32_t);
    mix(g.alias(), g.m_random.prndindex as uint32_t);
    mix(g.alias(), g.m_random.rndindex as uint32_t);
    if g.g_game.gamestate as ::core::ffi::c_uint != GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint {
        return g.oracle_state.h;
    }
    let mut t: *mut thinker_t = ::core::ptr::null_mut();
    let mut ti_t: usize = 0;
    while ti_t < g.p_tick.thinkers.len() {
        t = g.p_tick.thinker_ptr(ti_t);
        ti_t += 1;
        if t.is_null() {
            continue;
        }
        if !((*t).function.acp1
            != ::core::mem::transmute::<Option<unsafe extern "C" fn(&mut GameState, *mut mobj_t) -> ()>, actionf_p1>(
                Some(P_MobjThinker as unsafe extern "C" fn(&mut GameState, *mut mobj_t) -> ()),
            ))
        {
            let mut m: *mut mobj_t = t as *mut mobj_t;
            mix(g, (*m).x as uint32_t);
            mix(g, (*m).y as uint32_t);
            mix(g, (*m).z as uint32_t);
            mix(g, (*m).angle as uint32_t);
            mix(g, (*m).momx as uint32_t);
            mix(g, (*m).momy as uint32_t);
            mix(g, (*m).momz as uint32_t);
            mix(g, (*m).type_0 as uint32_t);
            mix(g, (*m).health as uint32_t);
            mix(g, (*m).flags as uint32_t);
            mix(g.alias(), 
                (*m).state.offset_from(&raw mut g.info.states as *mut state_t) as ::core::ffi::c_long
                    as uint32_t,
            );
            mix(g, (*m).tics as uint32_t);
            mix(g, (*m).movedir as uint32_t);
            mix(g, (*m).movecount as uint32_t);
            mix(g, (*m).reactiontime as uint32_t);
        }
    }
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if !(g.g_game.playeringame[i as usize] == 0) {
            let mut p: *mut player_t =
                (&raw mut g.g_game.players as *mut player_t).offset(i as isize) as *mut player_t;
            mix(g, (*p).playerstate as uint32_t);
            mix(g, (*p).health as uint32_t);
            mix(g, (*p).armorpoints as uint32_t);
            mix(g, (*p).armortype as uint32_t);
            mix(g, (*p).readyweapon as uint32_t);
            mix(g, (*p).pendingweapon as uint32_t);
            mix(g, (*p).killcount as uint32_t);
            mix(g, (*p).itemcount as uint32_t);
            mix(g, (*p).secretcount as uint32_t);
            mix(g, (*p).damagecount as uint32_t);
            mix(g, (*p).bonuscount as uint32_t);
            let mut j: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            while j < NUMAMMO as ::core::ffi::c_int {
                mix(g, (*p).ammo[j as usize] as uint32_t);
                j += 1;
            }
            let mut j_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            while j_0 < NUMWEAPONS as ::core::ffi::c_int {
                mix(g, (*p).weaponowned[j_0 as usize]);
                j_0 += 1;
            }
            let mut j_1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            while j_1 < NUMPOWERS as ::core::ffi::c_int {
                mix(g, (*p).powers[j_1 as usize] as uint32_t);
                j_1 += 1;
            }
            let mut j_2: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            while j_2 < NUMCARDS as ::core::ffi::c_int {
                mix(g, (*p).cards[j_2 as usize]);
                j_2 += 1;
            }
        }
        i += 1;
    }
    return g.oracle_state.h;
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
