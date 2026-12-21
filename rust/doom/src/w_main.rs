#![forbid(unsafe_code)]
//! WAD loading from the command line and autoload (C: w_main.c).
use crate::src::d_iwad::{D_TryFindWADByName};
use crate::src::m_argv::{M_CheckParmWithArgs};
use crate::src::w_wad::{W_AddFile};
use crate::src::game::{GameState};
pub fn W_ParseCommandLine(g: &mut GameState) -> bool {
    let mut modifiedgame: bool = false;
    let mut p: i32 = 0;
    p = M_CheckParmWithArgs(g, "-file", 1);
    if p != 0 {
        modifiedgame = true;
        loop {
            p += 1;
            if !(p != g.m_argv.myargc
                && g.m_argv.first_byte(p)
                    != '-' as i32)
            {
                break;
            }
            let filename = D_TryFindWADByName(&g.m_argv.args[p as usize]);
            println!(" adding {}", filename);
            W_AddFile(g, &filename);
        }
    }
    modifiedgame
}
