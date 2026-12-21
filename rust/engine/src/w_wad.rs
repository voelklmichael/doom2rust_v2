//! WAD file directory and lump access (C: w_wad.c).
use crate::d_iwad::D_SuggestGameName;
use crate::d_mode::D_GameMissionString;
use crate::game::GameState;
use crate::i_system::I_Error;
use crate::m_misc::M_ExtractFileBase;
#[allow(unused_imports)]
use crate::prelude::*;
use crate::types::*;
pub fn W_LumpNameHash(s: &[i8; 8]) -> u32 {
    let mut result: u32 = 5381;
    for &c in s.iter() {
        if c == 0 {
            break;
        }
        // `toupper` on the sign-extended char, like the C code
        let uc = (c as i32 as u8).to_ascii_uppercase();
        let uc = if (c as i32) < 0 { c as i32 } else { uc as i32 };
        result = result << 5 ^ result ^ uc as u32;
    }
    result
}
fn le_i32(b: &[u8], at: usize) -> i32 {
    i32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}
/// Adds a WAD (or a single lump file) to the lump store. Lump data is copied out of the file
/// buffer into one `Vec<u8>` per lump (the whole store lives for the program's lifetime).
/// Returns false if the file could not be opened.
pub fn W_AddFile(g: &mut GameState, filename: &str) -> bool {
    let file = match g.host.read_file(filename) {
        Some(f) => f,
        None => {
            host_println!(g, " couldn't open {}", filename);
            return false;
        }
    };
    let file_no = g.w_wad.numfiles;
    g.w_wad.numfiles += 1;
    // (name, filepos, size)
    let mut infos: Vec<([i8; 8], i32, i32)> = Vec::new();
    if !(filename.len() >= 3
        && filename.as_bytes()[filename.len() - 3..].eq_ignore_ascii_case(b"wad"))
    {
        let mut name = [0_i8; 8];
        M_ExtractFileBase(g, filename, &mut name);
        infos.push((name, 0, file.len() as i32));
    } else {
        // A short file reads as zeroes in the C code (uninitialised header); report it as a bad id.
        if file.len() < 12 || (&file[0..4] != b"IWAD" && &file[0..4] != b"PWAD") {
            I_Error(
                g,
                &::alloc::format!("Wad file {} doesn't have IWAD or PWAD id\n", filename),
            );
        }
        let numlumps = le_i32(&file, 4);
        let infotableofs = le_i32(&file, 8);
        for n in 0..numlumps.max(0) as usize {
            let at = (infotableofs as usize).wrapping_add(n * 16);
            if infotableofs < 0 || at + 16 > file.len() {
                // C read whatever followed the table; a truncated table yields empty lumps
                infos.push(([0; 8], 0, 0));
                continue;
            }
            let mut name = [0_i8; 8];
            for k in 0..8 {
                name[k] = file[at + 8 + k] as i8;
            }
            infos.push((name, le_i32(&file, at), le_i32(&file, at + 4)));
        }
    }
    for (name, pos, size) in infos {
        // strncpy(dst, src, 8): copy up to the NUL, zero pad the rest
        let n = name.iter().position(|&c| c == 0).unwrap_or(8);
        let mut nm = [0_i8; 8];
        nm[..n].copy_from_slice(&name[..n]);
        let lo = (pos.max(0) as usize).min(file.len());
        let hi = lo.saturating_add(size.max(0) as usize).min(file.len());
        g.w_wad.lumps.push(Lump {
            name: nm,
            file: file_no,
            position: pos,
            size,
            data: file[lo..hi].to_vec(),
        });
    }
    g.w_wad.numlumps = g.w_wad.lumps.len() as u32;
    g.w_wad.hash = None;
    g.w_wad.addr_index.clear();
    true
}
/// strncasecmp(lump_name, name, 8) == 0 for a (possibly unterminated) 8 byte lump name.
pub fn lumpname_matches(lump: &[i8; 8], name: &[u8]) -> bool {
    for (i, &l) in lump.iter().enumerate() {
        let a = (l as u8).to_ascii_lowercase();
        let b = name.get(i).copied().unwrap_or(0).to_ascii_lowercase();
        if a != b {
            return false;
        }
        if a == 0 {
            return true;
        }
    }
    true
}
pub fn W_LumpNameHash_str(s: &str) -> u32 {
    let mut result: u32 = 5381;
    for &c in s.as_bytes().iter().take(8) {
        if c == 0 {
            break;
        }
        result = result << 5 ^ result ^ c.to_ascii_uppercase() as u32;
    }
    result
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
pub fn W_CheckNumForName(g: &mut GameState, name: &str) -> i32 {
    let nb = name.as_bytes();
    if let Some(h) = &g.w_wad.hash {
        // the latest lump with this name wins (like the chained hash table of vanilla)
        return match h.get(&name_key(nb)) {
            Some(&i) => i as i32,
            None => -1,
        };
    }
    for i in (0..g.w_wad.lumps.len()).rev() {
        if lumpname_matches(&g.w_wad.lumps[i].name, nb) {
            return i as i32;
        }
    }
    -1
}
pub fn W_GetNumForName(g: &mut GameState, name: &str) -> i32 {
    let i = W_CheckNumForName(g, name);
    if i < 0 {
        I_Error(g, &::alloc::format!("W_GetNumForName: {} not found!", name));
    }
    i
}
pub fn W_LumpLength(g: &mut GameState, lump: u32) -> i32 {
    if lump >= g.w_wad.numlumps {
        I_Error(g, &::alloc::format!("W_LumpLength: {} >= numlumps", lump));
    }
    g.w_wad.lumps[lump as usize].size
}
/// The bytes of a lump (shared, immutable).
pub fn W_LumpData(g: &mut GameState, lump: u32) -> &[u8] {
    if lump >= g.w_wad.numlumps {
        I_Error(g, &::alloc::format!("W_LumpData: {} >= numlumps", lump));
    }
    let l = &g.w_wad.lumps[lump as usize];
    if (l.data.len() as i64) < l.size as i64 {
        let msg = ::alloc::format!(
            "W_ReadLump: only read {} of {} on lump {}",
            l.data.len(),
            l.size,
            lump
        );
        I_Error(g, &msg);
    }
    &g.w_wad.lumps[lump as usize].data
}
/// A copy of a lump's bytes (for callers that keep mutating the game state while reading).
pub fn W_LumpVec(g: &mut GameState, lump: i32) -> Vec<u8> {
    if lump as u32 >= g.w_wad.numlumps {
        I_Error(g, &::alloc::format!("W_CacheLumpNum: {} >= numlumps", lump));
    }
    W_LumpData(g, lump as u32).to_vec()
}
pub fn W_LumpVecName(g: &mut GameState, name: &str) -> Vec<u8> {
    let n = W_GetNumForName(g, name);
    W_LumpVec(g, n)
}
/// Handle of a patch lump (the lump number); `PatchH::NONE` draws nothing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PatchH(pub i32);
impl PatchH {
    pub const NONE: PatchH = PatchH(-1);
}
pub fn W_Patch(g: &mut GameState, name: &str) -> PatchH {
    PatchH(W_GetNumForName(g, name))
}
pub fn W_PatchNum(g: &mut GameState, lumpnum: i32) -> PatchH {
    if lumpnum as u32 >= g.w_wad.numlumps {
        I_Error(
            g,
            &::alloc::format!("W_CacheLumpNum: {} >= numlumps", lumpnum),
        );
    }
    PatchH(lumpnum)
}
fn patch_field(g: &GameState, p: PatchH, at: usize) -> i32 {
    if p.0 < 0 {
        return 0;
    }
    match g.w_wad.lumps.get(p.0 as usize) {
        Some(l) if l.data.len() >= at + 2 => {
            i16::from_le_bytes([l.data[at], l.data[at + 1]]) as i32
        }
        _ => 0,
    }
}
pub fn patch_width(g: &GameState, p: PatchH) -> i32 {
    patch_field(g, p, 0)
}
pub fn patch_height(g: &GameState, p: PatchH) -> i32 {
    patch_field(g, p, 2)
}
pub fn patch_leftoffset(g: &GameState, p: PatchH) -> i32 {
    patch_field(g, p, 4)
}
pub fn patch_topoffset(g: &GameState, p: PatchH) -> i32 {
    patch_field(g, p, 6)
}
/// Pointer to the cached lump data (valid until the program exits; the tag is ignored,
/// lumps are never purged).
pub fn W_CacheLumpNum(g: &mut GameState, lumpnum: i32, _tag: i32) -> *mut ::core::ffi::c_void {
    if lumpnum as u32 >= g.w_wad.numlumps {
        I_Error(
            g,
            &::alloc::format!("W_CacheLumpNum: {} >= numlumps", lumpnum),
        );
    }
    W_LumpData(g, lumpnum as u32);
    g.w_wad.lumps[lumpnum as usize].data.as_mut_ptr() as *mut ::core::ffi::c_void
}
pub fn W_CacheLumpName(g: &mut GameState, name: &str, tag: i32) -> *mut ::core::ffi::c_void {
    let n = W_GetNumForName(g, name);
    W_CacheLumpNum(g, n, tag)
}
pub fn W_ReleaseLumpNum(g: &mut GameState, lumpnum: i32) {
    if lumpnum as u32 >= g.w_wad.numlumps {
        I_Error(
            g,
            &::alloc::format!("W_ReleaseLumpNum: {} >= numlumps", lumpnum),
        );
    }
}
pub fn W_ReleaseLumpName(g: &mut GameState, name: &str) {
    let n = W_GetNumForName(g, name);
    W_ReleaseLumpNum(g, n);
}
pub fn W_GenerateHashTable(g: &mut GameState) {
    let mut h = ::alloc::collections::BTreeMap::new();
    for (i, l) in g.w_wad.lumps.iter().enumerate() {
        let b: [u8; 8] = [
            l.name[0] as u8,
            l.name[1] as u8,
            l.name[2] as u8,
            l.name[3] as u8,
            l.name[4] as u8,
            l.name[5] as u8,
            l.name[6] as u8,
            l.name[7] as u8,
        ];
        h.insert(name_key(&b), i);
    }
    g.w_wad.hash = Some(h);
}
pub fn W_CheckCorrectIWAD(g: &mut GameState, mission: GameMission_t) {
    for i in 0..g.w_wad.unique_lumps.len() {
        let u = g.w_wad.unique_lumps[i];
        if mission != u.mission {
            let lumpnum = W_CheckNumForName(g, u.lumpname);
            if lumpnum >= 0 {
                let msg = ::alloc::format!("\nYou are trying to use a {} IWAD file with the {}{} binary.\nThis isn't going to work.\nYou probably want to use the {}{} binary.", D_SuggestGameName(u.mission, indetermined), PROGRAM_PREFIX, D_GameMissionString(mission), PROGRAM_PREFIX, D_GameMissionString(u.mission));
                I_Error(g, &msg);
            }
        }
    }
}

pub struct Lump {
    pub name: [i8; 8],
    pub file: u32,
    pub position: i32,
    pub size: i32,
    pub data: Vec<u8>,
}
/// Lump number of the lump whose data starts at (or contains) address `p`.
pub fn W_LumpOfAddr(g: &mut GameState, p: usize) -> Option<usize> {
    if g.w_wad.addr_index.is_empty() {
        let mut v: Vec<(usize, usize)> = g
            .w_wad
            .lumps
            .iter()
            .enumerate()
            .filter(|(_, l)| !l.data.is_empty())
            .map(|(i, l)| (l.data.as_ptr() as usize, i))
            .collect();
        v.sort();
        g.w_wad.addr_index = v;
    }
    let k = g.w_wad.addr_index.partition_point(|&(a, _)| a <= p);
    if k == 0 {
        return None;
    }
    let (a, i) = g.w_wad.addr_index[k - 1];
    if p < a + g.w_wad.lumps[i].data.len() {
        Some(i)
    } else {
        None
    }
}
pub struct WWadState {
    pub addr_index: Vec<(usize, usize)>,
    pub numlumps: u32,
    pub numfiles: u32,
    pub lumps: Vec<Lump>,
    pub hash: Option<::alloc::collections::BTreeMap<[u8; 8], usize>>,
    pub unique_lumps: [C2RustUnnamed_3b60098b; 4],
}
impl WWadState {
    pub const fn new() -> Self {
        Self {
            numlumps: 0,
            addr_index: Vec::new(),
            numfiles: 0,
            lumps: Vec::new(),
            hash: None,
            unique_lumps: [
                C2RustUnnamed_3b60098b {
                    mission: doom,
                    lumpname: "POSSA1",
                },
                C2RustUnnamed_3b60098b {
                    mission: heretic,
                    lumpname: "IMPXA1",
                },
                C2RustUnnamed_3b60098b {
                    mission: hexen,
                    lumpname: "ETTNA1",
                },
                C2RustUnnamed_3b60098b {
                    mission: strife,
                    lumpname: "AGRDA1",
                },
            ],
        }
    }
}

impl Default for WWadState {
    fn default() -> Self {
        Self::new()
    }
}
