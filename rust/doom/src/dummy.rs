use crate::types::*;
#[no_mangle]
pub unsafe extern "C" fn I_InitTimidityConfig() {}

pub struct DummyState {
    pub net_client_connected: boolean,
    pub drone: boolean,
}
impl DummyState {
    pub const fn new() -> Self {
        Self {
            net_client_connected: false_0 as boolean,
            drone: false_0 as boolean,
        }
    }
}
