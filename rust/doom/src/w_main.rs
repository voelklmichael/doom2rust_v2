use crate::types::*;
use crate::src::d_iwad::{D_TryFindWADByName};
use crate::src::m_argv::{M_CheckParmWithArgs};
use crate::src::w_wad::{W_AddFile};
use crate::src::game::{GameState};
#[no_mangle]
pub unsafe extern "C" fn W_ParseCommandLine(g: &mut GameState) -> boolean {
    let mut modifiedgame: boolean = false_0 as boolean;
    let mut p: ::core::ffi::c_int = 0;
    p = M_CheckParmWithArgs(g, "-file", 1 as ::core::ffi::c_int);
    if p != 0 {
        modifiedgame = true_0 as boolean;
        loop {
            p += 1;
            if !(p != g.m_argv.myargc
                && *(g.m_argv.arg(p)).offset(0 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    != '-' as i32)
            {
                break;
            }
            let mut filename: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            filename = D_TryFindWADByName(g.alias(), g.m_argv.arg(p));
            ::std::print!(" adding {}\n", ::std::ffi::CStr::from_ptr(filename).to_string_lossy());
            W_AddFile(g, filename);
        }
    }
    return modifiedgame;
}
