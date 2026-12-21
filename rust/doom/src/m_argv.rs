#![forbid(unsafe_code)]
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

pub struct MArgvState {
    pub myargc: ::core::ffi::c_int,
    /// Command line arguments (index 0 = program name).
    pub args: Vec<String>,
}
impl MArgvState {
    pub const fn new() -> Self {
        Self { myargc: 0, args: Vec::new() }
    }
    pub fn set(&mut self, args: Vec<String>) {
        self.myargc = args.len() as ::core::ffi::c_int;
        self.args = args;
    }
    /// First byte of argument `i` (0 for an empty argument), like `argv[i][0]`.
    pub fn first_byte(&self, i: ::core::ffi::c_int) -> ::core::ffi::c_int {
        self.args[i as usize].bytes().next().unwrap_or(0) as ::core::ffi::c_int
    }
}
