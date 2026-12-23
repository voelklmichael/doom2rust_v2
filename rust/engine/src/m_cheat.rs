//! Cheat code sequence matcher (C: m_cheat.c).
use crate::types::*;
fn seq_len(s: &[u8; 25]) -> usize {
    s.iter().position(|&c| c == 0).unwrap_or(25)
}

impl Cheatseq {
    pub fn check(&mut self, key: u8) -> bool {
        if self.parameter_chars > 0 && seq_len(&self.sequence) < self.sequence_len {
            return false;
        }
        if self.chars_read < seq_len(&self.sequence) {
            if key == self.sequence[self.chars_read] {
                self.chars_read = self.chars_read.wrapping_add(1);
            } else {
                self.chars_read = 0_usize;
            }
            self.param_chars_read = 0;
        } else if self.param_chars_read < self.parameter_chars {
            self.parameter_buf[self.param_chars_read as usize] = key;
            self.param_chars_read += 1;
        }
        if self.chars_read >= seq_len(&self.sequence)
            && self.param_chars_read >= self.parameter_chars
        {
            self.param_chars_read = 0;
            self.chars_read = self.param_chars_read as usize;
            return true;
        }
        false
    }
    pub fn get_param(&self, buffer: &mut [u8]) {
        let n = self.parameter_chars as usize;
        buffer[..n].copy_from_slice(&self.parameter_buf[..n]);
    }
}
