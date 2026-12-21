//! Thin replacement of the vanilla zone allocator: every block is its own zero-initialised,
//! 16 byte aligned heap allocation. There is no fixed-size zone, no fragmentation and no
//! purging (nothing the game allocates through here is purgable any more: lumps live in the
//! lump store, textures in `RDataState`).
//!
//! Blocks released with `Z_Free` stay allocated until the next `Z_FreeTags` call (vanilla keeps
//! the memory of a freed block intact until it is reused, and the playsim still follows a few
//! pointers to just-removed mobjs/thinkers).
use crate::types::*;
use crate::src::i_system::{I_Error};
use crate::src::game::{GameState};

pub struct Block {
    mem: Vec<u128>,
    tag: ::core::ffi::c_int,
    user: *mut *mut ::core::ffi::c_void,
}
pub struct ZZoneState {
    /// live blocks keyed by the address of their data
    blocks: ::std::collections::BTreeMap<usize, Block>,
    /// freed blocks, released at the next `Z_FreeTags`
    graveyard: Vec<Vec<u128>>,
}
impl ZZoneState {
    pub const fn new() -> Self {
        Self { blocks: ::std::collections::BTreeMap::new(), graveyard: Vec::new() }
    }
}
impl ZZoneState {
    /// The bytes of the live block containing address `addr`, from `addr` to the end of the block.
    pub fn block_bytes(&mut self, addr: usize) -> Option<&mut [u8]> {
        let (start, b) = self.blocks.range_mut(..=addr).next_back()?;
        let len = b.mem.len() * 16;
        if addr >= *start + len {
            return None;
        }
        // SAFETY: the block owns `len` initialised bytes starting at `start`; u128 -> u8 is a valid reinterpretation.
        let all = unsafe { ::core::slice::from_raw_parts_mut(b.mem.as_mut_ptr() as *mut u8, len) };
        Some(&mut all[addr - *start..])
    }
}
pub fn Z_Init(_g: &mut GameState) {}
pub unsafe fn Z_Free(g: &mut GameState, ptr: *mut ::core::ffi::c_void) {
    let block = match g.z_zone.blocks.remove(&(ptr as usize)) {
        Some(b) => b,
        None => I_Error(g, "Z_Free: freed a pointer without ZONEID"),
    };
    if !block.user.is_null() {
        // clear the user's mark
        *block.user = ::core::ptr::null_mut::<::core::ffi::c_void>();
    }
    g.z_zone.graveyard.push(block.mem);
}
pub unsafe fn Z_Malloc(
    g: &mut GameState,
    size: ::core::ffi::c_int,
    tag: ::core::ffi::c_int,
    user: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    if user.is_null() && tag >= PU_PURGELEVEL as ::core::ffi::c_int {
        I_Error(g, "Z_Malloc: an owner is required for purgable blocks");
    }
    let words = ((size.max(0) as usize) + 15) / 16 + 1;
    let mut mem: Vec<u128> = vec![0u128; words];
    let result = mem.as_mut_ptr() as *mut ::core::ffi::c_void;
    let user = user as *mut *mut ::core::ffi::c_void;
    if !user.is_null() {
        *user = result;
    }
    g.z_zone.blocks.insert(result as usize, Block { mem, tag, user });
    result
}
pub unsafe fn Z_FreeTags(g: &mut GameState, lowtag: ::core::ffi::c_int, hightag: ::core::ffi::c_int) {
    let keys: Vec<usize> = g.z_zone.blocks.iter().filter(|(_, b)| b.tag >= lowtag && b.tag <= hightag).map(|(k, _)| *k).collect();
    for k in keys {
        Z_Free(g, k as *mut ::core::ffi::c_void);
    }
    g.z_zone.graveyard.clear();
}
pub fn Z_CheckHeap(_g: &mut GameState) {}
