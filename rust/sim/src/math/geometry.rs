//! Boxes and lines (C: m_bbox.c, p_maputl.c, r_main.c).
use crate::math::fixed::{ANG90, ANG180, ANG270, Angle, FRACBITS, Fixed};
use crate::math::tables::{TANTOANGLE, slope_div};

/// A box along the axes of the map, whose north is at the top.
#[derive(Copy, Clone, Default)]
pub struct Bounds<T = Fixed> {
    pub top: T,
    pub bottom: T,
    pub left: T,
    pub right: T,
}

impl Bounds {
    /// The box that reaches `radius` to all sides of a point.
    pub fn around(x: Fixed, y: Fixed, radius: Fixed) -> Self {
        Self {
            top: y + radius,
            bottom: y - radius,
            left: x - radius,
            right: x + radius,
        }
    }

    /// The box with two opposite corners at these points.
    pub fn between((x1, y1): (Fixed, Fixed), (x2, y2): (Fixed, Fixed)) -> Self {
        Self {
            top: y1.max(y2),
            bottom: y1.min(y2),
            left: x1.min(x2),
            right: x1.max(x2),
        }
    }

    /// The box around some points. Vanilla bug, kept: a point that moves the left or the bottom edge does
    /// not move the right or the top one, so the first point never does.
    pub fn of_points(points: impl IntoIterator<Item = (Fixed, Fixed)>) -> Self {
        let mut bounds = Self {
            top: Fixed::MIN,
            bottom: Fixed::MAX,
            left: Fixed::MAX,
            right: Fixed::MIN,
        };
        for (x, y) in points {
            if x < bounds.left {
                bounds.left = x;
            } else if x > bounds.right {
                bounds.right = x;
            }
            if y < bounds.bottom {
                bounds.bottom = y;
            } else if y > bounds.top {
                bounds.top = y;
            }
        }
        bounds
    }

    pub fn overlaps(&self, other: &Self) -> bool {
        self.right > other.left
            && self.left < other.right
            && self.top > other.bottom
            && self.bottom < other.top
    }
}

/// A line from a point in a direction.
#[derive(Copy, Clone)]
pub struct Divline {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
}

impl Divline {
    /// Whether a point is behind the line, which is to its left, if the line goes along an axis.
    pub fn is_behind_axis(self, x: Fixed, y: Fixed) -> Option<bool> {
        let zero = Fixed(0);
        let is_behind = |is_before, direction| {
            if is_before {
                direction > zero
            } else {
                direction < zero
            }
        };
        if self.dx == zero {
            Some(is_behind(x <= self.x, self.dy))
        } else if self.dy == zero {
            Some(is_behind(y <= self.y, -self.dx))
        } else {
            None
        }
    }

    /// Whether a point is behind the line, if the signs of all distances are enough to tell.
    fn is_behind_by_signs(self, x: Fixed, y: Fixed) -> Option<bool> {
        let (dx, dy) = (x - self.x, y - self.y);
        let differ = self.dy ^ self.dx ^ dx ^ dy < Fixed(0);
        differ.then_some(self.dy ^ dx < Fixed(0))
    }

    /// Whether a point is behind the line. This takes the direction of the line in whole units.
    pub fn is_behind(self, x: Fixed, y: Fixed) -> bool {
        self.is_behind_axis(x, y)
            .or_else(|| self.is_behind_by_signs(x, y))
            .unwrap_or_else(|| {
                let left = Fixed(self.dy >> FRACBITS) * (x - self.x);
                let right = (y - self.y) * Fixed(self.dx >> FRACBITS);
                right >= left
            })
    }

    /// The same with all distances in units of 1/256, which gives other results for points near to
    /// the line.
    pub fn is_behind_path(self, x: Fixed, y: Fixed) -> bool {
        self.is_behind_axis(x, y)
            .or_else(|| self.is_behind_by_signs(x, y))
            .unwrap_or_else(|| {
                let left = self.dy.sar(8) * (x - self.x).sar(8);
                let right = (y - self.y).sar(8) * self.dx.sar(8);
                right >= left
            })
    }

    /// How far along the line it crosses `other`, as a fraction of its length; 0 if they are parallel.
    pub fn crossing(self, other: Divline) -> Fixed {
        let den = other.dy.sar(8) * self.dx - other.dx.sar(8) * self.dy;
        if den == Fixed(0) {
            return Fixed(0);
        }
        let num = (other.x - self.x).sar(8) * other.dy + (self.y - other.y).sar(8) * other.dx;
        num / den
    }
}

/// The direction of the vector `(x, y)`.
pub fn vector_angle(x: Fixed, y: Fixed) -> Angle {
    let zero = Fixed(0);
    if x == zero && y == zero {
        return Angle(0);
    }
    let (width, height) = (x.abs(), y.abs());
    // the angle to the nearest axis; one less when it counts down, except to the right, as in vanilla
    let is_flat = width > height;
    let (short, long) = if is_flat {
        (height, width)
    } else {
        (width, height)
    };
    let angle = TANTOANGLE[slope_div(short.0 as u32, long.0 as u32) as usize];
    match (x >= zero, y >= zero, is_flat) {
        (true, true, true) => angle,
        (true, true, false) => ANG90 - Angle(1) - angle,
        (false, true, false) => ANG90 + angle,
        (false, true, true) => ANG180 - Angle(1) - angle,
        (false, false, true) => ANG180 + angle,
        (false, false, false) => ANG270 - Angle(1) - angle,
        (true, false, false) => ANG270 + angle,
        (true, false, true) => -angle,
    }
}

/// Angle from `(x1, y1)` to `(x2, y2)`.
pub fn point_to_angle2(x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed) -> Angle {
    vector_angle(x2 - x1, y2 - y1)
}
