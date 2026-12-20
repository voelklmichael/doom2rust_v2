use crate::types::*;

use crate::src::game::{GameState};
#[no_mangle]
pub unsafe extern "C" fn I_ShutdownJoystick() {}
#[no_mangle]
pub unsafe extern "C" fn I_InitJoystick() {}
#[no_mangle]
pub unsafe extern "C" fn I_UpdateJoystick() {}

pub struct IJoystickState {
    pub usejoystick: ::core::ffi::c_int,
    pub joystick_index: ::core::ffi::c_int,
    pub joystick_x_axis: ::core::ffi::c_int,
    pub joystick_x_invert: ::core::ffi::c_int,
    pub joystick_y_axis: ::core::ffi::c_int,
    pub joystick_y_invert: ::core::ffi::c_int,
    pub joystick_strafe_axis: ::core::ffi::c_int,
    pub joystick_strafe_invert: ::core::ffi::c_int,
    pub joystick_physical_buttons: [::core::ffi::c_int; 10],
}
impl IJoystickState {
    pub const fn new() -> Self {
        Self {
            usejoystick: 0 as ::core::ffi::c_int,
            joystick_index: -(1 as ::core::ffi::c_int),
            joystick_x_axis: 0 as ::core::ffi::c_int,
            joystick_x_invert: 0 as ::core::ffi::c_int,
            joystick_y_axis: 1 as ::core::ffi::c_int,
            joystick_y_invert: 0 as ::core::ffi::c_int,
            joystick_strafe_axis: -(1 as ::core::ffi::c_int),
            joystick_strafe_invert: 0 as ::core::ffi::c_int,
            joystick_physical_buttons: [
    0 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
    2 as ::core::ffi::c_int,
    3 as ::core::ffi::c_int,
    4 as ::core::ffi::c_int,
    5 as ::core::ffi::c_int,
    6 as ::core::ffi::c_int,
    7 as ::core::ffi::c_int,
    8 as ::core::ffi::c_int,
    9 as ::core::ffi::c_int,
],
        }
    }
}
