use crate::types::*;
use crate::src::game::{GameState};
use crate::src::z_zone::Z_Malloc;
pub unsafe fn W_StdC_OpenFile(g: &mut GameState, path: &str) -> *mut wad_file_t {
    let file = match ::std::fs::File::open(path) {
        Ok(f) => f,
        Err(_) => return ::core::ptr::null_mut::<wad_file_t>(),
    };
    let length = match file.metadata() {
        Ok(m) => m.len() as ::core::ffi::c_uint,
        Err(_) => return ::core::ptr::null_mut::<wad_file_t>(),
    };
    let result = Z_Malloc(g, 
        ::core::mem::size_of::<stdc_wad_file_t>() as ::core::ffi::c_int,
        PU_STATIC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut stdc_wad_file_t;
    (*result).wad.mapped = ::core::ptr::null_mut::<byte>();
    (*result).wad.length = length;
    // The File lives in GameState; the zone-allocated struct only holds its slot index.
    let files = &mut g.w_file_stdc.files;
    let slot = match files.iter().position(|f| f.is_none()) {
        Some(i) => { files[i] = Some(file); i }
        None => { files.push(Some(file)); files.len() - 1 }
    };
    (*result).fstream = slot;
    return &raw mut (*result).wad;
}
pub unsafe fn W_StdC_Read(g: &mut GameState, 
    wad: *mut wad_file_t,
    offset: ::core::ffi::c_uint,
    buffer: *mut ::core::ffi::c_void,
    buffer_len: size_t,
) -> size_t {
    use ::std::io::{Read, Seek, SeekFrom};
    let stdc_wad = wad as *mut stdc_wad_file_t;
    let file = match g.w_file_stdc.files[(*stdc_wad).fstream].as_mut() {
        Some(f) => f,
        None => return 0,
    };
    if file.seek(SeekFrom::Start(offset as u64)).is_err() {
        return 0;
    }
    let buf = ::core::slice::from_raw_parts_mut(buffer as *mut u8, buffer_len as usize);
    // fread semantics: keep reading until the buffer is full or EOF/error.
    let mut total = 0usize;
    while total < buf.len() {
        match file.read(&mut buf[total..]) {
            Ok(0) | Err(_) => break,
            Ok(n) => total += n,
        }
    }
    return total as size_t;
}

pub struct WFileStdcState {
    pub files: Vec<Option<::std::fs::File>>,
}
impl WFileStdcState {
    pub const fn new() -> Self {
        Self { files: Vec::new() }
    }
}
