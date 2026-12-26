//! The size of the view, where it is seen from, and the order in which it is drawn (C: r_main.c).
use crate::error::DoomError;
use crate::game::GameState;
use crate::game::main_loop::net_update;
use crate::math::fixed::ANGLE_TO_FINE_SHIFT;
use crate::math::tables::{FINETANGENT, TANTOANGLE, slope_div};
use crate::play::level::{Level, Node};
use crate::prelude::*;
use crate::render::assets::Assets;
use crate::render::draw::Light;
use crate::render::planes::Planes;
use crate::render::scene::{Renderer, scene};
use crate::ui::status_bar::ST_HEIGHT;

/// The brightness of sectors has this many steps for the 3D view.
const LIGHT_LEVELS: i32 = 16;
/// The number of colormaps that darken.
const DARK_COLORMAPS: i32 = 32;

/// The size of the view as it is chosen in the menu.
pub struct ViewSize {
    /// The width in blocks of 32 pixels; with 11 the view takes the place of the status bar too.
    pub blocks: i32,
    pub low_detail: bool,
}

/// The place of the view on the screen, and what follows from its size.
#[derive(Default)]
pub struct ViewWindow {
    /// Where it is on a screen of 320 by 200 pixels.
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
    /// How many pixels are drawn for each of those in both directions. Everything below counts the
    /// pixels that are drawn.
    pub scale: i32,
    /// How many columns are drawn: only half as many in low detail.
    pub columns: i32,
    pub rows: i32,
    /// How far to shift a column to get its pixel: 1 in low detail.
    pub detail_shift: i32,
    /// The middle of the view. `center_x` is also how large something one unit away is.
    pub center_x: Fixed,
    pub center_y: Fixed,
    /// The angle between the middle and the left edge.
    pub clip_angle: Angle,
    /// The column of each fine angle, 0 being the right end of the half circle in front.
    pub angle_to_x: Vec<i32>,
    /// The angle of the left edge of each column, relative to the middle, and of the right edge of the
    /// last one.
    pub x_to_angle: Vec<Angle>,
    /// How far away a plane one unit above or below the eye is, for each row.
    pub row_distance: Vec<Fixed>,
    /// How much farther away something is in each column than in the middle one.
    pub column_stretch: Vec<Fixed>,
}

/// The column of each fine angle of the half turn ahead, and the angle of each column's left edge.
fn angle_tables(center_x: Fixed, columns: i32) -> (Vec<i32>, Vec<Angle>) {
    // -1 and `columns + 1` stand for angles outside the view until all columns are found
    let focal_length = center_x / FINETANGENT[FINETANGENT.len() * 3 / 4];
    let column = |&tangent: &Fixed| {
        if tangent > 2 * FRACUNIT {
            -1
        } else if tangent < -2 * FRACUNIT {
            columns + 1
        } else {
            let x = center_x - tangent * focal_length + FRACUNIT - Fixed(1);
            (x >> FRACBITS).clamp(-1, columns + 1)
        }
    };
    let mut angle_to_x: Vec<i32> = FINETANGENT.iter().map(column).collect();
    let first_angle = |x| {
        let angle = angle_to_x.iter().position(|&at| at <= x);
        let angle = angle.expect("the last angle is left of the view");
        Angle((angle as u32) << ANGLE_TO_FINE_SHIFT) - ANG90
    };
    let x_to_angle: Vec<Angle> = (0..=columns).map(first_angle).collect();
    for x in &mut angle_to_x {
        *x = (*x).clamp(0, columns);
    }
    (angle_to_x, x_to_angle)
}

impl ViewWindow {
    fn new(size: &ViewSize, scale: i32) -> Self {
        let (width, height) = if size.blocks == 11 {
            (SCREEN_WIDTH, SCREEN_HEIGHT)
        } else {
            (size.blocks * 32, (size.blocks * 168 / 10) & !7)
        };
        let detail_shift = size.low_detail as i32;
        let columns = (width * scale) >> detail_shift;
        let rows = height * scale;
        let center_x = Fixed::from_int(columns / 2);

        let (angle_to_x, x_to_angle) = angle_tables(center_x, columns);
        Self {
            left: (SCREEN_WIDTH - width) / 2,
            top: if width == SCREEN_WIDTH {
                0
            } else {
                (SCREEN_HEIGHT - ST_HEIGHT - height) / 2
            },
            width,
            height,
            scale,
            columns,
            rows,
            detail_shift,
            center_x,
            center_y: Fixed::from_int(rows / 2),
            clip_angle: x_to_angle[0],
            row_distance: (0..rows)
                .map(|y| {
                    let from_center = Fixed::from_int(y - rows / 2) + FRACUNIT / 2;
                    Fixed::from_int(width * scale / 2) / from_center.abs()
                })
                .collect(),
            column_stretch: x_to_angle[..columns as usize]
                .iter()
                .map(|angle| FRACUNIT / angle.cos().abs())
                .collect(),
            angle_to_x,
            x_to_angle,
        }
    }

    /// How many pixels a row of the whole picture has.
    pub fn stride(&self) -> usize {
        (SCREEN_WIDTH * self.scale) as usize
    }

    /// Where in the picture a pixel of the view is.
    pub fn offset(&self, column: i32, y: i32) -> usize {
        let x = self.left * self.scale + (column << self.detail_shift);
        (self.top * self.scale + y) as usize * self.stride() + x as usize
    }

    /// How large the weapon is drawn, compared to the full screen.
    pub fn weapon_scale(&self) -> Fixed {
        FRACUNIT * self.columns / SCREEN_WIDTH
    }

    /// How far to go in a picture that is drawn in this size, for each column.
    pub fn weapon_step(&self) -> Fixed {
        FRACUNIT * SCREEN_WIDTH / self.columns
    }

    /// The light of something drawn in this size in a sector of this light level.
    pub fn light_at_scale(&self, level: i32, scale: Fixed) -> Light {
        let scale = (((scale / self.scale) >> 12) as u32).min(47) as i32;
        Light::of_level(level, scale * (SCREEN_WIDTH / 2) / self.width)
    }
}

impl Light {
    /// The light at this distance in a sector of this light level.
    pub fn at_distance(level: i32, distance: Fixed) -> Self {
        let distance = ((distance >> 20) as u32).min(127) as i32;
        Self::of_level(level, SCREEN_WIDTH / 4 / (distance + 1))
    }

    /// The light of a sector, brighter by as many colormaps as `nearness` says.
    fn of_level(level: i32, nearness: i32) -> Self {
        let darkest = (LIGHT_LEVELS - 1 - level) * (2 * DARK_COLORMAPS / LIGHT_LEVELS);
        Self((darkest - nearness).clamp(0, DARK_COLORMAPS - 1) as usize)
    }
}

/// Where the view is seen from.
#[derive(Default)]
pub struct Viewpoint {
    /// The player who looks.
    pub player: usize,
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub angle: Angle,
    /// How many light levels a shot makes everything brighter.
    extra_light: i32,
    /// The light of everything, while a power changes it.
    pub fixed_light: Option<Light>,
}

impl Viewpoint {
    fn new(number: usize, player: &Player, body: &Mobj) -> Self {
        Self {
            player: number,
            x: body.x,
            y: body.y,
            z: player.view_z,
            angle: body.angle,
            extra_light: player.extra_light,
            fixed_light: player.fixed_light,
        }
    }

    /// The direction in which `(x, y)` is.
    pub fn angle_to(&self, x: Fixed, y: Fixed) -> Angle {
        vector_angle(x - self.x, y - self.y)
    }

    pub fn distance_to(&self, x: Fixed, y: Fixed) -> Fixed {
        let dx = (x - self.x).abs();
        let dy = (y - self.y).abs();
        let (long, short) = if dy > dx { (dy, dx) } else { (dx, dy) };
        let slope = if long == Fixed(0) {
            Fixed(0)
        } else {
            short / long
        };
        // TANTOANGLE has 2048 entries for the slopes up to 1
        let angle = TANTOANGLE[(slope >> (FRACBITS - 11)) as usize];
        long / (angle + ANG90).sin()
    }

    /// The light level of a sector, from 0 to 15. `contrast` makes it brighter.
    pub fn light_level(&self, sector_light: i32, contrast: i32) -> i32 {
        ((sector_light >> 4) + self.extra_light + contrast).clamp(0, LIGHT_LEVELS - 1)
    }
}

impl Node {
    /// The child on the side of the line where a point is.
    pub fn side_of(&self, x: Fixed, y: Fixed) -> usize {
        self.line.is_behind(x, y) as usize
    }
}

impl Level {
    pub fn is_in_front_of_seg(&self, x: Fixed, y: Fixed, seg: SegRef) -> bool {
        let seg = &self[seg];
        let (start, end) = (self[seg.v1], self[seg.v2]);
        let line = Divline {
            x: start.x,
            y: start.y,
            dx: end.x - start.x,
            dy: end.y - start.y,
        };
        !line.is_behind(x, y)
    }

    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> SubsectorRef {
        // a map with a single subsector has no nodes
        let Some(mut child) = self.nodes.len().checked_sub(1) else {
            return SubsectorRef(0);
        };
        while child & NF_SUBSECTOR == 0 {
            let node = &self.nodes[child];
            child = node.children[node.side_of(x, y)];
        }
        SubsectorRef(child & !NF_SUBSECTOR)
    }
}

/// The direction of the vector `(x, y)`.
fn vector_angle(x: Fixed, y: Fixed) -> Angle {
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

impl Renderer {
    /// Changes the size of the view if a new one was chosen; returns whether it was.
    pub fn apply_new_size(&mut self) -> bool {
        let Some(size) = self.new_size.take() else {
            return false;
        };
        self.window = ViewWindow::new(&size, self.scale);
        true
    }

    /// Forgets what was collected for the last frame.
    fn start_frame(&mut self, pov: Viewpoint) {
        self.pov = pov;
        self.solid.clear(self.window.columns);
        self.planes
            .clear(self.window.columns, self.limit(Planes::MAX));
        self.walls.clear(&self.window);
        self.sprites.clear();
    }
}

pub fn init_render(g: &mut GameState) -> Result<(), DoomError> {
    g.assets = Assets::load(&g.wad, g.edition.is_modified, g.host.as_mut())?;
    g.renderer.scale = g.video.scale as i32;
    g.renderer.new_size = Some(g.ui.menu.view_size());
    Ok(())
}

pub fn render_player_view(g: &mut GameState, number: usize) {
    let player = &g.world.roster.players[number];
    let body = &g.world.thinkers[player.mobj()];
    g.renderer.start_frame(Viewpoint::new(number, player, body));
    g.world.level.valid_count += 1;
    net_update(g);
    scene(g).draw_map();
    net_update(g);
    scene(g).draw_planes();
    net_update(g);
    scene(g).draw_masked();
    net_update(g);
}
