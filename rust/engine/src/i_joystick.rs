//! Joystick stub (C: i_joystick.c).
#[allow(unused_imports)]
use crate::prelude::*;

pub fn I_InitJoystick() {}

pub struct IJoystickState {
    pub usejoystick: i32,
    pub joystick_index: i32,
    pub joystick_x_axis: i32,
    pub joystick_x_invert: i32,
    pub joystick_y_axis: i32,
    pub joystick_y_invert: i32,
    pub joystick_strafe_axis: i32,
    pub joystick_strafe_invert: i32,
    pub joystick_physical_buttons: [i32; 10],
}
impl IJoystickState {
    pub const fn new() -> Self {
        Self {
            usejoystick: 0,
            joystick_index: -1,
            joystick_x_axis: 0,
            joystick_x_invert: 0,
            joystick_y_axis: 1,
            joystick_y_invert: 0,
            joystick_strafe_axis: -1,
            joystick_strafe_invert: 0,
            joystick_physical_buttons: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
        }
    }
}

impl Default for IJoystickState {
    fn default() -> Self {
        Self::new()
    }
}
