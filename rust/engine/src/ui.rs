//! State of everything drawn over or instead of the 3D view: menu, HUD, status bar, automap,
//! intermission, finale and screen wipe.
use crate::am_map::{AmMapState, am_map_static_init};
use crate::f_finale::FinaleState;
use crate::f_wipe::WipeState;
use crate::hu_lib::Font;
use crate::hu_stuff::HudState;
use crate::m_menu::{MenuState, m_menu_static_init};
use crate::st_lib::WidgetState;
use crate::st_stuff::{StatusBarState, st_stuff_static_init};
use crate::wi_stuff::{IntermissionState, wi_stuff_static_init};

pub struct Ui {
    pub font: Font,
    pub menu: MenuState,
    pub hud: HudState,
    pub status_bar: StatusBarState,
    pub widgets: WidgetState,
    pub automap: AmMapState,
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
            status_bar: StatusBarState::new(),
            widgets: WidgetState::new(),
            automap: AmMapState::new(),
            intermission: IntermissionState::new(),
            finale: FinaleState::new(),
            wipe: WipeState::new(),
        };
        am_map_static_init(&mut ui.automap);
        st_stuff_static_init(&mut ui.status_bar);
        wi_stuff_static_init(&mut ui.intermission);
        m_menu_static_init(&mut ui.menu);
        ui
    }
}
