#![forbid(unsafe_code)]
use crate::types::*;
fn seq_len(s: &[u8; 25]) -> size_t {
    s.iter().position(|&c| c == 0).unwrap_or(25) as size_t
}
pub fn cht_CheckCheat(cht: &mut cheatseq_t, key: ::core::ffi::c_char) -> ::core::ffi::c_int {
    if cht.parameter_chars > 0 as ::core::ffi::c_int
        && seq_len(&cht.sequence) < cht.sequence_len
    {
        return false_0;
    }
    if cht.chars_read < seq_len(&cht.sequence) {
        if key as u8 as ::core::ffi::c_int
            == cht.sequence[cht.chars_read as usize] as ::core::ffi::c_int
        {
            cht.chars_read = cht.chars_read.wrapping_add(1);
        } else {
            cht.chars_read = 0 as size_t;
        }
        cht.param_chars_read = 0 as ::core::ffi::c_int;
    } else if cht.param_chars_read < cht.parameter_chars {
        cht.parameter_buf[cht.param_chars_read as usize] = key as u8;
        cht.param_chars_read += 1;
    }
    if cht.chars_read >= seq_len(&cht.sequence)
        && cht.param_chars_read >= cht.parameter_chars
    {
        cht.param_chars_read = 0 as ::core::ffi::c_int;
        cht.chars_read = cht.param_chars_read as size_t;
        return true_0;
    }
    return false_0;
}
pub fn cht_GetParam(cht: &cheatseq_t, buffer: &mut [u8]) {
    let n = cht.parameter_chars as usize;
    buffer[..n].copy_from_slice(&cht.parameter_buf[..n]);
}
