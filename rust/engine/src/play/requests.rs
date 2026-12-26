//! What the simulation tells the game after a tic.
use crate::prelude::*;

/// Why the level does not go on.
pub enum LevelEnd {
    /// The only player died and wants to start again.
    Restart,
    /// The level is finished, perhaps through its secret exit.
    Finished { secret: bool },
}

pub struct Requests {
    /// A later end replaces an earlier one.
    pub level_end: Option<LevelEnd>,
    /// The console player died: close the automap after this tic.
    pub stop_automap: bool,
    /// The console player came into the level with a new body: the status bar and the HUD start anew.
    pub player_entered: bool,
    /// Lines for the error output.
    pub warnings: Vec<String>,
}
impl Requests {
    pub const fn new() -> Self {
        Self {
            level_end: None,
            stop_automap: false,
            player_entered: false,
            warnings: Vec::new(),
        }
    }
    pub fn exit_level(&mut self) {
        self.level_end = Some(LevelEnd::Finished { secret: false });
    }
    /// Ends the level through its secret exit.
    pub fn secret_exit_level(&mut self) {
        self.level_end = Some(LevelEnd::Finished { secret: true });
    }
}
