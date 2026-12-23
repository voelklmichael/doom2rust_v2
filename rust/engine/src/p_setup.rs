//! Level loading: vertices, sectors, lines, nodes, blockmap (C: p_setup.c).
use crate::g_game::G_DeathMatchSpawnPlayer;
use crate::game::GameState;
use crate::i_system::I_MemoryValue;
use crate::m_bbox::{M_AddToBox, M_ClearBox};
use crate::p_mobj::P_SpawnMapThing;
use crate::p_spec::{P_InitPicAnims, P_SpawnSpecials};
use crate::p_switch::P_InitSwitchList;
use crate::p_tick::P_InitThinkers;
use crate::prelude::*;
use crate::r_data::{R_FlatNumForName, R_TextureNumForName};
use crate::r_things::R_InitSprites;
use crate::s_sound::S_Start;
use crate::sim::AsSim;
use crate::sim::Sim;
use crate::types::MobjRef;
use crate::types::SpecialRef;
use crate::types::*;
use crate::w_wad::{W_GetNumForName, W_LumpVec};
/// A line outside the level's lines (index `numlines`) holding `l`, for the engine's "fake" trigger lines
/// (`junk` in vanilla); only its `tag` is used.
pub fn scratch_line(ps: &mut PSetupState, l: line_t) -> LineRef {
    let n = ps.numlines as usize;
    if ps.lines.len() <= n {
        ps.lines.push(l);
    } else {
        ps.lines[n] = l;
    }
    LineRef(n as i64)
}
/// Little-endian i16 at byte offset `o` of a lump (0 past the end).
fn rd16(d: &[u8], o: usize) -> i16 {
    match d.get(o..o + 2) {
        Some(b) => i16::from_le_bytes([b[0], b[1]]),
        None => 0,
    }
}
/// The same, widened to the engine's integer type.
fn rd16i(d: &[u8], o: usize) -> i32 {
    i32::from(rd16(d, o))
}
/// 8 byte lump/texture name at `o` (up to the first NUL, valid UTF-8 prefix only).
fn rdname(d: &[u8], o: usize) -> String {
    let mut b = [0u8; 8];
    for (i, c) in b.iter_mut().enumerate() {
        *c = d.get(o + i).copied().unwrap_or(0);
    }
    let b = &b[..b.iter().position(|&c| c == 0).unwrap_or(8)];
    match ::core::str::from_utf8(b) {
        Ok(s) => s.to_string(),
        Err(e) => ::core::str::from_utf8(&b[..e.valid_up_to()])
            .unwrap_or("")
            .to_string(),
    }
}
fn lump_count(g: &mut Sim, lump: i32, size: usize) -> (Vec<u8>, usize) {
    let d = W_LumpVec(&g.w_wad, lump);
    let n = d.len() / size;
    (d, n)
}
pub fn P_LoadVertexes(g: &mut Sim, lump: i32) {
    let (d, n) = lump_count(g, lump, 4);
    g.world.level.numvertexes = n as i32;
    g.world.level.vertexes = (0..n)
        .map(|i| vertex_t {
            x: Fixed((rd16(&d, i * 4) as i32) << FRACBITS),
            y: Fixed((rd16(&d, i * 4 + 2) as i32) << FRACBITS),
        })
        .collect();
}
/// The sector vanilla Doom read from the (emulated DOS) memory at address 0 when a seg's back side was out of range.
fn null_sector() -> sector_t {
    let mut s = sector_t {
        floorheight: Fixed(0),
        ceilingheight: Fixed(0),
        floorpic: 0,
        ceilingpic: 0,
        lightlevel: 0,
        special: 0,
        tag: 0,
        soundtraversed: 0,
        soundtarget: MobjRef::NONE,
        blockbox: [0; 4],
        soundorg: degenmobj_t {
            x: Fixed(0),
            y: Fixed(0),
        },
        validcount: 0,
        thinglist: MobjRef::NONE,
        specialdata: SpecialRef::NONE,
        linecount: 0,
    };
    s.floorheight = Fixed((I_MemoryValue(0, 4)) as i32);
    s.ceilingheight = Fixed((I_MemoryValue(4, 4)) as i32);
    s
}
pub fn P_LoadSegs(g: &mut Sim, lump: i32) {
    let (d, n) = lump_count(g, lump, 12);
    g.world.level.numsegs = n as i32;
    let mut segs: Vec<seg_t> = vec![seg_t::default(); n];
    for (i, li) in segs.iter_mut().enumerate() {
        let o = i * 12;
        li.v1 = VertexRef((rd16(&d, o) as usize) as i64);
        li.v2 = VertexRef((rd16(&d, o + 2) as usize) as i64);
        li.angle = Angle(((rd16(&d, o + 4) as i32) << 16) as u32);
        li.offset = Fixed((rd16(&d, o + 10) as i32) << 16);
        let linedef = rd16(&d, o + 6) as usize;
        let side = rd16(&d, o + 8) as i32;
        let ldef = &g.world.level.lines[linedef];
        li.linedef = LineRef(linedef as i64);
        li.sidedef = SideRef(ldef.side(side as usize) as i64);
        li.frontsector = g.world.level.sides[ldef.side(side as usize)].sector;
        if ldef.flags & ML_TWOSIDED != 0 {
            let back =
                ldef.sidenum[(side ^ 1) as usize].filter(|&n| n < g.world.level.numsides as usize);
            if let Some(back) = back {
                li.backsector = g.world.level.sides[back].sector;
            } else {
                // the "null sector" lives one past the level's sectors
                if g.world.level.sectors.len() == g.world.level.numsectors as usize {
                    let ns = null_sector();
                    g.world.level.sectors.push(ns);
                }
                li.backsector = SectorRef(g.world.level.numsectors as i64);
            }
        } else {
            li.backsector = SectorRef::NONE;
        }
    }
    g.world.level.segs = segs;
}
pub fn P_LoadSubsectors(g: &mut Sim, lump: i32) {
    let (d, n) = lump_count(g, lump, 4);
    g.world.level.numsubsectors = n as i32;
    let mut v: Vec<subsector_t> = vec![subsector_t::default(); n];
    for (i, ss) in v.iter_mut().enumerate() {
        ss.numlines = rd16(&d, i * 4);
        ss.firstline = rd16(&d, i * 4 + 2);
    }
    g.world.level.subsectors = v;
}
pub fn P_LoadSectors(g: &mut Sim, lump: i32) {
    let (d, n) = lump_count(g, lump, 26);
    g.world.level.numsectors = n as i32;
    let mut v: Vec<sector_t> = vec![sector_t::default(); n];
    for (i, ss) in v.iter_mut().enumerate() {
        let o = i * 26;
        ss.floorheight = Fixed((rd16(&d, o) as i32) << FRACBITS);
        ss.ceilingheight = Fixed((rd16(&d, o + 2) as i32) << FRACBITS);
        ss.floorpic = R_FlatNumForName(g, &rdname(&d, o + 4));
        ss.ceilingpic = R_FlatNumForName(g, &rdname(&d, o + 12));
        ss.lightlevel = rd16i(&d, o + 20);
        ss.special = rd16i(&d, o + 22);
        ss.tag = rd16i(&d, o + 24);
        ss.thinglist = MobjRef::NONE;
    }
    g.world.level.sectors = v;
}
pub fn P_LoadNodes(g: &mut Sim, lump: i32) {
    let (d, n) = lump_count(g, lump, 28);
    g.world.level.numnodes = n as i32;
    let mut v: Vec<node_t> = vec![node_t::default(); n];
    for (i, no) in v.iter_mut().enumerate() {
        let o = i * 28;
        no.x = Fixed((rd16(&d, o) as i32) << FRACBITS);
        no.y = Fixed((rd16(&d, o + 2) as i32) << FRACBITS);
        no.dx = Fixed((rd16(&d, o + 4) as i32) << FRACBITS);
        no.dy = Fixed((rd16(&d, o + 6) as i32) << FRACBITS);
        for j in 0..2 {
            no.children[j] = rd16(&d, o + 24 + j * 2) as u16;
            for (k, v) in no.bbox[j].iter_mut().enumerate() {
                *v = Fixed((rd16(&d, o + 8 + j * 8 + k * 2) as i32) << FRACBITS);
            }
        }
    }
    g.world.level.nodes = v;
}
pub fn P_LoadThings(g: &mut GameState, lump: i32) {
    let (d, numthings) = lump_count(&mut g.sim(), lump, 10);
    for i in 0..numthings {
        let o = i * 10;
        let spawnthing = mapthing_t {
            x: rd16(&d, o),
            y: rd16(&d, o + 2),
            angle: rd16(&d, o + 4),
            type_0: rd16(&d, o + 6),
            options: rd16(&d, o + 8),
        };
        // Doom 1 (non-commercial): Doom 2 only monsters are not spawned, and loading stops there.
        if g.doomstat.gamemode != commercial
            && matches!(
                spawnthing.type_0,
                64 | 88 | 89 | 69 | 67 | 71 | 65 | 66 | 68 | 84
            )
        {
            break;
        }
        P_SpawnMapThing(g, spawnthing);
    }
}
pub fn P_LoadLineDefs(g: &mut Sim, lump: i32) {
    let (d, n) = lump_count(g, lump, 14);
    g.world.level.numlines = n as i32;
    let mut v: Vec<line_t> = vec![line_t::default(); n];
    for (i, ld) in v.iter_mut().enumerate() {
        let o = i * 14;
        ld.flags = rd16i(&d, o + 4);
        ld.special = rd16i(&d, o + 6);
        ld.tag = rd16i(&d, o + 8);
        ld.v1 = VertexRef((rd16(&d, o) as usize) as i64);
        ld.v2 = VertexRef((rd16(&d, o + 2) as usize) as i64);
        let v1 = g.world.level.vertexes[rd16(&d, o) as usize];
        let v2 = g.world.level.vertexes[rd16(&d, o + 2) as usize];
        ld.dx = v2.x - v1.x;
        ld.dy = v2.y - v1.y;
        if ld.dx == Fixed(0) {
            ld.slopetype = ST_VERTICAL;
        } else if ld.dy == Fixed(0) {
            ld.slopetype = ST_HORIZONTAL;
        } else if (ld.dy / ld.dx) > Fixed(0) {
            ld.slopetype = ST_POSITIVE;
        } else {
            ld.slopetype = ST_NEGATIVE;
        }
        if v1.x < v2.x {
            ld.bbox[BOXLEFT] = v1.x;
            ld.bbox[BOXRIGHT] = v2.x;
        } else {
            ld.bbox[BOXLEFT] = v2.x;
            ld.bbox[BOXRIGHT] = v1.x;
        }
        if v1.y < v2.y {
            ld.bbox[BOXBOTTOM] = v1.y;
            ld.bbox[BOXTOP] = v2.y;
        } else {
            ld.bbox[BOXBOTTOM] = v2.y;
            ld.bbox[BOXTOP] = v1.y;
        }
        // -1: no side
        ld.sidenum[0] = usize::try_from(rd16(&d, o + 10)).ok();
        ld.sidenum[1] = usize::try_from(rd16(&d, o + 12)).ok();
        ld.frontsector = if let Some(side) = ld.sidenum[0] {
            g.world.level.sides[side].sector
        } else {
            SectorRef::NONE
        };
        ld.backsector = if let Some(side) = ld.sidenum[1] {
            g.world.level.sides[side].sector
        } else {
            SectorRef::NONE
        };
    }
    g.world.level.lines = v;
}
pub fn P_LoadSideDefs(g: &mut Sim, lump: i32) {
    let (d, n) = lump_count(g, lump, 30);
    g.world.level.numsides = n as i32;
    let mut v: Vec<side_t> = vec![side_t::default(); n];
    for (i, sd) in v.iter_mut().enumerate() {
        let o = i * 30;
        sd.textureoffset = Fixed((rd16(&d, o) as i32) << FRACBITS);
        sd.rowoffset = Fixed((rd16(&d, o + 2) as i32) << FRACBITS);
        sd.toptexture = R_TextureNumForName(g, &rdname(&d, o + 4)) as i16;
        sd.bottomtexture = R_TextureNumForName(g, &rdname(&d, o + 12)) as i16;
        sd.midtexture = R_TextureNumForName(g, &rdname(&d, o + 20)) as i16;
        sd.sector = SectorRef(rd16(&d, o + 28) as i64);
    }
    g.world.level.sides = v;
}
pub fn P_LoadBlockMap(g: &mut Sim, lump: i32) {
    let d = W_LumpVec(&g.w_wad, lump);
    g.world.level.blockmaplump = (0..d.len() / 2).map(|i| rd16(&d, i * 2)).collect();
    let h = |i: usize| g.world.level.blockmaplump.get(i).copied().unwrap_or(0);
    let (ox, oy, w, ht) = (h(0), h(1), h(2), h(3));
    g.world.level.bmaporgx = Fixed((ox as i32) << FRACBITS);
    g.world.level.bmaporgy = Fixed((oy as i32) << FRACBITS);
    g.world.level.bmapwidth = w as i32;
    g.world.level.bmapheight = ht as i32;
    g.world.level.blocklinks = vec![
        MobjRef::NONE;
        (g.world.level.bmapwidth as usize)
            * (g.world.level.bmapheight as usize)
    ];
}
pub fn P_GroupLines(g: &mut Sim) {
    let mut bbox: [Fixed; 4] = [Fixed(0); 4];
    let (bmaporgx, bmaporgy, bmapwidth, bmapheight) = (
        g.world.level.bmaporgx,
        g.world.level.bmaporgy,
        g.world.level.bmapwidth,
        g.world.level.bmapheight,
    );
    for i in 0..g.world.level.subsectors.len() {
        let seg = g.world.level.segs[g.world.level.subsectors[i].firstline as usize];
        g.world.level.subsectors[i].sector = seg.sidedef.get(&g.world.level).sector;
    }
    g.world.level.totallines = 0;
    for i in 0..g.world.level.numlines as usize {
        let (front, back) = (
            g.world.level.lines[i].frontsector,
            g.world.level.lines[i].backsector,
        );
        g.world.level.totallines += 1;
        g.world.level.sectors[front.0 as usize].linecount += 1;
        if !back.is_none() && back != front {
            g.world.level.sectors[back.0 as usize].linecount += 1;
            g.world.level.totallines += 1;
        }
    }
    g.world.level.sector_lines = (0..g.world.level.numsectors).map(|_| Vec::new()).collect();
    for s in g.world.level.sectors.iter_mut() {
        s.linecount = 0;
    }
    for i in 0..g.world.level.numlines as usize {
        let (front, back) = (
            g.world.level.lines[i].frontsector,
            g.world.level.lines[i].backsector,
        );
        if !front.is_none() {
            g.world.level.sector_lines[front.0 as usize].push(LineRef(i as i64));
            g.world.level.sectors[front.0 as usize].linecount += 1;
        }
        if !back.is_none() && front != back {
            g.world.level.sector_lines[back.0 as usize].push(LineRef(i as i64));
            g.world.level.sectors[back.0 as usize].linecount += 1;
        }
    }
    for i in 0..g.world.level.numsectors as usize {
        M_ClearBox(&mut bbox);
        for j in 0..g.world.level.sector_lines[i].len() {
            let li = g.world.level.sector_lines[i][j].get(&g.world.level);
            let (v1, v2) = (li.v1.get(&g.world.level), li.v2.get(&g.world.level));
            M_AddToBox(&mut bbox, v1.x, v1.y);
            M_AddToBox(&mut bbox, v2.x, v2.y);
        }
        let mut block: i32;
        let sector = &mut g.world.level.sectors[i];
        sector.soundorg.x = (bbox[BOXRIGHT] + bbox[BOXLEFT]) / 2;
        sector.soundorg.y = (bbox[BOXTOP] + bbox[BOXBOTTOM]) / 2;
        block = (bbox[BOXTOP] - bmaporgy + 32 * FRACUNIT) >> MAPBLOCKSHIFT;
        block = if block >= bmapheight {
            bmapheight - 1
        } else {
            block
        };
        sector.blockbox[BOXTOP] = block;
        block = (bbox[BOXBOTTOM] - bmaporgy - 32 * FRACUNIT) >> MAPBLOCKSHIFT;
        block = if block < 0 { 0 } else { block };
        sector.blockbox[BOXBOTTOM] = block;
        block = (bbox[BOXRIGHT] - bmaporgx + 32 * FRACUNIT) >> MAPBLOCKSHIFT;
        block = if block >= bmapwidth {
            bmapwidth - 1
        } else {
            block
        };
        sector.blockbox[BOXRIGHT] = block;
        block = (bbox[BOXLEFT] - bmaporgx - 32 * FRACUNIT) >> MAPBLOCKSHIFT;
        block = if block < 0 { 0 } else { block };
        sector.blockbox[BOXLEFT] = block;
    }
}
fn PadRejectArray(g: &mut Sim, array: &mut [u8]) {
    let len = array.len();
    let rejectpad: [u32; 4] = [
        (((g.world.level.totallines * 4 + 3) & !3) + 24) as u32,
        0,
        50,
        0x1d4a11,
    ];
    for i in 0..len.min(16) {
        array[i] = (rejectpad[i / 4] >> ((i % 4) * 8) & 0xff) as u8;
    }
    if len > 16 {
        host_eprintln!(
            g,
            "PadRejectArray: REJECT lump too short to pad! ({} > {})",
            len,
            16
        );
        let padvalue: u32 = 0xf00;
        for b in array[16..].iter_mut() {
            *b = padvalue as u8;
        }
    }
}
fn P_LoadReject(g: &mut Sim, lumpnum: i32) {
    let minlength = ((g.world.level.numsectors * g.world.level.numsectors + 7) / 8) as usize;
    let mut d = W_LumpVec(&g.w_wad, lumpnum);
    let lumplen = d.len();
    if lumplen < minlength {
        d.resize(minlength, 0);
        PadRejectArray(g, &mut d[lumplen..]);
    }
    g.world.level.rejectmatrix = d;
}
pub fn P_SetupLevel(g: &mut GameState, episode: i32, map: i32, _playermask: i32) {
    g.world.roster.wminfo.maxfrags = 0;
    g.world.roster.totalsecret = g.world.roster.wminfo.maxfrags;
    g.world.roster.totalitems = g.world.roster.totalsecret;
    g.world.roster.totalkills = g.world.roster.totalitems;
    g.world.roster.wminfo.partime = 180;
    for i in 0..MAXPLAYERS {
        g.world.roster.players[i].itemcount = 0;
        g.world.roster.players[i].secretcount = g.world.roster.players[i].itemcount;
        g.world.roster.players[i].killcount = g.world.roster.players[i].secretcount;
    }
    g.world.roster.players[g.rules.consoleplayer].viewz = Fixed(1);
    S_Start(g);
    P_InitThinkers(&mut g.sim());
    let lumpname_s: String = if g.doomstat.gamemode == commercial {
        if map < 10 {
            ::alloc::format!("map0{}", map)
        } else {
            ::alloc::format!("map{}", map)
        }
    } else {
        ::alloc::format!(
            "E{}M{}",
            ('0' as i32 + episode) as u8 as char,
            ('0' as i32 + map) as u8 as char
        )
    };
    let lumpnum: i32 = W_GetNumForName(&g.w_wad, &lumpname_s);
    g.world.thinkers.leveltime = 0;
    P_LoadBlockMap(&mut g.sim(), lumpnum + ML_BLOCKMAP);
    P_LoadVertexes(&mut g.sim(), lumpnum + ML_VERTEXES);
    P_LoadSectors(&mut g.sim(), lumpnum + ML_SECTORS);
    P_LoadSideDefs(&mut g.sim(), lumpnum + ML_SIDEDEFS);
    P_LoadLineDefs(&mut g.sim(), lumpnum + ML_LINEDEFS);
    P_LoadSubsectors(&mut g.sim(), lumpnum + ML_SSECTORS);
    P_LoadNodes(&mut g.sim(), lumpnum + ML_NODES);
    P_LoadSegs(&mut g.sim(), lumpnum + ML_SEGS);
    P_GroupLines(&mut g.sim());
    P_LoadReject(&mut g.sim(), lumpnum + ML_REJECT);
    g.world.roster.bodyqueslot = 0;
    g.world.level.deathmatch_n = 0;
    P_LoadThings(g, lumpnum + ML_THINGS);
    if g.rules.deathmatch != 0 {
        for i in 0..MAXPLAYERS {
            if g.world.roster.playeringame[i] {
                g.world.roster.players[i].mo = MobjRef::NONE;
                G_DeathMatchSpawnPlayer(g, i);
            }
        }
    }
    g.world.respawn.iquetail = 0;
    g.world.respawn.iquehead = g.world.respawn.iquetail;
    P_SpawnSpecials(&mut g.sim());
    // R_PrecacheLevel is gone: lumps are always resident (the lump store is never purged).
}
pub fn P_Init(g: &mut GameState) {
    P_InitSwitchList(&mut g.sim());
    P_InitPicAnims(&mut g.sim());
    {
        let names = crate::info::SPRNAMES;
        R_InitSprites(g, &names);
    }
}

pub struct PSetupState {
    /// Marks lines and sectors already visited by the current traversal.
    pub validcount: i32,
    pub numvertexes: i32,
    pub vertexes: Vec<vertex_t>,
    pub numsegs: i32,
    pub segs: Vec<seg_t>,
    pub numsectors: i32,
    pub sectors: Vec<sector_t>,
    /// Lines touching each sector (the transpiled `sector.lines` array).
    pub sector_lines: Vec<Vec<LineRef>>,
    pub numsubsectors: i32,
    pub subsectors: Vec<subsector_t>,
    pub numnodes: i32,
    pub nodes: Vec<node_t>,
    pub numlines: i32,
    pub numsides: i32,
    pub sides: Vec<side_t>,
    pub totallines: i32,
    pub blockmaplump: Vec<i16>,
    pub blocklinks: Vec<MobjRef>,
    pub rejectmatrix: Vec<u8>,
    pub deathmatchstarts: [mapthing_t; 10],
    pub deathmatch_n: usize,
    pub lines: Vec<line_t>,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    pub playerstarts: [mapthing_t; 4],
}
impl PSetupState {
    pub const fn new() -> Self {
        Self {
            validcount: 1,
            bmapwidth: 0,
            bmapheight: 0,
            bmaporgx: Fixed(0),
            bmaporgy: Fixed(0),
            playerstarts: [mapthing_t {
                x: 0,
                y: 0,
                angle: 0,
                type_0: 0,
                options: 0,
            }; 4],
            numvertexes: 0,
            vertexes: Vec::new(),
            numsegs: 0,
            segs: Vec::new(),
            numsectors: 0,
            sectors: Vec::new(),
            sector_lines: Vec::new(),
            numsubsectors: 0,
            subsectors: Vec::new(),
            numnodes: 0,
            nodes: Vec::new(),
            numlines: 0,
            numsides: 0,
            sides: Vec::new(),
            totallines: 0,
            blockmaplump: Vec::new(),
            blocklinks: Vec::new(),
            rejectmatrix: Vec::new(),
            deathmatchstarts: [mapthing_t {
                x: 0,
                y: 0,
                angle: 0,
                type_0: 0,
                options: 0,
            }; 10],
            deathmatch_n: 0,
            lines: Vec::new(),
        }
    }
}

/// Reference to a sector by its index in `(g.world.level.sectors.as_ptr() as *mut sector_t)` (what `*mut sector_t` fields of lines,
/// segs, ... were). Resolve with `.ptr(&g.world.level)`.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub struct SectorRef(pub i64);
impl SectorRef {
    pub const NONE: SectorRef = SectorRef(i64::MIN);
    pub fn get(self, s: &PSetupState) -> &sector_t {
        &s.sectors[self.0 as usize]
    }
    pub fn get_mut(self, s: &mut PSetupState) -> &mut sector_t {
        &mut s.sectors[self.0 as usize]
    }
    pub fn is_none(self) -> bool {
        self == SectorRef::NONE
    }
    pub fn line(self, s: &PSetupState, i: usize) -> LineRef {
        s.sector_lines[self.0 as usize][i]
    }
}

macro_rules! geom_ref {
    ($name:ident, $ty:ty, $base:ident) => {
        /// Index of an element of `g.world.level.$base` (replaces a `*mut` into that array).
        #[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
        pub struct $name(pub i64);
        impl $name {
            pub const NONE: $name = $name(i64::MIN);
            #[allow(dead_code)] // not every handle type is tested for "none"
            pub fn is_none(self) -> bool {
                self == $name::NONE
            }
        }
    };
}
geom_ref!(VertexRef, vertex_t, vertexes);
impl VertexRef {
    pub fn get(self, s: &PSetupState) -> &vertex_t {
        &s.vertexes[self.0 as usize]
    }
}
geom_ref!(LineRef, line_t, lines);
impl LineRef {
    pub fn get(self, s: &PSetupState) -> &line_t {
        &s.lines[self.0 as usize]
    }
    pub fn get_mut(self, s: &mut PSetupState) -> &mut line_t {
        &mut s.lines[self.0 as usize]
    }
}
geom_ref!(SideRef, side_t, sides);
impl SideRef {
    pub fn get(self, s: &PSetupState) -> &side_t {
        &s.sides[self.0 as usize]
    }
}
geom_ref!(SubsectorRef, subsector_t, subsectors);
geom_ref!(SegRef, seg_t, segs);
impl SegRef {
    pub fn get(self, s: &PSetupState) -> &seg_t {
        &s.segs[self.0 as usize]
    }
}
impl SubsectorRef {
    pub fn get(self, s: &PSetupState) -> &subsector_t {
        &s.subsectors[self.0 as usize]
    }
}

#[macro_export]
macro_rules! arr_ref {
    ($name:ident, $ty:ty, $st:ty, $field:ident, $idx:ty) => {
        /// Index into `$field` (replaces a `*mut` into that array).
        #[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
        pub struct $name(pub $idx);
        impl $name {
            /// 0 = none, otherwise index + 1 (so zeroed structs hold no reference).
            pub const NONE: $name = $name(0);
            pub fn from_index(i: $idx) -> $name {
                $name(i.wrapping_add(1))
            }
            pub fn index(self) -> $idx {
                self.0.wrapping_sub(1)
            }
            #[allow(dead_code)] // not every handle type is tested for "none"
            pub fn is_none(self) -> bool {
                self == $name::NONE
            }
        }
    };
}
