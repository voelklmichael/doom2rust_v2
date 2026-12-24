//! Puts the parts of a frame together and shows it (C: d_main.c).
use crate::game::GameState;
use crate::game::main_loop::net_update;
use crate::prelude::*;
use crate::render::draw::{draw_view_border, fill_back_screen};
use crate::render::view::render_player_view;
use crate::types::*;
use crate::ui::canvas::Canvas;
use crate::ui::finale::draw_finale;
use crate::ui::hud::erase_hud;
use crate::ui::melt::Melt;
use crate::ui::menu::draw_menu;
use crate::ui::status_bar::draw_status_bar;
use crate::ui::title::draw_title;
use crate::ui::video::finish_update;

/// What has to be known of the last frame to draw the next one.
pub struct Display {
    /// What was shown. None if the next frame melts in, whatever it shows.
    shown: Option<GameStateKind>,
    /// What the palette and the border were made for. None if they have to be made again.
    prepared: Option<GameStateKind>,
    /// In how many frames the border is still drawn. Menus and messages can cover it.
    border_frames: i32,
    was_fullscreen: bool,
    was_help_drawn: bool,
    was_menu_open: bool,
    was_view_active: bool,
}

impl Display {
    pub const fn new() -> Self {
        Self {
            shown: Some(GameStateKind::Demoscreen),
            prepared: None,
            border_frames: 0,
            was_fullscreen: false,
            was_help_drawn: false,
            was_menu_open: false,
            was_view_active: false,
        }
    }

    /// Lets the next frame melt in, even if it shows the same as the last one.
    pub fn melt(&mut self) {
        self.shown = None;
    }

    /// Lets a new level melt in, even if the last frame showed a level too.
    pub fn melt_into_level(&mut self) {
        if self.shown == Some(GameStateKind::Level) {
            self.melt();
        }
    }

    /// Shows the next frame at once.
    pub fn skip_melting(&mut self, next: GameStateKind) {
        self.shown = Some(next);
    }
}

/// Draws a frame and shows it. If it melts in, this takes until it has done so.
pub fn show_frame(g: &mut GameState) {
    if g.demo.is_timed && g.config.nodraw {
        return;
    }
    if g.renderer.apply_new_size() {
        g.display.prepared = None;
        g.display.border_frames = 3;
    }
    let state = g.g_game.gamestate;
    let old = (g.display.shown != Some(state)).then(|| g.i_video.video.clone());
    match state {
        GameStateKind::Level => {
            if g.world.gametic != 0 {
                draw_level(g, old.is_some());
            }
        }
        GameStateKind::Intermission => {
            if let Some(intermission) = &g.ui.intermission {
                intermission.draw(&mut Canvas {
                    pixels: &mut g.i_video.video,
                    wad: &g.w_wad,
                });
            }
        }
        GameStateKind::Finale => draw_finale(g),
        GameStateKind::Demoscreen => draw_title(g),
    }
    if state == GameStateKind::Level {
        if g.display.prepared != Some(state) {
            g.display.was_view_active = false;
            fill_back_screen(g);
        }
        draw_border(g);
    } else if g.display.prepared != Some(state) {
        g.i_video.set_palette(g.w_wad.data_of("PLAYPAL"));
    }
    g.display.shown = Some(state);
    g.display.prepared = Some(state);
    g.display.was_menu_open = g.ui.menu.is_open();
    g.display.was_view_active = g.g_game.viewactive;
    g.display.was_help_drawn = g.ui.menu.help_drawn();
    if g.g_game.paused {
        draw_pause(g);
    }
    draw_menu(g);
    net_update(g);
    match old {
        Some(old) => melt_from(g, old),
        None => finish_update(g),
    }
}

/// Draws the view or the automap, and the status bar and the messages.
fn draw_level(g: &mut GameState, is_melting: bool) {
    erase_hud(g);
    if g.ui.automap.is_active() {
        let mut canvas = Canvas {
            pixels: &mut g.i_video.video,
            wad: &g.w_wad,
        };
        let automap = &g.ui.automap;
        automap.draw(&mut canvas, &g.world, &g.rules, g.demo.is_single);
    }
    let is_fullscreen = g.renderer.window.height == SCREENHEIGHT;
    let was_covered = !is_fullscreen && g.display.was_fullscreen
        || g.display.was_help_drawn && !g.ui.menu.help_drawn();
    draw_status_bar(g, is_fullscreen, is_melting || was_covered);
    g.display.was_fullscreen = is_fullscreen;
    if !g.ui.automap.is_active() {
        render_player_view(g, g.g_game.displayplayer);
    }
    // drawing the view reacts to input, which can open the automap
    let is_automap = g.ui.automap.is_active();
    let mut canvas = Canvas {
        pixels: &mut g.i_video.video,
        wad: &g.w_wad,
    };
    g.ui.hud.draw(&mut canvas, &g.ui.font, is_automap);
}

/// Draws the border of a small view, as long as something may have covered it.
fn draw_border(g: &mut GameState) {
    if g.ui.automap.is_active() || g.renderer.window.width == SCREENWIDTH {
        return;
    }
    let display = &mut g.display;
    if g.ui.menu.is_open() || display.was_menu_open || !display.was_view_active {
        display.border_frames = 3;
    }
    if display.border_frames != 0 {
        display.border_frames -= 1;
        draw_view_border(g);
    }
}

fn draw_pause(g: &mut GameState) {
    const WIDTH: i32 = 68;
    let window = &g.renderer.window;
    let top = if g.ui.automap.is_active() {
        0
    } else {
        window.top
    };
    let x = window.left + (window.width - WIDTH) / 2;
    g.canvas().draw_named(x, top + 4, "M_PAUSE");
}

/// Lets the picture that was just drawn melt in over the old one.
fn melt_from(g: &mut GameState, old: Vec<u8>) {
    let new = core::mem::replace(&mut g.i_video.video, old.clone());
    let mut melt = Melt::new(old, new, &mut g.m_random);
    let mut last = g.time() - 1;
    let mut is_done = false;
    while !is_done {
        let now = wait_for_tic(g, last);
        is_done = melt.advance(now - last, &mut g.i_video.video);
        last = now;
        draw_menu(g);
        finish_update(g);
    }
}

/// Waits until a tic later than `last` and returns it.
fn wait_for_tic(g: &mut GameState, last: i32) -> i32 {
    loop {
        let now = g.time();
        g.host.sleep_ms(1);
        if now > last {
            return now;
        }
    }
}
