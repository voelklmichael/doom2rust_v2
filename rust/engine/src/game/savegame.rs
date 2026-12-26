//! Savegame files: a header and the state of the simulation, both encoded with `postcard`.
use crate::error::DoomError;
use crate::game::GameState;
use crate::play::saving::{FORMAT, SavedLevel, snapshot};
use crate::prelude::*;
use serde::{Deserialize, Serialize};

const MAGIC: [u8; 4] = *b"D2RS";

/// Where savegames are stored.
pub const SAVEGAME_DIR: &str = "./.savegame/";

pub fn temp_save_game_file() -> String {
    format!("{SAVEGAME_DIR}temp.dsg")
}
pub fn save_game_file(slot: usize) -> String {
    format!("{SAVEGAME_DIR}doomsav{slot}.dsg")
}

/// What is needed to list a savegame and to start its level.
#[derive(Serialize, Deserialize)]
pub struct SaveHeader {
    magic: [u8; 4],
    format: u16,
    pub description: String,
    pub skill: Skill,
    pub episode: usize,
    pub map: usize,
    pub in_game: [bool; 4],
    pub level_time: i32,
}

/// Splits a savegame into its header and the rest; `None` if it is not one of ours.
fn read_header(data: &[u8]) -> Option<(SaveHeader, &[u8])> {
    let (header, rest) = postcard::take_from_bytes::<SaveHeader>(data).ok()?;
    (header.magic == MAGIC && header.format == FORMAT).then_some((header, rest))
}

/// The description the player gave a savegame, for the load and save menus.
pub fn read_description(data: &[u8]) -> Option<String> {
    Some(read_header(data)?.0.description)
}

/// Parses a savegame file. `Ok(None)` if it is not one this version can load.
pub fn parse(data: &[u8]) -> Result<Option<(SaveHeader, SavedLevel)>, DoomError> {
    let Some((header, rest)) = read_header(data) else {
        return Ok(None);
    };
    let body = postcard::from_bytes(rest).map_err(DoomError::BadSavegame)?;
    Ok(Some((header, body)))
}

/// The current game as a savegame file.
pub fn write(g: &mut GameState, description: &str) -> Result<Vec<u8>, DoomError> {
    let header = SaveHeader {
        magic: MAGIC,
        format: FORMAT,
        description: description.to_string(),
        skill: g.rules.skill,
        episode: g.rules.episode,
        map: g.rules.map,
        in_game: g.world.roster.in_game,
        level_time: g.world.thinkers.level_time,
    };
    let body = snapshot(&g.sim());
    let data = postcard::to_allocvec(&header).map_err(DoomError::BadSavegame)?;
    postcard::to_extend(&body, data).map_err(DoomError::BadSavegame)
}
