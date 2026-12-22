//! Default key/mouse/joystick bindings (C: m_controls.c).
use crate::types::*;

pub const KEY_ENTER: i32 = 13;
pub const KEY_BACKSPACE: i32 = 0x7f_i32;
/// Number keys 1-8 select weapons (not configurable in this port).
pub const KEY_WEAPONS: [i32; 8] = [49, 50, 51, 52, 53, 54, 55, 56];

pub struct MControlsState {
    pub key_multi_msgplayer: [i32; 8],
}
impl MControlsState {
    pub const fn new() -> Self {
        Self {
            key_multi_msgplayer: [0; 8],
        }
    }
}

pub const KEY_RIGHT: i32 = KEY_RIGHTARROW;
pub const KEY_LEFT: i32 = KEY_LEFTARROW;
pub const KEY_UP: i32 = KEY_UPARROW;
pub const KEY_DOWN: i32 = KEY_DOWNARROW;
pub const KEY_STRAFELEFT: i32 = KEY_STRAFE_L;
pub const KEY_STRAFERIGHT: i32 = KEY_STRAFE_R;
pub const KEY_STRAFE: i32 = KEY_RALT;
pub const KEY_SPEED: i32 = KEY_RSHIFT;
pub const MOUSEBFIRE: i32 = 0;
pub const MOUSEBSTRAFE: i32 = 1;
pub const MOUSEBFORWARD: i32 = 2;
pub const MOUSEBSTRAFELEFT: i32 = -1;
pub const MOUSEBSTRAFERIGHT: i32 = -1;
pub const MOUSEBBACKWARD: i32 = -1;
pub const MOUSEBUSE: i32 = -1;
pub const MOUSEBPREVWEAPON: i32 = -1;
pub const MOUSEBNEXTWEAPON: i32 = -1;
pub const KEY_MESSAGE_REFRESH: i32 = KEY_ENTER;
pub const KEY_DEMO_QUIT: i32 = 'q' as i32;
pub const KEY_SPY: i32 = KEY_F12;
pub const KEY_MULTI_MSG: i32 = 't' as i32;
pub const KEY_PREVWEAPON: i32 = 0;
pub const KEY_NEXTWEAPON: i32 = 0;
pub const KEY_MAP_NORTH: i32 = KEY_UPARROW;
pub const KEY_MAP_SOUTH: i32 = KEY_DOWNARROW;
pub const KEY_MAP_EAST: i32 = KEY_RIGHTARROW;
pub const KEY_MAP_WEST: i32 = KEY_LEFTARROW;
pub const KEY_MAP_ZOOMIN: i32 = '=' as i32;
pub const KEY_MAP_ZOOMOUT: i32 = '-' as i32;
pub const KEY_MAP_TOGGLE: i32 = KEY_TAB;
pub const KEY_MAP_MAXZOOM: i32 = '0' as i32;
pub const KEY_MAP_FOLLOW: i32 = 'f' as i32;
pub const KEY_MAP_GRID: i32 = 'g' as i32;
pub const KEY_MAP_MARK: i32 = 'm' as i32;
pub const KEY_MAP_CLEARMARK: i32 = 'c' as i32;
pub const KEY_MENU_ACTIVATE: i32 = KEY_ESCAPE;
pub const KEY_MENU_UP: i32 = KEY_UPARROW;
pub const KEY_MENU_DOWN: i32 = KEY_DOWNARROW;
pub const KEY_MENU_LEFT: i32 = KEY_LEFTARROW;
pub const KEY_MENU_RIGHT: i32 = KEY_RIGHTARROW;
pub const KEY_MENU_BACK: i32 = KEY_BACKSPACE;
pub const KEY_MENU_FORWARD: i32 = KEY_ENTER;
pub const KEY_MENU_CONFIRM: i32 = 'y' as i32;
pub const KEY_MENU_ABORT: i32 = 'n' as i32;
pub const KEY_MENU_HELP: i32 = KEY_F1;
pub const KEY_MENU_SAVE: i32 = KEY_F2;
pub const KEY_MENU_LOAD: i32 = KEY_F3;
pub const KEY_MENU_VOLUME: i32 = KEY_F4;
pub const KEY_MENU_DETAIL: i32 = KEY_F5;
pub const KEY_MENU_QSAVE: i32 = KEY_F6;
pub const KEY_MENU_ENDGAME: i32 = KEY_F7;
pub const KEY_MENU_MESSAGES: i32 = KEY_F8;
pub const KEY_MENU_QLOAD: i32 = KEY_F9;
pub const KEY_MENU_QUIT: i32 = KEY_F10;
pub const KEY_MENU_GAMMA: i32 = KEY_F11;
pub const KEY_MENU_INCSCREEN: i32 = KEY_EQUALS;
pub const KEY_MENU_DECSCREEN: i32 = KEY_MINUS;
pub const KEY_MENU_SCREENSHOT: i32 = 0;
pub const JOYBFIRE: i32 = 0;
pub const JOYBSTRAFE: i32 = 1;
pub const JOYBUSE: i32 = 3;
pub const JOYBSPEED: i32 = 2;
pub const JOYBSTRAFELEFT: i32 = -1;
pub const JOYBSTRAFERIGHT: i32 = -1;
pub const JOYBPREVWEAPON: i32 = -1;
pub const JOYBNEXTWEAPON: i32 = -1;
pub const JOYBMENU: i32 = -1;
pub const DCLICK_USE: i32 = 1;
