//! WAD file directory and lump access (C: w_wad.c).
use crate::d_iwad::suggest_game_name;
use crate::d_mode::game_mission_string;
use crate::game::GameState;
use crate::i_system::i_error;
use crate::m_misc::extract_file_base;
use crate::prelude::*;
use crate::types::*;
fn le_i32(b: &[u8], at: usize) -> i32 {
    i32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}
/// Adds a WAD (or a single lump file) to the lump store. Lump data is copied out of the file
/// buffer into one `Vec<u8>` per lump (the whole store lives for the program's lifetime).
pub fn w_add_file(g: &mut GameState, filename: &str, file: &[u8]) {
    let file_no = g.w_wad.numfiles;
    g.w_wad.numfiles += 1;
    // (name, filepos, size)
    let mut infos: Vec<([u8; 8], i32, i32)> = Vec::new();
    if !(filename.len() >= 3
        && filename.as_bytes()[filename.len() - 3..].eq_ignore_ascii_case(b"wad"))
    {
        let mut name = [0_u8; 8];
        extract_file_base(g, filename, &mut name);
        infos.push((name, 0, file.len() as i32));
    } else {
        // A short file reads as zeroes in the C code (uninitialised header); report it as a bad id.
        if file.len() < 12 || (&file[0..4] != b"IWAD" && &file[0..4] != b"PWAD") {
            i_error(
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
            let mut name = [0_u8; 8];
            for k in 0..8 {
                name[k] = file[at + 8 + k];
            }
            infos.push((name, le_i32(&file, at), le_i32(&file, at + 4)));
        }
    }
    for (name, pos, size) in infos {
        // strncpy(dst, src, 8): copy up to the NUL, zero pad the rest
        let n = name.iter().position(|&c| c == 0).unwrap_or(8);
        let mut nm = [0_u8; 8];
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
}
/// strncasecmp(lump_name, name, 8) == 0 for a (possibly unterminated) 8 byte lump name.
pub fn lumpname_matches(lump: &[u8; 8], name: &[u8]) -> bool {
    for (i, &l) in lump.iter().enumerate() {
        let a = l.to_ascii_lowercase();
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
pub fn check_num_for_name(w: &WWadState, name: &str) -> i32 {
    let nb = name.as_bytes();
    if let Some(h) = &w.hash {
        // the latest lump with this name wins (like the chained hash table of vanilla)
        return match h.get(&name_key(nb)) {
            Some(&i) => i as i32,
            None => -1,
        };
    }
    for i in (0..w.lumps.len()).rev() {
        if lumpname_matches(&w.lumps[i].name, nb) {
            return i as i32;
        }
    }
    -1
}
pub fn get_num_for_name(w: &WWadState, name: &str) -> i32 {
    let i = check_num_for_name(w, name);
    if i < 0 {
        panic!("W_GetNumForName: {} not found!", name);
    }
    i
}
/// The bytes of a lump (shared, immutable).
pub fn lump_data<'a>(w: &'a WWadState, lump: u32) -> &'a [u8] {
    if lump >= w.numlumps {
        panic!("W_LumpData: {} >= numlumps", lump);
    }
    let l = &w.lumps[lump as usize];
    if (l.data.len() as i64) < l.size as i64 {
        let msg = ::alloc::format!(
            "W_ReadLump: only read {} of {} on lump {}",
            l.data.len(),
            l.size,
            lump
        );
        panic!("{}", &msg);
    }
    &w.lumps[lump as usize].data
}
/// A copy of a lump's bytes (for callers that keep mutating the game state while reading).
pub fn lump_vec(w: &WWadState, lump: i32) -> Vec<u8> {
    if lump as u32 >= w.numlumps {
        panic!("W_CacheLumpNum: {} >= numlumps", lump);
    }
    lump_data(w, lump as u32).to_vec()
}
pub fn lump_vec_name(w: &WWadState, name: &str) -> Vec<u8> {
    let n = get_num_for_name(w, name);
    lump_vec(w, n)
}
/// Handle of a patch lump (the lump number); `PatchH::NONE` draws nothing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PatchH(pub i32);
impl PatchH {
    pub const NONE: PatchH = PatchH(-1);
}
pub fn w_patch(w: &WWadState, name: &str) -> PatchH {
    PatchH(get_num_for_name(w, name))
}
pub fn patch_num(w: &WWadState, lumpnum: i32) -> PatchH {
    if lumpnum as u32 >= w.numlumps {
        panic!("W_CacheLumpNum: {} >= numlumps", lumpnum);
    }
    PatchH(lumpnum)
}
fn patch_field(w: &WWadState, p: PatchH, at: usize) -> i32 {
    if p.0 < 0 {
        return 0;
    }
    match w.lumps.get(p.0 as usize) {
        Some(l) if l.data.len() >= at + 2 => {
            i16::from_le_bytes([l.data[at], l.data[at + 1]]) as i32
        }
        _ => 0,
    }
}
pub fn patch_width(w: &WWadState, p: PatchH) -> i32 {
    patch_field(w, p, 0)
}
pub fn patch_height(w: &WWadState, p: PatchH) -> i32 {
    patch_field(w, p, 2)
}
pub fn patch_leftoffset(w: &WWadState, p: PatchH) -> i32 {
    patch_field(w, p, 4)
}
pub fn patch_topoffset(w: &WWadState, p: PatchH) -> i32 {
    patch_field(w, p, 6)
}
pub fn generate_hash_table(g: &mut GameState) {
    let mut h = ::alloc::collections::BTreeMap::new();
    for (i, l) in g.w_wad.lumps.iter().enumerate() {
        h.insert(name_key(&l.name), i);
    }
    g.w_wad.hash = Some(h);
}
pub fn check_correct_iwad(g: &mut GameState, mission: GameMission) {
    for i in 0..UNIQUE_LUMPS.len() {
        let u = UNIQUE_LUMPS[i];
        if mission != u.mission {
            let lumpnum = check_num_for_name(&g.w_wad, u.lumpname);
            if lumpnum >= 0 {
                let msg = ::alloc::format!("\nYou are trying to use a {} IWAD file with the {}{} binary.\nThis isn't going to work.\nYou probably want to use the {}{} binary.", suggest_game_name(u.mission, Indetermined), PROGRAM_PREFIX, game_mission_string(mission), PROGRAM_PREFIX, game_mission_string(u.mission));
                i_error(g, &msg);
            }
        }
    }
}

pub struct Lump {
    pub name: [u8; 8],
    pub file: u32,
    pub position: i32,
    pub size: i32,
    pub data: Vec<u8>,
}
pub struct WWadState {
    pub addr_index: Vec<(usize, usize)>,
    pub numlumps: u32,
    pub numfiles: u32,
    pub lumps: Vec<Lump>,
    pub hash: Option<::alloc::collections::BTreeMap<[u8; 8], usize>>,
}
impl WWadState {
    pub const fn new() -> Self {
        Self {
            numlumps: 0,
            addr_index: Vec::new(),
            numfiles: 0,
            lumps: Vec::new(),
            hash: None,
        }
    }
}

pub static UNIQUE_LUMPS: [UniqueLump; 4] = [
    UniqueLump {
        mission: Doom,
        lumpname: "POSSA1",
    },
    UniqueLump {
        mission: Heretic,
        lumpname: "IMPXA1",
    },
    UniqueLump {
        mission: Hexen,
        lumpname: "ETTNA1",
    },
    UniqueLump {
        mission: Strife,
        lumpname: "AGRDA1",
    },
];

#[derive(Copy, Clone)]
pub struct UniqueLump {
    pub mission: GameMission,
    pub lumpname: &'static str,
}
pub const PROGRAM_PREFIX: &str = "doomgeneric";
