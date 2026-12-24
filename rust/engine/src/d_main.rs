//! Game startup, command line / WAD setup and the main display/loop driver (C: d_main.c).
use crate::config::WadFile;
use crate::d_event::pop_event;
use crate::d_iwad::{check_correct_iwad, identify_iwad_by_maps, identify_iwad_by_name};
use crate::d_loop::{net_update, start_game_loop, try_run_tics};
use crate::d_net::{check_net_game, connect_net_game};
use crate::f_finale::f_drawer;
use crate::f_wipe::{wipe_end_screen, wipe_screen_wipe, wipe_start_screen};
use crate::g_game::{
    begin_recording, check_demo_status, defered_play_demo, g_load_game, g_responder, init_new,
    record_demo, time_demo,
};
use crate::hu_lib::Font;
use crate::hu_stuff::{hu_drawer, hu_erase};
use crate::i_system::{at_exit, i_error, print_banner, print_divider, print_startup_banner};
use crate::i_timer::{get_time, i_sleep};
use crate::i_video::{finish_update, init_graphics, set_window_title};
use crate::m_menu::{draw_menu, menu_responder};
use crate::overlay::Overlay;
use crate::prelude::*;
use crate::types::*;

use crate::error::DoomError;
use crate::game::GameState;
use crate::p_setup::p_init;
use crate::r_draw::{draw_view_border, fill_back_screen};
use crate::r_main::{execute_set_view_size, r_init, render_player_view};
use crate::s_sound::{init_music, play_cues, update_sounds};
use crate::savegame::save_game_file;
use crate::st_stuff::draw_status_bar;
use crate::v_video::{Canvas, draw_mouse_speed_box, draw_patch_direct, v_draw_patch};
use crate::w_wad::{Wad, name8};
use crate::wi_stuff::wi_drawer;
pub fn process_events(g: &mut GameState) {
    if g.d_main.storedemo {
        return;
    }
    while let Some(ev) = pop_event(&mut g.d_event) {
        if menu_responder(g, &ev) {
            continue;
        }
        g_responder(g, &ev);
    }
}
pub fn d_display(g: &mut GameState) {
    let wipe: bool;
    if g.demo.nodrawers {
        return;
    }
    let mut redrawsbar: bool = false;
    if g.renderer.main.setsizeneeded {
        execute_set_view_size(g);
        g.d_main.oldgamestate = GameStateKind::ForceWipe;
        g.d_main.borderdrawcount = 3;
    }
    if g.g_game.gamestate != g.d_main.wipegamestate {
        wipe = true;
        wipe_start_screen(&mut g.overlay());
    } else {
        wipe = false;
    }
    if g.g_game.gamestate == GameStateKind::Level && g.world.gametic != 0 {
        hu_erase(g);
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
                    automap.draw(&mut canvas, &g.world, &g.rules, g.demo.singledemo);
                }
                if wipe || g.renderer.draw.viewheight != 200 && g.d_main.fullscreen {
                    redrawsbar = true;
                }
                if g.d_main.inhelpscreensstate && !g.ui.menu.help_drawn() {
                    redrawsbar = true;
                }
                {
                    let fullscreen = g.renderer.draw.viewheight == 200;
                    draw_status_bar(&mut g.overlay(), fullscreen, redrawsbar);
                }
                g.d_main.fullscreen = g.renderer.draw.viewheight == 200;
            }
        }
        GameStateKind::Intermission => {
            wi_drawer(&mut g.overlay());
        }
        GameStateKind::Finale => {
            f_drawer(g);
        }
        GameStateKind::Demoscreen => {
            page_drawer(&mut g.overlay());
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
        hu_drawer(&mut g.overlay());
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
        && g.renderer.draw.scaledviewwidth != 320
    {
        if g.ui.menu.is_open() || g.d_main.menuactivestate || !g.d_main.viewactivestate {
            g.d_main.borderdrawcount = 3;
        }
        if g.d_main.borderdrawcount != 0 {
            draw_view_border(g);
            g.d_main.borderdrawcount -= 1;
        }
    }
    if g.g_game.testcontrols {
        draw_mouse_speed_box(g, g.g_game.testcontrols_mousespeed);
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
            g.renderer.draw.viewwindowy + 4
        };
        draw_patch_direct(
            g,
            g.renderer.draw.viewwindowx + (g.renderer.draw.scaledviewwidth - 68) / 2,
            y,
            g.w_wad.patch("M_PAUSE"),
        );
    }
    draw_menu(g);
    net_update(g);
    if !wipe {
        finish_update(g);
        return;
    }
    wipe_end_screen(&mut g.overlay());
    let mut wipestart: i32 = get_time(&mut *g.host, &mut g.i_timer) - 1;
    loop {
        let mut tics: i32;
        let mut nowtime: i32;
        loop {
            nowtime = get_time(&mut *g.host, &mut g.i_timer);
            tics = nowtime - wipestart;
            i_sleep(&mut *g.host, 1);
            if tics > 0 {
                break;
            }
        }
        wipestart = nowtime;
        let done: bool =
            wipe_screen_wipe(&mut g.overlay(), WIPE_MELT, SCREENWIDTH, SCREENHEIGHT, tics);
        draw_menu(g);
        finish_update(g);
        if !(!done) {
            break;
        }
    }
}
pub fn bind_variables(m_controls: &mut crate::m_controls::ControlsState) {
    m_controls.key_multi_msgplayer[0_usize] = HUSTR_KEYGREEN;
    m_controls.key_multi_msgplayer[1_usize] = HUSTR_KEYINDIGO;
    m_controls.key_multi_msgplayer[2_usize] = HUSTR_KEYBROWN;
    m_controls.key_multi_msgplayer[3_usize] = HUSTR_KEYRED;
}
pub fn doomgeneric_tick(g: &mut GameState) {
    try_run_tics(g);
    update_sounds(g);
    if g.i_video.screenvisible {
        d_display(g);
    }
}
pub fn doom_loop(g: &mut GameState) {
    play_cues(g);
    if g.d_main.bfgedition
        && (g.demo.demorecording
            || g.requests.gameaction == GameAction::Playdemo
            || g.rules.netgame)
    {
        host_print!(
            g,
            " WARNING: You are playing using one of the Doom Classic\n IWAD files shipped with the Doom 3: BFG Edition. These are\n known to be incompatible with the regular IWAD files and\n may cause demos and network games to get out of sync.\n"
        );
    }
    if g.demo.demorecording {
        begin_recording(g);
    }
    g.d_main.main_loop_started = true;
    try_run_tics(g);
    set_window_title(&mut *g.host, g.doomstat.gamedescription);
    init_graphics(&mut g.overlay());
    execute_set_view_size(g);
    start_game_loop(g);
    if g.g_game.testcontrols {
        g.d_main.wipegamestate = g.g_game.gamestate;
    }
    doomgeneric_tick(g);
}
pub fn page_ticker(g: &mut GameState) {
    g.d_main.pagetic -= 1;
    if g.d_main.pagetic < 0 {
        advance_demo(&mut g.d_main);
    }
}
pub fn page_drawer(g: &mut Overlay) {
    v_draw_patch(g, 0, 0, g.w_wad.patch(g.d_main.pagename));
}
pub fn advance_demo(d_main: &mut StartState) {
    d_main.advancedemo = true;
}
pub fn do_advance_demo(g: &mut GameState) {
    g.world.roster.players[g.rules.consoleplayer].playerstate = PlayerState::Live;
    g.d_main.advancedemo = false;
    g.g_game.usergame = false;
    g.g_game.paused = false;
    g.requests.gameaction = GameAction::Nothing;
    if g.doomstat.gameversion == GameVersion::Ultimate
        || g.doomstat.gameversion == GameVersion::Final
    {
        g.d_main.demosequence = (g.d_main.demosequence + 1) % 7;
    } else {
        g.d_main.demosequence = (g.d_main.demosequence + 1) % 6;
    }
    match g.d_main.demosequence {
        0 => {
            if g.doomstat.gamemode == GameMode::Commercial {
                g.d_main.pagetic = TICRATE * 11;
            } else {
                g.d_main.pagetic = 170;
            }
            g.g_game.gamestate = GameStateKind::Demoscreen;
            g.d_main.pagename = "TITLEPIC";
            if g.doomstat.gamemode == GameMode::Commercial {
                g.cues.music(Music::Dm2ttl, false);
            } else {
                g.cues.music(Music::Intro, false);
            }
        }
        1 => {
            defered_play_demo(&mut g.demo, &mut g.requests, "demo1");
        }
        2 => {
            g.d_main.pagetic = 200;
            g.g_game.gamestate = GameStateKind::Demoscreen;
            g.d_main.pagename = "CREDIT";
        }
        3 => {
            defered_play_demo(&mut g.demo, &mut g.requests, "demo2");
        }
        4 => {
            g.g_game.gamestate = GameStateKind::Demoscreen;
            if g.doomstat.gamemode == GameMode::Commercial {
                g.d_main.pagetic = TICRATE * 11;
                g.d_main.pagename = "TITLEPIC";
                g.cues.music(Music::Dm2ttl, false);
            } else {
                g.d_main.pagetic = 200;
                if g.doomstat.gamemode == GameMode::Retail {
                    g.d_main.pagename = "CREDIT";
                } else {
                    g.d_main.pagename = "HELP2";
                }
            }
        }
        5 => {
            defered_play_demo(&mut g.demo, &mut g.requests, "demo3");
        }
        6 => {
            defered_play_demo(&mut g.demo, &mut g.requests, "demo4");
        }
        _ => {}
    }
    if g.d_main.bfgedition
        && g.d_main.pagename.eq_ignore_ascii_case("TITLEPIC")
        && g.w_wad.check_num_for_name("titlepic").is_none()
    {
        g.d_main.pagename = "INTERPIC";
    }
}
pub fn start_title(g: &mut GameState) {
    g.requests.gameaction = GameAction::Nothing;
    g.d_main.demosequence = -1;
    advance_demo(&mut g.d_main);
}
/// Works out which game the IWAD is for, and which edition of it.
fn identify_version(g: &mut GameState) -> Result<(), DoomError> {
    let mission = identify_iwad_by_name(&g.config.iwad.name)
        .or_else(|| identify_iwad_by_maps(&g.w_wad))
        .ok_or(DoomError::UnknownIwad)?;
    let has = |map| g.w_wad.check_num_for_name(map).is_some();
    g.doomstat.gamemission = mission;
    if mission.base() != GameMission::Doom {
        g.doomstat.gamemode = GameMode::Commercial;
        if let Some(pack) = g.config.pack {
            g.doomstat.gamemission = pack;
        }
    } else if has("E4M1") {
        g.doomstat.gamemode = GameMode::Retail;
    } else if has("E3M1") {
        g.doomstat.gamemode = GameMode::Registered;
    } else {
        g.doomstat.gamemode = GameMode::Shareware;
    }
    Ok(())
}
pub fn set_game_description(w_wad: &Wad, doomstat: &mut crate::doomstat::DoomstatState) {
    let is_freedoom = w_wad.check_num_for_name("FREEDOOM").is_some();
    let is_freedm = w_wad.check_num_for_name("FREEDM").is_some();
    doomstat.gamedescription = "Unknown";
    // Chex Quest plays as Doom, Hacx as Doom II.
    let mission = doomstat.gamemission.base();
    if mission == GameMission::Doom {
        if is_freedoom {
            doomstat.gamedescription = "Freedoom: Phase 1";
        } else if doomstat.gamemode == GameMode::Retail {
            doomstat.gamedescription = "The Ultimate DOOM";
        } else if doomstat.gamemode == GameMode::Registered {
            doomstat.gamedescription = "DOOM Registered";
        } else if doomstat.gamemode == GameMode::Shareware {
            doomstat.gamedescription = "DOOM Shareware";
        }
    } else if is_freedoom {
        doomstat.gamedescription = if is_freedm {
            "FreeDM"
        } else {
            "Freedoom: Phase 2"
        };
    } else if mission == GameMission::Doom2 {
        doomstat.gamedescription = "DOOM 2: Hell on Earth";
    } else if mission == GameMission::PackPlut {
        doomstat.gamedescription = "DOOM 2: Plutonia Experiment";
    } else if mission == GameMission::PackTnt {
        doomstat.gamedescription = "DOOM 2: TNT - Evilution";
    }
}
fn add_file(g: &mut GameState, file: &WadFile) -> Result<(), DoomError> {
    host_println!(g, " adding {}", file.name);
    g.w_wad.add(&file.name, &file.data)
}
static GAME_VERSIONS: [(&str, &str, GameVersion); 10] = [
    ("Doom 1.666", "1.666", GameVersion::Doom1_666),
    ("Doom 1.7/1.7a", "1.7", GameVersion::Doom1_7),
    ("Doom 1.8", "1.8", GameVersion::Doom1_8),
    ("Doom 1.9", "1.9", GameVersion::Doom1_9),
    ("Hacx", "hacx", GameVersion::Hacx),
    ("Ultimate Doom", "ultimate", GameVersion::Ultimate),
    ("Final Doom", "final", GameVersion::Final),
    ("Final Doom (alt)", "final2", GameVersion::Final2),
    ("Chex Quest", "chex", GameVersion::Chex),
    ("", "", GameVersion::Doom1_2),
];
fn init_game_version(
    config: &mut crate::config::Config,
    doomstat: &mut crate::doomstat::DoomstatState,
) {
    if let Some(version) = config.gameversion {
        doomstat.gameversion = version;
    } else if doomstat.gamemission == GameMission::PackChex {
        doomstat.gameversion = GameVersion::Chex;
    } else if doomstat.gamemission == GameMission::PackHacx {
        doomstat.gameversion = GameVersion::Hacx;
    } else if doomstat.gamemode == GameMode::Shareware || doomstat.gamemode == GameMode::Registered
    {
        doomstat.gameversion = GameVersion::Doom1_9;
    } else if doomstat.gamemode == GameMode::Retail {
        doomstat.gameversion = GameVersion::Ultimate;
    } else if doomstat.gamemode == GameMode::Commercial {
        if doomstat.gamemission == GameMission::Doom2 {
            doomstat.gameversion = GameVersion::Doom1_9;
        } else {
            doomstat.gameversion = GameVersion::Final;
        }
    }
    if doomstat.gameversion < GameVersion::Ultimate && doomstat.gamemode == GameMode::Retail {
        doomstat.gamemode = GameMode::Registered;
    }
    if doomstat.gameversion < GameVersion::Final
        && doomstat.gamemode == GameMode::Commercial
        && (doomstat.gamemission == GameMission::PackTnt
            || doomstat.gamemission == GameMission::PackPlut)
    {
        doomstat.gamemission = GameMission::Doom2;
    }
}
pub fn print_game_version(g: &mut GameState) {
    for (description, _, version) in GAME_VERSIONS.iter().take(9) {
        if *version == g.doomstat.gameversion {
            host_println!(
                g,
                "Emulating the behavior of the '{}' executable.",
                description
            );
            break;
        }
    }
}
fn exit_check_demo_status(g: &mut GameState) {
    check_demo_status(g);
}
fn d_endoom(g: &mut GameState) {
    if SHOW_ENDOOM == 0
        || !g.d_main.main_loop_started
        || crate::i_video::SCREENSAVER_MODE
        || g.config.testcontrols
    {
        return;
    }
    g.host.quit()
}
/// Loads the IWAD and the extra WADs from `g.config` and works out the game mode and version.
fn load_wads(g: &mut GameState) -> Result<(), DoomError> {
    g.d_main.iwadfile = g.config.iwad.name.clone();
    host_println!(g, "W_Init: Init WADfiles.");
    add_file(g, &g.config.iwad.clone())?;
    check_correct_iwad(&g.w_wad)?;
    identify_version(g)?;
    init_game_version(&mut g.config, &mut g.doomstat);
    if g.w_wad.check_num_for_name("dmenupic").is_some() {
        host_println!(g, "BFG Edition: Using workarounds as needed.");
        g.d_main.bfgedition = true;
    }
    g.doomstat.modifiedgame = !g.config.pwads.is_empty();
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
/// Checks that this IWAD may be used with other WADs.
fn check_modified_game(wad: &Wad, mode: GameMode) -> Result<(), DoomError> {
    /// Lumps that the shareware game lacks.
    const REGISTERED_LUMPS: [&str; 22] = [
        "e2m1", "e2m2", "e2m3", "e2m4", "e2m5", "e2m6", "e2m7", "e2m8", "e2m9", "e3m1", "e3m3",
        "e3m4", "e3m5", "e3m6", "e3m7", "e3m8", "e3m9", "dphoof", "bfgga0", "heada1", "cybra1",
        "spida1d1",
    ];
    match mode {
        GameMode::Shareware => Err(DoomError::SharewareWithFiles),
        GameMode::Registered
            if REGISTERED_LUMPS
                .iter()
                .any(|lump| wad.check_num_for_name(lump).is_none()) =>
        {
            Err(DoomError::NotRegistered)
        }
        _ => Ok(()),
    }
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
        if g.doomstat.gamemode == GameMode::Commercial {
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
    at_exit(&mut g.i_system, d_endoom, false);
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
        g.input.forwardmove[0_usize] = g.input.forwardmove[0_usize] * scale / 100;
        g.input.forwardmove[1_usize] = g.input.forwardmove[1_usize] * scale / 100;
        g.input.sidemove[0_usize] = g.input.sidemove[0_usize] * scale / 100;
        g.input.sidemove[1_usize] = g.input.sidemove[1_usize] * scale / 100;
    }
    host_println!(g, "V_Init: allocate screens.");
    bind_variables(&mut g.m_controls);
    at_exit(&mut g.i_system, exit_check_demo_status, true);
    load_wads(g)?;
    let demolumpname = load_demo(g)?;
    set_game_description(&g.w_wad, &mut g.doomstat);
    g.d_main.savegamedir = String::from("./.savegame/");
    g.host.create_dir("./.savegame/");
    host_println!(g, "Using {} for savegames", g.d_main.savegamedir);
    if g.doomstat.modifiedgame {
        check_modified_game(&g.w_wad, g.doomstat.gamemode)?;
    }
    if g.w_wad.check_num_for_name("SS_START").is_some()
        || g.w_wad.check_num_for_name("FF_END").is_some()
    {
        print_divider(g);
        host_print!(
            g,
            " WARNING: The loaded WAD file contains modified sprites or\n floor textures. You may want to use the '-merge' command\n line option instead of '-file'.\n"
        );
    }
    print_startup_banner(g, g.doomstat.gamedescription);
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
    print_game_version(g);
    host_println!(g, "HU_Init: Setting up heads up display.");
    g.ui.font = Font::load(&g.w_wad);
    host_println!(g, "ST_Init: Init status bar.");
    g.ui.status_bar.load(&g.w_wad, g.rules.consoleplayer);
    if g.doomstat.gamemode == GameMode::Commercial && g.w_wad.check_num_for_name("map01").is_none()
    {
        g.d_main.storedemo = true;
    }
    if let Some(name) = g.config.record.clone() {
        record_demo(&mut g.g_game, &mut g.demo, &name);
        g.d_main.autostart = true;
    }
    if let Some(demo) = g.config.demo.clone() {
        if demo.timedemo {
            time_demo(
                &mut g.demo,
                &mut g.config,
                &mut g.d_loop,
                &mut g.requests,
                &demolumpname,
            );
        } else {
            g.demo.singledemo = true;
            defered_play_demo(&mut g.demo, &mut g.requests, &demolumpname);
        }
        return Ok(());
    }
    if let Some(slot) = g.d_main.startloadgame.and_then(|n| usize::try_from(n).ok()) {
        let savefile = save_game_file(&g.d_main, slot);
        g_load_game(&mut g.g_game, &mut g.requests, &savefile);
    }
    if g.requests.gameaction != GameAction::Loadgame {
        if g.d_main.autostart || g.rules.netgame {
            init_new(
                g,
                g.d_main.startskill,
                g.d_main.startepisode,
                g.d_main.startmap,
            );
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
    pub iwadfile: String,
    pub devparm: bool,
    pub startskill: Skill,
    pub startepisode: usize,
    pub startmap: usize,
    pub autostart: bool,
    pub startloadgame: Option<i32>,
    pub advancedemo: bool,
    pub storedemo: bool,
    pub bfgedition: bool,
    pub main_loop_started: bool,

    pub wipegamestate: GameStateKind,
    pub demosequence: i32,
    pub pagetic: i32,
    pub pagename: &'static str,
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
            iwadfile: String::new(),
            devparm: false,
            startskill: Skill::Baby,
            startepisode: 0,
            startmap: 0,
            autostart: false,
            startloadgame: Some(0),
            advancedemo: false,
            storedemo: false,
            bfgedition: false,
            main_loop_started: false,

            wipegamestate: GameStateKind::Demoscreen,
            demosequence: 0,
            pagetic: 0,
            pagename: "",
        }
    }
}

pub const SHOW_ENDOOM: i32 = 1;

pub const WIPE_MELT: i32 = 1;
pub const PACKAGE_STRING: &str = "Doom Generic 0.1";
pub const D_DEVSTR: &str = "Development mode ON.\n";
pub const HUSTR_KEYGREEN: u8 = b'g';
pub const HUSTR_KEYINDIGO: u8 = b'i';
pub const HUSTR_KEYBROWN: u8 = b'b';
pub const HUSTR_KEYRED: u8 = b'r';
