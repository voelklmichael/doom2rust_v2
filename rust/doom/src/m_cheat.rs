use crate::types::*;
#[no_mangle]
pub unsafe extern "C" fn cht_CheckCheat(
    mut cht: *mut cheatseq_t,
    mut key: ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if (*cht).parameter_chars > 0 as ::core::ffi::c_int
        && crate::src::cstr::strlen(&raw mut (*cht).sequence as *mut ::core::ffi::c_char) < (*cht).sequence_len
    {
        return false_0;
    }
    if (*cht).chars_read < crate::src::cstr::strlen(&raw mut (*cht).sequence as *mut ::core::ffi::c_char) {
        if key as ::core::ffi::c_int
            == (*cht).sequence[(*cht).chars_read as usize] as ::core::ffi::c_int
        {
            (*cht).chars_read = (*cht).chars_read.wrapping_add(1);
        } else {
            (*cht).chars_read = 0 as size_t;
        }
        (*cht).param_chars_read = 0 as ::core::ffi::c_int;
    } else if (*cht).param_chars_read < (*cht).parameter_chars {
        (*cht).parameter_buf[(*cht).param_chars_read as usize] = key;
        (*cht).param_chars_read += 1;
    }
    if (*cht).chars_read >= crate::src::cstr::strlen(&raw mut (*cht).sequence as *mut ::core::ffi::c_char)
        && (*cht).param_chars_read >= (*cht).parameter_chars
    {
        (*cht).param_chars_read = 0 as ::core::ffi::c_int;
        (*cht).chars_read = (*cht).param_chars_read as size_t;
        return true_0;
    }
    return false_0;
}
#[no_mangle]
pub unsafe extern "C" fn cht_GetParam(
    mut cht: *mut cheatseq_t,
    mut buffer: *mut ::core::ffi::c_char,
) {
    ::core::ptr::copy_nonoverlapping((&raw mut (*cht).parameter_buf as *mut ::core::ffi::c_char as *const ::core::ffi::c_void) as *const u8, (buffer as *mut ::core::ffi::c_void) as *mut u8, ((*cht).parameter_chars as size_t) as usize);
}
