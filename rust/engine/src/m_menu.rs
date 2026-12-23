//! Main menu, load/save menus, options and message dialogs (C: m_menu.c).
use crate::d_main::start_title;
use crate::g_game::{defered_init_new, g_load_game, g_save_game, g_screen_shot};
use crate::i_system::{i_error, i_quit};
use crate::i_timer::get_time;
use crate::i_video::set_palette_bytes;
use crate::prelude::*;
use crate::sim::AsSim;
use crate::types::*;
use crate::w_wad::{patch_height, patch_width, w_patch};

use crate::game::GameState;
use crate::r_main::set_view_size;
use crate::s_sound::{s_set_music_volume, set_sfx_volume, start_sound_no_origin};
use crate::savegame::{self, save_game_file};
use crate::v_video::draw_patch_direct;
use crate::w_wad::lump_vec_name;
pub const MENU_MAIN: usize = 0;
pub const MENU_EPI: usize = 1;
pub const MENU_NEW: usize = 2;
pub const MENU_OPTIONS: usize = 3;
pub const MENU_READ1: usize = 4;
pub const MENU_READ2: usize = 5;
pub const MENU_SOUND: usize = 6;
pub const MENU_LOAD: usize = 7;
pub const MENU_SAVE: usize = 8;
fn main_menu() -> [Menuitem; 6] {
    [
        Menuitem {
            kind: ItemKind::Button,
            name: *b"M_NGAME\0\0\0",
            routine: Some(new_game),
            alpha_key: b'n',
        },
        Menuitem {
            kind: ItemKind::Button,
            name: *b"M_OPTION\0\0",
            routine: Some(m_options),
            alpha_key: b'o',
        },
        Menuitem {
            kind: ItemKind::Button,
            name: *b"M_LOADG\0\0\0",
            routine: Some(m_load_game),
            alpha_key: b'l',
        },
        Menuitem {
            kind: ItemKind::Button,
            name: *b"M_SAVEG\0\0\0",
            routine: Some(m_save_game),
            alpha_key: b's',
        },
        Menuitem {
            kind: ItemKind::Button,
            name: *b"M_RDTHIS\0\0",
            routine: Some(read_this),
            alpha_key: b'r',
        },
        Menuitem {
            kind: ItemKind::Button,
            name: *b"M_QUITG\0\0\0",
            routine: Some(quit_doom),
            alpha_key: b'q',
        },
    ]
}
fn main_def() -> Menu {
    Menu {
        numitems: MAIN_END,
        prev_menu: None,
        items: main_menu().to_vec(),
        routine: Some(draw_main_menu),
        x: 97,
        y: 64,
        last_on: 0,
    }
}
fn episode_menu() -> [Menuitem; 4] {
    [
        Menuitem {
            kind: ItemKind::Button,
            name: *b"M_EPI1\0\0\0\0",
            routine: Some(m_episode),
            alpha_key: b'k',
        },
        Menuitem {
            kind: ItemKind::Button,
            name: *b"M_EPI2\0\0\0\0",
            routine: Some(m_episode),
            alpha_key: b't',
        },
        Menuitem {
            kind: ItemKind::Button,
            name: *b"M_EPI3\0\0\0\0",
            routine: Some(m_episode),
            alpha_key: b'i',
        },
        Menuitem {
            kind: ItemKind::Button,
            name: *b"M_EPI4\0\0\0\0",
            routine: Some(m_episode),
            alpha_key: b't',
        },
    ]
}
fn epi_def() -> Menu {
    Menu {
        numitems: EP_END,
        prev_menu: Some(MENU_MAIN),
        items: episode_menu().to_vec(),
        routine: Some(draw_episode),
        x: 48,
        y: 63,
        last_on: EP1,
    }
}
fn new_game_menu() -> [Menuitem; 5] {
    [
        Menuitem {
            kind: ItemKind::Button,
            name: *b"M_JKILL\0\0\0",
            routine: Some(choose_skill),
            alpha_key: b'i',
        },
        Menuitem {
            kind: ItemKind::Button,
            name: *b"M_ROUGH\0\0\0",
            routine: Some(choose_skill),
            alpha_key: b'h',
        },
        Menuitem {
            kind: ItemKind::Button,
            name: *b"M_HURT\0\0\0\0",
            routine: Some(choose_skill),
            alpha_key: b'h',
        },
        Menuitem {
            kind: ItemKind::Button,
            name: *b"M_ULTRA\0\0\0",
            routine: Some(choose_skill),
            alpha_key: b'u',
        },
        Menuitem {
            kind: ItemKind::Button,
            name: *b"M_NMARE\0\0\0",
            routine: Some(choose_skill),
            alpha_key: b'n',
        },
    ]
}
fn new_def() -> Menu {
    Menu {
        numitems: NEWG_END,
        prev_menu: Some(MENU_EPI),
        items: new_game_menu().to_vec(),
        routine: Some(draw_new_game),
        x: 48,
        y: 63,
        last_on: HURTME,
    }
}
fn options_menu() -> [Menuitem; 8] {
    [
        Menuitem {
            kind: ItemKind::Button,
            name: *b"M_ENDGAM\0\0",
            routine: Some(end_game),
            alpha_key: b'e',
        },
        Menuitem {
            kind: ItemKind::Button,
            name: *b"M_MESSG\0\0\0",
            routine: Some(change_messages),
            alpha_key: b'm',
        },
        Menuitem {
            kind: ItemKind::Button,
            name: *b"M_DETAIL\0\0",
            routine: Some(change_detail),
            alpha_key: b'g',
        },
        Menuitem {
            kind: ItemKind::Slider,
            name: *b"M_SCRNSZ\0\0",
            routine: Some(size_display),
            alpha_key: b's',
        },
        Menuitem {
            kind: ItemKind::Spacer,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: None,
            alpha_key: b'\0',
        },
        Menuitem {
            kind: ItemKind::Slider,
            name: *b"M_MSENS\0\0\0",
            routine: Some(change_sensitivity),
            alpha_key: b'm',
        },
        Menuitem {
            kind: ItemKind::Spacer,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: None,
            alpha_key: b'\0',
        },
        Menuitem {
            kind: ItemKind::Button,
            name: *b"M_SVOL\0\0\0\0",
            routine: Some(m_sound),
            alpha_key: b's',
        },
    ]
}
fn options_def() -> Menu {
    Menu {
        numitems: OPT_END,
        prev_menu: Some(MENU_MAIN),
        items: options_menu().to_vec(),
        routine: Some(draw_options),
        x: 60,
        y: 37,
        last_on: 0,
    }
}
fn read_menu1() -> [Menuitem; 1] {
    [Menuitem {
        kind: ItemKind::Button,
        name: *b"\0\0\0\0\0\0\0\0\0\0",
        routine: Some(read_this2),
        alpha_key: 0,
    }]
}
fn read_def1() -> Menu {
    Menu {
        numitems: READ1_END,
        prev_menu: Some(MENU_MAIN),
        items: read_menu1().to_vec(),
        routine: Some(draw_read_this1),
        x: 280,
        y: 185,
        last_on: 0,
    }
}
fn read_menu2() -> [Menuitem; 1] {
    [Menuitem {
        kind: ItemKind::Button,
        name: *b"\0\0\0\0\0\0\0\0\0\0",
        routine: Some(finish_read_this),
        alpha_key: 0,
    }]
}
fn read_def2() -> Menu {
    Menu {
        numitems: READ2_END,
        prev_menu: Some(MENU_READ1),
        items: read_menu2().to_vec(),
        routine: Some(draw_read_this2),
        x: 330,
        y: 175,
        last_on: 0,
    }
}
fn sound_menu() -> [Menuitem; 4] {
    [
        Menuitem {
            kind: ItemKind::Slider,
            name: *b"M_SFXVOL\0\0",
            routine: Some(m_sfx_vol),
            alpha_key: b's',
        },
        Menuitem {
            kind: ItemKind::Spacer,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: None,
            alpha_key: b'\0',
        },
        Menuitem {
            kind: ItemKind::Slider,
            name: *b"M_MUSVOL\0\0",
            routine: Some(m_music_vol),
            alpha_key: b'm',
        },
        Menuitem {
            kind: ItemKind::Spacer,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: None,
            alpha_key: b'\0',
        },
    ]
}
fn sound_def() -> Menu {
    Menu {
        numitems: SOUND_END,
        prev_menu: Some(MENU_OPTIONS),
        items: sound_menu().to_vec(),
        routine: Some(draw_sound),
        x: 80,
        y: 64,
        last_on: 0,
    }
}
fn load_menu() -> [Menuitem; 6] {
    [
        Menuitem {
            kind: ItemKind::Button,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(load_select),
            alpha_key: b'1',
        },
        Menuitem {
            kind: ItemKind::Button,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(load_select),
            alpha_key: b'2',
        },
        Menuitem {
            kind: ItemKind::Button,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(load_select),
            alpha_key: b'3',
        },
        Menuitem {
            kind: ItemKind::Button,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(load_select),
            alpha_key: b'4',
        },
        Menuitem {
            kind: ItemKind::Button,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(load_select),
            alpha_key: b'5',
        },
        Menuitem {
            kind: ItemKind::Button,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(load_select),
            alpha_key: b'6',
        },
    ]
}
fn load_def() -> Menu {
    Menu {
        numitems: LOAD_END,
        prev_menu: Some(MENU_MAIN),
        items: load_menu().to_vec(),
        routine: Some(draw_load),
        x: 80,
        y: 54,
        last_on: 0,
    }
}
fn save_menu() -> [Menuitem; 6] {
    [
        Menuitem {
            kind: ItemKind::Button,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(save_select),
            alpha_key: b'1',
        },
        Menuitem {
            kind: ItemKind::Button,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(save_select),
            alpha_key: b'2',
        },
        Menuitem {
            kind: ItemKind::Button,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(save_select),
            alpha_key: b'3',
        },
        Menuitem {
            kind: ItemKind::Button,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(save_select),
            alpha_key: b'4',
        },
        Menuitem {
            kind: ItemKind::Button,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(save_select),
            alpha_key: b'5',
        },
        Menuitem {
            kind: ItemKind::Button,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(save_select),
            alpha_key: b'6',
        },
    ]
}
fn save_def() -> Menu {
    Menu {
        numitems: LOAD_END,
        prev_menu: Some(MENU_MAIN),
        items: save_menu().to_vec(),
        routine: Some(draw_save),
        x: 80,
        y: 54,
        last_on: 0,
    }
}
/// Height of item `row` in a menu.
fn row_y(menu: &Menu, row: usize) -> i32 {
    menu.y + LINEHEIGHT * row as i32
}
pub fn read_save_strings(g: &mut GameState) {
    for i in 0_usize..LOAD_END {
        let name = save_game_file(&mut g.sim(), i);
        let data = g.host.read_file(&name);
        match data.as_deref().and_then(savegame::read_description) {
            None => {
                g.ui.menu.savegamestrings[i] = String::from(EMPTYSTRING);
                g.ui.menu.menus[MENU_LOAD].items[i].kind = ItemKind::Empty;
            }
            Some(description) => {
                // as many characters as the menu has room for
                g.ui.menu.savegamestrings[i] =
                    description.chars().take(SAVESTRINGSIZE as usize).collect();
                g.ui.menu.menus[MENU_LOAD].items[i].kind = ItemKind::Button;
            }
        }
    }
}
pub fn draw_load(g: &mut GameState) {
    draw_patch_direct(g, 72, 28, w_patch(&g.w_wad, "M_LOADG"));
    for i in 0..LOAD_END {
        draw_save_load_border(
            g,
            g.ui.menu.menus[MENU_LOAD].x,
            row_y(&g.ui.menu.menus[MENU_LOAD], i),
        );
        write_text(
            g,
            g.ui.menu.menus[MENU_LOAD].x,
            row_y(&g.ui.menu.menus[MENU_LOAD], i),
            &g.ui.menu.savegamestrings[i].clone(),
        );
    }
}
pub fn draw_save_load_border(g: &mut GameState, mut x: i32, y: i32) {
    draw_patch_direct(g, x - 8, y + 7, w_patch(&g.w_wad, "M_LSLEFT"));
    for _ in 0..24 {
        draw_patch_direct(g, x, y + 7, w_patch(&g.w_wad, "M_LSCNTR"));
        x += 8;
    }
    draw_patch_direct(g, x, y + 7, w_patch(&g.w_wad, "M_LSRGHT"));
}
pub fn load_select(g: &mut GameState, choice: usize) {
    let name = save_game_file(&mut g.sim(), choice);
    g_load_game(g, &name);
    clear_menus(g);
}
pub fn m_load_game(g: &mut GameState, _choice: usize) {
    if g.rules.netgame {
        start_message(
            g,
            "you can't do load while in a net game!\n\npress a key.",
            None,
            false,
        );
        return;
    }
    setup_next_menu(g, MENU_LOAD);
    read_save_strings(g);
}
pub fn draw_save(g: &mut GameState) {
    let i: i32;
    draw_patch_direct(g, 72, 28, w_patch(&g.w_wad, "M_SAVEG"));
    for i in 0..LOAD_END {
        draw_save_load_border(
            g,
            g.ui.menu.menus[MENU_LOAD].x,
            row_y(&g.ui.menu.menus[MENU_LOAD], i),
        );
        write_text(
            g,
            g.ui.menu.menus[MENU_LOAD].x,
            row_y(&g.ui.menu.menus[MENU_LOAD], i),
            &g.ui.menu.savegamestrings[i].clone(),
        );
    }
    if g.ui.menu.save_string_enter {
        i = string_width(g, &g.ui.menu.savegamestrings[g.ui.menu.save_slot].clone());
        write_text(
            g,
            g.ui.menu.menus[MENU_LOAD].x + i,
            row_y(&g.ui.menu.menus[MENU_LOAD], g.ui.menu.save_slot),
            "_",
        );
    }
}
pub fn do_save(g: &mut GameState, slot: usize) {
    g_save_game(g, slot, &g.ui.menu.savegamestrings[slot].clone());
    clear_menus(g);
    if g.ui.menu.quick_save_slot == QuickSlot::Picking {
        g.ui.menu.quick_save_slot = QuickSlot::Slot(slot);
    }
}
pub fn save_select(g: &mut GameState, choice: usize) {
    g.ui.menu.save_string_enter = true;
    g.ui.menu.save_slot = choice;
    g.ui.menu.save_old_string = g.ui.menu.savegamestrings[choice].clone();
    if g.ui.menu.savegamestrings[choice] == EMPTYSTRING {
        g.ui.menu.savegamestrings[choice].clear();
    }
    g.ui.menu.save_char_index = g.ui.menu.savegamestrings[choice].len() as i32;
}
pub fn m_save_game(g: &mut GameState, _choice: usize) {
    if !g.g_game.usergame {
        start_message(
            g,
            "you can't save if you aren't playing!\n\npress a key.",
            None,
            false,
        );
        return;
    }
    if g.g_game.gamestate != GameStateKind::Level {
        return;
    }
    setup_next_menu(g, MENU_SAVE);
    read_save_strings(g);
}
pub fn quick_save_response(g: &mut GameState, key: u8) {
    if key == crate::m_controls::KEY_MENU_CONFIRM {
        if let QuickSlot::Slot(slot) = g.ui.menu.quick_save_slot {
            do_save(g, slot);
        }
        start_sound_no_origin(g, SFX_SWTCHX);
    }
}
pub fn quick_save(g: &mut GameState) {
    if !g.g_game.usergame {
        start_sound_no_origin(g, SFX_OOF);
        return;
    }
    if g.g_game.gamestate != GameStateKind::Level {
        return;
    }
    let QuickSlot::Slot(slot) = g.ui.menu.quick_save_slot else {
        start_control_panel(g);
        read_save_strings(g);
        setup_next_menu(g, MENU_SAVE);
        g.ui.menu.quick_save_slot = QuickSlot::Picking;
        return;
    };
    let tempstring = ::alloc::format!(
        "quicksave over your game named\n\n'{}'?\n\npress y or n.",
        g.ui.menu.savegamestrings[slot]
    );
    let tempstring = &tempstring[..tempstring.len().min(79)];
    {
        start_message(g, tempstring, Some(quick_save_response), true);
    };
}
pub fn quick_load_response(g: &mut GameState, key: u8) {
    if key == crate::m_controls::KEY_MENU_CONFIRM {
        if let QuickSlot::Slot(slot) = g.ui.menu.quick_save_slot {
            load_select(g, slot);
        }
        start_sound_no_origin(g, SFX_SWTCHX);
    }
}
pub fn quick_load(g: &mut GameState) {
    if g.rules.netgame {
        start_message(
            g,
            "you can't quickload during a netgame!\n\npress a key.",
            None,
            false,
        );
        return;
    }
    let QuickSlot::Slot(slot) = g.ui.menu.quick_save_slot else {
        start_message(
            g,
            "you haven't picked a quicksave slot yet!\n\npress a key.",
            None,
            false,
        );
        return;
    };
    let tempstring = ::alloc::format!(
        "do you want to quickload the game named\n\n'{}'?\n\npress y or n.",
        g.ui.menu.savegamestrings[slot]
    );
    let tempstring = &tempstring[..tempstring.len().min(79)];
    {
        start_message(g, tempstring, Some(quick_load_response), true);
    };
}
pub fn draw_read_this1(g: &mut GameState) {
    let lumpname: &str;
    let mut skullx: i32 = 330;
    let mut skully: i32 = 175;
    g.ui.menu.inhelpscreens = true;
    match g.doomstat.gameversion {
        GameVersion::Doom1_666
        | GameVersion::Doom1_7
        | GameVersion::Doom1_8
        | GameVersion::Doom1_9
        | GameVersion::Hacx => {
            if g.doomstat.gamemode == GameMode::Commercial {
                lumpname = "HELP";
                skullx = 330;
                skully = 165;
            } else {
                lumpname = "HELP2";
                skullx = 280;
                skully = 185;
            }
        }
        GameVersion::Ultimate | GameVersion::Chex => {
            lumpname = "HELP1";
        }
        GameVersion::Final | GameVersion::Final2 => {
            lumpname = "HELP";
        }
        _ => {
            i_error(g, "Unhandled game version");
        }
    }
    draw_patch_direct(g, 0, 0, w_patch(&g.w_wad, lumpname));
    g.ui.menu.menus[MENU_READ1].x = skullx;
    g.ui.menu.menus[MENU_READ1].y = skully;
}
pub fn draw_read_this2(g: &mut GameState) {
    g.ui.menu.inhelpscreens = true;
    draw_patch_direct(g, 0, 0, w_patch(&g.w_wad, "HELP1"));
}
pub fn draw_sound(g: &mut GameState) {
    draw_patch_direct(g, 60, 38, w_patch(&g.w_wad, "M_SVOL"));
    draw_thermo(
        g,
        g.ui.menu.menus[MENU_SOUND].x,
        row_y(&g.ui.menu.menus[MENU_SOUND], SFX_VOL + 1),
        16,
        g.s_sound.sfx_volume,
    );
    draw_thermo(
        g,
        g.ui.menu.menus[MENU_SOUND].x,
        row_y(&g.ui.menu.menus[MENU_SOUND], MUSIC_VOL + 1),
        16,
        g.s_sound.music_volume,
    );
}
pub fn m_sound(g: &mut GameState, _choice: usize) {
    setup_next_menu(g, MENU_SOUND);
}
pub fn m_sfx_vol(g: &mut GameState, choice: usize) {
    match choice {
        0 => {
            if g.s_sound.sfx_volume != 0 {
                g.s_sound.sfx_volume -= 1;
            }
        }
        1 if g.s_sound.sfx_volume < 15 => {
            g.s_sound.sfx_volume += 1;
        }
        _ => {}
    }
    set_sfx_volume(g, g.s_sound.sfx_volume * 8);
}
pub fn m_music_vol(g: &mut GameState, choice: usize) {
    match choice {
        0 => {
            if g.s_sound.music_volume != 0 {
                g.s_sound.music_volume -= 1;
            }
        }
        1 if g.s_sound.music_volume < 15 => {
            g.s_sound.music_volume += 1;
        }
        _ => {}
    }
    s_set_music_volume(g, g.s_sound.music_volume * 8);
}
pub fn draw_main_menu(g: &mut GameState) {
    draw_patch_direct(g, 94, 2, w_patch(&g.w_wad, "M_DOOM"));
}
pub fn draw_new_game(g: &mut GameState) {
    draw_patch_direct(g, 96, 14, w_patch(&g.w_wad, "M_NEWG"));
    draw_patch_direct(g, 54, 38, w_patch(&g.w_wad, "M_SKILL"));
}
pub fn new_game(g: &mut GameState, _choice: usize) {
    if g.rules.netgame && !g.demo.demoplayback {
        start_message(
            g,
            "you can't start a new game\nwhile in a network game.\n\npress a key.",
            None,
            false,
        );
        return;
    }
    if g.doomstat.gamemode == GameMode::Commercial || g.doomstat.gameversion == GameVersion::Chex {
        setup_next_menu(g, MENU_NEW);
    } else {
        setup_next_menu(g, MENU_EPI);
    };
}
pub fn draw_episode(g: &mut GameState) {
    draw_patch_direct(g, 54, 38, w_patch(&g.w_wad, "M_EPISOD"));
}
/// The skills in the order of the "new game" menu.
const MENU_SKILLS: [Skill; 5] = [
    Skill::Baby,
    Skill::Easy,
    Skill::Medium,
    Skill::Hard,
    Skill::Nightmare,
];
pub fn verify_nightmare(g: &mut GameState, key: u8) {
    if key != crate::m_controls::KEY_MENU_CONFIRM {
        return;
    }
    defered_init_new(g, Skill::Nightmare, g.ui.menu.epi + 1, 1);
    clear_menus(g);
}
pub fn choose_skill(g: &mut GameState, choice: usize) {
    if choice == NIGHTMARE {
        start_message(
            g,
            "are you sure? this skill level\nisn't even remotely fair.\n\npress y or n.",
            Some(verify_nightmare),
            true,
        );
        return;
    }
    defered_init_new(g, MENU_SKILLS[choice], g.ui.menu.epi + 1, 1);
    clear_menus(g);
}
pub fn m_episode(g: &mut GameState, choice: usize) {
    if g.doomstat.gamemode == GameMode::Shareware && choice != 0 {
        start_message(g, "this is the shareware version of doom.\n\nyou need to order the entire trilogy.\n\npress a key.", None, false);
        setup_next_menu(g, MENU_READ1);
        return;
    }
    if g.doomstat.gamemode == GameMode::Registered && choice > 2 {
        host_eprintln!(g, "M_Episode: 4th episode requires UltimateDOOM");
    }
    g.ui.menu.epi = choice;
    setup_next_menu(g, MENU_NEW);
}
pub fn draw_options(g: &mut GameState) {
    draw_patch_direct(g, 108, 15, w_patch(&g.w_wad, "M_OPTTTL"));
    draw_patch_direct(
        g,
        g.ui.menu.menus[MENU_OPTIONS].x + 175,
        row_y(&g.ui.menu.menus[MENU_OPTIONS], DETAIL),
        w_patch(&g.w_wad, DETAILNAMES[g.ui.menu.detail_level as usize]),
    );
    draw_patch_direct(
        g,
        g.ui.menu.menus[MENU_OPTIONS].x + 120,
        row_y(&g.ui.menu.menus[MENU_OPTIONS], MESSAGES),
        w_patch(&g.w_wad, MSGNAMES[g.ui.menu.show_messages as usize]),
    );
    draw_thermo(
        g,
        g.ui.menu.menus[MENU_OPTIONS].x,
        row_y(&g.ui.menu.menus[MENU_OPTIONS], MOUSESENS + 1),
        10,
        g.ui.menu.mouse_sensitivity,
    );
    draw_thermo(
        g,
        g.ui.menu.menus[MENU_OPTIONS].x,
        row_y(&g.ui.menu.menus[MENU_OPTIONS], SCRNSIZE + 1),
        9,
        g.ui.menu.screen_size,
    );
}
pub fn m_options(g: &mut GameState, _choice: usize) {
    setup_next_menu(g, MENU_OPTIONS);
}
pub fn change_messages(g: &mut GameState, _choice: usize) {
    g.ui.menu.show_messages = 1 - g.ui.menu.show_messages;
    if g.ui.menu.show_messages == 0 {
        g.world.roster.players[g.rules.consoleplayer].message = Some("Messages OFF");
    } else {
        g.world.roster.players[g.rules.consoleplayer].message = Some("Messages ON");
    }
    g.ui.hud.message_dontfuckwithme = true;
}
pub fn end_game_response(g: &mut GameState, key: u8) {
    if key != crate::m_controls::KEY_MENU_CONFIRM {
        return;
    }
    g.ui.menu.menus[g.ui.menu.current_menu].last_on = g.ui.menu.item_on;
    clear_menus(g);
    start_title(g);
}
pub fn end_game(g: &mut GameState, _choice: usize) {
    if !g.g_game.usergame {
        start_sound_no_origin(g, SFX_OOF);
        return;
    }
    if g.rules.netgame {
        start_message(g, "you can't end a netgame!\n\npress a key.", None, false);
        return;
    }
    start_message(
        g,
        "are you sure you want to end the game?\n\npress y or n.",
        Some(end_game_response),
        true,
    );
}
pub fn read_this(g: &mut GameState, _choice: usize) {
    setup_next_menu(g, MENU_READ1);
}
pub fn read_this2(g: &mut GameState, _choice: usize) {
    if g.doomstat.gameversion <= GameVersion::Doom1_9 && g.doomstat.gamemode != GameMode::Commercial
    {
        setup_next_menu(g, MENU_READ2);
    } else {
        finish_read_this(g, 0);
    };
}
pub fn finish_read_this(g: &mut GameState, _choice: usize) {
    setup_next_menu(g, MENU_MAIN);
}
pub fn quit_response(g: &mut GameState, key: u8) {
    if key != crate::m_controls::KEY_MENU_CONFIRM {
        return;
    }
    if !g.rules.netgame {
        if g.doomstat.gamemode == GameMode::Commercial {
            start_sound_no_origin(g, QUITSOUNDS2[(g.d_loop.gametic >> 2 & 7) as usize]);
        } else {
            start_sound_no_origin(g, QUITSOUNDS[(g.d_loop.gametic >> 2 & 7) as usize]);
        }
    }
    i_quit(g);
}
fn select_end_message(g: &mut GameState) -> &'static str {
    let endmsg: &[&'static str; 8] = if (if g.doomstat.gamemission == GameMission::PackChex {
        GameMission::Doom
    } else if g.doomstat.gamemission == GameMission::PackHacx {
        GameMission::Doom2
    } else {
        g.doomstat.gamemission
    }) == GameMission::Doom
    {
        &crate::dstrings::DOOM1_ENDMSG
    } else {
        &crate::dstrings::DOOM2_ENDMSG
    };
    endmsg[(g.d_loop.gametic % NUM_QUITMESSAGES) as usize]
}
pub fn quit_doom(g: &mut GameState, _choice: usize) {
    let endstring = ::alloc::format!("{}\n\n(press y to quit to dos.)", select_end_message(g));
    {
        start_message(g, &endstring, Some(quit_response), true);
    };
}
pub fn change_sensitivity(g: &mut GameState, choice: usize) {
    match choice {
        0 => {
            if g.ui.menu.mouse_sensitivity != 0 {
                g.ui.menu.mouse_sensitivity -= 1;
            }
        }
        1 if g.ui.menu.mouse_sensitivity < 9 => {
            g.ui.menu.mouse_sensitivity += 1;
        }
        _ => {}
    };
}
pub fn change_detail(g: &mut GameState, _choice: usize) {
    g.ui.menu.detail_level = 1 - g.ui.menu.detail_level;
    set_view_size(g, g.ui.menu.screenblocks, g.ui.menu.detail_level);
    if g.ui.menu.detail_level == 0 {
        g.world.roster.players[g.rules.consoleplayer].message = Some("High detail");
    } else {
        g.world.roster.players[g.rules.consoleplayer].message = Some("Low detail");
    };
}
pub fn size_display(g: &mut GameState, choice: usize) {
    match choice {
        0 => {
            if g.ui.menu.screen_size > 0 {
                g.ui.menu.screenblocks -= 1;
                g.ui.menu.screen_size -= 1;
            }
        }
        1 if g.ui.menu.screen_size < 8 => {
            g.ui.menu.screenblocks += 1;
            g.ui.menu.screen_size += 1;
        }
        _ => {}
    }
    set_view_size(g, g.ui.menu.screenblocks, g.ui.menu.detail_level);
}
pub fn draw_thermo(g: &mut GameState, x: i32, y: i32, therm_width: i32, therm_dot: i32) {
    let mut xx: i32 = x;
    draw_patch_direct(g, xx, y, w_patch(&g.w_wad, "M_THERML"));
    xx += 8;
    for _ in 0..therm_width {
        draw_patch_direct(g, xx, y, w_patch(&g.w_wad, "M_THERMM"));
        xx += 8;
    }
    draw_patch_direct(g, xx, y, w_patch(&g.w_wad, "M_THERMR"));
    draw_patch_direct(g, x + 8 + therm_dot * 8, y, w_patch(&g.w_wad, "M_THERMO"));
}
pub fn start_message(
    g: &mut GameState,
    string: &str,
    routine: Option<fn(&mut GameState, u8)>,
    input: bool,
) {
    g.ui.menu.message_last_menu_active = g.ui.menu.menuactive;
    g.ui.menu.message_to_print = true;
    g.ui.menu.message_string = string.to_string();
    g.ui.menu.message_routine = routine;
    g.ui.menu.message_needs_input = input;
    g.ui.menu.menuactive = true;
}
pub fn string_width(g: &mut GameState, string: &str) -> i32 {
    let mut w: i32 = 0;
    for b in string.bytes() {
        let c = crate::cstr::toupper(b as i32) - HU_FONTSTART;
        if !(0..HU_FONTSIZE).contains(&c) {
            w += 4;
        } else {
            w += patch_width(&g.w_wad, g.ui.hud.hu_font[c as usize]);
        }
    }
    w
}
pub fn string_height(g: &mut GameState, string: &str) -> i32 {
    let height = patch_height(&g.w_wad, g.ui.hud.hu_font[0_usize]);
    let newlines = string.bytes().filter(|&b| b == b'\n').count() as i32;
    height + height * newlines
}
pub fn write_text(g: &mut GameState, x: i32, y: i32, string: &str) {
    let mut cx = x;
    let mut cy = y;
    for b in string.bytes() {
        let mut c = b as i32;
        if c == '\n' as i32 {
            cx = x;
            cy += 12;
        } else {
            c = crate::cstr::toupper(c) - HU_FONTSTART;
            if !(0..HU_FONTSIZE).contains(&c) {
                cx += 4;
            } else {
                let w = patch_width(&g.w_wad, g.ui.hud.hu_font[c as usize]);
                if cx + w > SCREENWIDTH {
                    break;
                }
                draw_patch_direct(g, cx, cy, g.ui.hud.hu_font[c as usize]);
                cx += w;
            }
        }
    }
}
fn is_null_key(key: u8) -> bool {
    key == KEY_PAUSE || key == KEY_CAPSLOCK || key == KEY_SCRLCK || key == KEY_NUMLOCK
}
pub fn m_responder(g: &mut GameState, ev: &Event) -> bool {
    if g.g_game.testcontrols {
        if matches!(
            *ev,
            Event::Quit
                | Event::KeyDown {
                    key: crate::m_controls::KEY_MENU_ACTIVATE | crate::m_controls::KEY_MENU_QUIT,
                    ..
                }
        ) {
            i_quit(g);
            return true;
        }
        return false;
    }
    if *ev == Event::Quit {
        if g.ui.menu.menuactive
            && g.ui.menu.message_to_print
            && g.ui.menu.message_routine.is_some_and(|f| {
                ::core::ptr::fn_addr_eq(f, quit_response as fn(&mut GameState, u8))
            })
        {
            quit_response(g, crate::m_controls::KEY_MENU_CONFIRM);
        } else {
            start_sound_no_origin(g, SFX_SWTCHN);
            quit_doom(g, 0);
        }
        return true;
    }
    let mut ch: u8 = 0;
    let mut key: Option<u8> = None;
    let joystick = match *ev {
        Event::Joystick { buttons, x, y, .. } if g.ui.menu.joywait < get_time(g) => {
            Some((buttons, x, y))
        }
        _ => None,
    };
    let mouse = match *ev {
        Event::Mouse { buttons, dx, dy } if g.ui.menu.mousewait < get_time(g) => {
            Some((buttons, dx, dy))
        }
        _ => None,
    };
    if let Some((buttons, x, y)) = joystick {
        if y < 0 {
            key = Some(crate::m_controls::KEY_MENU_UP);
            g.ui.menu.joywait = get_time(g) + 5;
        } else if y > 0 {
            key = Some(crate::m_controls::KEY_MENU_DOWN);
            g.ui.menu.joywait = get_time(g) + 5;
        }
        if x < 0 {
            key = Some(crate::m_controls::KEY_MENU_LEFT);
            g.ui.menu.joywait = get_time(g) + 2;
        } else if x > 0 {
            key = Some(crate::m_controls::KEY_MENU_RIGHT);
            g.ui.menu.joywait = get_time(g) + 2;
        }
        if buttons & 1 != 0 {
            key = Some(crate::m_controls::KEY_MENU_FORWARD);
            g.ui.menu.joywait = get_time(g) + 5;
        }
        if buttons & 2 != 0 {
            key = Some(crate::m_controls::KEY_MENU_BACK);
            g.ui.menu.joywait = get_time(g) + 5;
        }
        if crate::m_controls::JOYBMENU.is_some_and(|b| buttons & 1 << b != 0) {
            key = Some(crate::m_controls::KEY_MENU_ACTIVATE);
            g.ui.menu.joywait = get_time(g) + 5;
        }
    } else if let Some((buttons, dx, dy)) = mouse {
        g.ui.menu.mousey += dy;
        if g.ui.menu.mousey < g.ui.menu.lasty - 30 {
            key = Some(crate::m_controls::KEY_MENU_DOWN);
            g.ui.menu.mousewait = get_time(g) + 5;
            g.ui.menu.lasty -= 30;
            g.ui.menu.mousey = g.ui.menu.lasty;
        } else if g.ui.menu.mousey > g.ui.menu.lasty + 30 {
            key = Some(crate::m_controls::KEY_MENU_UP);
            g.ui.menu.mousewait = get_time(g) + 5;
            g.ui.menu.lasty += 30;
            g.ui.menu.mousey = g.ui.menu.lasty;
        }
        g.ui.menu.mousex += dx;
        if g.ui.menu.mousex < g.ui.menu.lastx - 30 {
            key = Some(crate::m_controls::KEY_MENU_LEFT);
            g.ui.menu.mousewait = get_time(g) + 5;
            g.ui.menu.lastx -= 30;
            g.ui.menu.mousex = g.ui.menu.lastx;
        } else if g.ui.menu.mousex > g.ui.menu.lastx + 30 {
            key = Some(crate::m_controls::KEY_MENU_RIGHT);
            g.ui.menu.mousewait = get_time(g) + 5;
            g.ui.menu.lastx += 30;
            g.ui.menu.mousex = g.ui.menu.lastx;
        }
        if buttons & 1 != 0 {
            key = Some(crate::m_controls::KEY_MENU_FORWARD);
            g.ui.menu.mousewait = get_time(g) + 15;
        }
        if buttons & 2 != 0 {
            key = Some(crate::m_controls::KEY_MENU_BACK);
            g.ui.menu.mousewait = get_time(g) + 15;
        }
    } else if let Event::KeyDown {
        key: pressed,
        typed,
    } = *ev
    {
        key = Some(pressed);
        ch = typed;
    }
    let Some(key) = key else {
        return false;
    };
    if g.ui.menu.save_string_enter {
        match key {
            KEY_BACKSPACE => {
                if g.ui.menu.save_char_index > 0 {
                    g.ui.menu.save_char_index -= 1;
                    g.ui.menu.savegamestrings[g.ui.menu.save_slot]
                        .truncate(g.ui.menu.save_char_index as usize);
                }
            }
            KEY_ESCAPE => {
                g.ui.menu.save_string_enter = false;
                g.ui.menu.savegamestrings[g.ui.menu.save_slot] = g.ui.menu.save_old_string.clone();
            }
            KEY_ENTER => {
                g.ui.menu.save_string_enter = false;
                if !g.ui.menu.savegamestrings[g.ui.menu.save_slot].is_empty() {
                    do_save(g, g.ui.menu.save_slot);
                }
            }
            _ => {
                if crate::i_input::VANILLA_KEYBOARD_MAPPING != 0 {
                    ch = key;
                }
                ch = ch.to_ascii_uppercase();
                // space or a character of the HUD font
                if (b' '..=b'_').contains(&ch)
                    && g.ui.menu.save_char_index < SAVESTRINGSIZE - 1
                    && string_width(g, &g.ui.menu.savegamestrings[g.ui.menu.save_slot].clone())
                        < (SAVESTRINGSIZE - 2) * 8
                {
                    g.ui.menu.save_char_index += 1;
                    g.ui.menu.savegamestrings[g.ui.menu.save_slot].push(char::from(ch));
                }
            }
        }
        return true;
    }
    if g.ui.menu.message_to_print {
        if g.ui.menu.message_needs_input
            && key != b' '
            && key != KEY_ESCAPE
            && key != crate::m_controls::KEY_MENU_CONFIRM
            && key != crate::m_controls::KEY_MENU_ABORT
        {
            return false;
        }
        g.ui.menu.menuactive = g.ui.menu.message_last_menu_active;
        g.ui.menu.message_to_print = false;
        if g.ui.menu.message_routine.is_some() {
            g.ui.menu
                .message_routine
                .expect("non-null function pointer")(g, key);
        }
        g.ui.menu.menuactive = false;
        start_sound_no_origin(g, SFX_SWTCHX);
        return true;
    }
    if g.d_main.devparm && key == crate::m_controls::KEY_MENU_HELP
        || key != 0 && key == crate::m_controls::KEY_MENU_SCREENSHOT
    {
        g_screen_shot(g);
        return true;
    }
    if !g.ui.menu.menuactive {
        if key == crate::m_controls::KEY_MENU_DECSCREEN {
            if g.ui.automap.automapactive || g.ui.hud.chat_on {
                return false;
            }
            size_display(g, 0);
            start_sound_no_origin(g, SFX_STNMOV);
            return true;
        } else if key == crate::m_controls::KEY_MENU_INCSCREEN {
            if g.ui.automap.automapactive || g.ui.hud.chat_on {
                return false;
            }
            size_display(g, 1);
            start_sound_no_origin(g, SFX_STNMOV);
            return true;
        } else if key == crate::m_controls::KEY_MENU_HELP {
            start_control_panel(g);
            if g.doomstat.gamemode == GameMode::Retail {
                g.ui.menu.current_menu = MENU_READ2;
            } else {
                g.ui.menu.current_menu = MENU_READ1;
            }
            g.ui.menu.item_on = 0;
            start_sound_no_origin(g, SFX_SWTCHN);
            return true;
        } else if key == crate::m_controls::KEY_MENU_SAVE {
            start_control_panel(g);
            start_sound_no_origin(g, SFX_SWTCHN);
            m_save_game(g, 0);
            return true;
        } else if key == crate::m_controls::KEY_MENU_LOAD {
            start_control_panel(g);
            start_sound_no_origin(g, SFX_SWTCHN);
            m_load_game(g, 0);
            return true;
        } else if key == crate::m_controls::KEY_MENU_VOLUME {
            start_control_panel(g);
            g.ui.menu.current_menu = MENU_SOUND;
            g.ui.menu.item_on = SFX_VOL;
            start_sound_no_origin(g, SFX_SWTCHN);
            return true;
        } else if key == crate::m_controls::KEY_MENU_DETAIL {
            change_detail(g, 0);
            start_sound_no_origin(g, SFX_SWTCHN);
            return true;
        } else if key == crate::m_controls::KEY_MENU_QSAVE {
            start_sound_no_origin(g, SFX_SWTCHN);
            quick_save(g);
            return true;
        } else if key == crate::m_controls::KEY_MENU_ENDGAME {
            start_sound_no_origin(g, SFX_SWTCHN);
            end_game(g, 0);
            return true;
        } else if key == crate::m_controls::KEY_MENU_MESSAGES {
            change_messages(g, 0);
            start_sound_no_origin(g, SFX_SWTCHN);
            return true;
        } else if key == crate::m_controls::KEY_MENU_QLOAD {
            start_sound_no_origin(g, SFX_SWTCHN);
            quick_load(g);
            return true;
        } else if key == crate::m_controls::KEY_MENU_QUIT {
            start_sound_no_origin(g, SFX_SWTCHN);
            quit_doom(g, 0);
            return true;
        } else if key == crate::m_controls::KEY_MENU_GAMMA {
            g.i_video.usegamma += 1;
            if g.i_video.usegamma > 4 {
                g.i_video.usegamma = 0;
            }
            g.world.roster.players[g.rules.consoleplayer].message =
                Some(GAMMAMSG[g.i_video.usegamma as usize]);
            set_palette_bytes(&mut g.i_video, &(lump_vec_name(&g.w_wad, "PLAYPAL")));
            return true;
        }
    }
    if !g.ui.menu.menuactive {
        if key == crate::m_controls::KEY_MENU_ACTIVATE {
            start_control_panel(g);
            start_sound_no_origin(g, SFX_SWTCHN);
            return true;
        }
        return false;
    }
    if key == crate::m_controls::KEY_MENU_DOWN {
        loop {
            if g.ui.menu.item_on as i32 + 1
                > g.ui.menu.menus[g.ui.menu.current_menu].numitems as i32 - 1
            {
                g.ui.menu.item_on = 0;
            } else {
                g.ui.menu.item_on += 1;
            }
            start_sound_no_origin(g, SFX_PSTOP);
            if g.ui.menu.menus[g.ui.menu.current_menu].items[g.ui.menu.item_on].kind
                != ItemKind::Spacer
            {
                break;
            }
        }
        return true;
    } else if key == crate::m_controls::KEY_MENU_UP {
        loop {
            if g.ui.menu.item_on == 0 {
                g.ui.menu.item_on = g.ui.menu.menus[g.ui.menu.current_menu].numitems - 1;
            } else {
                g.ui.menu.item_on -= 1;
            }
            start_sound_no_origin(g, SFX_PSTOP);
            if g.ui.menu.menus[g.ui.menu.current_menu].items[g.ui.menu.item_on].kind
                != ItemKind::Spacer
            {
                break;
            }
        }
        return true;
    } else if key == crate::m_controls::KEY_MENU_LEFT {
        if g.ui.menu.menus[g.ui.menu.current_menu].items[g.ui.menu.item_on]
            .routine
            .is_some()
            && g.ui.menu.menus[g.ui.menu.current_menu].items[g.ui.menu.item_on].kind
                == ItemKind::Slider
        {
            start_sound_no_origin(g, SFX_STNMOV);
            g.ui.menu.menus[g.ui.menu.current_menu].items[g.ui.menu.item_on]
                .routine
                .expect("non-null function pointer")(g, 0);
        }
        return true;
    } else if key == crate::m_controls::KEY_MENU_RIGHT {
        if g.ui.menu.menus[g.ui.menu.current_menu].items[g.ui.menu.item_on]
            .routine
            .is_some()
            && g.ui.menu.menus[g.ui.menu.current_menu].items[g.ui.menu.item_on].kind
                == ItemKind::Slider
        {
            start_sound_no_origin(g, SFX_STNMOV);
            g.ui.menu.menus[g.ui.menu.current_menu].items[g.ui.menu.item_on]
                .routine
                .expect("non-null function pointer")(g, 1);
        }
        return true;
    } else if key == crate::m_controls::KEY_MENU_FORWARD {
        if g.ui.menu.menus[g.ui.menu.current_menu].items[g.ui.menu.item_on]
            .routine
            .is_some()
            && g.ui.menu.menus[g.ui.menu.current_menu].items[g.ui.menu.item_on].kind
                != ItemKind::Empty
        {
            g.ui.menu.menus[g.ui.menu.current_menu].last_on = g.ui.menu.item_on;
            if g.ui.menu.menus[g.ui.menu.current_menu].items[g.ui.menu.item_on].kind
                == ItemKind::Slider
            {
                g.ui.menu.menus[g.ui.menu.current_menu].items[g.ui.menu.item_on]
                    .routine
                    .expect("non-null function pointer")(g, 1);
                start_sound_no_origin(g, SFX_STNMOV);
            } else {
                g.ui.menu.menus[g.ui.menu.current_menu].items[g.ui.menu.item_on]
                    .routine
                    .expect("non-null function pointer")(g, g.ui.menu.item_on);
                start_sound_no_origin(g, SFX_PISTOL);
            }
        }
        return true;
    } else if key == crate::m_controls::KEY_MENU_ACTIVATE {
        g.ui.menu.menus[g.ui.menu.current_menu].last_on = g.ui.menu.item_on;
        clear_menus(g);
        start_sound_no_origin(g, SFX_SWTCHX);
        return true;
    } else if key == crate::m_controls::KEY_MENU_BACK {
        g.ui.menu.menus[g.ui.menu.current_menu].last_on = g.ui.menu.item_on;
        if g.ui.menu.menus[g.ui.menu.current_menu].prev_menu.is_some() {
            g.ui.menu.current_menu = g.ui.menu.menus[g.ui.menu.current_menu].prev_menu.unwrap();
            g.ui.menu.item_on = g.ui.menu.menus[g.ui.menu.current_menu].last_on;
            start_sound_no_origin(g, SFX_SWTCHN);
        }
        return true;
    } else if ch != 0 || is_null_key(key) {
        let mut i: i32 = g.ui.menu.item_on as i32 + 1;
        while i < g.ui.menu.menus[g.ui.menu.current_menu].numitems as i32 {
            if g.ui.menu.menus[g.ui.menu.current_menu].items[i as usize].alpha_key == ch {
                g.ui.menu.item_on = i as usize;
                start_sound_no_origin(g, SFX_PSTOP);
                return true;
            }
            i += 1;
        }
        i = 0;
        while i <= g.ui.menu.item_on as i32 {
            if g.ui.menu.menus[g.ui.menu.current_menu].items[i as usize].alpha_key == ch {
                g.ui.menu.item_on = i as usize;
                start_sound_no_origin(g, SFX_PSTOP);
                return true;
            }
            i += 1;
        }
    }
    false
}
pub fn start_control_panel(g: &mut GameState) {
    if g.ui.menu.menuactive {
        return;
    }
    g.ui.menu.menuactive = true;
    g.ui.menu.current_menu = MENU_MAIN;
    g.ui.menu.item_on = g.ui.menu.menus[g.ui.menu.current_menu].last_on;
}
pub fn m_drawer(g: &mut GameState) {
    let mut x: i32;
    let mut y: i32;

    let _start: i32 = 0;
    g.ui.menu.inhelpscreens = false;
    if g.ui.menu.message_to_print {
        let message = g.ui.menu.message_string.clone();
        y = SCREENHEIGHT / 2 - string_height(g, &message) / 2;
        for line in message.split_terminator('\n') {
            // vanilla copied each line into an 80 byte buffer
            let line = &line[..line.len().min(79)];
            x = SCREENWIDTH / 2 - string_width(g, line) / 2;
            write_text(g, x, y, line);
            y += patch_height(&g.w_wad, g.ui.hud.hu_font[0_usize]);
        }
        return;
    }
    if !g.ui.menu.menuactive {
        return;
    }
    if g.ui.menu.menus[g.ui.menu.current_menu].routine.is_some() {
        g.ui.menu.menus[g.ui.menu.current_menu]
            .routine
            .expect("non-null function pointer")(g);
    }
    x = g.ui.menu.menus[g.ui.menu.current_menu].x;
    y = g.ui.menu.menus[g.ui.menu.current_menu].y;
    let max: u32 = g.ui.menu.menus[g.ui.menu.current_menu].numitems as u32;
    for i in 0_u32..max {
        let item_name = g.ui.menu.menus[g.ui.menu.current_menu].items[i as usize].name;
        if item_name[0] != 0 {
            let nul = item_name
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(item_name.len());
            let name_s = ::core::str::from_utf8(&item_name[..nul]).unwrap_or("");
            draw_patch_direct(g, x, y, w_patch(&g.w_wad, name_s));
        }
        y += LINEHEIGHT;
    }
    draw_patch_direct(
        g,
        x + SKULLXOFF,
        g.ui.menu.menus[g.ui.menu.current_menu].y - 5 + g.ui.menu.item_on as i32 * LINEHEIGHT,
        w_patch(&g.w_wad, SKULLNAME[g.ui.menu.which_skull]),
    );
}
pub fn clear_menus(g: &mut GameState) {
    g.ui.menu.menuactive = false;
}
pub fn setup_next_menu(g: &mut GameState, menudef: usize) {
    g.ui.menu.current_menu = menudef;
    g.ui.menu.item_on = g.ui.menu.menus[g.ui.menu.current_menu].last_on;
}
pub fn m_ticker(g: &mut GameState) {
    g.ui.menu.skull_anim_counter -= 1;
    if g.ui.menu.skull_anim_counter <= 0 {
        g.ui.menu.which_skull ^= 1;
        g.ui.menu.skull_anim_counter = 8;
    }
}
pub fn m_init(g: &mut GameState) {
    g.ui.menu.current_menu = MENU_MAIN;
    g.ui.menu.menuactive = false;
    g.ui.menu.item_on = g.ui.menu.menus[g.ui.menu.current_menu].last_on;
    g.ui.menu.which_skull = 0;
    g.ui.menu.skull_anim_counter = 10;
    g.ui.menu.screen_size = g.ui.menu.screenblocks - 3;
    g.ui.menu.message_to_print = false;
    g.ui.menu.message_string = String::new();
    g.ui.menu.message_last_menu_active = g.ui.menu.menuactive;
    g.ui.menu.quick_save_slot = QuickSlot::Unset;
    match g.doomstat.gamemode {
        GameMode::Commercial => {
            g.ui.menu.menus[MENU_MAIN].items[READTHIS] = g.ui.menu.menus[MENU_MAIN].items[QUITDOOM];
            g.ui.menu.menus[MENU_MAIN].numitems -= 1;
            g.ui.menu.menus[MENU_MAIN].y += 8;
            g.ui.menu.menus[MENU_NEW].prev_menu = Some(MENU_MAIN);
        }
        GameMode::Shareware => {}
        _ => {}
    }
    if g.doomstat.gameversion < GameVersion::Ultimate {
        g.ui.menu.menus[MENU_EPI].numitems -= 1;
    }
}

/// The slot F6 saves to and F9 loads from.
#[derive(Copy, Clone, PartialEq, Eq)]
enum QuickSlot {
    /// F6 has not been used since the menu was set up.
    Unset,
    /// F6 opened the save menu; the slot saved to there becomes the quicksave slot.
    Picking,
    Slot(usize),
}

pub struct MenuState {
    lastx: i32,
    mousex: i32,
    lasty: i32,
    mousey: i32,
    mousewait: i32,
    joywait: i32,
    pub mouse_sensitivity: i32,
    pub show_messages: i32,
    pub detail_level: i32,
    pub screenblocks: i32,
    screen_size: i32,
    quick_save_slot: QuickSlot,
    message_to_print: bool,
    message_string: String,
    message_last_menu_active: bool,
    message_needs_input: bool,
    message_routine: Option<fn(&mut GameState, u8) -> ()>,

    save_string_enter: bool,
    save_slot: usize,
    save_char_index: i32,
    save_old_string: String,
    pub inhelpscreens: bool,
    pub menuactive: bool,
    savegamestrings: [String; 10],
    item_on: usize,
    skull_anim_counter: i32,
    which_skull: usize,

    current_menu: usize,
    menus: Vec<Menu>,
    epi: usize,
}
impl MenuState {
    pub const fn new() -> Self {
        Self {
            lastx: 0,
            mousex: 0,
            lasty: 0,
            mousey: 0,
            mousewait: 0,
            joywait: 0,
            mouse_sensitivity: 5,
            show_messages: 1,
            detail_level: 0,
            screenblocks: 10,
            screen_size: 0,
            quick_save_slot: QuickSlot::Slot(0),
            message_to_print: false,
            message_string: String::new(),
            message_last_menu_active: false,
            message_needs_input: false,
            message_routine: None,

            save_string_enter: false,
            save_slot: 0,
            save_char_index: 0,
            save_old_string: String::new(),
            inhelpscreens: false,
            menuactive: false,
            savegamestrings: [
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
            ],
            item_on: 0,
            skull_anim_counter: 0,
            which_skull: 0,

            current_menu: 0,
            menus: Vec::new(),
            epi: 0,
        }
    }
}

pub fn m_menu_static_init(g: &mut GameState) {
    g.ui.menu.menus = vec![
        main_def(),
        epi_def(),
        new_def(),
        options_def(),
        read_def1(),
        read_def2(),
        sound_def(),
        load_def(),
        save_def(),
    ];
}

pub static GAMMAMSG: [&str; 5] = [GAMMALVL0, GAMMALVL1, GAMMALVL2, GAMMALVL3, GAMMALVL4];
pub static SKULLNAME: [&str; 2] = ["M_SKULL1", "M_SKULL2"];
pub static DETAILNAMES: [&str; 2] = ["M_GDHIGH", "M_GDLOW"];
pub static MSGNAMES: [&str; 2] = ["M_MSGOFF", "M_MSGON"];
pub static QUITSOUNDS: [SfxId; 8] = [
    SFX_PLDETH, SFX_DMPAIN, SFX_POPAIN, SFX_SLOP, SFX_TELEPT, SFX_POSIT1, SFX_POSIT3, SFX_SGTATK,
];
pub static QUITSOUNDS2: [SfxId; 8] = [
    SFX_VILACT, SFX_GETPOW, SFX_BOSCUB, SFX_SLOP, SFX_SKESWG, SFX_KNTDTH, SFX_BSPACT, SFX_SGTATK,
];

pub const KEY_CAPSLOCK: u8 = 0x80 + 0x3a;
pub const KEY_SCRLCK: u8 = 0x80 + 0x46;
/// What the cursor can do with a menu line.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    /// A blank line; the cursor skips it.
    Spacer,
    /// Can be selected but does nothing (an unused load slot).
    Empty,
    Button,
    /// Changed with the left and right keys.
    Slider,
}
#[derive(Copy, Clone)]
pub struct Menuitem {
    /// -1: a gap, 0: greyed out, 1: selectable, 2: a slider changed with left and right.
    pub kind: ItemKind,
    pub name: [u8; 10],
    pub routine: Option<fn(&mut GameState, usize) -> ()>,
    pub alpha_key: u8,
}
#[derive(Clone)]
pub struct Menu {
    pub numitems: usize,
    /// index into `MMenuState::menus` (`MENU_*`)
    pub prev_menu: Option<usize>,
    pub items: Vec<Menuitem>,
    pub routine: Option<fn(&mut GameState) -> ()>,
    pub x: i32,
    pub y: i32,
    pub last_on: usize,
}
pub const READ2_END: usize = 1;
pub const READ1_END: usize = 1;
pub const LOAD_END: usize = 6;
pub const SCRNSIZE: usize = 3;
pub const MOUSESENS: usize = 5;
pub const MESSAGES: usize = 1;
pub const DETAIL: usize = 2;
pub const MUSIC_VOL: usize = 2;
pub const SFX_VOL: usize = 0;
pub const SOUND_END: usize = 4;
pub const OPT_END: usize = 8;
pub const EP1: usize = 0;
pub const HURTME: usize = 2;
pub const NIGHTMARE: usize = 4;
pub const NEWG_END: usize = 5;
pub const EP_END: usize = 4;
pub const MAIN_END: usize = 6;
pub const QUITDOOM: usize = 5;
pub const READTHIS: usize = 4;
pub const KEY_NUMLOCK: u8 = 0x80 + 0x45;
pub const GAMMALVL0: &str = "Gamma correction OFF";
pub const GAMMALVL1: &str = "Gamma correction level 1";
pub const GAMMALVL2: &str = "Gamma correction level 2";
pub const GAMMALVL3: &str = "Gamma correction level 3";
pub const GAMMALVL4: &str = "Gamma correction level 4";
pub const EMPTYSTRING: &str = "empty slot";
pub const NUM_QUITMESSAGES: i32 = 8;
pub const SAVESTRINGSIZE: i32 = 24;
pub const SKULLXOFF: i32 = -32;
pub const LINEHEIGHT: i32 = 16;
