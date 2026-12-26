//! The floors of a level in convex pieces, one for each subsector.
use crate::geometry::Point;
use crate::level::Level;

#[derive(Default)]
pub struct Pieces {
    /// The level, how old it was and how many lines it has, to notice that another one has started.
    level: Option<(usize, usize, i32, usize)>,
    pub shapes: Vec<Vec<Point>>,
}

impl Pieces {
    /// Whether another level has started, or the same one again; the pieces are those of the new one then.
    pub fn update(&mut self, level: &Level) -> bool {
        let rules = level.scene.rules;
        let lines = level.scene.world.level.lines.len();
        let now = (rules.episode, rules.map, level.time(), lines);
        let is_same = self.level.is_some_and(|before| {
            (before.0, before.1, before.3) == (now.0, now.1, now.3) && now.2 >= before.2
        });
        self.level = Some(now);
        if !is_same {
            self.shapes = level.floor_shapes();
        }
        !is_same
    }
}
