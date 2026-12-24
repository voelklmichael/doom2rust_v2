//! State of everything drawn over or instead of the 3D view: menu, HUD, status bar, automap,
//! intermission and finale.
use crate::am_map::Automap;
use crate::f_finale::Finale;
use crate::game::GameState;
use crate::hu_lib::Font;
use crate::hu_stuff::{Hud, start_hud};
use crate::m_cheat::Cheats;
use crate::m_menu::MenuState;
use crate::st_stuff::StatusBar;
use crate::wi_stuff::Intermission;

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
    let player = &g.world.roster.players[g.rules.consoleplayer];
    g.ui.status_bar.start(player);
    start_hud(g);
}
