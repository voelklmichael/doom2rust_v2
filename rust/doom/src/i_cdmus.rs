#![forbid(unsafe_code)]
use crate::src::game::{GameState};

pub struct ICdmusState {
    pub cd_Error: ::core::ffi::c_int,
}
impl ICdmusState {
    pub const fn new() -> Self {
        Self {
            cd_Error: 0,
        }
    }
}
