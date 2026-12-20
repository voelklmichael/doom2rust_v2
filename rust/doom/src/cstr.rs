//! Pure-Rust replacements for the libc string functions (C locale semantics).
//! Temporary: these disappear as C-string consumers are converted to &str/String.
use ::core::ffi::{c_char, c_int, c_long};

pub unsafe fn strlen(p: *const c_char) -> usize {
    let mut n = 0usize;
    while *p.add(n) != 0 {
        n += 1;
    }
    n
}
unsafe fn cmp_n(a: *const c_char, b: *const c_char, n: usize, fold: bool) -> c_int {
    let mut i = 0usize;
    while i < n {
        let mut ca = *a.add(i) as u8;
        let mut cb = *b.add(i) as u8;
        if fold {
            ca = ca.to_ascii_lowercase();
            cb = cb.to_ascii_lowercase();
        }
        if ca != cb {
            return ca as c_int - cb as c_int;
        }
        if ca == 0 {
            return 0;
        }
        i += 1;
    }
    0
}
pub unsafe fn strcmp(a: *const c_char, b: *const c_char) -> c_int {
    cmp_n(a, b, usize::MAX, false)
}
pub unsafe fn strncmp(a: *const c_char, b: *const c_char, n: usize) -> c_int {
    cmp_n(a, b, n, false)
}
pub unsafe fn strcasecmp(a: *const c_char, b: *const c_char) -> c_int {
    cmp_n(a, b, usize::MAX, true)
}
pub unsafe fn strncasecmp(a: *const c_char, b: *const c_char, n: usize) -> c_int {
    cmp_n(a, b, n, true)
}
pub unsafe fn strchr(p: *const c_char, c: c_int) -> *mut c_char {
    let c = c as u8;
    let mut q = p;
    loop {
        if *q as u8 == c {
            return q as *mut c_char;
        }
        if *q == 0 {
            return ::core::ptr::null_mut();
        }
        q = q.add(1);
    }
}
pub unsafe fn strrchr(p: *const c_char, c: c_int) -> *mut c_char {
    let c = c as u8;
    let mut q = p;
    let mut found: *mut c_char = ::core::ptr::null_mut();
    loop {
        if *q as u8 == c {
            found = q as *mut c_char;
        }
        if *q == 0 {
            return found;
        }
        q = q.add(1);
    }
}
pub unsafe fn strstr(h: *const c_char, n: *const c_char) -> *mut c_char {
    let nl = strlen(n);
    let mut q = h;
    loop {
        if strncmp(q, n, nl) == 0 {
            return q as *mut c_char;
        }
        if *q == 0 {
            return ::core::ptr::null_mut();
        }
        q = q.add(1);
    }
}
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
pub fn tolower(c: c_int) -> c_int {
    if (b'A' as c_int..=b'Z' as c_int).contains(&c) { c + 32 } else { c }
}
/// strtol with C semantics (base 0, 2..=36), saturating.
pub unsafe fn strtol(p: *const c_char, endp: *mut *mut c_char, mut base: c_int) -> c_long {
    let mut q = p;
    while matches!(*q as u8, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r') {
        q = q.add(1);
    }
    let mut neg = false;
    if *q as u8 == b'-' || *q as u8 == b'+' {
        neg = *q as u8 == b'-';
        q = q.add(1);
    }
    let hex_prefix = *q as u8 == b'0'
        && (*q.add(1) as u8 | 0x20) == b'x'
        && (*q.add(2) as u8).is_ascii_hexdigit();
    if (base == 0 || base == 16) && hex_prefix {
        q = q.add(2);
        base = 16;
    } else if base == 0 {
        base = if *q as u8 == b'0' { 8 } else { 10 };
    }
    let start = q;
    let mut acc: i128 = 0;
    loop {
        let d = match (*q as u8 as char).to_digit(36) {
            Some(d) if (d as c_int) < base => d,
            _ => break,
        };
        acc = (acc * base as i128 + d as i128).min(1i128 << 70);
        q = q.add(1);
    }
    if q == start {
        q = p;
        acc = 0;
    }
    if !endp.is_null() {
        *endp = q as *mut c_char;
    }
    let v = if neg { -acc } else { acc };
    v.clamp(c_long::MIN as i128, c_long::MAX as i128) as c_long
}
pub unsafe fn atoi(p: *const c_char) -> c_int {
    strtol(p, ::core::ptr::null_mut(), 10) as c_int
}

/// View a NUL-terminated C string as a filesystem path.
pub unsafe fn to_path(p: *const c_char) -> ::std::path::PathBuf {
    use ::std::os::unix::ffi::OsStrExt;
    ::std::path::PathBuf::from(::std::ffi::OsStr::from_bytes(::core::ffi::CStr::from_ptr(p).to_bytes()))
}
pub fn isspace(c: c_int) -> bool {
    matches!(c, 0x20 | 0x09..=0x0d)
}

// ---- malloc family on top of std::alloc (16-byte header stores the size) ----
const HDR: usize = 16;
unsafe fn raw_alloc(n: usize, zero: bool) -> *mut ::core::ffi::c_void {
    let layout = match ::std::alloc::Layout::from_size_align(n.saturating_add(HDR), 16) {
        Ok(l) => l,
        Err(_) => return ::core::ptr::null_mut(),
    };
    let p = if zero { ::std::alloc::alloc_zeroed(layout) } else { ::std::alloc::alloc(layout) };
    if p.is_null() {
        return ::core::ptr::null_mut();
    }
    *(p as *mut usize) = n;
    p.add(HDR) as *mut ::core::ffi::c_void
}
pub unsafe fn malloc(n: usize) -> *mut ::core::ffi::c_void {
    raw_alloc(n, false)
}
pub unsafe fn calloc(n: usize, m: usize) -> *mut ::core::ffi::c_void {
    match n.checked_mul(m) {
        Some(t) => raw_alloc(t, true),
        None => ::core::ptr::null_mut(),
    }
}
pub unsafe fn free(p: *mut ::core::ffi::c_void) {
    if p.is_null() {
        return;
    }
    let base = (p as *mut u8).sub(HDR);
    let n = *(base as *mut usize);
    ::std::alloc::dealloc(base, ::std::alloc::Layout::from_size_align_unchecked(n + HDR, 16));
}
pub unsafe fn realloc(p: *mut ::core::ffi::c_void, n: usize) -> *mut ::core::ffi::c_void {
    if p.is_null() {
        return malloc(n);
    }
    let old = *((p as *mut u8).sub(HDR) as *mut usize);
    let q = malloc(n);
    if q.is_null() {
        return q;
    }
    ::core::ptr::copy_nonoverlapping(p as *const u8, q as *mut u8, old.min(n));
    free(p);
    q
}
pub unsafe fn strdup(s: *const c_char) -> *mut c_char {
    let n = strlen(s) + 1;
    let q = malloc(n) as *mut c_char;
    if !q.is_null() {
        ::core::ptr::copy_nonoverlapping(s, q, n);
    }
    q
}
