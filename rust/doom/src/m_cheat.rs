#![forbid(unsafe_code)]
//! Cheat code sequence matcher (C: m_cheat.c).
use crate::types::*;
fn seq_len(s: &[u8; 25]) -> usize {
    s.iter().position(|&c| c == 0).unwrap_or(25)
}
pub fn cht_CheckCheat(cht: &mut cheatseq_t, key: i8) -> i32 {
    if cht.parameter_chars > 0
        && seq_len(&cht.sequence) < cht.sequence_len
    {
        return false_0;
    }
    if cht.chars_read < seq_len(&cht.sequence) {
        if key as u8 as i32
            == cht.sequence[cht.chars_read] as i32
        {
            cht.chars_read = cht.chars_read.wrapping_add(1);
        } else {
            cht.chars_read = 0_usize;
        }
        cht.param_chars_read = 0;
    } else if cht.param_chars_read < cht.parameter_chars {
        cht.parameter_buf[cht.param_chars_read as usize] = key as u8;
        cht.param_chars_read += 1;
    }
    if cht.chars_read >= seq_len(&cht.sequence)
        && cht.param_chars_read >= cht.parameter_chars
    {
        cht.param_chars_read = 0;
        cht.chars_read = cht.param_chars_read as usize;
        return true_0;
    }
    false_0
}
pub fn cht_GetParam(cht: &cheatseq_t, buffer: &mut [u8]) {
    let n = cht.parameter_chars as usize;
    buffer[..n].copy_from_slice(&cht.parameter_buf[..n]);
}
