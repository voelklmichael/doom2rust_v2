//! Pure-Rust replacements for the libc string functions (C locale semantics).
//! Temporary: these disappear as C-string consumers are converted to &str/String.
use crate::prelude::*;

pub fn toupper(c: i32) -> i32 {
    if (b'a' as i32..=b'z' as i32).contains(&c) {
        c - 32
    } else {
        c
    }
}

// ---- minimal sscanf/strtod replacements used by the config code ----
/// Return a `&'static str` equal to `s`; each distinct string is leaked at most once
/// (used for the rare dynamic player messages, which `player_t.message` stores by reference).
pub fn intern(g: &mut crate::game::GameState, s: &str) -> &'static str {
    if let Some(&e) = g.interned.get(s) {
        return e;
    }
    let e: &'static str = Box::leak(s.to_string().into_boxed_str());
    g.interned.insert(e);
    e
}

/// `s` truncated to at most `n` bytes (on a char boundary).
pub fn trunc(s: &str, n: usize) -> &str {
    let mut k = s.len().min(n);
    while !s.is_char_boundary(k) {
        k -= 1;
    }
    &s[..k]
}

/// Name stored in an 8 byte, possibly unterminated lump/texture name field (valid UTF-8 prefix up to the first NUL).
pub fn name8(n: &[i8; 8]) -> String {
    let b: Vec<u8> = n.iter().map(|&c| c as u8).take_while(|&c| c != 0).collect();
    let s = match ::core::str::from_utf8(&b) {
        Ok(s) => s,
        Err(e) => ::core::str::from_utf8(&b[..e.valid_up_to()]).unwrap_or(""),
    };
    s.to_string()
}
