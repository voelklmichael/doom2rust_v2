//! Everything that is drawn over the view or instead of it.
pub mod automap;
pub mod cheats;
pub mod display;
pub mod finale;
pub mod hud;
pub mod intermission;
pub mod melt;
pub mod menu;
pub mod menu_items;
pub mod quit_messages;
pub mod screenshot;
pub mod status_bar;
pub mod status_parts;
pub mod text;
pub mod title;
pub mod video;

use crate::game::GameState;
use crate::ui::automap::Automap;
use crate::ui::cheats::Cheats;
use crate::ui::finale::Finale;
use crate::ui::hud::{Hud, start_hud};
use crate::ui::intermission::Intermission;
use crate::ui::menu::MenuState;
use crate::ui::status_bar::StatusBar;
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
    start_hud(g);
}
