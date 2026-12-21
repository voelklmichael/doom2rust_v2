//! Platform input stub, feeds scripted events (C: i_input.c).
use crate::d_event::D_PostEvent;
use crate::d_loop::D_GetMakeTic;
use crate::game::GameState;
#[allow(unused_imports)]
use crate::prelude::*;
use crate::types::*;
fn TranslateKey(key: u8) -> u8 {
    key
}
fn GetTypedChar(g: &mut GameState, mut key: u8) -> u8 {
    key = TranslateKey(key);
    if g.i_input.shiftdown > 0 {
        if key as i32 >= 0
            && (key as usize)
                < (::core::mem::size_of::<[i8; 128]>() as usize)
                    .wrapping_div(::core::mem::size_of::<i8>())
        {
            key = g.i_input.shiftxform[key as usize] as u8;
        } else {
            key = 0_u8;
        }
    }
    key
}
fn UpdateShiftStatus(g: &mut GameState, pressed: i32, key: u8) {
    let change: i32 = if pressed != 0 { 1 } else { -1 };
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
    loop {
        let make_tic = D_GetMakeTic(g);
        let Some((pressed, key)) = g.host.poll_key(make_tic) else {
            break;
        };
        let pressed = pressed as i32;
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
                0_i8,
                1_i8,
                2_i8,
                3_i8,
                4_i8,
                5_i8,
                6_i8,
                7_i8,
                8_i8,
                9_i8,
                10_i8,
                11_i8,
                12_i8,
                13_i8,
                14_i8,
                15_i8,
                16_i8,
                17_i8,
                18_i8,
                19_i8,
                20_i8,
                21_i8,
                22_i8,
                23_i8,
                24_i8,
                25_i8,
                26_i8,
                27_i8,
                28_i8,
                29_i8,
                30_i8,
                31_i8,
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
                127_i8,
            ],
        }
    }
}

impl Default for IInputState {
    fn default() -> Self {
        Self::new()
    }
}
