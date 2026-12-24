//! Level loading: vertices, sectors, lines, nodes, blockmap (C: p_setup.c).
use crate::error::DoomError;
use crate::game::GameState;
use crate::play::mobj::spawn_map_thing;
use crate::play::movement::MAXRADIUS;
use crate::play::player_start::spawn_deathmatch_player;
use crate::play::sim::AsSim;
use crate::play::specials::spawn_specials;
use crate::prelude::*;
use crate::render::assets::Assets;
use crate::sound::channels::music_of_level;
use crate::wad::{Wad, name8};
use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, Default, Serialize, Deserialize)]
pub struct MapThing {
    pub x: i16,
    pub y: i16,
    pub angle: i32,
    pub kind: i32,
    pub options: i32,
}

impl MapThing {
    pub const NONE: MapThing = MapThing {
        x: 0,
        y: 0,
        angle: 0,
        kind: 0,
        options: 0,
    };
}

#[derive(Copy, Clone, Default)]
pub struct Line {
    pub v1: VertexRef,
    pub v2: VertexRef,
    pub dx: Fixed,
    pub dy: Fixed,
    pub flags: LineFlags,
    pub special: LineSpecial,
    pub tag: i32,
    /// Front and back side.
    pub sides: [Option<usize>; 2],
    pub bounds: Bounds,
    pub slope: Slope,
    pub front_sector: SectorRef,
    /// None for a one-sided line.
    pub back_sector: Option<SectorRef>,
    pub valid_count: i32,
}

bitflags::bitflags! {
    /// Attributes of a map line.
    #[derive(Copy, Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
    pub struct LineFlags: i32 {
        const BLOCKING = 1;
        const BLOCKMONSTERS = 2;
        const TWOSIDED = 4;
        const DONTPEGTOP = 8;
        const DONTPEGBOTTOM = 16;
        const SECRET = 32;
        const SOUNDBLOCK = 64;
        const DONTDRAW = 128;
        const MAPPED = 256;
    }
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub enum Slope {
    #[default]
    Horizontal,
    Vertical,
    Positive,
    Negative,
}

impl Line {
    /// Index of the front (0) or back (1) side, which must exist.
    pub fn side(&self, i: usize) -> usize {
        self.sides[i].expect("line has no such side")
    }
}

#[derive(Copy, Clone, Default)]
pub struct Node {
    /// The line that parts the map.
    pub line: Divline,
    /// Around what is in front of the line and behind it.
    pub bounds: [Bounds; 2],
    pub children: [usize; 2],
}

pub const NF_SUBSECTOR: usize = 0x8000;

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
                floor_height: r.fixed(0),
                ceiling_height: r.fixed(2),
                floor_flat: assets.flat(wad, &r.name(4))?,
                ceiling_flat: assets.flat(wad, &r.name(12))?,
                light_level: r.int(20),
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
                column_offset: r.fixed(0),
                row_offset: r.fixed(2),
                top_texture: assets.texture(&r.name(4))?,
                bottom_texture: assets.texture(&r.name(12))?,
                middle_texture: assets.texture(&r.name(20))?,
                sector: SectorRef(r.index(28)),
            })
        })
        .collect()
}

fn load_nodes(lump: &[u8]) -> Vec<Node> {
    records(lump, 28)
        .map(|r| Node {
            line: Divline {
                x: r.fixed(0),
                y: r.fixed(2),
                dx: r.fixed(4),
                dy: r.fixed(6),
            },
            bounds: [8, 16].map(|at| Bounds {
                top: r.fixed(at),
                bottom: r.fixed(at + 2),
                left: r.fixed(at + 4),
                right: r.fixed(at + 6),
            }),
            children: [24, 26].map(|at| r.short(at) as u16 as usize),
        })
        .collect()
}

/// The sector vanilla Doom read from the (emulated DOS) memory at address 0 when a seg's back side was out of range.
fn null_sector() -> Sector {
    Sector {
        floor_height: Fixed(0x0019_9257),
        ceiling_height: Fixed(0x0070_06f4),
        ..Sector::default()
    }
}

/// Orders the two ends of a line on one axis.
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
        level.vertices = load_vertexes(wad.read(map + ML_VERTEXES)?);
        level.sectors = load_sectors(wad.read(map + ML_SECTORS)?, wad, assets)?;
        level.sector_count = level.sectors.len();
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
        self.block_lists = records(lump, 2).map(|r| r.short(0)).collect();
        let word = |i: usize| self.block_lists.get(i).copied().unwrap_or(0);
        self.blockmap_x = Fixed::from_map(word(0));
        self.blockmap_y = Fixed::from_map(word(1));
        self.blockmap_width = word(2) as i32;
        self.blockmap_height = word(3) as i32;
        self.block_things =
            vec![None; self.blockmap_width as usize * self.blockmap_height as usize];
    }

    fn load_lines(&mut self, lump: &[u8]) -> Result<(), DoomError> {
        for (i, r) in records(lump, 14).enumerate() {
            let (v1, v2) = (r.index(0), r.index(2));
            let a = *part(&self.vertices, v1, "vertex")?;
            let b = *part(&self.vertices, v2, "vertex")?;
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let slope = if dx == Fixed(0) {
                Slope::Vertical
            } else if dy == Fixed(0) {
                Slope::Horizontal
            } else if (dy / dx) > Fixed(0) {
                Slope::Positive
            } else {
                Slope::Negative
            };

            // -1: nothing there
            let sides = [10, 12].map(|at| (r.short(at) >= 0).then(|| r.index(at)));
            let front = sides[0].ok_or(DoomError::OneSidedLine(i))?;
            let back_sector = match sides[1] {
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
                sides,
                bounds: Bounds::between((a.x, a.y), (b.x, b.y)),
                slope,
                front_sector: self.sector_of_side(front)?,
                back_sector,
                valid_count: 0,
            };
            self.lines.push(line);
        }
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
            let sidedef = line.sides[side].ok_or(DoomError::BadMapReference {
                what: "the back side of line",
                index: linedef,
            })?;
            let back = line.sides[side ^ 1].filter(|&back| back < self.sides.len());
            let back_sector = if !line.flags.intersects(LineFlags::TWOSIDED) {
                None
            } else if let Some(back) = back {
                Some(self.sides[back].sector)
            } else {
                // the "null sector" lives one past the level's sectors
                if self.sectors.len() == self.sector_count {
                    self.sectors.push(null_sector());
                }
                Some(SectorRef(self.sector_count))
            };
            let seg = Seg {
                v1: VertexRef(r.index(0)),
                v2: VertexRef(r.index(2)),
                angle: Angle((r.int(4) << 16) as u32),
                offset: r.fixed(10),
                linedef: LineRef(linedef),
                sidedef: SideRef(sidedef),
                front_sector: self.sector_of_side(sidedef)?,
                back_sector,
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
                line_count: r.short(0),
                first_line: r.short(2),
            });
        }
        Ok(())
    }

    /// Finds the lines around each sector, and from them its middle and the blocks it covers.
    fn group_lines(&mut self) {
        self.sector_lines = vec![Vec::new(); self.sector_count];
        for (i, line) in self.lines.iter().enumerate() {
            self.sector_lines[line.front_sector.0].push(LineRef(i));
            if let Some(back) = line.back_sector.filter(|&back| back != line.front_sector) {
                self.sector_lines[back.0].push(LineRef(i));
            }
        }
        for i in 0..self.sector_count {
            let ends = |&line: &LineRef| [self[line].v1, self[line].v2];
            let vertices = self.sector_lines[i].iter().flat_map(ends);
            let bounds = Bounds::of_points(vertices.map(|v| (self[v].x, self[v].y)));
            let (columns, rows) = self.blocks_around(&bounds, MAXRADIUS);
            let blocks = Bounds {
                top: *rows.end().min(&(self.blockmap_height - 1)),
                bottom: *rows.start().max(&0),
                left: *columns.start().max(&0),
                right: *columns.end().min(&(self.blockmap_width - 1)),
            };

            let sector = &mut self.sectors[i];
            sector.blocks = blocks;
            sector.sound_origin = SoundPoint {
                x: (bounds.right + bounds.left) / 2,
                y: (bounds.top + bounds.bottom) / 2,
            };
        }
    }

    fn load_reject(&mut self, lump: &[u8], host: &mut dyn crate::host::Host) {
        self.reject = lump.to_vec();
        let size = (self.sector_count * self.sector_count).div_ceil(8);
        if lump.len() >= size {
            return;
        }
        // the memory that followed a too short lump in vanilla: a heap block header, then unused bytes
        let totallines: usize = self.sector_lines.iter().map(Vec::len).sum();
        let header = [((totallines * 4 + 3) & !3) + 24, 0, 50, 0x1d4a11];
        let header = header.iter().flat_map(|&word| (word as u32).to_le_bytes());
        let missing = size - lump.len();
        self.reject.extend(header.take(missing));
        self.reject.resize(size, 0);
        if missing > 16 {
            host.eprint(&::alloc::format!(
                "PadRejectArray: REJECT lump too short to pad! ({missing} > 16)\n"
            ));
        }
    }
}

fn load_things(g: &mut GameState, map: usize) -> Result<(), DoomError> {
    let lump = g.wad.read(map + ML_THINGS)?.to_vec();
    for r in records(&lump, 10) {
        let thing = MapThing {
            x: r.short(0),
            y: r.short(2),
            angle: r.int(4),
            kind: r.int(6),
            options: r.int(8),
        };
        // Doom 1 (non-commercial): Doom 2 only monsters are not spawned, and loading stops there.
        if g.edition.mode != GameMode::Commercial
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
    roster.total_kills = 0;
    roster.total_items = 0;
    roster.total_secrets = 0;
    for player in &mut roster.players {
        player.kill_count = 0;
        player.item_count = 0;
        player.secret_count = 0;
    }
    roster.players[g.rules.console_player].view_z = Fixed(1);
    g.cues.level_music(music_of_level(&g.rules, g.edition.mode));
    g.world.thinkers.clear();
    g.world.thinkers.level_time = 0;

    let (episode, map) = (g.rules.episode, g.rules.map);
    let name = if g.edition.mode == GameMode::Commercial {
        ::alloc::format!("map{map:02}")
    } else {
        ::alloc::format!("E{episode}M{map}")
    };
    let map = g.wad.find(&name)?;
    let mut level = Level::load(&g.wad, &g.assets, g.host.as_mut(), map)?;
    // vanilla never forgets a start; it is used if this map lacks one
    level.player_starts = g.world.level.player_starts;
    g.world.level = level;

    g.world.roster.bodies.clear();
    load_things(g, map)?;
    if g.rules.deathmatch != 0 {
        for i in 0..MAXPLAYERS {
            if g.world.roster.in_game[i] {
                g.world.roster.players[i].mo = None;
                spawn_deathmatch_player(g, i)?;
            }
        }
    }
    g.world.respawn.clear();
    spawn_specials(&mut g.sim());
    Ok(())
}

pub fn init_play(g: &mut GameState) -> Result<(), DoomError> {
    g.world.switches.load(&g.assets, g.edition.mode)?;
    g.world.specials.load_anims(&g.assets, &g.wad)?;
    Ok(())
}

pub struct Level {
    /// Marks lines and sectors already visited by the current traversal.
    pub valid_count: i32,
    pub vertices: Vec<Vertex>,
    pub segs: Vec<Seg>,
    /// Without the "null sector" that may follow them.
    pub sector_count: usize,
    pub sectors: Vec<Sector>,
    /// Lines touching each sector.
    pub sector_lines: Vec<Vec<LineRef>>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub lines: Vec<Line>,
    pub sides: Vec<Side>,
    pub block_lists: Vec<i16>,
    /// The first mobj in each block of the map; `bnext` leads to the others.
    pub block_things: Vec<Option<MobjRef>>,
    /// Pairs of sectors that cannot see each other, one bit each.
    pub reject: Vec<u8>,
    pub deathmatch_starts: Vec<MapThing>,
    pub player_starts: [MapThing; 4],
    pub blockmap_width: i32,
    pub blockmap_height: i32,
    pub blockmap_x: Fixed,
    pub blockmap_y: Fixed,
}
impl Level {
    pub const fn new() -> Self {
        Self {
            valid_count: 1,
            vertices: Vec::new(),
            segs: Vec::new(),
            sector_count: 0,
            sectors: Vec::new(),
            sector_lines: Vec::new(),
            subsectors: Vec::new(),
            nodes: Vec::new(),
            lines: Vec::new(),
            sides: Vec::new(),
            block_lists: Vec::new(),
            block_things: Vec::new(),
            reject: Vec::new(),
            deathmatch_starts: Vec::new(),
            player_starts: [MapThing::NONE; 4],
            blockmap_width: 0,
            blockmap_height: 0,
            blockmap_x: Fixed(0),
            blockmap_y: Fixed(0),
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
index_ref!(VertexRef, Vertex, Level, vertices);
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
    pub line_count: i16,
    pub first_line: i16,
}
#[derive(Copy, Clone, Default)]
pub struct Sector {
    pub floor_height: Fixed,
    pub ceiling_height: Fixed,
    pub floor_flat: usize,
    pub ceiling_flat: usize,
    pub light_level: i32,
    pub special: SectorSpecial,
    pub tag: i32,
    pub sound_traversed: i32,
    /// Who made the last noise heard here.
    pub sound_target: Option<MobjRef>,
    pub blocks: Bounds<i32>,
    pub sound_origin: SoundPoint,
    pub valid_count: i32,
    /// The first mobj in the sector; `snext` leads to the others.
    pub things: Option<MobjRef>,
    /// The mover running in this sector.
    pub special_data: Option<SpecialRef>,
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
    pub column_offset: Fixed,
    pub row_offset: Fixed,
    pub top_texture: usize,
    pub bottom_texture: usize,
    pub middle_texture: usize,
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
    pub front_sector: SectorRef,
    /// None behind a one-sided line.
    pub back_sector: Option<SectorRef>,
}
