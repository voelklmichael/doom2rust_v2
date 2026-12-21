//! Stubs for networking and other subsystems not needed headless (C: dummy.c).
#[allow(unused_imports)]
use crate::prelude::*;

pub struct DummyState {
    pub net_client_connected: bool,
    pub drone: bool,
}
impl DummyState {
    pub const fn new() -> Self {
        Self {
            net_client_connected: false,
            drone: false,
        }
    }
}

impl Default for DummyState {
    fn default() -> Self {
        Self::new()
    }
}
