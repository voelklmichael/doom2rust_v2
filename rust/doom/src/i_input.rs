#![forbid(unsafe_code)]
use crate::types::*;
use crate::src::d_event::{D_PostEvent};
use crate::src::doomgeneric_headless::{DG_GetKey};
use crate::src::game::{GameState};
fn TranslateKey(key: u8) -> u8 {
    return key;
}
fn GetTypedChar(g: &mut GameState, mut key: u8) -> u8 {
    key = TranslateKey(key);
    if g.i_input.shiftdown > 0 {
        if key as i32 >= 0
            && (key as usize)
                < (::core::mem::size_of::<[i8; 128]>() as usize)
                    .wrapping_div(::core::mem::size_of::<i8>() as usize)
        {
            key = g.i_input.shiftxform[key as usize] as u8;
        } else {
            key = 0_u8;
        }
    }
    return key;
}
fn UpdateShiftStatus(g: &mut GameState, 
    pressed: i32,
    key: u8,
) {
    let mut change: i32 = 0;
    if pressed != 0 {
        change = 1;
    } else {
        change = -1;
    }
    if key as i32 == KEY_RSHIFT {
        g.i_input.shiftdown += change;
    }
}
pub fn I_GetEvent(g: &mut GameState) {
    let mut event: event_t = event_t {
        type_0: ev_keydown,
        data1: 0,
        data2: 0,
        data3: 0,
        data4: 0,
    };
    while let Some((pressed, key)) = DG_GetKey(g) {
        UpdateShiftStatus(g, pressed, key);
        if pressed != 0 {
            event.type_0 = ev_keydown;
            event.data1 = TranslateKey(key) as i32;
            event.data2 = GetTypedChar(g, key) as i32;
            if event.data1 != 0 {
                D_PostEvent(g, &event);
            }
        } else {
            event.type_0 = ev_keyup;
            event.data1 = TranslateKey(key) as i32;
            event.data2 = 0;
            if event.data1 != 0 {
                D_PostEvent(g, &event);
            }
            break;
        }
    }
}
pub fn I_InitInput() {}

pub struct IInputState {
    pub vanilla_keyboard_mapping: i32,
    pub shiftdown: i32,
    pub shiftxform: [i8; 128],
}
impl IInputState {
    pub const fn new() -> Self {
        Self {
            vanilla_keyboard_mapping: 1,
            shiftdown: 0,
            shiftxform: [
    0 as i8,
    1 as i8,
    2 as i8,
    3 as i8,
    4 as i8,
    5 as i8,
    6 as i8,
    7 as i8,
    8 as i8,
    9 as i8,
    10 as i8,
    11 as i8,
    12 as i8,
    13 as i8,
    14 as i8,
    15 as i8,
    16 as i8,
    17 as i8,
    18 as i8,
    19 as i8,
    20 as i8,
    21 as i8,
    22 as i8,
    23 as i8,
    24 as i8,
    25 as i8,
    26 as i8,
    27 as i8,
    28 as i8,
    29 as i8,
    30 as i8,
    31 as i8,
    ' ' as i32 as i8,
    '!' as i32 as i8,
    '"' as i32 as i8,
    '#' as i32 as i8,
    '$' as i32 as i8,
    '%' as i32 as i8,
    '&' as i32 as i8,
    '"' as i32 as i8,
    '(' as i32 as i8,
    ')' as i32 as i8,
    '*' as i32 as i8,
    '+' as i32 as i8,
    '<' as i32 as i8,
    '_' as i32 as i8,
    '>' as i32 as i8,
    '?' as i32 as i8,
    ')' as i32 as i8,
    '!' as i32 as i8,
    '@' as i32 as i8,
    '#' as i32 as i8,
    '$' as i32 as i8,
    '%' as i32 as i8,
    '^' as i32 as i8,
    '&' as i32 as i8,
    '*' as i32 as i8,
    '(' as i32 as i8,
    ':' as i32 as i8,
    ':' as i32 as i8,
    '<' as i32 as i8,
    '+' as i32 as i8,
    '>' as i32 as i8,
    '?' as i32 as i8,
    '@' as i32 as i8,
    'A' as i32 as i8,
    'B' as i32 as i8,
    'C' as i32 as i8,
    'D' as i32 as i8,
    'E' as i32 as i8,
    'F' as i32 as i8,
    'G' as i32 as i8,
    'H' as i32 as i8,
    'I' as i32 as i8,
    'J' as i32 as i8,
    'K' as i32 as i8,
    'L' as i32 as i8,
    'M' as i32 as i8,
    'N' as i32 as i8,
    'O' as i32 as i8,
    'P' as i32 as i8,
    'Q' as i32 as i8,
    'R' as i32 as i8,
    'S' as i32 as i8,
    'T' as i32 as i8,
    'U' as i32 as i8,
    'V' as i32 as i8,
    'W' as i32 as i8,
    'X' as i32 as i8,
    'Y' as i32 as i8,
    'Z' as i32 as i8,
    '[' as i32 as i8,
    '!' as i32 as i8,
    ']' as i32 as i8,
    '"' as i32 as i8,
    '_' as i32 as i8,
    '\'' as i32 as i8,
    'A' as i32 as i8,
    'B' as i32 as i8,
    'C' as i32 as i8,
    'D' as i32 as i8,
    'E' as i32 as i8,
    'F' as i32 as i8,
    'G' as i32 as i8,
    'H' as i32 as i8,
    'I' as i32 as i8,
    'J' as i32 as i8,
    'K' as i32 as i8,
    'L' as i32 as i8,
    'M' as i32 as i8,
    'N' as i32 as i8,
    'O' as i32 as i8,
    'P' as i32 as i8,
    'Q' as i32 as i8,
    'R' as i32 as i8,
    'S' as i32 as i8,
    'T' as i32 as i8,
    'U' as i32 as i8,
    'V' as i32 as i8,
    'W' as i32 as i8,
    'X' as i32 as i8,
    'Y' as i32 as i8,
    'Z' as i32 as i8,
    '{' as i32 as i8,
    '|' as i32 as i8,
    '}' as i32 as i8,
    '~' as i32 as i8,
    127 as i8,
],
        }
    }
}
