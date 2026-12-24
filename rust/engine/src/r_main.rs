//! The size of the view, where it is seen from, and the order in which it is drawn (C: r_main.c).
use crate::d_loop::net_update;
use crate::error::DoomError;
use crate::game::GameState;
use crate::p_setup::Level;
use crate::prelude::*;
use crate::r_bsp::{clear_clip_segs, clear_draw_segs, render_bsp_node};
use crate::r_data::Assets;
use crate::r_draw::Light;
use crate::r_plane::{clear_planes, draw_planes};
use crate::r_things::{clear_sprites, draw_masked};
use crate::renderer::{Renderer, scene};
use crate::tables::{FINETANGENT, TANTOANGLE, slope_div};
use crate::types::*;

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
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
    /// How many columns are drawn: half the width in low detail.
    pub columns: i32,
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

impl ViewWindow {
    fn new(size: &ViewSize) -> Self {
        let (width, height) = if size.blocks == 11 {
            (SCREENWIDTH, SCREENHEIGHT)
        } else {
            (size.blocks * 32, (size.blocks * 168 / 10) & !7)
        };
        let detail_shift = size.low_detail as i32;
        let columns = width >> detail_shift;
        let center_x = Fixed::from_int(columns / 2);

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
            Angle((angle as u32) << ANGLETOFINESHIFT).wrapping_sub(ANG90)
        };
        let x_to_angle: Vec<Angle> = (0..=columns).map(first_angle).collect();
        for x in &mut angle_to_x {
            *x = (*x).clamp(0, columns);
        }

        Self {
            left: (SCREENWIDTH - width) / 2,
            top: if width == SCREENWIDTH {
                0
            } else {
                (SCREENHEIGHT - ST_HEIGHT - height) / 2
            },
            width,
            height,
            columns,
            detail_shift,
            center_x,
            center_y: Fixed::from_int(height / 2),
            clip_angle: x_to_angle[0],
            row_distance: (0..height)
                .map(|y| {
                    let from_center = Fixed::from_int(y - height / 2) + FRACUNIT / 2;
                    Fixed::from_int(width / 2) / from_center.wrapping_abs()
                })
                .collect(),
            column_stretch: x_to_angle[..columns as usize]
                .iter()
                .map(|angle| FRACUNIT / angle.cos().wrapping_abs())
                .collect(),
            angle_to_x,
            x_to_angle,
        }
    }

    /// Where in the frame a pixel of the view is.
    pub fn offset(&self, column: i32, y: i32) -> usize {
        let x = self.left + (column << self.detail_shift);
        ((self.top + y) * SCREENWIDTH + x) as usize
    }

    /// How large the weapon is drawn, compared to the full screen.
    pub fn weapon_scale(&self) -> Fixed {
        FRACUNIT * self.columns / SCREENWIDTH
    }

    /// How far to go in a picture that is drawn in this size, for each column.
    pub fn weapon_step(&self) -> Fixed {
        FRACUNIT * SCREENWIDTH / self.columns
    }

    /// The light of something drawn in this size in a sector of this light level.
    pub fn light_at_scale(&self, level: i32, scale: Fixed) -> Light {
        let scale = ((scale >> 12) as u32).min(47) as i32;
        Light::of_level(level, scale * (SCREENWIDTH / 2) / self.width)
    }
}

impl Light {
    /// The light at this distance in a sector of this light level.
    pub fn at_distance(level: i32, distance: Fixed) -> Self {
        let distance = ((distance >> 20) as u32).min(127) as i32;
        Self::of_level(level, SCREENWIDTH / 4 / (distance + 1))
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
            z: player.viewz,
            angle: body.angle,
            extra_light: player.extralight,
            fixed_light: (player.fixedcolormap != 0)
                .then_some(Light(player.fixedcolormap as usize)),
        }
    }

    /// The direction in which `(x, y)` is.
    pub fn angle_to(&self, x: Fixed, y: Fixed) -> Angle {
        vector_angle(x - self.x, y - self.y)
    }

    pub fn distance_to(&self, x: Fixed, y: Fixed) -> Fixed {
        let dx = (x - self.x).wrapping_abs();
        let dy = (y - self.y).wrapping_abs();
        let (long, short) = if dy > dx { (dy, dx) } else { (dx, dy) };
        let slope = if long == Fixed(0) {
            Fixed(0)
        } else {
            short / long
        };
        // TANTOANGLE has 2048 entries for the slopes up to 1
        let angle = TANTOANGLE[(slope >> (FRACBITS - 11)) as usize];
        long / angle.wrapping_add(ANG90).sin()
    }

    /// The light level of a sector, from 0 to 15. `contrast` makes it brighter.
    pub fn light_level(&self, sector_light: i32, contrast: i32) -> i32 {
        ((sector_light >> 4) + self.extra_light + contrast).clamp(0, LIGHT_LEVELS - 1)
    }
}

/// Which side of a line a point is on: 0 in front, 1 behind.
fn point_side(x: Fixed, y: Fixed, line: Divline) -> usize {
    let zero = Fixed(0);
    let is_behind = if line.dx == zero {
        if x <= line.x {
            line.dy > zero
        } else {
            line.dy < zero
        }
    } else if line.dy == zero {
        if y <= line.y {
            line.dx < zero
        } else {
            line.dx > zero
        }
    } else {
        let dx = x - line.x;
        let dy = y - line.y;
        if (line.dy ^ line.dx ^ dx ^ dy) < zero {
            // the products have different signs
            (line.dy ^ dx) < zero
        } else {
            let left = Fixed(line.dy >> FRACBITS) * dx;
            let right = dy * Fixed(line.dx >> FRACBITS);
            right >= left
        }
    };
    is_behind as usize
}

impl Node {
    /// The side of the partition line that a point is on, which is the index of the child there.
    pub fn side_of(&self, x: Fixed, y: Fixed) -> usize {
        let &Node {
            x: line_x,
            y: line_y,
            dx,
            dy,
            ..
        } = self;
        let line = Divline {
            x: line_x,
            y: line_y,
            dx,
            dy,
        };
        point_side(x, y, line)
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
        point_side(x, y, line) == 0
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
    let (width, height) = (x.wrapping_abs(), y.wrapping_abs());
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
        self.window = ViewWindow::new(&size);
        true
    }
}

pub fn r_init(g: &mut GameState) -> Result<(), DoomError> {
    g.assets = Assets::load(&g.w_wad, g.doomstat.modifiedgame, g.host.as_mut())?;
    g.renderer.new_size = Some(g.ui.menu.view_size());
    Ok(())
}

pub fn render_player_view(g: &mut GameState, number: usize) {
    let player = &g.world.roster.players[number];
    let body = &g.world.thinkers[player.mobj()];
    g.renderer.pov = Viewpoint::new(number, player, body);
    g.world.level.validcount += 1;
    clear_clip_segs(&mut scene(g));
    clear_draw_segs(&mut scene(g));
    clear_planes(&mut scene(g));
    clear_sprites(&mut scene(g));
    net_update(g);
    let root = g.world.level.nodes.len().wrapping_sub(1);
    render_bsp_node(&mut scene(g), root);
    net_update(g);
    draw_planes(&mut scene(g));
    net_update(g);
    draw_masked(&mut scene(g));
    net_update(g);
}
