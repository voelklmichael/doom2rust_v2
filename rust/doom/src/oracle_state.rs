use crate::types::*;
use crate::src::g_game::{gameepisode, gamemap, gamestate, playeringame, players};
use crate::src::info::{states};
use crate::src::p_mobj::{P_MobjThinker};
use crate::src::p_tick::{leveltime, thinkercap};
use crate::src::game::GAME;
unsafe extern "C" fn mix(mut v: uint32_t) {
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < 4 as ::core::ffi::c_int {
        GAME.oracle_state.h ^= (v >> 8 as ::core::ffi::c_int * i & 0xff as uint32_t) as uint64_t;
        GAME.oracle_state.h = (GAME.oracle_state.h as ::core::ffi::c_ulonglong).wrapping_mul(1099511628211 as ::core::ffi::c_ulonglong)
            as uint64_t as uint64_t;
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn Oracle_StateHash() -> uint64_t {
    GAME.oracle_state.h = 1469598103934665603 as uint64_t;
    mix(gamestate as uint32_t);
    mix(gamemap as uint32_t);
    mix(gameepisode as uint32_t);
    mix(leveltime as uint32_t);
    mix(GAME.m_random.prndindex as uint32_t);
    mix(GAME.m_random.rndindex as uint32_t);
    if gamestate as ::core::ffi::c_uint != GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint {
        return GAME.oracle_state.h;
    }
    let mut t: *mut thinker_t = thinkercap.next as *mut thinker_t;
    while t != &raw mut thinkercap {
        if !((*t).function.acp1
            != ::core::mem::transmute::<Option<unsafe extern "C" fn(*mut mobj_t) -> ()>, actionf_p1>(
                Some(P_MobjThinker as unsafe extern "C" fn(*mut mobj_t) -> ()),
            ))
        {
            let mut m: *mut mobj_t = t as *mut mobj_t;
            mix((*m).x as uint32_t);
            mix((*m).y as uint32_t);
            mix((*m).z as uint32_t);
            mix((*m).angle as uint32_t);
            mix((*m).momx as uint32_t);
            mix((*m).momy as uint32_t);
            mix((*m).momz as uint32_t);
            mix((*m).type_0 as uint32_t);
            mix((*m).health as uint32_t);
            mix((*m).flags as uint32_t);
            mix(
                (*m).state.offset_from(&raw mut states as *mut state_t) as ::core::ffi::c_long
                    as uint32_t,
            );
            mix((*m).tics as uint32_t);
            mix((*m).movedir as uint32_t);
            mix((*m).movecount as uint32_t);
            mix((*m).reactiontime as uint32_t);
        }
        t = (*t).next as *mut thinker_t;
    }
    let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if !(playeringame[i as usize] == 0) {
            let mut p: *mut player_t =
                (&raw mut players as *mut player_t).offset(i as isize) as *mut player_t;
            mix((*p).playerstate as uint32_t);
            mix((*p).health as uint32_t);
            mix((*p).armorpoints as uint32_t);
            mix((*p).armortype as uint32_t);
            mix((*p).readyweapon as uint32_t);
            mix((*p).pendingweapon as uint32_t);
            mix((*p).killcount as uint32_t);
            mix((*p).itemcount as uint32_t);
            mix((*p).secretcount as uint32_t);
            mix((*p).damagecount as uint32_t);
            mix((*p).bonuscount as uint32_t);
            let mut j: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            while j < NUMAMMO as ::core::ffi::c_int {
                mix((*p).ammo[j as usize] as uint32_t);
                j += 1;
            }
            let mut j_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            while j_0 < NUMWEAPONS as ::core::ffi::c_int {
                mix((*p).weaponowned[j_0 as usize]);
                j_0 += 1;
            }
            let mut j_1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            while j_1 < NUMPOWERS as ::core::ffi::c_int {
                mix((*p).powers[j_1 as usize] as uint32_t);
                j_1 += 1;
            }
            let mut j_2: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            while j_2 < NUMCARDS as ::core::ffi::c_int {
                mix((*p).cards[j_2 as usize]);
                j_2 += 1;
            }
        }
        i += 1;
    }
    return GAME.oracle_state.h;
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
