use crate::types::*;
use crate::src::i_system::{I_Error, I_ZoneBase};
use crate::src::game::{GameState};
extern "C" {
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn Z_Init(g: &mut GameState) {
    let mut block: *mut memblock_t = ::core::ptr::null_mut::<memblock_t>();
    let mut size: ::core::ffi::c_int = 0;
    g.z_zone.mainzone = I_ZoneBase(g, &raw mut size) as *mut memzone_t;
    (*g.z_zone.mainzone).size = size;
    block = (g.z_zone.mainzone as *mut byte).offset(::core::mem::size_of::<memzone_t>() as usize as isize)
        as *mut memblock_t;
    (*g.z_zone.mainzone).blocklist.prev = block as *mut memblock_s;
    (*g.z_zone.mainzone).blocklist.next = (*g.z_zone.mainzone).blocklist.prev;
    (*g.z_zone.mainzone).blocklist.user =
        g.z_zone.mainzone as *mut ::core::ffi::c_void as *mut *mut ::core::ffi::c_void;
    (*g.z_zone.mainzone).blocklist.tag = PU_STATIC as ::core::ffi::c_int;
    (*g.z_zone.mainzone).rover = block;
    (*block).next = &raw mut (*g.z_zone.mainzone).blocklist as *mut memblock_s;
    (*block).prev = (*block).next;
    (*block).tag = PU_FREE as ::core::ffi::c_int;
    (*block).size = ((*g.z_zone.mainzone).size as usize)
        .wrapping_sub(::core::mem::size_of::<memzone_t>() as usize)
        as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn Z_Free(g: &mut GameState, mut ptr: *mut ::core::ffi::c_void) {
    let mut block: *mut memblock_t = ::core::ptr::null_mut::<memblock_t>();
    let mut other: *mut memblock_t = ::core::ptr::null_mut::<memblock_t>();
    block = (ptr as *mut byte).offset(-(::core::mem::size_of::<memblock_t>() as usize as isize))
        as *mut memblock_t;
    if (*block).id != ZONEID {
        I_Error(g, &::std::format!("Z_Free: freed a pointer without ZONEID"));
    }
    if (*block).tag != PU_FREE as ::core::ffi::c_int && !(*block).user.is_null() {
        *(*block).user = ::core::ptr::null_mut::<::core::ffi::c_void>();
    }
    (*block).tag = PU_FREE as ::core::ffi::c_int;
    (*block).user = ::core::ptr::null_mut::<*mut ::core::ffi::c_void>();
    (*block).id = 0 as ::core::ffi::c_int;
    other = (*block).prev as *mut memblock_t;
    if (*other).tag == PU_FREE as ::core::ffi::c_int {
        (*other).size += (*block).size;
        (*other).next = (*block).next;
        (*(*other).next).prev = other as *mut memblock_s;
        if block == (*g.z_zone.mainzone).rover {
            (*g.z_zone.mainzone).rover = other;
        }
        block = other;
    }
    other = (*block).next as *mut memblock_t;
    if (*other).tag == PU_FREE as ::core::ffi::c_int {
        (*block).size += (*other).size;
        (*block).next = (*other).next;
        (*(*block).next).prev = block as *mut memblock_s;
        if other == (*g.z_zone.mainzone).rover {
            (*g.z_zone.mainzone).rover = block;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn Z_Malloc(g: &mut GameState, 
    mut size: ::core::ffi::c_int,
    mut tag: ::core::ffi::c_int,
    mut user: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut extra: ::core::ffi::c_int = 0;
    let mut start: *mut memblock_t = ::core::ptr::null_mut::<memblock_t>();
    let mut rover: *mut memblock_t = ::core::ptr::null_mut::<memblock_t>();
    let mut newblock: *mut memblock_t = ::core::ptr::null_mut::<memblock_t>();
    let mut base: *mut memblock_t = ::core::ptr::null_mut::<memblock_t>();
    let mut result: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    size = ((size as usize)
        .wrapping_add(MEM_ALIGN)
        .wrapping_sub(1 as usize)
        & !MEM_ALIGN.wrapping_sub(1 as usize)) as ::core::ffi::c_int;
    size = (size as ::core::ffi::c_ulong)
        .wrapping_add(::core::mem::size_of::<memblock_t>() as usize as ::core::ffi::c_ulong)
        as ::core::ffi::c_int as ::core::ffi::c_int;
    base = (*g.z_zone.mainzone).rover;
    if (*(*base).prev).tag == PU_FREE as ::core::ffi::c_int {
        base = (*base).prev as *mut memblock_t;
    }
    rover = base;
    start = (*base).prev as *mut memblock_t;
    loop {
        if rover == start {
            I_Error(g, &::std::format!("Z_Malloc: failed on allocation of {} bytes", size));
        }
        if (*rover).tag != PU_FREE as ::core::ffi::c_int {
            if (*rover).tag < PU_PURGELEVEL as ::core::ffi::c_int {
                rover = (*rover).next as *mut memblock_t;
                base = rover;
            } else {
                base = (*base).prev as *mut memblock_t;
                Z_Free(g, 
                    (rover as *mut byte)
                        .offset(::core::mem::size_of::<memblock_t>() as usize as isize)
                        as *mut ::core::ffi::c_void,
                );
                base = (*base).next as *mut memblock_t;
                rover = (*base).next as *mut memblock_t;
            }
        } else {
            rover = (*rover).next as *mut memblock_t;
        }
        if !((*base).tag != PU_FREE as ::core::ffi::c_int || (*base).size < size) {
            break;
        }
    }
    extra = (*base).size - size;
    if extra > MINFRAGMENT {
        newblock = (base as *mut byte).offset(size as isize) as *mut memblock_t;
        (*newblock).size = extra;
        (*newblock).tag = PU_FREE as ::core::ffi::c_int;
        (*newblock).user = ::core::ptr::null_mut::<*mut ::core::ffi::c_void>();
        (*newblock).prev = base as *mut memblock_s;
        (*newblock).next = (*base).next;
        (*(*newblock).next).prev = newblock as *mut memblock_s;
        (*base).next = newblock as *mut memblock_s;
        (*base).size = size;
    }
    if user.is_null() && tag >= PU_PURGELEVEL as ::core::ffi::c_int {
        I_Error(g, &::std::format!("Z_Malloc: an owner is required for purgable blocks"));
    }
    (*base).user = user as *mut *mut ::core::ffi::c_void;
    (*base).tag = tag;
    result = (base as *mut byte).offset(::core::mem::size_of::<memblock_t>() as usize as isize)
        as *mut ::core::ffi::c_void;
    if !(*base).user.is_null() {
        *(*base).user = result;
    }
    (*g.z_zone.mainzone).rover = (*base).next as *mut memblock_t;
    (*base).id = ZONEID;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn Z_FreeTags(g: &mut GameState, 
    mut lowtag: ::core::ffi::c_int,
    mut hightag: ::core::ffi::c_int,
) {
    let mut block: *mut memblock_t = ::core::ptr::null_mut::<memblock_t>();
    let mut next: *mut memblock_t = ::core::ptr::null_mut::<memblock_t>();
    block = (*g.z_zone.mainzone).blocklist.next as *mut memblock_t;
    while block != &raw mut (*g.z_zone.mainzone).blocklist {
        next = (*block).next as *mut memblock_t;
        if !((*block).tag == PU_FREE as ::core::ffi::c_int) {
            if (*block).tag >= lowtag && (*block).tag <= hightag {
                Z_Free(g, 
                    (block as *mut byte)
                        .offset(::core::mem::size_of::<memblock_t>() as usize as isize)
                        as *mut ::core::ffi::c_void,
                );
            }
        }
        block = next;
    }
}
#[no_mangle]
pub unsafe extern "C" fn Z_CheckHeap(g: &mut GameState) {
    let mut block: *mut memblock_t = ::core::ptr::null_mut::<memblock_t>();
    block = (*g.z_zone.mainzone).blocklist.next as *mut memblock_t;
    while !((*block).next == &raw mut (*g.z_zone.mainzone).blocklist) {
        if (block as *mut byte).offset((*block).size as isize) != (*block).next as *mut byte {
            I_Error(g, &::std::format!("Z_CheckHeap: block size does not touch the next block\n"));
        }
        if (*(*block).next).prev != block {
            I_Error(g, &::std::format!("Z_CheckHeap: next block doesn't have proper back link\n"));
        }
        if (*block).tag == PU_FREE as ::core::ffi::c_int
            && (*(*block).next).tag == PU_FREE as ::core::ffi::c_int
        {
            I_Error(g, &::std::format!("Z_CheckHeap: two consecutive free blocks\n"));
        }
        block = (*block).next as *mut memblock_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn Z_ChangeTag2(g: &mut GameState, 
    mut ptr: *mut ::core::ffi::c_void,
    mut tag: ::core::ffi::c_int,
    mut file: *mut ::core::ffi::c_char,
    mut line: ::core::ffi::c_int,
) {
    let mut block: *mut memblock_t = ::core::ptr::null_mut::<memblock_t>();
    block = (ptr as *mut byte).offset(-(::core::mem::size_of::<memblock_t>() as usize as isize))
        as *mut memblock_t;
    if (*block).id != ZONEID {
        I_Error(g, &::std::format!("{}:{}: Z_ChangeTag: block without a ZONEID!", ::std::ffi::CStr::from_ptr(file).to_string_lossy(), line));
    }
    if tag >= PU_PURGELEVEL as ::core::ffi::c_int && (*block).user.is_null() {
        I_Error(g, &::std::format!("{}:{}: Z_ChangeTag: an owner is required for purgable blocks", ::std::ffi::CStr::from_ptr(file).to_string_lossy(), line));
    }
    (*block).tag = tag;
}
#[no_mangle]
pub unsafe extern "C" fn Z_ChangeUser(g: &mut GameState, 
    mut ptr: *mut ::core::ffi::c_void,
    mut user: *mut *mut ::core::ffi::c_void,
) {
    let mut block: *mut memblock_t = ::core::ptr::null_mut::<memblock_t>();
    block = (ptr as *mut byte).offset(-(::core::mem::size_of::<memblock_t>() as usize as isize))
        as *mut memblock_t;
    if (*block).id != ZONEID {
        I_Error(g, &::std::format!("Z_ChangeUser: Tried to change user for invalid block!"));
    }
    (*block).user = user;
    *user = ptr;
}

pub struct ZZoneState {
    pub mainzone: *mut memzone_t,
}
impl ZZoneState {
    pub const fn new() -> Self {
        Self {
            mainzone: ::core::ptr::null::<memzone_t>() as *mut memzone_t,
        }
    }
}
