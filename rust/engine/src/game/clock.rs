//! The clock of the game (C: i_timer.c).
use crate::game::GameState;

pub const TICRATE: i32 = 35;

impl GameState {
    /// Milliseconds since the clock was read for the first time.
    pub fn time_ms(&mut self) -> i32 {
        let now = self.host.ticks_ms();
        let start = *self.clock_start.get_or_insert(now);
        now.wrapping_sub(start) as i32
    }
    /// The same in tics.
    pub fn time(&mut self) -> i32 {
        ((self.time_ms() as u32).wrapping_mul(TICRATE as u32) / 1000) as i32
    }
}
