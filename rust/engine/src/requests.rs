//! What the simulation asks the game flow to do after the current tic.
use crate::prelude::*;
use crate::types::*;

pub struct Requests {
    pub gameaction: GameAction,
    pub secretexit: bool,
    /// The console player died: close the automap after this tic.
    pub stop_automap: bool,
    /// Lines for the error output.
    pub warnings: Vec<String>,
}
impl Requests {
    pub const fn new() -> Self {
        Self {
            gameaction: GameAction::Nothing,
            secretexit: false,
            stop_automap: false,
            warnings: Vec::new(),
        }
    }
}
