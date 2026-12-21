//! Miscellaneous file helpers: read/write, directories, string utils (C: m_misc.c).
use crate::game::GameState;
#[allow(unused_imports)]
use crate::prelude::*;
pub fn M_FileExists(g: &mut GameState, filename: &str) -> bool {
    g.host.file_exists(filename)
}
pub fn M_WriteFile(g: &mut GameState, name: &str, source: &[u8]) -> bool {
    g.host.write_file(name, source)
}
pub fn M_TempFile(s: &str) -> String {
    ::alloc::format!("/tmp/{}", s)
}
pub fn M_StrToInt(str: &str, result: &mut i32) -> bool {
    match crate::cstr::str_to_int(str) {
        Some(v) => {
            *result = v;
            true
        }
        None => false,
    }
}
pub fn M_ExtractFileBase(g: &mut GameState, path: &str, dest: &mut [i8; 8]) {
    let filename = path.rsplit('/').next().unwrap_or(path);
    *dest = [0; 8];
    for (length, b) in filename.bytes().enumerate() {
        if b == b'.' {
            break;
        }
        if length >= 8 {
            let shown: String = dest.iter().map(|&c| c as u8 as char).collect();
            host_println!(
                g,
                "Warning: Truncated '{}' lump name to '{}'.",
                filename,
                shown
            );
            break;
        }
        dest[length] = b.to_ascii_uppercase() as i8;
    }
}
