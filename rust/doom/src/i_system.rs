use crate::types::*;
use crate::src::m_argv::{M_CheckParmWithArgs, M_ParmExists};
use crate::src::m_misc::{M_StrToInt, M_snprintf, M_vsnprintf};
use crate::src::game::{GameState};
extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn system(__command: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    static mut stdout: *mut FILE;
    static mut stderr: *mut FILE;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn vfprintf(
        __s: *mut FILE,
        __format: *const ::core::ffi::c_char,
        __arg: ::core::ffi::VaList,
    ) -> ::core::ffi::c_int;
    fn putc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn puts(__s: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return crate::src::cstr::strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn putchar(mut __c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return putc(__c, stdout);
}
#[no_mangle]
pub unsafe extern "C" fn I_AtExit(g: &mut GameState, mut func: atexit_func_t, mut run_on_error: boolean) {
    let mut entry: *mut atexit_listentry_t = ::core::ptr::null_mut::<atexit_listentry_t>();
    entry =
        malloc(::core::mem::size_of::<atexit_listentry_t>() as size_t) as *mut atexit_listentry_t;
    (*entry).func = func;
    (*entry).run_on_error = run_on_error;
    (*entry).next = g.i_system.exit_funcs;
    g.i_system.exit_funcs = entry;
}
#[no_mangle]
pub unsafe extern "C" fn I_Tactile(
    mut on: ::core::ffi::c_int,
    mut off: ::core::ffi::c_int,
    mut total: ::core::ffi::c_int,
) {
}
unsafe extern "C" fn AutoAllocMemory(g: &mut GameState, 
    mut size: *mut ::core::ffi::c_int,
    mut default_ram: ::core::ffi::c_int,
    mut min_ram: ::core::ffi::c_int,
) -> *mut byte {
    let mut zonemem: *mut byte = ::core::ptr::null_mut::<byte>();
    zonemem = ::core::ptr::null_mut::<byte>();
    while zonemem.is_null() {
        if default_ram < min_ram {
            I_Error(g, &::std::format!("Unable to allocate {} MiB of RAM for zone", default_ram));
        }
        *size = default_ram * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
        zonemem = malloc(*size as size_t) as *mut byte;
        if zonemem.is_null() {
            default_ram -= 1 as ::core::ffi::c_int;
        }
    }
    return zonemem;
}
#[no_mangle]
pub unsafe extern "C" fn I_ZoneBase(g: &mut GameState, mut size: *mut ::core::ffi::c_int) -> *mut byte {
    let mut zonemem: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut min_ram: ::core::ffi::c_int = 0;
    let mut default_ram: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    p = M_CheckParmWithArgs(g, 
        b"-mb\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    );
    if p > 0 as ::core::ffi::c_int {
        default_ram = crate::src::cstr::atoi(*g.m_argv.myargv.offset((p + 1 as ::core::ffi::c_int) as isize));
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
pub unsafe extern "C" fn I_PrintBanner(mut msg: *mut ::core::ffi::c_char) {
    let mut i: ::core::ffi::c_int = 0;
    let mut spaces: ::core::ffi::c_int =
        (35 as size_t).wrapping_sub(crate::src::cstr::strlen(msg).wrapping_div(2 as size_t)) as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < spaces {
        putchar(' ' as i32);
        i += 1;
    }
    puts(msg);
}
#[no_mangle]
pub unsafe extern "C" fn I_PrintDivider() {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < 75 as ::core::ffi::c_int {
        putchar('=' as i32);
        i += 1;
    }
    putchar('\n' as i32);
}
#[no_mangle]
pub unsafe extern "C" fn I_PrintStartupBanner(mut gamedescription: *mut ::core::ffi::c_char) {
    I_PrintDivider();
    I_PrintBanner(gamedescription);
    I_PrintDivider();
    ::std::print!(" Doom Generic is free software, covered by the GNU General Public\n License. There is NO warranty; not even for MERCHANTABILITY or FITNESS\n FOR A PARTICULAR PURPOSE. You are welcome to change and distribute\n copies under certain conditions. See the source for more information.\n");
    I_PrintDivider();
}
#[no_mangle]
pub unsafe extern "C" fn I_ConsoleStdout() -> boolean {
    return 0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn I_Quit(g: &mut GameState) {
    let mut entry: *mut atexit_listentry_t = ::core::ptr::null_mut::<atexit_listentry_t>();
    entry = g.i_system.exit_funcs;
    while !entry.is_null() {
        (*entry).func.expect("non-null function pointer")(g);
        entry = (*entry).next;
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
        let mut entry = g.i_system.exit_funcs;
        while !entry.is_null() {
            if (*entry).run_on_error != 0 {
                (*entry).func.expect("non-null function pointer")(g);
            }
            entry = (*entry).next;
        }
        let exit_gui_popup = crate::src::m_argv::M_ParmExists(g, 
            b"-nogui\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        ) == 0;
        if exit_gui_popup && I_ConsoleStdout() == 0 {
            // C truncated the popup text to the 512 byte msgbuf.
            let mut end = msg.len().min(511);
            while !msg.is_char_boundary(end) { end -= 1; }
            ZenityErrorBox(&msg[..end]);
        }
    }
    ::std::process::exit(-1)
}
static mut mem_dump_dos622: [::core::ffi::c_uchar; 10] = [
    0x57 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x92 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x19 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0xf4 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x6 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x70 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0x16 as ::core::ffi::c_int as ::core::ffi::c_uchar,
    0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
];
static mut dos_mem_dump: *const ::core::ffi::c_uchar =
    unsafe { &raw const mem_dump_dos622 as *const ::core::ffi::c_uchar };
#[no_mangle]
pub unsafe extern "C" fn I_GetMemoryValue(g: &mut GameState, 
    mut offset: ::core::ffi::c_uint,
    mut value: *mut ::core::ffi::c_void,
    mut size: ::core::ffi::c_int,
) -> boolean {
    static mut firsttime: boolean = true_0 as boolean;
    if firsttime != 0 {
        let mut p: ::core::ffi::c_int = 0;
        let mut i: ::core::ffi::c_int = 0;
        let mut val: ::core::ffi::c_int = 0;
        firsttime = false_0 as boolean;
        i = 0 as ::core::ffi::c_int;
        p = M_CheckParmWithArgs(g, 
            b"-setmem\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            1 as ::core::ffi::c_int,
        );
        if p > 0 as ::core::ffi::c_int {
            if crate::src::cstr::strcasecmp(
                *g.m_argv.myargv.offset((p + 1 as ::core::ffi::c_int) as isize),
                b"dos622\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0
            {
                dos_mem_dump = &raw const mem_dump_dos622 as *const ::core::ffi::c_uchar;
            }
            if crate::src::cstr::strcasecmp(
                *g.m_argv.myargv.offset((p + 1 as ::core::ffi::c_int) as isize),
                b"dos71\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0
            {
                dos_mem_dump = &raw const g.i_system.mem_dump_win98 as *const ::core::ffi::c_uchar;
            } else if crate::src::cstr::strcasecmp(
                *g.m_argv.myargv.offset((p + 1 as ::core::ffi::c_int) as isize),
                b"dosbox\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0
            {
                dos_mem_dump = &raw const g.i_system.mem_dump_dosbox as *const ::core::ffi::c_uchar;
            } else {
                i = 0 as ::core::ffi::c_int;
                while i < DOS_MEM_DUMP_SIZE {
                    p += 1;
                    if p >= g.m_argv.myargc
                        || *(*g.m_argv.myargv.offset(p as isize)).offset(0 as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int
                            == '-' as i32
                    {
                        break;
                    }
                    M_StrToInt(*g.m_argv.myargv.offset(p as isize), &raw mut val);
                    let fresh0 = i;
                    i = i + 1;
                    g.i_system.mem_dump_custom[fresh0 as usize] = val as ::core::ffi::c_uchar;
                    i += 1;
                }
                dos_mem_dump = &raw mut g.i_system.mem_dump_custom as *mut ::core::ffi::c_uchar;
            }
        }
    }
    match size {
        1 => {
            *(value as *mut ::core::ffi::c_uchar) = *dos_mem_dump.offset(offset as isize);
            return true_0 as boolean;
        }
        2 => {
            *(value as *mut ::core::ffi::c_ushort) =
                (*dos_mem_dump.offset(offset as isize) as ::core::ffi::c_int
                    | (*dos_mem_dump.offset(offset.wrapping_add(1 as ::core::ffi::c_uint) as isize)
                        as ::core::ffi::c_int)
                        << 8 as ::core::ffi::c_int) as ::core::ffi::c_ushort;
            return true_0 as boolean;
        }
        4 => {
            *(value as *mut ::core::ffi::c_uint) =
                (*dos_mem_dump.offset(offset as isize) as ::core::ffi::c_int
                    | (*dos_mem_dump.offset(offset.wrapping_add(1 as ::core::ffi::c_uint) as isize)
                        as ::core::ffi::c_int)
                        << 8 as ::core::ffi::c_int
                    | (*dos_mem_dump.offset(offset.wrapping_add(2 as ::core::ffi::c_uint) as isize)
                        as ::core::ffi::c_int)
                        << 16 as ::core::ffi::c_int
                    | (*dos_mem_dump.offset(offset.wrapping_add(3 as ::core::ffi::c_uint) as isize)
                        as ::core::ffi::c_int)
                        << 24 as ::core::ffi::c_int) as ::core::ffi::c_uint;
            return true_0 as boolean;
        }
        _ => {}
    }
    return false_0 as boolean;
}

pub struct ISystemState {
    pub exit_funcs: *mut atexit_listentry_t,
    pub already_quitting: boolean,
    pub mem_dump_win98: [::core::ffi::c_uchar; 10],
    pub mem_dump_dosbox: [::core::ffi::c_uchar; 10],
    pub mem_dump_custom: [::core::ffi::c_uchar; 10],
}
impl ISystemState {
    pub const fn new() -> Self {
        Self {
            exit_funcs: ::core::ptr::null::<atexit_listentry_t>() as *mut atexit_listentry_t,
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
        }
    }
}
