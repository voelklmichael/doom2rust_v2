//! Little-endian numbers in a lump. Bytes past the end read as 0.

pub fn read_u8(bytes: &[u8], at: usize) -> u8 {
    bytes.get(at).copied().unwrap_or(0)
}
pub fn read_i16(bytes: &[u8], at: usize) -> i16 {
    i16::from_le_bytes([read_u8(bytes, at), read_u8(bytes, at + 1)])
}
pub fn read_i32(bytes: &[u8], at: usize) -> i32 {
    i32::from_le_bytes([
        read_u8(bytes, at),
        read_u8(bytes, at + 1),
        read_u8(bytes, at + 2),
        read_u8(bytes, at + 3),
    ])
}
