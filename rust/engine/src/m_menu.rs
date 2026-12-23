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
fn main_menu() -> [menuitem_t; 6] {
    [
        menuitem_t {
            status: 1,
            name: *b"M_NGAME\0\0\0",
            routine: Some(new_game),
            alphaKey: b'n',
        },
        menuitem_t {
            status: 1,
            name: *b"M_OPTION\0\0",
            routine: Some(m_options),
            alphaKey: b'o',
        },
        menuitem_t {
            status: 1,
            name: *b"M_LOADG\0\0\0",
            routine: Some(m_load_game),
            alphaKey: b'l',
        },
        menuitem_t {
            status: 1,
            name: *b"M_SAVEG\0\0\0",
            routine: Some(m_save_game),
            alphaKey: b's',
        },
        menuitem_t {
            status: 1,
            name: *b"M_RDTHIS\0\0",
            routine: Some(read_this),
            alphaKey: b'r',
        },
        menuitem_t {
            status: 1,
            name: *b"M_QUITG\0\0\0",
            routine: Some(quit_doom),
            alphaKey: b'q',
        },
    ]
}
fn main_def() -> menu_t {
    menu_s {
        numitems: main_end,
        prevMenu: None,
        items: main_menu().to_vec(),
        routine: Some(draw_main_menu),
        x: 97,
        y: 64,
        lastOn: 0,
    }
}
fn episode_menu() -> [menuitem_t; 4] {
    [
        menuitem_t {
            status: 1,
            name: *b"M_EPI1\0\0\0\0",
            routine: Some(m_episode),
            alphaKey: b'k',
        },
        menuitem_t {
            status: 1,
            name: *b"M_EPI2\0\0\0\0",
            routine: Some(m_episode),
            alphaKey: b't',
        },
        menuitem_t {
            status: 1,
            name: *b"M_EPI3\0\0\0\0",
            routine: Some(m_episode),
            alphaKey: b'i',
        },
        menuitem_t {
            status: 1,
            name: *b"M_EPI4\0\0\0\0",
            routine: Some(m_episode),
            alphaKey: b't',
        },
    ]
}
fn epi_def() -> menu_t {
    menu_s {
        numitems: ep_end,
        prevMenu: Some(MENU_MAIN),
        items: episode_menu().to_vec(),
        routine: Some(draw_episode),
        x: 48,
        y: 63,
        lastOn: ep1,
    }
}
fn new_game_menu() -> [menuitem_t; 5] {
    [
        menuitem_t {
            status: 1,
            name: *b"M_JKILL\0\0\0",
            routine: Some(choose_skill),
            alphaKey: b'i',
        },
        menuitem_t {
            status: 1,
            name: *b"M_ROUGH\0\0\0",
            routine: Some(choose_skill),
            alphaKey: b'h',
        },
        menuitem_t {
            status: 1,
            name: *b"M_HURT\0\0\0\0",
            routine: Some(choose_skill),
            alphaKey: b'h',
        },
        menuitem_t {
            status: 1,
            name: *b"M_ULTRA\0\0\0",
            routine: Some(choose_skill),
            alphaKey: b'u',
        },
        menuitem_t {
            status: 1,
            name: *b"M_NMARE\0\0\0",
            routine: Some(choose_skill),
            alphaKey: b'n',
        },
    ]
}
fn new_def() -> menu_t {
    menu_s {
        numitems: newg_end,
        prevMenu: Some(MENU_EPI),
        items: new_game_menu().to_vec(),
        routine: Some(draw_new_game),
        x: 48,
        y: 63,
        lastOn: hurtme,
    }
}
fn options_menu() -> [menuitem_t; 8] {
    [
        menuitem_t {
            status: 1,
            name: *b"M_ENDGAM\0\0",
            routine: Some(end_game),
            alphaKey: b'e',
        },
        menuitem_t {
            status: 1,
            name: *b"M_MESSG\0\0\0",
            routine: Some(change_messages),
            alphaKey: b'm',
        },
        menuitem_t {
            status: 1,
            name: *b"M_DETAIL\0\0",
            routine: Some(change_detail),
            alphaKey: b'g',
        },
        menuitem_t {
            status: 2,
            name: *b"M_SCRNSZ\0\0",
            routine: Some(size_display),
            alphaKey: b's',
        },
        menuitem_t {
            status: -1,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: None,
            alphaKey: b'\0',
        },
        menuitem_t {
            status: 2,
            name: *b"M_MSENS\0\0\0",
            routine: Some(change_sensitivity),
            alphaKey: b'm',
        },
        menuitem_t {
            status: -1,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: None,
            alphaKey: b'\0',
        },
        menuitem_t {
            status: 1,
            name: *b"M_SVOL\0\0\0\0",
            routine: Some(m_sound),
            alphaKey: b's',
        },
    ]
}
fn options_def() -> menu_t {
    menu_s {
        numitems: opt_end,
        prevMenu: Some(MENU_MAIN),
        items: options_menu().to_vec(),
        routine: Some(draw_options),
        x: 60,
        y: 37,
        lastOn: 0,
    }
}
fn read_menu1() -> [menuitem_t; 1] {
    [menuitem_t {
        status: 1,
        name: *b"\0\0\0\0\0\0\0\0\0\0",
        routine: Some(read_this2),
        alphaKey: 0,
    }]
}
fn read_def1() -> menu_t {
    menu_s {
        numitems: read1_end,
        prevMenu: Some(MENU_MAIN),
        items: read_menu1().to_vec(),
        routine: Some(draw_read_this1),
        x: 280,
        y: 185,
        lastOn: 0,
    }
}
fn read_menu2() -> [menuitem_t; 1] {
    [menuitem_t {
        status: 1,
        name: *b"\0\0\0\0\0\0\0\0\0\0",
        routine: Some(finish_read_this),
        alphaKey: 0,
    }]
}
fn read_def2() -> menu_t {
    menu_s {
        numitems: read2_end,
        prevMenu: Some(MENU_READ1),
        items: read_menu2().to_vec(),
        routine: Some(draw_read_this2),
        x: 330,
        y: 175,
        lastOn: 0,
    }
}
fn sound_menu() -> [menuitem_t; 4] {
    [
        menuitem_t {
            status: 2,
            name: *b"M_SFXVOL\0\0",
            routine: Some(m_sfx_vol),
            alphaKey: b's',
        },
        menuitem_t {
            status: -1,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: None,
            alphaKey: b'\0',
        },
        menuitem_t {
            status: 2,
            name: *b"M_MUSVOL\0\0",
            routine: Some(m_music_vol),
            alphaKey: b'm',
        },
        menuitem_t {
            status: -1,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: None,
            alphaKey: b'\0',
        },
    ]
}
fn sound_def() -> menu_t {
    menu_s {
        numitems: sound_end,
        prevMenu: Some(MENU_OPTIONS),
        items: sound_menu().to_vec(),
        routine: Some(draw_sound),
        x: 80,
        y: 64,
        lastOn: 0,
    }
}
fn load_menu() -> [menuitem_t; 6] {
    [
        menuitem_t {
            status: 1,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(load_select),
            alphaKey: b'1',
        },
        menuitem_t {
            status: 1,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(load_select),
            alphaKey: b'2',
        },
        menuitem_t {
            status: 1,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(load_select),
            alphaKey: b'3',
        },
        menuitem_t {
            status: 1,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(load_select),
            alphaKey: b'4',
        },
        menuitem_t {
            status: 1,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(load_select),
            alphaKey: b'5',
        },
        menuitem_t {
            status: 1,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(load_select),
            alphaKey: b'6',
        },
    ]
}
fn load_def() -> menu_t {
    menu_s {
        numitems: load_end,
        prevMenu: Some(MENU_MAIN),
        items: load_menu().to_vec(),
        routine: Some(draw_load),
        x: 80,
        y: 54,
        lastOn: 0,
    }
}
fn save_menu() -> [menuitem_t; 6] {
    [
        menuitem_t {
            status: 1,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(save_select),
            alphaKey: b'1',
        },
        menuitem_t {
            status: 1,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(save_select),
            alphaKey: b'2',
        },
        menuitem_t {
            status: 1,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(save_select),
            alphaKey: b'3',
        },
        menuitem_t {
            status: 1,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(save_select),
            alphaKey: b'4',
        },
        menuitem_t {
            status: 1,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(save_select),
            alphaKey: b'5',
        },
        menuitem_t {
            status: 1,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(save_select),
            alphaKey: b'6',
        },
    ]
}
fn save_def() -> menu_t {
    menu_s {
        numitems: load_end,
        prevMenu: Some(MENU_MAIN),
        items: save_menu().to_vec(),
        routine: Some(draw_save),
        x: 80,
        y: 54,
        lastOn: 0,
    }
}
/// Height of item `row` in a menu.
fn row_y(menu: &menu_t, row: usize) -> i32 {
    menu.y + LINEHEIGHT * row as i32
}
pub fn read_save_strings(g: &mut GameState) {
    for i in 0_usize..load_end {
        let name = save_game_file(&mut g.sim(), i);
        let data = g.host.read_file(&name);
        match data.as_deref().and_then(savegame::read_description) {
            None => {
                g.ui.menu.savegamestrings[i] = String::from(EMPTYSTRING);
                g.ui.menu.menus[MENU_LOAD].items[i].status = 0;
            }
            Some(description) => {
                // as many characters as the menu has room for
                g.ui.menu.savegamestrings[i] =
                    description.chars().take(SAVESTRINGSIZE as usize).collect();
                g.ui.menu.menus[MENU_LOAD].items[i].status = 1;
            }
        }
    }
}
pub fn draw_load(g: &mut GameState) {
    draw_patch_direct(g, 72, 28, w_patch(&g.w_wad, "M_LOADG"));
    for i in 0..load_end {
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
    for i in 0..load_end {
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
    if g.ui.menu.saveStringEnter != 0 {
        i = string_width(g, &g.ui.menu.savegamestrings[g.ui.menu.saveSlot].clone());
        write_text(
            g,
            g.ui.menu.menus[MENU_LOAD].x + i,
            row_y(&g.ui.menu.menus[MENU_LOAD], g.ui.menu.saveSlot),
            "_",
        );
    }
}
pub fn do_save(g: &mut GameState, slot: usize) {
    g_save_game(g, slot, &g.ui.menu.savegamestrings[slot].clone());
    clear_menus(g);
    if g.ui.menu.quickSaveSlot == QuickSlot::Picking {
        g.ui.menu.quickSaveSlot = QuickSlot::Slot(slot);
    }
}
pub fn save_select(g: &mut GameState, choice: usize) {
    g.ui.menu.saveStringEnter = 1;
    g.ui.menu.saveSlot = choice;
    g.ui.menu.saveOldString = g.ui.menu.savegamestrings[choice].clone();
    if g.ui.menu.savegamestrings[choice] == EMPTYSTRING {
        g.ui.menu.savegamestrings[choice].clear();
    }
    g.ui.menu.saveCharIndex = g.ui.menu.savegamestrings[choice].len() as i32;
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
    if g.g_game.gamestate != GS_LEVEL {
        return;
    }
    setup_next_menu(g, MENU_SAVE);
    read_save_strings(g);
}
pub fn quick_save_response(g: &mut GameState, key: u8) {
    if key == crate::m_controls::KEY_MENU_CONFIRM {
        if let QuickSlot::Slot(slot) = g.ui.menu.quickSaveSlot {
            do_save(g, slot);
        }
        start_sound_no_origin(g, sfx_swtchx);
    }
}
pub fn quick_save(g: &mut GameState) {
    if !g.g_game.usergame {
        start_sound_no_origin(g, sfx_oof);
        return;
    }
    if g.g_game.gamestate != GS_LEVEL {
        return;
    }
    let QuickSlot::Slot(slot) = g.ui.menu.quickSaveSlot else {
        start_control_panel(g);
        read_save_strings(g);
        setup_next_menu(g, MENU_SAVE);
        g.ui.menu.quickSaveSlot = QuickSlot::Picking;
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
        if let QuickSlot::Slot(slot) = g.ui.menu.quickSaveSlot {
            load_select(g, slot);
        }
        start_sound_no_origin(g, sfx_swtchx);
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
    let QuickSlot::Slot(slot) = g.ui.menu.quickSaveSlot else {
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
        exe_doom_1_666 | exe_doom_1_7 | exe_doom_1_8 | exe_doom_1_9 | exe_hacx => {
            if g.doomstat.gamemode == commercial {
                lumpname = "HELP";
                skullx = 330;
                skully = 165;
            } else {
                lumpname = "HELP2";
                skullx = 280;
                skully = 185;
            }
        }
        exe_ultimate | exe_chex => {
            lumpname = "HELP1";
        }
        exe_final | exe_final2 => {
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
        row_y(&g.ui.menu.menus[MENU_SOUND], sfx_vol + 1),
        16,
        g.s_sound.sfxVolume,
    );
    draw_thermo(
        g,
        g.ui.menu.menus[MENU_SOUND].x,
        row_y(&g.ui.menu.menus[MENU_SOUND], music_vol + 1),
        16,
        g.s_sound.musicVolume,
    );
}
pub fn m_sound(g: &mut GameState, _choice: usize) {
    setup_next_menu(g, MENU_SOUND);
}
pub fn m_sfx_vol(g: &mut GameState, choice: usize) {
    match choice {
        0 => {
            if g.s_sound.sfxVolume != 0 {
                g.s_sound.sfxVolume -= 1;
            }
        }
        1 if g.s_sound.sfxVolume < 15 => {
            g.s_sound.sfxVolume += 1;
        }
        _ => {}
    }
    set_sfx_volume(g, g.s_sound.sfxVolume * 8);
}
pub fn m_music_vol(g: &mut GameState, choice: usize) {
    match choice {
        0 => {
            if g.s_sound.musicVolume != 0 {
                g.s_sound.musicVolume -= 1;
            }
        }
        1 if g.s_sound.musicVolume < 15 => {
            g.s_sound.musicVolume += 1;
        }
        _ => {}
    }
    s_set_music_volume(g, g.s_sound.musicVolume * 8);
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
    if g.doomstat.gamemode == commercial || g.doomstat.gameversion == exe_chex {
        setup_next_menu(g, MENU_NEW);
    } else {
        setup_next_menu(g, MENU_EPI);
    };
}
pub fn draw_episode(g: &mut GameState) {
    draw_patch_direct(g, 54, 38, w_patch(&g.w_wad, "M_EPISOD"));
}
/// The skills in the order of the "new game" menu.
const MENU_SKILLS: [skill_t; 5] = [sk_baby, sk_easy, sk_medium, sk_hard, sk_nightmare];
pub fn verify_nightmare(g: &mut GameState, key: u8) {
    if key != crate::m_controls::KEY_MENU_CONFIRM {
        return;
    }
    defered_init_new(g, sk_nightmare, g.ui.menu.epi + 1, 1);
    clear_menus(g);
}
pub fn choose_skill(g: &mut GameState, choice: usize) {
    if choice == nightmare {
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
    if g.doomstat.gamemode == shareware && choice != 0 {
        start_message(g, "this is the shareware version of doom.\n\nyou need to order the entire trilogy.\n\npress a key.", None, false);
        setup_next_menu(g, MENU_READ1);
        return;
    }
    if g.doomstat.gamemode == registered && choice > 2 {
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
        row_y(&g.ui.menu.menus[MENU_OPTIONS], detail),
        w_patch(&g.w_wad, DETAILNAMES[g.ui.menu.detailLevel as usize]),
    );
    draw_patch_direct(
        g,
        g.ui.menu.menus[MENU_OPTIONS].x + 120,
        row_y(&g.ui.menu.menus[MENU_OPTIONS], messages),
        w_patch(&g.w_wad, MSGNAMES[g.ui.menu.showMessages as usize]),
    );
    draw_thermo(
        g,
        g.ui.menu.menus[MENU_OPTIONS].x,
        row_y(&g.ui.menu.menus[MENU_OPTIONS], mousesens + 1),
        10,
        g.ui.menu.mouseSensitivity,
    );
    draw_thermo(
        g,
        g.ui.menu.menus[MENU_OPTIONS].x,
        row_y(&g.ui.menu.menus[MENU_OPTIONS], scrnsize + 1),
        9,
        g.ui.menu.screenSize,
    );
}
pub fn m_options(g: &mut GameState, _choice: usize) {
    setup_next_menu(g, MENU_OPTIONS);
}
pub fn change_messages(g: &mut GameState, _choice: usize) {
    g.ui.menu.showMessages = 1 - g.ui.menu.showMessages;
    if g.ui.menu.showMessages == 0 {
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
    g.ui.menu.menus[g.ui.menu.currentMenu].lastOn = g.ui.menu.itemOn;
    clear_menus(g);
    start_title(g);
}
pub fn end_game(g: &mut GameState, _choice: usize) {
    if !g.g_game.usergame {
        start_sound_no_origin(g, sfx_oof);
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
    if g.doomstat.gameversion <= exe_doom_1_9 && g.doomstat.gamemode != commercial {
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
        if g.doomstat.gamemode == commercial {
            start_sound_no_origin(g, QUITSOUNDS2[(g.d_loop.gametic >> 2 & 7) as usize]);
        } else {
            start_sound_no_origin(g, QUITSOUNDS[(g.d_loop.gametic >> 2 & 7) as usize]);
        }
    }
    i_quit(g);
}
fn select_end_message(g: &mut GameState) -> &'static str {
    let endmsg: &[&'static str; 8] = if (if g.doomstat.gamemission == pack_chex {
        doom
    } else if g.doomstat.gamemission == pack_hacx {
        doom2
    } else {
        g.doomstat.gamemission
    }) == doom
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
            if g.ui.menu.mouseSensitivity != 0 {
                g.ui.menu.mouseSensitivity -= 1;
            }
        }
        1 if g.ui.menu.mouseSensitivity < 9 => {
            g.ui.menu.mouseSensitivity += 1;
        }
        _ => {}
    };
}
pub fn change_detail(g: &mut GameState, _choice: usize) {
    g.ui.menu.detailLevel = 1 - g.ui.menu.detailLevel;
    set_view_size(g, g.ui.menu.screenblocks, g.ui.menu.detailLevel);
    if g.ui.menu.detailLevel == 0 {
        g.world.roster.players[g.rules.consoleplayer].message = Some("High detail");
    } else {
        g.world.roster.players[g.rules.consoleplayer].message = Some("Low detail");
    };
}
pub fn size_display(g: &mut GameState, choice: usize) {
    match choice {
        0 => {
            if g.ui.menu.screenSize > 0 {
                g.ui.menu.screenblocks -= 1;
                g.ui.menu.screenSize -= 1;
            }
        }
        1 if g.ui.menu.screenSize < 8 => {
            g.ui.menu.screenblocks += 1;
            g.ui.menu.screenSize += 1;
        }
        _ => {}
    }
    set_view_size(g, g.ui.menu.screenblocks, g.ui.menu.detailLevel);
}
pub fn draw_thermo(g: &mut GameState, x: i32, y: i32, thermWidth: i32, thermDot: i32) {
    let mut xx: i32 = x;
    draw_patch_direct(g, xx, y, w_patch(&g.w_wad, "M_THERML"));
    xx += 8;
    for _ in 0..thermWidth {
        draw_patch_direct(g, xx, y, w_patch(&g.w_wad, "M_THERMM"));
        xx += 8;
    }
    draw_patch_direct(g, xx, y, w_patch(&g.w_wad, "M_THERMR"));
    draw_patch_direct(g, x + 8 + thermDot * 8, y, w_patch(&g.w_wad, "M_THERMO"));
}
pub fn start_message(
    g: &mut GameState,
    string: &str,
    routine: Option<fn(&mut GameState, u8)>,
    input: bool,
) {
    g.ui.menu.messageLastMenuActive = g.ui.menu.menuactive as i32;
    g.ui.menu.messageToPrint = 1;
    g.ui.menu.messageString = string.to_string();
    g.ui.menu.messageRoutine = routine;
    g.ui.menu.messageNeedsInput = input;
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
            && g.ui.menu.messageToPrint != 0
            && g.ui.menu.messageRoutine.is_some_and(|f| {
                ::core::ptr::fn_addr_eq(f, quit_response as fn(&mut GameState, u8))
            })
        {
            quit_response(g, crate::m_controls::KEY_MENU_CONFIRM);
        } else {
            start_sound_no_origin(g, sfx_swtchn);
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
        if crate::m_controls::JOYBMENU >= 0 && buttons & 1 << crate::m_controls::JOYBMENU != 0 {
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
    if g.ui.menu.saveStringEnter != 0 {
        match key {
            KEY_BACKSPACE => {
                if g.ui.menu.saveCharIndex > 0 {
                    g.ui.menu.saveCharIndex -= 1;
                    g.ui.menu.savegamestrings[g.ui.menu.saveSlot]
                        .truncate(g.ui.menu.saveCharIndex as usize);
                }
            }
            KEY_ESCAPE => {
                g.ui.menu.saveStringEnter = 0;
                g.ui.menu.savegamestrings[g.ui.menu.saveSlot] = g.ui.menu.saveOldString.clone();
            }
            KEY_ENTER => {
                g.ui.menu.saveStringEnter = 0;
                if !g.ui.menu.savegamestrings[g.ui.menu.saveSlot].is_empty() {
                    do_save(g, g.ui.menu.saveSlot);
                }
            }
            _ => {
                if crate::i_input::VANILLA_KEYBOARD_MAPPING != 0 {
                    ch = key;
                }
                ch = ch.to_ascii_uppercase();
                // space or a character of the HUD font
                if (b' '..=b'_').contains(&ch)
                    && g.ui.menu.saveCharIndex < SAVESTRINGSIZE - 1
                    && string_width(g, &g.ui.menu.savegamestrings[g.ui.menu.saveSlot].clone())
                        < (SAVESTRINGSIZE - 2) * 8
                {
                    g.ui.menu.saveCharIndex += 1;
                    g.ui.menu.savegamestrings[g.ui.menu.saveSlot].push(char::from(ch));
                }
            }
        }
        return true;
    }
    if g.ui.menu.messageToPrint != 0 {
        if g.ui.menu.messageNeedsInput
            && key != b' '
            && key != KEY_ESCAPE
            && key != crate::m_controls::KEY_MENU_CONFIRM
            && key != crate::m_controls::KEY_MENU_ABORT
        {
            return false;
        }
        g.ui.menu.menuactive = (g.ui.menu.messageLastMenuActive) != 0;
        g.ui.menu.messageToPrint = 0;
        if g.ui.menu.messageRoutine.is_some() {
            g.ui.menu.messageRoutine.expect("non-null function pointer")(g, key);
        }
        g.ui.menu.menuactive = false;
        start_sound_no_origin(g, sfx_swtchx);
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
            start_sound_no_origin(g, sfx_stnmov);
            return true;
        } else if key == crate::m_controls::KEY_MENU_INCSCREEN {
            if g.ui.automap.automapactive || g.ui.hud.chat_on {
                return false;
            }
            size_display(g, 1);
            start_sound_no_origin(g, sfx_stnmov);
            return true;
        } else if key == crate::m_controls::KEY_MENU_HELP {
            start_control_panel(g);
            if g.doomstat.gamemode == retail {
                g.ui.menu.currentMenu = MENU_READ2;
            } else {
                g.ui.menu.currentMenu = MENU_READ1;
            }
            g.ui.menu.itemOn = 0;
            start_sound_no_origin(g, sfx_swtchn);
            return true;
        } else if key == crate::m_controls::KEY_MENU_SAVE {
            start_control_panel(g);
            start_sound_no_origin(g, sfx_swtchn);
            m_save_game(g, 0);
            return true;
        } else if key == crate::m_controls::KEY_MENU_LOAD {
            start_control_panel(g);
            start_sound_no_origin(g, sfx_swtchn);
            m_load_game(g, 0);
            return true;
        } else if key == crate::m_controls::KEY_MENU_VOLUME {
            start_control_panel(g);
            g.ui.menu.currentMenu = MENU_SOUND;
            g.ui.menu.itemOn = sfx_vol;
            start_sound_no_origin(g, sfx_swtchn);
            return true;
        } else if key == crate::m_controls::KEY_MENU_DETAIL {
            change_detail(g, 0);
            start_sound_no_origin(g, sfx_swtchn);
            return true;
        } else if key == crate::m_controls::KEY_MENU_QSAVE {
            start_sound_no_origin(g, sfx_swtchn);
            quick_save(g);
            return true;
        } else if key == crate::m_controls::KEY_MENU_ENDGAME {
            start_sound_no_origin(g, sfx_swtchn);
            end_game(g, 0);
            return true;
        } else if key == crate::m_controls::KEY_MENU_MESSAGES {
            change_messages(g, 0);
            start_sound_no_origin(g, sfx_swtchn);
            return true;
        } else if key == crate::m_controls::KEY_MENU_QLOAD {
            start_sound_no_origin(g, sfx_swtchn);
            quick_load(g);
            return true;
        } else if key == crate::m_controls::KEY_MENU_QUIT {
            start_sound_no_origin(g, sfx_swtchn);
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
            start_sound_no_origin(g, sfx_swtchn);
            return true;
        }
        return false;
    }
    if key == crate::m_controls::KEY_MENU_DOWN {
        loop {
            if g.ui.menu.itemOn as i32 + 1
                > g.ui.menu.menus[g.ui.menu.currentMenu].numitems as i32 - 1
            {
                g.ui.menu.itemOn = 0;
            } else {
                g.ui.menu.itemOn += 1;
            }
            start_sound_no_origin(g, sfx_pstop);
            if g.ui.menu.menus[g.ui.menu.currentMenu].items[g.ui.menu.itemOn].status != -1 {
                break;
            }
        }
        return true;
    } else if key == crate::m_controls::KEY_MENU_UP {
        loop {
            if g.ui.menu.itemOn == 0 {
                g.ui.menu.itemOn = g.ui.menu.menus[g.ui.menu.currentMenu].numitems - 1;
            } else {
                g.ui.menu.itemOn -= 1;
            }
            start_sound_no_origin(g, sfx_pstop);
            if g.ui.menu.menus[g.ui.menu.currentMenu].items[g.ui.menu.itemOn].status != -1 {
                break;
            }
        }
        return true;
    } else if key == crate::m_controls::KEY_MENU_LEFT {
        if g.ui.menu.menus[g.ui.menu.currentMenu].items[g.ui.menu.itemOn]
            .routine
            .is_some()
            && g.ui.menu.menus[g.ui.menu.currentMenu].items[g.ui.menu.itemOn].status == 2
        {
            start_sound_no_origin(g, sfx_stnmov);
            g.ui.menu.menus[g.ui.menu.currentMenu].items[g.ui.menu.itemOn]
                .routine
                .expect("non-null function pointer")(g, 0);
        }
        return true;
    } else if key == crate::m_controls::KEY_MENU_RIGHT {
        if g.ui.menu.menus[g.ui.menu.currentMenu].items[g.ui.menu.itemOn]
            .routine
            .is_some()
            && g.ui.menu.menus[g.ui.menu.currentMenu].items[g.ui.menu.itemOn].status == 2
        {
            start_sound_no_origin(g, sfx_stnmov);
            g.ui.menu.menus[g.ui.menu.currentMenu].items[g.ui.menu.itemOn]
                .routine
                .expect("non-null function pointer")(g, 1);
        }
        return true;
    } else if key == crate::m_controls::KEY_MENU_FORWARD {
        if g.ui.menu.menus[g.ui.menu.currentMenu].items[g.ui.menu.itemOn]
            .routine
            .is_some()
            && g.ui.menu.menus[g.ui.menu.currentMenu].items[g.ui.menu.itemOn].status != 0
        {
            g.ui.menu.menus[g.ui.menu.currentMenu].lastOn = g.ui.menu.itemOn;
            if g.ui.menu.menus[g.ui.menu.currentMenu].items[g.ui.menu.itemOn].status == 2 {
                g.ui.menu.menus[g.ui.menu.currentMenu].items[g.ui.menu.itemOn]
                    .routine
                    .expect("non-null function pointer")(g, 1);
                start_sound_no_origin(g, sfx_stnmov);
            } else {
                g.ui.menu.menus[g.ui.menu.currentMenu].items[g.ui.menu.itemOn]
                    .routine
                    .expect("non-null function pointer")(g, g.ui.menu.itemOn);
                start_sound_no_origin(g, sfx_pistol);
            }
        }
        return true;
    } else if key == crate::m_controls::KEY_MENU_ACTIVATE {
        g.ui.menu.menus[g.ui.menu.currentMenu].lastOn = g.ui.menu.itemOn;
        clear_menus(g);
        start_sound_no_origin(g, sfx_swtchx);
        return true;
    } else if key == crate::m_controls::KEY_MENU_BACK {
        g.ui.menu.menus[g.ui.menu.currentMenu].lastOn = g.ui.menu.itemOn;
        if g.ui.menu.menus[g.ui.menu.currentMenu].prevMenu.is_some() {
            g.ui.menu.currentMenu = g.ui.menu.menus[g.ui.menu.currentMenu].prevMenu.unwrap();
            g.ui.menu.itemOn = g.ui.menu.menus[g.ui.menu.currentMenu].lastOn;
            start_sound_no_origin(g, sfx_swtchn);
        }
        return true;
    } else if ch != 0 || is_null_key(key) {
        let mut i: i32 = g.ui.menu.itemOn as i32 + 1;
        while i < g.ui.menu.menus[g.ui.menu.currentMenu].numitems as i32 {
            if g.ui.menu.menus[g.ui.menu.currentMenu].items[i as usize].alphaKey == ch {
                g.ui.menu.itemOn = i as usize;
                start_sound_no_origin(g, sfx_pstop);
                return true;
            }
            i += 1;
        }
        i = 0;
        while i <= g.ui.menu.itemOn as i32 {
            if g.ui.menu.menus[g.ui.menu.currentMenu].items[i as usize].alphaKey == ch {
                g.ui.menu.itemOn = i as usize;
                start_sound_no_origin(g, sfx_pstop);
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
    g.ui.menu.currentMenu = MENU_MAIN;
    g.ui.menu.itemOn = g.ui.menu.menus[g.ui.menu.currentMenu].lastOn;
}
pub fn m_drawer(g: &mut GameState) {
    let mut x: i32;
    let mut y: i32;

    let _start: i32 = 0;
    g.ui.menu.inhelpscreens = false;
    if g.ui.menu.messageToPrint != 0 {
        let message = g.ui.menu.messageString.clone();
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
    if g.ui.menu.menus[g.ui.menu.currentMenu].routine.is_some() {
        g.ui.menu.menus[g.ui.menu.currentMenu]
            .routine
            .expect("non-null function pointer")(g);
    }
    x = g.ui.menu.menus[g.ui.menu.currentMenu].x;
    y = g.ui.menu.menus[g.ui.menu.currentMenu].y;
    let max: u32 = g.ui.menu.menus[g.ui.menu.currentMenu].numitems as u32;
    for i in 0_u32..max {
        let item_name = g.ui.menu.menus[g.ui.menu.currentMenu].items[i as usize].name;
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
        g.ui.menu.menus[g.ui.menu.currentMenu].y - 5 + g.ui.menu.itemOn as i32 * LINEHEIGHT,
        w_patch(&g.w_wad, SKULLNAME[g.ui.menu.whichSkull]),
    );
}
pub fn clear_menus(g: &mut GameState) {
    g.ui.menu.menuactive = false;
}
pub fn setup_next_menu(g: &mut GameState, menudef: usize) {
    g.ui.menu.currentMenu = menudef;
    g.ui.menu.itemOn = g.ui.menu.menus[g.ui.menu.currentMenu].lastOn;
}
pub fn m_ticker(g: &mut GameState) {
    g.ui.menu.skullAnimCounter -= 1;
    if g.ui.menu.skullAnimCounter <= 0 {
        g.ui.menu.whichSkull ^= 1;
        g.ui.menu.skullAnimCounter = 8;
    }
}
pub fn m_init(g: &mut GameState) {
    g.ui.menu.currentMenu = MENU_MAIN;
    g.ui.menu.menuactive = false;
    g.ui.menu.itemOn = g.ui.menu.menus[g.ui.menu.currentMenu].lastOn;
    g.ui.menu.whichSkull = 0;
    g.ui.menu.skullAnimCounter = 10;
    g.ui.menu.screenSize = g.ui.menu.screenblocks - 3;
    g.ui.menu.messageToPrint = 0;
    g.ui.menu.messageString = String::new();
    g.ui.menu.messageLastMenuActive = g.ui.menu.menuactive as i32;
    g.ui.menu.quickSaveSlot = QuickSlot::Unset;
    match g.doomstat.gamemode {
        commercial => {
            g.ui.menu.menus[MENU_MAIN].items[readthis] = g.ui.menu.menus[MENU_MAIN].items[quitdoom];
            g.ui.menu.menus[MENU_MAIN].numitems -= 1;
            g.ui.menu.menus[MENU_MAIN].y += 8;
            g.ui.menu.menus[MENU_NEW].prevMenu = Some(MENU_MAIN);
        }
        shareware => {}
        _ => {}
    }
    if g.doomstat.gameversion < exe_ultimate {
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

pub struct MMenuState {
    lastx: i32,
    mousex: i32,
    lasty: i32,
    mousey: i32,
    mousewait: i32,
    joywait: i32,
    pub mouseSensitivity: i32,
    pub showMessages: i32,
    pub detailLevel: i32,
    pub screenblocks: i32,
    screenSize: i32,
    quickSaveSlot: QuickSlot,
    messageToPrint: i32,
    messageString: String,
    messageLastMenuActive: i32,
    messageNeedsInput: bool,
    messageRoutine: Option<fn(&mut GameState, u8) -> ()>,

    saveStringEnter: i32,
    saveSlot: usize,
    saveCharIndex: i32,
    saveOldString: String,
    pub inhelpscreens: bool,
    pub menuactive: bool,
    savegamestrings: [String; 10],
    itemOn: usize,
    skullAnimCounter: i32,
    whichSkull: usize,

    currentMenu: usize,
    menus: Vec<menu_t>,
    epi: usize,
}
impl MMenuState {
    pub const fn new() -> Self {
        Self {
            lastx: 0,
            mousex: 0,
            lasty: 0,
            mousey: 0,
            mousewait: 0,
            joywait: 0,
            mouseSensitivity: 5,
            showMessages: 1,
            detailLevel: 0,
            screenblocks: 10,
            screenSize: 0,
            quickSaveSlot: QuickSlot::Slot(0),
            messageToPrint: 0,
            messageString: String::new(),
            messageLastMenuActive: 0,
            messageNeedsInput: false,
            messageRoutine: None,

            saveStringEnter: 0,
            saveSlot: 0,
            saveCharIndex: 0,
            saveOldString: String::new(),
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
            itemOn: 0,
            skullAnimCounter: 0,
            whichSkull: 0,

            currentMenu: 0,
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

pub static GAMMAMSG: [&'static str; 5] = [GAMMALVL0, GAMMALVL1, GAMMALVL2, GAMMALVL3, GAMMALVL4];
pub static SKULLNAME: [&'static str; 2] = ["M_SKULL1", "M_SKULL2"];
pub static DETAILNAMES: [&'static str; 2] = ["M_GDHIGH", "M_GDLOW"];
pub static MSGNAMES: [&'static str; 2] = ["M_MSGOFF", "M_MSGON"];
pub static QUITSOUNDS: [sfxenum_t; 8] = [
    sfx_pldeth, sfx_dmpain, sfx_popain, sfx_slop, sfx_telept, sfx_posit1, sfx_posit3, sfx_sgtatk,
];
pub static QUITSOUNDS2: [sfxenum_t; 8] = [
    sfx_vilact, sfx_getpow, sfx_boscub, sfx_slop, sfx_skeswg, sfx_kntdth, sfx_bspact, sfx_sgtatk,
];
