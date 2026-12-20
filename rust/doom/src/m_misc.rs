use crate::types::*;
use crate::src::game::{GameState};
use crate::src::i_system::{I_Error};
use crate::src::z_zone::{Z_Malloc};
pub fn M_FileExists(filename: &str) -> boolean {
    let p = ::std::path::Path::new(filename);
    (::std::fs::File::open(p).is_ok() || p.is_dir()) as ::core::ffi::c_int as boolean
}
pub unsafe fn M_WriteFile(
    name: &str,
    source: *mut ::core::ffi::c_void,
    length: ::core::ffi::c_int,
) -> boolean {
    let data = ::core::slice::from_raw_parts(source as *const u8, length as usize);
    ::std::fs::write(name, data).is_ok() as ::core::ffi::c_int as boolean
}
pub fn M_TempFile(s: &str) -> String {
    ::std::format!("/tmp/{}", s)
}
pub fn M_StrToInt(str: &str, result: &mut ::core::ffi::c_int) -> boolean {
    match crate::src::cstr::str_to_int(str) {
        Some(v) => {
            *result = v;
            true_0 as boolean
        }
        None => false_0 as boolean,
    }
}
pub fn M_ExtractFileBase(path: &str, dest: &mut [::core::ffi::c_char; 8]) {
    let filename = path.rsplit('/').next().unwrap_or(path);
    *dest = [0; 8];
    let mut length = 0usize;
    for b in filename.bytes() {
        if b == b'.' {
            break;
        }
        if length >= 8 {
            let shown: String = dest.iter().map(|&c| c as u8 as char).collect();
            ::std::print!("Warning: Truncated '{}' lump name to '{}'.\n", filename, shown);
            break;
        }
        dest[length] = b.to_ascii_uppercase() as ::core::ffi::c_char;
        length += 1;
    }
}

/// snprintf into a C buffer from an already formatted Rust string (truncating, NUL-terminated).
/// Returns the untruncated length, like snprintf.
pub unsafe fn M_snprintf_str(buf: *mut ::core::ffi::c_char, buf_len: size_t, s: &str) -> ::core::ffi::c_int {
    let b = s.as_bytes();
    if buf_len > 0 {
        let n = core::cmp::min(b.len(), buf_len as usize - 1);
        core::ptr::copy_nonoverlapping(b.as_ptr(), buf as *mut u8, n);
        *buf.add(n) = 0;
    }
    b.len() as ::core::ffi::c_int
}
