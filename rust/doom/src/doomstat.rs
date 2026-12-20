use crate::types::*;
#[no_mangle]
pub static mut gamemode: GameMode_t = indetermined;
#[no_mangle]
pub static mut gamemission: GameMission_t = doom;
#[no_mangle]
pub static mut gameversion: GameVersion_t = exe_final2;

pub struct DoomstatState {
    pub gamedescription: *mut ::core::ffi::c_char,
    pub modifiedgame: boolean,
}
impl DoomstatState {
    pub const fn new() -> Self {
        Self {
            gamedescription: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
            modifiedgame: 0,
        }
    }
}
