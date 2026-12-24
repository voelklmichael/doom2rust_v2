//! System services: zone sizing, ticks, error/quit handling (C: i_system.c).
use crate::sim::Sim;
use crate::sim::AsSim;
use crate::game::GameState;
use crate::prelude::*;
pub fn at_exit(i_system: &mut crate::i_system::ExitState, func: AtexitFunc, run_on_error: bool) {
    i_system.exit_funcs.push((func, run_on_error));
}
pub fn print_banner(g: &mut Sim, msg: &str) {
    let spaces: i32 = 35_usize.wrapping_sub(msg.len().wrapping_div(2_usize)) as i32;
    for _ in 0..spaces {
        host_print!(g, " ");
    }
    host_println!(g, "{}", msg);
}
pub fn print_divider(g: &mut Sim) {
    for _ in 0..75 {
        host_print!(g, "=");
    }
    host_println!(g);
}
pub fn print_startup_banner(g: &mut GameState, gamedescription: &str) {
    print_divider(&mut g.sim());
    print_banner(&mut g.sim(), gamedescription);
    print_divider(&mut g.sim());
    host_print!(g, " Doom Generic is free software, covered by the GNU General Public\n License. There is NO warranty; not even for MERCHANTABILITY or FITNESS\n FOR A PARTICULAR PURPOSE. You are welcome to change and distribute\n copies under certain conditions. See the source for more information.\n");
    print_divider(&mut g.sim());
}
pub fn console_stdout() -> bool {
    false
}
pub fn i_quit(g: &mut GameState) {
    // most recently registered first, like the C list
    let funcs = g.i_system.exit_funcs.clone();
    for (func, _) in funcs.iter().rev() {
        func(g);
    }
}
pub fn i_error(g: &mut GameState, msg: &str) -> ! {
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
/// `size` (1, 2 or 4) bytes of the emulated DOS 6.22 low memory at `offset`, little endian.
pub fn memory_value(offset: usize, size: usize) -> u32 {
    (0..size).fold(0u32, |v, k| {
        v | (MEM_DUMP_DOS622[offset + k] as u32) << (8 * k)
    })
}

pub struct ExitState {
    pub exit_funcs: Vec<(AtexitFunc, bool)>,
    pub already_quitting: bool,
}
impl ExitState {
    pub const fn new() -> Self {
        Self {
            exit_funcs: Vec::new(),
            already_quitting: false,
        }
    }
}

pub type AtexitFunc = fn(&mut GameState);
