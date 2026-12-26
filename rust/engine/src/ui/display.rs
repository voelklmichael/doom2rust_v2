//! Puts the parts of a frame together and shows it (C: d_main.c).
use crate::config::View;
use crate::game::GameState;
use crate::game::main_loop::net_update;
use crate::prelude::*;
use crate::ui::erase_hud;
use crate::ui::menu::draw_menu;
use crate::ui::screens::draw_finale;
use crate::ui::video::finish_update;
use crate::ui::view::{
    draw_status_bar, draw_view_border, fill_back_screen, render_player_view, update_palette,
};
use doom_menus::melt::Melt;

/// What has to be known of the last frame to draw the next one.
pub struct Display {
    /// How levels are shown.
    pub view: View,
    /// What was shown. None if the next frame melts in, whatever it shows.
    shown: Option<Showing>,
    /// What the palette and the border were made for. None if they have to be made again.
    prepared: Option<Showing>,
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
            view: View::FirstPerson,
            shown: Some(Showing::Demoscreen),
            prepared: None,
            border_frames: 0,
            was_fullscreen: false,
            was_help_drawn: false,
            was_menu_open: false,
            was_view_active: false,
        }
    }

    /// Switches to the next one of the original view and `others`.
    pub fn switch_view(&mut self, others: &[View]) {
        let next = match others.iter().position(|&view| view == self.view) {
            Some(at) => others.get(at + 1),
            None => others.first(),
        };
        self.view = next.copied().unwrap_or(View::FirstPerson);
    }

    /// Lets the next frame melt in, even if it shows the same as the last one.
    pub fn melt(&mut self) {
        self.shown = None;
    }

    /// Lets a new level melt in, even if the last frame showed a level too.
    pub fn melt_into_level(&mut self) {
        if self.shown == Some(Showing::Level) {
            self.melt();
        }
    }

    /// Shows the next frame at once.
    pub fn skip_melting(&mut self, next: Showing) {
        self.shown = Some(next);
    }
}

/// Draws a frame and shows it. If it melts in, this takes until it has done so.
pub fn show_frame(g: &mut GameState) {
    if g.demo.is_timed && g.config.no_draw {
        return;
    }
    if g.renderer.apply_new_size() {
        g.display.prepared = None;
        g.display.border_frames = 3;
    }
    let state = g.flow.state;
    let was_overlay = g.video.is_overlay();
    // the view from above has a map of its own
    let is_drawn_by_host = match g.display.view {
        View::FirstPerson => false,
        View::ThirdPerson => true,
        View::FirstPerson3d => !g.ui.automap.is_active(),
    };
    if state == Showing::Level && is_drawn_by_host {
        return show_overlay(g);
    }
    g.video.end_overlay();
    if was_overlay {
        // nothing of the last frame is left
        g.display.skip_melting(state);
        g.display.prepared = None;
        g.display.was_help_drawn = true;
    }
    let old = (g.display.shown != Some(state)).then(|| g.video.pixels.clone());
    match state {
        Showing::Level => {
            if g.world.gametic != 0 {
                draw_level(g, old.is_some());
            }
        }
        Showing::Intermission => {
            if let Some(intermission) = &g.ui.intermission {
                intermission.draw(&mut g.video.canvas(&g.wad));
            }
        }
        Showing::Finale => draw_finale(g),
        Showing::Demoscreen => g.title.draw(&mut g.video.canvas(&g.wad)),
    }
    if state == Showing::Level {
        if g.display.prepared != Some(state) {
            g.display.was_view_active = false;
            fill_back_screen(g);
        }
        draw_border(g);
    } else if g.display.prepared != Some(state) {
        g.video.set_palette(g.wad.data_of("PLAYPAL"));
    }
    g.display.shown = Some(state);
    g.display.prepared = Some(state);
    g.display.was_menu_open = g.ui.menu.is_open();
    g.display.was_view_active = g.flow.is_view_active;
    g.display.was_help_drawn = g.ui.menu.help_drawn();
    if g.flow.paused {
        draw_pause(g);
    }
    draw_menu(g);
    net_update(g);
    match old {
        Some(old) => melt_from(g, old),
        None => finish_update(g),
    }
}

/// Draws and shows what is seen over a level that the host draws.
fn show_overlay(g: &mut GameState) {
    update_palette(g);
    if g.world.gametic != 0 && !g.config.no_view {
        // the picture is not shown, but it finds out what the player sees
        render_player_view(g, g.flow.shown_player);
    }
    g.video.start_overlay();
    if g.display.view == View::FirstPerson3d {
        draw_status_bar(g, is_view_fullscreen(g), true);
    }
    let mut canvas = g.video.canvas(&g.wad);
    g.ui.hud.draw(&mut canvas, &g.ui.font, false);
    if g.flow.paused {
        draw_pause(g);
    }
    draw_menu(g);
    net_update(g);
    g.display.shown = Some(Showing::Level);
    finish_update(g);
}

/// Whether the view leaves no room for the status bar.
pub fn is_view_fullscreen(g: &GameState) -> bool {
    g.renderer.window.height == SCREEN_HEIGHT
}

/// Draws the view or the automap, and the status bar and the messages.
fn draw_level(g: &mut GameState, is_melting: bool) {
    erase_hud(g);
    if g.ui.automap.is_active() {
        let mut canvas = g.video.canvas(&g.wad);
        let automap = &g.ui.automap;
        automap.draw(&mut canvas, &g.world, &g.rules, g.demo.is_single);
    }
    let is_fullscreen = is_view_fullscreen(g);
    let was_covered = !is_fullscreen && g.display.was_fullscreen
        || g.display.was_help_drawn && !g.ui.menu.help_drawn();
    draw_status_bar(g, is_fullscreen, is_melting || was_covered);
    g.display.was_fullscreen = is_fullscreen;
    if !g.ui.automap.is_active() && !g.config.no_view {
        render_player_view(g, g.flow.shown_player);
    }
    // drawing the view reacts to input, which can open the automap
    let is_automap = g.ui.automap.is_active();
    let mut canvas = g.video.canvas(&g.wad);
    g.ui.hud.draw(&mut canvas, &g.ui.font, is_automap);
}

/// Draws the border of a small view, as long as something may have covered it.
fn draw_border(g: &mut GameState) {
    if g.ui.automap.is_active() || g.renderer.window.width == SCREEN_WIDTH {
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
    let new = core::mem::replace(&mut g.video.pixels, old.clone());
    let mut melt = Melt::new(old, new, g.video.scale, &mut g.random);
    let mut last = g.time() - 1;
    let mut is_done = false;
    while !is_done {
        let now = wait_for_tic(g, last);
        is_done = melt.advance(now - last, &mut g.video.pixels);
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
