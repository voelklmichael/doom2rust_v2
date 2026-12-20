use crate::types::*;
static mut events: [event_t; 64] = [event_t {
    type_0: ev_keydown,
    data1: 0,
    data2: 0,
    data3: 0,
    data4: 0,
}; 64];
static mut eventhead: ::core::ffi::c_int = 0;
static mut eventtail: ::core::ffi::c_int = 0;
#[no_mangle]
pub unsafe extern "C" fn D_PostEvent(mut ev: *mut event_t) {
    events[eventhead as usize] = *ev;
    eventhead = (eventhead + 1 as ::core::ffi::c_int) % MAXEVENTS;
}
#[no_mangle]
pub unsafe extern "C" fn D_PopEvent() -> *mut event_t {
    let mut result: *mut event_t = ::core::ptr::null_mut::<event_t>();
    if eventtail == eventhead {
        return ::core::ptr::null_mut::<event_t>();
    }
    result = (&raw mut events as *mut event_t).offset(eventtail as isize) as *mut event_t;
    eventtail = (eventtail + 1 as ::core::ffi::c_int) % MAXEVENTS;
    return result;
}
