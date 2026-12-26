//! Starts the game: takes in the configuration and the WADs, and shows the first frame (C: d_main.c).
use crate::config::WadFile;
use crate::error::DoomError;
use crate::game::GameState;
use crate::game::demo::start_recording;
use crate::game::edition::{identify_edition, program_name};
use crate::game::exit::fail;
use crate::game::flow::GameAction;
use crate::game::flow::init_new;
use crate::game::main_loop::{start_game_loop, try_run_tics};
use crate::game::net::{check_net_game, connect_net_game};
use crate::game::savegame::{self, SAVEGAME_DIR, save_game_file};
use crate::prelude::*;
use crate::render::view::init_render;
use crate::sound::channels::{init_music, play_cues, update_sounds};
use crate::ui::display::show_frame;
use crate::ui::title::start_title;
use doom_pictures::animations::Animations;
use doom_pictures::font::Font;
use doom_wad::name8;

const PROGRAM: &str = "Doom Generic 0.1";
const LICENSE: &str = "\
\x20Doom Generic is free software, covered by the GNU General Public
 License. There is NO warranty; not even for MERCHANTABILITY or FITNESS
 FOR A PARTICULAR PURPOSE. You are welcome to change and distribute
 copies under certain conditions. See the source for more information.
";
const MODIFIED_GRAPHICS: &str = "\
\x20WARNING: The loaded WAD file contains modified sprites or
 floor textures. You may want to use the '-merge' command
 line option instead of '-file'.
";
const FREEDOOM: &str = "\
\x20WARNING: You are playing using one of the Freedoom IWAD
 files, which might not work in this port. See this page
 for more information on how to play using Freedoom:
 http://www.chocolate-doom.org/wiki/index.php/Freedoom
";
const BFG_EDITION: &str = "\
\x20WARNING: You are playing using one of the Doom Classic
 IWAD files shipped with the Doom 3: BFG Edition. These are
 known to be incompatible with the regular IWAD files and
 may cause demos and network games to get out of sync.
";

/// What to begin with.
pub struct StartOptions {
    pub skill: Skill,
    pub episode: usize,
    pub map: usize,
    /// Begins with this level, not with the title.
    pub is_level: bool,
    /// The slot of a savegame to begin with instead.
    pub savegame: Option<usize>,
}

impl StartOptions {
    /// What the configuration says.
    fn new(g: &GameState) -> Self {
        let config = &g.config;
        let mut episode = config.episode.unwrap_or(1);
        let mut map = 1;
        if let Some((first, second)) = config.warp {
            if g.edition.mode == GameMode::Commercial {
                map = first;
            } else {
                (episode, map) = (first, second);
            }
        }
        if config.test_controls {
            (episode, map) = (1, 1);
        }
        Self {
            skill: config.skill.unwrap_or(Skill::Medium),
            episode,
            map,
            is_level: config.skill.is_some()
                || config.episode.is_some()
                || config.warp.is_some()
                || config.test_controls
                || config.record.is_some(),
            savegame: config.loadgame,
        }
    }
}

/// Starts the game as `g.config` says, and runs the first frame.
pub fn start(g: &mut GameState) {
    if let Err(e) = load_and_begin(g) {
        fail(g, &e.to_string());
    }
    play_cues(g);
    let is_shared = g.config.record.is_some()
        || matches!(g.flow.action, Some(GameAction::PlayDemo(_)))
        || g.rules.netgame;
    if g.release.is_bfg && is_shared {
        host_print!(g, "{BFG_EDITION}");
    }
    if let Some(name) = g.config.record.clone() {
        start_recording(g, &name);
    }
    try_run_tics(g);
    g.host.set_title(g.release.title);
    host_println!(
        g,
        "I_InitGraphics: DOOM screen size: w x h: {} x {}",
        SCREEN_WIDTH,
        SCREEN_HEIGHT
    );
    host_println!(
        g,
        "I_InitGraphics: Auto-scaling factor: {}",
        g.video.frame_scale()
    );
    g.renderer.apply_new_size();
    start_game_loop(g);
    if g.config.test_controls {
        g.display.skip_melting(g.flow.state);
    }
    run_frame(g);
}

/// Runs the tics that are due and shows a frame.
pub fn run_frame(g: &mut GameState) {
    try_run_tics(g);
    update_sounds(g);
    show_frame(g);
}

/// Loads everything, and asks for what comes first: a demo, a savegame, a level or the title.
fn load_and_begin(g: &mut GameState) -> Result<(), DoomError> {
    print_centered(g, PROGRAM);
    host_println!(g, "Z_Init: Init zone memory allocation daemon. ");
    apply_rules(g);
    host_println!(g, "V_Init: allocate screens.");
    load_wads(g)?;
    let demo = load_demo(g)?;
    g.release.look_at_wads(&g.edition, &g.wad);
    g.host.create_dir(SAVEGAME_DIR);
    host_println!(g, "Using {SAVEGAME_DIR} for savegames");
    g.release.check_modified(g.edition.mode, &g.wad)?;
    print_notices(g);
    host_println!(g, "I_Init: Setting up machine state.");
    init_music(&g.wad, &mut *g.host);
    connect_net_game(g);
    host_println!(g, "M_Init: Init miscellaneous info.");
    host_print!(g, "R_Init: Init DOOM refresh daemon - ");
    init_render(g)?;
    host_print!(g, "\nP_Init: Init Playloop state.\n");
    g.world.switches.load(&g.assets.surfaces, g.edition.mode)?;
    g.animations = Animations::load(&g.assets, &g.wad)?;
    host_println!(g, "S_Init: Setting up sound.");
    g.ui.menu.cue_volumes(&mut g.cues);
    play_cues(g);
    host_println!(g, "D_CheckNetGame: Checking network game status.");
    let options = check_net_game(g, StartOptions::new(g));
    host_println!(
        g,
        "Emulating the behavior of the '{}' executable.",
        program_name(g.edition.version)
    );
    host_println!(g, "HU_Init: Setting up heads up display.");
    g.ui.font = Font::load(&g.wad);
    host_println!(g, "ST_Init: Init status bar.");
    g.ui.status_bar.load(&g.wad, g.rules.console_player);

    if let Some(lump) = demo {
        g.flow.play_demo(&lump);
    } else if let Some(file) = options.savegame.and_then(|slot| loadable_savegame(g, slot)) {
        g.flow.action = Some(GameAction::LoadGame(file));
    } else if options.is_level || g.rules.netgame {
        init_new(g, options.skill, options.episode, options.map)?;
    } else {
        start_title(g);
    }
    Ok(())
}

/// The file of a slot, if it holds a savegame; else says why not. Asked before anything begins, because
/// a game that skips the title for a savegame and then has none is in a level without players.
fn loadable_savegame(g: &mut GameState, slot: usize) -> Option<String> {
    let file = save_game_file(slot);
    let problem = match g.host.read_file(&file) {
        None => "cannot be read".to_string(),
        Some(data) => match savegame::parse(&data) {
            Ok(Some(_)) => return Some(file),
            Ok(None) => "is not a savegame of this version".to_string(),
            Err(e) => e.to_string(),
        },
    };
    host_eprintln!(g, "-loadgame: {file} {problem}");
    None
}

/// Takes over the rules from the configuration.
fn apply_rules(g: &mut GameState) {
    g.rules.no_monsters = g.config.no_monsters;
    g.rules.respawn_option = g.config.respawn;
    g.rules.fast_option = g.config.fast;
    g.rules.deathmatch = g.config.deathmatch;
    g.rules.time_limit = g.config.time_limit;
    if g.config.is_devparm {
        host_println!(g, "Development mode ON.");
    }
    if let Some(scale) = g.config.turbo {
        let scale = scale.clamp(10, 400);
        host_println!(g, "turbo scale: {scale}%");
        g.input.scale_pace(scale);
    }
}

fn add_file(g: &mut GameState, file: &WadFile) -> Result<(), DoomError> {
    host_println!(g, " adding {}", file.name);
    Ok(g.wad.add(&file.name, &file.data)?)
}

/// Loads the IWAD and the other WADs, and works out what game they are.
fn load_wads(g: &mut GameState) -> Result<(), DoomError> {
    host_println!(g, "W_Init: Init WADfiles.");
    add_file(g, &g.config.iwad.clone())?;
    g.edition = identify_edition(&g.wad, &g.config)?;
    g.release.is_modified = !g.config.pwads.is_empty();
    g.release.is_bfg = g.wad.has("dmenupic");
    if g.release.is_bfg {
        host_println!(g, "BFG Edition: Using workarounds as needed.");
    }
    for wad in &g.config.pwads.clone() {
        add_file(g, wad)?;
    }
    Ok(())
}

/// Adds the file of the demo to play, if there is one, and returns the name of its lump.
fn load_demo(g: &mut GameState) -> Result<Option<String>, DoomError> {
    let Some(demo) = g.config.demo.clone() else {
        return Ok(None);
    };
    host_println!(g, "Playing demo {}.", demo.file.name);
    add_file(g, &demo.file)?;
    g.demo.is_timed = demo.timedemo;
    g.demo.is_single = !demo.timedemo;
    g.main_loop.single_tics = demo.timedemo;
    let lump = g.wad.lumps.last();
    Ok(Some(lump.map_or(String::new(), |lump| name8(&lump.name))))
}

/// The title of the game, the license and what may go wrong with these WADs.
fn print_notices(g: &mut GameState) {
    let has = |lump| g.wad.has(lump);
    let has_graphics = has("SS_START") || has("FF_END");
    let is_freedoom = has("FREEDOOM") && !has("FREEDM");
    if has_graphics {
        print_divider(g);
        host_print!(g, "{MODIFIED_GRAPHICS}");
    }
    print_divider(g);
    print_centered(g, g.release.title);
    print_divider(g);
    host_print!(g, "{LICENSE}");
    print_divider(g);
    if is_freedoom {
        host_print!(g, "{FREEDOOM}");
        print_divider(g);
    }
}

fn print_centered(g: &mut GameState, text: &str) {
    let indent = 35usize.saturating_sub(text.len() / 2);
    host_println!(g, "{:indent$}{text}", "");
}

fn print_divider(g: &mut GameState) {
    host_println!(g, "{:=<75}", "");
}
