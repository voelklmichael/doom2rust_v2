use crate::types::*;
use crate::src::d_main::{D_StartTitle};
use crate::src::g_game::{G_DeferedInitNew, G_LoadGame, G_SaveGame, G_ScreenShot};
use crate::src::i_system::{I_Error, I_Quit};
use crate::src::i_timer::{I_GetTime, I_WaitVBL};
use crate::src::i_video::{I_SetPalette};

use crate::src::p_saveg::{P_SaveGameFile};
use crate::src::r_main::{R_SetViewSize};
use crate::src::s_sound::{S_SetMusicVolume, S_SetSfxVolume, S_StartSound};
use crate::src::v_video::{V_DrawPatchDirect};
use crate::src::w_wad::{W_CacheLumpName};
use crate::src::game::{GameState};
pub const MENU_MAIN: usize = 0;
pub const MENU_EPI: usize = 1;
pub const MENU_NEW: usize = 2;
pub const MENU_OPTIONS: usize = 3;
pub const MENU_READ1: usize = 4;
pub const MENU_READ2: usize = 5;
pub const MENU_SOUND: usize = 6;
pub const MENU_LOAD: usize = 7;
pub const MENU_SAVE: usize = 8;
pub const KEY_ENTER: ::core::ffi::c_int = 13;
pub const KEY_BACKSPACE: ::core::ffi::c_int = 127;
fn MainMenu() -> [menuitem_t; 6] {
    [
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"M_NGAME\0\0\0",
            routine: Some(M_NewGame as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'n' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"M_OPTION\0\0",
            routine: Some(M_Options as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'o' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"M_LOADG\0\0\0",
            routine: Some(M_LoadGame as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'l' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"M_SAVEG\0\0\0",
            routine: Some(M_SaveGame as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 's' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"M_RDTHIS\0\0",
            routine: Some(M_ReadThis as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'r' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"M_QUITG\0\0\0",
            routine: Some(M_QuitDOOM as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'q' as i32 as ::core::ffi::c_char,
        },
    ]
}
fn MainDef() -> menu_t {
    menu_s {
        numitems: main_end as ::core::ffi::c_int as ::core::ffi::c_short,
        prevMenu: None,
        items: MainMenu().to_vec(),
        routine: Some(M_DrawMainMenu as unsafe extern "C" fn(&mut GameState) -> ()),
        x: 97 as ::core::ffi::c_short,
        y: 64 as ::core::ffi::c_short,
        lastOn: 0 as ::core::ffi::c_short,
    }
}
fn EpisodeMenu() -> [menuitem_t; 4] {
    [
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"M_EPI1\0\0\0\0",
            routine: Some(M_Episode as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'k' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"M_EPI2\0\0\0\0",
            routine: Some(M_Episode as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 't' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"M_EPI3\0\0\0\0",
            routine: Some(M_Episode as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'i' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"M_EPI4\0\0\0\0",
            routine: Some(M_Episode as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 't' as i32 as ::core::ffi::c_char,
        },
    ]
}
fn EpiDef() -> menu_t {
    menu_s {
        numitems: ep_end as ::core::ffi::c_int as ::core::ffi::c_short,
        prevMenu: Some(MENU_MAIN),
        items: EpisodeMenu().to_vec(),
        routine: Some(M_DrawEpisode as unsafe extern "C" fn(&mut GameState) -> ()),
        x: 48 as ::core::ffi::c_short,
        y: 63 as ::core::ffi::c_short,
        lastOn: ep1 as ::core::ffi::c_int as ::core::ffi::c_short,
    }
}
fn NewGameMenu() -> [menuitem_t; 5] {
    [
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"M_JKILL\0\0\0",
            routine: Some(M_ChooseSkill as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'i' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"M_ROUGH\0\0\0",
            routine: Some(M_ChooseSkill as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'h' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"M_HURT\0\0\0\0",
            routine: Some(M_ChooseSkill as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'h' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"M_ULTRA\0\0\0",
            routine: Some(M_ChooseSkill as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'u' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"M_NMARE\0\0\0",
            routine: Some(M_ChooseSkill as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'n' as i32 as ::core::ffi::c_char,
        },
    ]
}
fn NewDef() -> menu_t {
    menu_s {
        numitems: newg_end as ::core::ffi::c_int as ::core::ffi::c_short,
        prevMenu: Some(MENU_EPI),
        items: NewGameMenu().to_vec(),
        routine: Some(M_DrawNewGame as unsafe extern "C" fn(&mut GameState) -> ()),
        x: 48 as ::core::ffi::c_short,
        y: 63 as ::core::ffi::c_short,
        lastOn: hurtme as ::core::ffi::c_int as ::core::ffi::c_short,
    }
}
fn OptionsMenu() -> [menuitem_t; 8] {
    [
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"M_ENDGAM\0\0",
            routine: Some(M_EndGame as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'e' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"M_MESSG\0\0\0",
            routine: Some(M_ChangeMessages as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'm' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"M_DETAIL\0\0",
            routine: Some(M_ChangeDetail as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'g' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 2 as ::core::ffi::c_short,
            name: *b"M_SCRNSZ\0\0",
            routine: Some(M_SizeDisplay as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 's' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: -(1 as ::core::ffi::c_int) as ::core::ffi::c_short,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: None,
            alphaKey: '\0' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 2 as ::core::ffi::c_short,
            name: *b"M_MSENS\0\0\0",
            routine: Some(M_ChangeSensitivity as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'm' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: -(1 as ::core::ffi::c_int) as ::core::ffi::c_short,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: None,
            alphaKey: '\0' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"M_SVOL\0\0\0\0",
            routine: Some(M_Sound as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 's' as i32 as ::core::ffi::c_char,
        },
    ]
}
fn OptionsDef() -> menu_t {
    menu_s {
        numitems: opt_end as ::core::ffi::c_int as ::core::ffi::c_short,
        prevMenu: Some(MENU_MAIN),
        items: OptionsMenu().to_vec(),
        routine: Some(M_DrawOptions as unsafe extern "C" fn(&mut GameState) -> ()),
        x: 60 as ::core::ffi::c_short,
        y: 37 as ::core::ffi::c_short,
        lastOn: 0 as ::core::ffi::c_short,
    }
}
fn ReadMenu1() -> [menuitem_t; 1] {
    [menuitem_t {
        status: 1 as ::core::ffi::c_short,
        name: *b"\0\0\0\0\0\0\0\0\0\0",
        routine: Some(M_ReadThis2 as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
        alphaKey: 0 as ::core::ffi::c_char,
    }]
}
fn ReadDef1() -> menu_t {
    menu_s {
        numitems: read1_end as ::core::ffi::c_int as ::core::ffi::c_short,
        prevMenu: Some(MENU_MAIN),
        items: ReadMenu1().to_vec(),
        routine: Some(M_DrawReadThis1 as unsafe extern "C" fn(&mut GameState) -> ()),
        x: 280 as ::core::ffi::c_short,
        y: 185 as ::core::ffi::c_short,
        lastOn: 0 as ::core::ffi::c_short,
    }
}
fn ReadMenu2() -> [menuitem_t; 1] {
    [menuitem_t {
        status: 1 as ::core::ffi::c_short,
        name: *b"\0\0\0\0\0\0\0\0\0\0",
        routine: Some(M_FinishReadThis as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
        alphaKey: 0 as ::core::ffi::c_char,
    }]
}
fn ReadDef2() -> menu_t {
    menu_s {
        numitems: read2_end as ::core::ffi::c_int as ::core::ffi::c_short,
        prevMenu: Some(MENU_READ1),
        items: ReadMenu2().to_vec(),
        routine: Some(M_DrawReadThis2 as unsafe extern "C" fn(&mut GameState) -> ()),
        x: 330 as ::core::ffi::c_short,
        y: 175 as ::core::ffi::c_short,
        lastOn: 0 as ::core::ffi::c_short,
    }
}
fn SoundMenu() -> [menuitem_t; 4] {
    [
        menuitem_t {
            status: 2 as ::core::ffi::c_short,
            name: *b"M_SFXVOL\0\0",
            routine: Some(M_SfxVol as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 's' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: -(1 as ::core::ffi::c_int) as ::core::ffi::c_short,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: None,
            alphaKey: '\0' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 2 as ::core::ffi::c_short,
            name: *b"M_MUSVOL\0\0",
            routine: Some(M_MusicVol as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'm' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: -(1 as ::core::ffi::c_int) as ::core::ffi::c_short,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: None,
            alphaKey: '\0' as i32 as ::core::ffi::c_char,
        },
    ]
}
fn SoundDef() -> menu_t {
    menu_s {
        numitems: sound_end as ::core::ffi::c_int as ::core::ffi::c_short,
        prevMenu: Some(MENU_OPTIONS),
        items: SoundMenu().to_vec(),
        routine: Some(M_DrawSound as unsafe extern "C" fn(&mut GameState) -> ()),
        x: 80 as ::core::ffi::c_short,
        y: 64 as ::core::ffi::c_short,
        lastOn: 0 as ::core::ffi::c_short,
    }
}
fn LoadMenu() -> [menuitem_t; 6] {
    [
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(M_LoadSelect as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: '1' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(M_LoadSelect as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: '2' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(M_LoadSelect as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: '3' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(M_LoadSelect as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: '4' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(M_LoadSelect as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: '5' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(M_LoadSelect as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: '6' as i32 as ::core::ffi::c_char,
        },
    ]
}
fn LoadDef() -> menu_t {
    menu_s {
        numitems: load_end as ::core::ffi::c_int as ::core::ffi::c_short,
        prevMenu: Some(MENU_MAIN),
        items: LoadMenu().to_vec(),
        routine: Some(M_DrawLoad as unsafe extern "C" fn(&mut GameState) -> ()),
        x: 80 as ::core::ffi::c_short,
        y: 54 as ::core::ffi::c_short,
        lastOn: 0 as ::core::ffi::c_short,
    }
}
fn SaveMenu() -> [menuitem_t; 6] {
    [
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(M_SaveSelect as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: '1' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(M_SaveSelect as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: '2' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(M_SaveSelect as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: '3' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(M_SaveSelect as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: '4' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(M_SaveSelect as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: '5' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: *b"\0\0\0\0\0\0\0\0\0\0",
            routine: Some(M_SaveSelect as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: '6' as i32 as ::core::ffi::c_char,
        },
    ]
}
fn SaveDef() -> menu_t {
    menu_s {
        numitems: load_end as ::core::ffi::c_int as ::core::ffi::c_short,
        prevMenu: Some(MENU_MAIN),
        items: SaveMenu().to_vec(),
        routine: Some(M_DrawSave as unsafe extern "C" fn(&mut GameState) -> ()),
        x: 80 as ::core::ffi::c_short,
        y: 54 as ::core::ffi::c_short,
        lastOn: 0 as ::core::ffi::c_short,
    }
}
#[no_mangle]
pub unsafe fn M_ReadSaveStrings(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    while i < load_end as ::core::ffi::c_int {
        let name = P_SaveGameFile(g, i);
        match ::std::fs::File::open(&name) {
            Err(_) => {
                g.m_menu.savegamestrings[i as usize] = String::from(EMPTYSTRING);
                g.m_menu.menus[MENU_LOAD].items[i as usize].status = 0 as ::core::ffi::c_short;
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
                g.m_menu.savegamestrings[i as usize] =
                    dst[..n].iter().map(|&c| if c < 128 { c as char } else { '?' }).collect();
                g.m_menu.menus[MENU_LOAD].items[i as usize].status = 1 as ::core::ffi::c_short;
            }
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawLoad(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    V_DrawPatchDirect(g.alias(), 
        72 as ::core::ffi::c_int,
        28 as ::core::ffi::c_int,
        W_CacheLumpName(g, "M_LOADG", PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
    );
    i = 0 as ::core::ffi::c_int;
    while i < load_end as ::core::ffi::c_int {
        M_DrawSaveLoadBorder(g, 
            g.m_menu.menus[MENU_LOAD].x as ::core::ffi::c_int,
            g.m_menu.menus[MENU_LOAD].y as ::core::ffi::c_int + LINEHEIGHT * i,
        );
        M_WriteText(g.alias(), g.m_menu.menus[MENU_LOAD].x as ::core::ffi::c_int, g.m_menu.menus[MENU_LOAD].y as ::core::ffi::c_int + LINEHEIGHT * i, &g.m_menu.savegamestrings[i as usize].clone());
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawSaveLoadBorder(g: &mut GameState, 
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    V_DrawPatchDirect(g.alias(), 
        x - 8 as ::core::ffi::c_int,
        y + 7 as ::core::ffi::c_int,
        W_CacheLumpName(g, "M_LSLEFT", PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
    );
    i = 0 as ::core::ffi::c_int;
    while i < 24 as ::core::ffi::c_int {
        V_DrawPatchDirect(g.alias(), 
            x,
            y + 7 as ::core::ffi::c_int,
            W_CacheLumpName(g, "M_LSCNTR", PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
        );
        x += 8 as ::core::ffi::c_int;
        i += 1;
    }
    V_DrawPatchDirect(g.alias(), 
        x,
        y + 7 as ::core::ffi::c_int,
        W_CacheLumpName(g, "M_LSRGHT", PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_LoadSelect(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    let name = P_SaveGameFile(g, choice);
    G_LoadGame(g, &name);
    M_ClearMenus(g);
}
#[no_mangle]
pub unsafe extern "C" fn M_LoadGame(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    if g.g_game.netgame != 0 {
        M_StartMessage(g, "you can't do load while in a net game!\n\npress a key.", NULL, false_0 as boolean);
        return;
    }
    M_SetupNextMenu(g, MENU_LOAD);
    M_ReadSaveStrings(g);
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawSave(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    V_DrawPatchDirect(g.alias(), 
        72 as ::core::ffi::c_int,
        28 as ::core::ffi::c_int,
        W_CacheLumpName(g, "M_SAVEG", PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
    );
    i = 0 as ::core::ffi::c_int;
    while i < load_end as ::core::ffi::c_int {
        M_DrawSaveLoadBorder(g, 
            g.m_menu.menus[MENU_LOAD].x as ::core::ffi::c_int,
            g.m_menu.menus[MENU_LOAD].y as ::core::ffi::c_int + LINEHEIGHT * i,
        );
        M_WriteText(g.alias(), g.m_menu.menus[MENU_LOAD].x as ::core::ffi::c_int, g.m_menu.menus[MENU_LOAD].y as ::core::ffi::c_int + LINEHEIGHT * i, &g.m_menu.savegamestrings[i as usize].clone());
        i += 1;
    }
    if g.m_menu.saveStringEnter != 0 {
        i = M_StringWidth(g.alias(), &g.m_menu.savegamestrings[g.m_menu.saveSlot as usize].clone());
        M_WriteText(g.alias(), g.m_menu.menus[MENU_LOAD].x as ::core::ffi::c_int + i, g.m_menu.menus[MENU_LOAD].y as ::core::ffi::c_int + LINEHEIGHT * g.m_menu.saveSlot, "_");
    }
}
#[no_mangle]
pub unsafe extern "C" fn M_DoSave(g: &mut GameState, mut slot: ::core::ffi::c_int) {
    G_SaveGame(g.alias(), 
        slot,
        &g.m_menu.savegamestrings[slot as usize].clone(),
    );
    M_ClearMenus(g);
    if g.m_menu.quickSaveSlot == -(2 as ::core::ffi::c_int) {
        g.m_menu.quickSaveSlot = slot;
    }
}
#[no_mangle]
pub unsafe extern "C" fn M_SaveSelect(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    g.m_menu.saveStringEnter = 1 as ::core::ffi::c_int;
    g.m_menu.saveSlot = choice;
    g.m_menu.saveOldString = g.m_menu.savegamestrings[choice as usize].clone();
    if g.m_menu.savegamestrings[choice as usize] == EMPTYSTRING {
        g.m_menu.savegamestrings[choice as usize].clear();
    }
    g.m_menu.saveCharIndex = g.m_menu.savegamestrings[choice as usize].len() as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn M_SaveGame(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    if g.g_game.usergame == 0 {
        M_StartMessage(g, "you can't save if you aren't playing!\n\npress a key.", NULL, false_0 as boolean);
        return;
    }
    if g.g_game.gamestate as ::core::ffi::c_uint != GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint {
        return;
    }
    M_SetupNextMenu(g, MENU_SAVE);
    M_ReadSaveStrings(g);
}
#[no_mangle]
pub unsafe extern "C" fn M_QuickSaveResponse(g: &mut GameState, mut key: ::core::ffi::c_int) {
    if key == g.m_controls.key_menu_confirm {
        M_DoSave(g.alias(), g.m_menu.quickSaveSlot);
        S_StartSound(g, NULL, sfx_swtchx as ::core::ffi::c_int);
    }
}
#[no_mangle]
pub unsafe extern "C" fn M_QuickSave(g: &mut GameState) {
    if g.g_game.usergame == 0 {
        S_StartSound(g, NULL, sfx_oof as ::core::ffi::c_int);
        return;
    }
    if g.g_game.gamestate as ::core::ffi::c_uint != GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint {
        return;
    }
    if g.m_menu.quickSaveSlot < 0 as ::core::ffi::c_int {
        M_StartControlPanel(g);
        M_ReadSaveStrings(g);
        M_SetupNextMenu(g, MENU_SAVE);
        g.m_menu.quickSaveSlot = -(2 as ::core::ffi::c_int);
        return;
    }
    let tempstring = ::std::format!("quicksave over your game named\n\n'{}'?\n\npress y or n.", g.m_menu.savegamestrings[g.m_menu.quickSaveSlot as usize]);
    let tempstring = &tempstring[..tempstring.len().min(79)];
    M_StartMessage(g.alias(), tempstring, ::core::mem::transmute::<
            Option<unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()>, *mut ::core::ffi::c_void, >(Some(
            M_QuickSaveResponse as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> (),
        )), true_0 as boolean);
}
#[no_mangle]
pub unsafe extern "C" fn M_QuickLoadResponse(g: &mut GameState, mut key: ::core::ffi::c_int) {
    if key == g.m_controls.key_menu_confirm {
        M_LoadSelect(g.alias(), g.m_menu.quickSaveSlot);
        S_StartSound(g, NULL, sfx_swtchx as ::core::ffi::c_int);
    }
}
#[no_mangle]
pub unsafe extern "C" fn M_QuickLoad(g: &mut GameState) {
    if g.g_game.netgame != 0 {
        M_StartMessage(g, "you can't quickload during a netgame!\n\npress a key.", NULL, false_0 as boolean);
        return;
    }
    if g.m_menu.quickSaveSlot < 0 as ::core::ffi::c_int {
        M_StartMessage(g, "you haven't picked a quicksave slot yet!\n\npress a key.", NULL, false_0 as boolean);
        return;
    }
    let tempstring = ::std::format!("do you want to quickload the game named\n\n'{}'?\n\npress y or n.", g.m_menu.savegamestrings[g.m_menu.quickSaveSlot as usize]);
    let tempstring = &tempstring[..tempstring.len().min(79)];
    M_StartMessage(g.alias(), tempstring, ::core::mem::transmute::<
            Option<unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()>, *mut ::core::ffi::c_void, >(Some(
            M_QuickLoadResponse as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> (),
        )), true_0 as boolean);
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawReadThis1(g: &mut GameState) {
    let mut lumpname: &str = "CREDIT";
    let mut skullx: ::core::ffi::c_int = 330 as ::core::ffi::c_int;
    let mut skully: ::core::ffi::c_int = 175 as ::core::ffi::c_int;
    g.m_menu.inhelpscreens = true_0 as boolean;
    match g.doomstat.gameversion as ::core::ffi::c_uint {
        1 | 2 | 3 | 4 | 5 => {
            if g.doomstat.gamemode as ::core::ffi::c_uint
                == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                lumpname = "HELP";
                skullx = 330 as ::core::ffi::c_int;
                skully = 165 as ::core::ffi::c_int;
            } else {
                lumpname = "HELP2";
                skullx = 280 as ::core::ffi::c_int;
                skully = 185 as ::core::ffi::c_int;
            }
        }
        6 | 9 => {
            lumpname =
                "HELP1";
        }
        7 | 8 => {
            lumpname =
                "HELP";
        }
        _ => {
            I_Error(g, &::std::format!("Unhandled game version"));
        }
    }
    V_DrawPatchDirect(g.alias(), 
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        W_CacheLumpName(g, lumpname, PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
    );
    g.m_menu.menus[MENU_READ1].x = skullx as ::core::ffi::c_short;
    g.m_menu.menus[MENU_READ1].y = skully as ::core::ffi::c_short;
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawReadThis2(g: &mut GameState) {
    g.m_menu.inhelpscreens = true_0 as boolean;
    V_DrawPatchDirect(g.alias(), 
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        W_CacheLumpName(g, "HELP1", PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawSound(g: &mut GameState) {
    V_DrawPatchDirect(g.alias(), 
        60 as ::core::ffi::c_int,
        38 as ::core::ffi::c_int,
        W_CacheLumpName(g, "M_SVOL", PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
    );
    M_DrawThermo(g.alias(), 
        g.m_menu.menus[MENU_SOUND].x as ::core::ffi::c_int,
        g.m_menu.menus[MENU_SOUND].y as ::core::ffi::c_int
            + LINEHEIGHT * (sfx_vol as ::core::ffi::c_int + 1 as ::core::ffi::c_int),
        16 as ::core::ffi::c_int,
        g.s_sound.sfxVolume,
    );
    M_DrawThermo(g.alias(), 
        g.m_menu.menus[MENU_SOUND].x as ::core::ffi::c_int,
        g.m_menu.menus[MENU_SOUND].y as ::core::ffi::c_int
            + LINEHEIGHT * (music_vol as ::core::ffi::c_int + 1 as ::core::ffi::c_int),
        16 as ::core::ffi::c_int,
        g.s_sound.musicVolume,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_Sound(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    M_SetupNextMenu(g, MENU_SOUND);
}
#[no_mangle]
pub unsafe extern "C" fn M_SfxVol(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    match choice {
        0 => {
            if g.s_sound.sfxVolume != 0 {
                g.s_sound.sfxVolume -= 1;
            }
        }
        1 => {
            if g.s_sound.sfxVolume < 15 as ::core::ffi::c_int {
                g.s_sound.sfxVolume += 1;
            }
        }
        _ => {}
    }
    S_SetSfxVolume(g.alias(), g.s_sound.sfxVolume * 8 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn M_MusicVol(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    match choice {
        0 => {
            if g.s_sound.musicVolume != 0 {
                g.s_sound.musicVolume -= 1;
            }
        }
        1 => {
            if g.s_sound.musicVolume < 15 as ::core::ffi::c_int {
                g.s_sound.musicVolume += 1;
            }
        }
        _ => {}
    }
    S_SetMusicVolume(g.alias(), g.s_sound.musicVolume * 8 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawMainMenu(g: &mut GameState) {
    V_DrawPatchDirect(g.alias(), 
        94 as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
        W_CacheLumpName(g, "M_DOOM", PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawNewGame(g: &mut GameState) {
    V_DrawPatchDirect(g.alias(), 
        96 as ::core::ffi::c_int,
        14 as ::core::ffi::c_int,
        W_CacheLumpName(g, "M_NEWG", PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
    );
    V_DrawPatchDirect(g.alias(), 
        54 as ::core::ffi::c_int,
        38 as ::core::ffi::c_int,
        W_CacheLumpName(g, "M_SKILL", PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_NewGame(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    if g.g_game.netgame != 0 && g.g_game.demoplayback == 0 {
        M_StartMessage(g, "you can't start a new game\nwhile in a network game.\n\npress a key.", NULL, false_0 as boolean);
        return;
    }
    if g.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        || g.doomstat.gameversion as ::core::ffi::c_uint
            == exe_chex as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        M_SetupNextMenu(g, MENU_NEW);
    } else {
        M_SetupNextMenu(g, MENU_EPI);
    };
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawEpisode(g: &mut GameState) {
    V_DrawPatchDirect(g.alias(), 
        54 as ::core::ffi::c_int,
        38 as ::core::ffi::c_int,
        W_CacheLumpName(g, "M_EPISOD", PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_VerifyNightmare(g: &mut GameState, mut key: ::core::ffi::c_int) {
    if key != g.m_controls.key_menu_confirm {
        return;
    }
    G_DeferedInitNew(g.alias(), 
        nightmare as ::core::ffi::c_int as skill_t,
        g.m_menu.epi + 1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    M_ClearMenus(g);
}
#[no_mangle]
pub unsafe extern "C" fn M_ChooseSkill(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    if choice == nightmare as ::core::ffi::c_int {
        M_StartMessage(g, "are you sure? this skill level\nisn't even remotely fair.\n\npress y or n.", ::core::mem::transmute::<
                Option<unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()>, *mut ::core::ffi::c_void, >(Some(
                M_VerifyNightmare as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> (),
            )), true_0 as boolean);
        return;
    }
    G_DeferedInitNew(g.alias(), 
        choice as skill_t,
        g.m_menu.epi + 1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    M_ClearMenus(g);
}
#[no_mangle]
pub unsafe extern "C" fn M_Episode(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    if g.doomstat.gamemode as ::core::ffi::c_uint == shareware as ::core::ffi::c_int as ::core::ffi::c_uint
        && choice != 0
    {
        M_StartMessage(g, "this is the shareware version of doom.\n\nyou need to order the entire trilogy.\n\npress a key.", NULL, false_0 as boolean);
        M_SetupNextMenu(g, MENU_READ1);
        return;
    }
    if g.doomstat.gamemode as ::core::ffi::c_uint == registered as ::core::ffi::c_int as ::core::ffi::c_uint
        && choice > 2 as ::core::ffi::c_int
    {
        ::std::eprint!("M_Episode: 4th episode requires UltimateDOOM\n");
        choice = 0 as ::core::ffi::c_int;
    }
    g.m_menu.epi = choice;
    M_SetupNextMenu(g, MENU_NEW);
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawOptions(g: &mut GameState) {
    V_DrawPatchDirect(g.alias(), 
        108 as ::core::ffi::c_int,
        15 as ::core::ffi::c_int,
        W_CacheLumpName(g, "M_OPTTTL", PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
    );
    V_DrawPatchDirect(g.alias(), 
        g.m_menu.menus[MENU_OPTIONS].x as ::core::ffi::c_int + 175 as ::core::ffi::c_int,
        g.m_menu.menus[MENU_OPTIONS].y as ::core::ffi::c_int + LINEHEIGHT * detail as ::core::ffi::c_int,
        W_CacheLumpName(g.alias(), (g.m_menu.detailNames[g.m_menu.detailLevel as usize]), PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
    );
    V_DrawPatchDirect(g.alias(), 
        g.m_menu.menus[MENU_OPTIONS].x as ::core::ffi::c_int + 120 as ::core::ffi::c_int,
        g.m_menu.menus[MENU_OPTIONS].y as ::core::ffi::c_int + LINEHEIGHT * messages as ::core::ffi::c_int,
        W_CacheLumpName(g.alias(), (g.m_menu.msgNames[g.m_menu.showMessages as usize]), PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
    );
    M_DrawThermo(g.alias(), 
        g.m_menu.menus[MENU_OPTIONS].x as ::core::ffi::c_int,
        g.m_menu.menus[MENU_OPTIONS].y as ::core::ffi::c_int
            + LINEHEIGHT * (mousesens as ::core::ffi::c_int + 1 as ::core::ffi::c_int),
        10 as ::core::ffi::c_int,
        g.m_menu.mouseSensitivity,
    );
    M_DrawThermo(g.alias(), 
        g.m_menu.menus[MENU_OPTIONS].x as ::core::ffi::c_int,
        g.m_menu.menus[MENU_OPTIONS].y as ::core::ffi::c_int
            + LINEHEIGHT * (scrnsize as ::core::ffi::c_int + 1 as ::core::ffi::c_int),
        9 as ::core::ffi::c_int,
        g.m_menu.screenSize,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_Options(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    M_SetupNextMenu(g, MENU_OPTIONS);
}
#[no_mangle]
pub unsafe extern "C" fn M_ChangeMessages(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    choice = 0 as ::core::ffi::c_int;
    g.m_menu.showMessages = 1 as ::core::ffi::c_int - g.m_menu.showMessages;
    if g.m_menu.showMessages == 0 {
        g.g_game.players[g.g_game.consoleplayer as usize].message = Some("Messages OFF");
    } else {
        g.g_game.players[g.g_game.consoleplayer as usize].message =
            Some("Messages ON");
    }
    g.hu_stuff.message_dontfuckwithme = true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn M_EndGameResponse(g: &mut GameState, mut key: ::core::ffi::c_int) {
    if key != g.m_controls.key_menu_confirm {
        return;
    }
    g.m_menu.menus[g.m_menu.currentMenu].lastOn = g.m_menu.itemOn;
    M_ClearMenus(g);
    D_StartTitle(g);
}
#[no_mangle]
pub unsafe extern "C" fn M_EndGame(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    choice = 0 as ::core::ffi::c_int;
    if g.g_game.usergame == 0 {
        S_StartSound(g, NULL, sfx_oof as ::core::ffi::c_int);
        return;
    }
    if g.g_game.netgame != 0 {
        M_StartMessage(g, "you can't end a netgame!\n\npress a key.", NULL, false_0 as boolean);
        return;
    }
    M_StartMessage(g, "are you sure you want to end the game?\n\npress y or n.", ::core::mem::transmute::<
            Option<unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()>, *mut ::core::ffi::c_void, >(Some(
            M_EndGameResponse as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> (),
        )), true_0 as boolean);
}
#[no_mangle]
pub unsafe extern "C" fn M_ReadThis(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    choice = 0 as ::core::ffi::c_int;
    M_SetupNextMenu(g, MENU_READ1);
}
#[no_mangle]
pub unsafe extern "C" fn M_ReadThis2(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    if g.doomstat.gameversion as ::core::ffi::c_uint
        <= exe_doom_1_9 as ::core::ffi::c_int as ::core::ffi::c_uint
        && g.doomstat.gamemode as ::core::ffi::c_uint
            != commercial as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        choice = 0 as ::core::ffi::c_int;
        M_SetupNextMenu(g, MENU_READ2);
    } else {
        M_FinishReadThis(g, 0 as ::core::ffi::c_int);
    };
}
#[no_mangle]
pub unsafe extern "C" fn M_FinishReadThis(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    choice = 0 as ::core::ffi::c_int;
    M_SetupNextMenu(g, MENU_MAIN);
}
#[no_mangle]
pub unsafe extern "C" fn M_QuitResponse(g: &mut GameState, mut key: ::core::ffi::c_int) {
    if key != g.m_controls.key_menu_confirm {
        return;
    }
    if g.g_game.netgame == 0 {
        if g.doomstat.gamemode as ::core::ffi::c_uint
            == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            S_StartSound(g.alias(), 
                NULL,
                g.m_menu.quitsounds2
                    [(g.d_loop.gametic >> 2 as ::core::ffi::c_int & 7 as ::core::ffi::c_int) as usize],
            );
        } else {
            S_StartSound(g.alias(), 
                NULL,
                g.m_menu.quitsounds[(g.d_loop.gametic >> 2 as ::core::ffi::c_int & 7 as ::core::ffi::c_int) as usize],
            );
        }
        I_WaitVBL(105 as ::core::ffi::c_int);
    }
    I_Quit(g);
}
unsafe fn M_SelectEndMessage(g: &mut GameState) -> &'static str {
    let endmsg: &[&'static str; 8];
    if (if g.doomstat.gamemission as ::core::ffi::c_uint
        == pack_chex as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        doom as ::core::ffi::c_int as ::core::ffi::c_uint
    } else {
        (if g.doomstat.gamemission as ::core::ffi::c_uint
            == pack_hacx as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            doom2 as ::core::ffi::c_int as ::core::ffi::c_uint
        } else {
            g.doomstat.gamemission as ::core::ffi::c_uint
        })
    }) == doom as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        endmsg = &g.dstrings.doom1_endmsg;
    } else {
        endmsg = &g.dstrings.doom2_endmsg;
    }
    return endmsg[(g.d_loop.gametic % NUM_QUITMESSAGES) as usize];
}
#[no_mangle]
pub unsafe extern "C" fn M_QuitDOOM(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    let endstring = ::std::format!("{}\n\n(press y to quit to dos.)", M_SelectEndMessage(g));
    M_StartMessage(g.alias(), &endstring, ::core::mem::transmute::<
            Option<unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()>, *mut ::core::ffi::c_void, >(Some(
            M_QuitResponse as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> (),
        )), true_0 as boolean);
}
#[no_mangle]
pub unsafe extern "C" fn M_ChangeSensitivity(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    match choice {
        0 => {
            if g.m_menu.mouseSensitivity != 0 {
                g.m_menu.mouseSensitivity -= 1;
            }
        }
        1 => {
            if g.m_menu.mouseSensitivity < 9 as ::core::ffi::c_int {
                g.m_menu.mouseSensitivity += 1;
            }
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn M_ChangeDetail(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    choice = 0 as ::core::ffi::c_int;
    g.m_menu.detailLevel = 1 as ::core::ffi::c_int - g.m_menu.detailLevel;
    R_SetViewSize(g.alias(), g.m_menu.screenblocks, g.m_menu.detailLevel);
    if g.m_menu.detailLevel == 0 {
        g.g_game.players[g.g_game.consoleplayer as usize].message =
            Some("High detail");
    } else {
        g.g_game.players[g.g_game.consoleplayer as usize].message =
            Some("Low detail");
    };
}
#[no_mangle]
pub unsafe extern "C" fn M_SizeDisplay(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    match choice {
        0 => {
            if g.m_menu.screenSize > 0 as ::core::ffi::c_int {
                g.m_menu.screenblocks -= 1;
                g.m_menu.screenSize -= 1;
            }
        }
        1 => {
            if g.m_menu.screenSize < 8 as ::core::ffi::c_int {
                g.m_menu.screenblocks += 1;
                g.m_menu.screenSize += 1;
            }
        }
        _ => {}
    }
    R_SetViewSize(g.alias(), g.m_menu.screenblocks, g.m_menu.detailLevel);
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawThermo(g: &mut GameState, 
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut thermWidth: ::core::ffi::c_int,
    mut thermDot: ::core::ffi::c_int,
) {
    let mut xx: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    xx = x;
    V_DrawPatchDirect(g.alias(), 
        xx,
        y,
        W_CacheLumpName(g, "M_THERML", PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
    );
    xx += 8 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < thermWidth {
        V_DrawPatchDirect(g.alias(), 
            xx,
            y,
            W_CacheLumpName(g, "M_THERMM", PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
        );
        xx += 8 as ::core::ffi::c_int;
        i += 1;
    }
    V_DrawPatchDirect(g.alias(), 
        xx,
        y,
        W_CacheLumpName(g, "M_THERMR", PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
    );
    V_DrawPatchDirect(g.alias(), 
        x + 8 as ::core::ffi::c_int + thermDot * 8 as ::core::ffi::c_int,
        y,
        W_CacheLumpName(g, "M_THERMO", PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
    );
}
pub unsafe fn M_StartMessage(g: &mut GameState, 
    string: &str,
    mut routine: *mut ::core::ffi::c_void,
    mut input: boolean,
) {
    g.m_menu.messageLastMenuActive = g.m_menu.menuactive as ::core::ffi::c_int;
    g.m_menu.messageToPrint = 1 as ::core::ffi::c_int;
    g.m_menu.messageString = string.to_string();
    g.m_menu.messageRoutine = ::core::mem::transmute::<
        *mut ::core::ffi::c_void,
        Option<unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()>,
    >(routine);
    g.m_menu.messageNeedsInput = input;
    g.m_menu.menuactive = true_0 as boolean;
}
pub unsafe fn M_StringWidth(g: &mut GameState, string: &str) -> ::core::ffi::c_int {
    let mut w: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    for b in string.bytes() {
        let c = crate::src::cstr::toupper(b as ::core::ffi::c_int) - HU_FONTSTART;
        if c < 0 as ::core::ffi::c_int || c >= HU_FONTSIZE {
            w += 4 as ::core::ffi::c_int;
        } else {
            w += (*g.hu_stuff.hu_font[c as usize]).width as ::core::ffi::c_int;
        }
    }
    return w;
}
pub unsafe fn M_StringHeight(g: &mut GameState, string: &str) -> ::core::ffi::c_int {
    let height = (*g.hu_stuff.hu_font[0 as ::core::ffi::c_int as usize]).height as ::core::ffi::c_int;
    let newlines = string.bytes().filter(|&b| b == b'\n').count() as ::core::ffi::c_int;
    height + height * newlines
}
pub unsafe fn M_WriteText(g: &mut GameState, x: ::core::ffi::c_int, y: ::core::ffi::c_int, string: &str) {
    let mut cx = x;
    let mut cy = y;
    for b in string.bytes() {
        let mut c = b as ::core::ffi::c_int;
        if c == '\n' as i32 {
            cx = x;
            cy += 12 as ::core::ffi::c_int;
        } else {
            c = crate::src::cstr::toupper(c) - HU_FONTSTART;
            if c < 0 as ::core::ffi::c_int || c >= HU_FONTSIZE {
                cx += 4 as ::core::ffi::c_int;
            } else {
                let w = (*g.hu_stuff.hu_font[c as usize]).width as ::core::ffi::c_int;
                if cx + w > SCREENWIDTH {
                    break;
                }
                V_DrawPatchDirect(g.alias(), cx, cy, g.hu_stuff.hu_font[c as usize]);
                cx += w;
            }
        }
    }
}
fn IsNullKey(mut key: ::core::ffi::c_int) -> boolean {
    return (key == KEY_PAUSE || key == KEY_CAPSLOCK || key == KEY_SCRLCK || key == KEY_NUMLOCK)
        as ::core::ffi::c_int as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn M_Responder(g: &mut GameState, mut ev: *mut event_t) -> boolean {
    let mut ch: ::core::ffi::c_int = 0;
    let mut key: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    if g.g_game.testcontrols != 0 {
        if (*ev).type_0 as ::core::ffi::c_uint
            == ev_quit as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*ev).type_0 as ::core::ffi::c_uint
                == ev_keydown as ::core::ffi::c_int as ::core::ffi::c_uint
                && ((*ev).data1 == g.m_controls.key_menu_activate || (*ev).data1 == g.m_controls.key_menu_quit)
        {
            I_Quit(g);
            return true_0 as boolean;
        }
        return false_0 as boolean;
    }
    if (*ev).type_0 as ::core::ffi::c_uint == ev_quit as ::core::ffi::c_int as ::core::ffi::c_uint {
        if g.m_menu.menuactive != 0
            && g.m_menu.messageToPrint != 0
            && g.m_menu.messageRoutine
                == Some(M_QuitResponse as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ())
        {
            M_QuitResponse(g.alias(), g.m_controls.key_menu_confirm);
        } else {
            S_StartSound(g, NULL, sfx_swtchn as ::core::ffi::c_int);
            M_QuitDOOM(g, 0 as ::core::ffi::c_int);
        }
        return true_0 as boolean;
    }
    ch = 0 as ::core::ffi::c_int;
    key = -(1 as ::core::ffi::c_int);
    if (*ev).type_0 as ::core::ffi::c_uint
        == ev_joystick as ::core::ffi::c_int as ::core::ffi::c_uint
        && g.m_menu.joywait < I_GetTime(g)
    {
        if (*ev).data3 < 0 as ::core::ffi::c_int {
            key = g.m_controls.key_menu_up;
            g.m_menu.joywait = I_GetTime(g) + 5 as ::core::ffi::c_int;
        } else if (*ev).data3 > 0 as ::core::ffi::c_int {
            key = g.m_controls.key_menu_down;
            g.m_menu.joywait = I_GetTime(g) + 5 as ::core::ffi::c_int;
        }
        if (*ev).data2 < 0 as ::core::ffi::c_int {
            key = g.m_controls.key_menu_left;
            g.m_menu.joywait = I_GetTime(g) + 2 as ::core::ffi::c_int;
        } else if (*ev).data2 > 0 as ::core::ffi::c_int {
            key = g.m_controls.key_menu_right;
            g.m_menu.joywait = I_GetTime(g) + 2 as ::core::ffi::c_int;
        }
        if (*ev).data1 & 1 as ::core::ffi::c_int != 0 {
            key = g.m_controls.key_menu_forward;
            g.m_menu.joywait = I_GetTime(g) + 5 as ::core::ffi::c_int;
        }
        if (*ev).data1 & 2 as ::core::ffi::c_int != 0 {
            key = g.m_controls.key_menu_back;
            g.m_menu.joywait = I_GetTime(g) + 5 as ::core::ffi::c_int;
        }
        if g.m_controls.joybmenu >= 0 as ::core::ffi::c_int
            && (*ev).data1 & (1 as ::core::ffi::c_int) << g.m_controls.joybmenu != 0 as ::core::ffi::c_int
        {
            key = g.m_controls.key_menu_activate;
            g.m_menu.joywait = I_GetTime(g) + 5 as ::core::ffi::c_int;
        }
    } else if (*ev).type_0 as ::core::ffi::c_uint
        == ev_mouse as ::core::ffi::c_int as ::core::ffi::c_uint
        && g.m_menu.mousewait < I_GetTime(g)
    {
        g.m_menu.mousey += (*ev).data3;
        if g.m_menu.mousey < g.m_menu.lasty - 30 as ::core::ffi::c_int {
            key = g.m_controls.key_menu_down;
            g.m_menu.mousewait = I_GetTime(g) + 5 as ::core::ffi::c_int;
            g.m_menu.lasty -= 30 as ::core::ffi::c_int;
            g.m_menu.mousey = g.m_menu.lasty;
        } else if g.m_menu.mousey > g.m_menu.lasty + 30 as ::core::ffi::c_int {
            key = g.m_controls.key_menu_up;
            g.m_menu.mousewait = I_GetTime(g) + 5 as ::core::ffi::c_int;
            g.m_menu.lasty += 30 as ::core::ffi::c_int;
            g.m_menu.mousey = g.m_menu.lasty;
        }
        g.m_menu.mousex += (*ev).data2;
        if g.m_menu.mousex < g.m_menu.lastx - 30 as ::core::ffi::c_int {
            key = g.m_controls.key_menu_left;
            g.m_menu.mousewait = I_GetTime(g) + 5 as ::core::ffi::c_int;
            g.m_menu.lastx -= 30 as ::core::ffi::c_int;
            g.m_menu.mousex = g.m_menu.lastx;
        } else if g.m_menu.mousex > g.m_menu.lastx + 30 as ::core::ffi::c_int {
            key = g.m_controls.key_menu_right;
            g.m_menu.mousewait = I_GetTime(g) + 5 as ::core::ffi::c_int;
            g.m_menu.lastx += 30 as ::core::ffi::c_int;
            g.m_menu.mousex = g.m_menu.lastx;
        }
        if (*ev).data1 & 1 as ::core::ffi::c_int != 0 {
            key = g.m_controls.key_menu_forward;
            g.m_menu.mousewait = I_GetTime(g) + 15 as ::core::ffi::c_int;
        }
        if (*ev).data1 & 2 as ::core::ffi::c_int != 0 {
            key = g.m_controls.key_menu_back;
            g.m_menu.mousewait = I_GetTime(g) + 15 as ::core::ffi::c_int;
        }
    } else if (*ev).type_0 as ::core::ffi::c_uint
        == ev_keydown as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        key = (*ev).data1;
        ch = (*ev).data2;
    }
    if key == -(1 as ::core::ffi::c_int) {
        return false_0 as boolean;
    }
    if g.m_menu.saveStringEnter != 0 {
        match key {
            KEY_BACKSPACE => {
                if g.m_menu.saveCharIndex > 0 as ::core::ffi::c_int {
                    g.m_menu.saveCharIndex -= 1;
                    g.m_menu.savegamestrings[g.m_menu.saveSlot as usize].truncate(g.m_menu.saveCharIndex as usize);
                }
            }
            KEY_ESCAPE => {
                g.m_menu.saveStringEnter = 0 as ::core::ffi::c_int;
                g.m_menu.savegamestrings[g.m_menu.saveSlot as usize] = g.m_menu.saveOldString.clone();
            }
            KEY_ENTER => {
                g.m_menu.saveStringEnter = 0 as ::core::ffi::c_int;
                if !g.m_menu.savegamestrings[g.m_menu.saveSlot as usize].is_empty() {
                    M_DoSave(g.alias(), g.m_menu.saveSlot);
                }
            }
            _ => {
                if g.i_input.vanilla_keyboard_mapping != 0 {
                    ch = key;
                }
                ch = crate::src::cstr::toupper(ch);
                if !(ch != ' ' as i32
                    && (ch - HU_FONTSTART < 0 as ::core::ffi::c_int
                        || ch - HU_FONTSTART >= HU_FONTSIZE))
                {
                    if ch >= 32 as ::core::ffi::c_int
                        && ch <= 127 as ::core::ffi::c_int
                        && g.m_menu.saveCharIndex < SAVESTRINGSIZE - 1 as ::core::ffi::c_int
                        && M_StringWidth(g.alias(), &g.m_menu.savegamestrings[g.m_menu.saveSlot as usize].clone()) < (SAVESTRINGSIZE - 2 as ::core::ffi::c_int) * 8 as ::core::ffi::c_int
                    {
                        g.m_menu.saveCharIndex += 1;
                        g.m_menu.savegamestrings[g.m_menu.saveSlot as usize].push(ch as u8 as char);
                    }
                }
            }
        }
        return true_0 as boolean;
    }
    if g.m_menu.messageToPrint != 0 {
        if g.m_menu.messageNeedsInput != 0 {
            if key != ' ' as i32
                && key != KEY_ESCAPE
                && key != g.m_controls.key_menu_confirm
                && key != g.m_controls.key_menu_abort
            {
                return false_0 as boolean;
            }
        }
        g.m_menu.menuactive = g.m_menu.messageLastMenuActive as boolean;
        g.m_menu.messageToPrint = 0 as ::core::ffi::c_int;
        if g.m_menu.messageRoutine.is_some() {
            g.m_menu.messageRoutine.expect("non-null function pointer")(g, key);
        }
        g.m_menu.menuactive = false_0 as boolean;
        S_StartSound(g, NULL, sfx_swtchx as ::core::ffi::c_int);
        return true_0 as boolean;
    }
    if g.d_main.devparm != 0 && key == g.m_controls.key_menu_help
        || key != 0 as ::core::ffi::c_int && key == g.m_controls.key_menu_screenshot
    {
        G_ScreenShot(g);
        return true_0 as boolean;
    }
    if g.m_menu.menuactive == 0 {
        if key == g.m_controls.key_menu_decscreen {
            if g.am_map.automapactive != 0 || g.hu_stuff.chat_on != 0 {
                return false_0 as boolean;
            }
            M_SizeDisplay(g, 0 as ::core::ffi::c_int);
            S_StartSound(g, NULL, sfx_stnmov as ::core::ffi::c_int);
            return true_0 as boolean;
        } else if key == g.m_controls.key_menu_incscreen {
            if g.am_map.automapactive != 0 || g.hu_stuff.chat_on != 0 {
                return false_0 as boolean;
            }
            M_SizeDisplay(g, 1 as ::core::ffi::c_int);
            S_StartSound(g, NULL, sfx_stnmov as ::core::ffi::c_int);
            return true_0 as boolean;
        } else if key == g.m_controls.key_menu_help {
            M_StartControlPanel(g);
            if g.doomstat.gamemode as ::core::ffi::c_uint
                == retail as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                g.m_menu.currentMenu = MENU_READ2;
            } else {
                g.m_menu.currentMenu = MENU_READ1;
            }
            g.m_menu.itemOn = 0 as ::core::ffi::c_short;
            S_StartSound(g, NULL, sfx_swtchn as ::core::ffi::c_int);
            return true_0 as boolean;
        } else if key == g.m_controls.key_menu_save {
            M_StartControlPanel(g);
            S_StartSound(g, NULL, sfx_swtchn as ::core::ffi::c_int);
            M_SaveGame(g, 0 as ::core::ffi::c_int);
            return true_0 as boolean;
        } else if key == g.m_controls.key_menu_load {
            M_StartControlPanel(g);
            S_StartSound(g, NULL, sfx_swtchn as ::core::ffi::c_int);
            M_LoadGame(g, 0 as ::core::ffi::c_int);
            return true_0 as boolean;
        } else if key == g.m_controls.key_menu_volume {
            M_StartControlPanel(g);
            g.m_menu.currentMenu = MENU_SOUND;
            g.m_menu.itemOn = sfx_vol as ::core::ffi::c_int as ::core::ffi::c_short;
            S_StartSound(g, NULL, sfx_swtchn as ::core::ffi::c_int);
            return true_0 as boolean;
        } else if key == g.m_controls.key_menu_detail {
            M_ChangeDetail(g, 0 as ::core::ffi::c_int);
            S_StartSound(g, NULL, sfx_swtchn as ::core::ffi::c_int);
            return true_0 as boolean;
        } else if key == g.m_controls.key_menu_qsave {
            S_StartSound(g, NULL, sfx_swtchn as ::core::ffi::c_int);
            M_QuickSave(g);
            return true_0 as boolean;
        } else if key == g.m_controls.key_menu_endgame {
            S_StartSound(g, NULL, sfx_swtchn as ::core::ffi::c_int);
            M_EndGame(g, 0 as ::core::ffi::c_int);
            return true_0 as boolean;
        } else if key == g.m_controls.key_menu_messages {
            M_ChangeMessages(g, 0 as ::core::ffi::c_int);
            S_StartSound(g, NULL, sfx_swtchn as ::core::ffi::c_int);
            return true_0 as boolean;
        } else if key == g.m_controls.key_menu_qload {
            S_StartSound(g, NULL, sfx_swtchn as ::core::ffi::c_int);
            M_QuickLoad(g);
            return true_0 as boolean;
        } else if key == g.m_controls.key_menu_quit {
            S_StartSound(g, NULL, sfx_swtchn as ::core::ffi::c_int);
            M_QuitDOOM(g, 0 as ::core::ffi::c_int);
            return true_0 as boolean;
        } else if key == g.m_controls.key_menu_gamma {
            g.i_video.usegamma += 1;
            if g.i_video.usegamma > 4 as ::core::ffi::c_int {
                g.i_video.usegamma = 0 as ::core::ffi::c_int;
            }
            g.g_game.players[g.g_game.consoleplayer as usize].message = Some(g.m_menu.gammamsg[g.i_video.usegamma as usize]);
            I_SetPalette(g.alias(), W_CacheLumpName(g, "PLAYPAL", PU_CACHE as ::core::ffi::c_int) as *mut byte);
            return true_0 as boolean;
        }
    }
    if g.m_menu.menuactive == 0 {
        if key == g.m_controls.key_menu_activate {
            M_StartControlPanel(g);
            S_StartSound(g, NULL, sfx_swtchn as ::core::ffi::c_int);
            return true_0 as boolean;
        }
        return false_0 as boolean;
    }
    if key == g.m_controls.key_menu_down {
        loop {
            if g.m_menu.itemOn as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                > g.m_menu.menus[g.m_menu.currentMenu].numitems as ::core::ffi::c_int - 1 as ::core::ffi::c_int
            {
                g.m_menu.itemOn = 0 as ::core::ffi::c_short;
            } else {
                g.m_menu.itemOn += 1;
            }
            S_StartSound(g, NULL, sfx_pstop as ::core::ffi::c_int);
            if !(g.m_menu.menus[g.m_menu.currentMenu].items[g.m_menu.itemOn as usize].status as ::core::ffi::c_int
                == -(1 as ::core::ffi::c_int))
            {
                break;
            }
        }
        return true_0 as boolean;
    } else if key == g.m_controls.key_menu_up {
        loop {
            if g.m_menu.itemOn == 0 {
                g.m_menu.itemOn = (g.m_menu.menus[g.m_menu.currentMenu].numitems as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                    as ::core::ffi::c_short;
            } else {
                g.m_menu.itemOn -= 1;
            }
            S_StartSound(g, NULL, sfx_pstop as ::core::ffi::c_int);
            if !(g.m_menu.menus[g.m_menu.currentMenu].items[g.m_menu.itemOn as usize].status as ::core::ffi::c_int
                == -(1 as ::core::ffi::c_int))
            {
                break;
            }
        }
        return true_0 as boolean;
    } else if key == g.m_controls.key_menu_left {
        if g.m_menu.menus[g.m_menu.currentMenu].items[g.m_menu.itemOn as usize]
            .routine
            .is_some()
            && g.m_menu.menus[g.m_menu.currentMenu].items[g.m_menu.itemOn as usize].status as ::core::ffi::c_int
                == 2 as ::core::ffi::c_int
        {
            S_StartSound(g, NULL, sfx_stnmov as ::core::ffi::c_int);
            g.m_menu.menus[g.m_menu.currentMenu].items[g.m_menu.itemOn as usize]
                .routine
                .expect("non-null function pointer")(g, 0 as ::core::ffi::c_int);
        }
        return true_0 as boolean;
    } else if key == g.m_controls.key_menu_right {
        if g.m_menu.menus[g.m_menu.currentMenu].items[g.m_menu.itemOn as usize]
            .routine
            .is_some()
            && g.m_menu.menus[g.m_menu.currentMenu].items[g.m_menu.itemOn as usize].status as ::core::ffi::c_int
                == 2 as ::core::ffi::c_int
        {
            S_StartSound(g, NULL, sfx_stnmov as ::core::ffi::c_int);
            g.m_menu.menus[g.m_menu.currentMenu].items[g.m_menu.itemOn as usize]
                .routine
                .expect("non-null function pointer")(g, 1 as ::core::ffi::c_int);
        }
        return true_0 as boolean;
    } else if key == g.m_controls.key_menu_forward {
        if g.m_menu.menus[g.m_menu.currentMenu].items[g.m_menu.itemOn as usize]
            .routine
            .is_some()
            && g.m_menu.menus[g.m_menu.currentMenu].items[g.m_menu.itemOn as usize].status as ::core::ffi::c_int != 0
        {
            g.m_menu.menus[g.m_menu.currentMenu].lastOn = g.m_menu.itemOn;
            if g.m_menu.menus[g.m_menu.currentMenu].items[g.m_menu.itemOn as usize].status as ::core::ffi::c_int
                == 2 as ::core::ffi::c_int
            {
                g.m_menu.menus[g.m_menu.currentMenu].items[g.m_menu.itemOn as usize]
                    .routine
                    .expect("non-null function pointer")(g, 1 as ::core::ffi::c_int);
                S_StartSound(g, NULL, sfx_stnmov as ::core::ffi::c_int);
            } else {
                g.m_menu.menus[g.m_menu.currentMenu].items[g.m_menu.itemOn as usize]
                    .routine
                    .expect("non-null function pointer")(g.alias(), 
                    g.m_menu.itemOn as ::core::ffi::c_int
                );
                S_StartSound(g, NULL, sfx_pistol as ::core::ffi::c_int);
            }
        }
        return true_0 as boolean;
    } else if key == g.m_controls.key_menu_activate {
        g.m_menu.menus[g.m_menu.currentMenu].lastOn = g.m_menu.itemOn;
        M_ClearMenus(g);
        S_StartSound(g, NULL, sfx_swtchx as ::core::ffi::c_int);
        return true_0 as boolean;
    } else if key == g.m_controls.key_menu_back {
        g.m_menu.menus[g.m_menu.currentMenu].lastOn = g.m_menu.itemOn;
        if !g.m_menu.menus[g.m_menu.currentMenu].prevMenu.is_none() {
            g.m_menu.currentMenu = g.m_menu.menus[g.m_menu.currentMenu].prevMenu.unwrap();
            g.m_menu.itemOn = g.m_menu.menus[g.m_menu.currentMenu].lastOn;
            S_StartSound(g, NULL, sfx_swtchn as ::core::ffi::c_int);
        }
        return true_0 as boolean;
    } else if ch != 0 as ::core::ffi::c_int || IsNullKey(key) != 0 {
        i = g.m_menu.itemOn as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
        while i < g.m_menu.menus[g.m_menu.currentMenu].numitems as ::core::ffi::c_int {
            if g.m_menu.menus[g.m_menu.currentMenu].items[i as usize].alphaKey as ::core::ffi::c_int == ch {
                g.m_menu.itemOn = i as ::core::ffi::c_short;
                S_StartSound(g, NULL, sfx_pstop as ::core::ffi::c_int);
                return true_0 as boolean;
            }
            i += 1;
        }
        i = 0 as ::core::ffi::c_int;
        while i <= g.m_menu.itemOn as ::core::ffi::c_int {
            if g.m_menu.menus[g.m_menu.currentMenu].items[i as usize].alphaKey as ::core::ffi::c_int == ch {
                g.m_menu.itemOn = i as ::core::ffi::c_short;
                S_StartSound(g, NULL, sfx_pstop as ::core::ffi::c_int);
                return true_0 as boolean;
            }
            i += 1;
        }
    }
    return false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn M_StartControlPanel(g: &mut GameState) {
    if g.m_menu.menuactive != 0 {
        return;
    }
    g.m_menu.menuactive = 1 as boolean;
    g.m_menu.currentMenu = MENU_MAIN;
    g.m_menu.itemOn = g.m_menu.menus[g.m_menu.currentMenu].lastOn;
}
#[no_mangle]
pub unsafe extern "C" fn M_Drawer(g: &mut GameState) {
    let mut x: ::core::ffi::c_short;
    let mut y: ::core::ffi::c_short;
    let mut i: ::core::ffi::c_uint = 0;
    let mut max: ::core::ffi::c_uint = 0;
    let mut start: ::core::ffi::c_int = 0;
    g.m_menu.inhelpscreens = false_0 as boolean;
    if g.m_menu.messageToPrint != 0 {
        let message = g.m_menu.messageString.clone();
        y = (SCREENHEIGHT / 2 as ::core::ffi::c_int
            - M_StringHeight(g.alias(), &message) / 2 as ::core::ffi::c_int)
            as ::core::ffi::c_short;
        for line in message.split_terminator('\n') {
            // vanilla copied each line into an 80 byte buffer
            let line = &line[..line.len().min(79)];
            x = (SCREENWIDTH / 2 as ::core::ffi::c_int
                - M_StringWidth(g, line) / 2 as ::core::ffi::c_int) as ::core::ffi::c_short;
            M_WriteText(g, x as ::core::ffi::c_int, y as ::core::ffi::c_int, line);
            y = (y as ::core::ffi::c_int
                + (*g.hu_stuff.hu_font[0 as ::core::ffi::c_int as usize]).height as ::core::ffi::c_int)
                as ::core::ffi::c_short;
        }
        return;
    }
    if g.m_menu.menuactive == 0 {
        return;
    }
    if g.m_menu.menus[g.m_menu.currentMenu].routine.is_some() {
        g.m_menu.menus[g.m_menu.currentMenu].routine.expect("non-null function pointer")(g);
    }
    x = g.m_menu.menus[g.m_menu.currentMenu].x;
    y = g.m_menu.menus[g.m_menu.currentMenu].y;
    max = g.m_menu.menus[g.m_menu.currentMenu].numitems as ::core::ffi::c_uint;
    i = 0 as ::core::ffi::c_uint;
    while i < max {
        let item_name = g.m_menu.menus[g.m_menu.currentMenu].items[i as usize].name;
        if item_name[0] != 0 {
            let nul = item_name.iter().position(|&c| c == 0).unwrap_or(item_name.len());
            let name_s = ::core::str::from_utf8(&item_name[..nul]).unwrap_or("");
            V_DrawPatchDirect(g.alias(), 
                x as ::core::ffi::c_int,
                y as ::core::ffi::c_int,
                W_CacheLumpName(g, name_s, PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
            );
        }
        y = (y as ::core::ffi::c_int + LINEHEIGHT) as ::core::ffi::c_short;
        i = i.wrapping_add(1);
    }
    V_DrawPatchDirect(g.alias(), 
        x as ::core::ffi::c_int + SKULLXOFF,
        g.m_menu.menus[g.m_menu.currentMenu].y as ::core::ffi::c_int - 5 as ::core::ffi::c_int
            + g.m_menu.itemOn as ::core::ffi::c_int * LINEHEIGHT,
        W_CacheLumpName(g.alias(), (g.m_menu.skullName[g.m_menu.whichSkull as usize]), PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
    );
}
pub fn M_ClearMenus(g: &mut GameState) {
    g.m_menu.menuactive = 0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn M_SetupNextMenu(g: &mut GameState, menudef: usize) {
    g.m_menu.currentMenu = menudef;
    g.m_menu.itemOn = g.m_menu.menus[g.m_menu.currentMenu].lastOn;
}
#[no_mangle]
pub unsafe extern "C" fn M_Ticker(g: &mut GameState) {
    g.m_menu.skullAnimCounter -= 1;
    if g.m_menu.skullAnimCounter as ::core::ffi::c_int <= 0 as ::core::ffi::c_int {
        g.m_menu.whichSkull =
            (g.m_menu.whichSkull as ::core::ffi::c_int ^ 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
        g.m_menu.skullAnimCounter = 8 as ::core::ffi::c_short;
    }
}
#[no_mangle]
pub unsafe extern "C" fn M_Init(g: &mut GameState) {
    g.m_menu.currentMenu = MENU_MAIN;
    g.m_menu.menuactive = 0 as boolean;
    g.m_menu.itemOn = g.m_menu.menus[g.m_menu.currentMenu].lastOn;
    g.m_menu.whichSkull = 0 as ::core::ffi::c_short;
    g.m_menu.skullAnimCounter = 10 as ::core::ffi::c_short;
    g.m_menu.screenSize = g.m_menu.screenblocks - 3 as ::core::ffi::c_int;
    g.m_menu.messageToPrint = 0 as ::core::ffi::c_int;
    g.m_menu.messageString = String::new();
    g.m_menu.messageLastMenuActive = g.m_menu.menuactive as ::core::ffi::c_int;
    g.m_menu.quickSaveSlot = -(1 as ::core::ffi::c_int);
    match g.doomstat.gamemode as ::core::ffi::c_uint {
        2 => {
            g.m_menu.menus[MENU_MAIN].items[readthis as ::core::ffi::c_int as usize] =
                g.m_menu.menus[MENU_MAIN].items[quitdoom as ::core::ffi::c_int as usize];
            g.m_menu.menus[MENU_MAIN].numitems -= 1;
            g.m_menu.menus[MENU_MAIN].y =
                (g.m_menu.menus[MENU_MAIN].y as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as ::core::ffi::c_short;
            g.m_menu.menus[MENU_NEW].prevMenu = Some(MENU_MAIN);
        }
        0 => {}
        1 | 3 | _ => {}
    }
    if (g.doomstat.gameversion as ::core::ffi::c_uint)
        < exe_ultimate as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        g.m_menu.menus[MENU_EPI].numitems -= 1;
    }
}

pub struct MMenuState {
    pub lastx: ::core::ffi::c_int,
    pub mousex: ::core::ffi::c_int,
    pub lasty: ::core::ffi::c_int,
    pub mousey: ::core::ffi::c_int,
    pub mousewait: ::core::ffi::c_int,
    pub joywait: ::core::ffi::c_int,
    pub mouseSensitivity: ::core::ffi::c_int,
    pub showMessages: ::core::ffi::c_int,
    pub detailLevel: ::core::ffi::c_int,
    pub screenblocks: ::core::ffi::c_int,
    pub screenSize: ::core::ffi::c_int,
    pub quickSaveSlot: ::core::ffi::c_int,
    pub messageToPrint: ::core::ffi::c_int,
    pub messageString: String,
    pub messx: ::core::ffi::c_int,
    pub messy: ::core::ffi::c_int,
    pub messageLastMenuActive: ::core::ffi::c_int,
    pub messageNeedsInput: boolean,
    pub messageRoutine: Option<unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()>,
    pub gammamsg: [&'static str; 5],
    pub saveStringEnter: ::core::ffi::c_int,
    pub saveSlot: ::core::ffi::c_int,
    pub saveCharIndex: ::core::ffi::c_int,
    pub saveOldString: String,
    pub inhelpscreens: boolean,
    pub menuactive: boolean,
    pub savegamestrings: [String; 10],
    pub itemOn: ::core::ffi::c_short,
    pub skullAnimCounter: ::core::ffi::c_short,
    pub whichSkull: ::core::ffi::c_short,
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
    pub epi: ::core::ffi::c_int,
    pub detailNames: [&'static str; 2],
    pub msgNames: [&'static str; 2],
    pub quitsounds: [::core::ffi::c_int; 8],
    pub quitsounds2: [::core::ffi::c_int; 8],
}
impl MMenuState {
    pub const fn new() -> Self {
        Self {
            lastx: 0 as ::core::ffi::c_int,
            mousex: 0 as ::core::ffi::c_int,
            lasty: 0 as ::core::ffi::c_int,
            mousey: 0 as ::core::ffi::c_int,
            mousewait: 0 as ::core::ffi::c_int,
            joywait: 0 as ::core::ffi::c_int,
            mouseSensitivity: 5 as ::core::ffi::c_int,
            showMessages: 1 as ::core::ffi::c_int,
            detailLevel: 0 as ::core::ffi::c_int,
            screenblocks: 10 as ::core::ffi::c_int,
            screenSize: 0,
            quickSaveSlot: 0,
            messageToPrint: 0,
            messageString: String::new(),
            messx: 0,
            messy: 0,
            messageLastMenuActive: 0,
            messageNeedsInput: 0,
            messageRoutine: None,
            gammamsg: [GAMMALVL0, GAMMALVL1, GAMMALVL2, GAMMALVL3, GAMMALVL4],
            saveStringEnter: 0,
            saveSlot: 0,
            saveCharIndex: 0,
            saveOldString: String::new(),
            inhelpscreens: 0,
            menuactive: 0,
            savegamestrings: [String::new(), String::new(), String::new(), String::new(), String::new(), String::new(), String::new(), String::new(), String::new(), String::new()],
            itemOn: 0,
            skullAnimCounter: 0,
            whichSkull: 0,
            skullName: [
    "M_SKULL1",
    "M_SKULL2",
],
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
            detailNames: [
    "M_GDHIGH",
    "M_GDLOW",
],
            msgNames: [
    "M_MSGOFF",
    "M_MSGON",
],
            quitsounds: [
    sfx_pldeth as ::core::ffi::c_int,
    sfx_dmpain as ::core::ffi::c_int,
    sfx_popain as ::core::ffi::c_int,
    sfx_slop as ::core::ffi::c_int,
    sfx_telept as ::core::ffi::c_int,
    sfx_posit1 as ::core::ffi::c_int,
    sfx_posit3 as ::core::ffi::c_int,
    sfx_sgtatk as ::core::ffi::c_int,
],
            quitsounds2: [
    sfx_vilact as ::core::ffi::c_int,
    sfx_getpow as ::core::ffi::c_int,
    sfx_boscub as ::core::ffi::c_int,
    sfx_slop as ::core::ffi::c_int,
    sfx_skeswg as ::core::ffi::c_int,
    sfx_kntdth as ::core::ffi::c_int,
    sfx_bspact as ::core::ffi::c_int,
    sfx_sgtatk as ::core::ffi::c_int,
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
