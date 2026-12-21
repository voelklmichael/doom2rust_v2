//! SHA-1 (only used for the network handshake wad checksum).
#[allow(unused_imports)]
use crate::prelude::*;
use crate::types::*;
pub fn SHA1_Init() -> sha1_context_t {
    sha1_context_s {
        h0: 0x67452301,
        h1: 0xefcdab89,
        h2: 0x98badcfe,
        h3: 0x10325476,
        h4: 0xc3d2e1f0,
        nblocks: 0,
        buf: [0; 64],
        count: 0,
    }
}
fn Transform(hd: &mut sha1_context_t, data: &[u8]) {
    let mut w = [0u32; 80];
    for i in 0..16 {
        w[i] = u32::from_be_bytes([
            data[i * 4],
            data[i * 4 + 1],
            data[i * 4 + 2],
            data[i * 4 + 3],
        ]);
    }
    for i in 16..80 {
        w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
    }
    let (mut a, mut b, mut c, mut d, mut e) = (hd.h0, hd.h1, hd.h2, hd.h3, hd.h4);
    for (i, wi) in w.iter().enumerate() {
        let (f, k) = match i {
            0..=19 => ((b & c) | (!b & d), 0x5a827999u32),
            20..=39 => (b ^ c ^ d, 0x6ed9eba1),
            40..=59 => ((b & c) | (b & d) | (c & d), 0x8f1bbcdc),
            _ => (b ^ c ^ d, 0xca62c1d6),
        };
        let t = a
            .rotate_left(5)
            .wrapping_add(f)
            .wrapping_add(e)
            .wrapping_add(k)
            .wrapping_add(*wi);
        e = d;
        d = c;
        c = b.rotate_left(30);
        b = a;
        a = t;
    }
    hd.h0 = hd.h0.wrapping_add(a);
    hd.h1 = hd.h1.wrapping_add(b);
    hd.h2 = hd.h2.wrapping_add(c);
    hd.h3 = hd.h3.wrapping_add(d);
    hd.h4 = hd.h4.wrapping_add(e);
}
pub fn SHA1_Update(hd: &mut sha1_context_t, inbuf: &[u8]) {
    for &b in inbuf {
        if hd.count == 64 {
            let blk = hd.buf;
            Transform(hd, &blk);
            hd.count = 0;
            hd.nblocks = hd.nblocks.wrapping_add(1);
        }
        hd.buf[hd.count as usize] = b;
        hd.count += 1;
    }
}
pub fn SHA1_Final(hd: &mut sha1_context_t) -> [u8; 20] {
    let msb = hd.nblocks >> 26;
    let lsb = hd.nblocks.wrapping_shl(6).wrapping_add(hd.count as u32);
    // total length in bits = (nblocks*64 + count) * 8
    let bits_lo = lsb.wrapping_shl(3);
    let bits_hi = msb.wrapping_shl(3) | (lsb >> 29);
    SHA1_Update(hd, &[0x80]);
    while hd.count != 56 {
        SHA1_Update(hd, &[0]);
    }
    let mut tail = [0u8; 8];
    tail[..4].copy_from_slice(&bits_hi.to_be_bytes());
    tail[4..].copy_from_slice(&bits_lo.to_be_bytes());
    SHA1_Update(hd, &tail);
    let blk = hd.buf;
    Transform(hd, &blk);
    let mut out = [0u8; 20];
    for (i, h) in [hd.h0, hd.h1, hd.h2, hd.h3, hd.h4].iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&h.to_be_bytes());
    }
    out
}
pub fn SHA1_UpdateInt32(context: &mut sha1_context_t, val: u32) {
    SHA1_Update(context, &val.to_be_bytes());
}
pub fn SHA1_UpdateString(context: &mut sha1_context_t, str: &str) {
    SHA1_Update(context, str.as_bytes());
    SHA1_Update(context, &[0]);
}
