//! Game startup, command line / WAD setup and the main display/loop driver (C: d_main.c).
use crate::config::WadFile;
use crate::d_loop::{net_update, start_game_loop, try_run_tics};
use crate::d_net::{check_net_game, connect_net_game};
use crate::demo::start_recording;
use crate::edition::Edition;
use crate::f_finale::draw_finale;
use crate::f_wipe::Melt;
use crate::g_game::{g_responder, init_new};
use crate::hu_lib::Font;
use crate::hu_stuff::erase_hud;
use crate::i_input::poll_events;
use crate::i_system::i_error;
use crate::i_video::finish_update;
use crate::m_menu::{draw_menu, menu_responder};
use crate::prelude::*;
use crate::requests::GameAction;
use crate::types::*;

use crate::error::DoomError;
use crate::game::GameState;
use crate::p_setup::p_init;
use crate::r_draw::{draw_view_border, fill_back_screen};
use crate::r_main::{r_init, render_player_view};
use crate::s_sound::{init_music, play_cues, update_sounds};
use crate::savegame::save_game_file;
use crate::st_stuff::draw_status_bar;
use crate::title::{draw_title, start_title};
use crate::v_video::Canvas;
use crate::w_wad::name8;
pub fn process_events(g: &mut GameState) {
    let events = poll_events(g);
    if g.edition.is_store_demo {
        return;
    }
    for ev in events {
        if menu_responder(g, &ev) {
            continue;
        }
        g_responder(g, &ev);
    }
}
pub fn d_display(g: &mut GameState) {
    if g.demo.is_timed && g.config.nodraw {
        return;
    }
    let mut redrawsbar: bool = false;
    if g.renderer.apply_new_size() {
        g.d_main.oldgamestate = GameStateKind::ForceWipe;
        g.d_main.borderdrawcount = 3;
    }
    // The old picture, if it melts into the new one.
    let wipe = g.g_game.gamestate != g.d_main.wipegamestate;
    let old = wipe.then(|| g.i_video.video.clone());
    if g.g_game.gamestate == GameStateKind::Level && g.world.gametic != 0 {
        erase_hud(g);
    }
    match g.g_game.gamestate {
        GameStateKind::Level => {
            if g.world.gametic != 0 {
                if g.ui.automap.is_active() {
                    let mut canvas = Canvas {
                        pixels: &mut g.i_video.video,
                        wad: &g.w_wad,
                    };
                    let automap = &g.ui.automap;
                    automap.draw(&mut canvas, &g.world, &g.rules, g.demo.is_single);
                }
                if wipe || g.renderer.window.height != 200 && g.d_main.fullscreen {
                    redrawsbar = true;
                }
                if g.d_main.inhelpscreensstate && !g.ui.menu.help_drawn() {
                    redrawsbar = true;
                }
                {
                    let fullscreen = g.renderer.window.height == 200;
                    draw_status_bar(g, fullscreen, redrawsbar);
                }
                g.d_main.fullscreen = g.renderer.window.height == 200;
            }
        }
        GameStateKind::Intermission => {
            if let Some(intermission) = &g.ui.intermission {
                let mut canvas = Canvas {
                    pixels: &mut g.i_video.video,
                    wad: &g.w_wad,
                };
                intermission.draw(&mut canvas);
            }
        }
        GameStateKind::Finale => {
            draw_finale(g);
        }
        GameStateKind::Demoscreen => {
            draw_title(g);
        }
        _ => {}
    }
    if g.g_game.gamestate == GameStateKind::Level
        && !g.ui.automap.is_active()
        && g.world.gametic != 0
    {
        render_player_view(g, g.g_game.displayplayer);
    }
    if g.g_game.gamestate == GameStateKind::Level && g.world.gametic != 0 {
        let mut canvas = Canvas {
            pixels: &mut g.i_video.video,
            wad: &g.w_wad,
        };
        let automap = g.ui.automap.is_active();
        g.ui.hud.draw(&mut canvas, &g.ui.font, automap);
    }
    if g.g_game.gamestate != g.d_main.oldgamestate && g.g_game.gamestate != GameStateKind::Level {
        g.i_video.set_palette(&(g.w_wad.lump_vec_name("PLAYPAL")));
    }
    if g.g_game.gamestate == GameStateKind::Level && g.d_main.oldgamestate != GameStateKind::Level {
        g.d_main.viewactivestate = false;
        fill_back_screen(g);
    }
    if g.g_game.gamestate == GameStateKind::Level
        && !g.ui.automap.is_active()
        && g.renderer.window.width != 320
    {
        if g.ui.menu.is_open() || g.d_main.menuactivestate || !g.d_main.viewactivestate {
            g.d_main.borderdrawcount = 3;
        }
        if g.d_main.borderdrawcount != 0 {
            draw_view_border(g);
            g.d_main.borderdrawcount -= 1;
        }
    }
    g.d_main.menuactivestate = g.ui.menu.is_open();
    g.d_main.viewactivestate = g.g_game.viewactive;
    g.d_main.inhelpscreensstate = g.ui.menu.help_drawn();
    g.d_main.wipegamestate = g.g_game.gamestate;
    g.d_main.oldgamestate = g.d_main.wipegamestate;
    if g.g_game.paused {
        let y: i32 = if g.ui.automap.is_active() {
            4
        } else {
            g.renderer.window.top + 4
        };
        let x = g.renderer.window.left + (g.renderer.window.width - 68) / 2;
        g.canvas().draw_named(x, y, "M_PAUSE");
    }
    draw_menu(g);
    net_update(g);
    let Some(old) = old else {
        finish_update(g);
        return;
    };
    let new = core::mem::replace(&mut g.i_video.video, old.clone());
    let mut melt = Melt::new(old, new, &mut g.m_random);
    let mut wipestart: i32 = g.time() - 1;
    loop {
        let mut tics: i32;
        let mut nowtime: i32;
        loop {
            nowtime = g.time();
            tics = nowtime - wipestart;
            g.host.sleep_ms(1);
            if tics > 0 {
                break;
            }
        }
        wipestart = nowtime;
        let done = melt.advance(tics, &mut g.i_video.video);
        draw_menu(g);
        finish_update(g);
        if done {
            break;
        }
    }
}
pub fn doomgeneric_tick(g: &mut GameState) {
    try_run_tics(g);
    update_sounds(g);
    d_display(g);
}
pub fn doom_loop(g: &mut GameState) {
    play_cues(g);
    if g.edition.is_bfg
        && (g.config.record.is_some()
            || matches!(g.requests.action, Some(GameAction::PlayDemo(_)))
            || g.rules.netgame)
    {
        host_print!(
            g,
            " WARNING: You are playing using one of the Doom Classic\n IWAD files shipped with the Doom 3: BFG Edition. These are\n known to be incompatible with the regular IWAD files and\n may cause demos and network games to get out of sync.\n"
        );
    }
    if let Some(name) = g.config.record.clone() {
        start_recording(g, &name);
    }
    try_run_tics(g);
    g.host.set_title(g.edition.title);
    host_println!(
        g,
        "I_InitGraphics: DOOM screen size: w x h: {} x {}",
        SCREENWIDTH,
        SCREENHEIGHT
    );
    host_println!(
        g,
        "I_InitGraphics: Auto-scaling factor: {}",
        DOOMGENERIC_RESX / SCREENWIDTH
    );
    g.renderer.apply_new_size();
    start_game_loop(g);
    if g.g_game.testcontrols {
        g.d_main.wipegamestate = g.g_game.gamestate;
    }
    doomgeneric_tick(g);
}
fn print_banner(g: &mut GameState, msg: &str) {
    let spaces: i32 = 35 - msg.len() as i32 / 2;
    for _ in 0..spaces {
        host_print!(g, " ");
    }
    host_println!(g, "{}", msg);
}
fn print_divider(g: &mut GameState) {
    for _ in 0..75 {
        host_print!(g, "=");
    }
    host_println!(g);
}
fn print_startup_banner(g: &mut GameState, gamedescription: &str) {
    print_divider(g);
    print_banner(g, gamedescription);
    print_divider(g);
    host_print!(
        g,
        " Doom Generic is free software, covered by the GNU General Public\n License. There is NO warranty; not even for MERCHANTABILITY or FITNESS\n FOR A PARTICULAR PURPOSE. You are welcome to change and distribute\n copies under certain conditions. See the source for more information.\n"
    );
    print_divider(g);
}
fn add_file(g: &mut GameState, file: &WadFile) -> Result<(), DoomError> {
    host_println!(g, " adding {}", file.name);
    g.w_wad.add(&file.name, &file.data)
}
/// Loads the IWAD and the extra WADs from `g.config` and works out the game mode and version.
fn load_wads(g: &mut GameState) -> Result<(), DoomError> {
    host_println!(g, "W_Init: Init WADfiles.");
    add_file(g, &g.config.iwad.clone())?;
    g.edition = Edition::identify(&g.w_wad, &g.config)?;
    if g.edition.is_bfg {
        host_println!(g, "BFG Edition: Using workarounds as needed.");
    }
    for wad in &g.config.pwads.clone() {
        add_file(g, wad)?;
    }
    Ok(())
}
/// Adds the demo file, if any, and returns the name of its lump.
fn load_demo(g: &mut GameState) -> Result<String, DoomError> {
    let Some(demo) = g.config.demo.clone() else {
        return Ok(String::new());
    };
    host_println!(g, "Playing demo {}.", demo.file.name);
    add_file(g, &demo.file)?;
    let lump = g.w_wad.lumps.last();
    Ok(lump.map_or(String::new(), |lump| name8(&lump.name)))
}
/// Sets the level to start in from the configuration.
fn apply_start_options(g: &mut GameState) {
    g.d_main.startskill = Skill::Medium;
    g.d_main.startepisode = 1;
    g.d_main.startmap = 1;
    g.d_main.autostart = false;
    if let Some(skill) = g.config.skill {
        g.d_main.startskill = skill;
        g.d_main.autostart = true;
    }
    if let Some(episode) = g.config.episode {
        g.d_main.startepisode = episode;
        g.d_main.startmap = 1;
        g.d_main.autostart = true;
    }
    g.rules.timelimit = g.config.timelimit;
    if let Some((first, second)) = g.config.warp {
        if g.edition.mode == GameMode::Commercial {
            g.d_main.startmap = first;
        } else {
            g.d_main.startepisode = first;
            g.d_main.startmap = second;
        }
        g.d_main.autostart = true;
    }
    if g.config.testcontrols {
        g.d_main.startepisode = 1;
        g.d_main.startmap = 1;
        g.d_main.autostart = true;
        g.g_game.testcontrols = true;
    }
    g.d_main.startloadgame = g.config.loadgame;
}
/// Boots the game from `g.config`, then runs the first frame.
pub fn doom_main(g: &mut GameState) {
    if let Err(e) = start(g) {
        i_error(g, &e.to_string());
    }
    doom_loop(g);
}
fn start(g: &mut GameState) -> Result<(), DoomError> {
    print_banner(g, PACKAGE_STRING);
    host_println!(g, "Z_Init: Init zone memory allocation daemon. ");
    g.rules.no_monsters = g.config.nomonsters;
    g.rules.respawn_option = g.config.respawn;
    g.rules.fast_option = g.config.fast;
    g.d_main.devparm = g.config.devparm;
    g.rules.deathmatch = g.config.deathmatch;
    if g.d_main.devparm {
        host_print!(g, "{}", D_DEVSTR);
    }
    if let Some(scale) = g.config.turbo {
        let scale = scale.clamp(10, 400);
        host_println!(g, "turbo scale: {}%", scale);
        g.input.scale_pace(scale);
    }
    host_println!(g, "V_Init: allocate screens.");
    load_wads(g)?;
    let demolumpname = load_demo(g)?;
    g.edition.look_at_wads(&g.w_wad);
    g.d_main.savegamedir = String::from("./.savegame/");
    g.host.create_dir("./.savegame/");
    host_println!(g, "Using {} for savegames", g.d_main.savegamedir);
    g.edition.check_modified(&g.w_wad)?;
    if g.w_wad.check_num_for_name("SS_START").is_some()
        || g.w_wad.check_num_for_name("FF_END").is_some()
    {
        print_divider(g);
        host_print!(
            g,
            " WARNING: The loaded WAD file contains modified sprites or\n floor textures. You may want to use the '-merge' command\n line option instead of '-file'.\n"
        );
    }
    print_startup_banner(g, g.edition.title);
    if g.w_wad.check_num_for_name("FREEDOOM").is_some()
        && g.w_wad.check_num_for_name("FREEDM").is_none()
    {
        host_print!(
            g,
            " WARNING: You are playing using one of the Freedoom IWAD\n files, which might not work in this port. See this page\n for more information on how to play using Freedoom:\n http://www.chocolate-doom.org/wiki/index.php/Freedoom\n"
        );
        print_divider(g);
    }
    host_println!(g, "I_Init: Setting up machine state.");
    init_music(&g.w_wad, &mut *g.host);
    connect_net_game(g);
    apply_start_options(g);
    host_println!(g, "M_Init: Init miscellaneous info.");
    host_print!(g, "R_Init: Init DOOM refresh daemon - ");
    r_init(g)?;
    host_print!(g, "\nP_Init: Init Playloop state.\n");
    p_init(g)?;
    host_println!(g, "S_Init: Setting up sound.");
    g.ui.menu.cue_volumes(&mut g.cues);
    play_cues(g);
    host_println!(g, "D_CheckNetGame: Checking network game status.");
    check_net_game(g);
    host_println!(
        g,
        "Emulating the behavior of the '{}' executable.",
        g.edition.program()
    );
    host_println!(g, "HU_Init: Setting up heads up display.");
    g.ui.font = Font::load(&g.w_wad);
    host_println!(g, "ST_Init: Init status bar.");
    g.ui.status_bar.load(&g.w_wad, g.rules.consoleplayer);
    if g.config.record.is_some() {
        g.d_main.autostart = true;
    }
    if let Some(demo) = g.config.demo.clone() {
        if demo.timedemo {
            g.demo.is_timed = true;
            g.d_loop.singletics = true;
        } else {
            g.demo.is_single = true;
        }
        g.requests.play_demo(&demolumpname);
        return Ok(());
    }
    if let Some(slot) = g.d_main.startloadgame.and_then(|n| usize::try_from(n).ok()) {
        let savefile = save_game_file(&g.d_main, slot);
        g.requests.action = Some(GameAction::LoadGame(savefile));
    }
    if !matches!(g.requests.action, Some(GameAction::LoadGame(_))) {
        if g.d_main.autostart || g.rules.netgame {
            init_new(
                g,
                g.d_main.startskill,
                g.d_main.startepisode,
                g.d_main.startmap,
            )?;
        } else {
            start_title(g);
        }
    }
    Ok(())
}

pub struct StartState {
    pub borderdrawcount: i32,
    pub oldgamestate: GameStateKind,
    pub fullscreen: bool,
    pub inhelpscreensstate: bool,
    pub menuactivestate: bool,
    pub viewactivestate: bool,
    pub savegamedir: String,
    pub devparm: bool,
    pub startskill: Skill,
    pub startepisode: usize,
    pub startmap: usize,
    pub autostart: bool,
    pub startloadgame: Option<i32>,
    pub wipegamestate: GameStateKind,
}
impl StartState {
    pub const fn new() -> Self {
        Self {
            borderdrawcount: 0,
            oldgamestate: GameStateKind::ForceWipe,
            fullscreen: false,
            inhelpscreensstate: false,
            menuactivestate: false,
            viewactivestate: false,
            savegamedir: String::new(),
            devparm: false,
            startskill: Skill::Baby,
            startepisode: 0,
            startmap: 0,
            autostart: false,
            startloadgame: Some(0),
            wipegamestate: GameStateKind::Demoscreen,
        }
    }
}

pub const PACKAGE_STRING: &str = "Doom Generic 0.1";
pub const D_DEVSTR: &str = "Development mode ON.\n";
