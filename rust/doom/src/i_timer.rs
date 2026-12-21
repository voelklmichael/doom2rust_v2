#![forbid(unsafe_code)]
//! Timer: tic counter and sleeping (C: i_timer.c).
use crate::types::*;
use crate::src::doomgeneric_headless::{DG_GetTicksMs, DG_SleepMs};
use crate::src::game::{GameState};
pub fn I_GetTicks(g: &mut GameState) -> i32 {
    DG_GetTicksMs(g) as i32
}
pub fn I_GetTime(g: &mut GameState) -> i32 {
    let mut ticks: u32 = 0;
    ticks = I_GetTicks(g) as u32;
    if g.i_timer.basetime == 0_u32 {
        g.i_timer.basetime = ticks;
    }
    ticks = ticks.wrapping_sub(g.i_timer.basetime);
    ticks
        .wrapping_mul(TICRATE as u32)
        .wrapping_div(1000_u32) as i32
}
pub fn I_GetTimeMS(g: &mut GameState) -> i32 {
    let mut ticks: u32 = 0;
    ticks = I_GetTicks(g) as u32;
    if g.i_timer.basetime == 0_u32 {
        g.i_timer.basetime = ticks;
    }
    ticks.wrapping_sub(g.i_timer.basetime) as i32
}
pub fn I_Sleep(g: &mut GameState, ms: i32) {
    DG_SleepMs(g, ms as u32);
}
pub fn I_WaitVBL(_count: i32) {}
pub fn I_InitTimer() {}

pub struct ITimerState {
    pub basetime: u32,
}
impl ITimerState {
    pub const fn new() -> Self {
        Self {
            basetime: 0_u32,
        }
    }
}
