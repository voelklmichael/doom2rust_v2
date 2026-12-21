use crate::types::*;
use crate::src::sha1::{SHA1_Final, SHA1_Init, SHA1_UpdateInt32, SHA1_UpdateString};
use crate::src::w_wad::{numlumps};
use crate::src::game::{GameState};
fn GetFileNumber(g: &mut GameState, handle: *mut wad_file_t) -> ::core::ffi::c_int {
    if let Some(i) = g.w_checksum.open_wadfiles.iter().position(|&h| h == handle) {
        return i as ::core::ffi::c_int;
    }
    g.w_checksum.open_wadfiles.push(handle);
    (g.w_checksum.open_wadfiles.len() - 1) as ::core::ffi::c_int
}
unsafe extern "C" fn ChecksumAddLump(g: &mut GameState, 
    mut sha1_context: *mut sha1_context_t,
    mut lump: *mut lumpinfo_t,
) {
    // lump names are 8 bytes, possibly without a terminator
    let name = crate::src::cstr::as_str(&raw mut (*lump).name as *mut ::core::ffi::c_char);
    SHA1_UpdateString(sha1_context, crate::src::cstr::trunc(name, 8));
    SHA1_UpdateInt32(
        sha1_context,
        GetFileNumber(g, (*lump).wad_file) as ::core::ffi::c_uint,
    );
    SHA1_UpdateInt32(sha1_context, (*lump).position as ::core::ffi::c_uint);
    SHA1_UpdateInt32(sha1_context, (*lump).size as ::core::ffi::c_uint);
}
#[no_mangle]
pub unsafe extern "C" fn W_Checksum(g: &mut GameState, mut digest: *mut byte) {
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
    g.w_checksum.open_wadfiles.clear();
    i = 0 as ::core::ffi::c_uint;
    while i < numlumps {
        ChecksumAddLump(g.alias(), 
            &raw mut sha1_context,
            g.w_wad.lumpinfo.offset(i as isize) as *mut lumpinfo_t,
        );
        i = i.wrapping_add(1);
    }
    SHA1_Final(digest, &raw mut sha1_context);
}

pub struct WChecksumState {
    pub open_wadfiles: Vec<*mut wad_file_t>,
}
impl WChecksumState {
    pub const fn new() -> Self {
        Self {
            open_wadfiles: Vec::new(),
        }
    }
}
