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
#[no_mangle]
pub unsafe extern "C" fn M_StrToInt(
    mut str: *const ::core::ffi::c_char,
    mut result: *mut ::core::ffi::c_int,
) -> boolean {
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
#[no_mangle]
pub unsafe extern "C" fn M_StringCopy(
    mut dest: *mut ::core::ffi::c_char,
    mut src: *const ::core::ffi::c_char,
    mut dest_size: size_t,
) -> boolean {
    let mut len: size_t = 0;
    if dest_size >= 1 as size_t {
        *dest.offset(dest_size.wrapping_sub(1 as size_t) as isize) =
            '\0' as i32 as ::core::ffi::c_char;
        crate::src::cstr::strncpy(dest, src, dest_size.wrapping_sub(1 as size_t));
    } else {
        return false_0 as boolean;
    }
    len = crate::src::cstr::strlen(dest);
    return (*src.offset(len as isize) as ::core::ffi::c_int == '\0' as i32) as ::core::ffi::c_int
        as boolean;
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
