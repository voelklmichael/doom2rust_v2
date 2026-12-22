//! Keyboard, mouse and joystick state from which the player's commands are built.

pub struct InputState {
    pub gamekeydown: [bool; 256],
    pub turnheld: i32,
    pub mousearray: [bool; 9],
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
    pub joyarray: [bool; 21],
    pub next_weapon: i32,
    pub forwardmove: [i32; 2],
    pub sidemove: [i32; 2],
}
impl InputState {
    pub const fn new() -> Self {
        Self {
            gamekeydown: [false; 256],
            turnheld: 0,
            mousearray: [false; 9],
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
            joyarray: [false; 21],
            next_weapon: 0,
            forwardmove: [0x19, 0x32],
            sidemove: [0x18, 0x28],
        }
    }
}
