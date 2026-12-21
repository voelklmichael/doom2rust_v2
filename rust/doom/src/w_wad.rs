use crate::types::*;
use crate::src::d_iwad::{D_SuggestGameName};
use crate::src::d_mode::{D_GameMissionString};
use crate::src::i_system::{I_Error};
use crate::src::i_video::{I_BeginRead, I_EndRead};
use crate::src::m_misc::{M_ExtractFileBase};
use crate::src::w_file::{W_OpenFile, W_Read};
use crate::src::z_zone::{Z_ChangeTag2, Z_ChangeUser, Z_Free, Z_Malloc};
use crate::src::game::{GameState};
pub fn W_LumpNameHash(s: &[::core::ffi::c_char; 8]) -> ::core::ffi::c_uint {
    let mut result: ::core::ffi::c_uint = 5381;
    for &c in s.iter() {
        if c == 0 {
            break;
        }
        // `toupper` on the sign-extended char, like the C code
        let uc = (c as ::core::ffi::c_int as u8).to_ascii_uppercase();
        let uc = if (c as ::core::ffi::c_int) < 0 { c as ::core::ffi::c_int } else { uc as ::core::ffi::c_int };
        result = result << 5 ^ result ^ uc as ::core::ffi::c_uint;
    }
    result
}
unsafe extern "C" fn ExtendLumpInfo(g: &mut GameState, mut newnumlumps: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_uint = 0;
    let zero = lumpinfo_t {
        name: [0; 8],
        wad_file: ::core::ptr::null_mut(),
        position: 0,
        size: 0,
        cache: ::core::ptr::null_mut(),
        next: ::core::ptr::null_mut(),
    };
    let mut store: Vec<lumpinfo_t> = vec![zero; newnumlumps as usize];
    let newlumpinfo: *mut lumpinfo_t = store.as_mut_ptr();
    i = 0 as ::core::ffi::c_uint;
    while i < g.w_wad.numlumps && i < newnumlumps as ::core::ffi::c_uint {
        ::core::ptr::copy_nonoverlapping((g.w_wad.lumpinfo.offset(i as isize) as *mut lumpinfo_t as *const ::core::ffi::c_void) as *const u8, (newlumpinfo.offset(i as isize) as *mut lumpinfo_t as *mut ::core::ffi::c_void) as *mut u8, (::core::mem::size_of::<lumpinfo_t>() as size_t) as usize);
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
    // the old store is dropped here; `lumpinfo` points into the new one
    g.w_wad.lumpinfo_store = store;
    g.w_wad.lumpinfo = newlumpinfo;
    g.w_wad.numlumps = newnumlumps as ::core::ffi::c_uint;
}
#[no_mangle]
pub unsafe fn W_AddFile(g: &mut GameState, filename: &str) -> *mut wad_file_t {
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
        ::std::print!(" couldn't open {}\n", filename);
        return ::core::ptr::null_mut::<wad_file_t>();
    }
    newnumlumps = g.w_wad.numlumps as ::core::ffi::c_int;
    if !(filename.len() >= 3 && filename.as_bytes()[filename.len() - 3..].eq_ignore_ascii_case(b"wad")) {
        fileinfo = Z_Malloc(g, 
            ::core::mem::size_of::<filelump_t>() as ::core::ffi::c_int,
            PU_STATIC as ::core::ffi::c_int,
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ) as *mut filelump_t;
        (*fileinfo).filepos = 0 as ::core::ffi::c_int;
        (*fileinfo).size = (*wad_file).length as ::core::ffi::c_int;
        M_ExtractFileBase(filename, &mut (*fileinfo).name);
        newnumlumps += 1;
    } else {
        W_Read(g, 
            wad_file,
            0 as ::core::ffi::c_uint,
            &raw mut header as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<wadinfo_t>() as size_t,
        );
        let ident: [u8; 4] = [header.identification[0] as u8, header.identification[1] as u8, header.identification[2] as u8, header.identification[3] as u8];
        if &ident != b"IWAD" {
            if &ident != b"PWAD" {
                I_Error(g, &::std::format!("Wad file {} doesn't have IWAD or PWAD id\n", filename));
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
    startlump = g.w_wad.numlumps as ::core::ffi::c_int;
    ExtendLumpInfo(g, newnumlumps);
    lump_p = g.w_wad.lumpinfo.offset(startlump as isize) as *mut lumpinfo_t;
    filerover = fileinfo;
    i = startlump as ::core::ffi::c_uint;
    while i < g.w_wad.numlumps {
        (*lump_p).wad_file = wad_file;
        (*lump_p).position = (*filerover).filepos;
        (*lump_p).size = (*filerover).size;
        (*lump_p).cache = NULL;
        // strncpy(dst, src, 8): copy up to the NUL, zero pad the rest
        let src_name = (*filerover).name;
        let n = src_name.iter().position(|&c| c == 0).unwrap_or(8);
        (*lump_p).name = [0; 8];
        (*lump_p).name[..n].copy_from_slice(&src_name[..n]);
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
/// strncasecmp(lump_name, name, 8) == 0 for a (possibly unterminated) 8 byte lump name.
pub fn lumpname_matches(lump: &[::core::ffi::c_char; 8], name: &[u8]) -> bool {
    for i in 0..8 {
        let a = (lump[i] as u8).to_ascii_lowercase();
        let b = name.get(i).copied().unwrap_or(0).to_ascii_lowercase();
        if a != b {
            return false;
        }
        if a == 0 {
            return true;
        }
    }
    true
}
pub fn W_LumpNameHash_str(s: &str) -> ::core::ffi::c_uint {
    let mut result: ::core::ffi::c_uint = 5381;
    for &c in s.as_bytes().iter().take(8) {
        if c == 0 {
            break;
        }
        result = result << 5 ^ result ^ c.to_ascii_uppercase() as ::core::ffi::c_uint;
    }
    result
}
pub unsafe fn W_CheckNumForName(g: &mut GameState, name: &str) -> ::core::ffi::c_int {
    let nb = name.as_bytes();
    if !g.w_wad.lumphash.is_null() {
        let hash = W_LumpNameHash_str(name).wrapping_rem(g.w_wad.numlumps) as ::core::ffi::c_int;
        let mut lump_p = *g.w_wad.lumphash.offset(hash as isize);
        while !lump_p.is_null() {
            if lumpname_matches(&(*lump_p).name, nb) {
                return lump_p.offset_from(g.w_wad.lumpinfo) as ::core::ffi::c_long as ::core::ffi::c_int;
            }
            lump_p = (*lump_p).next;
        }
    } else {
        let mut i = g.w_wad.numlumps.wrapping_sub(1 as ::core::ffi::c_uint) as ::core::ffi::c_int;
        while i >= 0 as ::core::ffi::c_int {
            if lumpname_matches(&(*g.w_wad.lumpinfo.offset(i as isize)).name, nb) {
                return i;
            }
            i -= 1;
        }
    }
    return -(1 as ::core::ffi::c_int);
}
pub unsafe fn W_GetNumForName(g: &mut GameState, name: &str) -> ::core::ffi::c_int {
    let i = W_CheckNumForName(g, name);
    if i < 0 as ::core::ffi::c_int {
        I_Error(g, &::std::format!("W_GetNumForName: {} not found!", name));
    }
    return i;
}
#[no_mangle]
pub unsafe extern "C" fn W_LumpLength(g: &mut GameState, mut lump: ::core::ffi::c_uint) -> ::core::ffi::c_int {
    if lump >= g.w_wad.numlumps {
        I_Error(g, &::std::format!("W_LumpLength: {} >= numlumps", lump));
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
    if lump >= g.w_wad.numlumps {
        I_Error(g, &::std::format!("W_ReadLump: {} >= numlumps", lump));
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
        I_Error(g, &::std::format!("W_ReadLump: only read {} of {} on lump {}", c, (*l).size, lump));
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
    if lumpnum as ::core::ffi::c_uint >= g.w_wad.numlumps {
        I_Error(g, &::std::format!("W_CacheLumpNum: {} >= numlumps", lumpnum));
    }
    lump = g.w_wad.lumpinfo.offset(lumpnum as isize) as *mut lumpinfo_t;
    if !(*(*lump).wad_file).mapped.is_null() {
        result = (*(*lump).wad_file).mapped.offset((*lump).position as isize);
    } else if !(*lump).cache.is_null() {
        result = (*lump).cache as *mut byte;
        Z_ChangeTag2(g, (*lump).cache, tag, "w_wad.c", 410 as ::core::ffi::c_int);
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
pub unsafe fn W_CacheLumpName(g: &mut GameState, 
    name: &str,
    mut tag: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_void {
    return W_CacheLumpNum(g.alias(), W_GetNumForName(g, name), tag);
}
#[no_mangle]
pub unsafe extern "C" fn W_ReleaseLumpNum(g: &mut GameState, mut lumpnum: ::core::ffi::c_int) {
    let mut lump: *mut lumpinfo_t = ::core::ptr::null_mut::<lumpinfo_t>();
    if lumpnum as ::core::ffi::c_uint >= g.w_wad.numlumps {
        I_Error(g, &::std::format!("W_ReleaseLumpNum: {} >= numlumps", lumpnum));
    }
    lump = g.w_wad.lumpinfo.offset(lumpnum as isize) as *mut lumpinfo_t;
    if (*(*lump).wad_file).mapped.is_null() {
        Z_ChangeTag2(g, (*lump).cache, PU_CACHE as ::core::ffi::c_int, "w_wad.c", 461 as ::core::ffi::c_int);
    }
}
pub unsafe fn W_ReleaseLumpName(g: &mut GameState, name: &str) {
    W_ReleaseLumpNum(g.alias(), W_GetNumForName(g, name));
}
#[no_mangle]
pub unsafe extern "C" fn W_GenerateHashTable(g: &mut GameState) {
    let mut i: ::core::ffi::c_uint = 0;
    if !g.w_wad.lumphash.is_null() {
        Z_Free(g.alias(), g.w_wad.lumphash as *mut ::core::ffi::c_void);
    }
    if g.w_wad.numlumps > 0 as ::core::ffi::c_uint {
        g.w_wad.lumphash = Z_Malloc(g, 
            (::core::mem::size_of::<*mut lumpinfo_t>() as usize).wrapping_mul(g.w_wad.numlumps as usize)
                as ::core::ffi::c_int,
            PU_STATIC as ::core::ffi::c_int,
            NULL,
        ) as *mut *mut lumpinfo_t;
        ::core::ptr::write_bytes((g.w_wad.lumphash as *mut ::core::ffi::c_void) as *mut u8, (0 as ::core::ffi::c_int) as u8, ((::core::mem::size_of::<*mut lumpinfo_t>() as size_t).wrapping_mul(g.w_wad.numlumps as size_t)) as usize);
        i = 0 as ::core::ffi::c_uint;
        while i < g.w_wad.numlumps {
            let mut hash: ::core::ffi::c_uint = 0;
            hash = W_LumpNameHash(&(*g.w_wad.lumpinfo.offset(i as isize)).name)
            .wrapping_rem(g.w_wad.numlumps);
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
                I_Error(g.alias(), &::std::format!("\nYou are trying to use a {} IWAD file with the {}{} binary.\nThis isn't going to work.\nYou probably want to use the {}{} binary.", D_SuggestGameName(g.w_wad.unique_lumps[i as usize].mission, indetermined), PROGRAM_PREFIX, D_GameMissionString(mission), PROGRAM_PREFIX, D_GameMissionString(g.w_wad.unique_lumps[i as usize].mission)));
            }
        }
        i += 1;
    }
}

pub struct WWadState {
    pub numlumps: ::core::ffi::c_uint,
    pub lumpinfo: *mut lumpinfo_t,
    pub lumpinfo_store: Vec<lumpinfo_t>,
    pub lumphash: *mut *mut lumpinfo_t,
    pub unique_lumps: [C2RustUnnamed_3b60098b; 4],
}
impl WWadState {
    pub const fn new() -> Self {
        Self {
            numlumps: 0,
            lumpinfo: ::core::ptr::null::<lumpinfo_t>() as *mut lumpinfo_t,
            lumpinfo_store: Vec::new(),
            lumphash: ::core::ptr::null::<*mut lumpinfo_t>() as *mut *mut lumpinfo_t,
            unique_lumps: [
    C2RustUnnamed_3b60098b {
        mission: doom,
        lumpname: "POSSA1",
    },
    C2RustUnnamed_3b60098b {
        mission: heretic,
        lumpname: "IMPXA1",
    },
    C2RustUnnamed_3b60098b {
        mission: hexen,
        lumpname: "ETTNA1",
    },
    C2RustUnnamed_3b60098b {
        mission: strife,
        lumpname: "AGRDA1",
    },
],
        }
    }
}
