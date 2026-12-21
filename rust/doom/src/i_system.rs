use crate::types::*;
use crate::src::m_argv::{M_CheckParmWithArgs, M_ParmExists};
use crate::src::m_misc::{M_StrToInt};
use crate::src::game::{GameState};
pub fn I_AtExit(g: &mut GameState, func: atexit_func_t, run_on_error: boolean) {
    g.i_system.exit_funcs.push((func, run_on_error != 0));
}
pub fn I_Tactile(
    mut on: ::core::ffi::c_int,
    mut off: ::core::ffi::c_int,
    mut total: ::core::ffi::c_int,
) {
}
unsafe fn AutoAllocMemory(g: &mut GameState, 
    size: *mut ::core::ffi::c_int,
    mut default_ram: ::core::ffi::c_int,
    min_ram: ::core::ffi::c_int,
) -> *mut byte {
    loop {
        if default_ram < min_ram {
            I_Error(g, &::std::format!("Unable to allocate {} MiB of RAM for zone", default_ram));
        }
        *size = default_ram * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
        // 16 byte aligned backing store owned by GameState (the zone allocator carves it up by pointer)
        let words = (*size as usize) / 16;
        let mut mem: Vec<u128> = Vec::new();
        if mem.try_reserve_exact(words).is_ok() {
            mem.resize(words, 0);
            g.i_system.zone_mem = mem;
            return g.i_system.zone_mem.as_mut_ptr() as *mut byte;
        }
        default_ram -= 1 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn I_ZoneBase(g: &mut GameState, mut size: *mut ::core::ffi::c_int) -> *mut byte {
    let mut zonemem: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut min_ram: ::core::ffi::c_int = 0;
    let mut default_ram: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    p = M_CheckParmWithArgs(g, "-mb", 1 as ::core::ffi::c_int);
    if p > 0 as ::core::ffi::c_int {
        default_ram = crate::src::cstr::atoi_str(&g.m_argv.args[(p + 1 as ::core::ffi::c_int) as usize]);
        min_ram = default_ram;
    } else {
        default_ram = DEFAULT_RAM;
        min_ram = MIN_RAM;
    }
    zonemem = AutoAllocMemory(g, size, default_ram, min_ram);
    ::std::print!("zone memory: {:p}, {:x} allocated for zone\n", zonemem, *size);
    return zonemem;
}
#[no_mangle]
pub fn I_PrintBanner(msg: &str) {
    let mut i: ::core::ffi::c_int = 0;
    let mut spaces: ::core::ffi::c_int =
        (35 as size_t).wrapping_sub((msg.len() as size_t).wrapping_div(2 as size_t)) as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < spaces {
        ::std::print!(" ");
        i += 1;
    }
    ::std::println!("{}", msg);
}
#[no_mangle]
pub fn I_PrintDivider() {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < 75 as ::core::ffi::c_int {
        ::std::print!("=");
        i += 1;
    }
    ::std::println!();
}
#[no_mangle]
pub fn I_PrintStartupBanner(gamedescription: &str) {
    I_PrintDivider();
    I_PrintBanner(gamedescription);
    I_PrintDivider();
    ::std::print!(" Doom Generic is free software, covered by the GNU General Public\n License. There is NO warranty; not even for MERCHANTABILITY or FITNESS\n FOR A PARTICULAR PURPOSE. You are welcome to change and distribute\n copies under certain conditions. See the source for more information.\n");
    I_PrintDivider();
}
pub fn I_ConsoleStdout() -> boolean {
    return 0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn I_Quit(g: &mut GameState) {
    // most recently registered first, like the C list
    let funcs = g.i_system.exit_funcs.clone();
    for (func, _) in funcs.iter().rev() {
        func(g);
    }
}
/// Show `message` in a zenity error dialog if zenity is installed; returns its exit status.
fn ZenityErrorBox(message: &str) -> ::core::ffi::c_int {
    let zenity = ::std::path::Path::new("/usr/bin/zenity");
    if !zenity.exists() {
        return 0;
    }
    ::std::process::Command::new(zenity)
        .arg("--error")
        .arg(::std::format!("--text={}", message))
        .stdout(::std::process::Stdio::null())
        .stderr(::std::process::Stdio::null())
        .status()
        .map_or(-1, |s| s.code().unwrap_or(-1))
}
pub fn I_Error(g: &mut GameState, msg: &str) -> ! {
    use ::std::io::Write;
    if g.i_system.already_quitting != 0 {
        ::std::eprint!("Warning: recursive call to I_Error detected.\n");
    } else {
        g.i_system.already_quitting = true_0 as boolean;
    }
    ::std::eprint!("{}\n\n", msg);
    let _ = ::std::io::stderr().flush();
    let _ = ::std::io::stdout().flush();
    unsafe {
        let funcs = g.i_system.exit_funcs.clone();
        for (func, run_on_error) in funcs.iter().rev() {
            if *run_on_error {
                func(g);
            }
        }
        let exit_gui_popup = crate::src::m_argv::M_ParmExists(g, "-nogui") == 0;
        let headless = ::std::env::var_os("DG_TICS").is_some() || ::std::env::var_os("DG_INPUT").is_some() || ::std::env::var_os("DG_TRACE").is_some();
        if exit_gui_popup && I_ConsoleStdout() == 0 && !headless {
            // C truncated the popup text to the 512 byte msgbuf.
            let mut end = msg.len().min(511);
            while !msg.is_char_boundary(end) { end -= 1; }
            ZenityErrorBox(&msg[..end]);
        }
    }
    ::std::process::exit(-1)
}
const MEM_DUMP_DOS622: [u8; 10] = [0x57, 0x92, 0x19, 0, 0xf4, 0x06, 0x70, 0, 0x16, 0];
/// Emulated DOS low memory (used for the "null sector" quirk of vanilla Doom); the dump is chosen by `-setmem`.
pub unsafe fn I_GetMemoryValue(g: &mut GameState, 
    offset: ::core::ffi::c_uint,
    value: *mut ::core::ffi::c_void,
    size: ::core::ffi::c_int,
) -> boolean {
    if !g.i_system.memdump_initialised {
        g.i_system.memdump_initialised = true;
        let p = M_CheckParmWithArgs(g, "-setmem", 1 as ::core::ffi::c_int);
        if p > 0 as ::core::ffi::c_int {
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
                    let mut val: ::core::ffi::c_int = 0;
                    M_StrToInt(&g.m_argv.args[p as usize], &mut val);
                    g.i_system.mem_dump_custom[i] = val as u8;
                    i += 1;
                }
                g.i_system.dos_mem_dump = g.i_system.mem_dump_custom;
            }
        }
    }
    let d = &g.i_system.dos_mem_dump;
    let off = offset as usize;
    match size {
        1 => {
            *(value as *mut u8) = d[off];
            true_0 as boolean
        }
        2 => {
            *(value as *mut u16) = u16::from_le_bytes([d[off], d[off + 1]]);
            true_0 as boolean
        }
        4 => {
            *(value as *mut u32) = u32::from_le_bytes([d[off], d[off + 1], d[off + 2], d[off + 3]]);
            true_0 as boolean
        }
        _ => false_0 as boolean,
    }
}

pub struct ISystemState {
    pub exit_funcs: Vec<(atexit_func_t, bool)>,
    pub zone_mem: Vec<u128>,
    pub already_quitting: boolean,
    pub mem_dump_win98: [::core::ffi::c_uchar; 10],
    pub mem_dump_dosbox: [::core::ffi::c_uchar; 10],
    pub mem_dump_custom: [::core::ffi::c_uchar; 10],
    pub dos_mem_dump: [u8; 10],
    pub memdump_initialised: bool,
}
impl ISystemState {
    pub const fn new() -> Self {
        Self {
            exit_funcs: Vec::new(),
            zone_mem: Vec::new(),
            already_quitting: false_0 as boolean,
            mem_dump_win98: [
    0x9e as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xc9 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x65 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
],
            mem_dump_dosbox: [
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf1 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x7 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
],
            mem_dump_custom: [0; 10],
            dos_mem_dump: MEM_DUMP_DOS622,
            memdump_initialised: false,
        }
    }
}
