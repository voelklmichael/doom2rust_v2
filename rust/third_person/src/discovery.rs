//! What the player has seen of the level: the view shows nothing else.
use crate::geometry::{Point, Sight, outward};
use crate::level::{Level, Line};
use doom_sim::prelude::LineFlags;

#[derive(Default)]
pub struct Discovery {
    /// The level and how old it was, to notice that another one has started.
    level: Option<(usize, usize, i32)>,
    /// The shape of the floor of each subsector.
    pub shapes: Vec<Vec<Point>>,
    /// The subsectors that were seen.
    pub floors: Vec<bool>,
    /// The lines that were seen and stand next to such a floor.
    pub walls: Vec<bool>,
}

impl Discovery {
    /// Adds what the player sees now. `lines` are those of the level as the player sees them.
    pub fn update(&mut self, level: &Level, lines: &[Line], sight: &Sight) {
        let (rules, time) = (level.scene.rules, level.time());
        // another level, or the same one started again
        let is_same = |(episode, map, before)| {
            (episode, map) == (rules.episode, rules.map)
                && time >= before
                && self.walls.len() == lines.len()
        };
        if !self.level.is_some_and(is_same) {
            self.start(level, lines);
        }
        self.level = Some((rules.episode, rules.map, time));

        // The eyes of the player also look into pieces that turn out to be wholly behind a wall.
        for &floor in level.scene.seen {
            if !self.floors[floor] && sight.reaches_piece(&self.shapes[floor]) {
                self.floors[floor] = true;
            }
        }
        for (line, is_seen) in lines.iter().zip(&mut self.walls) {
            if !*is_seen && line.flags.intersects(LineFlags::MAPPED) {
                *is_seen = borders(line, |point| self.floors[level.subsector_at(point)]);
            }
        }
    }

    /// Forgets the last level. A savegame knows which walls were seen: what is in front of them was seen too.
    fn start(&mut self, level: &Level, lines: &[Line]) {
        self.shapes = level.floor_shapes();
        self.floors = vec![false; self.shapes.len()];
        self.walls = vec![false; lines.len()];
        let was_seen = |line: &&Line| line.flags.intersects(LineFlags::MAPPED);
        for line in lines.iter().filter(was_seen) {
            borders(line, |point| {
                self.floors[level.subsector_at(point)] = true;
                false
            });
        }
    }
}

/// Whether `is_floor` is true for any of a few spots beside this line.
fn borders(line: &Line, mut is_floor: impl FnMut(Point) -> bool) -> bool {
    let (a, b) = (line.a, line.b);
    let out = outward(a, b);
    // the back of a one-sided wall is solid rock
    let faces: &[f32] = if line.back.is_some() {
        &[-1.0, 1.0]
    } else {
        &[-1.0]
    };
    faces.iter().any(|&face| {
        [0.1, 0.5, 0.9].iter().any(|&t| {
            is_floor([
                a[0] + (b[0] - a[0]) * t + out[0] * face,
                a[1] + (b[1] - a[1]) * t + out[1] * face,
            ])
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::is_inside;
    use crate::level::tests::line;

    #[test]
    fn walls_away_from_seen_floor_are_left_out() {
        let square = [[0.0, 0.0], [0.0, 64.0], [64.0, 64.0], [64.0, 0.0]];
        let beside = line([0.0, 0.0], [0.0, 64.0], None);
        let away = line([80.0, 0.0], [80.0, 64.0], None);
        assert!(borders(&beside, |p| is_inside(&square, p)));
        assert!(!borders(&away, |p| is_inside(&square, p)));
    }
}
