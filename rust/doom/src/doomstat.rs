use crate::types::*;
#[no_mangle]
pub static mut gamemode: GameMode_t = indetermined;
#[no_mangle]
pub static mut gamemission: GameMission_t = doom;
#[no_mangle]
pub static mut gameversion: GameVersion_t = exe_final2;
#[no_mangle]
pub static mut gamedescription: *mut ::core::ffi::c_char =
    ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
#[no_mangle]
pub static mut modifiedgame: boolean = 0;
