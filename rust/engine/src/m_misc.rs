//! Miscellaneous file helpers: read/write, directories, string utils (C: m_misc.c).
use crate::sim::Sim;
use crate::game::GameState;
use crate::prelude::*;
pub fn m_file_exists(host: &mut dyn crate::host::Host, filename: &str) -> bool {
    host.file_exists(filename)
}
pub fn m_write_file(host: &mut dyn crate::host::Host, name: &str, source: &[u8]) -> bool {
    host.write_file(name, source)
}
pub fn temp_file(s: &str) -> String {
    ::alloc::format!("/tmp/{}", s)
}
pub fn extract_file_base(g: &mut Sim, path: &str, dest: &mut [u8; 8]) {
    let filename = path.rsplit('/').next().unwrap_or(path);
    *dest = [0; 8];
    for (length, b) in filename.bytes().enumerate() {
        if b == b'.' {
            break;
        }
        if length >= 8 {
            let shown: String = dest.iter().copied().map(char::from).collect();
            host_println!(
                g,
                "Warning: Truncated '{}' lump name to '{}'.",
                filename,
                shown
            );
            break;
        }
        dest[length] = b.to_ascii_uppercase();
    }
}
