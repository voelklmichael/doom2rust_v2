use crate::types::*;
use crate::src::d_event::{D_PostEvent};
use crate::src::doomgeneric_headless::{DG_GetKey};
use crate::src::game::{GameState};
unsafe extern "C" fn TranslateKey(mut key: ::core::ffi::c_uchar) -> ::core::ffi::c_uchar {
    return key;
}
unsafe extern "C" fn GetTypedChar(g: &mut GameState, mut key: ::core::ffi::c_uchar) -> ::core::ffi::c_uchar {
    key = TranslateKey(key);
    if g.i_input.shiftdown > 0 as ::core::ffi::c_int {
        if key as ::core::ffi::c_int >= 0 as ::core::ffi::c_int
            && (key as usize)
                < (::core::mem::size_of::<[::core::ffi::c_char; 128]>() as usize)
                    .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>() as usize)
        {
            key = g.i_input.shiftxform[key as usize] as ::core::ffi::c_uchar;
        } else {
            key = 0 as ::core::ffi::c_uchar;
        }
    }
    return key;
}
unsafe extern "C" fn UpdateShiftStatus(g: &mut GameState, 
    mut pressed: ::core::ffi::c_int,
    mut key: ::core::ffi::c_uchar,
) {
    let mut change: ::core::ffi::c_int = 0;
    if pressed != 0 {
        change = 1 as ::core::ffi::c_int;
    } else {
        change = -(1 as ::core::ffi::c_int);
    }
    if key as ::core::ffi::c_int == KEY_RSHIFT {
        g.i_input.shiftdown += change;
    }
}
#[no_mangle]
pub unsafe extern "C" fn I_GetEvent(g: &mut GameState) {
    let mut event: event_t = event_t {
        type_0: ev_keydown,
        data1: 0,
        data2: 0,
        data3: 0,
        data4: 0,
    };
    let mut pressed: ::core::ffi::c_int = 0;
    let mut key: ::core::ffi::c_uchar = 0;
    while DG_GetKey(g, &raw mut pressed, &raw mut key) != 0 {
        UpdateShiftStatus(g, pressed, key);
        if pressed != 0 {
            event.type_0 = ev_keydown;
            event.data1 = TranslateKey(key) as ::core::ffi::c_int;
            event.data2 = GetTypedChar(g, key) as ::core::ffi::c_int;
            if event.data1 != 0 as ::core::ffi::c_int {
                D_PostEvent(g, &raw mut event);
            }
        } else {
            event.type_0 = ev_keyup;
            event.data1 = TranslateKey(key) as ::core::ffi::c_int;
            event.data2 = 0 as ::core::ffi::c_int;
            if event.data1 != 0 as ::core::ffi::c_int {
                D_PostEvent(g, &raw mut event);
            }
            break;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn I_InitInput() {}

pub struct IInputState {
    pub vanilla_keyboard_mapping: ::core::ffi::c_int,
    pub shiftdown: ::core::ffi::c_int,
    pub shiftxform: [::core::ffi::c_char; 128],
}
impl IInputState {
    pub const fn new() -> Self {
        Self {
            vanilla_keyboard_mapping: 1 as ::core::ffi::c_int,
            shiftdown: 0 as ::core::ffi::c_int,
            shiftxform: [
    0 as ::core::ffi::c_int as ::core::ffi::c_char,
    1 as ::core::ffi::c_int as ::core::ffi::c_char,
    2 as ::core::ffi::c_int as ::core::ffi::c_char,
    3 as ::core::ffi::c_int as ::core::ffi::c_char,
    4 as ::core::ffi::c_int as ::core::ffi::c_char,
    5 as ::core::ffi::c_int as ::core::ffi::c_char,
    6 as ::core::ffi::c_int as ::core::ffi::c_char,
    7 as ::core::ffi::c_int as ::core::ffi::c_char,
    8 as ::core::ffi::c_int as ::core::ffi::c_char,
    9 as ::core::ffi::c_int as ::core::ffi::c_char,
    10 as ::core::ffi::c_int as ::core::ffi::c_char,
    11 as ::core::ffi::c_int as ::core::ffi::c_char,
    12 as ::core::ffi::c_int as ::core::ffi::c_char,
    13 as ::core::ffi::c_int as ::core::ffi::c_char,
    14 as ::core::ffi::c_int as ::core::ffi::c_char,
    15 as ::core::ffi::c_int as ::core::ffi::c_char,
    16 as ::core::ffi::c_int as ::core::ffi::c_char,
    17 as ::core::ffi::c_int as ::core::ffi::c_char,
    18 as ::core::ffi::c_int as ::core::ffi::c_char,
    19 as ::core::ffi::c_int as ::core::ffi::c_char,
    20 as ::core::ffi::c_int as ::core::ffi::c_char,
    21 as ::core::ffi::c_int as ::core::ffi::c_char,
    22 as ::core::ffi::c_int as ::core::ffi::c_char,
    23 as ::core::ffi::c_int as ::core::ffi::c_char,
    24 as ::core::ffi::c_int as ::core::ffi::c_char,
    25 as ::core::ffi::c_int as ::core::ffi::c_char,
    26 as ::core::ffi::c_int as ::core::ffi::c_char,
    27 as ::core::ffi::c_int as ::core::ffi::c_char,
    28 as ::core::ffi::c_int as ::core::ffi::c_char,
    29 as ::core::ffi::c_int as ::core::ffi::c_char,
    30 as ::core::ffi::c_int as ::core::ffi::c_char,
    31 as ::core::ffi::c_int as ::core::ffi::c_char,
    ' ' as i32 as ::core::ffi::c_char,
    '!' as i32 as ::core::ffi::c_char,
    '"' as i32 as ::core::ffi::c_char,
    '#' as i32 as ::core::ffi::c_char,
    '$' as i32 as ::core::ffi::c_char,
    '%' as i32 as ::core::ffi::c_char,
    '&' as i32 as ::core::ffi::c_char,
    '"' as i32 as ::core::ffi::c_char,
    '(' as i32 as ::core::ffi::c_char,
    ')' as i32 as ::core::ffi::c_char,
    '*' as i32 as ::core::ffi::c_char,
    '+' as i32 as ::core::ffi::c_char,
    '<' as i32 as ::core::ffi::c_char,
    '_' as i32 as ::core::ffi::c_char,
    '>' as i32 as ::core::ffi::c_char,
    '?' as i32 as ::core::ffi::c_char,
    ')' as i32 as ::core::ffi::c_char,
    '!' as i32 as ::core::ffi::c_char,
    '@' as i32 as ::core::ffi::c_char,
    '#' as i32 as ::core::ffi::c_char,
    '$' as i32 as ::core::ffi::c_char,
    '%' as i32 as ::core::ffi::c_char,
    '^' as i32 as ::core::ffi::c_char,
    '&' as i32 as ::core::ffi::c_char,
    '*' as i32 as ::core::ffi::c_char,
    '(' as i32 as ::core::ffi::c_char,
    ':' as i32 as ::core::ffi::c_char,
    ':' as i32 as ::core::ffi::c_char,
    '<' as i32 as ::core::ffi::c_char,
    '+' as i32 as ::core::ffi::c_char,
    '>' as i32 as ::core::ffi::c_char,
    '?' as i32 as ::core::ffi::c_char,
    '@' as i32 as ::core::ffi::c_char,
    'A' as i32 as ::core::ffi::c_char,
    'B' as i32 as ::core::ffi::c_char,
    'C' as i32 as ::core::ffi::c_char,
    'D' as i32 as ::core::ffi::c_char,
    'E' as i32 as ::core::ffi::c_char,
    'F' as i32 as ::core::ffi::c_char,
    'G' as i32 as ::core::ffi::c_char,
    'H' as i32 as ::core::ffi::c_char,
    'I' as i32 as ::core::ffi::c_char,
    'J' as i32 as ::core::ffi::c_char,
    'K' as i32 as ::core::ffi::c_char,
    'L' as i32 as ::core::ffi::c_char,
    'M' as i32 as ::core::ffi::c_char,
    'N' as i32 as ::core::ffi::c_char,
    'O' as i32 as ::core::ffi::c_char,
    'P' as i32 as ::core::ffi::c_char,
    'Q' as i32 as ::core::ffi::c_char,
    'R' as i32 as ::core::ffi::c_char,
    'S' as i32 as ::core::ffi::c_char,
    'T' as i32 as ::core::ffi::c_char,
    'U' as i32 as ::core::ffi::c_char,
    'V' as i32 as ::core::ffi::c_char,
    'W' as i32 as ::core::ffi::c_char,
    'X' as i32 as ::core::ffi::c_char,
    'Y' as i32 as ::core::ffi::c_char,
    'Z' as i32 as ::core::ffi::c_char,
    '[' as i32 as ::core::ffi::c_char,
    '!' as i32 as ::core::ffi::c_char,
    ']' as i32 as ::core::ffi::c_char,
    '"' as i32 as ::core::ffi::c_char,
    '_' as i32 as ::core::ffi::c_char,
    '\'' as i32 as ::core::ffi::c_char,
    'A' as i32 as ::core::ffi::c_char,
    'B' as i32 as ::core::ffi::c_char,
    'C' as i32 as ::core::ffi::c_char,
    'D' as i32 as ::core::ffi::c_char,
    'E' as i32 as ::core::ffi::c_char,
    'F' as i32 as ::core::ffi::c_char,
    'G' as i32 as ::core::ffi::c_char,
    'H' as i32 as ::core::ffi::c_char,
    'I' as i32 as ::core::ffi::c_char,
    'J' as i32 as ::core::ffi::c_char,
    'K' as i32 as ::core::ffi::c_char,
    'L' as i32 as ::core::ffi::c_char,
    'M' as i32 as ::core::ffi::c_char,
    'N' as i32 as ::core::ffi::c_char,
    'O' as i32 as ::core::ffi::c_char,
    'P' as i32 as ::core::ffi::c_char,
    'Q' as i32 as ::core::ffi::c_char,
    'R' as i32 as ::core::ffi::c_char,
    'S' as i32 as ::core::ffi::c_char,
    'T' as i32 as ::core::ffi::c_char,
    'U' as i32 as ::core::ffi::c_char,
    'V' as i32 as ::core::ffi::c_char,
    'W' as i32 as ::core::ffi::c_char,
    'X' as i32 as ::core::ffi::c_char,
    'Y' as i32 as ::core::ffi::c_char,
    'Z' as i32 as ::core::ffi::c_char,
    '{' as i32 as ::core::ffi::c_char,
    '|' as i32 as ::core::ffi::c_char,
    '}' as i32 as ::core::ffi::c_char,
    '~' as i32 as ::core::ffi::c_char,
    127 as ::core::ffi::c_int as ::core::ffi::c_char,
],
        }
    }
}
