//! The sectors around a sector, and those with a tag (C: p_spec.c).
use crate::play::level::{Level, Sector};
use crate::prelude::*;

/// The sector on the other side of `line`, seen from `sec`.
pub fn get_next_sector(level: &Level, line: LineRef, sec: SectorRef) -> Option<SectorRef> {
    let line = &level[line];
    if !line.flags.intersects(LineFlags::TWO_SIDED) {
        return None;
    }
    if line.front_sector == sec {
        return line.back_sector;
    }
    Some(line.front_sector)
}

/// The sectors around `sec`, once for every line between them.
pub fn surrounding(level: &Level, sec: SectorRef) -> impl Iterator<Item = &Sector> {
    level.sector_lines[sec.0]
        .iter()
        .filter_map(move |&line| get_next_sector(level, line, sec))
        .map(|other| &level[other])
}

/// The lowest floor of `sec` and the sectors around it.
pub fn find_lowest_floor_surrounding(level: &Level, sec: SectorRef) -> Fixed {
    surrounding(level, sec)
        .map(|other| other.floor_height)
        .fold(level[sec].floor_height, Fixed::min)
}

/// The highest floor around `sec`, at least -500.
pub fn find_highest_floor_surrounding(level: &Level, sec: SectorRef) -> Fixed {
    surrounding(level, sec)
        .map(|other| other.floor_height)
        .fold(-Fixed(500) * FRACUNIT.0, Fixed::max)
}

/// The lowest floor around `sec` that is higher than its own, which stays if there is none.
pub fn find_next_highest_floor(level: &Level, sec: SectorRef) -> Fixed {
    let current = level[sec].floor_height;
    // vanilla keeps the higher floors in an array of 20
    let mut above = current;
    let mut lowest: Option<Fixed> = None;
    let mut found = 0;
    for other in surrounding(level, sec) {
        if other.floor_height > above {
            // vanilla bug, kept: the 22nd overwrites the height compared with
            if found == MAX_ADJOINING_SECTORS + 1 {
                above = other.floor_height;
            } else if found == MAX_ADJOINING_SECTORS + 2 {
                panic!("Sector with more than 22 adjoining sectors. Vanilla will crash here");
            }
            lowest = Some(lowest.map_or(other.floor_height, |low| low.min(other.floor_height)));
            found += 1;
        }
    }
    lowest.unwrap_or(current)
}

/// The lowest ceiling around `sec`.
pub fn find_lowest_ceiling_surrounding(level: &Level, sec: SectorRef) -> Fixed {
    surrounding(level, sec)
        .map(|other| other.ceiling_height)
        .fold(Fixed::MAX, Fixed::min)
}

/// The highest ceiling around `sec`, at least 0.
pub fn find_highest_ceiling_surrounding(level: &Level, sec: SectorRef) -> Fixed {
    surrounding(level, sec)
        .map(|other| other.ceiling_height)
        .fold(Fixed(0), Fixed::max)
}

/// The sectors with one tag, in order. It does not borrow the level, so that specials can be
/// added on the way.
pub struct TaggedSectors {
    tag: i32,
    /// Where the search goes on.
    start: usize,
}

impl TaggedSectors {
    pub const fn new(tag: i32) -> Self {
        Self { tag, start: 0 }
    }
    pub fn next(&mut self, level: &Level) -> Option<SectorRef> {
        let found = (self.start..level.sector_count).find(|&i| level.sectors[i].tag == self.tag)?;
        self.start = found + 1;
        Some(SectorRef(found))
    }
    /// Goes on with the sectors after `sector`.
    pub fn resume_after(&mut self, sector: SectorRef) {
        self.start = sector.0 + 1;
    }
    /// The next one that has no special running.
    pub fn next_idle(&mut self, level: &Level) -> Option<SectorRef> {
        while let Some(sector) = self.next(level) {
            if level[sector].special_data.is_none() {
                return Some(sector);
            }
        }
        None
    }
}

/// The lowest light level around `sector`, at most `max`.
pub fn find_min_surrounding_light(level: &Level, sector: SectorRef, max: i32) -> i32 {
    surrounding(level, sector)
        .map(|other| other.light_level)
        .fold(max, i32::min)
}

/// Size of the array that vanilla collects neighbouring floors in.
const MAX_ADJOINING_SECTORS: i32 = 20;
