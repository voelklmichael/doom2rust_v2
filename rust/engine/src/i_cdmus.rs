//! CD music stub (C: i_cdmus.c).
#[allow(unused_imports)]
use crate::prelude::*;

pub struct ICdmusState {
    pub cd_Error: i32,
}
impl ICdmusState {
    pub const fn new() -> Self {
        Self { cd_Error: 0 }
    }
}

impl Default for ICdmusState {
    fn default() -> Self {
        Self::new()
    }
}
