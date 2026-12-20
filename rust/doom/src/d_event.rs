use crate::types::*;
use crate::src::game::GAME;
#[no_mangle]
pub unsafe extern "C" fn D_PostEvent(mut ev: *mut event_t) {
    GAME.d_event.events[GAME.d_event.eventhead as usize] = *ev;
    GAME.d_event.eventhead = (GAME.d_event.eventhead + 1 as ::core::ffi::c_int) % MAXEVENTS;
}
#[no_mangle]
pub unsafe extern "C" fn D_PopEvent() -> *mut event_t {
    let mut result: *mut event_t = ::core::ptr::null_mut::<event_t>();
    if GAME.d_event.eventtail == GAME.d_event.eventhead {
        return ::core::ptr::null_mut::<event_t>();
    }
    result = (&raw mut GAME.d_event.events as *mut event_t).offset(GAME.d_event.eventtail as isize) as *mut event_t;
    GAME.d_event.eventtail = (GAME.d_event.eventtail + 1 as ::core::ffi::c_int) % MAXEVENTS;
    return result;
}

pub struct DEventState {
    pub events: [event_t; 64],
    pub eventhead: ::core::ffi::c_int,
    pub eventtail: ::core::ffi::c_int,
}
impl DEventState {
    pub const fn new() -> Self {
        Self {
            events: [event_t {
    type_0: ev_keydown,
    data1: 0,
    data2: 0,
    data3: 0,
    data4: 0,
}; 64],
            eventhead: 0,
            eventtail: 0,
        }
    }
}
