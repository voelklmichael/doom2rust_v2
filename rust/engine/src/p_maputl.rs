//! Map geometry utilities: the blockmap, line sides, and what a path crosses (C: p_maputl.c).
use crate::p_setup::Level;
use crate::prelude::*;
use crate::sim::Sim;
use crate::types::*;
use crate::world::World;
use core::ops::RangeInclusive;

/// Turns a position in the blockmap into one in blocks, as a fixed-point number.
const MAPBTOFRAC: i32 = MAPBLOCKSHIFT - FRACBITS;
/// How many intercepts fit into vanilla's array.
const MAXINTERCEPTS_ORIGINAL: usize = 128;
/// A path is followed through this many blocks at most.
const MAX_PATH_BLOCKS: usize = 64;
/// Longer paths are compared with lines at a lower precision, to avoid overflows.
const LONG_PATH: Fixed = Fixed::from_int(16);

/// About the length of the vector, without a square root.
pub fn aprox_distance(dx: Fixed, dy: Fixed) -> Fixed {
    let (dx, dy) = (dx.wrapping_abs(), dy.wrapping_abs());
    dx + dy - dx.min(dy).sar(1)
}

/// The side of a line that goes along one axis: 1 if `ahead`, seen in the direction of the line, else 0.
fn side_of_axis(ahead: bool, direction: Fixed) -> i32 {
    let is_back = if ahead {
        direction > Fixed(0)
    } else {
        direction < Fixed(0)
    };
    is_back as i32
}
/// The side of `line` the point is on: 0 front, 1 back.
fn point_on_divline_side(x: Fixed, y: Fixed, line: Divline) -> i32 {
    if line.dx == Fixed(0) {
        return side_of_axis(x <= line.x, line.dy);
    }
    if line.dy == Fixed(0) {
        return side_of_axis(y <= line.y, -line.dx);
    }
    let dx = x - line.x;
    let dy = y - line.y;
    if line.dy ^ line.dx ^ dx ^ dy < Fixed(0) {
        // the signs are enough to tell
        return (line.dy ^ dx < Fixed(0)) as i32;
    }
    let left = line.dy.sar(8) * dx.sar(8);
    let right = dy.sar(8) * line.dx.sar(8);
    (right >= left) as i32
}
/// How far along `path` it crosses `line`, as a fraction of its length; 0 if they are parallel.
pub fn intercept_vector(path: Divline, line: Divline) -> Fixed {
    let den = line.dy.sar(8) * path.dx - line.dx.sar(8) * path.dy;
    if den == Fixed(0) {
        return Fixed(0);
    }
    let num = (line.x - path.x).sar(8) * line.dy + (path.y - line.y).sar(8) * line.dx;
    num / den
}

/// The vertical gap a two-sided line leaves between its sectors.
#[derive(Copy, Clone)]
pub struct LineOpening {
    pub top: Fixed,
    pub bottom: Fixed,
    pub range: Fixed,
    /// The lower of the two floors.
    pub lowfloor: Fixed,
}

impl Level {
    /// The column of the blockmap that holds `x`, which may be outside of it.
    pub fn block_column(&self, x: Fixed) -> i32 {
        (x - self.bmaporgx) >> MAPBLOCKSHIFT
    }
    /// The row of the blockmap that holds `y`, which may be outside of it.
    pub fn block_row(&self, y: Fixed) -> i32 {
        (y - self.bmaporgy) >> MAPBLOCKSHIFT
    }
    /// Where the block is in the lists, if it is in the map.
    fn block_index(&self, column: i32, row: i32) -> Option<usize> {
        let inside = (0..self.bmapwidth).contains(&column) && (0..self.bmapheight).contains(&row);
        inside.then_some((row * self.bmapwidth + column) as usize)
    }
    /// The columns and rows of the blocks that `bbox` touches if it is made larger by `margin`.
    pub fn blocks_around(
        &self,
        bbox: &[Fixed; 4],
        margin: Fixed,
    ) -> (RangeInclusive<i32>, RangeInclusive<i32>) {
        let columns =
            self.block_column(bbox[BOXLEFT] - margin)..=self.block_column(bbox[BOXRIGHT] + margin);
        let rows = self.block_row(bbox[BOXBOTTOM] - margin)..=self.block_row(bbox[BOXTOP] + margin);
        (columns, rows)
    }

    /// The side of `line` the point is on: 0 front, 1 back.
    pub fn point_on_line_side(&self, x: Fixed, y: Fixed, line: LineRef) -> i32 {
        let line = &self[line];
        let start = &self[line.v1];
        if line.dx == Fixed(0) {
            return side_of_axis(x <= start.x, line.dy);
        }
        if line.dy == Fixed(0) {
            return side_of_axis(y <= start.y, -line.dx);
        }
        let left = Fixed(line.dy >> FRACBITS) * (x - start.x);
        let right = (y - start.y) * Fixed(line.dx >> FRACBITS);
        (right >= left) as i32
    }
    /// Whether the box has parts on both sides of the endless line through `line`.
    pub fn box_crosses_line(&self, bbox: &[Fixed; 4], line: LineRef) -> bool {
        let start = &self[self[line].v1];
        let (left, right) = (bbox[BOXLEFT], bbox[BOXRIGHT]);
        let (top, bottom) = (bbox[BOXTOP], bbox[BOXBOTTOM]);
        let side = |x, y| self.point_on_line_side(x, y, line);
        match self[line].slopetype {
            Slopetype::Horizontal => (top > start.y) != (bottom > start.y),
            Slopetype::Vertical => (right < start.x) != (left < start.x),
            Slopetype::Positive => side(left, top) != side(right, bottom),
            Slopetype::Negative => side(right, top) != side(left, bottom),
        }
    }
    fn divline(&self, line: LineRef) -> Divline {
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
        let Some(back) = line.backsector else {
            open.range = Fixed(0);
            return *open;
        };
        let front = &self.level[line.frontsector];
        let back = &self.level[back];
        open.top = front.ceilingheight.min(back.ceilingheight);
        open.bottom = front.floorheight.max(back.floorheight);
        open.lowfloor = front.floorheight.min(back.floorheight);
        open.range = open.top - open.bottom;
        *open
    }

    /// Takes a thing out of the lists of its sector and its block, before it moves.
    pub fn unlink_mobj(&mut self, mo: MobjRef) {
        let (thinkers, level) = (&mut self.thinkers, &mut self.level);
        let thing = thinkers[mo];
        if !thing.has(MobjFlags::NOSECTOR) {
            if let Some(next) = thinkers.get_mut(thing.snext) {
                next.sprev = thing.sprev;
            }
            if let Some(prev) = thinkers.get_mut(thing.sprev) {
                prev.snext = thing.snext;
            } else {
                let sector = level[thing.subsector].sector;
                level[sector].thinglist = thing.snext;
            }
        }
        if !thing.has(MobjFlags::NOBLOCKMAP) {
            if let Some(next) = thinkers.get_mut(thing.bnext) {
                next.bprev = thing.bprev;
            }
            if let Some(prev) = thinkers.get_mut(thing.bprev) {
                prev.bnext = thing.bnext;
            } else {
                let (column, row) = (level.block_column(thing.x), level.block_row(thing.y));
                if let Some(block) = level.block_index(column, row) {
                    level.blocklinks[block] = thing.bnext;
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
        if !flags.intersects(MobjFlags::NOSECTOR) {
            let sector = level[subsector].sector;
            let head = level[sector].thinglist.replace(mo);
            thing.sprev = None;
            thing.snext = head;
            if let Some(head) = thinkers.get_mut(head) {
                head.sprev = Some(mo);
            }
        }
        if !flags.intersects(MobjFlags::NOBLOCKMAP) {
            let block = level.block_index(level.block_column(x), level.block_row(y));
            let head = block.and_then(|block| level.blocklinks[block].replace(mo));
            let thing = &mut thinkers[mo];
            thing.bprev = None;
            thing.bnext = head;
            if let Some(head) = head {
                thinkers[head].bprev = Some(mo);
            }
        }
    }
}

/// Calls `func` for the lines in a block that were not visited since `validcount` was raised.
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
    let entry = |g: &Sim, i: usize| g.world.level.blockmaplump.get(i).copied().unwrap_or(-1);
    let mut next = entry(g, 4 + block) as usize;
    loop {
        let number = entry(g, next);
        if number == -1 {
            return true;
        }
        next += 1;
        let line = LineRef(number as usize);
        let level = &mut g.world.level;
        let validcount = level.validcount;
        if level[line].validcount != validcount {
            level[line].validcount = validcount;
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
    let mut next = g.world.level.blocklinks[block];
    while let Some(mo) = next {
        if !func(g, mo) {
            return false;
        }
        // `func` may have moved or removed the thing
        next = g.world[mo].bnext;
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
            point_on_divline_side(v1.x, v1.y, trace),
            point_on_divline_side(v2.x, v2.y, trace),
        )
    } else {
        (
            level.point_on_line_side(trace.x, trace.y, line),
            level.point_on_line_side(trace.x + trace.dx, trace.y + trace.dy, line),
        )
    };
    if start_side != end_side {
        let frac = intercept_vector(trace, level.divline(line));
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
    let start_side = point_on_divline_side(diagonal.x, diagonal.y, trace);
    let end_side = point_on_divline_side(x + radius, y + rise, trace);
    if start_side != end_side {
        let frac = intercept_vector(trace, diagonal);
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
    if number > MAXINTERCEPTS_ORIGINAL {
        intercepts_overrun(g, number - MAXINTERCEPTS_ORIGINAL - 1, intercept);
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
        InterceptTarget::Thing(thing) => (0, thing.0.get() as i32),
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
        Overrun::LowFloor => opening.lowfloor = Fixed(value),
        Overrun::OpenBottom => opening.bottom = Fixed(value),
        Overrun::OpenTop => opening.top = Fixed(value),
        Overrun::OpenRange => opening.range = Fixed(value),
        Overrun::BulletSlope => world.weapons.bulletslope = Fixed(value),
        Overrun::BmapWidth => world.level.bmapwidth = value,
        Overrun::BmapOrgX => world.level.bmaporgx = Fixed(value),
        Overrun::BmapOrgY => world.level.bmaporgy = Fixed(value),
        Overrun::BmapHeight => world.level.bmapheight = value,
        Overrun::PlayerStarts => {
            // each start is five numbers of 16 bits
            let number = offset / 2;
            for (number, value) in [(number, value as i16), (number + 1, (value >> 16) as i16)] {
                let Some(start) = world.level.playerstarts.get_mut(number / 5) else {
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
        let block = from >> MAPBLOCKSHIFT;
        let last_block = to >> MAPBLOCKSHIFT;
        let step = (last_block - block).signum();
        let in_block = from.sar(MAPBTOFRAC) & (FRACUNIT - Fixed(1));
        let partial = match step {
            1 => FRACUNIT - in_block,
            -1 => in_block,
            _ => FRACUNIT,
        };
        let slope = if step == 0 {
            256 * FRACUNIT
        } else {
            other / (to - from).wrapping_abs()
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
    level.validcount += 1;
    // a path along the border of two blocks would miss one of them
    let on_border = |distance: Fixed| distance.0 & ((1 << MAPBLOCKSHIFT) - 1) == 0;
    if on_border(x1 - level.bmaporgx) {
        x1 += FRACUNIT;
    }
    if on_border(y1 - level.bmaporgy) {
        y1 += FRACUNIT;
    }
    let trace = Divline {
        x: x1,
        y: y1,
        dx: x2 - x1,
        dy: y2 - y1,
    };
    let (x1, y1) = (x1 - level.bmaporgx, y1 - level.bmaporgy);
    let (x2, y2) = (x2 - level.bmaporgx, y2 - level.bmaporgy);
    g.world.traversal.trace = trace;
    g.world.traversal.intercepts.clear();

    let columns = PathAxis::new(x1, x2, trace.dy);
    let rows = PathAxis::new(y1, y2, trace.dx);
    // where the path crosses the next border of a column and of a row
    let mut yintercept = y1.sar(MAPBTOFRAC) + columns.partial * columns.slope;
    let mut xintercept = x1.sar(MAPBTOFRAC) + rows.partial * rows.slope;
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
                lowfloor: Fixed(0),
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
