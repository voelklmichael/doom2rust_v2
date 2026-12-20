use ::libc;
use crate::types::*;
use crate::src::g_game::{consoleplayer};
use crate::src::p_mobj::{P_RespawnSpecials};
use crate::src::p_spec::{P_UpdateSpecials};
use crate::src::p_user::{P_PlayerThink};
use crate::src::z_zone::{Z_Free};
use crate::src::game::GAME;
#[no_mangle]
pub unsafe extern "C" fn P_InitThinkers() {
    GAME.p_tick.thinkercap.next = &raw mut GAME.p_tick.thinkercap as *mut thinker_s;
    GAME.p_tick.thinkercap.prev = GAME.p_tick.thinkercap.next;
}
#[no_mangle]
pub unsafe extern "C" fn P_AddThinker(mut thinker: *mut thinker_t) {
    (*GAME.p_tick.thinkercap.prev).next = thinker as *mut thinker_s;
    (*thinker).next = &raw mut GAME.p_tick.thinkercap as *mut thinker_s;
    (*thinker).prev = GAME.p_tick.thinkercap.prev;
    GAME.p_tick.thinkercap.prev = thinker as *mut thinker_s;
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
pub unsafe extern "C" fn P_RunThinkers() {
    let mut currentthinker: *mut thinker_t = ::core::ptr::null_mut::<thinker_t>();
    currentthinker = GAME.p_tick.thinkercap.next as *mut thinker_t;
    while currentthinker != &raw mut GAME.p_tick.thinkercap {
        if (*currentthinker).function.acv
            == ::core::mem::transmute::<::libc::intptr_t, actionf_v>(
                -(1 as ::core::ffi::c_int) as ::libc::intptr_t,
            )
        {
            (*(*currentthinker).next).prev = (*currentthinker).prev;
            (*(*currentthinker).prev).next = (*currentthinker).next;
            Z_Free(currentthinker as *mut ::core::ffi::c_void);
        } else if (*currentthinker).function.acp1.is_some() {
            (*currentthinker)
                .function
                .acp1
                .expect("non-null function pointer")(
                currentthinker as *mut ::core::ffi::c_void
            );
        }
        currentthinker = (*currentthinker).next as *mut thinker_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_Ticker() {
    let mut i: ::core::ffi::c_int = 0;
    if GAME.g_game.paused != 0 {
        return;
    }
    if GAME.g_game.netgame == 0
        && GAME.m_menu.menuactive != 0
        && GAME.g_game.demoplayback == 0
        && GAME.g_game.players[consoleplayer as usize].viewz != 1 as ::core::ffi::c_int
    {
        return;
    }
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if GAME.g_game.playeringame[i as usize] != 0 {
            P_PlayerThink((&raw mut GAME.g_game.players as *mut player_t).offset(i as isize) as *mut player_t);
        }
        i += 1;
    }
    P_RunThinkers();
    P_UpdateSpecials();
    P_RespawnSpecials();
    GAME.p_tick.leveltime += 1;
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
