use ::libc;
use crate::types::*;
use crate::src::p_mobj::{P_RespawnSpecials};
use crate::src::p_spec::{P_UpdateSpecials};
use crate::src::p_user::{P_PlayerThink};
use crate::src::z_zone::{Z_Free};
use crate::src::game::{GameState};
#[no_mangle]
pub unsafe extern "C" fn P_InitThinkers(g: &mut GameState) {
    g.p_tick.thinkercap.next = &raw mut g.p_tick.thinkercap as *mut thinker_s;
    g.p_tick.thinkercap.prev = g.p_tick.thinkercap.next;
}
#[no_mangle]
pub unsafe extern "C" fn P_AddThinker(g: &mut GameState, mut thinker: *mut thinker_t) {
    (*g.p_tick.thinkercap.prev).next = thinker as *mut thinker_s;
    (*thinker).next = &raw mut g.p_tick.thinkercap as *mut thinker_s;
    (*thinker).prev = g.p_tick.thinkercap.prev;
    g.p_tick.thinkercap.prev = thinker as *mut thinker_s;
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
    let mut currentthinker: *mut thinker_t = ::core::ptr::null_mut::<thinker_t>();
    currentthinker = g.p_tick.thinkercap.next as *mut thinker_t;
    while currentthinker != &raw mut g.p_tick.thinkercap {
        if (*currentthinker).function.acv
            == ::core::mem::transmute::<::libc::intptr_t, actionf_v>(
                -(1 as ::core::ffi::c_int) as ::libc::intptr_t,
            )
        {
            (*(*currentthinker).next).prev = (*currentthinker).prev;
            (*(*currentthinker).prev).next = (*currentthinker).next;
            Z_Free(g, currentthinker as *mut ::core::ffi::c_void);
        } else if (*currentthinker).function.acp1.is_some() {
            (*currentthinker)
                .function
                .acp1
                .expect("non-null function pointer")(g, 
                currentthinker as *mut ::core::ffi::c_void
            );
        }
        currentthinker = (*currentthinker).next as *mut thinker_t;
    }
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
    pub thinkercap: thinker_t,
}
impl PTickState {
    pub const fn new() -> Self {
        Self {
            leveltime: 0,
            thinkercap: thinker_s {
    prev: ::core::ptr::null::<thinker_s>() as *mut thinker_s,
    next: ::core::ptr::null::<thinker_s>() as *mut thinker_s,
    function: actionf_t { acv: None },
},
        }
    }
}
