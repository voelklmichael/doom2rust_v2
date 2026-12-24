//! Default key/mouse/joystick bindings (C: m_controls.c).
use crate::types::*;

/// Number keys 1-8 select weapons (not configurable in this port).
pub const KEY_WEAPONS: [u8; 8] = [49, 50, 51, 52, 53, 54, 55, 56];

pub struct ControlsState {
    pub key_multi_msgplayer: [u8; 8],
}
impl ControlsState {
    pub const fn new() -> Self {
        Self {
            key_multi_msgplayer: [0; 8],
        }
    }
}

pub const KEY_RIGHT: u8 = KEY_RIGHTARROW;
pub const KEY_LEFT: u8 = KEY_LEFTARROW;
pub const KEY_UP: u8 = KEY_UPARROW;
pub const KEY_DOWN: u8 = KEY_DOWNARROW;
pub const KEY_STRAFELEFT: u8 = KEY_STRAFE_L;
pub const KEY_STRAFERIGHT: u8 = KEY_STRAFE_R;
pub const KEY_STRAFE: u8 = KEY_RALT;
pub const KEY_SPEED: u8 = KEY_RSHIFT;
pub const MOUSEBFIRE: Option<usize> = Some(0);
pub const MOUSEBSTRAFE: Option<usize> = Some(1);
pub const MOUSEBFORWARD: Option<usize> = Some(2);
pub const MOUSEBSTRAFELEFT: Option<usize> = None;
pub const MOUSEBSTRAFERIGHT: Option<usize> = None;
pub const MOUSEBBACKWARD: Option<usize> = None;
pub const MOUSEBUSE: Option<usize> = None;
pub const MOUSEBPREVWEAPON: Option<usize> = None;
pub const MOUSEBNEXTWEAPON: Option<usize> = None;
pub const KEY_MESSAGE_REFRESH: u8 = KEY_ENTER;
pub const KEY_DEMO_QUIT: u8 = b'q';
pub const KEY_SPY: u8 = KEY_F12;
pub const KEY_MULTI_MSG: u8 = b't';
pub const KEY_PREVWEAPON: u8 = 0;
pub const KEY_NEXTWEAPON: u8 = 0;
pub const KEY_MAP_NORTH: u8 = KEY_UPARROW;
pub const KEY_MAP_SOUTH: u8 = KEY_DOWNARROW;
pub const KEY_MAP_EAST: u8 = KEY_RIGHTARROW;
pub const KEY_MAP_WEST: u8 = KEY_LEFTARROW;
pub const KEY_MAP_ZOOMIN: u8 = b'=';
pub const KEY_MAP_ZOOMOUT: u8 = b'-';
pub const KEY_MAP_TOGGLE: u8 = KEY_TAB;
pub const KEY_MAP_MAXZOOM: u8 = b'0';
pub const KEY_MAP_FOLLOW: u8 = b'f';
pub const KEY_MAP_GRID: u8 = b'g';
pub const KEY_MAP_MARK: u8 = b'm';
pub const KEY_MAP_CLEARMARK: u8 = b'c';
pub const KEY_MENU_ACTIVATE: u8 = KEY_ESCAPE;
pub const KEY_MENU_UP: u8 = KEY_UPARROW;
pub const KEY_MENU_DOWN: u8 = KEY_DOWNARROW;
pub const KEY_MENU_LEFT: u8 = KEY_LEFTARROW;
pub const KEY_MENU_RIGHT: u8 = KEY_RIGHTARROW;
pub const KEY_MENU_BACK: u8 = KEY_BACKSPACE;
pub const KEY_MENU_FORWARD: u8 = KEY_ENTER;
pub const KEY_MENU_CONFIRM: u8 = b'y';
pub const KEY_MENU_ABORT: u8 = b'n';
pub const KEY_MENU_HELP: u8 = KEY_F1;
pub const KEY_MENU_SAVE: u8 = KEY_F2;
pub const KEY_MENU_LOAD: u8 = KEY_F3;
pub const KEY_MENU_VOLUME: u8 = KEY_F4;
pub const KEY_MENU_DETAIL: u8 = KEY_F5;
pub const KEY_MENU_QSAVE: u8 = KEY_F6;
pub const KEY_MENU_ENDGAME: u8 = KEY_F7;
pub const KEY_MENU_MESSAGES: u8 = KEY_F8;
pub const KEY_MENU_QLOAD: u8 = KEY_F9;
pub const KEY_MENU_QUIT: u8 = KEY_F10;
pub const KEY_MENU_GAMMA: u8 = KEY_F11;
pub const KEY_MENU_INCSCREEN: u8 = KEY_EQUALS;
pub const KEY_MENU_DECSCREEN: u8 = KEY_MINUS;
pub const KEY_MENU_SCREENSHOT: Option<u8> = None;
pub const JOYBFIRE: Option<usize> = Some(0);
pub const JOYBSTRAFE: Option<usize> = Some(1);
pub const JOYBUSE: Option<usize> = Some(3);
pub const JOYBSPEED: Option<usize> = Some(2);
pub const JOYBSTRAFELEFT: Option<usize> = None;
pub const JOYBSTRAFERIGHT: Option<usize> = None;
pub const JOYBPREVWEAPON: Option<usize> = None;
pub const JOYBNEXTWEAPON: Option<usize> = None;
pub const JOYBMENU: Option<usize> = None;
pub const DCLICK_USE: i32 = 1;

pub const KEY_MINUS: u8 = 0x2d;
pub const KEY_EQUALS: u8 = 0x3d;
