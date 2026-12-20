use crate::types::*;
use crate::src::game::{GameState};
use crate::src::z_zone::{Z_Free, Z_Malloc};
unsafe extern "C" fn W_StdC_OpenFile(g: &mut GameState, mut path: *mut ::core::ffi::c_char) -> *mut wad_file_t {
    let file = match ::std::fs::File::open(crate::src::cstr::to_path(path)) {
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
    (*result).wad.file_class = &raw mut stdc_wad_file;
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
unsafe extern "C" fn W_StdC_CloseFile(g: &mut GameState, mut wad: *mut wad_file_t) {
    let stdc_wad = wad as *mut stdc_wad_file_t;
    g.w_file_stdc.files[(*stdc_wad).fstream] = None;
    Z_Free(g, stdc_wad as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn W_StdC_Read(g: &mut GameState, 
    mut wad: *mut wad_file_t,
    mut offset: ::core::ffi::c_uint,
    mut buffer: *mut ::core::ffi::c_void,
    mut buffer_len: size_t,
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
#[no_mangle]
pub static mut stdc_wad_file: wad_file_class_t = unsafe {
    wad_file_class_t {
        OpenFile: Some(
            W_StdC_OpenFile as unsafe extern "C" fn(&mut GameState, *mut ::core::ffi::c_char) -> *mut wad_file_t,
        ),
        CloseFile: Some(W_StdC_CloseFile as unsafe extern "C" fn(&mut GameState, *mut wad_file_t) -> ()),
        Read: Some(
            W_StdC_Read
                as unsafe extern "C" fn(&mut GameState, 
                    *mut wad_file_t,
                    ::core::ffi::c_uint,
                    *mut ::core::ffi::c_void,
                    size_t,
                ) -> size_t,
        ),
    }
};

pub struct WFileStdcState {
    pub files: Vec<Option<::std::fs::File>>,
}
impl WFileStdcState {
    pub const fn new() -> Self {
        Self { files: Vec::new() }
    }
}
