//! SHA-1, with which net games will compare the WADs of the players (C: sha1.c, w_checksum.c).
use crate::prelude::*;
use crate::w_wad::{Wad, name8};

pub type Sha1Digest = [u8; 20];

impl Wad {
    /// Identifies the directory: names, files, positions and sizes of all lumps.
    pub fn checksum(&self) -> Sha1Digest {
        let mut directory = Vec::new();
        for lump in &self.lumps {
            directory.extend(name8(&lump.name).as_bytes());
            directory.push(0);
            directory.extend(lump.file.to_be_bytes());
            directory.extend(lump.position.to_be_bytes());
            directory.extend(lump.size.to_be_bytes());
        }
        sha1(directory)
    }
}

fn sha1(mut data: Vec<u8>) -> Sha1Digest {
    let bits = data.len() as u64 * 8;
    data.push(0x80);
    while data.len() % 64 != 56 {
        data.push(0);
    }
    data.extend(bits.to_be_bytes());

    let mut hash = [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476, 0xc3d2e1f0];
    for block in data.as_chunks::<64>().0 {
        add_block(&mut hash, block);
    }
    let mut digest = [0; 20];
    for (bytes, word) in digest.as_chunks_mut::<4>().0.iter_mut().zip(hash) {
        *bytes = word.to_be_bytes();
    }
    digest
}

fn add_block(hash: &mut [u32; 5], block: &[u8; 64]) {
    let mut words = [0u32; 80];
    for (word, bytes) in words.iter_mut().zip(block.as_chunks::<4>().0) {
        *word = u32::from_be_bytes(*bytes);
    }
    for i in 16..80 {
        words[i] = (words[i - 3] ^ words[i - 8] ^ words[i - 14] ^ words[i - 16]).rotate_left(1);
    }
    let [mut a, mut b, mut c, mut d, mut e] = *hash;
    for (i, word) in words.into_iter().enumerate() {
        let (mix, round) = match i {
            0..20 => ((b & c) | (!b & d), 0x5a827999),
            20..40 => (b ^ c ^ d, 0x6ed9eba1),
            40..60 => ((b & c) | (b & d) | (c & d), 0x8f1bbcdc),
            _ => (b ^ c ^ d, 0xca62c1d6),
        };
        let sum = [mix, e, round, word]
            .into_iter()
            .fold(a.rotate_left(5), u32::wrapping_add);
        (e, d, c, b, a) = (d, c, b.rotate_left(30), a, sum);
    }
    for (old, new) in hash.iter_mut().zip([a, b, c, d, e]) {
        *old = old.wrapping_add(new);
    }
}
