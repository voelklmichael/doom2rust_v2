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
/// `sscanf(s, "%x", &v)` (base 16), `"%i"` (base 0), `"%d"` (base 10), `"%o"` (base 8).
pub unsafe fn sscanf_int(s: *const c_char, base: u32) -> Option<i32> {
    scan_int(bytes(s), 0, base).map(|r| r.0)
}
/// Vanilla `M_StrToInt`: " 0x%x" / " 0X%x" / " 0%o" / " %d", first that matches.
pub unsafe fn str_to_int(s: *const c_char) -> Option<i32> {
    let b = bytes(s);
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
/// atof/strtod for plain decimal floats (no hex floats / inf / nan).
pub unsafe fn atof(p: *const c_char) -> f64 {
    let b = bytes(p);
    let mut i = skip_ws(b, 0);
    let start = i;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
        i += 1;
    }
    let ds = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    let mut nd = i - ds;
    if i < b.len() && b[i] == b'.' {
        i += 1;
        let fs = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        nd += i - fs;
    }
    if nd == 0 {
        return 0.0;
    }
    if i < b.len() && (b[i] | 0x20) == b'e' {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'-' || b[j] == b'+') {
            j += 1;
        }
        let es = j;
        while j < b.len() && b[j].is_ascii_digit() {
            j += 1;
        }
        if j > es {
            i = j;
        }
    }
    ::core::str::from_utf8(&b[start..i]).ok().and_then(|t| t.parse::<f64>().ok()).unwrap_or(0.0)
}

/// Argument for the runtime printf-style formatter [`format_c`].
pub enum CArg {
    Int(c_int),
    Str(*const c_char),
}
/// Runtime formatter for C format strings coming from data (dehacked / screenshot names):
/// supports `%d %i %s %%` with `-`/`0` flags and a width.
pub unsafe fn format_c(fmt: *const c_char, args: &[CArg]) -> String {
    let f = bytes(fmt);
    let mut out: Vec<u8> = Vec::new();
    let (mut i, mut ai) = (0, 0);
    while i < f.len() {
        if f[i] != b'%' {
            out.push(f[i]);
            i += 1;
            continue;
        }
        i += 1;
        let (mut left, mut zero) = (false, false);
        while i < f.len() && (f[i] == b'-' || f[i] == b'0') {
            if f[i] == b'-' { left = true } else { zero = true }
            i += 1;
        }
        let mut width = 0usize;
        while i < f.len() && f[i].is_ascii_digit() {
            width = width * 10 + (f[i] - b'0') as usize;
            i += 1;
        }
        let conv = f.get(i).copied().unwrap_or(b'%');
        i += 1;
        let body: Vec<u8> = match (conv, args.get(ai)) {
            (b'%', _) => { out.push(b'%'); continue; }
            (b'd' | b'i', Some(CArg::Int(v))) => { ai += 1; v.to_string().into_bytes() }
            (b's', Some(CArg::Str(p))) => { ai += 1; bytes(*p).to_vec() }
            _ => continue,
        };
        let pad = width.saturating_sub(body.len());
        if left {
            out.extend_from_slice(&body);
            out.extend(::core::iter::repeat(b' ').take(pad));
        } else if zero && conv != b's' {
            let (sign, digits) = if body.first() == Some(&b'-') { (&body[..1], &body[1..]) } else { (&body[..0], &body[..]) };
            out.extend_from_slice(sign);
            out.extend(::core::iter::repeat(b'0').take(pad));
            out.extend_from_slice(digits);
        } else {
            out.extend(::core::iter::repeat(b' ').take(pad));
            out.extend_from_slice(&body);
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Turn a Rust string into a heap C string that is never freed (for the few consumers that
/// still keep `*mut c_char` for the whole run; removed together with those consumers).
pub fn leak_cstr(s: &str) -> *mut c_char {
    ::std::ffi::CString::new(s.replace('\0', "")).unwrap_or_default().into_raw()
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

/// View a NUL-terminated constant byte array (as generated for C string constants) as `&'static str`
/// (without the terminator). Const so it can be used in `const fn new()` initialisers.
pub const fn const_str<const N: usize>(a: &'static [c_char; N]) -> &'static str {
    unsafe { ::core::str::from_utf8_unchecked(::core::slice::from_raw_parts(a.as_ptr() as *const u8, N - 1)) }
}

/// Leak a `String` as `&'static str` (used for rare dynamic player messages).
pub fn leak_str(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}
