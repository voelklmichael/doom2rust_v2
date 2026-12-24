//! Automap: line/thing drawing, panning, zoom and marks (C: am_map.c).
use crate::game::GameState;
use crate::game::controls::*;
use crate::play::blockmap::MAP_BLOCK_UNITS;
use crate::play::level::Level;
use crate::play::rules::GameRules;
use crate::play::world::World;
use crate::prelude::*;
use crate::ui::canvas::Canvas;
use crate::ui::cheats::{Cheat, type_cheat};
use alloc::borrow::Cow;

const FRAME_WIDTH: i32 = SCREEN_WIDTH;
/// The status bar stays visible.
const FRAME_HEIGHT: i32 = SCREEN_HEIGHT - 32;

const BACKGROUND: u8 = 0;
const WALL_COLOR: u8 = 176;
const TELEPORTER_COLOR: u8 = WALL_COLOR + 8;
const FLOOR_STEP_COLOR: u8 = 64;
const CEILING_STEP_COLOR: u8 = 231;
const FLAT_LINE_COLOR: u8 = 96;
const COMPUTER_MAP_COLOR: u8 = 99;
const GRID_COLOR: u8 = 104;
const THING_COLOR: u8 = 112;
const CROSSHAIR_COLOR: u8 = 96;
const PLAYER_COLOR: u8 = 209;
/// The players of a net game: green, gray, brown, red.
const NET_PLAYER_COLORS: [u8; MAX_PLAYERS] = [112, 96, 64, 176];
const INVISIBLE_PLAYER_COLOR: u8 = 246;

/// Zoom of one tic while the key is held.
const ZOOM_IN: Fixed = Fixed((1.02 * FRACUNIT.0 as f64) as i32);
const ZOOM_OUT: Fixed = Fixed((FRACUNIT.0 as f64 / 1.02) as i32);
/// Pixels that the map moves per tic while a key is held.
const PAN_SPEED: Fixed = Fixed::from_int(4);
const GRID_STEP: Fixed = Fixed::from_int(MAP_BLOCK_UNITS);
/// The view cannot become smaller than two players.
const SMALLEST_VIEW: Fixed = Fixed::from_int(2 * 16);

/// A point in the level.
#[derive(Copy, Clone, PartialEq, Eq)]
struct Point {
    x: Fixed,
    y: Fixed,
}
impl Point {
    const ZERO: Point = Point {
        x: Fixed(0),
        y: Fixed(0),
    };

    fn of(mobj: &Mobj) -> Point {
        Point {
            x: mobj.x,
            y: mobj.y,
        }
    }

    fn rotate(self, angle: Angle) -> Point {
        Point {
            x: self.x * angle.cos() - self.y * angle.sin(),
            y: self.x * angle.sin() + self.y * angle.cos(),
        }
    }
}

#[derive(Copy, Clone)]
struct Line {
    a: Point,
    b: Point,
}

/// A line of a drawing, in the units of a level.
const fn line(ax: i32, ay: i32, bx: i32, by: i32) -> Line {
    Line {
        a: Point {
            x: Fixed(ax),
            y: Fixed(ay),
        },
        b: Point {
            x: Fixed(bx),
            y: Fixed(by),
        },
    }
}

/// Half the length of the arrows of the players.
const R: i32 = 8 * 16 * FRACUNIT.0 / 7;
static PLAYER_ARROW: [Line; 7] = [
    line(-R + R / 8, 0, R, 0),
    line(R, 0, R - R / 2, R / 4),
    line(R, 0, R - R / 2, -R / 4),
    line(-R + R / 8, 0, -R - R / 8, R / 4),
    line(-R + R / 8, 0, -R - R / 8, -R / 4),
    line(-R + 3 * R / 8, 0, -R + R / 8, R / 4),
    line(-R + 3 * R / 8, 0, -R + R / 8, -R / 4),
];
/// An arrow with "ddt" written on it.
static CHEATING_PLAYER_ARROW: [Line; 16] = [
    line(-R + R / 8, 0, R, 0),
    line(R, 0, R - R / 2, R / 6),
    line(R, 0, R - R / 2, -R / 6),
    line(-R + R / 8, 0, -R - R / 8, R / 6),
    line(-R + R / 8, 0, -R - R / 8, -R / 6),
    line(-R + 3 * R / 8, 0, -R + R / 8, R / 6),
    line(-R + 3 * R / 8, 0, -R + R / 8, -R / 6),
    line(-R / 2, 0, -R / 2, -R / 6),
    line(-R / 2, -R / 6, -R / 2 + R / 6, -R / 6),
    line(-R / 2 + R / 6, -R / 6, -R / 2 + R / 6, R / 4),
    line(-R / 6, 0, -R / 6, -R / 6),
    line(-R / 6, -R / 6, 0, -R / 6),
    line(0, -R / 6, 0, R / 4),
    line(R / 6, R / 4, R / 6, -R / 7),
    line(R / 6, -R / 7, R / 6 + R / 32, -R / 7 - R / 32),
    line(R / 6 + R / 32, -R / 7 - R / 32, R / 6 + R / 10, -R / 7),
];
/// The things are triangles of this many units.
const THING_SCALE: Fixed = Fixed::from_int(16);
static THING_TRIANGLE: [Line; 3] = {
    const ONE: i32 = FRACUNIT.0;
    const LEFT: i32 = -ONE / 2;
    const TOP: i32 = (0.7 * ONE as f64) as i32;
    [
        line(LEFT, -TOP, ONE, 0),
        line(ONE, 0, LEFT, TOP),
        line(LEFT, TOP, LEFT, -TOP),
    ]
};

/// The rectangle of the level that is shown; (`x`, `y`) is its lower left corner.
#[derive(Copy, Clone)]
struct View {
    x: Fixed,
    y: Fixed,
    width: Fixed,
    height: Fixed,
}
impl View {
    fn center(&self) -> Point {
        Point {
            x: self.x + self.width / 2,
            y: self.y + self.height / 2,
        }
    }

    fn center_on(&mut self, center: Point) {
        self.x = center.x - self.width / 2;
        self.y = center.y - self.height / 2;
    }
}

/// The level from its lowest to its highest coordinates.
#[derive(Copy, Clone)]
struct Bounds {
    low: Point,
    high: Point,
}
impl Bounds {
    fn of(level: &Level) -> Bounds {
        let mut bounds = Bounds {
            low: Point {
                x: Fixed::MAX,
                y: Fixed::MAX,
            },
            high: Point {
                x: -Fixed::MAX,
                y: -Fixed::MAX,
            },
        };
        // Like vanilla: a vertex that lowers the minimum does not count for the maximum.
        let extend = |value: Fixed, low: &mut Fixed, high: &mut Fixed| {
            if value < *low {
                *low = value;
            } else if value > *high {
                *high = value;
            }
        };
        for vertex in &level.vertices {
            extend(vertex.x, &mut bounds.low.x, &mut bounds.high.x);
            extend(vertex.y, &mut bounds.low.y, &mut bounds.high.y);
        }
        bounds
    }
}

/// What the cheat "iddt" shows.
#[derive(Copy, Clone, PartialEq, Eq)]
enum Revealed {
    Nothing,
    Lines,
    LinesAndThings,
}

/// What becomes of a key that was pressed.
enum KeyUse {
    Unused,
    Used,
    /// The player gets this message.
    Says(Cow<'static, str>),
    Closes,
}

pub struct Automap {
    active: bool,
    /// The map was opened and [`close`] has not been called since; it may have been hidden.
    needs_close: bool,
    /// Episode and map that the view was last set up for.
    level: Option<(usize, usize)>,
    /// Whose map it is.
    player: usize,

    view: View,
    /// The view to go back to from the whole level.
    old_view: View,
    /// The whole level is shown.
    zoomed_out: bool,
    /// Pixels per unit of the level.
    scale: Fixed,
    min_scale: Fixed,
    max_scale: Fixed,
    bounds: Bounds,

    /// The view moves with the player.
    following: bool,
    /// Where the followed player was when the view was last moved.
    followed_to: Option<Point>,
    /// How the view moves in each tic.
    pan: Point,
    /// By how much the scale changes in each tic.
    zoom: Fixed,

    grid: bool,
    marks: [Option<Point>; Automap::MARKS],
    next_mark: usize,
    revealed: Revealed,
    cheat: Cheat,
}

impl Automap {
    const MARKS: usize = 10;

    pub const fn new() -> Self {
        const VIEW: View = View {
            x: Fixed(0),
            y: Fixed(0),
            width: Fixed(0),
            height: Fixed(0),
        };
        Self {
            active: false,
            needs_close: false,
            level: None,
            player: 0,
            view: VIEW,
            old_view: VIEW,
            zoomed_out: false,
            scale: FRACUNIT,
            min_scale: FRACUNIT,
            max_scale: FRACUNIT,
            bounds: Bounds {
                low: Point::ZERO,
                high: Point::ZERO,
            },
            following: true,
            followed_to: None,
            pan: Point::ZERO,
            zoom: FRACUNIT,
            grid: false,
            marks: [None; Self::MARKS],
            next_mark: 0,
            revealed: Revealed::Nothing,
            cheat: Cheat::new("iddt"),
        }
    }

    /// Is the map shown instead of the 3D view?
    pub fn is_active(&self) -> bool {
        self.active
    }

    /// Goes back to the 3D view without the side effects of [`close`].
    pub fn hide(&mut self) {
        self.active = false;
    }

    /// Units of the level per pixel.
    fn units_per_pixel(&self) -> Fixed {
        FRACUNIT / self.scale
    }

    fn open(&mut self, world: &World, rules: &GameRules) {
        self.needs_close = true;
        let level = (rules.episode, rules.map);
        if self.level != Some(level) {
            self.level = Some(level);
            self.set_up_level(&world.level);
        }
        self.active = true;
        self.followed_to = None;
        self.pan = Point::ZERO;
        self.zoom = FRACUNIT;
        let in_game = &world.roster.in_game;
        self.player = if in_game[rules.console_player] {
            rules.console_player
        } else {
            in_game.iter().position(|&playing| playing).unwrap_or(0)
        };
        self.fit_view_to_scale();
        self.view.center_on(self.player_position(world));
        self.keep_in_bounds();
        self.old_view = self.view;
    }

    fn set_up_level(&mut self, level: &Level) {
        self.clear_marks();
        self.bounds = Bounds::of(level);
        let Bounds { low, high } = self.bounds;
        let scale_x = Fixed::from_int(FRAME_WIDTH) / (high.x - low.x);
        let scale_y = Fixed::from_int(FRAME_HEIGHT) / (high.y - low.y);
        self.min_scale = scale_x.min(scale_y);
        self.max_scale = Fixed::from_int(FRAME_HEIGHT) / SMALLEST_VIEW;
        self.scale = self.min_scale / Fixed((0.7 * FRACUNIT.0 as f64) as i32);
        if self.scale > self.max_scale {
            self.scale = self.min_scale;
        }
    }

    fn player_position(&self, world: &World) -> Point {
        Point::of(world.player_mobj(PlayerRef(self.player)))
    }

    fn fit_view_to_scale(&mut self) {
        self.view.width = Fixed::from_int(FRAME_WIDTH) * self.units_per_pixel();
        self.view.height = Fixed::from_int(FRAME_HEIGHT) * self.units_per_pixel();
    }

    /// Changes the scale without moving the centre of the view.
    fn set_scale(&mut self, scale: Fixed) {
        self.scale = scale;
        let center = self.view.center();
        self.fit_view_to_scale();
        self.view.center_on(center);
    }

    /// Moves the centre of the view back into the level.
    fn keep_in_bounds(&mut self) {
        let clamp = |start: Fixed, size: Fixed, low: Fixed, high: Fixed| {
            let half = size / 2;
            if start + half > high {
                high - half
            } else if start + half < low {
                low - half
            } else {
                start
            }
        };
        let (view, Bounds { low, high }) = (&mut self.view, self.bounds);
        view.x = clamp(view.x, view.width, low.x, high.x);
        view.y = clamp(view.y, view.height, low.y, high.y);
    }

    fn toggle_whole_level(&mut self, world: &World) {
        self.zoomed_out = !self.zoomed_out;
        if self.zoomed_out {
            self.old_view = self.view;
            self.set_scale(self.min_scale);
            return;
        }
        self.view = self.old_view;
        if self.following {
            self.view.center_on(self.player_position(world));
        }
        self.scale = Fixed::from_int(FRAME_WIDTH) / self.view.width;
    }

    fn mark(&mut self) {
        self.marks[self.next_mark] = Some(self.view.center());
        self.next_mark = (self.next_mark + 1) % Self::MARKS;
    }

    fn clear_marks(&mut self) {
        self.marks = [None; Self::MARKS];
        self.next_mark = 0;
    }

    /// A key pressed while the map is shown.
    fn press(&mut self, key: u8, world: &World) -> KeyUse {
        match key {
            KEY_MAP_EAST | KEY_MAP_WEST | KEY_MAP_NORTH | KEY_MAP_SOUTH => {
                if self.following {
                    return KeyUse::Unused;
                }
                let distance = PAN_SPEED * self.units_per_pixel();
                match key {
                    KEY_MAP_EAST => self.pan.x = distance,
                    KEY_MAP_WEST => self.pan.x = -distance,
                    KEY_MAP_NORTH => self.pan.y = distance,
                    _ => self.pan.y = -distance,
                }
            }
            KEY_MAP_ZOOM_OUT => self.zoom = ZOOM_OUT,
            KEY_MAP_ZOOM_IN => self.zoom = ZOOM_IN,
            KEY_MAP_TOGGLE => {
                self.zoomed_out = false;
                return KeyUse::Closes;
            }
            KEY_MAP_MAX_ZOOM => self.toggle_whole_level(world),
            KEY_MAP_FOLLOW => {
                self.following = !self.following;
                self.followed_to = None;
                let on = self.following;
                return KeyUse::Says(
                    if on {
                        "Follow Mode ON"
                    } else {
                        "Follow Mode OFF"
                    }
                    .into(),
                );
            }
            KEY_MAP_GRID => {
                self.grid = !self.grid;
                return KeyUse::Says(if self.grid { "Grid ON" } else { "Grid OFF" }.into());
            }
            KEY_MAP_MARK => {
                let message = format!("Marked Spot {}", self.next_mark);
                self.mark();
                return KeyUse::Says(message.into());
            }
            KEY_MAP_CLEAR_MARKS => {
                self.clear_marks();
                return KeyUse::Says("All Marks Cleared".into());
            }
            _ => return KeyUse::Unused,
        }
        KeyUse::Used
    }

    /// A key released while the map is shown.
    fn release(&mut self, key: u8) {
        match key {
            KEY_MAP_EAST | KEY_MAP_WEST if !self.following => self.pan.x = Fixed(0),
            KEY_MAP_NORTH | KEY_MAP_SOUTH if !self.following => self.pan.y = Fixed(0),
            KEY_MAP_ZOOM_OUT | KEY_MAP_ZOOM_IN => self.zoom = FRACUNIT,
            _ => {}
        }
    }

    /// Feeds the cheat; true if that completes it.
    fn type_cheat(&mut self, typed: u8) -> bool {
        let complete = self.cheat.check(typed).is_some();
        if complete {
            self.revealed = match self.revealed {
                Revealed::Nothing => Revealed::Lines,
                Revealed::Lines => Revealed::LinesAndThings,
                Revealed::LinesAndThings => Revealed::Nothing,
            };
        }
        complete
    }

    /// Follows the player, zooms and pans.
    pub fn tick(&mut self, world: &World) {
        if !self.active {
            return;
        }
        if self.following {
            self.follow(self.player_position(world));
        }
        if self.zoom != FRACUNIT {
            let scale = self.scale * self.zoom;
            self.set_scale(if scale < self.min_scale {
                self.min_scale
            } else {
                scale.min(self.max_scale)
            });
        }
        if self.pan != Point::ZERO {
            self.following = false;
            self.followed_to = None;
            self.view.x += self.pan.x;
            self.view.y += self.pan.y;
            self.keep_in_bounds();
        }
    }

    /// Centres the view on `position`, rounded to whole pixels.
    fn follow(&mut self, position: Point) {
        if self.followed_to == Some(position) {
            return;
        }
        let round = |value: Fixed| {
            Fixed::from_int((value * self.scale) >> FRACBITS) * self.units_per_pixel()
        };
        let center = Point {
            x: round(position.x),
            y: round(position.y),
        };
        self.view.center_on(center);
        self.followed_to = Some(position);
    }
}

/// Lets the automap react to an event; false if it has no use for it.
pub fn respond_automap(g: &mut GameState, event: &Event) -> bool {
    let automap = &mut g.ui.automap;
    let (key, typed) = match *event {
        Event::KeyDown { key, typed } => (key, typed),
        Event::KeyUp { key } => {
            if automap.active {
                automap.release(key);
            }
            return false;
        }
        _ => return false,
    };
    if !automap.active {
        if key == KEY_MAP_TOGGLE {
            open(g);
            g.flow.is_view_active = false;
        }
        return key == KEY_MAP_TOGGLE;
    }
    let mut used = true;
    match automap.press(key, &g.world) {
        KeyUse::Unused => used = false,
        KeyUse::Used => {}
        KeyUse::Says(message) => {
            g.world.roster.players[automap.player].message = Some(message);
        }
        KeyUse::Closes => {
            g.flow.is_view_active = true;
            close(g);
        }
    }
    if g.rules.deathmatch == 0 && g.ui.automap.type_cheat(typed) {
        used = false;
    }
    used
}

fn open(g: &mut GameState) {
    if g.ui.automap.needs_close {
        close(g);
    }
    g.ui.automap.open(&g.world, &g.rules);
    g.ui.status_bar.redraw();
}

/// Goes back to the 3D view.
pub fn close(g: &mut GameState) {
    let automap = &mut g.ui.automap;
    automap.active = false;
    automap.needs_close = false;
    // Vanilla fills the event that tells the status bar about it in the wrong order. What arrives is a
    // key press, which breaks off half-typed cheats.
    type_cheat(g, 0);
}

/// On which side of a range a coordinate is.
#[derive(Copy, Clone, PartialEq, Eq)]
enum Side {
    Low,
    High,
}

/// Beyond which edges of a rectangle a point is.
#[derive(Copy, Clone, PartialEq, Eq)]
struct Outside {
    x: Option<Side>,
    y: Option<Side>,
}
impl Outside {
    const INSIDE: Outside = Outside { x: None, y: None };

    /// Are both points beyond the same edge, so that the line between them cannot be seen?
    fn shares_edge(self, other: Outside) -> bool {
        self.x.is_some() && self.x == other.x || self.y.is_some() && self.y == other.y
    }
}

/// The side of the range from `low` to `high`, both included.
fn side<T: PartialOrd>(value: T, low: T, high: T) -> Option<Side> {
    if value < low {
        Some(Side::Low)
    } else if value > high {
        Some(Side::High)
    } else {
        None
    }
}

/// A pixel of the frame, or beyond its edges.
#[derive(Copy, Clone)]
struct Pixel {
    x: i32,
    y: i32,
}
impl Pixel {
    fn outside(self) -> Outside {
        Outside {
            x: side(self.x, 0, FRAME_WIDTH - 1),
            y: side(self.y, 0, FRAME_HEIGHT - 1),
        }
    }
}

/// Cuts off what is outside of the frame of the line from `a` to `b` (Cohen-Sutherland); None if nothing
/// is left.
fn clip(mut a: Pixel, mut b: Pixel) -> Option<(Pixel, Pixel)> {
    loop {
        let (outside_a, outside_b) = (a.outside(), b.outside());
        if outside_a.shares_edge(outside_b) {
            return None;
        }
        let outside = if outside_a != Outside::INSIDE {
            outside_a
        } else if outside_b != Outside::INSIDE {
            outside_b
        } else {
            return Some((a, b));
        };
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let cut = match (outside.y, outside.x) {
            (Some(Side::Low), _) => Pixel {
                x: a.x + dx * a.y / -dy,
                y: 0,
            },
            (Some(Side::High), _) => Pixel {
                x: a.x + dx * (a.y - FRAME_HEIGHT) / -dy,
                y: FRAME_HEIGHT - 1,
            },
            (None, Some(Side::High)) => Pixel {
                x: FRAME_WIDTH - 1,
                y: a.y + dy * (FRAME_WIDTH - 1 - a.x) / dx,
            },
            (None, _) => Pixel {
                x: 0,
                y: a.y + dy * -a.x / dx,
            },
        };
        if outside_a != Outside::INSIDE {
            a = cut;
        } else {
            b = cut;
        }
    }
}

/// Draws a line between two pixels of the frame (Bresenham).
fn draw_line(pixels: &mut [u8], from: Pixel, to: Pixel, color: u8) {
    let Pixel { mut x, mut y } = from;
    let (dx, dy) = (to.x - x, to.y - y);
    let (step_x, step_y) = (if dx < 0 { -1 } else { 1 }, if dy < 0 { -1 } else { 1 });
    let (width, height) = (2 * dx.abs(), 2 * dy.abs());
    let mut put = |x: i32, y: i32| pixels[(y * FRAME_WIDTH + x) as usize] = color;
    if width > height {
        let mut error = height - width / 2;
        put(x, y);
        while x != to.x {
            if error >= 0 {
                y += step_y;
                error -= width;
            }
            x += step_x;
            error += height;
            put(x, y);
        }
    } else {
        let mut error = width - height / 2;
        put(x, y);
        while y != to.y {
            if error >= 0 {
                x += step_x;
                error -= height;
            }
            y += step_y;
            error += width;
            put(x, y);
        }
    }
}

/// Drawing.
impl Automap {
    /// Draws the map. In the demo of a single player (`single_demo`) all players of a deathmatch are shown.
    pub fn draw(&self, canvas: &mut Canvas, world: &World, rules: &GameRules, single_demo: bool) {
        canvas.pixels[..(FRAME_WIDTH * FRAME_HEIGHT) as usize].fill(BACKGROUND);
        if self.grid {
            self.draw_grid(canvas, &world.level);
        }
        self.draw_walls(canvas, world);
        self.draw_players(canvas, world, rules, single_demo);
        if self.revealed == Revealed::LinesAndThings {
            self.draw_things(canvas, world);
        }
        canvas.pixels[(FRAME_WIDTH * (FRAME_HEIGHT + 1) / 2) as usize] = CROSSHAIR_COLOR;
        self.draw_marks(canvas);
    }

    /// Where a point of the level is in the frame.
    fn pixel(&self, point: Point) -> Pixel {
        Pixel {
            x: ((point.x - self.view.x) * self.scale) >> FRACBITS,
            y: FRAME_HEIGHT - (((point.y - self.view.y) * self.scale) >> FRACBITS),
        }
    }

    fn outside_view(&self, point: Point) -> Outside {
        let view = &self.view;
        Outside {
            x: side(point.x, view.x, view.x + view.width),
            y: side(point.y, view.y, view.y + view.height),
        }
    }

    fn draw_map_line(&self, canvas: &mut Canvas, Line { a, b }: Line, color: u8) {
        if self.outside_view(a).shares_edge(self.outside_view(b)) {
            return;
        }
        if let Some((from, to)) = clip(self.pixel(a), self.pixel(b)) {
            draw_line(canvas.pixels, from, to, color);
        }
    }

    fn draw_grid(&self, canvas: &mut Canvas, level: &Level) {
        // The first grid line at or after `start`.
        let first = |start: Fixed, origin: Fixed| {
            let rest = (start - origin) % GRID_STEP.0;
            if rest == Fixed(0) {
                start
            } else {
                start + GRID_STEP - rest
            }
        };
        let view = &self.view;
        let (right, top) = (view.x + view.width, view.y + view.height);
        let mut x = first(view.x, level.blockmap_x);
        while x < right {
            let line = line(x.0, view.y.0, x.0, top.0);
            self.draw_map_line(canvas, line, GRID_COLOR);
            x += GRID_STEP;
        }
        let mut y = first(view.y, level.blockmap_y);
        while y < top {
            let line = line(view.x.0, y.0, right.0, y.0);
            self.draw_map_line(canvas, line, GRID_COLOR);
            y += GRID_STEP;
        }
    }

    fn draw_walls(&self, canvas: &mut Canvas, world: &World) {
        let level = &world.level;
        let computer_map = world.roster.players[self.player].powers[PowerType::Allmap] != 0;
        for wall in &level.lines {
            let Some(color) = self.wall_color(wall, level, computer_map) else {
                continue;
            };
            let (a, b) = (level[wall.v1], level[wall.v2]);
            self.draw_map_line(canvas, line(a.x.0, a.y.0, b.x.0, b.y.0), color);
        }
    }

    /// The color of a line of the level; None if it is not on the map.
    fn wall_color(
        &self,
        wall: &crate::prelude::Line,
        level: &Level,
        computer_map: bool,
    ) -> Option<u8> {
        let cheating = self.revealed != Revealed::Nothing;
        if !cheating {
            if wall.flags.intersects(LineFlags::DONT_DRAW) {
                return None;
            }
            if !wall.flags.intersects(LineFlags::MAPPED) {
                return computer_map.then_some(COMPUTER_MAP_COLOR);
            }
        }
        let Some(back) = wall.back_sector else {
            return Some(WALL_COLOR);
        };
        let (front, back) = (&level[wall.front_sector], &level[back]);
        if wall.special == LineSpecial::W1_TELEPORT {
            Some(TELEPORTER_COLOR)
        } else if wall.flags.intersects(LineFlags::SECRET) {
            Some(WALL_COLOR)
        } else if back.floor_height != front.floor_height {
            Some(FLOOR_STEP_COLOR)
        } else if back.ceiling_height != front.ceiling_height {
            Some(CEILING_STEP_COLOR)
        } else {
            cheating.then_some(FLAT_LINE_COLOR)
        }
    }

    /// Draws a figure turned like `mobj` at its place.
    fn draw_figure(
        &self,
        canvas: &mut Canvas,
        figure: &[Line],
        scale: Fixed,
        mobj: &Mobj,
        color: u8,
    ) {
        let place = |point: Point| {
            let mut point = Point {
                x: scale * point.x,
                y: scale * point.y,
            };
            // not the same as turning by 0, because the cosine of 0 is a bit less than 1
            if mobj.angle != Angle(0) {
                point = point.rotate(mobj.angle);
            }
            Point {
                x: point.x + mobj.x,
                y: point.y + mobj.y,
            }
        };
        for line in figure {
            let line = Line {
                a: place(line.a),
                b: place(line.b),
            };
            self.draw_map_line(canvas, line, color);
        }
    }

    fn draw_players(
        &self,
        canvas: &mut Canvas,
        world: &World,
        rules: &GameRules,
        single_demo: bool,
    ) {
        if !rules.netgame {
            let arrow: &[Line] = if self.revealed == Revealed::Nothing {
                &PLAYER_ARROW
            } else {
                &CHEATING_PLAYER_ARROW
            };
            let mobj = world.player_mobj(PlayerRef(self.player));
            self.draw_figure(canvas, arrow, FRACUNIT, mobj, PLAYER_COLOR);
            return;
        }
        let only_own = rules.deathmatch != 0 && !single_demo;
        for (i, player) in world.roster.players.iter().enumerate() {
            if !world.roster.in_game[i] || only_own && i != self.player {
                continue;
            }
            let color = if player.powers[PowerType::Invisibility] != 0 {
                INVISIBLE_PLAYER_COLOR
            } else {
                NET_PLAYER_COLORS[i]
            };
            let mobj = world.player_mobj(PlayerRef(i));
            self.draw_figure(canvas, &PLAYER_ARROW, FRACUNIT, mobj, color);
        }
    }

    fn draw_things(&self, canvas: &mut Canvas, world: &World) {
        for sector in &world.level.sectors {
            let mut next: Option<MobjRef> = sector.things;
            while let Some(thing) = next {
                let mobj = &world.thinkers[thing];
                self.draw_figure(canvas, &THING_TRIANGLE, THING_SCALE, mobj, THING_COLOR);
                next = mobj.sector_next;
            }
        }
    }

    fn draw_marks(&self, canvas: &mut Canvas) {
        const NUMBERS: [&str; Automap::MARKS] = [
            "AMMNUM0", "AMMNUM1", "AMMNUM2", "AMMNUM3", "AMMNUM4", "AMMNUM5", "AMMNUM6", "AMMNUM7",
            "AMMNUM8", "AMMNUM9",
        ];
        /// Size of the numbers.
        const WIDTH: i32 = 5;
        const HEIGHT: i32 = 6;
        for (&mark, number) in self.marks.iter().zip(NUMBERS) {
            let Some(mark) = mark else {
                continue;
            };
            let Pixel { x, y } = self.pixel(mark);
            if (0..=FRAME_WIDTH - WIDTH).contains(&x) && (0..=FRAME_HEIGHT - HEIGHT).contains(&y) {
                canvas.draw_named(x, y, number);
            }
        }
    }
}
