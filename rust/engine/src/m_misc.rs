//! Miscellaneous file helpers: read/write, directories, string utils (C: m_misc.c).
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
