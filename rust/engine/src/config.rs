//! Startup configuration handed to the engine: the WAD data and the game options.
//!
//! The engine never touches the command line or looks for files: the frontend builds a
//! `Config` (see `doom-cli` for a command line parser) and passes the WAD bytes in.
use crate::prelude::*;
use alloc::string::String;
use alloc::vec::Vec;
use doom_pictures::scene::Art;

/// A WAD (or single lump file) held in memory. `name` decides how it is read: a name
/// ending in `wad` is a WAD directory, anything else a single lump named after the file.
#[derive(Clone, Debug, Default)]
pub struct WadFile {
    pub name: String,
    pub data: Vec<u8>,
}

/// A demo lump (`.lmp`) to play back.
#[derive(Clone, Debug)]
pub struct DemoFile {
    pub file: WadFile,
    /// Play at full speed without display timing limits and print the result (`-timedemo`).
    pub timedemo: bool,
}

/// From where a level is seen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    /// Through the eyes of the player. The host draws it unless the pictures are the original ones.
    FirstPerson,
    /// From above. The host draws it.
    ThirdPerson,
}

#[derive(Clone, Debug)]
pub struct Config {
    /// The IWAD. Its file name identifies Chex Quest / Hacx / Plutonia / TNT.
    pub iwad: WadFile,
    /// Extra PWADs, loaded after the IWAD (`-file`).
    pub pwads: Vec<WadFile>,
    pub demo: Option<DemoFile>,
    /// Record a demo under this name (`-record`).
    pub record: Option<String>,
    /// Start straight into a game instead of the title screen.
    pub skill: Option<Skill>,
    pub episode: Option<usize>,
    /// Map to warp to (`-warp`); the episode is ignored in Doom II.
    pub warp: Option<(usize, usize)>,
    /// Save slot to load at start.
    pub loadgame: Option<usize>,
    /// Doom II mission pack to emulate (`-pack`): `doom2`, `pack_tnt` or `pack_plut`.
    pub pack: Option<GameMission>,
    pub version: Option<GameVersion>,
    pub no_monsters: bool,
    pub respawn: bool,
    pub fast: bool,
    pub is_devparm: bool,
    /// 0 = coop, 1 = deathmatch, 2 = altdeath.
    pub deathmatch: u8,
    /// Movement speed in percent (`-turbo`), clamped to 10..=400.
    pub turbo: Option<i32>,
    /// Level time limit in minutes.
    pub time_limit: i32,
    pub long_turns: bool,
    pub no_draw: bool,
    /// Leaves out the 3D view and the pictures handed to the host, which stay black. The game is the same.
    pub no_view: bool,
    pub test_controls: bool,
    /// How many times finer than on the original screen of 320 by 200 pixels the 3D view is drawn, in both
    /// directions (`-scale`): 1 is the original picture, 4 the most.
    pub scale: usize,
    /// The view at the start.
    pub view: View,
    /// How pictures are shown at the start.
    pub art: Art,
    /// The host can draw levels. Then the player may switch the view and the pictures.
    pub has_host_views: bool,
}

impl Config {
    /// A normal game from the given IWAD.
    pub fn new(iwad: WadFile) -> Config {
        Config {
            iwad,
            pwads: Vec::new(),
            demo: None,
            record: None,
            skill: None,
            episode: None,
            warp: None,
            loadgame: None,
            pack: None,
            version: None,
            no_monsters: false,
            respawn: false,
            fast: false,
            is_devparm: false,
            deathmatch: 0,
            turbo: None,
            time_limit: 0,
            long_turns: false,
            no_draw: false,
            no_view: false,
            test_controls: false,
            scale: 1,
            view: View::FirstPerson,
            art: Art::Original,
            has_host_views: false,
        }
    }
}
