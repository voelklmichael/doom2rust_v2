//! What the simulation asks the game flow to do after the current tic.
use crate::types::*;

pub struct Requests {
    pub gameaction: gameaction_t,
    pub secretexit: bool,
    /// The console player died: close the automap after this tic.
    pub stop_automap: bool,
}
impl Requests {
    pub const fn new() -> Self {
        Self {
            gameaction: ga_nothing,
            secretexit: false,
            stop_automap: false,
        }
    }
}
