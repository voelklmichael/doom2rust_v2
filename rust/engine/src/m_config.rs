//! Configuration variable defaults, load and save (C: m_config.c).
use crate::game::GameState;
use crate::m_argv::M_CheckParmWithArgs;
#[allow(unused_imports)]
use crate::prelude::*;

// The vanilla configuration variable table (`default.cfg`) is not used in this port: the
// load/save functions were already no-ops, so variables keep their built-in defaults. Only
// the file name bookkeeping and the save game directory logic remain.

pub fn M_SetConfigFilenames(g: &mut GameState, main_config: &str, extra_config: &str) {
    g.m_config.default_main_config = main_config.to_string();
    g.m_config.default_extra_config = extra_config.to_string();
}
pub fn M_SaveDefaults(_g: &mut GameState) {}
pub fn M_LoadDefaults(g: &mut GameState) {
    let i = M_CheckParmWithArgs(g, "-config", 1);
    let main_file = if i != 0 {
        let f = g.m_argv.args[(i + 1) as usize].clone();
        host_println!(g, "\tdefault file: {}", f);
        f
    } else {
        ::alloc::format!("{}{}", g.m_config.configdir, g.m_config.default_main_config)
    };
    host_println!(g, "saving config in {}", main_file);
    let i = M_CheckParmWithArgs(g, "-extraconfig", 1);
    let extra_file = if i != 0 {
        let f = g.m_argv.args[(i + 1) as usize].clone();
        host_println!(g, " extra configuration file: {}", f);
        f
    } else {
        ::alloc::format!(
            "{}{}",
            g.m_config.configdir,
            g.m_config.default_extra_config
        )
    };
    g.m_config.main_filename = main_file;
    g.m_config.extra_filename = extra_file;
}
fn make_directory(g: &mut GameState, path: &str) {
    g.host.create_dir(path);
}
pub fn M_SetConfigDir(g: &mut GameState, dir: Option<&str>) {
    g.m_config.configdir = dir.unwrap_or(".").to_string();
    if !g.m_config.configdir.is_empty() {
        host_println!(
            g,
            "Using {} for configuration and saves",
            g.m_config.configdir
        );
    }
    make_directory(g, &g.m_config.configdir.clone());
}
pub fn M_GetSaveGameDir(g: &mut GameState, _iwadname: &str) -> String {
    if g.m_config.configdir.is_empty() {
        String::new()
    } else {
        let savegamedir = ::alloc::format!("{}/.savegame/", g.m_config.configdir);
        make_directory(g, &savegamedir);
        host_println!(g, "Using {} for savegames", savegamedir);
        savegamedir
    }
}

pub struct MConfigState {
    pub configdir: String,
    pub default_main_config: String,
    pub default_extra_config: String,
    pub main_filename: String,
    pub extra_filename: String,
}
impl MConfigState {
    pub const fn new() -> Self {
        Self {
            configdir: String::new(),
            default_main_config: String::new(),
            default_extra_config: String::new(),
            main_filename: String::new(),
            extra_filename: String::new(),
        }
    }
}

impl Default for MConfigState {
    fn default() -> Self {
        Self::new()
    }
}
