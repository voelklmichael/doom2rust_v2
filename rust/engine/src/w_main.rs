//! WAD loading from the command line and autoload (C: w_main.c).
use crate::d_iwad::D_TryFindWADByName;
use crate::game::GameState;
use crate::m_argv::M_CheckParmWithArgs;
#[allow(unused_imports)]
use crate::prelude::*;
use crate::w_wad::W_AddFile;
pub fn W_ParseCommandLine(g: &mut GameState) -> bool {
    let mut modifiedgame: bool = false;
    let mut p: i32;
    p = M_CheckParmWithArgs(g, "-file", 1);
    if p != 0 {
        modifiedgame = true;
        loop {
            p += 1;
            if !(p != g.m_argv.myargc && g.m_argv.first_byte(p) != '-' as i32) {
                break;
            }
            let filename = {
                let a = g.m_argv.args[p as usize].clone();
                D_TryFindWADByName(g, &a)
            };
            host_println!(g, " adding {}", filename);
            W_AddFile(g, &filename);
        }
    }
    modifiedgame
}
