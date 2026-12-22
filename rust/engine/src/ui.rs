//! State of everything drawn over or instead of the 3D view: menu, HUD, status bar, automap,
//! intermission, finale and screen wipe.
use crate::am_map::AmMapState;
use crate::f_finale::FFinaleState;
use crate::f_wipe::FWipeState;
use crate::hu_stuff::HuStuffState;
use crate::m_menu::MMenuState;
use crate::st_lib::StLibState;
use crate::st_stuff::StStuffState;
use crate::wi_stuff::WiStuffState;

pub struct Ui {
    pub menu: MMenuState,
    pub hud: HuStuffState,
    pub status_bar: StStuffState,
    pub widgets: StLibState,
    pub automap: AmMapState,
    pub intermission: WiStuffState,
    pub finale: FFinaleState,
    pub wipe: FWipeState,
}
impl Ui {
    pub const fn new() -> Self {
        Self {
            menu: MMenuState::new(),
            hud: HuStuffState::new(),
            status_bar: StStuffState::new(),
            widgets: StLibState::new(),
            automap: AmMapState::new(),
            intermission: WiStuffState::new(),
            finale: FFinaleState::new(),
            wipe: FWipeState::new(),
        }
    }
}
