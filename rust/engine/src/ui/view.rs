//! The original view in the program.
use crate::error::DoomError;
use crate::game::GameState;
use crate::game::main_loop::net_update;
use crate::prelude::*;
use doom_first_person::scene::Scene;
use doom_first_person::view::{ViewSize, Viewpoint};
use doom_menus::menu::MenuState;
use doom_pictures::assets::Assets;

/// The parts of the game state the 3D view works on.
fn scene(g: &mut GameState) -> Scene<'_> {
    Scene {
        view: &mut g.renderer,
        level: &g.world.level,
        assets: &mut g.assets,
        lumps: &g.wad.lumps,
        video: &mut g.video.pixels,
        thinkers: &g.world.thinkers,
        roster: &g.world.roster,
    }
}

/// The size of the view that was chosen in the menu.
pub fn chosen_size(menu: &MenuState) -> ViewSize {
    ViewSize {
        blocks: menu.view_blocks(),
        low_detail: menu.is_low_detail(),
    }
}

pub fn init_render(g: &mut GameState) -> Result<(), DoomError> {
    let mut warnings = Vec::new();
    g.assets = Assets::load(&g.wad, g.release.is_modified, &mut warnings)?;
    for warning in warnings {
        host_println!(g, "{warning}");
    }
    g.renderer.scale = g.video.scale as i32;
    g.renderer.new_size = Some(chosen_size(&g.ui.menu));
    Ok(())
}

pub fn render_player_view(g: &mut GameState, number: usize) {
    let player = &g.world.roster.players[number];
    let body = &g.world.thinkers[player.mobj()];
    let sector_count = g.world.level.sectors.len();
    g.renderer
        .start_frame(Viewpoint::new(number, player, body), sector_count);
    net_update(g);
    scene(g).draw_map();
    g.world.level.discover(&g.renderer.seen_lines);
    net_update(g);
    scene(g).draw_planes();
    net_update(g);
    scene(g).draw_masked();
    net_update(g);
}

/// Draws the border for the size of the view, to be shown later.
pub fn fill_back_screen(g: &mut GameState) {
    let view = &mut g.renderer;
    view.border.prepare(&view.window, g.edition.mode, &g.wad);
}

/// Shows the border on the screen, everywhere around the view.
pub fn draw_view_border(g: &mut GameState) {
    let mut canvas = g.video.canvas(&g.wad);
    g.renderer.border.draw(&mut canvas, &g.renderer.window);
}

/// Sets the palette for the state of the player at the screen.
pub fn update_palette(g: &mut GameState) {
    let player = &g.world.roster.players[g.rules.console_player];
    let palette = g.ui.status_bar.new_palette(player, &g.edition, &g.wad);
    if let Some(palette) = palette {
        g.video.set_palette(palette);
    }
}

/// Draws the status bar, or what changed of it. In a `fullscreen` view it is only shown with the automap.
pub fn draw_status_bar(g: &mut GameState, fullscreen: bool, refresh: bool) {
    update_palette(g);
    let refresh = g.ui.status_bar.take_redraw() || refresh;
    if fullscreen && !g.ui.automap.is_active() {
        return;
    }
    let player = &g.world.roster.players[g.rules.console_player];
    let mut canvas = g.video.canvas(&g.wad);
    let bar = &mut g.ui.status_bar;
    bar.draw(&mut canvas, player, &g.rules, refresh);
}
