//! What a view has to know to show a level.
use crate::assets::Assets;
use doom_sim::rules::GameRules;
use doom_sim::world::World;
use doom_wad::Wad;

/// A level that is being played. Views can only read it.
#[derive(Clone, Copy)]
pub struct LevelScene<'a> {
    pub world: &'a World,
    pub rules: &'a GameRules,
    pub assets: &'a Assets,
    pub wad: &'a Wad,
    /// The subsectors that the eyes of the player looked into last.
    pub seen: &'a [usize],
    /// The player wants to see the map.
    pub is_map_open: bool,
    /// The game goes on: it is not paused, and no menu is open.
    pub is_running: bool,
}
