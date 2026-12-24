//! Timer: tic counter and sleeping (C: i_timer.c).
use crate::types::*;
pub fn get_ticks(host: &mut dyn crate::host::Host) -> i32 {
    host.ticks_ms() as i32
}
pub fn get_time(host: &mut dyn crate::host::Host, i_timer: &mut crate::i_timer::TimerState) -> i32 {
    let mut ticks: u32 = get_ticks(&mut *host) as u32;
    if i_timer.basetime == 0_u32 {
        i_timer.basetime = ticks;
    }
    ticks = ticks.wrapping_sub(i_timer.basetime);
    ticks.wrapping_mul(TICRATE as u32).wrapping_div(1000_u32) as i32
}
pub fn get_time_ms(
    host: &mut dyn crate::host::Host,
    i_timer: &mut crate::i_timer::TimerState,
) -> i32 {
    let ticks: u32 = get_ticks(&mut *host) as u32;
    if i_timer.basetime == 0_u32 {
        i_timer.basetime = ticks;
    }
    ticks.wrapping_sub(i_timer.basetime) as i32
}
pub fn i_sleep(host: &mut dyn crate::host::Host, ms: i32) {
    host.sleep_ms(ms as u32);
}
pub fn init_timer() {}

pub struct TimerState {
    pub basetime: u32,
}
impl TimerState {
    pub const fn new() -> Self {
        Self { basetime: 0_u32 }
    }
}
