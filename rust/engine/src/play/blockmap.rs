//! Map geometry utilities: the blockmap, line sides, and what a path crosses (C: p_maputl.c).
use crate::play::level::Level;
use crate::play::level::Slope;
use crate::play::sim::Sim;
use crate::play::world::World;
use crate::prelude::*;
use core::ops::RangeInclusive;

pub const MAP_BLOCK_UNITS: i32 = 128;
const MAP_BLOCK_SHIFT: i32 = FRACBITS + 7;

#[derive(Copy, Clone)]
pub struct Intercept {
    pub frac: Fixed,
    pub target: InterceptTarget,
}

/// What a trace crosses.
#[derive(Copy, Clone)]
pub enum InterceptTarget {
    Line(LineRef),
    Thing(MobjRef),
}

/// Turns a position in the blockmap into one in blocks, as a fixed-point number.
const MAP_BLOCK_TO_FRAC: i32 = MAP_BLOCK_SHIFT - FRACBITS;
/// How many intercepts fit into vanilla's array.
const MAX_INTERCEPTS_ORIGINAL: usize = 128;
/// A path is followed through this many blocks at most.
const MAX_PATH_BLOCKS: usize = 64;
/// Longer paths are compared with lines at a lower precision, to avoid overflows.
const LONG_PATH: Fixed = Fixed::from_int(16);

/// About the length of the vector, without a square root.
pub fn approximate_distance(dx: Fixed, dy: Fixed) -> Fixed {
    let (dx, dy) = (dx.abs(), dy.abs());
    dx + dy - dx.min(dy).sar(1)
}

/// The vertical gap a two-sided line leaves between its sectors.
#[derive(Copy, Clone)]
pub struct LineOpening {
    pub top: Fixed,
    pub bottom: Fixed,
    pub range: Fixed,
    /// The lower of the two floors.
    pub low_floor: Fixed,
}

impl Level {
    /// The column of the blockmap that holds `x`, which may be outside of it.
    pub fn block_column(&self, x: Fixed) -> i32 {
        (x - self.blockmap_x) >> MAP_BLOCK_SHIFT
    }
    /// The row of the blockmap that holds `y`, which may be outside of it.
    pub fn block_row(&self, y: Fixed) -> i32 {
        (y - self.blockmap_y) >> MAP_BLOCK_SHIFT
    }
    /// Where the block is in the lists, if it is in the map.
    fn block_index(&self, column: i32, row: i32) -> Option<usize> {
        let inside =
            (0..self.blockmap_width).contains(&column) && (0..self.blockmap_height).contains(&row);
        inside.then_some((row * self.blockmap_width + column) as usize)
    }
    /// The columns and rows of the blocks that `bounds` touches if it is made larger by `margin`.
    pub fn blocks_around(
        &self,
        bounds: &Bounds,
        margin: Fixed,
    ) -> (RangeInclusive<i32>, RangeInclusive<i32>) {
        let columns =
            self.block_column(bounds.left - margin)..=self.block_column(bounds.right + margin);
        let rows = self.block_row(bounds.bottom - margin)..=self.block_row(bounds.top + margin);
        (columns, rows)
    }

    /// Whether the point is behind `line`.
    pub fn is_behind_line(&self, x: Fixed, y: Fixed, line: LineRef) -> bool {
        let line = self.divline(line);
        line.is_behind_axis(x, y).unwrap_or_else(|| {
            let left = Fixed(line.dy >> FRACBITS) * (x - line.x);
            let right = (y - line.y) * Fixed(line.dx >> FRACBITS);
            right >= left
        })
    }
    /// Whether the box has parts on both sides of the endless line through `line`.
    pub fn box_crosses_line(&self, bounds: &Bounds, line: LineRef) -> bool {
        let start = &self[self[line].v1];
        let &Bounds {
            top,
            bottom,
            left,
            right,
        } = bounds;
        let side = |x, y| self.is_behind_line(x, y, line);
        match self[line].slope {
            Slope::Horizontal => (top > start.y) != (bottom > start.y),
            Slope::Vertical => (right < start.x) != (left < start.x),
            Slope::Positive => side(left, top) != side(right, bottom),
            Slope::Negative => side(right, top) != side(left, bottom),
        }
    }
    pub fn divline(&self, line: LineRef) -> Divline {
        let line = &self[line];
        let start = &self[line.v1];
        Divline {
            x: start.x,
            y: start.y,
            dx: line.dx,
            dy: line.dy,
        }
    }
}

impl World {
    /// The opening of `line`. A one-sided line only closes the range: like vanilla, the other
    /// values are then those of the line looked at before.
    #[allow(deprecated)]
    pub fn line_opening(&mut self, line: LineRef) -> LineOpening {
        let open = &mut self.traversal.opening;
        let line = &self.level[line];
        let Some(back) = line.back_sector else {
            open.range = Fixed(0);
            return *open;
        };
        let front = &self.level[line.front_sector];
        let back = &self.level[back];
        open.top = front.ceiling_height.min(back.ceiling_height);
        open.bottom = front.floor_height.max(back.floor_height);
        open.low_floor = front.floor_height.min(back.floor_height);
        open.range = open.top - open.bottom;
        *open
    }

    /// Takes a thing out of the lists of its sector and its block, before it moves.
    pub fn unlink_mobj(&mut self, mo: MobjRef) {
        let (thinkers, level) = (&mut self.thinkers, &mut self.level);
        let thing = thinkers[mo];
        if !thing.has(MobjFlags::NO_SECTOR) {
            if let Some(next) = thinkers.get_mut(thing.sector_next) {
                next.sector_previous = thing.sector_previous;
            }
            if let Some(prev) = thinkers.get_mut(thing.sector_previous) {
                prev.sector_next = thing.sector_next;
            } else {
                let sector = level[thing.subsector].sector;
                level[sector].things = thing.sector_next;
            }
        }
        if !thing.has(MobjFlags::NO_BLOCKMAP) {
            if let Some(next) = thinkers.get_mut(thing.block_next) {
                next.block_previous = thing.block_previous;
            }
            if let Some(prev) = thinkers.get_mut(thing.block_previous) {
                prev.block_next = thing.block_next;
            } else {
                let (column, row) = (level.block_column(thing.x), level.block_row(thing.y));
                if let Some(block) = level.block_index(column, row) {
                    level.block_things[block] = thing.block_next;
                }
            }
        }
    }
    /// Finds out where a thing is, and puts it into the lists of its sector and its block.
    pub fn link_mobj(&mut self, mo: MobjRef) {
        let (thinkers, level) = (&mut self.thinkers, &mut self.level);
        let thing = &mut thinkers[mo];
        let (x, y, flags) = (thing.x, thing.y, thing.flags);
        let subsector = level.point_in_subsector(x, y);
        thing.subsector = subsector;
        if !flags.intersects(MobjFlags::NO_SECTOR) {
            let sector = level[subsector].sector;
            let head = level[sector].things.replace(mo);
            thing.sector_previous = None;
            thing.sector_next = head;
            if let Some(head) = thinkers.get_mut(head) {
                head.sector_previous = Some(mo);
            }
        }
        if !flags.intersects(MobjFlags::NO_BLOCKMAP) {
            let block = level.block_index(level.block_column(x), level.block_row(y));
            let head = block.and_then(|block| level.block_things[block].replace(mo));
            let thing = &mut thinkers[mo];
            thing.block_previous = None;
            thing.block_next = head;
            if let Some(head) = head {
                thinkers[head].block_previous = Some(mo);
            }
        }
    }
}

/// Calls `func` for the lines in a block that were not visited since `valid_count` was raised.
/// It stops and returns false when `func` returns false.
pub fn block_lines_iterator(
    g: &mut Sim,
    column: i32,
    row: i32,
    mut func: impl FnMut(&mut Sim, LineRef) -> bool,
) -> bool {
    let Some(block) = g.world.level.block_index(column, row) else {
        return true;
    };
    // the lump starts with four numbers about the map, then the start of each block's list
    let entry = |g: &Sim, i: usize| g.world.level.block_lists.get(i).copied().unwrap_or(-1);
    let mut next = entry(g, 4 + block) as usize;
    loop {
        let number = entry(g, next);
        if number == -1 {
            return true;
        }
        next += 1;
        let line = LineRef(number as usize);
        let level = &mut g.world.level;
        let valid_count = level.valid_count;
        if level[line].valid_count != valid_count {
            level[line].valid_count = valid_count;
            if !func(g, line) {
                return false;
            }
        }
    }
}
/// Calls `func` for the things in a block. It stops and returns false when `func` returns false.
pub fn block_things_iterator(
    g: &mut Sim,
    column: i32,
    row: i32,
    mut func: impl FnMut(&mut Sim, MobjRef) -> bool,
) -> bool {
    let Some(block) = g.world.level.block_index(column, row) else {
        return true;
    };
    let mut next = g.world.level.block_things[block];
    while let Some(mo) = next {
        if !func(g, mo) {
            return false;
        }
        // `func` may have moved or removed the thing
        next = g.world[mo].block_next;
    }
    true
}

/// Notes the line if the path crosses it.
fn add_line_intercept(g: &mut Sim, line: LineRef) {
    let trace = g.world.traversal.trace;
    let level = &g.world.level;
    let is_long = |d: Fixed| d > LONG_PATH || d < -LONG_PATH;
    let (start_side, end_side) = if is_long(trace.dx) || is_long(trace.dy) {
        let (v1, v2) = (level[level[line].v1], level[level[line].v2]);
        (
            trace.is_behind_path(v1.x, v1.y),
            trace.is_behind_path(v2.x, v2.y),
        )
    } else {
        (
            level.is_behind_line(trace.x, trace.y, line),
            level.is_behind_line(trace.x + trace.dx, trace.y + trace.dy, line),
        )
    };
    if start_side != end_side {
        let frac = trace.crossing(level.divline(line));
        add_intercept(g, frac, InterceptTarget::Line(line));
    }
}
/// Notes the thing if the path crosses that diagonal of its box that lies more across the path.
fn add_thing_intercept(g: &mut Sim, mo: MobjRef) {
    let trace = g.world.traversal.trace;
    let Mobj { x, y, radius, .. } = g.world[mo];
    let rise = if trace.dx ^ trace.dy > Fixed(0) {
        -radius
    } else {
        radius
    };
    let diagonal = Divline {
        x: x - radius,
        y: y - rise,
        dx: radius * 2,
        dy: rise * 2,
    };
    let start_side = trace.is_behind_path(diagonal.x, diagonal.y);
    let end_side = trace.is_behind_path(x + radius, y + rise);
    if start_side != end_side {
        let frac = trace.crossing(diagonal);
        add_intercept(g, frac, InterceptTarget::Thing(mo));
    }
}
fn add_intercept(g: &mut Sim, frac: Fixed, target: InterceptTarget) {
    if frac < Fixed(0) {
        // behind the start
        return;
    }
    let intercept = Intercept { frac, target };
    let number = g.world.traversal.intercepts.len();
    g.world.traversal.intercepts.push(intercept);
    if number > MAX_INTERCEPTS_ORIGINAL {
        intercepts_overrun(g, number - MAX_INTERCEPTS_ORIGINAL - 1, intercept);
    }
}

/// A variable that vanilla overwrites when there are too many intercepts.
#[derive(Copy, Clone)]
enum Overrun {
    /// Nothing that matters.
    Unused,
    LowFloor,
    OpenBottom,
    OpenTop,
    OpenRange,
    BulletSlope,
    PlayerStarts,
    BmapWidth,
    BmapOrgX,
    BmapOrgY,
    BmapHeight,
}
/// What follows `intercepts[]` in vanilla's memory, with the length in bytes.
const INTERCEPTS_OVERRUN: [(usize, Overrun); 22] = [
    (4, Overrun::Unused),
    (4, Overrun::Unused),
    (4, Overrun::Unused),
    (4, Overrun::LowFloor),
    (4, Overrun::OpenBottom),
    (4, Overrun::OpenTop),
    (4, Overrun::OpenRange),
    (4, Overrun::Unused),
    (120, Overrun::Unused),
    (8, Overrun::Unused),
    (4, Overrun::BulletSlope),
    (4, Overrun::Unused),
    (4, Overrun::Unused),
    (4, Overrun::Unused),
    (40, Overrun::PlayerStarts),
    (4, Overrun::Unused),
    (4, Overrun::BmapWidth),
    (4, Overrun::Unused),
    (4, Overrun::BmapOrgX),
    (4, Overrun::BmapOrgY),
    (4, Overrun::Unused),
    (4, Overrun::BmapHeight),
];
/// Does what vanilla does when it writes an intercept behind the end of its array.
fn intercepts_overrun(g: &mut Sim, number: usize, intercept: Intercept) {
    let (is_line, target) = match intercept.target {
        InterceptTarget::Line(line) => (1, line.0 as i32),
        InterceptTarget::Thing(thing) => (0, thing.number()),
    };
    let address = number * 12;
    overwrite(g, address, intercept.frac.0);
    overwrite(g, address + 4, is_line);
    overwrite(g, address + 8, target);
}
#[allow(deprecated)]
fn overwrite(g: &mut Sim, address: usize, value: i32) {
    let mut start = 0;
    let hit = INTERCEPTS_OVERRUN.iter().find_map(|&(length, variable)| {
        let offset = address - start;
        start += length;
        (address < start).then_some((variable, offset))
    });
    let Some((variable, offset)) = hit else {
        return;
    };
    let world = &mut *g.world;
    let opening = &mut world.traversal.opening;
    match variable {
        Overrun::Unused => {}
        Overrun::LowFloor => opening.low_floor = Fixed(value),
        Overrun::OpenBottom => opening.bottom = Fixed(value),
        Overrun::OpenTop => opening.top = Fixed(value),
        Overrun::OpenRange => opening.range = Fixed(value),
        Overrun::BulletSlope => world.weapons.bullet_slope = Fixed(value),
        Overrun::BmapWidth => world.level.blockmap_width = value,
        Overrun::BmapOrgX => world.level.blockmap_x = Fixed(value),
        Overrun::BmapOrgY => world.level.blockmap_y = Fixed(value),
        Overrun::BmapHeight => world.level.blockmap_height = value,
        Overrun::PlayerStarts => {
            // each start is five numbers of 16 bits
            let number = offset / 2;
            for (number, value) in [(number, value as i16), (number + 1, (value >> 16) as i16)] {
                let Some(start) = world.level.player_starts.get_mut(number / 5) else {
                    continue;
                };
                match number % 5 {
                    0 => start.x = value,
                    1 => start.y = value,
                    2 => start.angle = value as i32,
                    3 => start.kind = value as i32,
                    _ => start.options = value as i32,
                }
            }
        }
    }
}

/// How a path goes on from block to block along one axis.
struct PathAxis {
    /// The first and the last block.
    block: i32,
    last_block: i32,
    /// 1, 0 or -1 blocks.
    step: i32,
    /// The part of a block up to the first border.
    partial: Fixed,
    /// How far the path goes along the other axis for each block of this one.
    slope: Fixed,
}
impl PathAxis {
    /// The path goes from `from` to `to`, and by `other` along the other axis.
    fn new(from: Fixed, to: Fixed, other: Fixed) -> Self {
        let block = from >> MAP_BLOCK_SHIFT;
        let last_block = to >> MAP_BLOCK_SHIFT;
        let step = (last_block - block).signum();
        let in_block = from.sar(MAP_BLOCK_TO_FRAC) & (FRACUNIT - Fixed(1));
        let partial = match step {
            1 => FRACUNIT - in_block,
            -1 => in_block,
            _ => FRACUNIT,
        };
        let slope = if step == 0 {
            256 * FRACUNIT
        } else {
            other / (to - from).abs()
        };
        Self {
            block,
            last_block,
            step,
            partial,
            slope,
        }
    }
}

/// What a path looks for.
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum PathTargets {
    Lines,
    LinesAndThings,
}
/// Calls `func` for what the path crosses, from near to far, until it returns false.
pub fn path_traverse(
    g: &mut Sim,
    (mut x1, mut y1): (Fixed, Fixed),
    (x2, y2): (Fixed, Fixed),
    targets: PathTargets,
    func: impl FnMut(&mut Sim, Intercept) -> bool,
) {
    let level = &mut g.world.level;
    level.valid_count += 1;
    // a path along the border of two blocks would miss one of them
    let on_border = |distance: Fixed| distance.0 & ((1 << MAP_BLOCK_SHIFT) - 1) == 0;
    if on_border(x1 - level.blockmap_x) {
        x1 += FRACUNIT;
    }
    if on_border(y1 - level.blockmap_y) {
        y1 += FRACUNIT;
    }
    let trace = Divline {
        x: x1,
        y: y1,
        dx: x2 - x1,
        dy: y2 - y1,
    };
    let (x1, y1) = (x1 - level.blockmap_x, y1 - level.blockmap_y);
    let (x2, y2) = (x2 - level.blockmap_x, y2 - level.blockmap_y);
    g.world.traversal.trace = trace;
    g.world.traversal.intercepts.clear();

    let columns = PathAxis::new(x1, x2, trace.dy);
    let rows = PathAxis::new(y1, y2, trace.dx);
    // where the path crosses the next border of a column and of a row
    let mut yintercept = y1.sar(MAP_BLOCK_TO_FRAC) + columns.partial * columns.slope;
    let mut xintercept = x1.sar(MAP_BLOCK_TO_FRAC) + rows.partial * rows.slope;
    let (mut column, mut row) = (columns.block, rows.block);
    for _ in 0..MAX_PATH_BLOCKS {
        block_lines_iterator(g, column, row, |g, line| {
            add_line_intercept(g, line);
            true
        });
        if targets == PathTargets::LinesAndThings {
            block_things_iterator(g, column, row, |g, mo| {
                add_thing_intercept(g, mo);
                true
            });
        }
        if column == columns.last_block && row == rows.last_block {
            break;
        }
        if yintercept >> FRACBITS == row {
            yintercept += columns.slope;
            column += columns.step;
        } else if xintercept >> FRACBITS == column {
            xintercept += rows.slope;
            row += rows.step;
        }
    }
    traverse_intercepts(g, func);
}
/// Calls `func` for the intercepts up to the end of the path, the nearest first.
fn traverse_intercepts(g: &mut Sim, mut func: impl FnMut(&mut Sim, Intercept) -> bool) {
    for _ in 0..g.world.traversal.intercepts.len() {
        let intercepts = &mut g.world.traversal.intercepts;
        let Some(nearest) = intercepts.iter_mut().min_by_key(|i| i.frac) else {
            return;
        };
        if nearest.frac > FRACUNIT {
            return;
        }
        let intercept = *nearest;
        // done with this one
        nearest.frac = Fixed::MAX;
        if !func(g, intercept) {
            return;
        }
    }
}

impl Intercept {
    /// The line, for a path that looks only for lines.
    pub fn line(self) -> LineRef {
        match self.target {
            InterceptTarget::Line(line) => line,
            InterceptTarget::Thing(_) => unreachable!("only lines were asked for"),
        }
    }
}

/// The path that is followed at the moment.
pub struct Traversal {
    intercepts: Vec<Intercept>,
    pub trace: Divline,
    /// The last line opening; use the value `line_opening` returns instead.
    #[deprecated(
        note = "C compatibility: one-sided lines and the intercepts overrun see the previous values"
    )]
    opening: LineOpening,
}
impl Traversal {
    #[allow(deprecated)]
    pub const fn new() -> Self {
        Self {
            opening: LineOpening {
                top: Fixed(0),
                bottom: Fixed(0),
                range: Fixed(0),
                low_floor: Fixed(0),
            },
            intercepts: Vec::new(),
            trace: Divline {
                x: Fixed(0),
                y: Fixed(0),
                dx: Fixed(0),
                dy: Fixed(0),
            },
        }
    }
}
