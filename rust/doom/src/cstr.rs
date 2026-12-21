#![forbid(unsafe_code)]
//! Pure-Rust replacements for the libc string functions (C locale semantics).
//! Temporary: these disappear as C-string consumers are converted to &str/String.

pub fn toupper(c: i32) -> i32 {
    if (b'a' as i32..=b'z' as i32).contains(&c) {
        c - 32
    } else {
        c
    }
}

/// `atoi` for a Rust string: optional whitespace and sign, then decimal digits (saturating like strtol).
pub fn atoi_str(s: &str) -> i32 {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && isspace(b[i] as i32) {
        i += 1;
    }
    let neg = i < b.len() && b[i] == b'-';
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
        i += 1;
    }
    let mut acc: i64 = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        acc = acc.saturating_mul(10).saturating_add((b[i] - b'0') as i64);
        i += 1;
    }
    (if neg { -acc } else { acc }) as i32
}
pub fn isspace(c: i32) -> bool {
    matches!(c, 0x20 | 0x09..=0x0d)
}

// ---- minimal sscanf/strtod replacements used by the config code ----
fn skip_ws(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && isspace(b[i] as i32) {
        i += 1;
    }
    i
}
/// Scan one integer like sscanf `%d`/`%x`/`%o`/`%i` (base 0 = auto), after optional whitespace.
fn scan_int(b: &[u8], i: usize, mut base: u32) -> Option<(i32, usize)> {
    let mut i = skip_ws(b, i);
    let mut neg = false;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
        neg = b[i] == b'-';
        i += 1;
    }
    let has_0x = i + 2 < b.len()
        && b[i] == b'0'
        && (b[i + 1] | 0x20) == b'x'
        && (b[i + 2] as char).is_ascii_hexdigit();
    if (base == 0 || base == 16) && has_0x {
        i += 2;
        base = 16;
    } else if base == 0 {
        base = if i < b.len() && b[i] == b'0' { 8 } else { 10 };
    }
    let start = i;
    let mut v: u64 = 0;
    while i < b.len() {
        match (b[i] as char).to_digit(base) {
            Some(d) => v = v.wrapping_mul(base as u64).wrapping_add(d as u64),
            None => break,
        }
        i += 1;
    }
    if i == start {
        return None;
    }
    let v = if neg {
        (v as i64).wrapping_neg()
    } else {
        v as i64
    };
    Some((v as i32, i))
}
/// Vanilla `M_StrToInt`: " 0x%x" / " 0X%x" / " 0%o" / " %d", first that matches.
pub fn str_to_int(s: &str) -> Option<i32> {
    let b = s.as_bytes();
    let lit = |lit: &[u8]| -> Option<usize> {
        let i = skip_ws(b, 0);
        if b.len() >= i + lit.len() && &b[i..i + lit.len()] == lit {
            Some(i + lit.len())
        } else {
            None
        }
    };
    if let Some(i) = lit(b"0x") {
        if let Some((v, _)) = scan_int(b, i, 16) {
            return Some(v);
        }
    }
    if let Some(i) = lit(b"0X") {
        if let Some((v, _)) = scan_int(b, i, 16) {
            return Some(v);
        }
    }
    if let Some(i) = lit(b"0") {
        if let Some((v, _)) = scan_int(b, i, 8) {
            return Some(v);
        }
    }
    scan_int(b, 0, 10).map(|r| r.0)
}
static INTERNED: ::std::sync::Mutex<::std::collections::BTreeSet<&'static str>> =
    ::std::sync::Mutex::new(::std::collections::BTreeSet::new());
/// Return a `&'static str` equal to `s`; each distinct string is leaked at most once
/// (used for the rare dynamic player messages, which `player_t.message` stores by reference).
pub fn intern(s: &str) -> &'static str {
    let mut set = INTERNED.lock().unwrap();
    if let Some(&e) = set.get(s) {
        return e;
    }
    let e: &'static str = Box::leak(s.to_string().into_boxed_str());
    set.insert(e);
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
pub fn name8(n: &[i8; 8]) -> &'static str {
    let b: Vec<u8> = n.iter().map(|&c| c as u8).take_while(|&c| c != 0).collect();
    let s = match ::core::str::from_utf8(&b) {
        Ok(s) => s,
        Err(e) => ::core::str::from_utf8(&b[..e.valid_up_to()]).unwrap_or(""),
    };
    intern(s)
}
