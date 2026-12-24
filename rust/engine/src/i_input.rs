//! Platform input stub, feeds scripted events (C: i_input.c).
use crate::d_event::post_event;
use crate::d_loop::get_make_tic;
use crate::game::GameState;
use crate::types::*;
/// The character `key` types.
fn get_typed_char(i_input: &crate::i_input::ShiftState, key: u8) -> u8 {
    if i_input.shiftdown > 0 {
        SHIFTXFORM.get(usize::from(key)).copied().unwrap_or(0)
    } else {
        key
    }
}
fn update_shift_status(i_input: &mut crate::i_input::ShiftState, pressed: bool, key: u8) {
    let change: i32 = if pressed { 1 } else { -1 };
    if key == KEY_RSHIFT {
        i_input.shiftdown += change;
    }
}
pub fn get_event(g: &mut GameState) {
    loop {
        let make_tic = get_make_tic(&g.d_loop);
        let Some((pressed, key)) = g.host.poll_key(make_tic) else {
            break;
        };
        update_shift_status(&mut g.i_input, pressed, key);
        let event = if pressed {
            Event::KeyDown {
                key,
                typed: get_typed_char(&g.i_input, key),
            }
        } else {
            Event::KeyUp { key }
        };
        if key != 0 {
            post_event(&mut g.d_event, &event);
        }
        if !pressed {
            break;
        }
    }
}
pub fn init_input() {}

pub struct ShiftState {
    pub shiftdown: i32,
}
impl ShiftState {
    pub const fn new() -> Self {
        Self { shiftdown: 0 }
    }
}

pub const VANILLA_KEYBOARD_MAPPING: i32 = 1;
pub static SHIFTXFORM: [u8; 128] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31, b' ', b'!', b'"', b'#', b'$', b'%', b'&', b'"', b'(', b')', b'*', b'+',
    b'<', b'_', b'>', b'?', b')', b'!', b'@', b'#', b'$', b'%', b'^', b'&', b'*', b'(', b':', b':',
    b'<', b'+', b'>', b'?', b'@', b'A', b'B', b'C', b'D', b'E', b'F', b'G', b'H', b'I', b'J', b'K',
    b'L', b'M', b'N', b'O', b'P', b'Q', b'R', b'S', b'T', b'U', b'V', b'W', b'X', b'Y', b'Z', b'[',
    b'!', b']', b'"', b'_', b'\'', b'A', b'B', b'C', b'D', b'E', b'F', b'G', b'H', b'I', b'J',
    b'K', b'L', b'M', b'N', b'O', b'P', b'Q', b'R', b'S', b'T', b'U', b'V', b'W', b'X', b'Y', b'Z',
    b'{', b'|', b'}', b'~', 127,
];
