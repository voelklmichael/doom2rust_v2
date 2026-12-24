//! Level loading: vertices, sectors, lines, nodes, blockmap (C: p_setup.c).
use crate::g_game::death_match_spawn_player;
use crate::game::GameState;
use crate::i_system::memory_value;
use crate::m_bbox::{add_to_box, clear_box};
use crate::p_mobj::spawn_map_thing;
use crate::p_spec::{init_pic_anims, spawn_specials};
use crate::p_switch::init_switch_list;
use crate::p_tick::init_thinkers;
use crate::prelude::*;
use crate::r_data::{flat_num_for_name, texture_num_for_name};
use crate::r_things::init_sprites;
use crate::s_sound::music_of_level;
use crate::sim::AsSim;
use crate::sim::Sim;
use crate::types::MobjRef;
use crate::types::SpecialRef;
use crate::types::*;
use serde::{Deserialize, Serialize};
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
fn lump_count(w_wad: &crate::w_wad::Wad, lump: usize, size: usize) -> (Vec<u8>, usize) {
    let d = w_wad.lump_vec(lump);
    let n = d.len() / size;
    (d, n)
}
pub fn load_vertexes(g: &mut Sim, lump: usize) {
    let (d, n) = lump_count(g.w_wad, lump, 4);
    g.world.level.numvertexes = n;
    g.world.level.vertexes = (0..n)
        .map(|i| Vertex {
            x: Fixed::from_map(rd16(&d, i * 4)),
            y: Fixed::from_map(rd16(&d, i * 4 + 2)),
        })
        .collect();
}
/// The sector vanilla Doom read from the (emulated DOS) memory at address 0 when a seg's back side was out of range.
fn null_sector() -> Sector {
    let mut s = Sector {
        floorheight: Fixed(0),
        ceilingheight: Fixed(0),
        floorpic: 0,
        ceilingpic: 0,
        lightlevel: 0,
        special: SectorSpecial::NONE,
        tag: 0,
        soundtraversed: 0,
        soundtarget: MobjRef::NONE,
        blockbox: [0; 4],
        soundorg: SoundPoint {
            x: Fixed(0),
            y: Fixed(0),
        },
        validcount: 0,
        thinglist: MobjRef::NONE,
        specialdata: SpecialRef::NONE,
        linecount: 0,
    };
    s.floorheight = Fixed((memory_value(0, 4)) as i32);
    s.ceilingheight = Fixed((memory_value(4, 4)) as i32);
    s
}
pub fn load_segs(g: &mut Sim, lump: usize) {
    let (d, n) = lump_count(g.w_wad, lump, 12);
    g.world.level.numsegs = n;
    let mut segs: Vec<Seg> = vec![Seg::default(); n];
    for (i, li) in segs.iter_mut().enumerate() {
        let o = i * 12;
        li.v1 = VertexRef(rd16(&d, o) as usize);
        li.v2 = VertexRef(rd16(&d, o + 2) as usize);
        li.angle = Angle(((rd16(&d, o + 4) as i32) << 16) as u32);
        li.offset = Fixed::from_map(rd16(&d, o + 10));
        let linedef = rd16(&d, o + 6) as usize;
        let side = rd16(&d, o + 8) as i32;
        let ldef = &g.world.level.lines[linedef];
        li.linedef = LineRef(linedef);
        li.sidedef = SideRef(ldef.side(side as usize));
        li.frontsector = g.world.level.sides[ldef.side(side as usize)].sector;
        if ldef.flags.intersects(LineFlags::TWOSIDED) {
            let back = ldef.sidenum[(side ^ 1) as usize].filter(|&n| n < g.world.level.numsides);
            if let Some(back) = back {
                li.backsector = g.world.level.sides[back].sector;
            } else {
                // the "null sector" lives one past the level's sectors
                if g.world.level.sectors.len() == g.world.level.numsectors {
                    let ns = null_sector();
                    g.world.level.sectors.push(ns);
                }
                li.backsector = SectorRef(g.world.level.numsectors);
            }
        } else {
            li.backsector = SectorRef::NONE;
        }
    }
    g.world.level.segs = segs;
}
pub fn load_subsectors(g: &mut Sim, lump: usize) {
    let (d, n) = lump_count(g.w_wad, lump, 4);
    g.world.level.numsubsectors = n;
    let mut v: Vec<Subsector> = vec![Subsector::default(); n];
    for (i, ss) in v.iter_mut().enumerate() {
        ss.numlines = rd16(&d, i * 4);
        ss.firstline = rd16(&d, i * 4 + 2);
    }
    g.world.level.subsectors = v;
}
pub fn load_sectors(g: &mut Sim, lump: usize) {
    let (d, n) = lump_count(g.w_wad, lump, 26);
    g.world.level.numsectors = n;
    let mut v: Vec<Sector> = vec![Sector::default(); n];
    for (i, ss) in v.iter_mut().enumerate() {
        let o = i * 26;
        ss.floorheight = Fixed::from_map(rd16(&d, o));
        ss.ceilingheight = Fixed::from_map(rd16(&d, o + 2));
        ss.floorpic = flat_num_for_name(g, &rdname(&d, o + 4));
        ss.ceilingpic = flat_num_for_name(g, &rdname(&d, o + 12));
        ss.lightlevel = rd16i(&d, o + 20);
        ss.special = SectorSpecial(rd16i(&d, o + 22));
        ss.tag = rd16i(&d, o + 24);
        ss.thinglist = MobjRef::NONE;
    }
    g.world.level.sectors = v;
}
pub fn load_nodes(g: &mut Sim, lump: usize) {
    let (d, n) = lump_count(g.w_wad, lump, 28);
    g.world.level.numnodes = n;
    let mut v: Vec<Node> = vec![Node::default(); n];
    for (i, no) in v.iter_mut().enumerate() {
        let o = i * 28;
        no.x = Fixed::from_map(rd16(&d, o));
        no.y = Fixed::from_map(rd16(&d, o + 2));
        no.dx = Fixed::from_map(rd16(&d, o + 4));
        no.dy = Fixed::from_map(rd16(&d, o + 6));
        for j in 0..2 {
            no.children[j] =
                usize::from(u16::from_le_bytes(rd16(&d, o + 24 + j * 2).to_le_bytes()));
            for (k, v) in no.bbox[j].iter_mut().enumerate() {
                *v = Fixed::from_map(rd16(&d, o + 8 + j * 8 + k * 2));
            }
        }
    }
    g.world.level.nodes = v;
}
pub fn load_things(g: &mut GameState, lump: usize) {
    let (d, numthings) = lump_count(g.sim().w_wad, lump, 10);
    for i in 0..numthings {
        let o = i * 10;
        let spawnthing = Mapthing {
            x: rd16(&d, o),
            y: rd16(&d, o + 2),
            angle: rd16i(&d, o + 4),
            type_0: rd16i(&d, o + 6),
            options: rd16i(&d, o + 8),
        };
        // Doom 1 (non-commercial): Doom 2 only monsters are not spawned, and loading stops there.
        if g.doomstat.gamemode != GameMode::Commercial
            && matches!(
                spawnthing.type_0,
                64 | 88 | 89 | 69 | 67 | 71 | 65 | 66 | 68 | 84
            )
        {
            break;
        }
        spawn_map_thing(g, spawnthing);
    }
}
pub fn load_line_defs(g: &mut Sim, lump: usize) {
    let (d, n) = lump_count(g.w_wad, lump, 14);
    g.world.level.numlines = n;
    let mut v: Vec<Line> = vec![Line::default(); n];
    for (i, ld) in v.iter_mut().enumerate() {
        let o = i * 14;
        ld.flags = LineFlags::from_bits_retain(rd16i(&d, o + 4));
        ld.special = LineSpecial(rd16i(&d, o + 6));
        ld.tag = rd16i(&d, o + 8);
        ld.v1 = VertexRef(rd16(&d, o) as usize);
        ld.v2 = VertexRef(rd16(&d, o + 2) as usize);
        let v1 = g.world.level.vertexes[rd16(&d, o) as usize];
        let v2 = g.world.level.vertexes[rd16(&d, o + 2) as usize];
        ld.dx = v2.x - v1.x;
        ld.dy = v2.y - v1.y;
        if ld.dx == Fixed(0) {
            ld.slopetype = Slopetype::Vertical;
        } else if ld.dy == Fixed(0) {
            ld.slopetype = Slopetype::Horizontal;
        } else if (ld.dy / ld.dx) > Fixed(0) {
            ld.slopetype = Slopetype::Positive;
        } else {
            ld.slopetype = Slopetype::Negative;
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
pub fn load_side_defs(g: &mut Sim, lump: usize) {
    let (d, n) = lump_count(g.w_wad, lump, 30);
    g.world.level.numsides = n;
    let mut v: Vec<Side> = vec![Side::default(); n];
    for (i, sd) in v.iter_mut().enumerate() {
        let o = i * 30;
        sd.textureoffset = Fixed::from_map(rd16(&d, o));
        sd.rowoffset = Fixed::from_map(rd16(&d, o + 2));
        sd.toptexture = texture_num_for_name(g.assets, &rdname(&d, o + 4));
        sd.bottomtexture = texture_num_for_name(g.assets, &rdname(&d, o + 12));
        sd.midtexture = texture_num_for_name(g.assets, &rdname(&d, o + 20));
        sd.sector = SectorRef(rd16(&d, o + 28) as usize);
    }
    g.world.level.sides = v;
}
pub fn load_block_map(g: &mut Sim, lump: usize) {
    let d = g.w_wad.lump_vec(lump);
    g.world.level.blockmaplump = (0..d.len() / 2).map(|i| rd16(&d, i * 2)).collect();
    let h = |i: usize| g.world.level.blockmaplump.get(i).copied().unwrap_or(0);
    let (ox, oy, w, ht) = (h(0), h(1), h(2), h(3));
    g.world.level.bmaporgx = Fixed::from_map(ox);
    g.world.level.bmaporgy = Fixed::from_map(oy);
    g.world.level.bmapwidth = w as i32;
    g.world.level.bmapheight = ht as i32;
    g.world.level.blocklinks = vec![
        MobjRef::NONE;
        (g.world.level.bmapwidth as usize)
            * (g.world.level.bmapheight as usize)
    ];
}
pub fn group_lines(g: &mut Sim) {
    let mut bbox: [Fixed; 4] = [Fixed(0); 4];
    let (bmaporgx, bmaporgy, bmapwidth, bmapheight) = (
        g.world.level.bmaporgx,
        g.world.level.bmaporgy,
        g.world.level.bmapwidth,
        g.world.level.bmapheight,
    );
    for i in 0..g.world.level.subsectors.len() {
        let seg = g.world.level.segs[g.world.level.subsectors[i].firstline as usize];
        g.world.level.subsectors[i].sector = g.world.level[seg.sidedef].sector;
    }
    g.world.level.totallines = 0;
    for i in 0..g.world.level.numlines {
        let (front, back) = (
            g.world.level.lines[i].frontsector,
            g.world.level.lines[i].backsector,
        );
        g.world.level.totallines += 1;
        g.world.level.sectors[front.0].linecount += 1;
        if !back.is_none() && back != front {
            g.world.level.sectors[back.0].linecount += 1;
            g.world.level.totallines += 1;
        }
    }
    g.world.level.sector_lines = (0..g.world.level.numsectors).map(|_| Vec::new()).collect();
    for s in g.world.level.sectors.iter_mut() {
        s.linecount = 0;
    }
    for i in 0..g.world.level.numlines {
        let (front, back) = (
            g.world.level.lines[i].frontsector,
            g.world.level.lines[i].backsector,
        );
        if !front.is_none() {
            g.world.level.sector_lines[front.0].push(LineRef(i));
            g.world.level.sectors[front.0].linecount += 1;
        }
        if !back.is_none() && front != back {
            g.world.level.sector_lines[back.0].push(LineRef(i));
            g.world.level.sectors[back.0].linecount += 1;
        }
    }
    for i in 0..g.world.level.numsectors {
        clear_box(&mut bbox);
        for j in 0..g.world.level.sector_lines[i].len() {
            let li = &g.world.level[g.world.level.sector_lines[i][j]];
            let (v1, v2) = (&g.world.level[li.v1], &g.world.level[li.v2]);
            add_to_box(&mut bbox, v1.x, v1.y);
            add_to_box(&mut bbox, v2.x, v2.y);
        }
        let sector = &mut g.world.level.sectors[i];
        sector.soundorg.x = (bbox[BOXRIGHT] + bbox[BOXLEFT]) / 2;
        sector.soundorg.y = (bbox[BOXTOP] + bbox[BOXBOTTOM]) / 2;
        let mut block: i32 = (bbox[BOXTOP] - bmaporgy + 32 * FRACUNIT) >> MAPBLOCKSHIFT;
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
fn pad_reject_array(g: &mut Sim, array: &mut [u8]) {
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
fn load_reject(g: &mut Sim, lumpnum: usize) {
    let minlength = (g.world.level.numsectors * g.world.level.numsectors).div_ceil(8);
    let mut d = g.w_wad.lump_vec(lumpnum);
    let lumplen = d.len();
    if lumplen < minlength {
        d.resize(minlength, 0);
        pad_reject_array(g, &mut d[lumplen..]);
    }
    g.world.level.rejectmatrix = d;
}
pub fn setup_level(g: &mut GameState, episode: usize, map: usize, _playermask: i32) {
    g.world.roster.wminfo.maxfrags = 0;
    g.world.roster.totalsecret = g.world.roster.wminfo.maxfrags;
    g.world.roster.totalitems = g.world.roster.totalsecret;
    g.world.roster.totalkills = g.world.roster.totalitems;
    g.world.roster.wminfo.partime = 180;
    for player in &mut g.world.roster.players {
        player.itemcount = 0;
        player.secretcount = 0;
        player.killcount = 0;
    }
    g.world.roster.players[g.rules.consoleplayer].viewz = Fixed(1);
    g.cues
        .level_music(music_of_level(&g.rules, g.doomstat.gamemode));
    init_thinkers(&mut g.sim().world.thinkers);
    let lumpname_s: String = if g.doomstat.gamemode == GameMode::Commercial {
        if map < 10 {
            ::alloc::format!("map0{}", map)
        } else {
            ::alloc::format!("map{}", map)
        }
    } else {
        ::alloc::format!("E{}M{}", episode, map)
    };
    let lumpnum: usize = g.w_wad.get_num_for_name(&lumpname_s);
    g.world.thinkers.leveltime = 0;
    load_block_map(&mut g.sim(), lumpnum + ML_BLOCKMAP);
    load_vertexes(&mut g.sim(), lumpnum + ML_VERTEXES);
    load_sectors(&mut g.sim(), lumpnum + ML_SECTORS);
    load_side_defs(&mut g.sim(), lumpnum + ML_SIDEDEFS);
    load_line_defs(&mut g.sim(), lumpnum + ML_LINEDEFS);
    load_subsectors(&mut g.sim(), lumpnum + ML_SSECTORS);
    load_nodes(&mut g.sim(), lumpnum + ML_NODES);
    load_segs(&mut g.sim(), lumpnum + ML_SEGS);
    group_lines(&mut g.sim());
    load_reject(&mut g.sim(), lumpnum + ML_REJECT);
    g.world.roster.bodyqueslot = 0;
    g.world.level.deathmatch_n = 0;
    load_things(g, lumpnum + ML_THINGS);
    if g.rules.deathmatch != 0 {
        for i in 0..MAXPLAYERS {
            if g.world.roster.playeringame[i] {
                g.world.roster.players[i].mo = MobjRef::NONE;
                death_match_spawn_player(g, i);
            }
        }
    }
    g.world.respawn.iquetail = 0;
    g.world.respawn.iquehead = g.world.respawn.iquetail;
    spawn_specials(&mut g.sim());
    // R_PrecacheLevel is gone: lumps are always resident (the lump store is never purged).
}
pub fn p_init(g: &mut GameState) {
    init_switch_list(&mut g.sim());
    init_pic_anims(&mut g.sim());
    {
        let names = crate::info::SPRNAMES;
        init_sprites(g, &names);
    }
}

pub struct Level {
    /// Marks lines and sectors already visited by the current traversal.
    pub validcount: i32,
    pub numvertexes: usize,
    pub vertexes: Vec<Vertex>,
    pub numsegs: usize,
    pub segs: Vec<Seg>,
    pub numsectors: usize,
    pub sectors: Vec<Sector>,
    /// Lines touching each sector (the transpiled `sector.lines` array).
    pub sector_lines: Vec<Vec<LineRef>>,
    pub numsubsectors: usize,
    pub subsectors: Vec<Subsector>,
    pub numnodes: usize,
    pub nodes: Vec<Node>,
    pub numlines: usize,
    pub numsides: usize,
    pub sides: Vec<Side>,
    pub totallines: usize,
    pub blockmaplump: Vec<i16>,
    pub blocklinks: Vec<MobjRef>,
    pub rejectmatrix: Vec<u8>,
    pub deathmatchstarts: [Mapthing; 10],
    pub deathmatch_n: usize,
    pub lines: Vec<Line>,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    pub playerstarts: [Mapthing; 4],
}
impl Level {
    pub const fn new() -> Self {
        Self {
            validcount: 1,
            bmapwidth: 0,
            bmapheight: 0,
            bmaporgx: Fixed(0),
            bmaporgy: Fixed(0),
            playerstarts: [Mapthing {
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
            deathmatchstarts: [Mapthing {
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
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct SectorRef(pub usize);
impl SectorRef {
    pub const NONE: SectorRef = SectorRef(usize::MAX);
    pub fn is_none(self) -> bool {
        self == SectorRef::NONE
    }
    pub fn line(self, s: &Level, i: usize) -> LineRef {
        s.sector_lines[self.0][i]
    }
}
impl core::ops::Index<SectorRef> for Level {
    type Output = Sector;
    fn index(&self, r: SectorRef) -> &Sector {
        &self.sectors[r.0]
    }
}
impl core::ops::IndexMut<SectorRef> for Level {
    fn index_mut(&mut self, r: SectorRef) -> &mut Sector {
        &mut self.sectors[r.0]
    }
}

macro_rules! geom_ref {
    ($name:ident, $ty:ty, $base:ident) => {
        /// Index of an element of `g.world.level.$base` (replaces a `*mut` into that array).
        #[derive(
            Copy, Clone, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize,
        )]
        pub struct $name(pub usize);
        impl $name {
            pub const NONE: $name = $name(usize::MAX);
            #[allow(dead_code)] // not every handle type is tested for "none"
            pub fn is_none(self) -> bool {
                self == $name::NONE
            }
        }
    };
}
geom_ref!(VertexRef, Vertex, vertexes);
impl core::ops::Index<VertexRef> for Level {
    type Output = Vertex;
    fn index(&self, r: VertexRef) -> &Vertex {
        &self.vertexes[r.0]
    }
}
impl core::ops::IndexMut<VertexRef> for Level {
    fn index_mut(&mut self, r: VertexRef) -> &mut Vertex {
        &mut self.vertexes[r.0]
    }
}
geom_ref!(LineRef, Line, lines);
impl core::ops::Index<LineRef> for Level {
    type Output = Line;
    fn index(&self, r: LineRef) -> &Line {
        &self.lines[r.0]
    }
}
impl core::ops::IndexMut<LineRef> for Level {
    fn index_mut(&mut self, r: LineRef) -> &mut Line {
        &mut self.lines[r.0]
    }
}
geom_ref!(SideRef, Side, sides);
impl core::ops::Index<SideRef> for Level {
    type Output = Side;
    fn index(&self, r: SideRef) -> &Side {
        &self.sides[r.0]
    }
}
impl core::ops::IndexMut<SideRef> for Level {
    fn index_mut(&mut self, r: SideRef) -> &mut Side {
        &mut self.sides[r.0]
    }
}
geom_ref!(SubsectorRef, Subsector, subsectors);
geom_ref!(SegRef, Seg, segs);
impl core::ops::Index<SegRef> for Level {
    type Output = Seg;
    fn index(&self, r: SegRef) -> &Seg {
        &self.segs[r.0]
    }
}
impl core::ops::IndexMut<SegRef> for Level {
    fn index_mut(&mut self, r: SegRef) -> &mut Seg {
        &mut self.segs[r.0]
    }
}
impl core::ops::Index<SubsectorRef> for Level {
    type Output = Subsector;
    fn index(&self, r: SubsectorRef) -> &Subsector {
        &self.subsectors[r.0]
    }
}
impl core::ops::IndexMut<SubsectorRef> for Level {
    fn index_mut(&mut self, r: SubsectorRef) -> &mut Subsector {
        &mut self.subsectors[r.0]
    }
}

#[macro_export]
macro_rules! arr_ref {
    ($name:ident, $ty:ty, $st:ty, $field:ident, $idx:ty) => {
        /// Index into `$field` (replaces a `*mut` into that array).
        #[derive(
            Copy, Clone, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize,
        )]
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

#[derive(Copy, Clone, Default)]
pub struct Subsector {
    pub sector: SectorRef,
    pub numlines: i16,
    pub firstline: i16,
}
#[derive(Copy, Clone, Default)]
pub struct Sector {
    pub floorheight: Fixed,
    pub ceilingheight: Fixed,
    pub floorpic: usize,
    pub ceilingpic: usize,
    pub lightlevel: i32,
    pub special: SectorSpecial,
    pub tag: i32,
    pub soundtraversed: i32,
    pub soundtarget: MobjRef,
    pub blockbox: [i32; 4],
    pub soundorg: SoundPoint,
    pub validcount: i32,
    pub thinglist: MobjRef,
    pub specialdata: SpecialRef,
    pub linecount: usize,
}
#[derive(Copy, Clone)]
pub struct Vertex {
    pub x: Fixed,
    pub y: Fixed,
}
#[derive(Copy, Clone, Default)]
pub struct SoundPoint {
    pub x: Fixed,
    pub y: Fixed,
}
#[derive(Copy, Clone, Default)]
pub struct Side {
    pub textureoffset: Fixed,
    pub rowoffset: Fixed,
    pub toptexture: usize,
    pub bottomtexture: usize,
    pub midtexture: usize,
    pub sector: SectorRef,
}
pub const ML_BLOCKMAP: usize = 10;
pub const ML_REJECT: usize = 9;
pub const ML_SECTORS: usize = 8;
pub const ML_NODES: usize = 7;
pub const ML_SSECTORS: usize = 6;
pub const ML_SEGS: usize = 5;
pub const ML_VERTEXES: usize = 4;
pub const ML_SIDEDEFS: usize = 3;
pub const ML_LINEDEFS: usize = 2;
pub const ML_THINGS: usize = 1;
#[derive(Copy, Clone, Default)]
pub struct Seg {
    pub v1: VertexRef,
    pub v2: VertexRef,
    pub offset: Fixed,
    pub angle: Angle,
    pub sidedef: SideRef,
    pub linedef: LineRef,
    pub frontsector: crate::p_setup::SectorRef,
    pub backsector: crate::p_setup::SectorRef,
}

impl Level {
    /// A line outside the level's lines (index `numlines`) holding `l`, for the engine's "fake" trigger lines
    /// (`junk` in vanilla); only its `tag` is used.
    pub fn scratch_line(&mut self, l: Line) -> LineRef {
        let n = self.numlines;
        if self.lines.len() <= n {
            self.lines.push(l);
        } else {
            self.lines[n] = l;
        }
        LineRef(n)
    }
}
