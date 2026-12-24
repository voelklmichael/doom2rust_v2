//! SHA-1 (only used for the network handshake wad checksum).
use crate::types::*;
pub fn sha1_init() -> Sha1Context {
    Sha1Context {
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

impl Sha1Context {
    fn transform(&mut self, data: &[u8]) {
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
        let (mut a, mut b, mut c, mut d, mut e) = (self.h0, self.h1, self.h2, self.h3, self.h4);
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
        self.h0 = self.h0.wrapping_add(a);
        self.h1 = self.h1.wrapping_add(b);
        self.h2 = self.h2.wrapping_add(c);
        self.h3 = self.h3.wrapping_add(d);
        self.h4 = self.h4.wrapping_add(e);
    }
    pub fn update(&mut self, inbuf: &[u8]) {
        for &b in inbuf {
            if self.count == 64 {
                let blk = self.buf;
                self.transform(&blk);
                self.count = 0;
                self.nblocks = self.nblocks.wrapping_add(1);
            }
            self.buf[self.count as usize] = b;
            self.count += 1;
        }
    }
    pub fn finish(&mut self) -> [u8; 20] {
        let msb = self.nblocks >> 26;
        let lsb = self.nblocks.wrapping_shl(6).wrapping_add(self.count as u32);
        // total length in bits = (nblocks*64 + count) * 8
        let bits_lo = lsb.wrapping_shl(3);
        let bits_hi = msb.wrapping_shl(3) | (lsb >> 29);
        self.update(&[0x80]);
        while self.count != 56 {
            self.update(&[0]);
        }
        let mut tail = [0u8; 8];
        tail[..4].copy_from_slice(&bits_hi.to_be_bytes());
        tail[4..].copy_from_slice(&bits_lo.to_be_bytes());
        self.update(&tail);
        let blk = self.buf;
        self.transform(&blk);
        let mut out = [0u8; 20];
        for (i, h) in [self.h0, self.h1, self.h2, self.h3, self.h4]
            .iter()
            .enumerate()
        {
            out[i * 4..i * 4 + 4].copy_from_slice(&h.to_be_bytes());
        }
        out
    }
    pub fn update_int32(&mut self, val: u32) {
        self.update(&val.to_be_bytes());
    }
    pub fn update_string(&mut self, str: &str) {
        self.update(str.as_bytes());
        self.update(&[0]);
    }
}
