use crate::types::*;
use crate::src::game::{GameState};
#[no_mangle]
pub unsafe extern "C" fn D_PostEvent(g: &mut GameState, mut ev: *mut event_t) {
    g.d_event.events[g.d_event.eventhead as usize] = *ev;
    g.d_event.eventhead = (g.d_event.eventhead + 1 as ::core::ffi::c_int) % MAXEVENTS;
}
#[no_mangle]
pub unsafe extern "C" fn D_PopEvent(g: &mut GameState) -> *mut event_t {
    let mut result: *mut event_t = ::core::ptr::null_mut::<event_t>();
    if g.d_event.eventtail == g.d_event.eventhead {
        return ::core::ptr::null_mut::<event_t>();
    }
    result = (&raw mut g.d_event.events as *mut event_t).offset(g.d_event.eventtail as isize) as *mut event_t;
    g.d_event.eventtail = (g.d_event.eventtail + 1 as ::core::ffi::c_int) % MAXEVENTS;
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
