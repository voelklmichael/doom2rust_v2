#![forbid(unsafe_code)]
//! Stubs for networking and other subsystems not needed headless (C: dummy.c).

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
