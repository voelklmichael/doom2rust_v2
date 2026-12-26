//! What a level is made of (C: r_defs.h).
use crate::prelude::*;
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

#[derive(Copy, Clone)]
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
    #[derive(Copy, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
    pub struct LineFlags: i32 {
        const BLOCKING = 1;
        const BLOCK_MONSTERS = 2;
        const TWO_SIDED = 4;
        const DONT_PEG_TOP = 8;
        const DONT_PEG_BOTTOM = 16;
        const SECRET = 32;
        const SOUND_BLOCK = 64;
        const DONT_DRAW = 128;
        const MAPPED = 256;
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Slope {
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

#[derive(Copy, Clone)]
pub struct Node {
    /// The line that parts the map.
    pub line: Divline,
    /// Around what is in front of the line and behind it.
    pub bounds: [Bounds; 2],
    pub children: [usize; 2],
}

pub const NF_SUBSECTOR: usize = 0x8000;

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
    /// The first mobj in each block of the map; `block_next` leads to the others.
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

#[derive(Copy, Clone)]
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
    /// The first mobj in the sector; `sector_next` leads to the others.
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

#[derive(Copy, Clone)]
pub struct Side {
    pub column_offset: Fixed,
    pub row_offset: Fixed,
    pub top_texture: usize,
    pub bottom_texture: usize,
    pub middle_texture: usize,
    pub sector: SectorRef,
}

#[derive(Copy, Clone)]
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

impl Node {
    /// The child on the side of the line where a point is.
    pub fn side_of(&self, x: Fixed, y: Fixed) -> usize {
        self.line.is_behind(x, y) as usize
    }
}

impl Level {
    /// Puts lines that a player sees on the automap.
    pub fn discover(&mut self, lines: &[LineRef]) {
        for &line in lines {
            self[line].flags |= LineFlags::MAPPED;
        }
    }

    pub fn is_in_front_of_seg(&self, x: Fixed, y: Fixed, seg: SegRef) -> bool {
        let seg = &self[seg];
        let (start, end) = (self[seg.v1], self[seg.v2]);
        let line = Divline {
            x: start.x,
            y: start.y,
            dx: end.x - start.x,
            dy: end.y - start.y,
        };
        !line.is_behind(x, y)
    }

    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> SubsectorRef {
        // a map with a single subsector has no nodes
        let Some(mut child) = self.nodes.len().checked_sub(1) else {
            return SubsectorRef(0);
        };
        while child & NF_SUBSECTOR == 0 {
            let node = &self.nodes[child];
            child = node.children[node.side_of(x, y)];
        }
        SubsectorRef(child & !NF_SUBSECTOR)
    }
}
