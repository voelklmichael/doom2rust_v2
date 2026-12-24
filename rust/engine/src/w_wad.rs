//! WAD file directory and lump access (C: w_wad.c).
use crate::error::DoomError;
use crate::prelude::*;
use ::alloc::collections::BTreeMap;

fn le_i32(b: &[u8], at: usize) -> i32 {
    i32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

/// The lump name of a file that is a single lump: what comes before the first dot, in capitals.
fn lump_name_of_file(path: &str) -> [u8; 8] {
    let file_name = path.rsplit('/').next().unwrap_or(path);
    let stem = file_name.split('.').next().unwrap_or(file_name);
    name_key(stem.as_bytes())
}

/// Name stored in an 8 byte, possibly unterminated lump/texture name field (valid UTF-8 prefix up to the first NUL).
pub fn name8(n: &[u8; 8]) -> String {
    let b: Vec<u8> = n.iter().copied().take_while(|&c| c != 0).collect();
    let s = match ::core::str::from_utf8(&b) {
        Ok(s) => s,
        Err(e) => ::core::str::from_utf8(&b[..e.valid_up_to()]).unwrap_or(""),
    };
    s.to_string()
}
/// Key of the (case-insensitive, NUL terminated, max 8 byte) lump name lookup.
pub fn name_key(name: &[u8]) -> [u8; 8] {
    let mut k = [0u8; 8];
    for (i, kc) in k.iter_mut().enumerate() {
        let c = name.get(i).copied().unwrap_or(0);
        if c == 0 {
            break;
        }
        *kc = c.to_ascii_uppercase();
    }
    k
}
/// Handle of a patch lump (the lump number); `PatchH::NONE` draws nothing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PatchH(pub usize);
impl PatchH {
    pub const NONE: PatchH = PatchH(usize::MAX);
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
    pub fn add(&mut self, file_name: &str, file: &[u8]) -> Result<(), DoomError> {
        if !file_name.to_ascii_lowercase().ends_with("wad") {
            self.add_lump(lump_name_of_file(file_name), 0, file.len() as i32, file);
        } else {
            if file.len() < 12 || !(file.starts_with(b"IWAD") || file.starts_with(b"PWAD")) {
                return Err(DoomError::NotAWad(file_name.to_string()));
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

    pub fn check_num_for_name(&self, name: &str) -> Option<usize> {
        self.by_name.get(&name_key(name.as_bytes())).copied()
    }
    /// The number of the lump with this name.
    pub fn find(&self, name: &str) -> Result<usize, DoomError> {
        self.check_num_for_name(name)
            .ok_or_else(|| DoomError::MissingLump(name.to_string()))
    }
    /// The bytes of a lump, or an error if the file ends before it does.
    pub fn read(&self, lump: usize) -> Result<&[u8], DoomError> {
        let Lump { data, size, .. } = &self.lumps[lump];
        if (data.len() as i64) < *size as i64 {
            return Err(DoomError::TruncatedLump {
                lump,
                size: *size,
                read: data.len(),
            });
        }
        Ok(data)
    }
    /// The number of a lump that the game cannot do without.
    pub fn get_num_for_name(&self, name: &str) -> usize {
        self.find(name).unwrap_or_else(|e| panic!("{e}"))
    }
    /// The bytes of a lump that the game cannot do without.
    pub fn lump_data(&self, lump: usize) -> &[u8] {
        self.read(lump).unwrap_or_else(|e| panic!("{e}"))
    }
    /// A copy of a lump's bytes (for callers that keep mutating the game state while reading).
    pub fn lump_vec(&self, lump: usize) -> Vec<u8> {
        self.lump_data(lump).to_vec()
    }
    pub fn lump_vec_name(&self, name: &str) -> Vec<u8> {
        let n = self.get_num_for_name(name);
        self.lump_vec(n)
    }
    pub fn patch(&self, name: &str) -> PatchH {
        PatchH(self.get_num_for_name(name))
    }
    pub fn patch_num(&self, lumpnum: usize) -> PatchH {
        if lumpnum >= self.lumps.len() {
            panic!("W_CacheLumpNum: {} >= numlumps", lumpnum);
        }
        PatchH(lumpnum)
    }
    fn patch_field(&self, p: PatchH, at: usize) -> i32 {
        match self.lumps.get(p.0) {
            Some(l) if l.data.len() >= at + 2 => {
                i16::from_le_bytes([l.data[at], l.data[at + 1]]) as i32
            }
            _ => 0,
        }
    }
    pub fn patch_width(&self, p: PatchH) -> i32 {
        self.patch_field(p, 0)
    }
    pub fn patch_height(&self, p: PatchH) -> i32 {
        self.patch_field(p, 2)
    }
    pub fn patch_leftoffset(&self, p: PatchH) -> i32 {
        self.patch_field(p, 4)
    }
    pub fn patch_topoffset(&self, p: PatchH) -> i32 {
        self.patch_field(p, 6)
    }
}
