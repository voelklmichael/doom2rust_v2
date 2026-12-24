//! The events that come from the keyboard (C: i_input.c).
use crate::game::GameState;
use crate::prelude::*;

/// An input event. Keys are Doom key codes (`KEY_*`, or the ASCII code of a letter or digit).
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Event {
    /// `typed` is the character the key produces, with shift applied.
    KeyDown {
        key: u8,
        typed: u8,
    },
    KeyUp {
        key: u8,
    },
    #[allow(dead_code)] // no front end reports it yet
    Mouse {
        buttons: u32,
        dx: i32,
        dy: i32,
    },
    #[allow(dead_code)] // no front end reports it yet
    Joystick {
        buttons: u32,
        x: i32,
        y: i32,
        strafe: i32,
    },
    #[allow(dead_code)] // no front end reports it yet
    /// The window was closed.
    Quit,
}

/// What a key types while shift is held.
fn shifted(key: u8) -> u8 {
    match key {
        b'0'..=b'9' => b")!@#$%^&*("[(key - b'0') as usize],
        b'\'' | b'^' => b'"',
        b',' => b'<',
        b'-' => b'_',
        b'.' => b'>',
        b'/' => b'?',
        b';' => b':',
        b'=' => b'+',
        b'\\' => b'!',
        b'`' => b'\'',
        128.. => 0,
        _ => key.to_ascii_uppercase(),
    }
}

/// What happened since the last call, up to the first key that was released.
pub fn poll_events(g: &mut GameState) -> Vec<Event> {
    let mut events = Vec::new();
    let make_tic = g.main_loop.make_tic();
    while let Some((is_pressed, key)) = g.host.poll_key(make_tic) {
        if key == KEY_RSHIFT {
            g.is_shift_down = is_pressed;
        }
        // key 0 is one that the game does not know
        if key != 0 {
            events.push(if is_pressed {
                let typed = if g.is_shift_down { shifted(key) } else { key };
                Event::KeyDown { key, typed }
            } else {
                Event::KeyUp { key }
            });
        }
        if !is_pressed {
            break;
        }
    }
    events
}
