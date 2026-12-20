use crate::types::*;
use crate::src::m_config::{M_BindVariable};
use crate::src::m_misc::{M_snprintf};
use crate::src::game::GAME;
#[no_mangle]
pub unsafe extern "C" fn I_ShutdownJoystick() {}
#[no_mangle]
pub unsafe extern "C" fn I_InitJoystick() {}
#[no_mangle]
pub unsafe extern "C" fn I_UpdateJoystick() {}
#[no_mangle]
pub unsafe extern "C" fn I_BindJoystickVariables() {
    let mut i: ::core::ffi::c_int = 0;
    M_BindVariable(GAME.alias(), 
        b"use_joystick\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut GAME.i_joystick.usejoystick as *mut ::core::ffi::c_void,
    );
    M_BindVariable(GAME.alias(), 
        b"joystick_index\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut GAME.i_joystick.joystick_index as *mut ::core::ffi::c_void,
    );
    M_BindVariable(GAME.alias(), 
        b"joystick_x_axis\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut GAME.i_joystick.joystick_x_axis as *mut ::core::ffi::c_void,
    );
    M_BindVariable(GAME.alias(), 
        b"joystick_y_axis\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut GAME.i_joystick.joystick_y_axis as *mut ::core::ffi::c_void,
    );
    M_BindVariable(GAME.alias(), 
        b"joystick_strafe_axis\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut GAME.i_joystick.joystick_strafe_axis as *mut ::core::ffi::c_void,
    );
    M_BindVariable(GAME.alias(), 
        b"joystick_x_invert\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut GAME.i_joystick.joystick_x_invert as *mut ::core::ffi::c_void,
    );
    M_BindVariable(GAME.alias(), 
        b"joystick_y_invert\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut GAME.i_joystick.joystick_y_invert as *mut ::core::ffi::c_void,
    );
    M_BindVariable(GAME.alias(), 
        b"joystick_strafe_invert\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut GAME.i_joystick.joystick_strafe_invert as *mut ::core::ffi::c_void,
    );
    i = 0 as ::core::ffi::c_int;
    while i < NUM_VIRTUAL_BUTTONS {
        let mut name: [::core::ffi::c_char; 32] = [0; 32];
        M_snprintf(
            &raw mut name as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
            b"joystick_physical_button%i\0" as *const u8 as *const ::core::ffi::c_char,
            i,
        );
        M_BindVariable(GAME.alias(), 
            &raw mut name as *mut ::core::ffi::c_char,
            (&raw mut GAME.i_joystick.joystick_physical_buttons as *mut ::core::ffi::c_int).offset(i as isize)
                as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
        );
        i += 1;
    }
}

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
