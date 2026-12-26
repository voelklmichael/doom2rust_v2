//! The mouse as a controller: walk to a spot (finding a way around the walls), attack an enemy, or just shoot in a
//! direction.
use doom_level_3d::geometry::{Point, Sight, distance, distance_to_line};
use doom_level_3d::level::{Level, Line, angle, radians};
use doom_sim::prelude::{LineFlags, MobjRef, PlayerState, WeaponType};
use doom_sim::steering::{Steer, SteerPace};
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::f32::consts::TAU;

/// Side of a square of the path finding grid, in map units.
const CELL: f32 = 16.0;
/// How near the middle of a square may come to a wall (the player's radius is 16).
const CLEARANCE: f32 = 15.0;
/// How high the player can step, and how much room they need.
const STEP: f32 = 24.0;
const HEADROOM: f32 = 56.0;
/// How near the player has to come to a corner of the path.
const NEAR: f32 = 20.0;
/// Tics of firing after facing the target, so that a short right click still gets its shot.
const SHOT_TICS: i32 = 6;
/// How long the player may stay on the spot before giving up.
const PATIENCE: i32 = 70;

#[derive(Copy, Clone)]
pub enum Goal {
    Walk(Point),
    Attack(MobjRef),
    Shoot(Point),
}

/// A square of the grid: column and row.
type Cell = (usize, usize);

/// The squares of the level one cannot stand in.
struct Grid {
    origin: Point,
    width: usize,
    height: usize,
    blocked: Vec<bool>,
}

fn stops_walking(line: &Line) -> bool {
    let front = line.front;
    let Some(back) = line.back else { return true };
    let opening = front.ceiling.min(back.ceiling) - front.floor.max(back.floor);
    // shut doors can be opened on the way, secret ones are left to the player
    line.flags.intersects(LineFlags::BLOCKING)
        || (front.floor - back.floor).abs() > STEP
        || (opening < HEADROOM && !line.is_shut_door())
}

impl Grid {
    fn new(lines: &[Line]) -> Self {
        let mut min = [f32::MAX; 2];
        let mut max = [f32::MIN; 2];
        for p in lines.iter().flat_map(|line| [line.a, line.b]) {
            for i in 0..2 {
                min[i] = min[i].min(p[i]);
                max[i] = max[i].max(p[i]);
            }
        }
        let width = ((max[0] - min[0]) / CELL) as usize + 1;
        let height = ((max[1] - min[1]) / CELL) as usize + 1;
        let mut grid = Self {
            origin: min,
            width,
            height,
            blocked: vec![false; width * height],
        };
        for line in lines.iter().filter(|line| stops_walking(line)) {
            let (a, b) = (line.a, line.b);
            let low = grid.cell([a[0].min(b[0]) - CLEARANCE, a[1].min(b[1]) - CLEARANCE]);
            let high = grid.cell([a[0].max(b[0]) + CLEARANCE, a[1].max(b[1]) + CLEARANCE]);
            for y in low.1..=high.1 {
                for x in low.0..=high.0 {
                    if distance_to_line(grid.middle((x, y)), a, b) < CLEARANCE {
                        grid.blocked[y * width + x] = true;
                    }
                }
            }
        }
        grid
    }

    fn cell(&self, p: Point) -> Cell {
        let at = |i: usize, n: usize| (((p[i] - self.origin[i]) / CELL) as usize).min(n - 1);
        (at(0, self.width), at(1, self.height))
    }

    fn middle(&self, cell: Cell) -> Point {
        [
            self.origin[0] + (cell.0 as f32 + 0.5) * CELL,
            self.origin[1] + (cell.1 as f32 + 0.5) * CELL,
        ]
    }

    fn index(&self, cell: Cell) -> usize {
        cell.1 * self.width + cell.0
    }

    fn is_free(&self, cell: Cell) -> bool {
        !self.blocked[self.index(cell)]
    }

    /// Nothing in the way of a straight walk.
    fn is_clear(&self, a: Point, b: Point) -> bool {
        let steps = (distance(a, b) / (CELL / 4.0)) as usize + 1;
        (1..=steps).all(|i| {
            let t = i as f32 / steps as f32;
            self.is_free(self.cell([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]))
        })
    }

    /// Corners to walk through from `from` to `to`, or as near to `to` as one can get.
    fn path(&self, from: Point, to: Point) -> Vec<Point> {
        let mut points = self.cells(from, to);
        if let Some(last) = points.last_mut()
            && self.cell(*last) == self.cell(to)
            && self.is_free(self.cell(to))
        {
            *last = to;
        }
        // leave out the points that can be walked past in a straight line
        let mut path = Vec::new();
        let mut at = from;
        let mut i = 0;
        while i < points.len() {
            let mut next = points.len() - 1;
            while next > i && !self.is_clear(at, points[next]) {
                next -= 1;
            }
            at = points[next];
            path.push(at);
            i = next + 1;
        }
        path
    }

    /// The middles of the squares of the shortest way.
    fn cells(&self, from: Point, to: Point) -> Vec<Point> {
        const DIRECTIONS: [(isize, isize); 8] = [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ];
        let goal = self.cell(to);
        // what is still to go at least: 10 for each square, 14 across
        let rest = |cell: Cell| {
            let (dx, dy) = (cell.0.abs_diff(goal.0), cell.1.abs_diff(goal.1));
            10 * dx.max(dy) + 4 * dx.min(dy)
        };
        let start = self.index(self.cell(from));
        let mut cost = vec![usize::MAX; self.blocked.len()];
        let mut parent = vec![start; self.blocked.len()];
        let mut open = BinaryHeap::new();
        cost[start] = 0;
        let mut best = (rest(self.cell(from)), start);
        open.push(Reverse(best));
        while let Some(Reverse((_, i))) = open.pop() {
            let cell = (i % self.width, i / self.width);
            best = best.min((rest(cell), i));
            if cell == goal {
                break;
            }
            // standing against a wall, the first steps may lead through squares too close to it
            let is_leaving = self.blocked[i];
            for (dx, dy) in DIRECTIONS {
                let (Some(x), Some(y)) =
                    (cell.0.checked_add_signed(dx), cell.1.checked_add_signed(dy))
                else {
                    continue;
                };
                if x >= self.width || y >= self.height {
                    continue;
                }
                let is_near = distance(self.middle((x, y)), from) < 24.0;
                let is_diagonal = dx != 0 && dy != 0;
                if !self.is_free((x, y)) && !(is_leaving && is_near)
                    || is_diagonal && !(self.is_free((x, cell.1)) && self.is_free((cell.0, y)))
                {
                    continue;
                }
                let next = self.index((x, y));
                let through = cost[i] + if is_diagonal { 14 } else { 10 };
                if through < cost[next] {
                    cost[next] = through;
                    parent[next] = i;
                    open.push(Reverse((through + rest((x, y)), next)));
                }
            }
        }
        let mut last = best.1;
        let mut cells = vec![last];
        while last != start {
            last = parent[last];
            cells.push(last);
        }
        let middle = |&i: &usize| self.middle((i % self.width, i / self.width));
        cells.iter().rev().map(middle).collect()
    }
}

/// Carries out what the mouse asks for.
#[derive(Default)]
pub struct Pilot {
    goal: Option<Goal>,
    /// Is the button of the goal still down?
    is_held: bool,
    /// Tics spent facing what is to be shot.
    aimed: i32,
    path: Vec<Point>,
    /// Where the current path was meant to lead.
    planned: Option<Point>,
    /// Where the player was a while ago and when, for giving up.
    stuck: (Point, i32),
}

impl Pilot {
    pub fn set(&mut self, goal: Goal) {
        self.is_held = true;
        match (goal, self.goal) {
            // holding the button on much the same spot keeps the path
            (Goal::Walk(a), Some(Goal::Walk(b))) if distance(a, b) < 24.0 => return,
            (Goal::Shoot(_), Some(Goal::Shoot(_))) => {}
            _ => {
                self.aimed = 0;
                self.planned = None;
            }
        }
        self.goal = Some(goal);
    }

    /// The button was let go: a walk or an attack goes on to its end, a shot is finished.
    pub fn release(&mut self) {
        self.is_held = false;
    }

    pub fn stop(&mut self) {
        self.goal = None;
        self.planned = None;
        self.aimed = 0;
    }

    pub fn is_attacking(&self) -> bool {
        matches!(self.goal, Some(Goal::Attack(_)))
    }

    /// The place being walked to, for marking it.
    pub fn destination(&self) -> Option<Point> {
        match self.goal {
            Some(Goal::Walk(p)) => Some(p),
            _ => None,
        }
    }

    /// The steering for the next tic. It ends when the goal is reached.
    pub fn steer(&mut self, level: &Level) -> Option<Steer> {
        let steer = self.goal.and_then(|goal| self.pursue(goal, level));
        if steer.is_none() && !self.is_held {
            self.stop();
        }
        steer
    }

    fn pursue(&mut self, goal: Goal, level: &Level) -> Option<Steer> {
        let player = level.player();
        if player.player_state != PlayerState::Live {
            self.stop();
            return None;
        }
        let body = level.body()?;
        let at = doom_level_3d::level::ground_of(body);
        let heading = |to: Point| (to[1] - at[1]).atan2(to[0] - at[0]);
        let shoot = |to: Point| Steer {
            heading: angle(heading(to)),
            pace: SteerPace::Stand,
            attack: true,
            open: false,
        };
        match goal {
            Goal::Walk(to) => self.walk(level, at, to),
            Goal::Shoot(to) => {
                let off = (heading(to) - radians(body.angle)).rem_euclid(TAU);
                if off.min(TAU - off) < 0.05 {
                    self.aimed += 1;
                }
                (self.is_held || self.aimed <= SHOT_TICS).then(|| shoot(to))
            }
            Goal::Attack(id) => {
                let things = level.things();
                let Some(enemy) = things.iter().find(|t| t.id == id && t.is_target()) else {
                    self.stop();
                    return None;
                };
                let to = enemy.ground();
                // fist and chainsaw have to get there first
                let weapon = player.ready_weapon;
                let is_melee = matches!(weapon, WeaponType::Fist | WeaponType::Chainsaw);
                let can_hit = (!is_melee || distance(at, to) < 64.0) && {
                    let walls = level.lines().filter(Line::is_opaque);
                    Sight::new(at, walls.map(|line| (line.a, line.b))).reaches(to)
                };
                if can_hit {
                    self.stuck = (at, level.time());
                    return Some(shoot(to));
                }
                self.walk(level, at, to)
            }
        }
    }

    fn walk(&mut self, level: &Level, at: Point, to: Point) -> Option<Steer> {
        let time = level.time();
        let lines: Vec<Line> = level.lines().collect();
        if self.planned.is_none_or(|p| distance(p, to) > 48.0) {
            self.path = Grid::new(&lines).path(at, to);
            self.planned = Some(to);
            self.stuck = (at, time);
        }
        while self.path.len() > 1 && distance(at, self.path[0]) < NEAR {
            self.path.remove(0);
        }
        let next = *self.path.first()?;
        let far = distance(at, next);
        if distance(at, self.stuck.0) > 8.0 {
            self.stuck = (at, time);
        }
        if far < NEAR || time - self.stuck.1 > PATIENCE {
            return None;
        }
        let is_at_door = lines
            .iter()
            .any(|line| line.is_shut_door() && distance_to_line(at, line.a, line.b) < 56.0);
        let is_arriving = !self.is_held && self.path.len() == 1 && far < 96.0;
        Some(Steer {
            heading: angle((next[1] - at[1]).atan2(next[0] - at[0])),
            pace: if is_arriving {
                SteerPace::Walk
            } else {
                SteerPace::Run
            },
            attack: false,
            // pressed and let go, or the game takes it for one long press
            open: is_at_door && time % 16 < 2,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::tests::line;

    #[test]
    fn walks_around_a_wall() {
        // a room with a wall from the bottom that leaves a gap at the top
        let lines = [
            ([0.0, 0.0], [400.0, 0.0]),
            ([400.0, 0.0], [400.0, 400.0]),
            ([400.0, 400.0], [0.0, 400.0]),
            ([0.0, 400.0], [0.0, 0.0]),
            ([200.0, 0.0], [200.0, 300.0]),
        ]
        .map(|(a, b)| line(a, b, None));
        let path = Grid::new(&lines).path([100.0, 100.0], [300.0, 100.0]);
        assert!(path.iter().any(|p| p[1] > 310.0), "{path:?}");
        assert_eq!(path.last(), Some(&[300.0, 100.0]));
    }
}
