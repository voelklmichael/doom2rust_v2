//! Keyboard, mouse and joystick state from which the player's commands are built.

pub struct InputState {
    pub gamekeydown: Keys,
    pub turnheld: i32,
    pub mousearray: [bool; 8],
    pub mousex: i32,
    pub mousey: i32,
    pub dclicktime: i32,
    pub dclickstate: bool,
    pub dclicks: i32,
    pub dclicktime2: i32,
    pub dclickstate2: bool,
    pub dclicks2: i32,
    pub joyxmove: i32,
    pub joyymove: i32,
    pub joystrafemove: i32,
    pub joyarray: [bool; 20],
    pub next_weapon: i32,
    pub forwardmove: [i32; 2],
    pub sidemove: [i32; 2],
}
impl InputState {
    pub const fn new() -> Self {
        Self {
            gamekeydown: Keys([false; 256]),
            turnheld: 0,
            mousearray: [false; 8],
            mousex: 0,
            mousey: 0,
            dclicktime: 0,
            dclickstate: false,
            dclicks: 0,
            dclicktime2: 0,
            dclickstate2: false,
            dclicks2: 0,
            joyxmove: 0,
            joyymove: 0,
            joystrafemove: 0,
            joyarray: [false; 20],
            next_weapon: 0,
            forwardmove: [0x19, 0x32],
            sidemove: [0x18, 0x28],
        }
    }
}

/// Which keys are held down, indexed by key code.
pub struct Keys([bool; 256]);
impl Keys {
    pub fn release_all(&mut self) {
        self.0 = [false; 256];
    }
}
impl core::ops::Index<u8> for Keys {
    type Output = bool;
    fn index(&self, key: u8) -> &bool {
        &self.0[usize::from(key)]
    }
}
impl core::ops::IndexMut<u8> for Keys {
    fn index_mut(&mut self, key: u8) -> &mut bool {
        &mut self.0[usize::from(key)]
    }
}

impl InputState {
    /// Is the mouse button down that a control is bound to?
    pub fn mouse_down(&self, button: Option<usize>) -> bool {
        button.is_some_and(|b| self.mousearray[b])
    }
    /// Is the joystick button down that a control is bound to?
    pub fn joy_down(&self, button: Option<usize>) -> bool {
        button.is_some_and(|b| self.joyarray[b])
    }
}
