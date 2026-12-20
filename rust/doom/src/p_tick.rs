use ::libc;
use crate::types::*;
use crate::src::p_mobj::{P_RespawnSpecials};
use crate::src::p_spec::{P_UpdateSpecials};
use crate::src::p_user::{P_PlayerThink};
use crate::src::z_zone::{Z_Free};
use crate::src::game::{GameState};
/// Thinker list: `g.p_tick.thinkers` holds the thinkers in insertion order (the same order the
/// original intrusive circular list had). A null entry is a slot freed during `P_RunThinkers`;
/// those are skipped by every walk and compacted away at the end of the run.
#[no_mangle]
pub unsafe extern "C" fn P_InitThinkers(g: &mut GameState) {
    g.p_tick.thinkers.clear();
}
#[no_mangle]
pub unsafe extern "C" fn P_AddThinker(g: &mut GameState, mut thinker: *mut thinker_t) {
    g.p_tick.thinkers.push(thinker);
}
#[no_mangle]
pub unsafe extern "C" fn P_RemoveThinker(mut thinker: *mut thinker_t) {
    (*thinker).function.acv = ::core::mem::transmute::<::libc::intptr_t, actionf_v>(
        -(1 as ::core::ffi::c_int) as ::libc::intptr_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn P_AllocateThinker(mut thinker: *mut thinker_t) {}
#[no_mangle]
pub unsafe extern "C" fn P_RunThinkers(g: &mut GameState) {
    // Thinkers added while running are appended and run in the same pass (as in the linked list).
    let mut i: usize = 0;
    while i < g.p_tick.thinkers.len() {
        let currentthinker: *mut thinker_t = g.p_tick.thinkers[i];
        if currentthinker.is_null() {
            i += 1;
            continue;
        }
        if (*currentthinker).function.acv
            == ::core::mem::transmute::<::libc::intptr_t, actionf_v>(
                -(1 as ::core::ffi::c_int) as ::libc::intptr_t,
            )
        {
            g.p_tick.thinkers[i] = ::core::ptr::null_mut();
            Z_Free(g, currentthinker as *mut ::core::ffi::c_void);
        } else if (*currentthinker).function.acp1.is_some() {
            (*currentthinker)
                .function
                .acp1
                .expect("non-null function pointer")(g, 
                currentthinker as *mut ::core::ffi::c_void
            );
        }
        i += 1;
    }
    g.p_tick.thinkers.retain(|t| !t.is_null());
}
#[no_mangle]
pub unsafe extern "C" fn P_Ticker(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    if g.g_game.paused != 0 {
        return;
    }
    if g.g_game.netgame == 0
        && g.m_menu.menuactive != 0
        && g.g_game.demoplayback == 0
        && g.g_game.players[g.g_game.consoleplayer as usize].viewz != 1 as ::core::ffi::c_int
    {
        return;
    }
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if g.g_game.playeringame[i as usize] != 0 {
            P_PlayerThink(g.alias(), (&raw mut g.g_game.players as *mut player_t).offset(i as isize) as *mut player_t);
        }
        i += 1;
    }
    P_RunThinkers(g);
    P_UpdateSpecials(g);
    P_RespawnSpecials(g);
    g.p_tick.leveltime += 1;
}

pub struct PTickState {
    pub leveltime: ::core::ffi::c_int,
    pub thinkers: Vec<*mut thinker_t>,
}
impl PTickState {
    pub const fn new() -> Self {
        Self {
            leveltime: 0,
            thinkers: Vec::new(),
        }
    }
}
