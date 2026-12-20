use ::libc;
use crate::types::*;
extern "C" {
    fn Z_Free(ptr: *mut ::core::ffi::c_void);
    fn P_PlayerThink(player: *mut player_t);
    fn P_RespawnSpecials();
    fn P_UpdateSpecials();
    static mut netgame: boolean;
    static mut menuactive: boolean;
    static mut paused: boolean;
    static mut consoleplayer: ::core::ffi::c_int;
    static mut demoplayback: boolean;
    static mut players: [player_t; 4];
    static mut playeringame: [boolean; 4];
}
#[no_mangle]
pub static mut leveltime: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut thinkercap: thinker_t = thinker_s {
    prev: ::core::ptr::null::<thinker_s>() as *mut thinker_s,
    next: ::core::ptr::null::<thinker_s>() as *mut thinker_s,
    function: actionf_t { acv: None },
};
#[no_mangle]
pub unsafe extern "C" fn P_InitThinkers() {
    thinkercap.next = &raw mut thinkercap as *mut thinker_s;
    thinkercap.prev = thinkercap.next;
}
#[no_mangle]
pub unsafe extern "C" fn P_AddThinker(mut thinker: *mut thinker_t) {
    (*thinkercap.prev).next = thinker as *mut thinker_s;
    (*thinker).next = &raw mut thinkercap as *mut thinker_s;
    (*thinker).prev = thinkercap.prev;
    thinkercap.prev = thinker as *mut thinker_s;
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
    currentthinker = thinkercap.next as *mut thinker_t;
    while currentthinker != &raw mut thinkercap {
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
    if paused != 0 {
        return;
    }
    if netgame == 0
        && menuactive != 0
        && demoplayback == 0
        && players[consoleplayer as usize].viewz != 1 as ::core::ffi::c_int
    {
        return;
    }
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if playeringame[i as usize] != 0 {
            P_PlayerThink((&raw mut players as *mut player_t).offset(i as isize) as *mut player_t);
        }
        i += 1;
    }
    P_RunThinkers();
    P_UpdateSpecials();
    P_RespawnSpecials();
    leveltime += 1;
}
