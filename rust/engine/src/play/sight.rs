//! Line-of-sight checks (C: p_sight.c).
use crate::play::level::Level;
use crate::play::sim::Sim;
use crate::prelude::*;
use core::cmp::Ordering;

/// One line of sight from a looker's eyes to a target, narrowed by the openings it crosses.
struct SightTrace {
    /// Eye height of the looker.
    eye_z: Fixed,
    /// Highest and lowest slope from the eyes that still reaches the target.
    top_slope: Fixed,
    bottom_slope: Fixed,
    /// From the looker to the target.
    line: Divline,
    target: (Fixed, Fixed),
    /// Marks lines already checked (`valid_count`).
    valid_count: i32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LineSide {
    Front,
    Back,
    On,
}

fn side_of((x, y): (Fixed, Fixed), line: Divline) -> LineSide {
    let zero = Fixed(0);
    let is_behind = if line.dx == zero {
        if x == line.x {
            return LineSide::On;
        }
        if x < line.x {
            line.dy > zero
        } else {
            line.dy < zero
        }
    } else if line.dy == zero {
        // vanilla bug, kept: compares x with the line's y
        if x == line.y {
            return LineSide::On;
        }
        if y <= line.y {
            line.dx < zero
        } else {
            line.dx > zero
        }
    } else {
        let left = (line.dy >> FRACBITS) * ((x - line.x) >> FRACBITS);
        let right = ((y - line.y) >> FRACBITS) * (line.dx >> FRACBITS);
        match right.cmp(&left) {
            Ordering::Equal => return LineSide::On,
            order => order == Ordering::Greater,
        }
    };
    if is_behind {
        LineSide::Back
    } else {
        LineSide::Front
    }
}

impl SightTrace {
    /// False if a line of subsector `num` blocks the sight.
    fn cross_subsector(&mut self, level: &mut Level, num: usize) -> bool {
        assert!(
            num < level.subsectors.len(),
            "P_CrossSubsector: ss {num} with numss = {}",
            level.subsectors.len()
        );
        let sub = SubsectorRef(num);
        let first = level[sub].first_line as usize;
        for i in 0..level[sub].line_count as usize {
            let seg = SegRef(first + i);
            let line = level[seg].linedef;
            if level[line].valid_count == self.valid_count {
                continue;
            }
            level[line].valid_count = self.valid_count;

            let (v1, v2) = (level[level[line].v1], level[level[line].v2]);
            if side_of((v1.x, v1.y), self.line) == side_of((v2.x, v2.y), self.line) {
                continue;
            }
            let wall = level.divline(line);
            if side_of(self.eye(), wall) == side_of(self.target, wall) {
                continue;
            }
            if level[line].back_sector.is_none()
                || !level[line].flags.intersects(LineFlags::TWO_SIDED)
            {
                return false;
            }
            let front = &level[level[seg].front_sector];
            let back = level[seg]
                .back_sector
                .expect("a seg of a two-sided line has a back sector");
            let back = &level[back];
            if front.floor_height == back.floor_height
                && front.ceiling_height == back.ceiling_height
            {
                continue;
            }
            let open_top = front.ceiling_height.min(back.ceiling_height);
            let open_bottom = front.floor_height.max(back.floor_height);
            if open_bottom >= open_top {
                return false;
            }
            let frac = self.line.crossing(wall);
            if front.floor_height != back.floor_height {
                self.bottom_slope = self.bottom_slope.max((open_bottom - self.eye_z) / frac);
            }
            if front.ceiling_height != back.ceiling_height {
                self.top_slope = self.top_slope.min((open_top - self.eye_z) / frac);
            }
            if self.top_slope <= self.bottom_slope {
                return false;
            }
        }
        true
    }

    /// False if something below BSP node `number` blocks the sight.
    fn cross_node(&mut self, level: &mut Level, number: usize) -> bool {
        if number & NF_SUBSECTOR != 0 {
            return self.cross_subsector(level, number & !NF_SUBSECTOR);
        }
        let node = &level.nodes[number];
        let [front, back] = node.children;
        let partition = node.line;
        let (near, near_side, far) = match side_of(self.eye(), partition) {
            LineSide::Back => (back, LineSide::Back, front),
            LineSide::Front | LineSide::On => (front, LineSide::Front, back),
        };
        self.cross_node(level, near)
            && (side_of(self.target, partition) == near_side || self.cross_node(level, far))
    }

    /// Where the looker is.
    fn eye(&self) -> (Fixed, Fixed) {
        (self.line.x, self.line.y)
    }
}

/// True if `t1` can see any part of `t2`.
pub fn check_sight(g: &mut Sim, t1: MobjRef, t2: MobjRef) -> bool {
    let looker = &g.world.thinkers[t1];
    let target = &g.world.thinkers[t2];

    // The REJECT lump rules out most sector pairs.
    let s1 = g.world.level[looker.subsector].sector.0;
    let s2 = g.world.level[target.subsector].sector.0;
    let pair = s1 * g.world.level.sector_count + s2;
    let reject = g.world.level.reject.get(pair >> 3);
    if reject.copied().unwrap_or(0) as i32 & (1 << (pair & 7)) != 0 {
        return false;
    }

    g.world.level.valid_count += 1;
    let eye_z = looker.z + looker.height - Fixed(looker.height >> 2);
    let mut trace = SightTrace {
        eye_z,
        top_slope: target.z + target.height - eye_z,
        bottom_slope: target.z - eye_z,
        line: Divline {
            x: looker.x,
            y: looker.y,
            dx: target.x - looker.x,
            dy: target.y - looker.y,
        },
        target: (target.x, target.y),
        valid_count: g.world.level.valid_count,
    };
    let level = &mut g.world.level;
    match level.nodes.len().checked_sub(1) {
        Some(root) => trace.cross_node(level, root),
        // a map with a single subsector has no nodes
        None => trace.cross_subsector(level, 0),
    }
}
