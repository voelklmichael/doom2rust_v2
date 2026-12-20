use crate::types::*;
use crate::src::i_system::{I_Error};
use crate::src::m_argv::{M_CheckParmWithArgs};
use crate::src::m_misc::{M_FileExists, M_StringJoin};
use crate::src::game::{GameState};
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
}
unsafe extern "C" fn AddIWADDir(g: &mut GameState, mut dir: *mut ::core::ffi::c_char) {
    if g.d_iwad.num_iwad_dirs < MAX_IWAD_DIRS {
        g.d_iwad.iwad_dirs[g.d_iwad.num_iwad_dirs as usize] = dir;
        g.d_iwad.num_iwad_dirs += 1;
    }
}
unsafe extern "C" fn DirIsFile(
    mut path: *mut ::core::ffi::c_char,
    mut filename: *mut ::core::ffi::c_char,
) -> boolean {
    let mut path_len: size_t = 0;
    let mut filename_len: size_t = 0;
    path_len = strlen(path);
    filename_len = strlen(filename);
    return (path_len >= filename_len.wrapping_add(1 as size_t)
        && *path.offset(
            path_len
                .wrapping_sub(filename_len)
                .wrapping_sub(1 as size_t) as isize,
        ) as ::core::ffi::c_int
            == DIR_SEPARATOR
        && strcasecmp(
            path.offset(path_len.wrapping_sub(filename_len) as isize) as *mut ::core::ffi::c_char,
            filename,
        ) == 0) as ::core::ffi::c_int as boolean;
}
unsafe extern "C" fn CheckDirectoryHasIWAD(g: &mut GameState, 
    mut dir: *mut ::core::ffi::c_char,
    mut iwadname: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if DirIsFile(dir, iwadname) != 0 && M_FileExists(dir) != 0 {
        return strdup(dir);
    }
    if strcmp(dir, b".\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
        filename = strdup(iwadname);
    } else {
        filename = M_StringJoin(g, dir, DIR_SEPARATOR_S.as_ptr(), iwadname, NULL);
    }
    printf(
        b"Trying IWAD file:%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        filename,
    );
    if M_FileExists(filename) != 0 {
        return filename;
    }
    free(filename as *mut ::core::ffi::c_void);
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn SearchDirectoryForIWAD(g: &mut GameState, 
    mut dir: *mut ::core::ffi::c_char,
    mut mask: ::core::ffi::c_int,
    mut mission: *mut GameMission_t,
) -> *mut ::core::ffi::c_char {
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i
        < (::core::mem::size_of::<[iwad_t; 14]>() as usize)
            .wrapping_div(::core::mem::size_of::<iwad_t>() as usize)
    {
        if !((1 as ::core::ffi::c_int) << g.d_iwad.iwads[i as usize].mission as ::core::ffi::c_uint & mask
            == 0 as ::core::ffi::c_int)
        {
            filename = CheckDirectoryHasIWAD(g.alias(), dir, g.d_iwad.iwads[i as usize].name);
            if !filename.is_null() {
                *mission = g.d_iwad.iwads[i as usize].mission;
                return filename;
            }
        }
        i = i.wrapping_add(1);
    }
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
unsafe extern "C" fn IdentifyIWADByName(g: &mut GameState, 
    mut name: *mut ::core::ffi::c_char,
    mut mask: ::core::ffi::c_int,
) -> GameMission_t {
    let mut i: size_t = 0;
    let mut mission: GameMission_t = doom;
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    p = strrchr(name, DIR_SEPARATOR);
    if !p.is_null() {
        name = p.offset(1 as ::core::ffi::c_int as isize);
    }
    mission = none;
    i = 0 as size_t;
    while i
        < (::core::mem::size_of::<[iwad_t; 14]>() as usize)
            .wrapping_div(::core::mem::size_of::<iwad_t>() as usize)
    {
        if !((1 as ::core::ffi::c_int) << g.d_iwad.iwads[i as usize].mission as ::core::ffi::c_uint & mask
            == 0 as ::core::ffi::c_int)
        {
            if strcasecmp(name, g.d_iwad.iwads[i as usize].name) == 0 {
                mission = g.d_iwad.iwads[i as usize].mission;
                break;
            }
        }
        i = i.wrapping_add(1);
    }
    return mission;
}
unsafe extern "C" fn BuildIWADDirList(g: &mut GameState) {
    AddIWADDir(g, FILES_DIR.as_ptr() as *mut ::core::ffi::c_char);
    g.d_iwad.iwad_dirs_built = true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn D_FindWADByName(g: &mut GameState, 
    mut name: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut path: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut i: ::core::ffi::c_int = 0;
    if M_FileExists(name) != 0 {
        return name;
    }
    BuildIWADDirList(g);
    i = 0 as ::core::ffi::c_int;
    while i < g.d_iwad.num_iwad_dirs {
        if DirIsFile(g.d_iwad.iwad_dirs[i as usize], name) != 0 && M_FileExists(g.d_iwad.iwad_dirs[i as usize]) != 0 {
            return strdup(g.d_iwad.iwad_dirs[i as usize]);
        }
        path = M_StringJoin(g.alias(), g.d_iwad.iwad_dirs[i as usize], DIR_SEPARATOR_S.as_ptr(), name, NULL);
        if M_FileExists(path) != 0 {
            return path;
        }
        free(path as *mut ::core::ffi::c_void);
        i += 1;
    }
    return ::core::ptr::null_mut::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn D_TryFindWADByName(g: &mut GameState, 
    mut filename: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut result: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    result = D_FindWADByName(g, filename);
    if !result.is_null() {
        return result;
    } else {
        return filename;
    };
}
#[no_mangle]
pub unsafe extern "C" fn D_FindIWAD(g: &mut GameState, 
    mut mask: ::core::ffi::c_int,
    mut mission: *mut GameMission_t,
) -> *mut ::core::ffi::c_char {
    let mut result: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut iwadfile: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut iwadparm: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    iwadparm = M_CheckParmWithArgs(g, 
        b"-iwad\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    );
    if iwadparm != 0 {
        iwadfile = *g.m_argv.myargv.offset((iwadparm + 1 as ::core::ffi::c_int) as isize);
        result = D_FindWADByName(g, iwadfile);
        if result.is_null() {
            I_Error(g, 
                b"IWAD file '%s' not found!\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                iwadfile,
            );
        }
        *mission = IdentifyIWADByName(g, result, mask);
    } else {
        printf(
            b"-iwad not specified, trying a few iwad names\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        result = ::core::ptr::null_mut::<::core::ffi::c_char>();
        BuildIWADDirList(g);
        i = 0 as ::core::ffi::c_int;
        while result.is_null() && i < g.d_iwad.num_iwad_dirs {
            result = SearchDirectoryForIWAD(g.alias(), g.d_iwad.iwad_dirs[i as usize], mask, mission);
            i += 1;
        }
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn D_FindAllIWADs(g: &mut GameState, mut mask: ::core::ffi::c_int) -> *mut *const iwad_t {
    let mut result: *mut *const iwad_t = ::core::ptr::null_mut::<*const iwad_t>();
    let mut result_len: ::core::ffi::c_int = 0;
    let mut filename: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut i: ::core::ffi::c_int = 0;
    result = malloc(
        (::core::mem::size_of::<*mut iwad_t>() as size_t).wrapping_mul(
            (::core::mem::size_of::<[iwad_t; 14]>() as size_t)
                .wrapping_div(::core::mem::size_of::<iwad_t>() as size_t)
                .wrapping_add(1 as size_t),
        ),
    ) as *mut *const iwad_t;
    result_len = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while (i as usize)
        < (::core::mem::size_of::<[iwad_t; 14]>() as usize)
            .wrapping_div(::core::mem::size_of::<iwad_t>() as usize)
    {
        if !((1 as ::core::ffi::c_int) << g.d_iwad.iwads[i as usize].mission as ::core::ffi::c_uint & mask
            == 0 as ::core::ffi::c_int)
        {
            filename = D_FindWADByName(g.alias(), g.d_iwad.iwads[i as usize].name);
            if !filename.is_null() {
                let ref mut fresh0 = *result.offset(result_len as isize);
                *fresh0 = (&raw const g.d_iwad.iwads as *const iwad_t).offset(i as isize) as *const iwad_t;
                result_len += 1;
            }
        }
        i += 1;
    }
    let ref mut fresh1 = *result.offset(result_len as isize);
    *fresh1 = ::core::ptr::null::<iwad_t>();
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn D_SaveGameIWADName(g: &mut GameState, 
    mut gamemission: GameMission_t,
) -> *mut ::core::ffi::c_char {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i
        < (::core::mem::size_of::<[iwad_t; 14]>() as usize)
            .wrapping_div(::core::mem::size_of::<iwad_t>() as usize)
    {
        if gamemission as ::core::ffi::c_uint == g.d_iwad.iwads[i as usize].mission as ::core::ffi::c_uint {
            return g.d_iwad.iwads[i as usize].name;
        }
        i = i.wrapping_add(1);
    }
    return b"unknown.wad\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn D_SuggestIWADName(g: &mut GameState, 
    mut mission: GameMission_t,
    mut mode: GameMode_t,
) -> *mut ::core::ffi::c_char {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while (i as usize)
        < (::core::mem::size_of::<[iwad_t; 14]>() as usize)
            .wrapping_div(::core::mem::size_of::<iwad_t>() as usize)
    {
        if g.d_iwad.iwads[i as usize].mission as ::core::ffi::c_uint == mission as ::core::ffi::c_uint
            && g.d_iwad.iwads[i as usize].mode as ::core::ffi::c_uint == mode as ::core::ffi::c_uint
        {
            return g.d_iwad.iwads[i as usize].name;
        }
        i += 1;
    }
    return b"unknown.wad\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn D_SuggestGameName(g: &mut GameState, 
    mut mission: GameMission_t,
    mut mode: GameMode_t,
) -> *mut ::core::ffi::c_char {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while (i as usize)
        < (::core::mem::size_of::<[iwad_t; 14]>() as usize)
            .wrapping_div(::core::mem::size_of::<iwad_t>() as usize)
    {
        if g.d_iwad.iwads[i as usize].mission as ::core::ffi::c_uint == mission as ::core::ffi::c_uint
            && (mode as ::core::ffi::c_uint
                == indetermined as ::core::ffi::c_int as ::core::ffi::c_uint
                || g.d_iwad.iwads[i as usize].mode as ::core::ffi::c_uint == mode as ::core::ffi::c_uint)
        {
            return g.d_iwad.iwads[i as usize].description;
        }
        i += 1;
    }
    return b"Unknown game?\0" as *const u8 as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
}

pub struct DIwadState {
    pub iwad_dirs_built: boolean,
    pub iwad_dirs: [*mut ::core::ffi::c_char; 128],
    pub num_iwad_dirs: ::core::ffi::c_int,
    pub iwads: [iwad_t; 14],
}
impl DIwadState {
    pub const fn new() -> Self {
        Self {
            iwad_dirs_built: false_0 as boolean,
            iwad_dirs: [::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char; 128],
            num_iwad_dirs: 0 as ::core::ffi::c_int,
            iwads: [
    iwad_t {
        name: b"doom2.wad\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        mission: doom2,
        mode: commercial,
        description: b"Doom II\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    iwad_t {
        name: b"plutonia.wad\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        mission: pack_plut,
        mode: commercial,
        description: b"Final Doom: Plutonia Experiment\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    iwad_t {
        name: b"tnt.wad\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        mission: pack_tnt,
        mode: commercial,
        description: b"Final Doom: TNT: Evilution\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    iwad_t {
        name: b"doom.wad\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        mission: doom,
        mode: retail,
        description: b"Doom\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    iwad_t {
        name: b"doom1.wad\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        mission: doom,
        mode: shareware,
        description: b"Doom Shareware\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    iwad_t {
        name: b"chex.wad\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        mission: pack_chex,
        mode: shareware,
        description: b"Chex Quest\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    iwad_t {
        name: b"hacx.wad\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        mission: pack_hacx,
        mode: commercial,
        description: b"Hacx\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    iwad_t {
        name: b"freedm.wad\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        mission: doom2,
        mode: commercial,
        description: b"FreeDM\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    iwad_t {
        name: b"freedoom2.wad\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        mission: doom2,
        mode: commercial,
        description: b"Freedoom: Phase 2\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    iwad_t {
        name: b"freedoom1.wad\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        mission: doom,
        mode: retail,
        description: b"Freedoom: Phase 1\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    iwad_t {
        name: b"heretic.wad\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        mission: heretic,
        mode: retail,
        description: b"Heretic\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    iwad_t {
        name: b"heretic1.wad\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        mission: heretic,
        mode: shareware,
        description: b"Heretic Shareware\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    iwad_t {
        name: b"hexen.wad\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        mission: hexen,
        mode: commercial,
        description: b"Hexen\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    iwad_t {
        name: b"strife1.wad\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        mission: strife,
        mode: commercial,
        description: b"Strife\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
],
        }
    }
}
