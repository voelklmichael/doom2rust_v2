//! Input event and ticcmd/button definitions (C: d_event.c).
use crate::game::GameState;
use crate::types::*;
pub fn post_event(g: &mut GameState, ev: &Event) {
    g.d_event.events[g.d_event.eventhead as usize] = *ev;
    g.d_event.eventhead = (g.d_event.eventhead + 1) % MAXEVENTS;
}
pub fn pop_event(g: &mut GameState) -> Option<Event> {
    if g.d_event.eventtail == g.d_event.eventhead {
        return None;
    }
    let result = g.d_event.events[g.d_event.eventtail as usize];
    g.d_event.eventtail = (g.d_event.eventtail + 1) % MAXEVENTS;
    Some(result)
}

pub struct DEventState {
    pub events: [Event; 64],
    pub eventhead: i32,
    pub eventtail: i32,
}
impl DEventState {
    pub const fn new() -> Self {
        Self {
            events: [Event::Quit; 64],
            eventhead: 0,
            eventtail: 0,
        }
    }
}

pub const MAXEVENTS: i32 = 64;
