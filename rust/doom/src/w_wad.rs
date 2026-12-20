use crate::types::*;
use crate::src::d_iwad::{D_SuggestGameName};
use crate::src::d_mode::{D_GameMissionString};
use crate::src::i_system::{I_Error};
use crate::src::i_video::{I_BeginRead, I_EndRead};
use crate::src::m_misc::{M_ExtractFileBase};
use crate::src::w_file::{W_OpenFile, W_Read};
use crate::src::z_zone::{Z_ChangeTag2, Z_ChangeUser, Z_Free, Z_Malloc};
use crate::src::game::{GameState};
extern "C" {
    fn __ctype_toupper_loc() -> *mut *const __int32_t;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strncpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn toupper(mut __c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return if __c >= -(128 as ::core::ffi::c_int) && __c < 256 as ::core::ffi::c_int {
        *(*__ctype_toupper_loc()).offset(__c as isize) as ::core::ffi::c_int
    } else {
        __c
    };
}
#[no_mangle]
pub static mut numlumps: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
#[no_mangle]
pub unsafe extern "C" fn W_LumpNameHash(mut s: *const ::core::ffi::c_char) -> ::core::ffi::c_uint {
    let mut result: ::core::ffi::c_uint = 5381 as ::core::ffi::c_uint;
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < 8 as ::core::ffi::c_uint && *s.offset(i as isize) as ::core::ffi::c_int != '\0' as i32
    {
        result = result << 5 as ::core::ffi::c_int
            ^ result
            ^ ({
                let mut __res: ::core::ffi::c_int = 0;
                if ::core::mem::size_of::<::core::ffi::c_int>() as usize > 1 as usize {
                    if 0 != 0 {
                        let mut __c: ::core::ffi::c_int =
                            *s.offset(i as isize) as ::core::ffi::c_int;
                        __res = (if __c < -(128 as ::core::ffi::c_int)
                            || __c > 255 as ::core::ffi::c_int
                        {
                            __c as __int32_t
                        } else {
                            *(*__ctype_toupper_loc()).offset(__c as isize)
                        }) as ::core::ffi::c_int;
                    } else {
                        __res = toupper(*s.offset(i as isize) as ::core::ffi::c_int);
                    }
                } else {
                    __res = *(*__ctype_toupper_loc())
                        .offset(*s.offset(i as isize) as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int;
                }
                __res
            }) as ::core::ffi::c_uint;
        i = i.wrapping_add(1);
    }
    return result;
}
unsafe extern "C" fn ExtendLumpInfo(g: &mut GameState, mut newnumlumps: ::core::ffi::c_int) {
    let mut newlumpinfo: *mut lumpinfo_t = ::core::ptr::null_mut::<lumpinfo_t>();
    let mut i: ::core::ffi::c_uint = 0;
    newlumpinfo = calloc(
        newnumlumps as size_t,
        ::core::mem::size_of::<lumpinfo_t>() as size_t,
    ) as *mut lumpinfo_t;
    if newlumpinfo.is_null() {
        I_Error(g, 
            b"Couldn't realloc lumpinfo\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    i = 0 as ::core::ffi::c_uint;
    while i < numlumps && i < newnumlumps as ::core::ffi::c_uint {
        memcpy(
            newlumpinfo.offset(i as isize) as *mut lumpinfo_t as *mut ::core::ffi::c_void,
            g.w_wad.lumpinfo.offset(i as isize) as *mut lumpinfo_t as *const ::core::ffi::c_void,
            ::core::mem::size_of::<lumpinfo_t>() as size_t,
        );
        if !(*newlumpinfo.offset(i as isize)).cache.is_null() {
            Z_ChangeUser(g, 
                (*newlumpinfo.offset(i as isize)).cache,
                &raw mut (*newlumpinfo.offset(i as isize)).cache,
            );
        }
        if !(*g.w_wad.lumpinfo.offset(i as isize)).next.is_null() {
            let mut nextlumpnum: ::core::ffi::c_int =
                (*g.w_wad.lumpinfo.offset(i as isize)).next.offset_from(g.w_wad.lumpinfo) as ::core::ffi::c_long
                    as ::core::ffi::c_int;
            let ref mut fresh0 = (*newlumpinfo.offset(i as isize)).next;
            *fresh0 = newlumpinfo.offset(nextlumpnum as isize) as *mut lumpinfo_t;
        }
        i = i.wrapping_add(1);
    }
    free(g.w_wad.lumpinfo as *mut ::core::ffi::c_void);
    g.w_wad.lumpinfo = newlumpinfo;
    numlumps = newnumlumps as ::core::ffi::c_uint;
}
#[no_mangle]
pub unsafe extern "C" fn W_AddFile(g: &mut GameState, mut filename: *mut ::core::ffi::c_char) -> *mut wad_file_t {
    let mut header: wadinfo_t = wadinfo_t {
        identification: [0; 4],
        numlumps: 0,
        infotableofs: 0,
    };
    let mut lump_p: *mut lumpinfo_t = ::core::ptr::null_mut::<lumpinfo_t>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut wad_file: *mut wad_file_t = ::core::ptr::null_mut::<wad_file_t>();
    let mut length: ::core::ffi::c_int = 0;
    let mut startlump: ::core::ffi::c_int = 0;
    let mut fileinfo: *mut filelump_t = ::core::ptr::null_mut::<filelump_t>();
    let mut filerover: *mut filelump_t = ::core::ptr::null_mut::<filelump_t>();
    let mut newnumlumps: ::core::ffi::c_int = 0;
    wad_file = W_OpenFile(g, filename);
    if wad_file.is_null() {
        printf(
            b" couldn't open %s\n\0" as *const u8 as *const ::core::ffi::c_char,
            filename,
        );
        return ::core::ptr::null_mut::<wad_file_t>();
    }
    newnumlumps = numlumps as ::core::ffi::c_int;
    if strcasecmp(
        filename
            .offset(strlen(filename) as isize)
            .offset(-(3 as ::core::ffi::c_int as isize)),
        b"wad\0" as *const u8 as *const ::core::ffi::c_char,
    ) != 0
    {
        fileinfo = Z_Malloc(g, 
            ::core::mem::size_of::<filelump_t>() as ::core::ffi::c_int,
            PU_STATIC as ::core::ffi::c_int,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ) as *mut filelump_t;
        (*fileinfo).filepos = 0 as ::core::ffi::c_int;
        (*fileinfo).size = (*wad_file).length as ::core::ffi::c_int;
        M_ExtractFileBase(
            filename,
            &raw mut (*fileinfo).name as *mut ::core::ffi::c_char,
        );
        newnumlumps += 1;
    } else {
        W_Read(g, 
            wad_file,
            0 as ::core::ffi::c_uint,
            &raw mut header as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<wadinfo_t>() as size_t,
        );
        if strncmp(
            &raw mut header.identification as *mut ::core::ffi::c_char,
            b"IWAD\0" as *const u8 as *const ::core::ffi::c_char,
            4 as size_t,
        ) != 0
        {
            if strncmp(
                &raw mut header.identification as *mut ::core::ffi::c_char,
                b"PWAD\0" as *const u8 as *const ::core::ffi::c_char,
                4 as size_t,
            ) != 0
            {
                I_Error(g, 
                    b"Wad file %s doesn't have IWAD or PWAD id\n\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    filename,
                );
            }
        }
        header.numlumps = header.numlumps;
        header.infotableofs = header.infotableofs;
        length = (header.numlumps as usize)
            .wrapping_mul(::core::mem::size_of::<filelump_t>() as usize)
            as ::core::ffi::c_int;
        fileinfo = Z_Malloc(g, 
            length,
            PU_STATIC as ::core::ffi::c_int,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ) as *mut filelump_t;
        W_Read(g, 
            wad_file,
            header.infotableofs as ::core::ffi::c_uint,
            fileinfo as *mut ::core::ffi::c_void,
            length as size_t,
        );
        newnumlumps += header.numlumps;
    }
    startlump = numlumps as ::core::ffi::c_int;
    ExtendLumpInfo(g, newnumlumps);
    lump_p = g.w_wad.lumpinfo.offset(startlump as isize) as *mut lumpinfo_t;
    filerover = fileinfo;
    i = startlump as ::core::ffi::c_uint;
    while i < numlumps {
        (*lump_p).wad_file = wad_file;
        (*lump_p).position = (*filerover).filepos;
        (*lump_p).size = (*filerover).size;
        (*lump_p).cache = NULL;
        strncpy(
            &raw mut (*lump_p).name as *mut ::core::ffi::c_char,
            &raw mut (*filerover).name as *mut ::core::ffi::c_char,
            8 as size_t,
        );
        lump_p = lump_p.offset(1);
        filerover = filerover.offset(1);
        i = i.wrapping_add(1);
    }
    Z_Free(g, fileinfo as *mut ::core::ffi::c_void);
    if !g.w_wad.lumphash.is_null() {
        Z_Free(g.alias(), g.w_wad.lumphash as *mut ::core::ffi::c_void);
        g.w_wad.lumphash = ::core::ptr::null_mut::<*mut lumpinfo_t>();
    }
    return wad_file;
}
#[no_mangle]
pub unsafe extern "C" fn W_NumLumps() -> ::core::ffi::c_int {
    return numlumps as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn W_CheckNumForName(g: &mut GameState, 
    mut name: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut lump_p: *mut lumpinfo_t = ::core::ptr::null_mut::<lumpinfo_t>();
    let mut i: ::core::ffi::c_int = 0;
    if !g.w_wad.lumphash.is_null() {
        let mut hash: ::core::ffi::c_int = 0;
        hash = W_LumpNameHash(name).wrapping_rem(numlumps) as ::core::ffi::c_int;
        lump_p = *g.w_wad.lumphash.offset(hash as isize);
        while !lump_p.is_null() {
            if strncasecmp(
                &raw mut (*lump_p).name as *mut ::core::ffi::c_char,
                name,
                8 as size_t,
            ) == 0
            {
                return lump_p.offset_from(g.w_wad.lumpinfo) as ::core::ffi::c_long as ::core::ffi::c_int;
            }
            lump_p = (*lump_p).next;
        }
    } else {
        i = numlumps.wrapping_sub(1 as ::core::ffi::c_uint) as ::core::ffi::c_int;
        while i >= 0 as ::core::ffi::c_int {
            if strncasecmp(
                &raw mut (*g.w_wad.lumpinfo.offset(i as isize)).name as *mut ::core::ffi::c_char,
                name,
                8 as size_t,
            ) == 0
            {
                return i;
            }
            i -= 1;
        }
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn W_GetNumForName(g: &mut GameState, mut name: *mut ::core::ffi::c_char) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    i = W_CheckNumForName(g, name);
    if i < 0 as ::core::ffi::c_int {
        I_Error(g, 
            b"W_GetNumForName: %s not found!\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            name,
        );
    }
    return i;
}
#[no_mangle]
pub unsafe extern "C" fn W_LumpLength(g: &mut GameState, mut lump: ::core::ffi::c_uint) -> ::core::ffi::c_int {
    if lump >= numlumps {
        I_Error(g, 
            b"W_LumpLength: %i >= numlumps\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            lump,
        );
    }
    return (*g.w_wad.lumpinfo.offset(lump as isize)).size;
}
#[no_mangle]
pub unsafe extern "C" fn W_ReadLump(g: &mut GameState, 
    mut lump: ::core::ffi::c_uint,
    mut dest: *mut ::core::ffi::c_void,
) {
    let mut c: ::core::ffi::c_int = 0;
    let mut l: *mut lumpinfo_t = ::core::ptr::null_mut::<lumpinfo_t>();
    if lump >= numlumps {
        I_Error(g, 
            b"W_ReadLump: %i >= numlumps\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            lump,
        );
    }
    l = g.w_wad.lumpinfo.offset(lump as isize);
    I_BeginRead();
    c = W_Read(g, 
        (*l).wad_file,
        (*l).position as ::core::ffi::c_uint,
        dest,
        (*l).size as size_t,
    ) as ::core::ffi::c_int;
    if c < (*l).size {
        I_Error(g, 
            b"W_ReadLump: only read %i of %i on lump %i\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            c,
            (*l).size,
            lump,
        );
    }
    I_EndRead();
}
#[no_mangle]
pub unsafe extern "C" fn W_CacheLumpNum(g: &mut GameState, 
    mut lumpnum: ::core::ffi::c_int,
    mut tag: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_void {
    let mut result: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut lump: *mut lumpinfo_t = ::core::ptr::null_mut::<lumpinfo_t>();
    if lumpnum as ::core::ffi::c_uint >= numlumps {
        I_Error(g, 
            b"W_CacheLumpNum: %i >= numlumps\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            lumpnum,
        );
    }
    lump = g.w_wad.lumpinfo.offset(lumpnum as isize) as *mut lumpinfo_t;
    if !(*(*lump).wad_file).mapped.is_null() {
        result = (*(*lump).wad_file).mapped.offset((*lump).position as isize);
    } else if !(*lump).cache.is_null() {
        result = (*lump).cache as *mut byte;
        Z_ChangeTag2(g, 
            (*lump).cache,
            tag,
            b"w_wad.c\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            410 as ::core::ffi::c_int,
        );
    } else {
        (*lump).cache = Z_Malloc(g.alias(), 
            W_LumpLength(g, lumpnum as ::core::ffi::c_uint),
            tag,
            &raw mut (*lump).cache as *mut ::core::ffi::c_void,
        );
        W_ReadLump(g, lumpnum as ::core::ffi::c_uint, (*lump).cache);
        result = (*lump).cache as *mut byte;
    }
    return result as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn W_CacheLumpName(g: &mut GameState, 
    mut name: *mut ::core::ffi::c_char,
    mut tag: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_void {
    return W_CacheLumpNum(g.alias(), W_GetNumForName(g, name), tag);
}
#[no_mangle]
pub unsafe extern "C" fn W_ReleaseLumpNum(g: &mut GameState, mut lumpnum: ::core::ffi::c_int) {
    let mut lump: *mut lumpinfo_t = ::core::ptr::null_mut::<lumpinfo_t>();
    if lumpnum as ::core::ffi::c_uint >= numlumps {
        I_Error(g, 
            b"W_ReleaseLumpNum: %i >= numlumps\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            lumpnum,
        );
    }
    lump = g.w_wad.lumpinfo.offset(lumpnum as isize) as *mut lumpinfo_t;
    if (*(*lump).wad_file).mapped.is_null() {
        Z_ChangeTag2(g, 
            (*lump).cache,
            PU_CACHE as ::core::ffi::c_int,
            b"w_wad.c\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            461 as ::core::ffi::c_int,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn W_ReleaseLumpName(g: &mut GameState, mut name: *mut ::core::ffi::c_char) {
    W_ReleaseLumpNum(g.alias(), W_GetNumForName(g, name));
}
#[no_mangle]
pub unsafe extern "C" fn W_GenerateHashTable(g: &mut GameState) {
    let mut i: ::core::ffi::c_uint = 0;
    if !g.w_wad.lumphash.is_null() {
        Z_Free(g.alias(), g.w_wad.lumphash as *mut ::core::ffi::c_void);
    }
    if numlumps > 0 as ::core::ffi::c_uint {
        g.w_wad.lumphash = Z_Malloc(g, 
            (::core::mem::size_of::<*mut lumpinfo_t>() as usize).wrapping_mul(numlumps as usize)
                as ::core::ffi::c_int,
            PU_STATIC as ::core::ffi::c_int,
            NULL,
        ) as *mut *mut lumpinfo_t;
        memset(
            g.w_wad.lumphash as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            (::core::mem::size_of::<*mut lumpinfo_t>() as size_t).wrapping_mul(numlumps as size_t),
        );
        i = 0 as ::core::ffi::c_uint;
        while i < numlumps {
            let mut hash: ::core::ffi::c_uint = 0;
            hash = W_LumpNameHash(
                &raw mut (*g.w_wad.lumpinfo.offset(i as isize)).name as *mut ::core::ffi::c_char,
            )
            .wrapping_rem(numlumps);
            let ref mut fresh1 = (*g.w_wad.lumpinfo.offset(i as isize)).next;
            *fresh1 = *g.w_wad.lumphash.offset(hash as isize);
            let ref mut fresh2 = *g.w_wad.lumphash.offset(hash as isize);
            *fresh2 = g.w_wad.lumpinfo.offset(i as isize) as *mut lumpinfo_t;
            i = i.wrapping_add(1);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn W_CheckCorrectIWAD(g: &mut GameState, mut mission: GameMission_t) {
    let mut i: ::core::ffi::c_int = 0;
    let mut lumpnum: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while (i as usize)
        < (::core::mem::size_of::<[C2RustUnnamed_3b60098b; 4]>() as usize)
            .wrapping_div(::core::mem::size_of::<C2RustUnnamed_3b60098b>() as usize)
    {
        if mission as ::core::ffi::c_uint != g.w_wad.unique_lumps[i as usize].mission as ::core::ffi::c_uint
        {
            lumpnum = W_CheckNumForName(g.alias(), g.w_wad.unique_lumps[i as usize].lumpname);
            if lumpnum >= 0 as ::core::ffi::c_int {
                I_Error(g.alias(), 
                    b"\nYou are trying to use a %s IWAD file with the %s%s binary.\nThis isn't going to work.\nYou probably want to use the %s%s binary.\0"
                        as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    D_SuggestGameName(g.alias(), g.w_wad.unique_lumps[i as usize].mission, indetermined),
                    PROGRAM_PREFIX.as_ptr(),
                    D_GameMissionString(mission),
                    PROGRAM_PREFIX.as_ptr(),
                    D_GameMissionString(g.w_wad.unique_lumps[i as usize].mission),
                );
            }
        }
        i += 1;
    }
}

pub struct WWadState {
    pub lumpinfo: *mut lumpinfo_t,
    pub lumphash: *mut *mut lumpinfo_t,
    pub unique_lumps: [C2RustUnnamed_3b60098b; 4],
}
impl WWadState {
    pub const fn new() -> Self {
        Self {
            lumpinfo: ::core::ptr::null::<lumpinfo_t>() as *mut lumpinfo_t,
            lumphash: ::core::ptr::null::<*mut lumpinfo_t>() as *mut *mut lumpinfo_t,
            unique_lumps: [
    C2RustUnnamed_3b60098b {
        mission: doom,
        lumpname: b"POSSA1\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    C2RustUnnamed_3b60098b {
        mission: heretic,
        lumpname: b"IMPXA1\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    C2RustUnnamed_3b60098b {
        mission: hexen,
        lumpname: b"ETTNA1\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
    C2RustUnnamed_3b60098b {
        mission: strife,
        lumpname: b"AGRDA1\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    },
],
        }
    }
}
