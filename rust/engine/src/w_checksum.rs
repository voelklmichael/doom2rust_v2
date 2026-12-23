//! SHA-1 checksum of loaded WAD files (C: w_checksum.c).
use crate::game::GameState;
use crate::sha1::{sha1_final, sha1_init, sha1_update_int32, sha1_update_string};
use crate::types::*;
fn checksum_add_lump(sha1_context: &mut sha1_context_t, lump: &crate::w_wad::Lump) {
    // lump names are 8 bytes, possibly without a terminator
    let name = crate::cstr::name8(&lump.name);
    sha1_update_string(sha1_context, crate::cstr::trunc(&name, 8));
    sha1_update_int32(sha1_context, lump.file);
    sha1_update_int32(sha1_context, lump.position as u32);
    sha1_update_int32(sha1_context, lump.size as u32);
}
pub fn checksum_2(g: &mut GameState) -> sha1_digest_t {
    let mut sha1_context = sha1_init();
    for lump in g.w_wad.lumps.iter() {
        checksum_add_lump(&mut sha1_context, lump);
    }
    sha1_final(&mut sha1_context)
}
