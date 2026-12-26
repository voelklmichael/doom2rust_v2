//! Which key of the keyboard is which key of the game.
use doom_engine::*;
use sdl2::keyboard::{Keycode, Scancode};

/// Physical keys (layout independent, so alternative layouts such as Neo2
/// keep the classic Doom positions); letters and digits fall back to keycodes.
pub fn doom_key(sc: Option<Scancode>, k: Option<Keycode>) -> Option<u8> {
    let k = match sc {
        Some(Scancode::Comma) => return Some(KEY_STRAFE_L),
        Some(Scancode::Period) => return Some(KEY_STRAFE_R),
        Some(Scancode::Minus) => return Some(b'-'),
        Some(Scancode::Equals) => return Some(b'='),
        Some(Scancode::Space) => return Some(KEY_USE),
        Some(Scancode::LCtrl | Scancode::RCtrl) => return Some(KEY_FIRE),
        Some(Scancode::LShift | Scancode::RShift) => return Some(KEY_SHIFT),
        Some(Scancode::LAlt | Scancode::RAlt) => return Some(KEY_ALT),
        _ => k?,
    };
    Some(match k {
        Keycode::UP => KEY_UP_ARROW,
        Keycode::DOWN => KEY_DOWN_ARROW,
        Keycode::LEFT => KEY_LEFT_ARROW,
        Keycode::RIGHT => KEY_RIGHT_ARROW,
        Keycode::LCTRL | Keycode::RCTRL => KEY_FIRE,
        Keycode::LSHIFT | Keycode::RSHIFT => KEY_SHIFT,
        Keycode::LALT | Keycode::RALT => KEY_ALT,
        Keycode::SPACE => KEY_USE,
        Keycode::RETURN | Keycode::KP_ENTER => KEY_ENTER,
        Keycode::ESCAPE => KEY_ESCAPE,
        Keycode::TAB => KEY_TAB,
        Keycode::BACKSPACE => KEY_BACKSPACE,
        Keycode::COMMA => KEY_STRAFE_L,
        Keycode::PERIOD => KEY_STRAFE_R,
        Keycode::MINUS | Keycode::KP_MINUS => b'-',
        Keycode::EQUALS => b'=',
        Keycode::F1 => KEY_F1,
        Keycode::F2 => KEY_F2,
        Keycode::F3 => KEY_F3,
        Keycode::F4 => KEY_F4,
        Keycode::F5 => KEY_F5,
        Keycode::F6 => KEY_F6,
        Keycode::F7 => KEY_F7,
        Keycode::F8 => KEY_F8,
        Keycode::F9 => KEY_F9,
        Keycode::F10 => KEY_F10,
        Keycode::F11 => KEY_F11,
        Keycode::F12 => KEY_F12,
        k => {
            let n = k.into_i32();
            // SDL keycodes of printable keys are their ASCII codes
            if (b'a' as i32..=b'z' as i32).contains(&n) || (b'0' as i32..=b'9' as i32).contains(&n)
            {
                n as u8
            } else {
                return None;
            }
        }
    })
}

/// Whether the player moves with this key.
pub fn is_movement(key: u8) -> bool {
    matches!(
        key,
        KEY_UP_ARROW
            | KEY_DOWN_ARROW
            | KEY_LEFT_ARROW
            | KEY_RIGHT_ARROW
            | KEY_STRAFE_L
            | KEY_STRAFE_R
    )
}
