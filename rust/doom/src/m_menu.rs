#![forbid(unsafe_code)]
//! Main menu, load/save menus, options and message dialogs (C: m_menu.c).
use crate::src::d_main::D_StartTitle;
use crate::src::g_game::{G_DeferedInitNew, G_LoadGame, G_SaveGame, G_ScreenShot};
use crate::src::i_system::{I_Error, I_Quit};
use crate::src::i_timer::{I_GetTime, I_WaitVBL};
use crate::src::i_video::I_SetPaletteBytes;
#[allow(unused_imports)]
use crate::src::w_wad::{
    patch_height, patch_leftoffset, patch_topoffset, patch_width, PatchH, W_Patch, W_PatchNum,
};
use crate::types::*;

use crate::src::game::GameState;
use crate::src::p_saveg::P_SaveGameFile;
use crate::src::r_main::R_SetViewSize;
use crate::src::s_sound::{S_SetMusicVolume, S_SetSfxVolume, S_StartSoundNoOrigin};
use crate::src::v_video::V_DrawPatchDirect;
use crate::src::w_wad::W_LumpVecName;
pub const MENU_MAIN: usize = 0;
pub const MENU_EPI: usize = 1;
pub const MENU_NEW: usize = 2;
pub const MENU_OPTIONS: usize = 3;
pub const MENU_READ1: usize = 4;
pub const MENU_READ2: usize = 5;
pub const MENU_SOUND: usize = 6;
pub const MENU_LOAD: usize = 7;
pub const MENU_SAVE: usize = 8;
pub const KEY_ENTER: i32 = 13;
pub const KEY_BACKSPACE: i32 = 127;
fn MainMenu() -> [menuitem_t; 6] {
    [
        menuitem_t {
            status: 1_i16,
            name: *b"M_NGAME\0\0\0",
            routine: Some(M_NewGame),
            alphaKey: 'n' as i32 as i8,
        },
        menuitem_t {
            status: 1_i16,
            name: *b"M_OPTION\0\0",
            routine: Some(M_Options),
            alphaKey: 'o' as i32 as i8,
        },
        menuitem_t {
            status: 1_i16,
            name: *b"M_LOADG\0\0\0",
            routine: Some(M_LoadGame),
            alphaKey: 'l' as i32 as i8,
        },
        menuitem_t {
            status: 1_i16,
            name: *b"M_SAVEG\0\0\0",
            routine: Some(M_SaveGame),
            alphaKey: 's' as i32 as i8,
        },
        menuitem_t {
            status: 1_i16,
            name: *b"M_RDTHIS\0\0",
            routine: Some(M_ReadThis),
            alphaKey: 'r' as i32 as i8,
        },
        menuitem_t {
            status: 1_i16,
            name: *b"M_QUITG\0\0\0",
            routine: Some(M_QuitDOOM),
            alphaKey: 'q' as i32 as i8,
        },
    ]
}
fn MainDef() -> menu_t {
    menu_s {
        numitems: main_end as i32 as i16,
        prevMenu: None,
        items: MainMenu().to_vec(),
        routine: Some(M_DrawMainMenu),
        x: 97_i16,
        y: 64_i16,
        lastOn: 0_i16,
    }
}
fn EpisodeMenu() -> [menuitem_t; 4] {
    [
        menuitem_t {
            status: 1_i16,
            name: *b"M_EPI1\0\0\0\0",
            routine: Some(M_Episode),
            alphaKey: 'k' as i32 as i8,
        },
        menuitem_t {
            status: 1_i16,
            name: *b"M_EPI2\0\0\0\0",
            routine: Some(M_Episode),
            alphaKey: 't' as i32 as i8,
        },
        menuitem_t {
            status: 1_i16,
            name: *b"M_EPI3\0\0\0\0",
            routine: Some(M_Episode),
            alphaKey: 'i' as i32 as i8,
        },
        menuitem_t {
            status: 1_i16,
            name: *b"M_EPI4\0\0\0\0",
            routine: Some(M_Episode),
            alphaKey: 't' as i32 as i8,
        },
    ]
}
fn EpiDef() -> menu_t {
    menu_s {
        numitems: ep_end as i32 as i16,
        prevMenu: Some(MENU_MAIN),
        items: EpisodeMenu().to_vec(),
        routine: Some(M_DrawEpisode),
        x: 48_i16,
        y: 63_i16,
        lastOn: ep1 as i32 as i16,
    }
}
fn NewGameMenu() -> [menuitem_t; 5] {
    [
        menuitem_t {
            status: 1_i16,
            name: *b"M_JKILL\0\0\0",
            routine: Some(M_ChooseSkill),
            alphaKey: 'i' as i32 as i8,
        },
        menuitem_t {
            status: 1_i16,
            name: *b"M_ROUGH\0\0\0",
            routine: Some(M_ChooseSkill),
            alphaKey: 'h' as i32 as i8,
        },
        menuitem_t {
            status: 1_i16,
            name: *b"M_HURT\0\0\0\0",
            routine: Some(M_ChooseSkill),
            alphaKey: 'h' as i32 as i8,
        },
        menuitem_t {
            status: 1_i16,
            name: *b"M_ULTRA\0\0\0",
            routine: Some(M_ChooseSkill),
            alphaKey: 'u' as i32 as i8,
        },
        menuitem_t {
            status: 1_i16,
            name: *b"M_NMARE\0\0\0",
            routine: Some(M_ChooseSkill),
            alphaKey: 'n' as i32 as i8,
        },
    ]
}
fn NewDef() -> menu_t {
    menu_s {
        numitems: newg_end as i32 as i16,
        prevMenu: Some(MENU_EPI),
        items: NewGameMenu().to_vec(),
        routine: Some(M_DrawNewGame),
        x: 48_i16,
        y: 63_i16,
        lastOn: hurtme as i32 as i16,
    }
}
fn OptionsMenu() -> [menuitem_t; 8] {
    [
        menuitem_t {
            status: 1_i16,
            name: *b"M_ENDGAM\0\0",
            routine: Some(M_EndGame),
            alphaKey: 'e' as i32 as i8,
        },
        menuitem_t {
            status: 1_i16,
            name: *b"M_MESSG\0\0\0",
            routine: Some(M_ChangeMessages),
            alphaKey: 'm' as i32 as i8,
        },
        menuitem_t {
            status: 1_i16,
            name: *b"M_DETAIL\0\0",
            routine: Some(M_ChangeDetail),
            alphaKey: 'g' as i32 as i8,
        },
        menuitem_t {
            status: 2_i16,
            name: *b"M_SCRNSZ\0\0",
            routine: Some(M_SizeDisplay),
            alphaKey: 's' as i32 as i8,
        },
        menuitem_t {
            status: -1_i16,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: None,
            alphaKey: '\0' as i32 as i8,
        },
        menuitem_t {
            status: 2_i16,
            name: *b"M_MSENS\0\0\0",
            routine: Some(M_ChangeSensitivity),
            alphaKey: 'm' as i32 as i8,
        },
        menuitem_t {
            status: -1_i16,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: None,
            alphaKey: '\0' as i32 as i8,
        },
        menuitem_t {
            status: 1_i16,
            name: *b"M_SVOL\0\0\0\0",
            routine: Some(M_Sound),
            alphaKey: 's' as i32 as i8,
        },
    ]
}
fn OptionsDef() -> menu_t {
    menu_s {
        numitems: opt_end as i32 as i16,
        prevMenu: Some(MENU_MAIN),
        items: OptionsMenu().to_vec(),
        routine: Some(M_DrawOptions),
        x: 60_i16,
        y: 37_i16,
        lastOn: 0_i16,
    }
}
fn ReadMenu1() -> [menuitem_t; 1] {
    [menuitem_t {
        status: 1_i16,
        name: *b"\0\0\0\0\0\0\0\0\0\0",
        routine: Some(M_ReadThis2),
        alphaKey: 0_i8,
    }]
}
fn ReadDef1() -> menu_t {
    menu_s {
        numitems: read1_end as i32 as i16,
        prevMenu: Some(MENU_MAIN),
        items: ReadMenu1().to_vec(),
        routine: Some(M_DrawReadThis1),
        x: 280_i16,
        y: 185_i16,
        lastOn: 0_i16,
    }
}
fn ReadMenu2() -> [menuitem_t; 1] {
    [menuitem_t {
        status: 1_i16,
        name: *b"\0\0\0\0\0\0\0\0\0\0",
        routine: Some(M_FinishReadThis),
        alphaKey: 0_i8,
    }]
}
fn ReadDef2() -> menu_t {
    menu_s {
        numitems: read2_end as i32 as i16,
        prevMenu: Some(MENU_READ1),
        items: ReadMenu2().to_vec(),
        routine: Some(M_DrawReadThis2),
        x: 330_i16,
        y: 175_i16,
        lastOn: 0_i16,
    }
}
fn SoundMenu() -> [menuitem_t; 4] {
    [
        menuitem_t {
            status: 2_i16,
            name: *b"M_SFXVOL\0\0",
            routine: Some(M_SfxVol),
            alphaKey: 's' as i32 as i8,
        },
        menuitem_t {
            status: -1_i16,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: None,
            alphaKey: '\0' as i32 as i8,
        },
        menuitem_t {
            status: 2_i16,
            name: *b"M_MUSVOL\0\0",
            routine: Some(M_MusicVol),
            alphaKey: 'm' as i32 as i8,
        },
        menuitem_t {
            status: -1_i16,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: None,
            alphaKey: '\0' as i32 as i8,
        },
    ]
}
fn SoundDef() -> menu_t {
    menu_s {
        numitems: sound_end as i32 as i16,
        prevMenu: Some(MENU_OPTIONS),
        items: SoundMenu().to_vec(),
        routine: Some(M_DrawSound),
        x: 80_i16,
        y: 64_i16,
        lastOn: 0_i16,
    }
}
fn LoadMenu() -> [menuitem_t; 6] {
    [
        menuitem_t {
            status: 1_i16,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(M_LoadSelect),
            alphaKey: '1' as i32 as i8,
        },
        menuitem_t {
            status: 1_i16,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(M_LoadSelect),
            alphaKey: '2' as i32 as i8,
        },
        menuitem_t {
            status: 1_i16,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(M_LoadSelect),
            alphaKey: '3' as i32 as i8,
        },
        menuitem_t {
            status: 1_i16,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(M_LoadSelect),
            alphaKey: '4' as i32 as i8,
        },
        menuitem_t {
            status: 1_i16,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(M_LoadSelect),
            alphaKey: '5' as i32 as i8,
        },
        menuitem_t {
            status: 1_i16,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(M_LoadSelect),
            alphaKey: '6' as i32 as i8,
        },
    ]
}
fn LoadDef() -> menu_t {
    menu_s {
        numitems: load_end as i32 as i16,
        prevMenu: Some(MENU_MAIN),
        items: LoadMenu().to_vec(),
        routine: Some(M_DrawLoad),
        x: 80_i16,
        y: 54_i16,
        lastOn: 0_i16,
    }
}
fn SaveMenu() -> [menuitem_t; 6] {
    [
        menuitem_t {
            status: 1_i16,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(M_SaveSelect),
            alphaKey: '1' as i32 as i8,
        },
        menuitem_t {
            status: 1_i16,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(M_SaveSelect),
            alphaKey: '2' as i32 as i8,
        },
        menuitem_t {
            status: 1_i16,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(M_SaveSelect),
            alphaKey: '3' as i32 as i8,
        },
        menuitem_t {
            status: 1_i16,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(M_SaveSelect),
            alphaKey: '4' as i32 as i8,
        },
        menuitem_t {
            status: 1_i16,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(M_SaveSelect),
            alphaKey: '5' as i32 as i8,
        },
        menuitem_t {
            status: 1_i16,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(M_SaveSelect),
            alphaKey: '6' as i32 as i8,
        },
    ]
}
fn SaveDef() -> menu_t {
    menu_s {
        numitems: load_end as i32 as i16,
        prevMenu: Some(MENU_MAIN),
        items: SaveMenu().to_vec(),
        routine: Some(M_DrawSave),
        x: 80_i16,
        y: 54_i16,
        lastOn: 0_i16,
    }
}
pub fn M_ReadSaveStrings(g: &mut GameState) {
    let mut i: i32 = 0;
    while i < load_end as i32 {
        let name = P_SaveGameFile(g, i);
        match ::std::fs::File::open(&name) {
            Err(_) => {
                g.m_menu.savegamestrings[i as usize] = String::from(EMPTYSTRING);
                g.m_menu.menus[MENU_LOAD].items[i as usize].status = 0_i16;
            }
            Ok(mut f) => {
                use ::std::io::Read;
                let mut dst = [0u8; SAVESTRINGSIZE as usize];
                let mut total = 0;
                while total < dst.len() {
                    match f.read(&mut dst[total..]) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => total += n,
                    }
                }
                let n = dst.iter().position(|&c| c == 0).unwrap_or(dst.len());
                g.m_menu.savegamestrings[i as usize] = dst[..n]
                    .iter()
                    .map(|&c| if c < 128 { c as char } else { '?' })
                    .collect();
                g.m_menu.menus[MENU_LOAD].items[i as usize].status = 1_i16;
            }
        }
        i += 1;
    }
}
pub fn M_DrawLoad(g: &mut GameState) {
    let mut i: i32 = 0;
    {
        let __a2 = W_Patch(g, "M_LOADG");
        V_DrawPatchDirect(g, 72, 28, __a2);
    };
    i = 0;
    while i < load_end as i32 {
        M_DrawSaveLoadBorder(
            g,
            g.m_menu.menus[MENU_LOAD].x as i32,
            g.m_menu.menus[MENU_LOAD].y as i32 + LINEHEIGHT * i,
        );
        {
            let __a0 = g.m_menu.menus[MENU_LOAD].x as i32;
            let __a1 = g.m_menu.menus[MENU_LOAD].y as i32 + LINEHEIGHT * i;
            let __a2 = &g.m_menu.savegamestrings[i as usize].clone();
            M_WriteText(g, __a0, __a1, __a2);
        };
        i += 1;
    }
}
pub fn M_DrawSaveLoadBorder(g: &mut GameState, mut x: i32, y: i32) {
    let mut i: i32 = 0;
    {
        let __a2 = W_Patch(g, "M_LSLEFT");
        V_DrawPatchDirect(g, x - 8, y + 7, __a2);
    };
    i = 0;
    while i < 24 {
        {
            let __a2 = W_Patch(g, "M_LSCNTR");
            V_DrawPatchDirect(g, x, y + 7, __a2);
        };
        x += 8;
        i += 1;
    }
    {
        let __a2 = W_Patch(g, "M_LSRGHT");
        V_DrawPatchDirect(g, x, y + 7, __a2);
    };
}
pub fn M_LoadSelect(g: &mut GameState, choice: i32) {
    let name = P_SaveGameFile(g, choice);
    G_LoadGame(g, &name);
    M_ClearMenus(g);
}
pub fn M_LoadGame(g: &mut GameState, _choice: i32) {
    if g.g_game.netgame {
        M_StartMessage(
            g,
            "you can't do load while in a net game!\n\npress a key.",
            None,
            false,
        );
        return;
    }
    M_SetupNextMenu(g, MENU_LOAD);
    M_ReadSaveStrings(g);
}
pub fn M_DrawSave(g: &mut GameState) {
    let mut i: i32 = 0;
    {
        let __a2 = W_Patch(g, "M_SAVEG");
        V_DrawPatchDirect(g, 72, 28, __a2);
    };
    i = 0;
    while i < load_end as i32 {
        M_DrawSaveLoadBorder(
            g,
            g.m_menu.menus[MENU_LOAD].x as i32,
            g.m_menu.menus[MENU_LOAD].y as i32 + LINEHEIGHT * i,
        );
        {
            let __a0 = g.m_menu.menus[MENU_LOAD].x as i32;
            let __a1 = g.m_menu.menus[MENU_LOAD].y as i32 + LINEHEIGHT * i;
            let __a2 = &g.m_menu.savegamestrings[i as usize].clone();
            M_WriteText(g, __a0, __a1, __a2);
        };
        i += 1;
    }
    if g.m_menu.saveStringEnter != 0 {
        i = {
            let __a0 = &g.m_menu.savegamestrings[g.m_menu.saveSlot as usize].clone();
            M_StringWidth(g, __a0)
        };
        {
            let __a0 = g.m_menu.menus[MENU_LOAD].x as i32 + i;
            let __a1 = g.m_menu.menus[MENU_LOAD].y as i32 + LINEHEIGHT * g.m_menu.saveSlot;
            M_WriteText(g, __a0, __a1, "_");
        };
    }
}
pub fn M_DoSave(g: &mut GameState, slot: i32) {
    {
        let __a1 = &g.m_menu.savegamestrings[slot as usize].clone();
        G_SaveGame(g, slot, __a1);
    };
    M_ClearMenus(g);
    if g.m_menu.quickSaveSlot == -2 {
        g.m_menu.quickSaveSlot = slot;
    }
}
pub fn M_SaveSelect(g: &mut GameState, choice: i32) {
    g.m_menu.saveStringEnter = 1;
    g.m_menu.saveSlot = choice;
    g.m_menu.saveOldString = g.m_menu.savegamestrings[choice as usize].clone();
    if g.m_menu.savegamestrings[choice as usize] == EMPTYSTRING {
        g.m_menu.savegamestrings[choice as usize].clear();
    }
    g.m_menu.saveCharIndex = g.m_menu.savegamestrings[choice as usize].len() as i32;
}
pub fn M_SaveGame(g: &mut GameState, _choice: i32) {
    if !g.g_game.usergame {
        M_StartMessage(
            g,
            "you can't save if you aren't playing!\n\npress a key.",
            None,
            false,
        );
        return;
    }
    if g.g_game.gamestate != GS_LEVEL as i32 as u32 {
        return;
    }
    M_SetupNextMenu(g, MENU_SAVE);
    M_ReadSaveStrings(g);
}
pub fn M_QuickSaveResponse(g: &mut GameState, key: i32) {
    if key == g.m_controls.key_menu_confirm {
        {
            let __a0 = g.m_menu.quickSaveSlot;
            M_DoSave(g, __a0);
        };
        S_StartSoundNoOrigin(g, sfx_swtchx as i32);
    }
}
pub fn M_QuickSave(g: &mut GameState) {
    if !g.g_game.usergame {
        S_StartSoundNoOrigin(g, sfx_oof as i32);
        return;
    }
    if g.g_game.gamestate != GS_LEVEL as i32 as u32 {
        return;
    }
    if g.m_menu.quickSaveSlot < 0 {
        M_StartControlPanel(g);
        M_ReadSaveStrings(g);
        M_SetupNextMenu(g, MENU_SAVE);
        g.m_menu.quickSaveSlot = -2;
        return;
    }
    let tempstring = ::std::format!(
        "quicksave over your game named\n\n'{}'?\n\npress y or n.",
        g.m_menu.savegamestrings[g.m_menu.quickSaveSlot as usize]
    );
    let tempstring = &tempstring[..tempstring.len().min(79)];
    {
        M_StartMessage(g, tempstring, Some(M_QuickSaveResponse), true);
    };
}
pub fn M_QuickLoadResponse(g: &mut GameState, key: i32) {
    if key == g.m_controls.key_menu_confirm {
        {
            let __a0 = g.m_menu.quickSaveSlot;
            M_LoadSelect(g, __a0);
        };
        S_StartSoundNoOrigin(g, sfx_swtchx as i32);
    }
}
pub fn M_QuickLoad(g: &mut GameState) {
    if g.g_game.netgame {
        M_StartMessage(
            g,
            "you can't quickload during a netgame!\n\npress a key.",
            None,
            false,
        );
        return;
    }
    if g.m_menu.quickSaveSlot < 0 {
        M_StartMessage(
            g,
            "you haven't picked a quicksave slot yet!\n\npress a key.",
            None,
            false,
        );
        return;
    }
    let tempstring = ::std::format!(
        "do you want to quickload the game named\n\n'{}'?\n\npress y or n.",
        g.m_menu.savegamestrings[g.m_menu.quickSaveSlot as usize]
    );
    let tempstring = &tempstring[..tempstring.len().min(79)];
    {
        M_StartMessage(g, tempstring, Some(M_QuickLoadResponse), true);
    };
}
pub fn M_DrawReadThis1(g: &mut GameState) {
    let mut lumpname: &str = "CREDIT";
    let mut skullx: i32 = 330;
    let mut skully: i32 = 175;
    g.m_menu.inhelpscreens = true;
    match g.doomstat.gameversion {
        1..=5 => {
            if g.doomstat.gamemode == commercial as i32 as u32 {
                lumpname = "HELP";
                skullx = 330;
                skully = 165;
            } else {
                lumpname = "HELP2";
                skullx = 280;
                skully = 185;
            }
        }
        6 | 9 => {
            lumpname = "HELP1";
        }
        7 | 8 => {
            lumpname = "HELP";
        }
        _ => {
            I_Error(g, "Unhandled game version");
        }
    }
    {
        let __a2 = W_Patch(g, lumpname);
        V_DrawPatchDirect(g, 0, 0, __a2);
    };
    g.m_menu.menus[MENU_READ1].x = skullx as i16;
    g.m_menu.menus[MENU_READ1].y = skully as i16;
}
pub fn M_DrawReadThis2(g: &mut GameState) {
    g.m_menu.inhelpscreens = true;
    {
        let __a2 = W_Patch(g, "HELP1");
        V_DrawPatchDirect(g, 0, 0, __a2);
    };
}
pub fn M_DrawSound(g: &mut GameState) {
    {
        let __a2 = W_Patch(g, "M_SVOL");
        V_DrawPatchDirect(g, 60, 38, __a2);
    };
    {
        let __a0 = g.m_menu.menus[MENU_SOUND].x as i32;
        let __a1 = g.m_menu.menus[MENU_SOUND].y as i32 + LINEHEIGHT * (sfx_vol as i32 + 1);
        let __a3 = g.s_sound.sfxVolume;
        M_DrawThermo(g, __a0, __a1, 16, __a3);
    };
    {
        let __a0 = g.m_menu.menus[MENU_SOUND].x as i32;
        let __a1 = g.m_menu.menus[MENU_SOUND].y as i32 + LINEHEIGHT * (music_vol as i32 + 1);
        let __a3 = g.s_sound.musicVolume;
        M_DrawThermo(g, __a0, __a1, 16, __a3);
    };
}
pub fn M_Sound(g: &mut GameState, _choice: i32) {
    M_SetupNextMenu(g, MENU_SOUND);
}
pub fn M_SfxVol(g: &mut GameState, choice: i32) {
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
    {
        let __a0 = g.s_sound.sfxVolume * 8;
        S_SetSfxVolume(g, __a0);
    };
}
pub fn M_MusicVol(g: &mut GameState, choice: i32) {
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
    {
        let __a0 = g.s_sound.musicVolume * 8;
        S_SetMusicVolume(g, __a0);
    };
}
pub fn M_DrawMainMenu(g: &mut GameState) {
    {
        let __a2 = W_Patch(g, "M_DOOM");
        V_DrawPatchDirect(g, 94, 2, __a2);
    };
}
pub fn M_DrawNewGame(g: &mut GameState) {
    {
        let __a2 = W_Patch(g, "M_NEWG");
        V_DrawPatchDirect(g, 96, 14, __a2);
    };
    {
        let __a2 = W_Patch(g, "M_SKILL");
        V_DrawPatchDirect(g, 54, 38, __a2);
    };
}
pub fn M_NewGame(g: &mut GameState, _choice: i32) {
    if g.g_game.netgame && !g.g_game.demoplayback {
        M_StartMessage(
            g,
            "you can't start a new game\nwhile in a network game.\n\npress a key.",
            None,
            false,
        );
        return;
    }
    if g.doomstat.gamemode == commercial as i32 as u32
        || g.doomstat.gameversion == exe_chex as i32 as u32
    {
        M_SetupNextMenu(g, MENU_NEW);
    } else {
        M_SetupNextMenu(g, MENU_EPI);
    };
}
pub fn M_DrawEpisode(g: &mut GameState) {
    {
        let __a2 = W_Patch(g, "M_EPISOD");
        V_DrawPatchDirect(g, 54, 38, __a2);
    };
}
pub fn M_VerifyNightmare(g: &mut GameState, key: i32) {
    if key != g.m_controls.key_menu_confirm {
        return;
    }
    {
        let __a1 = g.m_menu.epi + 1;
        G_DeferedInitNew(g, nightmare as i32, __a1, 1);
    };
    M_ClearMenus(g);
}
pub fn M_ChooseSkill(g: &mut GameState, choice: i32) {
    if choice == nightmare as i32 {
        M_StartMessage(
            g,
            "are you sure? this skill level\nisn't even remotely fair.\n\npress y or n.",
            Some(M_VerifyNightmare),
            true,
        );
        return;
    }
    {
        let __a1 = g.m_menu.epi + 1;
        G_DeferedInitNew(g, choice, __a1, 1);
    };
    M_ClearMenus(g);
}
pub fn M_Episode(g: &mut GameState, choice: i32) {
    if g.doomstat.gamemode == shareware as i32 as u32 && choice != 0 {
        M_StartMessage(g, "this is the shareware version of doom.\n\nyou need to order the entire trilogy.\n\npress a key.", None, false);
        M_SetupNextMenu(g, MENU_READ1);
        return;
    }
    if g.doomstat.gamemode == registered as i32 as u32 && choice > 2 {
        eprintln!("M_Episode: 4th episode requires UltimateDOOM");
    }
    g.m_menu.epi = choice;
    M_SetupNextMenu(g, MENU_NEW);
}
pub fn M_DrawOptions(g: &mut GameState) {
    {
        let __a2 = W_Patch(g, "M_OPTTTL");
        V_DrawPatchDirect(g, 108, 15, __a2);
    };
    {
        let __a0 = g.m_menu.menus[MENU_OPTIONS].x as i32 + 175;
        let __a1 = g.m_menu.menus[MENU_OPTIONS].y as i32 + LINEHEIGHT * detail as i32;
        let __a2 = {
            let __a0 = g.m_menu.detailNames[g.m_menu.detailLevel as usize];
            W_Patch(g, __a0)
        };
        V_DrawPatchDirect(g, __a0, __a1, __a2);
    };
    {
        let __a0 = g.m_menu.menus[MENU_OPTIONS].x as i32 + 120;
        let __a1 = g.m_menu.menus[MENU_OPTIONS].y as i32 + LINEHEIGHT * messages as i32;
        let __a2 = {
            let __a0 = g.m_menu.msgNames[g.m_menu.showMessages as usize];
            W_Patch(g, __a0)
        };
        V_DrawPatchDirect(g, __a0, __a1, __a2);
    };
    {
        let __a0 = g.m_menu.menus[MENU_OPTIONS].x as i32;
        let __a1 = g.m_menu.menus[MENU_OPTIONS].y as i32 + LINEHEIGHT * (mousesens as i32 + 1);
        let __a3 = g.m_menu.mouseSensitivity;
        M_DrawThermo(g, __a0, __a1, 10, __a3);
    };
    {
        let __a0 = g.m_menu.menus[MENU_OPTIONS].x as i32;
        let __a1 = g.m_menu.menus[MENU_OPTIONS].y as i32 + LINEHEIGHT * (scrnsize as i32 + 1);
        let __a3 = g.m_menu.screenSize;
        M_DrawThermo(g, __a0, __a1, 9, __a3);
    };
}
pub fn M_Options(g: &mut GameState, _choice: i32) {
    M_SetupNextMenu(g, MENU_OPTIONS);
}
pub fn M_ChangeMessages(g: &mut GameState, _choice: i32) {
    g.m_menu.showMessages = 1 - g.m_menu.showMessages;
    if g.m_menu.showMessages == 0 {
        g.g_game.players[g.g_game.consoleplayer as usize].message = Some("Messages OFF");
    } else {
        g.g_game.players[g.g_game.consoleplayer as usize].message = Some("Messages ON");
    }
    g.hu_stuff.message_dontfuckwithme = true;
}
pub fn M_EndGameResponse(g: &mut GameState, key: i32) {
    if key != g.m_controls.key_menu_confirm {
        return;
    }
    g.m_menu.menus[g.m_menu.currentMenu].lastOn = g.m_menu.itemOn;
    M_ClearMenus(g);
    D_StartTitle(g);
}
pub fn M_EndGame(g: &mut GameState, _choice: i32) {
    if !g.g_game.usergame {
        S_StartSoundNoOrigin(g, sfx_oof as i32);
        return;
    }
    if g.g_game.netgame {
        M_StartMessage(g, "you can't end a netgame!\n\npress a key.", None, false);
        return;
    }
    M_StartMessage(
        g,
        "are you sure you want to end the game?\n\npress y or n.",
        Some(M_EndGameResponse),
        true,
    );
}
pub fn M_ReadThis(g: &mut GameState, _choice: i32) {
    M_SetupNextMenu(g, MENU_READ1);
}
pub fn M_ReadThis2(g: &mut GameState, _choice: i32) {
    if g.doomstat.gameversion <= exe_doom_1_9 as i32 as u32
        && g.doomstat.gamemode != commercial as i32 as u32
    {
        M_SetupNextMenu(g, MENU_READ2);
    } else {
        M_FinishReadThis(g, 0);
    };
}
pub fn M_FinishReadThis(g: &mut GameState, _choice: i32) {
    M_SetupNextMenu(g, MENU_MAIN);
}
pub fn M_QuitResponse(g: &mut GameState, key: i32) {
    if key != g.m_controls.key_menu_confirm {
        return;
    }
    if !g.g_game.netgame {
        if g.doomstat.gamemode == commercial as i32 as u32 {
            {
                let __a1 = g.m_menu.quitsounds2[(g.d_loop.gametic >> 2 & 7) as usize];
                S_StartSoundNoOrigin(g, __a1);
            };
        } else {
            {
                let __a1 = g.m_menu.quitsounds[(g.d_loop.gametic >> 2 & 7) as usize];
                S_StartSoundNoOrigin(g, __a1);
            };
        }
        I_WaitVBL(105);
    }
    I_Quit(g);
}
fn M_SelectEndMessage(g: &mut GameState) -> &'static str {
    let endmsg: &[&'static str; 8] = if (if g.doomstat.gamemission == pack_chex as i32 as u32 {
        doom as i32 as u32
    } else if g.doomstat.gamemission == pack_hacx as i32 as u32 {
        doom2 as i32 as u32
    } else {
        g.doomstat.gamemission
    }) == doom as i32 as u32
    {
        &g.dstrings.doom1_endmsg
    } else {
        &g.dstrings.doom2_endmsg
    };
    endmsg[(g.d_loop.gametic % NUM_QUITMESSAGES) as usize]
}
pub fn M_QuitDOOM(g: &mut GameState, _choice: i32) {
    let endstring = ::std::format!("{}\n\n(press y to quit to dos.)", M_SelectEndMessage(g));
    {
        M_StartMessage(g, &endstring, Some(M_QuitResponse), true);
    };
}
pub fn M_ChangeSensitivity(g: &mut GameState, choice: i32) {
    match choice {
        0 => {
            if g.m_menu.mouseSensitivity != 0 {
                g.m_menu.mouseSensitivity -= 1;
            }
        }
        1 if g.m_menu.mouseSensitivity < 9 => {
            g.m_menu.mouseSensitivity += 1;
        }
        _ => {}
    };
}
pub fn M_ChangeDetail(g: &mut GameState, _choice: i32) {
    g.m_menu.detailLevel = 1 - g.m_menu.detailLevel;
    {
        let __a0 = g.m_menu.screenblocks;
        let __a1 = g.m_menu.detailLevel;
        R_SetViewSize(g, __a0, __a1);
    };
    if g.m_menu.detailLevel == 0 {
        g.g_game.players[g.g_game.consoleplayer as usize].message = Some("High detail");
    } else {
        g.g_game.players[g.g_game.consoleplayer as usize].message = Some("Low detail");
    };
}
pub fn M_SizeDisplay(g: &mut GameState, choice: i32) {
    match choice {
        0 => {
            if g.m_menu.screenSize > 0 {
                g.m_menu.screenblocks -= 1;
                g.m_menu.screenSize -= 1;
            }
        }
        1 if g.m_menu.screenSize < 8 => {
            g.m_menu.screenblocks += 1;
            g.m_menu.screenSize += 1;
        }
        _ => {}
    }
    {
        let __a0 = g.m_menu.screenblocks;
        let __a1 = g.m_menu.detailLevel;
        R_SetViewSize(g, __a0, __a1);
    };
}
pub fn M_DrawThermo(g: &mut GameState, x: i32, y: i32, thermWidth: i32, thermDot: i32) {
    let mut xx: i32 = 0;
    let mut i: i32 = 0;
    xx = x;
    {
        let __a2 = W_Patch(g, "M_THERML");
        V_DrawPatchDirect(g, xx, y, __a2);
    };
    xx += 8;
    i = 0;
    while i < thermWidth {
        {
            let __a2 = W_Patch(g, "M_THERMM");
            V_DrawPatchDirect(g, xx, y, __a2);
        };
        xx += 8;
        i += 1;
    }
    {
        let __a2 = W_Patch(g, "M_THERMR");
        V_DrawPatchDirect(g, xx, y, __a2);
    };
    {
        let __a2 = W_Patch(g, "M_THERMO");
        V_DrawPatchDirect(g, x + 8 + thermDot * 8, y, __a2);
    };
}
pub fn M_StartMessage(
    g: &mut GameState,
    string: &str,
    routine: Option<fn(&mut GameState, i32)>,
    input: bool,
) {
    g.m_menu.messageLastMenuActive = g.m_menu.menuactive as i32;
    g.m_menu.messageToPrint = 1;
    g.m_menu.messageString = string.to_string();
    g.m_menu.messageRoutine = routine;
    g.m_menu.messageNeedsInput = input;
    g.m_menu.menuactive = true;
}
pub fn M_StringWidth(g: &mut GameState, string: &str) -> i32 {
    let mut w: i32 = 0;
    for b in string.bytes() {
        let c = crate::src::cstr::toupper(b as i32) - HU_FONTSTART;
        if !(0..HU_FONTSIZE).contains(&c) {
            w += 4;
        } else {
            w += patch_width(g, g.hu_stuff.hu_font[c as usize]);
        }
    }
    w
}
pub fn M_StringHeight(g: &mut GameState, string: &str) -> i32 {
    let height = patch_height(g, g.hu_stuff.hu_font[0_usize]);
    let newlines = string.bytes().filter(|&b| b == b'\n').count() as i32;
    height + height * newlines
}
pub fn M_WriteText(g: &mut GameState, x: i32, y: i32, string: &str) {
    let mut cx = x;
    let mut cy = y;
    for b in string.bytes() {
        let mut c = b as i32;
        if c == '\n' as i32 {
            cx = x;
            cy += 12;
        } else {
            c = crate::src::cstr::toupper(c) - HU_FONTSTART;
            if !(0..HU_FONTSIZE).contains(&c) {
                cx += 4;
            } else {
                let w = patch_width(g, g.hu_stuff.hu_font[c as usize]);
                if cx + w > SCREENWIDTH {
                    break;
                }
                {
                    let __a2 = g.hu_stuff.hu_font[c as usize];
                    V_DrawPatchDirect(g, cx, cy, __a2);
                };
                cx += w;
            }
        }
    }
}
fn IsNullKey(key: i32) -> bool {
    key == KEY_PAUSE || key == KEY_CAPSLOCK || key == KEY_SCRLCK || key == KEY_NUMLOCK
}
pub fn M_Responder(g: &mut GameState, ev: &event_t) -> bool {
    let mut ch: i32 = 0;
    let mut key: i32 = 0;
    let mut i: i32 = 0;
    if g.g_game.testcontrols {
        if ev.type_0 == ev_quit as i32 as u32
            || ev.type_0 == ev_keydown as i32 as u32
                && (ev.data1 == g.m_controls.key_menu_activate
                    || ev.data1 == g.m_controls.key_menu_quit)
        {
            I_Quit(g);
            return true;
        }
        return false;
    }
    if ev.type_0 == ev_quit as i32 as u32 {
        if g.m_menu.menuactive
            && g.m_menu.messageToPrint != 0
            && g.m_menu.messageRoutine.is_some_and(|f| {
                ::std::ptr::fn_addr_eq(f, M_QuitResponse as fn(&mut GameState, i32))
            })
        {
            {
                let __a0 = g.m_controls.key_menu_confirm;
                M_QuitResponse(g, __a0);
            };
        } else {
            S_StartSoundNoOrigin(g, sfx_swtchn as i32);
            M_QuitDOOM(g, 0);
        }
        return true;
    }
    ch = 0;
    key = -1;
    if ev.type_0 == ev_joystick as i32 as u32 && g.m_menu.joywait < I_GetTime(g) {
        if ev.data3 < 0 {
            key = g.m_controls.key_menu_up;
            g.m_menu.joywait = I_GetTime(g) + 5;
        } else if ev.data3 > 0 {
            key = g.m_controls.key_menu_down;
            g.m_menu.joywait = I_GetTime(g) + 5;
        }
        if ev.data2 < 0 {
            key = g.m_controls.key_menu_left;
            g.m_menu.joywait = I_GetTime(g) + 2;
        } else if ev.data2 > 0 {
            key = g.m_controls.key_menu_right;
            g.m_menu.joywait = I_GetTime(g) + 2;
        }
        if ev.data1 & 1 != 0 {
            key = g.m_controls.key_menu_forward;
            g.m_menu.joywait = I_GetTime(g) + 5;
        }
        if ev.data1 & 2 != 0 {
            key = g.m_controls.key_menu_back;
            g.m_menu.joywait = I_GetTime(g) + 5;
        }
        if g.m_controls.joybmenu >= 0 && ev.data1 & 1 << g.m_controls.joybmenu != 0 {
            key = g.m_controls.key_menu_activate;
            g.m_menu.joywait = I_GetTime(g) + 5;
        }
    } else if ev.type_0 == ev_mouse as i32 as u32 && g.m_menu.mousewait < I_GetTime(g) {
        g.m_menu.mousey += ev.data3;
        if g.m_menu.mousey < g.m_menu.lasty - 30 {
            key = g.m_controls.key_menu_down;
            g.m_menu.mousewait = I_GetTime(g) + 5;
            g.m_menu.lasty -= 30;
            g.m_menu.mousey = g.m_menu.lasty;
        } else if g.m_menu.mousey > g.m_menu.lasty + 30 {
            key = g.m_controls.key_menu_up;
            g.m_menu.mousewait = I_GetTime(g) + 5;
            g.m_menu.lasty += 30;
            g.m_menu.mousey = g.m_menu.lasty;
        }
        g.m_menu.mousex += ev.data2;
        if g.m_menu.mousex < g.m_menu.lastx - 30 {
            key = g.m_controls.key_menu_left;
            g.m_menu.mousewait = I_GetTime(g) + 5;
            g.m_menu.lastx -= 30;
            g.m_menu.mousex = g.m_menu.lastx;
        } else if g.m_menu.mousex > g.m_menu.lastx + 30 {
            key = g.m_controls.key_menu_right;
            g.m_menu.mousewait = I_GetTime(g) + 5;
            g.m_menu.lastx += 30;
            g.m_menu.mousex = g.m_menu.lastx;
        }
        if ev.data1 & 1 != 0 {
            key = g.m_controls.key_menu_forward;
            g.m_menu.mousewait = I_GetTime(g) + 15;
        }
        if ev.data1 & 2 != 0 {
            key = g.m_controls.key_menu_back;
            g.m_menu.mousewait = I_GetTime(g) + 15;
        }
    } else if ev.type_0 == ev_keydown as i32 as u32 {
        key = ev.data1;
        ch = ev.data2;
    }
    if key == -1 {
        return false;
    }
    if g.m_menu.saveStringEnter != 0 {
        match key {
            KEY_BACKSPACE => {
                if g.m_menu.saveCharIndex > 0 {
                    g.m_menu.saveCharIndex -= 1;
                    g.m_menu.savegamestrings[g.m_menu.saveSlot as usize]
                        .truncate(g.m_menu.saveCharIndex as usize);
                }
            }
            KEY_ESCAPE => {
                g.m_menu.saveStringEnter = 0;
                g.m_menu.savegamestrings[g.m_menu.saveSlot as usize] =
                    g.m_menu.saveOldString.clone();
            }
            KEY_ENTER => {
                g.m_menu.saveStringEnter = 0;
                if !g.m_menu.savegamestrings[g.m_menu.saveSlot as usize].is_empty() {
                    {
                        let __a0 = g.m_menu.saveSlot;
                        M_DoSave(g, __a0);
                    };
                }
            }
            _ => {
                if g.i_input.vanilla_keyboard_mapping != 0 {
                    ch = key;
                }
                ch = crate::src::cstr::toupper(ch);
                if !(ch != ' ' as i32
                    && (ch - HU_FONTSTART < 0 || ch - HU_FONTSTART >= HU_FONTSIZE))
                    && (32..=127).contains(&ch)
                    && g.m_menu.saveCharIndex < SAVESTRINGSIZE - 1
                    && M_StringWidth(
                        g,
                        &g.m_menu.savegamestrings[g.m_menu.saveSlot as usize].clone(),
                    ) < (SAVESTRINGSIZE - 2) * 8
                {
                    g.m_menu.saveCharIndex += 1;
                    g.m_menu.savegamestrings[g.m_menu.saveSlot as usize].push(ch as u8 as char);
                }
            }
        }
        return true;
    }
    if g.m_menu.messageToPrint != 0 {
        if g.m_menu.messageNeedsInput
            && key != ' ' as i32
            && key != KEY_ESCAPE
            && key != g.m_controls.key_menu_confirm
            && key != g.m_controls.key_menu_abort
        {
            return false;
        }
        g.m_menu.menuactive = (g.m_menu.messageLastMenuActive) != 0;
        g.m_menu.messageToPrint = 0;
        if g.m_menu.messageRoutine.is_some() {
            g.m_menu.messageRoutine.expect("non-null function pointer")(g, key);
        }
        g.m_menu.menuactive = false;
        S_StartSoundNoOrigin(g, sfx_swtchx as i32);
        return true;
    }
    if g.d_main.devparm && key == g.m_controls.key_menu_help
        || key != 0 && key == g.m_controls.key_menu_screenshot
    {
        G_ScreenShot(g);
        return true;
    }
    if !g.m_menu.menuactive {
        if key == g.m_controls.key_menu_decscreen {
            if g.am_map.automapactive || g.hu_stuff.chat_on {
                return false;
            }
            M_SizeDisplay(g, 0);
            S_StartSoundNoOrigin(g, sfx_stnmov as i32);
            return true;
        } else if key == g.m_controls.key_menu_incscreen {
            if g.am_map.automapactive || g.hu_stuff.chat_on {
                return false;
            }
            M_SizeDisplay(g, 1);
            S_StartSoundNoOrigin(g, sfx_stnmov as i32);
            return true;
        } else if key == g.m_controls.key_menu_help {
            M_StartControlPanel(g);
            if g.doomstat.gamemode == retail as i32 as u32 {
                g.m_menu.currentMenu = MENU_READ2;
            } else {
                g.m_menu.currentMenu = MENU_READ1;
            }
            g.m_menu.itemOn = 0_i16;
            S_StartSoundNoOrigin(g, sfx_swtchn as i32);
            return true;
        } else if key == g.m_controls.key_menu_save {
            M_StartControlPanel(g);
            S_StartSoundNoOrigin(g, sfx_swtchn as i32);
            M_SaveGame(g, 0);
            return true;
        } else if key == g.m_controls.key_menu_load {
            M_StartControlPanel(g);
            S_StartSoundNoOrigin(g, sfx_swtchn as i32);
            M_LoadGame(g, 0);
            return true;
        } else if key == g.m_controls.key_menu_volume {
            M_StartControlPanel(g);
            g.m_menu.currentMenu = MENU_SOUND;
            g.m_menu.itemOn = sfx_vol as i32 as i16;
            S_StartSoundNoOrigin(g, sfx_swtchn as i32);
            return true;
        } else if key == g.m_controls.key_menu_detail {
            M_ChangeDetail(g, 0);
            S_StartSoundNoOrigin(g, sfx_swtchn as i32);
            return true;
        } else if key == g.m_controls.key_menu_qsave {
            S_StartSoundNoOrigin(g, sfx_swtchn as i32);
            M_QuickSave(g);
            return true;
        } else if key == g.m_controls.key_menu_endgame {
            S_StartSoundNoOrigin(g, sfx_swtchn as i32);
            M_EndGame(g, 0);
            return true;
        } else if key == g.m_controls.key_menu_messages {
            M_ChangeMessages(g, 0);
            S_StartSoundNoOrigin(g, sfx_swtchn as i32);
            return true;
        } else if key == g.m_controls.key_menu_qload {
            S_StartSoundNoOrigin(g, sfx_swtchn as i32);
            M_QuickLoad(g);
            return true;
        } else if key == g.m_controls.key_menu_quit {
            S_StartSoundNoOrigin(g, sfx_swtchn as i32);
            M_QuitDOOM(g, 0);
            return true;
        } else if key == g.m_controls.key_menu_gamma {
            g.i_video.usegamma += 1;
            if g.i_video.usegamma > 4 {
                g.i_video.usegamma = 0;
            }
            g.g_game.players[g.g_game.consoleplayer as usize].message =
                Some(g.m_menu.gammamsg[g.i_video.usegamma as usize]);
            {
                let __a0 = W_LumpVecName(g, "PLAYPAL");
                I_SetPaletteBytes(g, &__a0);
            };
            return true;
        }
    }
    if !g.m_menu.menuactive {
        if key == g.m_controls.key_menu_activate {
            M_StartControlPanel(g);
            S_StartSoundNoOrigin(g, sfx_swtchn as i32);
            return true;
        }
        return false;
    }
    if key == g.m_controls.key_menu_down {
        loop {
            if g.m_menu.itemOn as i32 + 1 > g.m_menu.menus[g.m_menu.currentMenu].numitems as i32 - 1
            {
                g.m_menu.itemOn = 0_i16;
            } else {
                g.m_menu.itemOn += 1;
            }
            S_StartSoundNoOrigin(g, sfx_pstop as i32);
            if g.m_menu.menus[g.m_menu.currentMenu].items[g.m_menu.itemOn as usize].status as i32
                != -1
            {
                break;
            }
        }
        return true;
    } else if key == g.m_controls.key_menu_up {
        loop {
            if g.m_menu.itemOn == 0 {
                g.m_menu.itemOn = (g.m_menu.menus[g.m_menu.currentMenu].numitems as i32 - 1) as i16;
            } else {
                g.m_menu.itemOn -= 1;
            }
            S_StartSoundNoOrigin(g, sfx_pstop as i32);
            if g.m_menu.menus[g.m_menu.currentMenu].items[g.m_menu.itemOn as usize].status as i32
                != -1
            {
                break;
            }
        }
        return true;
    } else if key == g.m_controls.key_menu_left {
        if g.m_menu.menus[g.m_menu.currentMenu].items[g.m_menu.itemOn as usize]
            .routine
            .is_some()
            && g.m_menu.menus[g.m_menu.currentMenu].items[g.m_menu.itemOn as usize].status as i32
                == 2
        {
            S_StartSoundNoOrigin(g, sfx_stnmov as i32);
            g.m_menu.menus[g.m_menu.currentMenu].items[g.m_menu.itemOn as usize]
                .routine
                .expect("non-null function pointer")(g, 0);
        }
        return true;
    } else if key == g.m_controls.key_menu_right {
        if g.m_menu.menus[g.m_menu.currentMenu].items[g.m_menu.itemOn as usize]
            .routine
            .is_some()
            && g.m_menu.menus[g.m_menu.currentMenu].items[g.m_menu.itemOn as usize].status as i32
                == 2
        {
            S_StartSoundNoOrigin(g, sfx_stnmov as i32);
            g.m_menu.menus[g.m_menu.currentMenu].items[g.m_menu.itemOn as usize]
                .routine
                .expect("non-null function pointer")(g, 1);
        }
        return true;
    } else if key == g.m_controls.key_menu_forward {
        if g.m_menu.menus[g.m_menu.currentMenu].items[g.m_menu.itemOn as usize]
            .routine
            .is_some()
            && g.m_menu.menus[g.m_menu.currentMenu].items[g.m_menu.itemOn as usize].status as i32
                != 0
        {
            g.m_menu.menus[g.m_menu.currentMenu].lastOn = g.m_menu.itemOn;
            if g.m_menu.menus[g.m_menu.currentMenu].items[g.m_menu.itemOn as usize].status as i32
                == 2
            {
                g.m_menu.menus[g.m_menu.currentMenu].items[g.m_menu.itemOn as usize]
                    .routine
                    .expect("non-null function pointer")(g, 1);
                S_StartSoundNoOrigin(g, sfx_stnmov as i32);
            } else {
                g.m_menu.menus[g.m_menu.currentMenu].items[g.m_menu.itemOn as usize]
                    .routine
                    .expect("non-null function pointer")(g, g.m_menu.itemOn as i32);
                S_StartSoundNoOrigin(g, sfx_pistol as i32);
            }
        }
        return true;
    } else if key == g.m_controls.key_menu_activate {
        g.m_menu.menus[g.m_menu.currentMenu].lastOn = g.m_menu.itemOn;
        M_ClearMenus(g);
        S_StartSoundNoOrigin(g, sfx_swtchx as i32);
        return true;
    } else if key == g.m_controls.key_menu_back {
        g.m_menu.menus[g.m_menu.currentMenu].lastOn = g.m_menu.itemOn;
        if g.m_menu.menus[g.m_menu.currentMenu].prevMenu.is_some() {
            g.m_menu.currentMenu = g.m_menu.menus[g.m_menu.currentMenu].prevMenu.unwrap();
            g.m_menu.itemOn = g.m_menu.menus[g.m_menu.currentMenu].lastOn;
            S_StartSoundNoOrigin(g, sfx_swtchn as i32);
        }
        return true;
    } else if ch != 0 || IsNullKey(key) {
        i = g.m_menu.itemOn as i32 + 1;
        while i < g.m_menu.menus[g.m_menu.currentMenu].numitems as i32 {
            if g.m_menu.menus[g.m_menu.currentMenu].items[i as usize].alphaKey as i32 == ch {
                g.m_menu.itemOn = i as i16;
                S_StartSoundNoOrigin(g, sfx_pstop as i32);
                return true;
            }
            i += 1;
        }
        i = 0;
        while i <= g.m_menu.itemOn as i32 {
            if g.m_menu.menus[g.m_menu.currentMenu].items[i as usize].alphaKey as i32 == ch {
                g.m_menu.itemOn = i as i16;
                S_StartSoundNoOrigin(g, sfx_pstop as i32);
                return true;
            }
            i += 1;
        }
    }
    false
}
pub fn M_StartControlPanel(g: &mut GameState) {
    if g.m_menu.menuactive {
        return;
    }
    g.m_menu.menuactive = true;
    g.m_menu.currentMenu = MENU_MAIN;
    g.m_menu.itemOn = g.m_menu.menus[g.m_menu.currentMenu].lastOn;
}
pub fn M_Drawer(g: &mut GameState) {
    let mut x: i16;
    let mut y: i16;
    let mut i: u32 = 0;
    let mut max: u32 = 0;
    let _start: i32 = 0;
    g.m_menu.inhelpscreens = false;
    if g.m_menu.messageToPrint != 0 {
        let message = g.m_menu.messageString.clone();
        y = (SCREENHEIGHT / 2 - M_StringHeight(g, &message) / 2) as i16;
        for line in message.split_terminator('\n') {
            // vanilla copied each line into an 80 byte buffer
            let line = &line[..line.len().min(79)];
            x = (SCREENWIDTH / 2 - M_StringWidth(g, line) / 2) as i16;
            M_WriteText(g, x as i32, y as i32, line);
            y = (y as i32 + patch_height(g, g.hu_stuff.hu_font[0_usize])) as i16;
        }
        return;
    }
    if !g.m_menu.menuactive {
        return;
    }
    if g.m_menu.menus[g.m_menu.currentMenu].routine.is_some() {
        g.m_menu.menus[g.m_menu.currentMenu]
            .routine
            .expect("non-null function pointer")(g);
    }
    x = g.m_menu.menus[g.m_menu.currentMenu].x;
    y = g.m_menu.menus[g.m_menu.currentMenu].y;
    max = g.m_menu.menus[g.m_menu.currentMenu].numitems as u32;
    i = 0_u32;
    while i < max {
        let item_name = g.m_menu.menus[g.m_menu.currentMenu].items[i as usize].name;
        if item_name[0] != 0 {
            let nul = item_name
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(item_name.len());
            let name_s = ::core::str::from_utf8(&item_name[..nul]).unwrap_or("");
            {
                let __a2 = W_Patch(g, name_s);
                V_DrawPatchDirect(g, x as i32, y as i32, __a2);
            };
        }
        y = (y as i32 + LINEHEIGHT) as i16;
        i = i.wrapping_add(1);
    }
    {
        let __a1 =
            g.m_menu.menus[g.m_menu.currentMenu].y as i32 - 5 + g.m_menu.itemOn as i32 * LINEHEIGHT;
        let __a2 = {
            let __a0 = g.m_menu.skullName[g.m_menu.whichSkull as usize];
            W_Patch(g, __a0)
        };
        V_DrawPatchDirect(g, x as i32 + SKULLXOFF, __a1, __a2);
    };
}
pub fn M_ClearMenus(g: &mut GameState) {
    g.m_menu.menuactive = false;
}
pub fn M_SetupNextMenu(g: &mut GameState, menudef: usize) {
    g.m_menu.currentMenu = menudef;
    g.m_menu.itemOn = g.m_menu.menus[g.m_menu.currentMenu].lastOn;
}
pub fn M_Ticker(g: &mut GameState) {
    g.m_menu.skullAnimCounter -= 1;
    if g.m_menu.skullAnimCounter as i32 <= 0 {
        g.m_menu.whichSkull = (g.m_menu.whichSkull as i32 ^ 1) as i16;
        g.m_menu.skullAnimCounter = 8_i16;
    }
}
pub fn M_Init(g: &mut GameState) {
    g.m_menu.currentMenu = MENU_MAIN;
    g.m_menu.menuactive = false;
    g.m_menu.itemOn = g.m_menu.menus[g.m_menu.currentMenu].lastOn;
    g.m_menu.whichSkull = 0_i16;
    g.m_menu.skullAnimCounter = 10_i16;
    g.m_menu.screenSize = g.m_menu.screenblocks - 3;
    g.m_menu.messageToPrint = 0;
    g.m_menu.messageString = String::new();
    g.m_menu.messageLastMenuActive = g.m_menu.menuactive as i32;
    g.m_menu.quickSaveSlot = -1;
    match g.doomstat.gamemode {
        2 => {
            g.m_menu.menus[MENU_MAIN].items[readthis as i32 as usize] =
                g.m_menu.menus[MENU_MAIN].items[quitdoom as i32 as usize];
            g.m_menu.menus[MENU_MAIN].numitems -= 1;
            g.m_menu.menus[MENU_MAIN].y = (g.m_menu.menus[MENU_MAIN].y as i32 + 8) as i16;
            g.m_menu.menus[MENU_NEW].prevMenu = Some(MENU_MAIN);
        }
        0 => {}
        1 | 3 | _ => {}
    }
    if g.doomstat.gameversion < exe_ultimate as i32 as u32 {
        g.m_menu.menus[MENU_EPI].numitems -= 1;
    }
}

pub struct MMenuState {
    pub lastx: i32,
    pub mousex: i32,
    pub lasty: i32,
    pub mousey: i32,
    pub mousewait: i32,
    pub joywait: i32,
    pub mouseSensitivity: i32,
    pub showMessages: i32,
    pub detailLevel: i32,
    pub screenblocks: i32,
    pub screenSize: i32,
    pub quickSaveSlot: i32,
    pub messageToPrint: i32,
    pub messageString: String,
    pub messx: i32,
    pub messy: i32,
    pub messageLastMenuActive: i32,
    pub messageNeedsInput: bool,
    pub messageRoutine: Option<fn(&mut GameState, i32) -> ()>,
    pub gammamsg: [&'static str; 5],
    pub saveStringEnter: i32,
    pub saveSlot: i32,
    pub saveCharIndex: i32,
    pub saveOldString: String,
    pub inhelpscreens: bool,
    pub menuactive: bool,
    pub savegamestrings: [String; 10],
    pub itemOn: i16,
    pub skullAnimCounter: i16,
    pub whichSkull: i16,
    pub skullName: [&'static str; 2],
    pub currentMenu: usize,
    pub menus: Vec<menu_t>,
    pub main_e: C2RustUnnamed_main_end,
    pub episodes_e: C2RustUnnamed_ep1,
    pub newgame_e: C2RustUnnamed_hurtme,
    pub options_e: C2RustUnnamed_scrnsize,
    pub read_e: C2RustUnnamed_read1_end,
    pub read_e2: C2RustUnnamed_read2_end,
    pub sound_e: C2RustUnnamed_music_vol,
    pub load_e: C2RustUnnamed_load_end,
    pub epi: i32,
    pub detailNames: [&'static str; 2],
    pub msgNames: [&'static str; 2],
    pub quitsounds: [i32; 8],
    pub quitsounds2: [i32; 8],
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
            quickSaveSlot: 0,
            messageToPrint: 0,
            messageString: String::new(),
            messx: 0,
            messy: 0,
            messageLastMenuActive: 0,
            messageNeedsInput: false,
            messageRoutine: None,
            gammamsg: [GAMMALVL0, GAMMALVL1, GAMMALVL2, GAMMALVL3, GAMMALVL4],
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
            skullName: ["M_SKULL1", "M_SKULL2"],
            currentMenu: 0,
            menus: Vec::new(),
            main_e: newgame,
            episodes_e: ep1,
            newgame_e: killthings,
            options_e: endgame,
            read_e: rdthsempty1,
            read_e2: rdthsempty2,
            sound_e: sfx_vol,
            load_e: load1,
            epi: 0,
            detailNames: ["M_GDHIGH", "M_GDLOW"],
            msgNames: ["M_MSGOFF", "M_MSGON"],
            quitsounds: [
                sfx_pldeth as i32,
                sfx_dmpain as i32,
                sfx_popain as i32,
                sfx_slop as i32,
                sfx_telept as i32,
                sfx_posit1 as i32,
                sfx_posit3 as i32,
                sfx_sgtatk as i32,
            ],
            quitsounds2: [
                sfx_vilact as i32,
                sfx_getpow as i32,
                sfx_boscub as i32,
                sfx_slop as i32,
                sfx_skeswg as i32,
                sfx_kntdth as i32,
                sfx_bspact as i32,
                sfx_sgtatk as i32,
            ],
        }
    }
}

pub fn m_menu_static_init(g: &mut GameState) {
    g.m_menu.menus = vec![
        MainDef(),
        EpiDef(),
        NewDef(),
        OptionsDef(),
        ReadDef1(),
        ReadDef2(),
        SoundDef(),
        LoadDef(),
        SaveDef(),
    ];
}
