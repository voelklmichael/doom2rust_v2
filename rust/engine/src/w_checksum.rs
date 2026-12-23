//! SHA-1 checksum of loaded WAD files (C: w_checksum.c).
use crate::game::GameState;
use crate::sha1::sha1_init;
use crate::types::*;
pub fn checksum_2(g: &mut GameState) -> Sha1Digest {
    let mut sha1_context = sha1_init();
    for lump in g.w_wad.lumps.iter() {
        sha1_context.add_lump(lump);
    }
    sha1_context.finish()
}

impl Sha1Context {
    fn add_lump(&mut self, lump: &crate::w_wad::Lump) {
        // lump names are 8 bytes, possibly without a terminator
        let name = crate::cstr::name8(&lump.name);
        self.update_string(crate::cstr::trunc(&name, 8));
        self.update_int32(lump.file);
        self.update_int32(lump.position as u32);
        self.update_int32(lump.size as u32);
    }
}
