//! Floor movers and stair building (C: p_floor.c).
use crate::play::level::{Level, Sector};
use crate::play::movement::change_sector;
use crate::play::sim::Sim;
use crate::play::surroundings::{
    TaggedSectors, find_highest_floor_surrounding, find_lowest_ceiling_surrounding,
    find_lowest_floor_surrounding, find_next_highest_floor,
};
use crate::prelude::*;
use crate::render::assets::Assets;
use crate::sound::channels::{SoundOrigin, start_sound};
use serde::{Deserialize, Serialize};

/// Which way a floor, a ceiling or a glowing light is going.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Direction {
    Down,
    Up,
}

/// The surface of a sector that a mover moves.
#[derive(Copy, Clone)]
enum Plane {
    Floor,
    Ceiling,
}

/// How far a floor or ceiling got in a tic.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Progress {
    Moved,
    /// A thing is in the way.
    Blocked,
    Arrived,
}

#[derive(
    Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default, Serialize, Deserialize,
)]
pub enum FloorKind {
    #[default]
    LowerFloor,
    LowerFloorToLowest,
    TurboLower,
    RaiseFloor,
    RaiseFloorToNearest,
    RaiseToTexture,
    LowerAndChange,
    RaiseFloor24,
    RaiseFloor24andChange,
    RaiseFloorCrush,
    RaiseFloorTurbo,
    DonutRaise,
    RaiseFloor512,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Stair {
    Build8,
    Turbo16,
}

#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct FloorMover {
    pub kind: FloorKind,
    pub crush: bool,
    pub sector: SectorRef,
    pub direction: Direction,
    pub new_special: SectorSpecial,
    pub texture: usize,
    pub target_height: Fixed,
    pub speed: Fixed,
}

pub const FLOOR_SPEED: Fixed = FRACUNIT;

fn plane_height(sector: &mut Sector, plane: Plane) -> &mut Fixed {
    match plane {
        Plane::Floor => &mut sector.floor_height,
        Plane::Ceiling => &mut sector.ceiling_height,
    }
}

/// Moves the floor of `sector` by one tic towards `dest`, and back if a thing is in the way. With
/// `crush` it stays where it got to.
pub fn move_floor(
    g: &mut Sim,
    sector: SectorRef,
    direction: Direction,
    speed: Fixed,
    dest: Fixed,
    crush: bool,
) -> Progress {
    move_plane(g, sector, Plane::Floor, direction, speed, dest, crush)
}

/// `move_floor` for the ceiling.
pub fn move_ceiling(
    g: &mut Sim,
    sector: SectorRef,
    direction: Direction,
    speed: Fixed,
    dest: Fixed,
    crush: bool,
) -> Progress {
    move_plane(g, sector, Plane::Ceiling, direction, speed, dest, crush)
}

fn move_plane(
    g: &mut Sim,
    sector: SectorRef,
    plane: Plane,
    direction: Direction,
    speed: Fixed,
    dest: Fixed,
    crush: bool,
) -> Progress {
    let height = *plane_height(&mut g.world.level[sector], plane);
    let (next, arrived) = match direction {
        Direction::Down => (height - speed, height - speed < dest),
        Direction::Up => (height + speed, height + speed > dest),
    };
    let next = if arrived { dest } else { next };
    *plane_height(&mut g.world.level[sector], plane) = next;
    let blocked = change_sector(g, sector, crush);
    if blocked && !arrived {
        match (plane, direction) {
            // vanilla bug, kept: a rising ceiling goes on whatever is in the way
            (Plane::Ceiling, Direction::Up) => return Progress::Moved,
            (Plane::Floor, Direction::Up) | (Plane::Ceiling, Direction::Down) if crush => {
                return Progress::Blocked;
            }
            _ => {}
        }
    }
    if blocked {
        *plane_height(&mut g.world.level[sector], plane) = height;
        change_sector(g, sector, crush);
    }
    match (arrived, blocked) {
        (true, _) => Progress::Arrived,
        (false, true) => Progress::Blocked,
        (false, false) => Progress::Moved,
    }
}

/// Runs a floor mover for one tic.
pub fn think_floor(g: &mut Sim, r: SpecialRef) {
    let floor = *g.world.thinkers.floor(r);
    let progress = move_floor(
        g,
        floor.sector,
        floor.direction,
        floor.speed,
        floor.target_height,
        floor.crush,
    );
    let origin = SoundOrigin::sector(floor.sector);
    if g.world.thinkers.level_time & 7 == 0 {
        start_sound(g, origin, Sfx::Stnmov);
    }
    if progress != Progress::Arrived {
        return;
    }
    let sector = &mut g.world.level[floor.sector];
    sector.special_data = None;
    if matches!(
        (floor.direction, floor.kind),
        (Direction::Up, FloorKind::DonutRaise) | (Direction::Down, FloorKind::LowerAndChange)
    ) {
        sector.special = floor.new_special;
        sector.floor_flat = floor.texture;
    }
    g.world.thinkers.remove_special(r);
    start_sound(g, origin, Sfx::Pstop);
}

/// The height of the shortest lower texture around `sector`.
fn shortest_lower_texture(level: &Level, assets: &Assets, sector: SectorRef) -> Fixed {
    level
        .lines_of(sector)
        .iter()
        .map(|&line| &level[line])
        .filter(|line| line.flags.intersects(LineFlags::TWOSIDED))
        .flat_map(|line| [line.side(0), line.side(1)])
        .map(|side| assets.textures[level.sides[side].bottom_texture].height)
        .fold(Fixed::MAX, Fixed::min)
}

/// Where a new floor mover of this kind in `sector` is headed.
fn floor_destination(level: &Level, assets: &Assets, sector: SectorRef, kind: FloorKind) -> Fixed {
    let height = level[sector].floor_height;
    match kind {
        FloorKind::LowerFloor => find_highest_floor_surrounding(level, sector),
        FloorKind::LowerFloorToLowest | FloorKind::LowerAndChange => {
            find_lowest_floor_surrounding(level, sector)
        }
        FloorKind::TurboLower => {
            let highest = find_highest_floor_surrounding(level, sector);
            if highest != height {
                highest + 8 * FRACUNIT
            } else {
                highest
            }
        }
        FloorKind::RaiseFloor | FloorKind::RaiseFloorCrush => {
            let lowest =
                find_lowest_ceiling_surrounding(level, sector).min(level[sector].ceiling_height);
            if kind == FloorKind::RaiseFloorCrush {
                lowest - 8 * FRACUNIT
            } else {
                lowest
            }
        }
        FloorKind::RaiseFloorTurbo | FloorKind::RaiseFloorToNearest => {
            find_next_highest_floor(level, sector)
        }
        FloorKind::RaiseFloor24 | FloorKind::RaiseFloor24andChange => height + 24 * FRACUNIT,
        FloorKind::RaiseFloor512 => height + 512 * FRACUNIT,
        FloorKind::RaiseToTexture => height + shortest_lower_texture(level, assets, sector),
        FloorKind::DonutRaise => unreachable!("made by start_donuts"),
    }
}

/// The flat and special that a floor which lowers and changes ends up with: those of the first
/// neighbour already at the height it is headed for, or else its own flat and no special.
fn neighbour_model(level: &Level, sector: SectorRef, height: Fixed) -> (usize, SectorSpecial) {
    let model = level
        .lines_of(sector)
        .iter()
        .map(|&line| &level[line])
        .filter(|line| line.flags.intersects(LineFlags::TWOSIDED))
        .map(|line| {
            // the side of the line that faces away from this sector
            let front = level.sides[line.side(0)].sector;
            let away = if front == sector {
                line.side(1)
            } else {
                line.side(0)
            };
            &level[level.sides[away].sector]
        })
        .find(|model| model.floor_height == height);
    match model {
        Some(model) => (model.floor_flat, model.special),
        None => (level[sector].floor_flat, SectorSpecial::NONE),
    }
}

/// Adds a floor mover to the thinkers and to its sector.
pub fn add_floor(g: &mut Sim, floor: FloorMover) {
    let sector = floor.sector;
    g.world.level[sector].special_data = Some(g.world.thinkers.add_special(floor));
}

/// Starts a floor in every sector with the tag of `line` that has no special running; false if
/// there was none.
pub fn start_floors(g: &mut Sim, line: LineRef, kind: FloorKind) -> bool {
    let Line {
        tag, front_sector, ..
    } = g.world.level[line];
    start_all(g, tag, kind, Some(front_sector))
}

/// `start_floors` without a line, for the kinds that do not copy from it.
pub fn start_tagged_floors(g: &mut Sim, tag: i32, kind: FloorKind) -> bool {
    start_all(g, tag, kind, None)
}

fn start_all(g: &mut Sim, tag: i32, kind: FloorKind, front: Option<SectorRef>) -> bool {
    let direction = match kind {
        FloorKind::LowerFloor
        | FloorKind::LowerFloorToLowest
        | FloorKind::TurboLower
        | FloorKind::LowerAndChange => Direction::Down,
        _ => Direction::Up,
    };
    let speed = match kind {
        FloorKind::TurboLower | FloorKind::RaiseFloorTurbo => Fixed(FLOOR_SPEED.0 * 4),
        _ => FLOOR_SPEED,
    };
    let mut tagged = TaggedSectors::new(tag);
    let mut started = false;
    while let Some(sector) = tagged.next_idle(&g.world.level) {
        started = true;
        let level = &g.world.level;
        let target_height = floor_destination(level, g.assets, sector, kind);
        let (texture, new_special) = if kind == FloorKind::LowerAndChange {
            neighbour_model(level, sector, target_height)
        } else {
            (0, SectorSpecial::NONE)
        };
        add_floor(
            g,
            FloorMover {
                kind,
                crush: kind == FloorKind::RaiseFloorCrush,
                sector,
                direction,
                new_special,
                texture,
                target_height,
                speed,
            },
        );
        if kind == FloorKind::RaiseFloor24andChange {
            let front = &g.world.level[front.expect("only a line starts this kind")];
            let (floor_flat, special) = (front.floor_flat, front.special);
            let sector = &mut g.world.level[sector];
            sector.floor_flat = floor_flat;
            sector.special = special;
        }
    }
    started
}

/// The sector of the step after `from`: behind a line that has `from` in front, with the same flat
/// and no special running. Raises `height` to that of the step.
fn next_step(
    level: &Level,
    from: SectorRef,
    flat: usize,
    height: &mut Fixed,
    stairsize: Fixed,
) -> Option<SectorRef> {
    for &line in level.lines_of(from) {
        let line = &level[line];
        if !line.flags.intersects(LineFlags::TWOSIDED) || line.front_sector != from {
            continue;
        }
        let next = line
            .back_sector
            .expect("a two-sided line has a back sector");
        if level[next].floor_flat != flat {
            continue;
        }
        // vanilla bug, kept: a busy sector raises the following steps too
        *height += stairsize;
        if level[next].special_data.is_none() {
            return Some(next);
        }
    }
    None
}

/// Starts stairs from every sector with `tag` that has no special running; false if there was
/// none.
pub fn build_stairs(g: &mut Sim, tag: i32, kind: Stair) -> bool {
    let (speed, stairsize) = match kind {
        Stair::Build8 => (FLOOR_SPEED / 4, 8 * FRACUNIT),
        Stair::Turbo16 => (Fixed(FLOOR_SPEED.0 * 4), 16 * FRACUNIT),
    };
    let step = |sector, target_height| FloorMover {
        kind: FloorKind::LowerFloor,
        crush: false,
        sector,
        direction: Direction::Up,
        new_special: SectorSpecial::NONE,
        texture: 0,
        target_height,
        speed,
    };
    let mut tagged = TaggedSectors::new(tag);
    let mut started = false;
    while let Some(mut sector) = tagged.next_idle(&g.world.level) {
        started = true;
        let flat = g.world.level[sector].floor_flat;
        let mut height = g.world.level[sector].floor_height + stairsize;
        add_floor(g, step(sector, height));
        while let Some(next) = next_step(&g.world.level, sector, flat, &mut height, stairsize) {
            sector = next;
            add_floor(g, step(sector, height));
            // vanilla bug, kept: the search for tagged sectors goes on from the last step
            tagged.resume_after(sector);
        }
    }
    started
}
