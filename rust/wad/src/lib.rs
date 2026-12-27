//! WAD file directory and lump access (C: wad.c).
#![no_std]
extern crate alloc;

pub mod bytes;

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

/// What can be wrong with a WAD file.
pub enum WadError {
    NotAWad(String),
    MissingLump(String),
    /// The file ends before the lump does.
    TruncatedLump {
        lump: usize,
        size: i32,
        read: usize,
    },
}

impl fmt::Display for WadError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::NotAWad(name) => write!(f, "Wad file {name} doesn't have IWAD or PWAD id"),
            Self::MissingLump(name) => write!(f, "W_GetNumForName: {name} not found!"),
            Self::TruncatedLump { lump, size, read } => {
                write!(f, "W_ReadLump: only read {read} of {size} on lump {lump}")
            }
        }
    }
}

fn le_i32(bytes: &[u8], at: usize) -> i32 {
    i32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

/// The lump name of a file that is a single lump: what comes before the first dot, in capitals.
fn lump_name_of_file(path: &str) -> [u8; 8] {
    let file_name = path.rsplit('/').next().unwrap_or(path);
    let stem = file_name.split('.').next().unwrap_or(file_name);
    name_key(stem.as_bytes())
}

/// The name in a field of 8 bytes, which ends at the first zero.
pub fn name8(field: &[u8; 8]) -> String {
    let length = field.iter().position(|&c| c == 0).unwrap_or(8);
    let valid = field[..length].utf8_chunks().next();
    valid.map_or(String::new(), |chunk| chunk.valid().to_string())
}

/// A name as it is looked up: in capitals, with zeros up to 8 bytes.
pub fn name_key(name: &[u8]) -> [u8; 8] {
    let mut key = [0; 8];
    for (to, &from) in key.iter_mut().zip(name.iter().take_while(|&&c| c != 0)) {
        *to = from.to_ascii_uppercase();
    }
    key
}

/// A picture made of columns: the number of its lump.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Patch(usize);

impl Patch {
    pub fn lump(self) -> usize {
        self.0
    }
}

/// A named piece of data.
pub struct Lump {
    pub name: [u8; 8],
    /// Which of the added files it is from, and where in it.
    pub file: u32,
    pub position: i32,
    /// The size according to the directory; there is less data if the file ends early.
    pub size: i32,
    pub data: Vec<u8>,
}

/// The lumps of all files.
#[derive(Default)]
pub struct Wad {
    pub lumps: Vec<Lump>,
    files: u32,
    by_name: BTreeMap<[u8; 8], usize>,
}

impl Wad {
    /// Adds the lumps of a WAD, or a file that is a single lump. They take the place of earlier
    /// lumps with the same names.
    pub fn add(&mut self, file_name: &str, file: &[u8]) -> Result<(), WadError> {
        if !file_name.to_ascii_lowercase().ends_with("wad") {
            self.add_lump(lump_name_of_file(file_name), 0, file.len() as i32, file);
        } else {
            if file.len() < 12 || !(file.starts_with(b"IWAD") || file.starts_with(b"PWAD")) {
                return Err(WadError::NotAWad(file_name.to_string()));
            }
            let count = le_i32(file, 4).max(0) as usize;
            let directory = file.get(le_i32(file, 8) as usize..).unwrap_or(&[]);
            for entry in directory.as_chunks::<16>().0.iter().take(count) {
                let mut name = [0; 8];
                let length = entry[8..].iter().position(|&c| c == 0).unwrap_or(8);
                name[..length].copy_from_slice(&entry[8..8 + length]);
                self.add_lump(name, le_i32(entry, 0), le_i32(entry, 4), file);
            }
        }
        self.files += 1;
        Ok(())
    }

    fn add_lump(&mut self, name: [u8; 8], position: i32, size: i32, file: &[u8]) {
        let start = (position.max(0) as usize).min(file.len());
        let end = start.saturating_add(size.max(0) as usize).min(file.len());
        self.by_name.insert(name_key(&name), self.lumps.len());
        self.lumps.push(Lump {
            name,
            file: self.files,
            position,
            size,
            data: file[start..end].to_vec(),
        });
    }

    /// The number of the lump with this name, if there is one.
    pub fn number_of(&self, name: &str) -> Option<usize> {
        self.by_name.get(&name_key(name.as_bytes())).copied()
    }
    pub fn has(&self, name: &str) -> bool {
        self.number_of(name).is_some()
    }
    /// The number of the lump with this name.
    pub fn find(&self, name: &str) -> Result<usize, WadError> {
        self.number_of(name)
            .ok_or_else(|| WadError::MissingLump(name.to_string()))
    }
    /// The number of a lump that the game cannot do without.
    pub fn expect(&self, name: &str) -> usize {
        self.find(name).unwrap_or_else(|e| panic!("{e}"))
    }

    /// The bytes of a lump, or an error if the file ends before it does.
    pub fn read(&self, lump: usize) -> Result<&[u8], WadError> {
        let Lump { data, size, .. } = &self.lumps[lump];
        if (data.len() as i64) < *size as i64 {
            return Err(WadError::TruncatedLump {
                lump,
                size: *size,
                read: data.len(),
            });
        }
        Ok(data)
    }
    /// The bytes of a lump that the game cannot do without.
    pub fn lump_data(&self, lump: usize) -> &[u8] {
        self.read(lump).unwrap_or_else(|e| panic!("{e}"))
    }
    pub fn data_of(&self, name: &str) -> &[u8] {
        self.lump_data(self.expect(name))
    }

    pub fn patch(&self, name: &str) -> Patch {
        Patch(self.expect(name))
    }
    pub fn patch_of_lump(&self, lump: usize) -> Patch {
        assert!(
            lump < self.lumps.len(),
            "W_CacheLumpNum: {lump} >= numlumps"
        );
        Patch(lump)
    }
    pub fn patch_data(&self, patch: Patch) -> &[u8] {
        &self.lumps[patch.0].data
    }
    /// A number in the header of a patch; 0 if the lump is too short.
    fn patch_field(&self, patch: Patch, at: usize) -> i32 {
        let bytes = self.patch_data(patch).get(at..);
        let field = bytes.and_then(|bytes| bytes.first_chunk());
        field.map_or(0, |&field| i16::from_le_bytes(field) as i32)
    }
    pub fn patch_width(&self, patch: Patch) -> i32 {
        self.patch_field(patch, 0)
    }
    pub fn patch_height(&self, patch: Patch) -> i32 {
        self.patch_field(patch, 2)
    }
    pub fn patch_left_offset(&self, patch: Patch) -> i32 {
        self.patch_field(patch, 4)
    }
    pub fn patch_top_offset(&self, patch: Patch) -> i32 {
        self.patch_field(patch, 6)
    }
}
