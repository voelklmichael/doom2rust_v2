use crate::types::*;
use crate::src::sha1::{SHA1_Final, SHA1_Init, SHA1_UpdateInt32, SHA1_UpdateString};
use crate::src::game::{GameState};
unsafe fn ChecksumAddLump(
    mut sha1_context: *mut sha1_context_t,
    lump: &crate::src::w_wad::Lump,
) {
    // lump names are 8 bytes, possibly without a terminator
    let name = crate::src::cstr::name8(&lump.name);
    SHA1_UpdateString(sha1_context, crate::src::cstr::trunc(name, 8));
    SHA1_UpdateInt32(
        sha1_context,
        lump.file as ::core::ffi::c_uint,
    );
    SHA1_UpdateInt32(sha1_context, lump.position as ::core::ffi::c_uint);
    SHA1_UpdateInt32(sha1_context, lump.size as ::core::ffi::c_uint);
}
pub unsafe fn W_Checksum(g: &mut GameState, mut digest: *mut byte) {
    let mut sha1_context: sha1_context_t = sha1_context_s {
        h0: 0,
        h1: 0,
        h2: 0,
        h3: 0,
        h4: 0,
        nblocks: 0,
        buf: [0; 64],
        count: 0,
    };
    let mut i: ::core::ffi::c_uint = 0;
    SHA1_Init(&raw mut sha1_context);
    i = 0 as ::core::ffi::c_uint;
    while i < g.w_wad.numlumps {
        ChecksumAddLump(&raw mut sha1_context, &g.w_wad.lumps[i as usize]);
        i = i.wrapping_add(1);
    }
    SHA1_Final(digest, &raw mut sha1_context);
}

pub struct WChecksumState {}
impl WChecksumState {
    pub const fn new() -> Self {
        Self {}
    }
}
