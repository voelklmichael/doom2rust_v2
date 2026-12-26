//! Walking the map from near to far, and finding where its walls can be seen (C: r_bsp.c).
use crate::prelude::*;
use crate::render::planes::Surface;
use crate::render::scene::{Renderer, Scene};

/// The columns that are filled from top to bottom, so that nothing farther away can be seen there:
/// ranges with their first and last column, from left to right. There are gaps between them.
#[derive(Default)]
pub struct SolidColumns(Vec<(i32, i32)>);

impl SolidColumns {
    /// How many ranges vanilla has room for.
    pub const MAX_RANGES: usize = 32;

    /// Leaves only what is outside of the view.
    pub fn clear(&mut self, columns: i32) {
        self.0.clear();
        self.0.extend([(i32::MIN, -1), (columns, i32::MAX)]);
    }

    /// Whether all of these columns are solid.
    fn contains(&self, first: i32, last: i32) -> bool {
        self.0
            .iter()
            .any(|&(start, end)| start <= first && last <= end)
    }

    /// The first part of these columns that is not solid.
    fn first_gap(&self, mut first: i32, last: i32) -> Option<(i32, i32)> {
        for &(start, end) in &self.0 {
            if first > last || end >= last && start <= first {
                return None;
            }
            if start > first {
                return Some((first, last.min(start - 1)));
            }
            first = first.max(end + 1);
        }
        None
    }

    fn add(&mut self, mut first: i32, mut last: i32, max_ranges: usize) {
        // it becomes one range with those it touches
        let from = self.0.partition_point(|&(_, end)| end < first - 1);
        let to = self.0.partition_point(|&(start, _)| start <= last + 1);
        if from < to {
            first = first.min(self.0[from].0);
            last = last.max(self.0[to - 1].1);
        }
        self.0.splice(from..to, [(first, last)]);
        assert!(self.0.len() <= max_ranges, "no more solidsegs");
    }
}

/// The subsector whose walls are drawn: its sector, and the planes that get what is seen of its floor
/// and ceiling. A plane that is seen from its back is none.
pub struct Front {
    pub sector: SectorRef,
    pub floor: Option<usize>,
    pub ceiling: Option<usize>,
}

impl Renderer {
    /// The first and the last column of what is seen between two directions, if any of it is in the
    /// view.
    fn columns_between(&self, left: Angle, right: Angle) -> Option<(i32, i32)> {
        let span = left - right;
        let mut left = left - self.pov.angle;
        let mut right = right - self.pov.angle;
        let edge = self.window.clip_angle;
        let whole_view = edge * 2;
        // how far an end is from the opposite edge of the view
        let from_right = left + edge;
        if from_right > whole_view {
            if from_right - whole_view >= span {
                return None;
            }
            left = edge;
        }
        let from_left = edge - right;
        if from_left > whole_view {
            if from_left - whole_view >= span {
                return None;
            }
            right = -edge;
        }
        let column = |angle: Angle| self.window.angle_to_x[(angle + ANG90).fine()];
        let (first, end) = (column(left), column(right));
        (first != end).then_some((first, end - 1))
    }

    /// Whether anything inside of the box may be seen.
    fn is_box_visible(&self, bounds: &Bounds) -> bool {
        let &Bounds {
            top,
            bottom,
            left,
            right,
        } = bounds;
        let is_left = self.pov.x <= left;
        let is_right = self.pov.x >= right;
        let is_above = self.pov.y >= top;
        let is_below = self.pov.y <= bottom;
        // the corners that are farthest to the left and to the right, as seen from here
        let (x1, x2) = if is_above {
            (right, left)
        } else if is_below {
            (left, right)
        } else if is_left {
            (left, left)
        } else if is_right {
            (right, right)
        } else {
            return true;
        };
        let (y1, y2) = if is_left {
            (top, bottom)
        } else if is_right {
            (bottom, top)
        } else if is_above {
            (top, top)
        } else {
            (bottom, bottom)
        };
        let start = self.pov.angle_to(x1, y1);
        let end = self.pov.angle_to(x2, y2);
        // on an edge of the box
        if start - end >= ANG180 {
            return true;
        }
        self.columns_between(start, end)
            .is_some_and(|(first, last)| !self.solid.contains(first, last))
    }
}

impl Scene<'_> {
    /// Draws the walls of the whole map, and collects its planes and sprites.
    pub fn draw_map(&mut self) {
        match self.level.nodes.len().checked_sub(1) {
            Some(root) => self.draw_node(root),
            // a map with a single subsector has no nodes
            None => self.draw_subsector(0),
        }
    }

    /// Draws a node of the BSP tree or a subsector: the near side, then the far one.
    fn draw_node(&mut self, number: usize) {
        if number & NF_SUBSECTOR != 0 {
            self.draw_subsector(number & !NF_SUBSECTOR);
            return;
        }
        let node = self.level.nodes[number];
        let near = node.side_of(self.view.pov.x, self.view.pov.y);
        let far = near ^ 1;
        self.draw_node(node.children[near]);
        if self.view.is_box_visible(&node.bounds[far]) {
            self.draw_node(node.children[far]);
        }
    }

    fn draw_subsector(&mut self, number: usize) {
        let count = self.level.subsectors.len();
        if number >= count {
            panic!("R_Subsector: ss {number} with numss = {count}");
        }
        self.view.seen_subsectors.push(number);
        let subsector = self.level.subsectors[number];
        let sector = self.level[subsector.sector];
        let eye = self.view.pov.z;
        let floor = (sector.floor_height < eye).then(|| {
            self.find_plane(Surface {
                height: sector.floor_height,
                flat: sector.floor_flat,
                sector_light: sector.light_level,
            })
        });
        let has_ceiling =
            sector.ceiling_height > eye || sector.ceiling_flat == self.assets.surfaces.sky_flat;
        let ceiling = has_ceiling.then(|| {
            self.find_plane(Surface {
                height: sector.ceiling_height,
                flat: sector.ceiling_flat,
                sector_light: sector.light_level,
            })
        });
        let mut front = Front {
            sector: subsector.sector,
            floor,
            ceiling,
        };
        self.add_sprites(subsector.sector);
        let first = subsector.first_line as usize;
        for seg in first..first + subsector.line_count as usize {
            self.draw_seg(&mut front, SegRef(seg));
        }
    }

    /// Draws the parts of a wall that are not hidden by nearer ones.
    fn draw_seg(&mut self, front: &mut Front, line: SegRef) {
        let level = self.level;
        let seg = &level[line];
        let (v1, v2) = (level[seg.v1], level[seg.v2]);
        let start = self.view.pov.angle_to(v1.x, v1.y);
        let end = self.view.pov.angle_to(v2.x, v2.y);
        // seen from behind
        if start - end >= ANG180 {
            return;
        }
        let Some((mut first, last)) = self.view.columns_between(start, end) else {
            return;
        };
        let is_solid = match seg.back_sector {
            None => true,
            Some(back) => {
                let (near, far) = (&level[front.sector], &level[back]);
                let is_closed = far.ceiling_height <= near.floor_height
                    || far.floor_height >= near.ceiling_height;
                // nothing to draw on a line between equal sectors, such as a trigger
                if !is_closed
                    && far.ceiling_height == near.ceiling_height
                    && far.floor_height == near.floor_height
                    && far.ceiling_flat == near.ceiling_flat
                    && far.floor_flat == near.floor_flat
                    && far.light_level == near.light_level
                    && level[seg.sidedef].middle_texture == 0
                {
                    return;
                }
                is_closed
            }
        };
        let whole = (first, last);
        while let Some((from, to)) = self.view.solid.first_gap(first, last) {
            self.draw_wall(front, line, start, from, to);
            first = to + 1;
        }
        if is_solid {
            let max_ranges = self.view.limit(SolidColumns::MAX_RANGES);
            self.view.solid.add(whole.0, whole.1, max_ranges);
        }
    }
}
