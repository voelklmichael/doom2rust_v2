//! System services: zone sizing, ticks, error/quit handling (C: i_system.c).
use crate::game::GameState;
use crate::m_argv::M_CheckParmWithArgs;
use crate::m_misc::M_StrToInt;
#[allow(unused_imports)]
use crate::prelude::*;
use crate::types::*;
pub fn I_AtExit(g: &mut GameState, func: atexit_func_t, run_on_error: bool) {
    g.i_system.exit_funcs.push((func, run_on_error));
}
pub fn I_Tactile(_on: i32, _off: i32, _total: i32) {}
pub fn I_PrintBanner(g: &mut GameState, msg: &str) {
    let mut i: i32;
    let spaces: i32 = 35_usize.wrapping_sub(msg.len().wrapping_div(2_usize)) as i32;
    i = 0;
    while i < spaces {
        host_print!(g, " ");
        i += 1;
    }
    host_println!(g, "{}", msg);
}
pub fn I_PrintDivider(g: &mut GameState) {
    let mut i: i32;
    i = 0;
    while i < 75 {
        host_print!(g, "=");
        i += 1;
    }
    host_println!(g);
}
pub fn I_PrintStartupBanner(g: &mut GameState, gamedescription: &str) {
    I_PrintDivider(g);
    I_PrintBanner(g, gamedescription);
    I_PrintDivider(g);
    host_print!(g, " Doom Generic is free software, covered by the GNU General Public\n License. There is NO warranty; not even for MERCHANTABILITY or FITNESS\n FOR A PARTICULAR PURPOSE. You are welcome to change and distribute\n copies under certain conditions. See the source for more information.\n");
    I_PrintDivider(g);
}
pub fn I_ConsoleStdout() -> bool {
    false
}
pub fn I_Quit(g: &mut GameState) {
    // most recently registered first, like the C list
    let funcs = g.i_system.exit_funcs.clone();
    for (func, _) in funcs.iter().rev() {
        func(g);
    }
}
pub fn I_Error(g: &mut GameState, msg: &str) -> ! {
    if g.i_system.already_quitting {
        host_eprintln!(g, "Warning: recursive call to I_Error detected.");
    } else {
        g.i_system.already_quitting = true;
    }
    host_eprint!(g, "{}\n\n", msg);
    let funcs = g.i_system.exit_funcs.clone();
    for (func, run_on_error) in funcs.iter().rev() {
        if *run_on_error {
            func(g);
        }
    }
    g.host.fatal(msg)
}
const MEM_DUMP_DOS622: [u8; 10] = [0x57, 0x92, 0x19, 0, 0xf4, 0x06, 0x70, 0, 0x16, 0];
/// `size` (1, 2 or 4) bytes of the emulated DOS low memory at `offset`, little endian.
pub fn I_MemoryValue(g: &mut GameState, offset: usize, size: usize) -> u32 {
    memdump_init(g);
    let d = &g.i_system.dos_mem_dump;
    (0..size).fold(0u32, |v, k| v | (d[offset + k] as u32) << (8 * k))
}
fn memdump_init(g: &mut GameState) {
    if !g.i_system.memdump_initialised {
        g.i_system.memdump_initialised = true;
        let p = M_CheckParmWithArgs(g, "-setmem", 1);
        if p > 0 {
            let setmem_arg = g.m_argv.args[(p + 1) as usize].clone();
            if setmem_arg.eq_ignore_ascii_case("dos622") {
                g.i_system.dos_mem_dump = MEM_DUMP_DOS622;
            }
            if setmem_arg.eq_ignore_ascii_case("dos71") {
                g.i_system.dos_mem_dump = g.i_system.mem_dump_win98;
            } else if setmem_arg.eq_ignore_ascii_case("dosbox") {
                g.i_system.dos_mem_dump = g.i_system.mem_dump_dosbox;
            } else {
                // custom dump: up to DOS_MEM_DUMP_SIZE integers following -setmem
                let mut p = p;
                let mut i = 0usize;
                while i < DOS_MEM_DUMP_SIZE as usize {
                    p += 1;
                    if p >= g.m_argv.myargc || g.m_argv.first_byte(p) == '-' as i32 {
                        break;
                    }
                    let mut val: i32 = 0;
                    M_StrToInt(&g.m_argv.args[p as usize], &mut val);
                    g.i_system.mem_dump_custom[i] = val as u8;
                    i += 1;
                }
                g.i_system.dos_mem_dump = g.i_system.mem_dump_custom;
            }
        }
    }
}

pub struct ISystemState {
    pub exit_funcs: Vec<(atexit_func_t, bool)>,
    pub already_quitting: bool,
    pub mem_dump_win98: [u8; 10],
    pub mem_dump_dosbox: [u8; 10],
    pub mem_dump_custom: [u8; 10],
    pub dos_mem_dump: [u8; 10],
    pub memdump_initialised: bool,
}
impl ISystemState {
    pub const fn new() -> Self {
        Self {
            exit_funcs: Vec::new(),
            already_quitting: false,
            mem_dump_win98: [
                0x9e_i32 as u8,
                0xf_i32 as u8,
                0xc9_i32 as u8,
                0_u8,
                0x65_i32 as u8,
                0x4_i32 as u8,
                0x70_i32 as u8,
                0_u8,
                0x16_i32 as u8,
                0_u8,
            ],
            mem_dump_dosbox: [
                0_u8,
                0_u8,
                0_u8,
                0xf1_i32 as u8,
                0_u8,
                0_u8,
                0_u8,
                0_u8,
                0x7_i32 as u8,
                0_u8,
            ],
            mem_dump_custom: [0; 10],
            dos_mem_dump: MEM_DUMP_DOS622,
            memdump_initialised: false,
        }
    }
}

impl Default for ISystemState {
    fn default() -> Self {
        Self::new()
    }
}
