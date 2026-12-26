//! Drawing walls column by column, and keeping what they hide of the sprites behind (C: r_segs.c).
use crate::math::tables::{FINESINE, FINETANGENT};
use crate::play::level::{Sector, Seg, Side, Vertex};
use crate::prelude::*;
use crate::render::bsp::Front;
use crate::render::draw::{Column, ColumnStyle, Light};
use crate::render::scene::{Renderer, Scene};
use crate::render::view::ViewWindow;

/// Vanilla draws no more walls than this in a frame.
const MAX_WALL_SEGMENTS: usize = 256;
/// Marks the columns of a see-through texture that are drawn already.
const DRAWN: i16 = i16::MAX;

/// The walls drawn in a frame, and the rows they leave open.
#[derive(Default)]
pub struct Walls {
    /// The row above and the row below the part of each column that is not filled yet.
    ceiling_clip: Vec<i16>,
    floor_clip: Vec<i16>,
    /// From near to far.
    pub wall_segments: Vec<WallSegment>,
    /// What is kept for the columns of the drawsegs.
    pub openings: Vec<i16>,
}

impl Walls {
    /// How many openings vanilla has room for.
    pub const MAX_OPENINGS: usize = SCREEN_WIDTH as usize * 64;

    pub fn clear(&mut self, window: &ViewWindow) {
        let columns = window.columns as usize;
        self.ceiling_clip.clear();
        self.ceiling_clip.resize(columns, -1);
        self.floor_clip.clear();
        self.floor_clip.resize(columns, window.rows as i16);
        self.wall_segments.clear();
        self.openings.clear();
    }
}

/// A part of a wall that was drawn, and what it hides of the sprites behind it.
pub struct WallSegment {
    pub seg: SegRef,
    /// The first and the last column.
    pub first: i32,
    pub last: i32,
    pub scale: Ramp,
    pub last_scale: Fixed,
    /// What hides sprites from above and from below.
    pub top: Option<Silhouette>,
    pub bottom: Option<Silhouette>,
    /// Where in the openings the texture columns of a see-through texture start.
    masked: Option<usize>,
}

/// The upper or lower end of what can be seen behind a wall.
#[derive(Clone, Copy)]
pub struct Silhouette {
    /// Sprites are not clipped if they do not go beyond this height.
    pub height: Fixed,
    pub clip: Clip,
}

/// The first row that is hidden in each column of a drawseg.
#[derive(Clone, Copy)]
pub enum Clip {
    /// The same one in all columns.
    Row(i16),
    /// Kept in the openings from this index on.
    Columns(usize),
}

impl Clip {
    fn keep(openings: &mut Vec<i16>, rows: &[i16]) -> Self {
        let start = openings.len();
        openings.extend_from_slice(rows);
        Clip::Columns(start)
    }

    /// The row in a column that is counted from the first one of the drawseg.
    pub fn row(self, openings: &[i16], column: i32) -> i16 {
        match self {
            Clip::Row(row) => row,
            Clip::Columns(start) => openings[start + column as usize],
        }
    }
}

/// A value that changes evenly from column to column of a wall.
#[derive(Clone, Copy)]
pub struct Ramp {
    pub start: Fixed,
    step: Fixed,
}

impl Ramp {
    /// Where on the screen a height above the eye is, on a wall that is drawn in this scale. The rows
    /// have only 12 bits after the point, so that they do not overflow.
    fn of_height(window: &ViewWindow, height: Fixed, scale: Ramp) -> Self {
        let height = height.sar(4);
        Self {
            start: window.center_y.sar(4) - height * scale.start,
            step: -(scale.step * height),
        }
    }

    fn at(self, column: i32) -> Fixed {
        self.start + self.step * column
    }

    /// The last row that starts above an edge.
    fn row_above(self, column: i32) -> i32 {
        self.at(column) >> 12
    }

    /// The first row that starts below an edge.
    fn row_below(self, column: i32) -> i32 {
        (self.at(column) + Fixed((1 << 12) - 1)) >> 12
    }
}

#[derive(Clone, Copy)]
struct WallTexture {
    number: usize,
    /// The row of the texture at the height of the eye.
    mid: Fixed,
}

/// What can be seen of a wall. Heights are relative to the eye.
struct WallParts {
    /// Of the ceiling in front.
    top: Fixed,
    /// The texture of a wall with a single side.
    middle: Option<WallTexture>,
    /// The textures above and below an opening, with the heights where they end.
    upper: Option<(WallTexture, Fixed)>,
    lower: Option<(WallTexture, Fixed)>,
    /// Whether the opening holds a see-through texture.
    is_masked: bool,
    /// Whether the ceiling and the floor in front end here.
    ends_ceiling: bool,
    ends_floor: bool,
}

/// How the columns of a wall are drawn.
struct WallColumns {
    first: i32,
    last: i32,
    scale: Ramp,
    light_level: i32,
    /// The upper and the lower edge.
    top: Ramp,
    bottom: Ramp,
    middle: Option<WallTexture>,
    /// The textures above and below an opening, with the edges where they end.
    upper: Option<(WallTexture, Ramp)>,
    lower: Option<(WallTexture, Ramp)>,
    is_masked: bool,
    /// The planes that get what is seen of the ceiling and the floor in front.
    ceiling: Option<usize>,
    floor: Option<usize>,
    /// The angle between the middle of the view and the line to the nearest point of the wall, plus 90
    /// degrees.
    center_angle: Angle,
    /// The column of the texture at that point, and how far away it is.
    texture_offset: Fixed,
    distance: Fixed,
}

impl WallColumns {
    /// The column of the textures that is seen at an angle from the middle of the view.
    fn texture_column(&self, angle: Angle) -> i32 {
        let angle = (self.center_angle + angle).fine();
        // Vanilla reads past the end of the tangents for half of the angles, into the table that
        // follows in memory: the sines (docs/DEVIATIONS.md).
        let tangent = match FINETANGENT.get(angle) {
            Some(&tangent) => tangent,
            None => FINESINE[angle - FINETANGENT.len()],
        };
        (self.texture_offset - tangent * self.distance) >> FRACBITS
    }
}

/// What the textures of a wall have in common in a column.
#[derive(Clone, Copy)]
struct Stripe {
    x: i32,
    texture_column: i32,
    step: Fixed,
    light: Light,
}

/// How far to go in a texture for each pixel when it is drawn in this scale.
fn texture_step(scale: Fixed) -> Fixed {
    Fixed((u32::MAX / scale.0 as u32) as i32)
}

impl Renderer {
    /// How large a wall is drawn where it is seen at `angle`. `normal` is the direction from the eye to
    /// the nearest point of its line, which is `distance` away.
    fn wall_scale(&self, angle: Angle, normal: Angle, distance: Fixed) -> Fixed {
        let window = &self.window;
        let largest = Fixed::from_int(64 * window.scale);
        let size = (window.center_x * (ANG90 + angle - normal).sin()) << window.detail_shift;
        let depth = distance * (ANG90 + angle - self.pov.angle).sin();
        if depth.0 > size >> FRACBITS {
            (size / depth).clamp(Fixed(256), largest)
        } else {
            largest
        }
    }
}

impl Scene<'_> {
    /// The light level of a wall in front of which there is this sector.
    fn wall_light_level(&self, seg: &Seg, sector: SectorRef) -> i32 {
        let (v1, v2) = (&self.level[seg.v1], &self.level[seg.v2]);
        // walls along the axes differ, so that corners can be seen
        let contrast = if v1.y == v2.y {
            -1
        } else if v1.x == v2.x {
            1
        } else {
            0
        };
        let light = self.level[sector].light_level;
        self.view.pov.light_level(light, contrast)
    }

    /// The texture that is shown for `number` at the moment, if any.
    fn wall_texture(&self, number: usize, side: &Side, mid: Fixed) -> Option<WallTexture> {
        let number = self.assets.texture_translation[number];
        (number != 0).then_some(WallTexture {
            number,
            mid: mid + side.row_offset,
        })
    }

    /// A wall with a single side, which closes off everything behind it.
    fn solid_wall(&self, side: &Side, front: &Sector, flags: LineFlags) -> WallParts {
        let eye = self.view.pov.z;
        let top = front.ceiling_height - eye;
        let mid = if flags.intersects(LineFlags::DONT_PEG_BOTTOM) {
            front.floor_height + self.assets.textures[side.middle_texture].height - eye
        } else {
            top
        };
        WallParts {
            top,
            middle: self.wall_texture(side.middle_texture, side, mid),
            upper: None,
            lower: None,
            is_masked: false,
            ends_ceiling: true,
            ends_floor: true,
        }
    }

    /// A wall with another sector behind it, which is seen through an opening.
    fn open_wall(&self, side: &Side, front: &Sector, back: &Sector, flags: LineFlags) -> WallParts {
        let eye = self.view.pov.z;
        let sky = self.assets.surfaces.sky_flat;
        let (back_top, back_bottom) = (back.ceiling_height - eye, back.floor_height - eye);
        let bottom = front.floor_height - eye;
        let top = if front.ceiling_flat == sky && back.ceiling_flat == sky {
            // no upper wall between two skies
            back_top
        } else {
            front.ceiling_height - eye
        };
        let is_closed =
            back.ceiling_height <= front.floor_height || back.floor_height >= front.ceiling_height;
        let other_light = back.light_level != front.light_level;

        let upper = (back_top < top).then(|| {
            let mid = if flags.intersects(LineFlags::DONT_PEG_TOP) {
                top
            } else {
                back.ceiling_height + self.assets.textures[side.top_texture].height - eye
            };
            self.wall_texture(side.top_texture, side, mid)
        });
        let lower = (back_bottom > bottom).then(|| {
            let mid = if flags.intersects(LineFlags::DONT_PEG_BOTTOM) {
                top
            } else {
                back_bottom
            };
            self.wall_texture(side.bottom_texture, side, mid)
        });
        WallParts {
            top,
            middle: None,
            upper: upper.flatten().map(|texture| (texture, back_top)),
            lower: lower.flatten().map(|texture| (texture, back_bottom)),
            is_masked: side.middle_texture != 0,
            ends_ceiling: is_closed
                || back_top != top
                || back.ceiling_flat != front.ceiling_flat
                || other_light,
            ends_floor: is_closed
                || back_bottom != bottom
                || back.floor_flat != front.floor_flat
                || other_light,
        }
    }

    /// The distance of the wall's line from the eye, and that of its nearest point from the vertex `start`, which is
    /// in the direction `start_angle`.
    fn nearest_point(&self, start: Vertex, normal: Angle, start_angle: Angle) -> (Fixed, Fixed) {
        let to_start = normal - start_angle;
        let from_normal = Angle(to_start.signed().unsigned_abs()).min(ANG90);
        let start_distance = self.view.pov.distance_to(start.x, start.y);
        let distance = start_distance * (ANG90 - from_normal).sin();
        let offset = start_distance * from_normal.sin();
        (distance, if to_start < ANG180 { -offset } else { offset })
    }

    /// How the scale of a wall goes from column `first` to `last`, and the scale at `last`.
    fn wall_ramp(&self, normal: Angle, distance: Fixed, first: i32, last: i32) -> (Ramp, Fixed) {
        let scale_at = |x: i32| {
            let angle = self.view.pov.angle + self.view.window.x_to_angle[x as usize];
            self.view.wall_scale(angle, normal, distance)
        };
        let (start, end) = (scale_at(first), scale_at(last));
        let step = if last > first {
            (end - start) / (last - first)
        } else {
            Fixed(0)
        };
        (Ramp { start, step }, end)
    }

    /// Makes room in a plane, if there is one, for the columns from `first` to `last`; this may take another plane.
    fn reserve_plane(&mut self, plane: &mut Option<usize>, first: i32, last: i32) -> Option<usize> {
        *plane = plane.map(|plane| self.view.planes.reserve(plane, first, last));
        *plane
    }

    /// Draws the columns from `first` to `last` of a wall, and keeps what sprites need to know of it.
    /// `start_angle` is the direction of its first vertex.
    pub fn draw_wall(
        &mut self,
        front: &mut Front,
        line: SegRef,
        start_angle: Angle,
        first: i32,
        last: i32,
    ) {
        if self.view.walls.wall_segments.len() == self.view.limit(MAX_WALL_SEGMENTS) {
            return;
        }
        if first >= self.view.window.columns || first > last {
            panic!("Bad R_RenderWallRange: {first} to {last}");
        }
        let seg = self.level[line];
        let side = self.level[seg.sidedef];
        let start = self.level[seg.v1];
        // it is on the automap from now on
        self.level[seg.linedef].flags |= LineFlags::MAPPED;
        let flags = self.level[seg.linedef].flags;

        let normal = seg.angle + ANG90;
        let (distance, offset) = self.nearest_point(start, normal, start_angle);
        let (scale, last_scale) = self.wall_ramp(normal, distance, first, last);

        let sector = &self.level[front.sector];
        let parts = match seg.back_sector {
            None => self.solid_wall(&side, sector, flags),
            Some(back) => self.open_wall(&side, sector, &self.level[back], flags),
        };
        let edge = |height| Ramp::of_height(&self.view.window, height, scale);
        let mut columns = WallColumns {
            first,
            last,
            scale,
            light_level: self.wall_light_level(&seg, front.sector),
            top: edge(parts.top),
            bottom: edge(sector.floor_height - self.view.pov.z),
            middle: parts.middle,
            upper: parts.upper.map(|(texture, end)| (texture, edge(end))),
            lower: parts.lower.map(|(texture, end)| (texture, edge(end))),
            is_masked: parts.is_masked,
            ceiling: None,
            floor: None,
            center_angle: ANG90 + self.view.pov.angle - normal,
            texture_offset: offset + side.column_offset + seg.offset,
            distance,
        };
        if parts.ends_ceiling {
            columns.ceiling = self.reserve_plane(&mut front.ceiling, first, last);
        }
        if parts.ends_floor {
            columns.floor = self.reserve_plane(&mut front.floor, first, last);
        }

        let masked = parts.is_masked.then_some(self.view.walls.openings.len());
        self.draw_wall_columns(&columns);
        let (top, bottom) = self.silhouettes(&columns, front.sector, seg.back_sector);
        self.view.walls.wall_segments.push(WallSegment {
            seg: line,
            first,
            last,
            scale,
            last_scale,
            top,
            bottom,
            masked,
        });
    }

    fn draw_wall_columns(&mut self, wall: &WallColumns) {
        for x in wall.first..=wall.last {
            let column = x - wall.first;
            let at = x as usize;
            let walls = &self.view.walls;
            let open_top = walls.ceiling_clip[at] as i32 + 1;
            let open_bottom = walls.floor_clip[at] as i32 - 1;
            let top = wall.top.row_below(column).max(open_top);
            let bottom = wall.bottom.row_above(column).min(open_bottom);
            if let Some(plane) = wall.ceiling {
                let end = (top - 1).min(open_bottom);
                self.view.planes.set_rows(plane, at, open_top, end);
            }
            if let Some(plane) = wall.floor {
                let start = (bottom + 1).max(open_top);
                self.view.planes.set_rows(plane, at, start, open_bottom);
            }

            let scale = wall.scale.at(column);
            let stripe = Stripe {
                x,
                texture_column: wall.texture_column(self.view.window.x_to_angle[at]),
                step: texture_step(scale),
                light: self.view.light(wall.light_level, scale),
            };
            if let Some(texture) = wall.middle {
                self.draw_wall_texture(texture, stripe, top, bottom);
                self.view.walls.ceiling_clip[at] = self.view.window.rows as i16;
                self.view.walls.floor_clip[at] = -1;
                continue;
            }
            // vanilla keeps only 16 bits of the rows
            if let Some((texture, edge)) = wall.upper {
                let end = edge.row_above(column).min(open_bottom);
                self.draw_wall_texture(texture, stripe, top, end);
                self.view.walls.ceiling_clip[at] = end.max(top - 1) as i16;
            } else if wall.ceiling.is_some() {
                self.view.walls.ceiling_clip[at] = (top - 1) as i16;
            }
            if let Some((texture, edge)) = wall.lower {
                let open_top = self.view.walls.ceiling_clip[at] as i32 + 1;
                let start = edge.row_below(column).max(open_top);
                self.draw_wall_texture(texture, stripe, start, bottom);
                self.view.walls.floor_clip[at] = start.min(bottom + 1) as i16;
            } else if wall.floor.is_some() {
                self.view.walls.floor_clip[at] = (bottom + 1) as i16;
            }
            if wall.is_masked {
                self.view.walls.openings.push(stripe.texture_column as i16);
            }
        }
    }

    fn draw_wall_texture(&mut self, texture: WallTexture, stripe: Stripe, top: i32, bottom: i32) {
        if top > bottom {
            return;
        }
        let (source, start) =
            self.assets
                .texture_column(self.lumps, texture.number, stripe.texture_column);
        self.draw_column(Column {
            x: stripe.x,
            top,
            bottom,
            source,
            start,
            texture_mid: texture.mid,
            step: stripe.step,
            style: ColumnStyle::Lit(stripe.light),
        });
    }

    /// What hides the sprites behind a wall that was just drawn, from above and from below.
    fn silhouettes(
        &mut self,
        wall: &WallColumns,
        front: SectorRef,
        back: Option<SectorRef>,
    ) -> (Option<Silhouette>, Option<Silhouette>) {
        let everything_above = Silhouette {
            height: Fixed::MIN,
            clip: Clip::Row(self.view.window.rows as i16),
        };
        let everything_below = Silhouette {
            height: Fixed::MAX,
            clip: Clip::Row(-1),
        };
        let Some(back) = back else {
            return (Some(everything_above), Some(everything_below));
        };
        let (front, back) = (&self.level[front], &self.level[back]);
        let eye = self.view.pov.z;
        let columns = wall.first as usize..=wall.last as usize;
        let walls = &mut self.view.walls;

        let top = if back.floor_height >= front.ceiling_height {
            Some(everything_above)
        } else {
            let height = if front.ceiling_height < back.ceiling_height {
                Some(front.ceiling_height)
            } else {
                (back.ceiling_height < eye || wall.is_masked).then_some(Fixed::MIN)
            };
            height.map(|height| Silhouette {
                height,
                clip: Clip::keep(&mut walls.openings, &walls.ceiling_clip[columns.clone()]),
            })
        };
        let bottom = if back.ceiling_height <= front.floor_height {
            Some(everything_below)
        } else {
            let height = if front.floor_height > back.floor_height {
                Some(front.floor_height)
            } else {
                (back.floor_height > eye || wall.is_masked).then_some(Fixed::MAX)
            };
            height.map(|height| Silhouette {
                height,
                clip: Clip::keep(&mut walls.openings, &walls.floor_clip[columns]),
            })
        };
        (top, bottom)
    }

    /// Draws the columns from `first` to `last` of a see-through texture, if the wall has one. Columns
    /// that are drawn already stay as they are.
    pub fn draw_masked_wall(&mut self, wall: &WallSegment, first: i32, last: i32) {
        let (Some(masked), Some(top), Some(bottom)) = (wall.masked, wall.top, wall.bottom) else {
            return;
        };
        let seg = self.level[wall.seg];
        let side = self.level[seg.sidedef];
        let front = &self.level[seg.front_sector];
        let back = seg
            .back_sector
            .expect("a see-through wall has another side");
        let back = &self.level[back];
        let light_level = self.wall_light_level(&seg, seg.front_sector);
        let texture = self.assets.texture_translation[side.middle_texture];
        let flags = self.level[seg.linedef].flags;
        let texture_top = if flags.intersects(LineFlags::DONT_PEG_BOTTOM) {
            front.floor_height.max(back.floor_height) + self.assets.textures[texture].height
        } else {
            front.ceiling_height.min(back.ceiling_height)
        };
        let texture_mid = texture_top - self.view.pov.z + side.row_offset;
        for x in first..=last {
            let column = x - wall.first;
            let openings = &mut self.view.walls.openings;
            let texture_column = core::mem::replace(&mut openings[masked + column as usize], DRAWN);
            if texture_column == DRAWN {
                continue;
            }
            let (top, bottom) = (
                top.clip.row(openings, column),
                bottom.clip.row(openings, column),
            );
            let (source, start) =
                self.assets
                    .texture_column(self.lumps, texture, texture_column as i32);
            let scale = wall.scale.at(column);
            let style = ColumnStyle::Lit(self.view.light(light_level, scale));
            let column = Column {
                x,
                top: top as i32 + 1,
                bottom: bottom as i32 - 1,
                source,
                // the header of the post is in front of the pixels
                start: start.wrapping_sub(3),
                texture_mid,
                step: texture_step(scale),
                style,
            };
            self.draw_masked_column(column, scale);
        }
    }
}
