//! Demo recording and playback.
use crate::prelude::*;

pub struct DemoState {
    pub demoname: String,
    pub demorecording: bool,
    pub longtics: bool,
    pub demoplayback: bool,
    pub netdemo: bool,
    pub demobuffer: Vec<u8>,
    pub demo_p: usize,
    pub demoend: usize,
    pub singledemo: bool,
    pub timingdemo: bool,
    pub nodrawers: bool,
    pub starttime: i32,
    pub defdemoname: String,
    pub lowres_turn: bool,
}
impl DemoState {
    pub const fn new() -> Self {
        Self {
            demoname: String::new(),
            demorecording: false,
            longtics: false,
            demoplayback: false,
            netdemo: false,
            demobuffer: Vec::new(),
            demo_p: 0,
            demoend: 0,
            singledemo: false,
            timingdemo: false,
            nodrawers: false,
            starttime: 0,
            defdemoname: String::new(),
            lowres_turn: false,
        }
    }
}
