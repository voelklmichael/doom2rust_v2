//! The ways out of the program (C: i_system.c).
use crate::demo::stop_demo;
use crate::game::GameState;

/// Ends the program, after a demo that is recorded is saved.
pub fn i_quit(g: &mut GameState) -> ! {
    stop_demo(g);
    g.host.quit()
}

/// Ends the program because of something that cannot be repaired.
pub fn i_error(g: &mut GameState, msg: &str) -> ! {
    if core::mem::replace(&mut g.is_failing, true) {
        host_eprintln!(g, "Warning: recursive call to I_Error detected.");
    }
    host_eprint!(g, "{}\n\n", msg);
    stop_demo(g);
    g.host.fatal(msg)
}
