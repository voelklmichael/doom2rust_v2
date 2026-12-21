#![forbid(unsafe_code)]
use crate::types::*;
use crate::src::sha1::{SHA1_Final, SHA1_Init, SHA1_UpdateInt32, SHA1_UpdateString};
use crate::src::game::{GameState};
fn ChecksumAddLump(sha1_context: &mut sha1_context_t, lump: &crate::src::w_wad::Lump) {
    // lump names are 8 bytes, possibly without a terminator
    let name = crate::src::cstr::name8(&lump.name);
    SHA1_UpdateString(sha1_context, crate::src::cstr::trunc(name, 8));
    SHA1_UpdateInt32(sha1_context, lump.file as ::core::ffi::c_uint);
    SHA1_UpdateInt32(sha1_context, lump.position as ::core::ffi::c_uint);
    SHA1_UpdateInt32(sha1_context, lump.size as ::core::ffi::c_uint);
}
pub fn W_Checksum(g: &mut GameState) -> sha1_digest_t {
    let mut sha1_context = SHA1_Init();
    for lump in g.w_wad.lumps.iter() {
        ChecksumAddLump(&mut sha1_context, lump);
    }
    SHA1_Final(&mut sha1_context)
}

pub struct WChecksumState {}
impl WChecksumState {
    pub const fn new() -> Self {
        Self {}
    }
}
