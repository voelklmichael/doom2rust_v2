//! Game startup, command line / WAD setup and the main display/loop driver (C: d_main.c).
use crate::am_map::am_drawer;
use crate::d_event::pop_event;
use crate::d_iwad::identify_iwad_by_name;
use crate::d_loop::{net_update, start_game_loop, try_run_tics};
use crate::d_net::{check_net_game, connect_net_game};
use crate::f_finale::f_drawer;
use crate::f_wipe::{wipe_end_screen, wipe_screen_wipe, wipe_start_screen};
use crate::g_game::{
    begin_recording, check_demo_status, defered_play_demo, g_load_game, g_responder, init_new,
    record_demo, time_demo,
};
use crate::hu_stuff::{hu_drawer, hu_erase, hu_init};
use crate::i_joystick::init_joystick;
use crate::i_sound::init_music;
use crate::i_system::{at_exit, i_error, print_banner, print_divider, print_startup_banner};
use crate::i_timer::{get_time, i_sleep, init_timer};
use crate::i_video::{
    check_is_screensaver, enable_loading_disk, finish_update, graphics_check_command_line,
    init_graphics, set_palette_bytes, set_window_title, start_frame, update_no_blit,
};
use crate::m_menu::{m_drawer, m_init, m_responder};
use crate::prelude::*;
use crate::sim::AsSim;
use crate::types::*;
use crate::w_wad::w_patch;

use crate::game::GameState;
use crate::p_setup::p_init;
use crate::r_draw::{draw_view_border, fill_back_screen};
use crate::r_main::{execute_set_view_size, r_init, render_player_view};
use crate::s_sound::{s_init, start_music, update_sounds};
use crate::savegame::save_game_file;
use crate::st_stuff::{st_drawer, st_init};
use crate::v_video::{
    draw_mouse_speed_box, draw_patch_direct, restore_buffer, v_draw_patch, v_init,
};
use crate::w_wad::{
    check_correct_iwad, check_num_for_name, generate_hash_table, lump_vec_name, w_add_file,
};
use crate::wi_stuff::wi_drawer;
pub fn process_events(g: &mut GameState) {
    if g.d_main.storedemo {
        return;
    }
    while let Some(ev) = pop_event(g) {
        if m_responder(g, &ev) {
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
    if g.g_game.gamestate == GameStateKind::Level && g.d_loop.gametic != 0 {
        hu_erase(g);
    }
    match g.g_game.gamestate {
        GameStateKind::Level => {
            if g.d_loop.gametic != 0 {
                if g.ui.automap.automapactive {
                    am_drawer(g);
                }
                if wipe || g.renderer.draw.viewheight != 200 && g.d_main.fullscreen {
                    redrawsbar = true;
                }
                if g.d_main.inhelpscreensstate && !g.ui.menu.inhelpscreens {
                    redrawsbar = true;
                }
                {
                    let fullscreen = g.renderer.draw.viewheight == 200;
                    st_drawer(&mut g.overlay(), fullscreen, redrawsbar);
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
            page_drawer(g);
        }
        _ => {}
    }
    update_no_blit();
    if g.g_game.gamestate == GameStateKind::Level
        && !g.ui.automap.automapactive
        && g.d_loop.gametic != 0
    {
        render_player_view(g, g.g_game.displayplayer);
    }
    if g.g_game.gamestate == GameStateKind::Level && g.d_loop.gametic != 0 {
        hu_drawer(&mut g.overlay());
    }
    if g.g_game.gamestate != g.d_main.oldgamestate && g.g_game.gamestate != GameStateKind::Level {
        set_palette_bytes(&mut g.i_video, &(lump_vec_name(&g.w_wad, "PLAYPAL")));
    }
    if g.g_game.gamestate == GameStateKind::Level && g.d_main.oldgamestate != GameStateKind::Level {
        g.d_main.viewactivestate = false;
        fill_back_screen(g);
    }
    if g.g_game.gamestate == GameStateKind::Level
        && !g.ui.automap.automapactive
        && g.renderer.draw.scaledviewwidth != 320
    {
        if g.ui.menu.menuactive || g.d_main.menuactivestate || !g.d_main.viewactivestate {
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
    g.d_main.menuactivestate = g.ui.menu.menuactive;
    g.d_main.viewactivestate = g.g_game.viewactive;
    g.d_main.inhelpscreensstate = g.ui.menu.inhelpscreens;
    g.d_main.wipegamestate = g.g_game.gamestate;
    g.d_main.oldgamestate = g.d_main.wipegamestate;
    if g.g_game.paused {
        let y: i32 = if g.ui.automap.automapactive {
            4
        } else {
            g.renderer.draw.viewwindowy + 4
        };
        draw_patch_direct(
            g,
            g.renderer.draw.viewwindowx + (g.renderer.draw.scaledviewwidth - 68) / 2,
            y,
            w_patch(&g.w_wad, "M_PAUSE"),
        );
    }
    m_drawer(g);
    net_update(g);
    if !wipe {
        finish_update(g);
        return;
    }
    wipe_end_screen(&mut g.overlay(), 0, 0, SCREENWIDTH, SCREENHEIGHT);
    let mut wipestart: i32 = get_time(g) - 1;
    loop {
        let mut tics: i32;
        let mut nowtime: i32;
        loop {
            nowtime = get_time(g);
            tics = nowtime - wipestart;
            i_sleep(g, 1);
            if tics > 0 {
                break;
            }
        }
        wipestart = nowtime;
        let done: bool =
            (wipe_screen_wipe(&mut g.overlay(), WIPE_MELT, SCREENWIDTH, SCREENHEIGHT, tics)) != 0;
        update_no_blit();
        m_drawer(g);
        finish_update(g);
        if !(!done) {
            break;
        }
    }
}
pub fn bind_variables(g: &mut GameState) {
    g.m_controls.key_multi_msgplayer[0_usize] = HUSTR_KEYGREEN;
    g.m_controls.key_multi_msgplayer[1_usize] = HUSTR_KEYINDIGO;
    g.m_controls.key_multi_msgplayer[2_usize] = HUSTR_KEYBROWN;
    g.m_controls.key_multi_msgplayer[3_usize] = HUSTR_KEYRED;
}
pub fn doomgeneric_tick(g: &mut GameState) {
    start_frame();
    try_run_tics(g);
    update_sounds(g, g.world.roster.players[g.rules.consoleplayer].mo);
    if g.i_video.screenvisible {
        d_display(g);
    }
}
pub fn doom_loop(g: &mut GameState) {
    if g.d_main.bfgedition
        && (g.demo.demorecording
            || g.requests.gameaction == GameAction::Playdemo
            || g.rules.netgame)
    {
        host_print!(g, " WARNING: You are playing using one of the Doom Classic\n IWAD files shipped with the Doom 3: BFG Edition. These are\n known to be incompatible with the regular IWAD files and\n may cause demos and network games to get out of sync.\n");
    }
    if g.demo.demorecording {
        begin_recording(g);
    }
    g.d_main.main_loop_started = true;
    try_run_tics(g);
    set_window_title(g, g.doomstat.gamedescription);
    graphics_check_command_line();
    init_graphics(g);
    enable_loading_disk();
    restore_buffer(g);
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
        advance_demo(g);
    }
}
pub fn page_drawer(g: &mut GameState) {
    v_draw_patch(g, 0, 0, w_patch(&g.w_wad, g.d_main.pagename));
}
pub fn advance_demo(g: &mut GameState) {
    g.d_main.advancedemo = true;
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
                start_music(g, MUS_DM2TTL);
            } else {
                start_music(g, MUS_INTRO);
            }
        }
        1 => {
            defered_play_demo(g, "demo1");
        }
        2 => {
            g.d_main.pagetic = 200;
            g.g_game.gamestate = GameStateKind::Demoscreen;
            g.d_main.pagename = "CREDIT";
        }
        3 => {
            defered_play_demo(g, "demo2");
        }
        4 => {
            g.g_game.gamestate = GameStateKind::Demoscreen;
            if g.doomstat.gamemode == GameMode::Commercial {
                g.d_main.pagetic = TICRATE * 11;
                g.d_main.pagename = "TITLEPIC";
                start_music(g, MUS_DM2TTL);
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
            defered_play_demo(g, "demo3");
        }
        6 => {
            defered_play_demo(g, "demo4");
        }
        _ => {}
    }
    if g.d_main.bfgedition
        && g.d_main.pagename.eq_ignore_ascii_case("TITLEPIC")
        && check_num_for_name(&g.w_wad, "titlepic").is_none()
    {
        g.d_main.pagename = "INTERPIC";
    }
}
pub fn start_title(g: &mut GameState) {
    g.requests.gameaction = GameAction::Nothing;
    g.d_main.demosequence = -1;
    advance_demo(g);
}
pub fn identify_version(g: &mut GameState) {
    if g.doomstat.gamemission == GameMission::None_ {
        let mut i: u32 = 0_u32;
        while i < g.w_wad.numlumps {
            if crate::w_wad::lumpname_matches(&g.w_wad.lumps[i as usize].name, b"MAP01") {
                g.doomstat.gamemission = GameMission::Doom2;
                break;
            } else if crate::w_wad::lumpname_matches(&g.w_wad.lumps[i as usize].name, b"E1M1") {
                g.doomstat.gamemission = GameMission::Doom;
                break;
            } else {
                i = i.wrapping_add(1);
            }
        }
        if g.doomstat.gamemission == GameMission::None_ {
            i_error(g, "Unknown or invalid IWAD file.");
        }
    }
    if (if g.doomstat.gamemission == GameMission::PackChex {
        GameMission::Doom
    } else if g.doomstat.gamemission == GameMission::PackHacx {
        GameMission::Doom2
    } else {
        g.doomstat.gamemission
    }) == GameMission::Doom
    {
        if check_num_for_name(&g.w_wad, "E4M1").is_some() {
            g.doomstat.gamemode = GameMode::Retail;
        } else if check_num_for_name(&g.w_wad, "E3M1").is_some() {
            g.doomstat.gamemode = GameMode::Registered;
        } else {
            g.doomstat.gamemode = GameMode::Shareware;
        }
    } else {
        g.doomstat.gamemode = GameMode::Commercial;
        if let Some(pack) = g.config.pack {
            g.doomstat.gamemission = pack;
        }
    };
}
pub fn set_game_description(g: &mut GameState) {
    let is_freedoom = check_num_for_name(&g.w_wad, "FREEDOOM").is_some();
    let is_freedm = check_num_for_name(&g.w_wad, "FREEDM").is_some();
    g.doomstat.gamedescription = "Unknown";
    // Chex Quest plays as Doom, Hacx as Doom II.
    let mission = if g.doomstat.gamemission == GameMission::PackChex {
        GameMission::Doom
    } else if g.doomstat.gamemission == GameMission::PackHacx {
        GameMission::Doom2
    } else {
        g.doomstat.gamemission
    };
    if mission == GameMission::Doom {
        if is_freedoom {
            g.doomstat.gamedescription = "Freedoom: Phase 1";
        } else if g.doomstat.gamemode == GameMode::Retail {
            g.doomstat.gamedescription = "The Ultimate DOOM";
        } else if g.doomstat.gamemode == GameMode::Registered {
            g.doomstat.gamedescription = "DOOM Registered";
        } else if g.doomstat.gamemode == GameMode::Shareware {
            g.doomstat.gamedescription = "DOOM Shareware";
        }
    } else if is_freedoom {
        g.doomstat.gamedescription = if is_freedm {
            "FreeDM"
        } else {
            "Freedoom: Phase 2"
        };
    } else if mission == GameMission::Doom2 {
        g.doomstat.gamedescription = "DOOM 2: Hell on Earth";
    } else if mission == GameMission::PackPlut {
        g.doomstat.gamedescription = "DOOM 2: Plutonia Experiment";
    } else if mission == GameMission::PackTnt {
        g.doomstat.gamedescription = "DOOM 2: TNT - Evilution";
    }
}
fn add_file(g: &mut GameState, wad: crate::config::WadFile) {
    host_println!(g, " adding {}", wad.name);
    w_add_file(g, &wad.name, &wad.data);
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
fn init_game_version(g: &mut GameState) {
    if let Some(version) = g.config.gameversion {
        g.doomstat.gameversion = version;
    } else if g.doomstat.gamemission == GameMission::PackChex {
        g.doomstat.gameversion = GameVersion::Chex;
    } else if g.doomstat.gamemission == GameMission::PackHacx {
        g.doomstat.gameversion = GameVersion::Hacx;
    } else if g.doomstat.gamemode == GameMode::Shareware
        || g.doomstat.gamemode == GameMode::Registered
    {
        g.doomstat.gameversion = GameVersion::Doom1_9;
    } else if g.doomstat.gamemode == GameMode::Retail {
        g.doomstat.gameversion = GameVersion::Ultimate;
    } else if g.doomstat.gamemode == GameMode::Commercial {
        if g.doomstat.gamemission == GameMission::Doom2 {
            g.doomstat.gameversion = GameVersion::Doom1_9;
        } else {
            g.doomstat.gameversion = GameVersion::Final;
        }
    }
    if g.doomstat.gameversion < GameVersion::Ultimate && g.doomstat.gamemode == GameMode::Retail {
        g.doomstat.gamemode = GameMode::Registered;
    }
    if g.doomstat.gameversion < GameVersion::Final
        && g.doomstat.gamemode == GameMode::Commercial
        && (g.doomstat.gamemission == GameMission::PackTnt
            || g.doomstat.gamemission == GameMission::PackPlut)
    {
        g.doomstat.gamemission = GameMission::Doom2;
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
fn load_wads(g: &mut GameState) {
    g.doomstat.gamemission = identify_iwad_by_name(&g.config.iwad.name);
    g.d_main.iwadfile = g.config.iwad.name.clone();
    g.doomstat.modifiedgame = false;
    host_println!(g, "W_Init: Init WADfiles.");
    add_file(g, g.config.iwad.clone());
    check_correct_iwad(g, GameMission::Doom);
    identify_version(g);
    init_game_version(g);
    if check_num_for_name(&g.w_wad, "dmenupic").is_some() {
        host_println!(g, "BFG Edition: Using workarounds as needed.");
        g.d_main.bfgedition = true;
    }
    g.doomstat.modifiedgame = !g.config.pwads.is_empty();
    for wad in g.config.pwads.clone() {
        add_file(g, wad);
    }
}
/// Adds the demo file, if any, and returns the name of its lump.
fn load_demo(g: &mut GameState) -> String {
    let Some(demo) = g.config.demo.clone() else {
        return String::new();
    };
    host_println!(g, "Playing demo {}.", demo.file.name);
    add_file(g, demo.file);
    let l = g.w_wad.lumps.last().expect("lump just added");
    crate::cstr::name8(&l.name).chars().take(8).collect()
}
/// Checks that a modified game is allowed with this IWAD.
fn check_modified_game(g: &mut GameState) {
    let name: [&str; 23] = [
        "e2m1", "e2m2", "e2m3", "e2m4", "e2m5", "e2m6", "e2m7", "e2m8", "e2m9", "e3m1", "e3m3",
        "e3m3", "e3m4", "e3m5", "e3m6", "e3m7", "e3m8", "e3m9", "dphoof", "bfgga0", "heada1",
        "cybra1", "spida1d1",
    ];
    if g.doomstat.gamemode == GameMode::Shareware {
        i_error(
            g,
            "\nYou cannot -file with the shareware version. Register!",
        );
    }
    if g.doomstat.gamemode == GameMode::Registered {
        for n in name {
            if check_num_for_name(&g.w_wad, n).is_none() {
                i_error(g, "\nThis is not the registered version.");
            }
        }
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
    at_exit(g, d_endoom, false);
    print_banner(g, PACKAGE_STRING);
    host_println!(g, "Z_Init: Init zone memory allocation daemon. ");
    g.d_main.nomonsters = g.config.nomonsters;
    g.d_main.respawnparm = g.config.respawn;
    g.d_main.fastparm = g.config.fast;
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
    v_init();
    bind_variables(g);
    at_exit(g, exit_check_demo_status, true);
    load_wads(g);
    let demolumpname = load_demo(g);
    generate_hash_table(g);
    set_game_description(g);
    g.d_main.savegamedir = String::from("./.savegame/");
    g.host.create_dir("./.savegame/");
    host_println!(g, "Using {} for savegames", g.d_main.savegamedir);
    if g.doomstat.modifiedgame {
        check_modified_game(g);
    }
    if check_num_for_name(&g.w_wad, "SS_START").is_some()
        || check_num_for_name(&g.w_wad, "FF_END").is_some()
    {
        print_divider(g);
        host_print!(g, " WARNING: The loaded WAD file contains modified sprites or\n floor textures. You may want to use the '-merge' command\n line option instead of '-file'.\n");
    }
    print_startup_banner(g, g.doomstat.gamedescription);
    if check_num_for_name(&g.w_wad, "FREEDOOM").is_some()
        && check_num_for_name(&g.w_wad, "FREEDM").is_none()
    {
        host_print!(g, " WARNING: You are playing using one of the Freedoom IWAD\n files, which might not work in this port. See this page\n for more information on how to play using Freedoom:\n http://www.chocolate-doom.org/wiki/index.php/Freedoom\n");
        print_divider(g);
    }
    host_println!(g, "I_Init: Setting up machine state.");
    check_is_screensaver();
    init_timer();
    init_joystick();
    init_music(g);
    connect_net_game(g);
    apply_start_options(g);
    host_println!(g, "M_Init: Init miscellaneous info.");
    m_init(g);
    host_print!(g, "R_Init: Init DOOM refresh daemon - ");
    r_init(g);
    host_print!(g, "\nP_Init: Init Playloop state.\n");
    p_init(g);
    host_println!(g, "S_Init: Setting up sound.");
    s_init(g, g.s_sound.sfx_volume * 8, g.s_sound.music_volume * 8);
    host_println!(g, "D_CheckNetGame: Checking network game status.");
    check_net_game(g);
    print_game_version(g);
    host_println!(g, "HU_Init: Setting up heads up display.");
    hu_init(&mut g.overlay());
    host_println!(g, "ST_Init: Init status bar.");
    st_init(&mut g.overlay());
    if g.doomstat.gamemode == GameMode::Commercial
        && check_num_for_name(&g.w_wad, "map01").is_none()
    {
        g.d_main.storedemo = true;
    }
    if let Some(name) = g.config.record.clone() {
        record_demo(g, &name);
        g.d_main.autostart = true;
    }
    if let Some(demo) = g.config.demo.clone() {
        if demo.timedemo {
            time_demo(g, &demolumpname);
        } else {
            g.demo.singledemo = true;
            defered_play_demo(g, &demolumpname);
        }
        doom_loop(g);
        return;
    }
    if let Some(slot) = g.d_main.startloadgame.and_then(|n| usize::try_from(n).ok()) {
        let savefile = save_game_file(&mut g.sim(), slot);
        g_load_game(g, &savefile);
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
    doom_loop(g);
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
    pub respawnparm: bool,
    pub fastparm: bool,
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
    pub nomonsters: bool,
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
            respawnparm: false,
            fastparm: false,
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
            nomonsters: false,
        }
    }
}

pub const SHOW_ENDOOM: i32 = 1;

pub const MUS_DM2TTL: usize = 66;
pub const WIPE_MELT: i32 = 1;
pub const PACKAGE_STRING: &str = "Doom Generic 0.1";
pub const D_DEVSTR: &str = "Development mode ON.\n";
pub const HUSTR_KEYGREEN: u8 = b'g';
pub const HUSTR_KEYINDIGO: u8 = b'i';
pub const HUSTR_KEYBROWN: u8 = b'b';
pub const HUSTR_KEYRED: u8 = b'r';
