//! Input event and ticcmd/button definitions (C: d_event.c).
use crate::types::*;
pub fn post_event(d_event: &mut crate::d_event::EventQueue, ev: &Event) {
    d_event.events[d_event.eventhead as usize] = *ev;
    d_event.eventhead = (d_event.eventhead + 1) % MAXEVENTS;
}
pub fn pop_event(d_event: &mut crate::d_event::EventQueue) -> Option<Event> {
    if d_event.eventtail == d_event.eventhead {
        return None;
    }
    let result = d_event.events[d_event.eventtail as usize];
    d_event.eventtail = (d_event.eventtail + 1) % MAXEVENTS;
    Some(result)
}

pub struct EventQueue {
    pub events: [Event; 64],
    pub eventhead: i32,
    pub eventtail: i32,
}
impl EventQueue {
    pub const fn new() -> Self {
        Self {
            events: [Event::Quit; 64],
            eventhead: 0,
            eventtail: 0,
        }
    }
}

pub const MAXEVENTS: i32 = 64;
