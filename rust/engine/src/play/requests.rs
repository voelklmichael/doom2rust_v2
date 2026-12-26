//! What the simulation asks the game flow to do after the current tic.
use crate::prelude::*;

/// Something that happens before the next tic.
pub enum GameAction {
    /// Starts the current level again.
    LoadLevel,
    NewGame {
        skill: Skill,
        episode: usize,
        map: usize,
    },
    /// Loads the savegame file of this name.
    LoadGame(String),
    SaveGame {
        slot: usize,
    },
    /// Plays the demo in the lump of this name.
    PlayDemo(String),
    /// The level is finished, perhaps through its secret exit.
    Completed {
        secret: bool,
    },
    /// The episode is finished.
    Victory,
    /// The intermission is over.
    NextLevel,
    Screenshot,
}

pub struct Requests {
    /// A later action replaces an earlier one.
    pub action: Option<GameAction>,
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
            action: None,
            stop_automap: false,
            player_entered: false,
            warnings: Vec::new(),
        }
    }
    pub fn exit_level(&mut self) {
        self.action = Some(GameAction::Completed { secret: false });
    }
    /// Ends the level through its secret exit.
    pub fn secret_exit_level(&mut self) {
        self.action = Some(GameAction::Completed { secret: true });
    }
    pub fn new_game(&mut self, skill: Skill, episode: usize, map: usize) {
        self.action = Some(GameAction::NewGame {
            skill,
            episode,
            map,
        });
    }
    pub fn play_demo(&mut self, lump: &str) {
        self.action = Some(GameAction::PlayDemo(lump.to_string()));
    }
}
