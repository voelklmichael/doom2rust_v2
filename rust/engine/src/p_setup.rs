//! Level loading: vertices, sectors, lines, nodes, blockmap (C: p_setup.c).
use crate::error::DoomError;
use crate::g_game::death_match_spawn_player;
use crate::game::GameState;
use crate::i_system::memory_value;
use crate::m_bbox::{add_to_box, clear_box};
use crate::p_mobj::spawn_map_thing;
use crate::p_spec::spawn_specials;
use crate::p_tick::init_thinkers;
use crate::prelude::*;
use crate::r_data::Assets;
use crate::r_things::init_sprites;
use crate::s_sound::music_of_level;
use crate::sim::AsSim;
use crate::types::*;
use crate::w_wad::{Wad, name8};

/// One entry of a map lump; fields are found by their offset.
struct Record<'a>(&'a [u8]);
impl Record<'_> {
    fn short(&self, at: usize) -> i16 {
        i16::from_le_bytes([self.0[at], self.0[at + 1]])
    }
    fn int(&self, at: usize) -> i32 {
        self.short(at) as i32
    }
    fn fixed(&self, at: usize) -> Fixed {
        Fixed::from_map(self.short(at))
    }
    /// A negative number becomes an index that nothing has.
    fn index(&self, at: usize) -> usize {
        self.short(at) as usize
    }
    fn name(&self, at: usize) -> String {
        let mut name = [0; 8];
        name.copy_from_slice(&self.0[at..at + 8]);
        name8(&name)
    }
}
/// The entries of a map lump that are `size` bytes long.
fn records(lump: &[u8], size: usize) -> impl Iterator<Item = Record<'_>> {
    lump.chunks_exact(size).map(Record)
}

/// Element `index` of a part of the map, or an error that says what the map lacks.
fn part<'a, T>(all: &'a [T], index: usize, what: &'static str) -> Result<&'a T, DoomError> {
    all.get(index)
        .ok_or(DoomError::BadMapReference { what, index })
}

fn load_vertexes(lump: &[u8]) -> Vec<Vertex> {
    records(lump, 4)
        .map(|r| Vertex {
            x: r.fixed(0),
            y: r.fixed(2),
        })
        .collect()
}

fn load_sectors(lump: &[u8], wad: &Wad, assets: &Assets) -> Result<Vec<Sector>, DoomError> {
    records(lump, 26)
        .map(|r| {
            Ok(Sector {
                floorheight: r.fixed(0),
                ceilingheight: r.fixed(2),
                floorpic: assets.flat(wad, &r.name(4))?,
                ceilingpic: assets.flat(wad, &r.name(12))?,
                lightlevel: r.int(20),
                special: SectorSpecial(r.int(22)),
                tag: r.int(24),
                ..Sector::default()
            })
        })
        .collect()
}

fn load_sides(lump: &[u8], assets: &Assets) -> Result<Vec<Side>, DoomError> {
    records(lump, 30)
        .map(|r| {
            Ok(Side {
                textureoffset: r.fixed(0),
                rowoffset: r.fixed(2),
                toptexture: assets.texture(&r.name(4))?,
                bottomtexture: assets.texture(&r.name(12))?,
                midtexture: assets.texture(&r.name(20))?,
                sector: SectorRef(r.index(28)),
            })
        })
        .collect()
}

fn load_nodes(lump: &[u8]) -> Vec<Node> {
    records(lump, 28)
        .map(|r| Node {
            x: r.fixed(0),
            y: r.fixed(2),
            dx: r.fixed(4),
            dy: r.fixed(6),
            bbox: [0, 1].map(|child| [0, 1, 2, 3].map(|side| r.fixed(8 + child * 8 + side * 2))),
            children: [24, 26].map(|at| r.short(at) as u16 as usize),
        })
        .collect()
}

/// The sector vanilla Doom read from the (emulated DOS) memory at address 0 when a seg's back side was out of range.
fn null_sector() -> Sector {
    Sector {
        floorheight: Fixed(memory_value(0, 4) as i32),
        ceilingheight: Fixed(memory_value(4, 4) as i32),
        ..Sector::default()
    }
}

/// Orders the two ends of a line on one axis.
fn span(a: Fixed, b: Fixed) -> (Fixed, Fixed) {
    if a < b { (a, b) } else { (b, a) }
}

impl Level {
    /// Loads the map whose name is that of lump `map`, without its things.
    fn load(
        wad: &Wad,
        assets: &Assets,
        host: &mut dyn crate::host::Host,
        map: usize,
    ) -> Result<Level, DoomError> {
        let mut level = Level::new();
        level.load_block_map(wad.read(map + ML_BLOCKMAP)?);
        level.vertexes = load_vertexes(wad.read(map + ML_VERTEXES)?);
        level.sectors = load_sectors(wad.read(map + ML_SECTORS)?, wad, assets)?;
        level.numsectors = level.sectors.len();
        level.sides = load_sides(wad.read(map + ML_SIDEDEFS)?, assets)?;
        level.load_lines(wad.read(map + ML_LINEDEFS)?)?;
        level.nodes = load_nodes(wad.read(map + ML_NODES)?);
        level.load_segs(wad.read(map + ML_SEGS)?)?;
        level.load_subsectors(wad.read(map + ML_SSECTORS)?)?;
        level.group_lines();
        level.load_reject(wad.read(map + ML_REJECT)?, host);
        Ok(level)
    }

    fn load_block_map(&mut self, lump: &[u8]) {
        self.blockmaplump = records(lump, 2).map(|r| r.short(0)).collect();
        let word = |i: usize| self.blockmaplump.get(i).copied().unwrap_or(0);
        self.bmaporgx = Fixed::from_map(word(0));
        self.bmaporgy = Fixed::from_map(word(1));
        self.bmapwidth = word(2) as i32;
        self.bmapheight = word(3) as i32;
        self.blocklinks = vec![None; self.bmapwidth as usize * self.bmapheight as usize];
    }

    fn load_lines(&mut self, lump: &[u8]) -> Result<(), DoomError> {
        for (i, r) in records(lump, 14).enumerate() {
            let (v1, v2) = (r.index(0), r.index(2));
            let a = *part(&self.vertexes, v1, "vertex")?;
            let b = *part(&self.vertexes, v2, "vertex")?;
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let slopetype = if dx == Fixed(0) {
                Slopetype::Vertical
            } else if dy == Fixed(0) {
                Slopetype::Horizontal
            } else if (dy / dx) > Fixed(0) {
                Slopetype::Positive
            } else {
                Slopetype::Negative
            };
            let mut bbox = [Fixed(0); 4];
            (bbox[BOXLEFT], bbox[BOXRIGHT]) = span(a.x, b.x);
            (bbox[BOXBOTTOM], bbox[BOXTOP]) = span(a.y, b.y);

            // -1: nothing there
            let sidenum = [10, 12].map(|at| (r.short(at) >= 0).then(|| r.index(at)));
            let front = sidenum[0].ok_or(DoomError::OneSidedLine(i))?;
            let backsector = match sidenum[1] {
                Some(back) => Some(self.sector_of_side(back)?),
                None => None,
            };
            let line = Line {
                v1: VertexRef(v1),
                v2: VertexRef(v2),
                dx,
                dy,
                flags: LineFlags::from_bits_retain(r.int(4)),
                special: LineSpecial(r.int(6)),
                tag: r.int(8),
                sidenum,
                bbox,
                slopetype,
                frontsector: self.sector_of_side(front)?,
                backsector,
                validcount: 0,
            };
            self.lines.push(line);
        }
        self.numlines = self.lines.len();
        Ok(())
    }

    fn sector_of_side(&self, side: usize) -> Result<SectorRef, DoomError> {
        let sector = part(&self.sides, side, "side")?.sector;
        part(&self.sectors, sector.0, "sector")?;
        Ok(sector)
    }

    fn load_segs(&mut self, lump: &[u8]) -> Result<(), DoomError> {
        for r in records(lump, 12) {
            let linedef = r.index(6);
            let line = part(&self.lines, linedef, "line")?;
            let side = r.index(8) & 1;
            let sidedef = line.sidenum[side].ok_or(DoomError::BadMapReference {
                what: "the back side of line",
                index: linedef,
            })?;
            let back = line.sidenum[side ^ 1].filter(|&back| back < self.sides.len());
            let backsector = if !line.flags.intersects(LineFlags::TWOSIDED) {
                None
            } else if let Some(back) = back {
                Some(self.sides[back].sector)
            } else {
                // the "null sector" lives one past the level's sectors
                if self.sectors.len() == self.numsectors {
                    self.sectors.push(null_sector());
                }
                Some(SectorRef(self.numsectors))
            };
            let seg = Seg {
                v1: VertexRef(r.index(0)),
                v2: VertexRef(r.index(2)),
                angle: Angle((r.int(4) << 16) as u32),
                offset: r.fixed(10),
                linedef: LineRef(linedef),
                sidedef: SideRef(sidedef),
                frontsector: self.sector_of_side(sidedef)?,
                backsector,
            };
            self.segs.push(seg);
        }
        Ok(())
    }

    fn load_subsectors(&mut self, lump: &[u8]) -> Result<(), DoomError> {
        for r in records(lump, 4) {
            let first = part(&self.segs, r.index(2), "seg")?;
            self.subsectors.push(Subsector {
                sector: self[first.sidedef].sector,
                numlines: r.short(0),
                firstline: r.short(2),
            });
        }
        Ok(())
    }

    /// Finds the lines around each sector, and from them its middle and the blocks it covers.
    fn group_lines(&mut self) {
        self.sector_lines = vec![Vec::new(); self.numsectors];
        for (i, line) in self.lines.iter().enumerate() {
            self.sector_lines[line.frontsector.0].push(LineRef(i));
            if let Some(back) = line.backsector.filter(|&back| back != line.frontsector) {
                self.sector_lines[back.0].push(LineRef(i));
            }
        }
        for i in 0..self.numsectors {
            let mut bbox = [Fixed(0); 4];
            clear_box(&mut bbox);
            for &line in &self.sector_lines[i] {
                for vertex in [self[line].v1, self[line].v2] {
                    add_to_box(&mut bbox, self[vertex].x, self[vertex].y);
                }
            }
            let margin = 32 * FRACUNIT;
            let column = |x: Fixed| (x - self.bmaporgx) >> MAPBLOCKSHIFT;
            let row = |y: Fixed| (y - self.bmaporgy) >> MAPBLOCKSHIFT;
            let mut blockbox = [0; 4];
            blockbox[BOXTOP] = row(bbox[BOXTOP] + margin).min(self.bmapheight - 1);
            blockbox[BOXBOTTOM] = row(bbox[BOXBOTTOM] - margin).max(0);
            blockbox[BOXRIGHT] = column(bbox[BOXRIGHT] + margin).min(self.bmapwidth - 1);
            blockbox[BOXLEFT] = column(bbox[BOXLEFT] - margin).max(0);

            let sector = &mut self.sectors[i];
            sector.blockbox = blockbox;
            sector.soundorg = SoundPoint {
                x: (bbox[BOXRIGHT] + bbox[BOXLEFT]) / 2,
                y: (bbox[BOXTOP] + bbox[BOXBOTTOM]) / 2,
            };
        }
    }

    fn load_reject(&mut self, lump: &[u8], host: &mut dyn crate::host::Host) {
        self.rejectmatrix = lump.to_vec();
        let size = (self.numsectors * self.numsectors).div_ceil(8);
        if lump.len() >= size {
            return;
        }
        // the memory that followed a too short lump in vanilla: a heap block header, then unused bytes
        let totallines: usize = self.sector_lines.iter().map(Vec::len).sum();
        let header = [((totallines * 4 + 3) & !3) + 24, 0, 50, 0x1d4a11];
        let header = header.iter().flat_map(|&word| (word as u32).to_le_bytes());
        let missing = size - lump.len();
        self.rejectmatrix.extend(header.take(missing));
        self.rejectmatrix.resize(size, 0);
        if missing > 16 {
            host.eprint(&::alloc::format!(
                "PadRejectArray: REJECT lump too short to pad! ({missing} > 16)\n"
            ));
        }
    }
}

fn load_things(g: &mut GameState, map: usize) -> Result<(), DoomError> {
    let lump = g.w_wad.read(map + ML_THINGS)?.to_vec();
    for r in records(&lump, 10) {
        let thing = Mapthing {
            x: r.short(0),
            y: r.short(2),
            angle: r.int(4),
            kind: r.int(6),
            options: r.int(8),
        };
        // Doom 1 (non-commercial): Doom 2 only monsters are not spawned, and loading stops there.
        if g.doomstat.gamemode != GameMode::Commercial
            && matches!(thing.kind, 64..=69 | 71 | 84 | 88 | 89)
        {
            break;
        }
        spawn_map_thing(g, thing)?;
    }
    Ok(())
}

/// Loads the level that the rules name, and puts everything in it.
pub fn setup_level(g: &mut GameState) -> Result<(), DoomError> {
    let roster = &mut g.world.roster;
    roster.totalkills = 0;
    roster.totalitems = 0;
    roster.totalsecret = 0;
    roster.wminfo.maxfrags = 0;
    roster.wminfo.partime = 180;
    for player in &mut roster.players {
        player.killcount = 0;
        player.itemcount = 0;
        player.secretcount = 0;
    }
    roster.players[g.rules.consoleplayer].viewz = Fixed(1);
    g.cues
        .level_music(music_of_level(&g.rules, g.doomstat.gamemode));
    init_thinkers(&mut g.world.thinkers);
    g.world.thinkers.leveltime = 0;

    let (episode, map) = (g.rules.gameepisode, g.rules.gamemap);
    let name = if g.doomstat.gamemode == GameMode::Commercial {
        ::alloc::format!("map{map:02}")
    } else {
        ::alloc::format!("E{episode}M{map}")
    };
    let map = g.w_wad.find(&name)?;
    let mut level = Level::load(&g.w_wad, &g.assets, g.host.as_mut(), map)?;
    // vanilla never forgets a start; it is used if this map lacks one
    level.playerstarts = g.world.level.playerstarts;
    g.world.level = level;

    g.world.roster.bodyque.clear();
    load_things(g, map)?;
    if g.rules.deathmatch != 0 {
        for i in 0..MAXPLAYERS {
            if g.world.roster.playeringame[i] {
                g.world.roster.players[i].mo = None;
                death_match_spawn_player(g, i);
            }
        }
    }
    g.world.respawn.clear();
    spawn_specials(&mut g.sim());
    Ok(())
}

pub fn p_init(g: &mut GameState) -> Result<(), DoomError> {
    g.world.switches.load(&g.assets, g.doomstat.gamemode)?;
    g.world.specials.load_anims(&g.assets, &g.w_wad)?;
    init_sprites(g, SpriteNum::NAMES);
    Ok(())
}

pub struct Level {
    /// Marks lines and sectors already visited by the current traversal.
    pub validcount: i32,
    pub vertexes: Vec<Vertex>,
    pub segs: Vec<Seg>,
    /// Without the "null sector" that may follow them.
    pub numsectors: usize,
    pub sectors: Vec<Sector>,
    /// Lines touching each sector.
    pub sector_lines: Vec<Vec<LineRef>>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub numlines: usize,
    pub lines: Vec<Line>,
    pub sides: Vec<Side>,
    pub blockmaplump: Vec<i16>,
    /// The first mobj in each block of the map; `bnext` leads to the others.
    pub blocklinks: Vec<Option<MobjRef>>,
    /// Pairs of sectors that cannot see each other, one bit each.
    pub rejectmatrix: Vec<u8>,
    pub deathmatchstarts: [Mapthing; 10],
    pub deathmatch_n: usize,
    pub playerstarts: [Mapthing; 4],
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
}
impl Level {
    pub const fn new() -> Self {
        Self {
            validcount: 1,
            vertexes: Vec::new(),
            segs: Vec::new(),
            numsectors: 0,
            sectors: Vec::new(),
            sector_lines: Vec::new(),
            subsectors: Vec::new(),
            nodes: Vec::new(),
            numlines: 0,
            lines: Vec::new(),
            sides: Vec::new(),
            blockmaplump: Vec::new(),
            blocklinks: Vec::new(),
            rejectmatrix: Vec::new(),
            deathmatchstarts: [Mapthing::NONE; 10],
            deathmatch_n: 0,
            playerstarts: [Mapthing::NONE; 4],
            bmapwidth: 0,
            bmapheight: 0,
            bmaporgx: Fixed(0),
            bmaporgy: Fixed(0),
        }
    }
    pub fn sector_at(&self, subsector: SubsectorRef) -> &Sector {
        &self[self[subsector].sector]
    }
    /// The lines around `sector`.
    pub fn lines_of(&self, sector: SectorRef) -> &[LineRef] {
        &self.sector_lines[sector.0]
    }
}

/// A handle of an element of a `Vec` or array: its index, which indexes the owner of the array too.
#[macro_export]
macro_rules! index_ref {
    ($name:ident, $ty:ty, $owner:ty, $array:ident) => {
        #[derive(
            Copy, Clone, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize,
        )]
        pub struct $name(pub usize);
        impl core::ops::Index<$name> for $owner {
            type Output = $ty;
            fn index(&self, r: $name) -> &$ty {
                &self.$array[r.0]
            }
        }
        impl core::ops::IndexMut<$name> for $owner {
            fn index_mut(&mut self, r: $name) -> &mut $ty {
                &mut self.$array[r.0]
            }
        }
    };
}
index_ref!(SectorRef, Sector, Level, sectors);
index_ref!(VertexRef, Vertex, Level, vertexes);
index_ref!(LineRef, Line, Level, lines);
index_ref!(SideRef, Side, Level, sides);
index_ref!(SubsectorRef, Subsector, Level, subsectors);
index_ref!(SegRef, Seg, Level, segs);
impl SectorRef {
    pub fn line(self, s: &Level, i: usize) -> LineRef {
        s.sector_lines[self.0][i]
    }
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
    /// Who made the last noise heard here.
    pub soundtarget: Option<MobjRef>,
    pub blockbox: [i32; 4],
    pub soundorg: SoundPoint,
    pub validcount: i32,
    /// The first mobj in the sector; `snext` leads to the others.
    pub thinglist: Option<MobjRef>,
    /// The mover running in this sector.
    pub specialdata: Option<SpecialRef>,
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
    pub frontsector: SectorRef,
    /// None behind a one-sided line.
    pub backsector: Option<SectorRef>,
}

impl Level {
    /// A line outside the level's lines (index `numlines`) with `tag`, for the engine's "fake" trigger lines
    /// (`junk` in vanilla); only its tag is used.
    pub fn scratch_line(&mut self, tag: i32) -> LineRef {
        let l = Line {
            tag,
            ..Line::default()
        };
        let n = self.numlines;
        if self.lines.len() <= n {
            self.lines.push(l);
        } else {
            self.lines[n] = l;
        }
        LineRef(n)
    }
}
