//! Stubs for networking and other subsystems not needed headless (C: dummy.c).

pub struct DummyState {
    #[deprecated(note = "C compatibility: stub from dummy.c, there is no net client")]
    pub net_client_connected: bool,
    #[deprecated(note = "C compatibility: stub from dummy.c, there is no net client")]
    pub drone: bool,
}
impl DummyState {
    #[allow(deprecated)]
    pub const fn new() -> Self {
        Self {
            net_client_connected: false,
            drone: false,
        }
    }
}
