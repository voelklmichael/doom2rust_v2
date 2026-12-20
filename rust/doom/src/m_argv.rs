use crate::types::*;
use crate::src::game::{GameState};

/// Case-insensitive search for `check` in the command line (index 0 is the program name).
/// Returns the index of the parameter, or 0 if absent. `num_args` parameters must follow it.
pub fn M_CheckParmWithArgs(g: &mut GameState, check: &str, num_args: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut i = 1;
    while i < g.m_argv.myargc - num_args {
        if g.m_argv.args[i as usize].eq_ignore_ascii_case(check) {
            return i;
        }
        i += 1;
    }
    return 0;
}
pub fn M_ParmExists(g: &mut GameState, check: &str) -> boolean {
    return (M_CheckParm(g, check) != 0) as ::core::ffi::c_int as boolean;
}
pub fn M_CheckParm(g: &mut GameState, check: &str) -> ::core::ffi::c_int {
    return M_CheckParmWithArgs(g, check, 0);
}
/// Response files (`@file`) are not supported in this port (same as the C port, where
/// LoadResponseFile was a stub).
pub fn M_FindResponseFile(_g: &mut GameState) {}
pub fn M_GetExecutableName(g: &GameState) -> &str {
    let a = g.m_argv.args[0].as_str();
    a.rsplit('/').next().unwrap_or(a)
}

pub struct MArgvState {
    pub myargc: ::core::ffi::c_int,
    /// Command line arguments (index 0 = program name).
    pub args: Vec<String>,
    /// NUL-terminated copies for the remaining C-string consumers; see [`MArgvState::arg`].
    cargs: Vec<::std::ffi::CString>,
}
impl MArgvState {
    pub const fn new() -> Self {
        Self { myargc: 0, args: Vec::new(), cargs: Vec::new() }
    }
    pub fn set(&mut self, args: Vec<String>) {
        self.cargs = args
            .iter()
            .map(|a| ::std::ffi::CString::new(a.replace('\0', "")).unwrap_or_default())
            .collect();
        self.myargc = args.len() as ::core::ffi::c_int;
        self.args = args;
    }
    /// Argument `i` as a C string pointer (valid while the state is alive and unchanged).
    pub fn arg(&self, i: ::core::ffi::c_int) -> *mut ::core::ffi::c_char {
        self.cargs[i as usize].as_ptr() as *mut ::core::ffi::c_char
    }
}
