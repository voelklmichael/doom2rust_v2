//! Input event and ticcmd/button definitions (C: d_event.c).
use crate::game::GameState;
#[allow(unused_imports)]
use crate::prelude::*;
use crate::types::*;
pub fn D_PostEvent(g: &mut GameState, ev: &event_t) {
    g.d_event.events[g.d_event.eventhead as usize] = *ev;
    g.d_event.eventhead = (g.d_event.eventhead + 1) % MAXEVENTS;
}
pub fn D_PopEvent(g: &mut GameState) -> Option<event_t> {
    if g.d_event.eventtail == g.d_event.eventhead {
        return None;
    }
    let result = g.d_event.events[g.d_event.eventtail as usize];
    g.d_event.eventtail = (g.d_event.eventtail + 1) % MAXEVENTS;
    Some(result)
}

pub struct DEventState {
    pub events: [event_t; 64],
    pub eventhead: i32,
    pub eventtail: i32,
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

impl Default for DEventState {
    fn default() -> Self {
        Self::new()
    }
}
