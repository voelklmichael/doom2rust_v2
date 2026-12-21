#![forbid(unsafe_code)]
//! Miscellaneous file helpers: read/write, directories, string utils (C: m_misc.c).
pub fn M_FileExists(filename: &str) -> bool {
    let p = ::std::path::Path::new(filename);
    ::std::fs::File::open(p).is_ok() || p.is_dir()
}
pub fn M_WriteFile(name: &str, source: &[u8]) -> bool {
    ::std::fs::write(name, source).is_ok()
}
pub fn M_TempFile(s: &str) -> String {
    ::std::format!("/tmp/{}", s)
}
pub fn M_StrToInt(str: &str, result: &mut i32) -> bool {
    match crate::src::cstr::str_to_int(str) {
        Some(v) => {
            *result = v;
            true
        }
        None => false,
    }
}
pub fn M_ExtractFileBase(path: &str, dest: &mut [i8; 8]) {
    let filename = path.rsplit('/').next().unwrap_or(path);
    *dest = [0; 8];
    let mut length = 0usize;
    for b in filename.bytes() {
        if b == b'.' {
            break;
        }
        if length >= 8 {
            let shown: String = dest.iter().map(|&c| c as u8 as char).collect();
            println!(
                "Warning: Truncated '{}' lump name to '{}'.",
                filename, shown
            );
            break;
        }
        dest[length] = b.to_ascii_uppercase() as i8;
        length += 1;
    }
}
