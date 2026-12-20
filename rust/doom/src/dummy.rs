use crate::types::*;
#[no_mangle]
pub static mut net_client_connected: boolean = false_0 as boolean;
#[no_mangle]
pub static mut drone: boolean = false_0 as boolean;
#[no_mangle]
pub unsafe extern "C" fn I_InitTimidityConfig() {}
