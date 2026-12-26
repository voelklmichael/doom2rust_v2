//! Everything that is drawn over the view or instead of it.
pub mod automap;
pub mod cheats;
pub mod display;
pub mod menu;
pub mod screens;
pub mod screenshot;
pub mod video;
pub mod view;

use crate::game::GameState;
use crate::ui::cheats::Cheats;
use doom_first_person::automap::Automap;
use doom_first_person::status_bar::StatusBar;
use doom_menus::finale::Finale;
use doom_menus::hud::{Hud, level_title};
use doom_menus::intermission::Intermission;
use doom_menus::menu::MenuState;
use doom_pictures::font::Font;

pub struct Ui {
    pub font: Font,
    pub menu: MenuState,
    pub hud: Hud,
    pub status_bar: StatusBar,
    pub cheats: Cheats,
    pub automap: Automap,
    /// The current intermission and finale, or the last ones.
    pub intermission: Option<Intermission>,
    pub finale: Option<Finale>,
}
impl Ui {
    pub fn new() -> Self {
        Self {
            font: Font::new(),
            menu: MenuState::new(),
            hud: Hud::new(),
            status_bar: StatusBar::new(),
            cheats: Cheats::new(),
            automap: Automap::new(),
            intermission: None,
            finale: None,
        }
    }
}

/// Sets up the status bar and the HUD for the console player, who was just spawned.
pub fn start_level(g: &mut GameState) {
    let player = &g.world.roster.players[g.rules.console_player];
    g.ui.status_bar.start(player);
    let line_height = g.ui.font.line_height(&g.wad);
    let title = level_title(&g.rules, &g.edition);
    g.ui.hud.start(title, line_height);
}

/// Takes the text of the last frame off the border of the view.
pub fn erase_hud(g: &mut GameState) {
    let view = &g.renderer.window;
    // Only a small view has a border. The automap covers everything.
    let can_erase = !g.ui.automap.is_active() && view.left != 0;
    let line_height = g.ui.font.line_height(&g.wad) + 1;
    let mut canvas = g.video.canvas(&g.wad);
    g.ui.hud.fade(|line| {
        if can_erase {
            let border = &g.renderer.border;
            border.show_rows(&mut canvas, view, line.top(), line_height);
        }
    });
}
