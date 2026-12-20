use crate::types::*;
use crate::src::doomgeneric_headless::{DG_GetTicksMs, DG_SleepMs};
use crate::src::game::{GameState};
#[no_mangle]
pub unsafe extern "C" fn I_GetTicks(g: &mut GameState) -> ::core::ffi::c_int {
    return DG_GetTicksMs(g) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn I_GetTime(g: &mut GameState) -> ::core::ffi::c_int {
    let mut ticks: uint32_t = 0;
    ticks = I_GetTicks(g) as uint32_t;
    if g.i_timer.basetime == 0 as uint32_t {
        g.i_timer.basetime = ticks;
    }
    ticks = ticks.wrapping_sub(g.i_timer.basetime);
    return ticks
        .wrapping_mul(TICRATE as uint32_t)
        .wrapping_div(1000 as uint32_t) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn I_GetTimeMS(g: &mut GameState) -> ::core::ffi::c_int {
    let mut ticks: uint32_t = 0;
    ticks = I_GetTicks(g) as uint32_t;
    if g.i_timer.basetime == 0 as uint32_t {
        g.i_timer.basetime = ticks;
    }
    return ticks.wrapping_sub(g.i_timer.basetime) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn I_Sleep(g: &mut GameState, mut ms: ::core::ffi::c_int) {
    DG_SleepMs(g, ms as uint32_t);
}
#[no_mangle]
pub unsafe extern "C" fn I_WaitVBL(mut count: ::core::ffi::c_int) {}
#[no_mangle]
pub unsafe extern "C" fn I_InitTimer() {}

pub struct ITimerState {
    pub basetime: uint32_t,
}
impl ITimerState {
    pub const fn new() -> Self {
        Self {
            basetime: 0 as uint32_t,
        }
    }
}
