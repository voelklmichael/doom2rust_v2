//! State of everything drawn over or instead of the 3D view: menu, HUD, status bar, automap,
//! intermission, finale and screen wipe.
use crate::am_map::Automap;
use crate::f_finale::FinaleState;
use crate::f_wipe::WipeState;
use crate::hu_lib::Font;
use crate::hu_stuff::{HudState, hu_start};
use crate::m_cheat::Cheats;
use crate::m_menu::MenuState;
use crate::overlay::Overlay;
use crate::st_stuff::StatusBar;
use crate::wi_stuff::{IntermissionState, wi_stuff_static_init};

pub struct Ui {
    pub font: Font,
    pub menu: MenuState,
    pub hud: HudState,
    pub status_bar: StatusBar,
    pub cheats: Cheats,
    pub automap: Automap,
    pub intermission: IntermissionState,
    pub finale: FinaleState,
    pub wipe: WipeState,
}
impl Ui {
    pub fn new() -> Self {
        let mut ui = Self {
            font: Font::new(),
            menu: MenuState::new(),
            hud: HudState::new(),
            status_bar: StatusBar::new(),
            cheats: Cheats::new(),
            automap: Automap::new(),
            intermission: IntermissionState::new(),
            finale: FinaleState::new(),
            wipe: WipeState::new(),
        };
        wi_stuff_static_init(&mut ui.intermission);
        ui
    }
}

/// Sets up the status bar and the HUD for the console player, who was just spawned.
pub fn start_level(g: &mut Overlay) {
    let player = &g.world.roster.players[g.rules.consoleplayer];
    g.ui.status_bar.start(player);
    hu_start(g);
}
