use crate::types::*;

pub struct DoomstatState {
    pub gamedescription: *mut ::core::ffi::c_char,
    pub modifiedgame: boolean,
    pub gamemode: GameMode_t,
    pub gamemission: GameMission_t,
    pub gameversion: GameVersion_t,
}
impl DoomstatState {
    pub const fn new() -> Self {
        Self {
            gamedescription: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
            modifiedgame: 0,
            gamemode: indetermined,
            gamemission: doom,
            gameversion: exe_final2,
        }
    }
}
