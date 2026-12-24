//! Which game an IWAD belongs to (C: d_iwad.c).
use crate::error::DoomError;
use crate::types::GameMission;
use crate::w_wad::{Wad, name_key};

const IWADS: [(&str, GameMission); 10] = [
    ("doom2.wad", GameMission::Doom2),
    ("plutonia.wad", GameMission::PackPlut),
    ("tnt.wad", GameMission::PackTnt),
    ("doom.wad", GameMission::Doom),
    ("doom1.wad", GameMission::Doom),
    ("chex.wad", GameMission::PackChex),
    ("hacx.wad", GameMission::PackHacx),
    ("freedm.wad", GameMission::Doom2),
    ("freedoom2.wad", GameMission::Doom2),
    ("freedoom1.wad", GameMission::Doom),
];

/// Lumps that only the other games made with this engine have.
const OTHER_GAMES: [(&str, &str); 3] = [
    ("IMPXA1", "Heretic"),
    ("ETTNA1", "Hexen"),
    ("AGRDA1", "Strife"),
];

/// The game a known IWAD file name stands for.
pub fn identify_iwad_by_name(path: &str) -> Option<GameMission> {
    let name = path.rsplit('/').next().unwrap_or(path);
    IWADS
        .iter()
        .find(|(iwad, _)| name.eq_ignore_ascii_case(iwad))
        .map(|&(_, mission)| mission)
}

/// The game an IWAD with an unknown name is for, going by the first map in it.
pub fn identify_iwad_by_maps(wad: &Wad) -> Option<GameMission> {
    wad.lumps
        .iter()
        .find_map(|lump| match &name_key(&lump.name) {
            b"MAP01\0\0\0" => Some(GameMission::Doom2),
            b"E1M1\0\0\0\0" => Some(GameMission::Doom),
            _ => None,
        })
}

/// Refuses the IWADs of Heretic, Hexen and Strife.
pub fn check_correct_iwad(wad: &Wad) -> Result<(), DoomError> {
    OTHER_GAMES
        .into_iter()
        .find(|(lump, _)| wad.check_num_for_name(lump).is_some())
        .map_or(Ok(()), |(_, game)| Err(DoomError::OtherGame(game)))
}
