use crate::types::*;
use crate::src::game::{GameState};
extern "C" {
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn M_CheckParmWithArgs(g: &mut GameState, 
    mut check: *mut ::core::ffi::c_char,
    mut num_args: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    i = 1 as ::core::ffi::c_int;
    while i < g.m_argv.myargc - num_args {
        if strcasecmp(check, *g.m_argv.myargv.offset(i as isize)) == 0 {
            return i;
        }
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn M_ParmExists(g: &mut GameState, mut check: *mut ::core::ffi::c_char) -> boolean {
    return (M_CheckParm(g, check) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn M_CheckParm(g: &mut GameState, mut check: *mut ::core::ffi::c_char) -> ::core::ffi::c_int {
    return M_CheckParmWithArgs(g, check, 0 as ::core::ffi::c_int);
}
unsafe extern "C" fn LoadResponseFile(mut argv_index: ::core::ffi::c_int) {}
#[no_mangle]
pub unsafe extern "C" fn M_FindResponseFile(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    i = 1 as ::core::ffi::c_int;
    while i < g.m_argv.myargc {
        if *(*g.m_argv.myargv.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            == '@' as i32
        {
            LoadResponseFile(i);
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn M_GetExecutableName(g: &mut GameState) -> *mut ::core::ffi::c_char {
    let mut sep: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    sep = strrchr(
        *g.m_argv.myargv.offset(0 as ::core::ffi::c_int as isize),
        DIR_SEPARATOR,
    );
    if sep.is_null() {
        return *g.m_argv.myargv.offset(0 as ::core::ffi::c_int as isize);
    } else {
        return sep.offset(1 as ::core::ffi::c_int as isize);
    };
}

pub struct MArgvState {
    pub myargc: ::core::ffi::c_int,
    pub myargv: *mut *mut ::core::ffi::c_char,
}
impl MArgvState {
    pub const fn new() -> Self {
        Self {
            myargc: 0,
            myargv: ::core::ptr::null::<*mut ::core::ffi::c_char>() as *mut *mut ::core::ffi::c_char,
        }
    }
}
