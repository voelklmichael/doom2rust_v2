//! Pure-Rust replacements for the libc string functions (C locale semantics).
//! Temporary: these disappear as C-string consumers are converted to &str/String.
use ::core::ffi::{c_char, c_int, c_long};










pub unsafe fn strncpy(d: *mut c_char, s: *const c_char, n: usize) -> *mut c_char {
    let mut i = 0usize;
    while i < n && *s.add(i) != 0 {
        *d.add(i) = *s.add(i);
        i += 1;
    }
    while i < n {
        *d.add(i) = 0;
        i += 1;
    }
    d
}
pub fn toupper(c: c_int) -> c_int {
    if (b'a' as c_int..=b'z' as c_int).contains(&c) { c - 32 } else { c }
}



/// `atoi` for a Rust string: optional whitespace and sign, then decimal digits (saturating like strtol).
pub fn atoi_str(s: &str) -> c_int {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && isspace(b[i] as c_int) {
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
    (if neg { -acc } else { acc }) as c_int
}
pub fn isspace(c: c_int) -> bool {
    matches!(c, 0x20 | 0x09..=0x0d)
}

// ---- minimal sscanf/strtod replacements used by the config code ----
fn skip_ws(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && isspace(b[i] as c_int) {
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
    let has_0x = i + 2 < b.len() + 0 && b[i] == b'0' && (b[i + 1] | 0x20) == b'x' && (b[i + 2] as char).is_ascii_hexdigit();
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
    let v = if neg { (v as i64).wrapping_neg() } else { v as i64 };
    Some((v as i32, i))
}
unsafe fn bytes<'a>(p: *const c_char) -> &'a [u8] {
    ::core::ffi::CStr::from_ptr(p).to_bytes()
}
/// Vanilla `M_StrToInt`: " 0x%x" / " 0X%x" / " 0%o" / " %d", first that matches.
pub fn str_to_int(s: &str) -> Option<i32> {
    let b = s.as_bytes();
    let lit = |lit: &[u8]| -> Option<usize> {
        let i = skip_ws(b, 0);
        if b.len() >= i + lit.len() && &b[i..i + lit.len()] == lit { Some(i + lit.len()) } else { None }
    };
    if let Some(i) = lit(b"0x") {
        if let Some((v, _)) = scan_int(b, i, 16) { return Some(v); }
    }
    if let Some(i) = lit(b"0X") {
        if let Some((v, _)) = scan_int(b, i, 16) { return Some(v); }
    }
    if let Some(i) = lit(b"0") {
        if let Some((v, _)) = scan_int(b, i, 8) { return Some(v); }
    }
    scan_int(b, 0, 10).map(|r| r.0)
}
/// Borrow a C string as `&str`; stops at the first invalid UTF-8 byte (so ASCII names that are
/// followed by garbage, e.g. unterminated 8 byte lump names, still work).
pub unsafe fn as_str<'a>(p: *const c_char) -> &'a str {
    let b = ::core::ffi::CStr::from_ptr(p).to_bytes();
    match ::core::str::from_utf8(b) {
        Ok(s) => s,
        Err(e) => ::core::str::from_utf8_unchecked(&b[..e.valid_up_to()]),
    }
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
pub fn name8(n: &[c_char; 8]) -> &str {
    // SAFETY: c_char and u8 have the same size and alignment; the slice covers exactly the 8 field bytes.
    let b: &[u8] = unsafe { ::core::slice::from_raw_parts(n.as_ptr() as *const u8, 8) };
    let b = &b[..b.iter().position(|&c| c == 0).unwrap_or(8)];
    match ::core::str::from_utf8(b) {
        Ok(s) => s,
        Err(e) => ::core::str::from_utf8(&b[..e.valid_up_to()]).unwrap_or(""),
    }
}
