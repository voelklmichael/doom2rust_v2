use crate::types::*;
use crate::src::d_main::{D_StartTitle};
use crate::src::g_game::{G_DeferedInitNew, G_LoadGame, G_SaveGame, G_ScreenShot};
use crate::src::i_system::{I_Error, I_Quit};
use crate::src::i_timer::{I_GetTime, I_WaitVBL};
use crate::src::i_video::{I_SetPalette};
use crate::src::m_misc::{M_StringCopy};
use crate::src::p_saveg::{P_SaveGameFile};
use crate::src::r_main::{R_SetViewSize};
use crate::src::s_sound::{S_SetMusicVolume, S_SetSfxVolume, S_StartSound};
use crate::src::v_video::{V_DrawPatchDirect};
use crate::src::w_wad::{W_CacheLumpName};
use crate::src::game::{GameState};
extern "C" {
    fn __ctype_toupper_loc() -> *mut *const __int32_t;
    static mut stderr: *mut FILE;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn fread(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __stream: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
}
#[inline]
unsafe extern "C" fn toupper(mut __c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return if __c >= -(128 as ::core::ffi::c_int) && __c < 256 as ::core::ffi::c_int {
        *(*__ctype_toupper_loc()).offset(__c as isize) as ::core::ffi::c_int
    } else {
        __c
    };
}
pub const KEY_ENTER: ::core::ffi::c_int = 13;
pub const KEY_BACKSPACE: ::core::ffi::c_int = 127;
#[no_mangle]
pub static mut MainMenu: [menuitem_t; 6] = unsafe {
    [
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_NGAME\0\0\0"),
            routine: Some(M_NewGame as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'n' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_OPTION\0\0"),
            routine: Some(M_Options as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'o' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_LOADG\0\0\0"),
            routine: Some(M_LoadGame as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'l' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_SAVEG\0\0\0"),
            routine: Some(M_SaveGame as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 's' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_RDTHIS\0\0"),
            routine: Some(M_ReadThis as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'r' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_QUITG\0\0\0"),
            routine: Some(M_QuitDOOM as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'q' as i32 as ::core::ffi::c_char,
        },
    ]
};
#[no_mangle]
pub static mut MainDef: menu_t = unsafe {
    menu_s {
        numitems: main_end as ::core::ffi::c_int as ::core::ffi::c_short,
        prevMenu: ::core::ptr::null::<menu_s>() as *mut menu_s,
        menuitems: &raw const MainMenu as *mut menuitem_t,
        routine: Some(M_DrawMainMenu as unsafe extern "C" fn(&mut GameState) -> ()),
        x: 97 as ::core::ffi::c_short,
        y: 64 as ::core::ffi::c_short,
        lastOn: 0 as ::core::ffi::c_short,
    }
};
#[no_mangle]
pub static mut EpisodeMenu: [menuitem_t; 4] = unsafe {
    [
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_EPI1\0\0\0\0"),
            routine: Some(M_Episode as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'k' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_EPI2\0\0\0\0"),
            routine: Some(M_Episode as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 't' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_EPI3\0\0\0\0"),
            routine: Some(M_Episode as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'i' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_EPI4\0\0\0\0"),
            routine: Some(M_Episode as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 't' as i32 as ::core::ffi::c_char,
        },
    ]
};
#[no_mangle]
pub static mut EpiDef: menu_t = unsafe {
    menu_s {
        numitems: ep_end as ::core::ffi::c_int as ::core::ffi::c_short,
        prevMenu: &raw const MainDef as *mut menu_s,
        menuitems: &raw const EpisodeMenu as *mut menuitem_t,
        routine: Some(M_DrawEpisode as unsafe extern "C" fn(&mut GameState) -> ()),
        x: 48 as ::core::ffi::c_short,
        y: 63 as ::core::ffi::c_short,
        lastOn: ep1 as ::core::ffi::c_int as ::core::ffi::c_short,
    }
};
#[no_mangle]
pub static mut NewGameMenu: [menuitem_t; 5] = unsafe {
    [
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_JKILL\0\0\0"),
            routine: Some(M_ChooseSkill as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'i' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_ROUGH\0\0\0"),
            routine: Some(M_ChooseSkill as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'h' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_HURT\0\0\0\0"),
            routine: Some(M_ChooseSkill as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'h' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_ULTRA\0\0\0"),
            routine: Some(M_ChooseSkill as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'u' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_NMARE\0\0\0"),
            routine: Some(M_ChooseSkill as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'n' as i32 as ::core::ffi::c_char,
        },
    ]
};
#[no_mangle]
pub static mut NewDef: menu_t = unsafe {
    menu_s {
        numitems: newg_end as ::core::ffi::c_int as ::core::ffi::c_short,
        prevMenu: &raw const EpiDef as *mut menu_s,
        menuitems: &raw const NewGameMenu as *mut menuitem_t,
        routine: Some(M_DrawNewGame as unsafe extern "C" fn(&mut GameState) -> ()),
        x: 48 as ::core::ffi::c_short,
        y: 63 as ::core::ffi::c_short,
        lastOn: hurtme as ::core::ffi::c_int as ::core::ffi::c_short,
    }
};
#[no_mangle]
pub static mut OptionsMenu: [menuitem_t; 8] = unsafe {
    [
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_ENDGAM\0\0"),
            routine: Some(M_EndGame as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'e' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_MESSG\0\0\0"),
            routine: Some(M_ChangeMessages as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'm' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_DETAIL\0\0"),
            routine: Some(M_ChangeDetail as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'g' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 2 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_SCRNSZ\0\0"),
            routine: Some(M_SizeDisplay as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 's' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: -(1 as ::core::ffi::c_int) as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: None,
            alphaKey: '\0' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 2 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_MSENS\0\0\0"),
            routine: Some(M_ChangeSensitivity as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'm' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: -(1 as ::core::ffi::c_int) as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: None,
            alphaKey: '\0' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_SVOL\0\0\0\0"),
            routine: Some(M_Sound as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 's' as i32 as ::core::ffi::c_char,
        },
    ]
};
#[no_mangle]
pub static mut OptionsDef: menu_t = unsafe {
    menu_s {
        numitems: opt_end as ::core::ffi::c_int as ::core::ffi::c_short,
        prevMenu: &raw const MainDef as *mut menu_s,
        menuitems: &raw const OptionsMenu as *mut menuitem_t,
        routine: Some(M_DrawOptions as unsafe extern "C" fn(&mut GameState) -> ()),
        x: 60 as ::core::ffi::c_short,
        y: 37 as ::core::ffi::c_short,
        lastOn: 0 as ::core::ffi::c_short,
    }
};
#[no_mangle]
pub static mut ReadMenu1: [menuitem_t; 1] = unsafe {
    [menuitem_t {
        status: 1 as ::core::ffi::c_short,
        name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
            *b"\0\0\0\0\0\0\0\0\0\0",
        ),
        routine: Some(M_ReadThis2 as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
        alphaKey: 0 as ::core::ffi::c_char,
    }]
};
#[no_mangle]
pub static mut ReadDef1: menu_t = unsafe {
    menu_s {
        numitems: read1_end as ::core::ffi::c_int as ::core::ffi::c_short,
        prevMenu: &raw const MainDef as *mut menu_s,
        menuitems: &raw const ReadMenu1 as *mut menuitem_t,
        routine: Some(M_DrawReadThis1 as unsafe extern "C" fn(&mut GameState) -> ()),
        x: 280 as ::core::ffi::c_short,
        y: 185 as ::core::ffi::c_short,
        lastOn: 0 as ::core::ffi::c_short,
    }
};
#[no_mangle]
pub static mut ReadMenu2: [menuitem_t; 1] = unsafe {
    [menuitem_t {
        status: 1 as ::core::ffi::c_short,
        name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
            *b"\0\0\0\0\0\0\0\0\0\0",
        ),
        routine: Some(M_FinishReadThis as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
        alphaKey: 0 as ::core::ffi::c_char,
    }]
};
#[no_mangle]
pub static mut ReadDef2: menu_t = unsafe {
    menu_s {
        numitems: read2_end as ::core::ffi::c_int as ::core::ffi::c_short,
        prevMenu: &raw const ReadDef1 as *mut menu_s,
        menuitems: &raw const ReadMenu2 as *mut menuitem_t,
        routine: Some(M_DrawReadThis2 as unsafe extern "C" fn(&mut GameState) -> ()),
        x: 330 as ::core::ffi::c_short,
        y: 175 as ::core::ffi::c_short,
        lastOn: 0 as ::core::ffi::c_short,
    }
};
#[no_mangle]
pub static mut SoundMenu: [menuitem_t; 4] = unsafe {
    [
        menuitem_t {
            status: 2 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_SFXVOL\0\0"),
            routine: Some(M_SfxVol as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 's' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: -(1 as ::core::ffi::c_int) as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: None,
            alphaKey: '\0' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 2 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_MUSVOL\0\0"),
            routine: Some(M_MusicVol as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: 'm' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: -(1 as ::core::ffi::c_int) as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: None,
            alphaKey: '\0' as i32 as ::core::ffi::c_char,
        },
    ]
};
#[no_mangle]
pub static mut SoundDef: menu_t = unsafe {
    menu_s {
        numitems: sound_end as ::core::ffi::c_int as ::core::ffi::c_short,
        prevMenu: &raw const OptionsDef as *mut menu_s,
        menuitems: &raw const SoundMenu as *mut menuitem_t,
        routine: Some(M_DrawSound as unsafe extern "C" fn(&mut GameState) -> ()),
        x: 80 as ::core::ffi::c_short,
        y: 64 as ::core::ffi::c_short,
        lastOn: 0 as ::core::ffi::c_short,
    }
};
#[no_mangle]
pub static mut LoadMenu: [menuitem_t; 6] = unsafe {
    [
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: Some(M_LoadSelect as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: '1' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: Some(M_LoadSelect as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: '2' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: Some(M_LoadSelect as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: '3' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: Some(M_LoadSelect as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: '4' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: Some(M_LoadSelect as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: '5' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: Some(M_LoadSelect as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: '6' as i32 as ::core::ffi::c_char,
        },
    ]
};
#[no_mangle]
pub static mut LoadDef: menu_t = unsafe {
    menu_s {
        numitems: load_end as ::core::ffi::c_int as ::core::ffi::c_short,
        prevMenu: &raw const MainDef as *mut menu_s,
        menuitems: &raw const LoadMenu as *mut menuitem_t,
        routine: Some(M_DrawLoad as unsafe extern "C" fn(&mut GameState) -> ()),
        x: 80 as ::core::ffi::c_short,
        y: 54 as ::core::ffi::c_short,
        lastOn: 0 as ::core::ffi::c_short,
    }
};
#[no_mangle]
pub static mut SaveMenu: [menuitem_t; 6] = unsafe {
    [
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: Some(M_SaveSelect as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: '1' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: Some(M_SaveSelect as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: '2' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: Some(M_SaveSelect as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: '3' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: Some(M_SaveSelect as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: '4' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: Some(M_SaveSelect as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: '5' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: Some(M_SaveSelect as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()),
            alphaKey: '6' as i32 as ::core::ffi::c_char,
        },
    ]
};
#[no_mangle]
pub static mut SaveDef: menu_t = unsafe {
    menu_s {
        numitems: load_end as ::core::ffi::c_int as ::core::ffi::c_short,
        prevMenu: &raw const MainDef as *mut menu_s,
        menuitems: &raw const SaveMenu as *mut menuitem_t,
        routine: Some(M_DrawSave as unsafe extern "C" fn(&mut GameState) -> ()),
        x: 80 as ::core::ffi::c_short,
        y: 54 as ::core::ffi::c_short,
        lastOn: 0 as ::core::ffi::c_short,
    }
};
#[no_mangle]
pub unsafe extern "C" fn M_ReadSaveStrings(g: &mut GameState) {
    let mut handle: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_int = 0;
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    i = 0 as ::core::ffi::c_int;
    while i < load_end as ::core::ffi::c_int {
        M_StringCopy(
            &raw mut name as *mut ::core::ffi::c_char,
            P_SaveGameFile(g, i),
            ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
        );
        handle = fopen(
            &raw mut name as *mut ::core::ffi::c_char,
            b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut FILE;
        if handle.is_null() {
            M_StringCopy(
                &raw mut *(&raw mut g.m_menu.savegamestrings as *mut [::core::ffi::c_char; 24])
                    .offset(i as isize) as *mut ::core::ffi::c_char,
                EMPTYSTRING.as_ptr(),
                SAVESTRINGSIZE as size_t,
            );
            LoadMenu[i as usize].status = 0 as ::core::ffi::c_short;
        } else {
            fread(
                (&raw mut g.m_menu.savegamestrings as *mut [::core::ffi::c_char; 24]).offset(i as isize)
                    as *mut [::core::ffi::c_char; 24] as *mut ::core::ffi::c_void,
                1 as size_t,
                SAVESTRINGSIZE as size_t,
                handle,
            );
            fclose(handle);
            LoadMenu[i as usize].status = 1 as ::core::ffi::c_short;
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
        W_CacheLumpName(g, 
            b"M_LOADG\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
    i = 0 as ::core::ffi::c_int;
    while i < load_end as ::core::ffi::c_int {
        M_DrawSaveLoadBorder(g, 
            LoadDef.x as ::core::ffi::c_int,
            LoadDef.y as ::core::ffi::c_int + LINEHEIGHT * i,
        );
        M_WriteText(g.alias(), 
            LoadDef.x as ::core::ffi::c_int,
            LoadDef.y as ::core::ffi::c_int + LINEHEIGHT * i,
            &raw mut *(&raw mut g.m_menu.savegamestrings as *mut [::core::ffi::c_char; 24])
                .offset(i as isize) as *mut ::core::ffi::c_char,
        );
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
        W_CacheLumpName(g, 
            b"M_LSLEFT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
    i = 0 as ::core::ffi::c_int;
    while i < 24 as ::core::ffi::c_int {
        V_DrawPatchDirect(g.alias(), 
            x,
            y + 7 as ::core::ffi::c_int,
            W_CacheLumpName(g, 
                b"M_LSCNTR\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                PU_CACHE as ::core::ffi::c_int,
            ) as *mut patch_t,
        );
        x += 8 as ::core::ffi::c_int;
        i += 1;
    }
    V_DrawPatchDirect(g.alias(), 
        x,
        y + 7 as ::core::ffi::c_int,
        W_CacheLumpName(g, 
            b"M_LSRGHT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_LoadSelect(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    M_StringCopy(
        &raw mut name as *mut ::core::ffi::c_char,
        P_SaveGameFile(g, choice),
        ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
    );
    G_LoadGame(g, &raw mut name as *mut ::core::ffi::c_char);
    M_ClearMenus(g);
}
#[no_mangle]
pub unsafe extern "C" fn M_LoadGame(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    if g.g_game.netgame != 0 {
        M_StartMessage(g, 
            b"you can't do load while in a net game!\n\npress a key.\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            NULL,
            false_0 as boolean,
        );
        return;
    }
    M_SetupNextMenu(g, &raw mut LoadDef);
    M_ReadSaveStrings(g);
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawSave(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    V_DrawPatchDirect(g.alias(), 
        72 as ::core::ffi::c_int,
        28 as ::core::ffi::c_int,
        W_CacheLumpName(g, 
            b"M_SAVEG\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
    i = 0 as ::core::ffi::c_int;
    while i < load_end as ::core::ffi::c_int {
        M_DrawSaveLoadBorder(g, 
            LoadDef.x as ::core::ffi::c_int,
            LoadDef.y as ::core::ffi::c_int + LINEHEIGHT * i,
        );
        M_WriteText(g.alias(), 
            LoadDef.x as ::core::ffi::c_int,
            LoadDef.y as ::core::ffi::c_int + LINEHEIGHT * i,
            &raw mut *(&raw mut g.m_menu.savegamestrings as *mut [::core::ffi::c_char; 24])
                .offset(i as isize) as *mut ::core::ffi::c_char,
        );
        i += 1;
    }
    if g.m_menu.saveStringEnter != 0 {
        i = M_StringWidth(g.alias(), 
            &raw mut *(&raw mut g.m_menu.savegamestrings as *mut [::core::ffi::c_char; 24])
                .offset(g.m_menu.saveSlot as isize) as *mut ::core::ffi::c_char,
        );
        M_WriteText(g.alias(), 
            LoadDef.x as ::core::ffi::c_int + i,
            LoadDef.y as ::core::ffi::c_int + LINEHEIGHT * g.m_menu.saveSlot,
            b"_\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn M_DoSave(g: &mut GameState, mut slot: ::core::ffi::c_int) {
    G_SaveGame(g.alias(), 
        slot,
        &raw mut *(&raw mut g.m_menu.savegamestrings as *mut [::core::ffi::c_char; 24]).offset(slot as isize)
            as *mut ::core::ffi::c_char,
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
    M_StringCopy(
        &raw mut g.m_menu.saveOldString as *mut ::core::ffi::c_char,
        &raw mut *(&raw mut g.m_menu.savegamestrings as *mut [::core::ffi::c_char; 24])
            .offset(choice as isize) as *mut ::core::ffi::c_char,
        SAVESTRINGSIZE as size_t,
    );
    if strcmp(
        &raw mut *(&raw mut g.m_menu.savegamestrings as *mut [::core::ffi::c_char; 24])
            .offset(choice as isize) as *mut ::core::ffi::c_char,
        EMPTYSTRING.as_ptr(),
    ) == 0
    {
        g.m_menu.savegamestrings[choice as usize][0 as ::core::ffi::c_int as usize] =
            0 as ::core::ffi::c_char;
    }
    g.m_menu.saveCharIndex = strlen(
        &raw mut *(&raw mut g.m_menu.savegamestrings as *mut [::core::ffi::c_char; 24])
            .offset(choice as isize) as *mut ::core::ffi::c_char,
    ) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn M_SaveGame(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    if g.g_game.usergame == 0 {
        M_StartMessage(g, 
            b"you can't save if you aren't playing!\n\npress a key.\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            NULL,
            false_0 as boolean,
        );
        return;
    }
    if g.g_game.gamestate as ::core::ffi::c_uint != GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint {
        return;
    }
    M_SetupNextMenu(g, &raw mut SaveDef);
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
        M_SetupNextMenu(g, &raw mut SaveDef);
        g.m_menu.quickSaveSlot = -(2 as ::core::ffi::c_int);
        return;
    }
    snprintf(
        &raw mut g.m_menu.tempstring as *mut ::core::ffi::c_char,
        80 as size_t,
        b"quicksave over your game named\n\n'%s'?\n\npress y or n.\0" as *const u8
            as *const ::core::ffi::c_char,
        &raw mut *(&raw mut g.m_menu.savegamestrings as *mut [::core::ffi::c_char; 24])
            .offset(g.m_menu.quickSaveSlot as isize) as *mut ::core::ffi::c_char,
    );
    M_StartMessage(g.alias(), 
        &raw mut g.m_menu.tempstring as *mut ::core::ffi::c_char,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()>,
            *mut ::core::ffi::c_void,
        >(Some(
            M_QuickSaveResponse as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> (),
        )),
        true_0 as boolean,
    );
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
        M_StartMessage(g, 
            b"you can't quickload during a netgame!\n\npress a key.\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            NULL,
            false_0 as boolean,
        );
        return;
    }
    if g.m_menu.quickSaveSlot < 0 as ::core::ffi::c_int {
        M_StartMessage(g, 
            b"you haven't picked a quicksave slot yet!\n\npress a key.\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            NULL,
            false_0 as boolean,
        );
        return;
    }
    snprintf(
        &raw mut g.m_menu.tempstring as *mut ::core::ffi::c_char,
        80 as size_t,
        b"do you want to quickload the game named\n\n'%s'?\n\npress y or n.\0" as *const u8
            as *const ::core::ffi::c_char,
        &raw mut *(&raw mut g.m_menu.savegamestrings as *mut [::core::ffi::c_char; 24])
            .offset(g.m_menu.quickSaveSlot as isize) as *mut ::core::ffi::c_char,
    );
    M_StartMessage(g.alias(), 
        &raw mut g.m_menu.tempstring as *mut ::core::ffi::c_char,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()>,
            *mut ::core::ffi::c_void,
        >(Some(
            M_QuickLoadResponse as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> (),
        )),
        true_0 as boolean,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawReadThis1(g: &mut GameState) {
    let mut lumpname: *mut ::core::ffi::c_char =
        b"CREDIT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut skullx: ::core::ffi::c_int = 330 as ::core::ffi::c_int;
    let mut skully: ::core::ffi::c_int = 175 as ::core::ffi::c_int;
    g.m_menu.inhelpscreens = true_0 as boolean;
    match g.doomstat.gameversion as ::core::ffi::c_uint {
        1 | 2 | 3 | 4 | 5 => {
            if g.doomstat.gamemode as ::core::ffi::c_uint
                == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                lumpname = b"HELP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                skullx = 330 as ::core::ffi::c_int;
                skully = 165 as ::core::ffi::c_int;
            } else {
                lumpname = b"HELP2\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                skullx = 280 as ::core::ffi::c_int;
                skully = 185 as ::core::ffi::c_int;
            }
        }
        6 | 9 => {
            lumpname =
                b"HELP1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
        7 | 8 => {
            lumpname =
                b"HELP\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
        _ => {
            I_Error(g, 
                b"Unhandled game version\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
    }
    lumpname = lumpname;
    V_DrawPatchDirect(g.alias(), 
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        W_CacheLumpName(g, lumpname, PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
    );
    ReadDef1.x = skullx as ::core::ffi::c_short;
    ReadDef1.y = skully as ::core::ffi::c_short;
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawReadThis2(g: &mut GameState) {
    g.m_menu.inhelpscreens = true_0 as boolean;
    V_DrawPatchDirect(g.alias(), 
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        W_CacheLumpName(g, 
            b"HELP1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawSound(g: &mut GameState) {
    V_DrawPatchDirect(g.alias(), 
        60 as ::core::ffi::c_int,
        38 as ::core::ffi::c_int,
        W_CacheLumpName(g, 
            b"M_SVOL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
    M_DrawThermo(g.alias(), 
        SoundDef.x as ::core::ffi::c_int,
        SoundDef.y as ::core::ffi::c_int
            + LINEHEIGHT * (sfx_vol as ::core::ffi::c_int + 1 as ::core::ffi::c_int),
        16 as ::core::ffi::c_int,
        g.s_sound.sfxVolume,
    );
    M_DrawThermo(g.alias(), 
        SoundDef.x as ::core::ffi::c_int,
        SoundDef.y as ::core::ffi::c_int
            + LINEHEIGHT * (music_vol as ::core::ffi::c_int + 1 as ::core::ffi::c_int),
        16 as ::core::ffi::c_int,
        g.s_sound.musicVolume,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_Sound(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    M_SetupNextMenu(g, &raw mut SoundDef);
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
        W_CacheLumpName(g, 
            b"M_DOOM\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawNewGame(g: &mut GameState) {
    V_DrawPatchDirect(g.alias(), 
        96 as ::core::ffi::c_int,
        14 as ::core::ffi::c_int,
        W_CacheLumpName(g, 
            b"M_NEWG\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
    V_DrawPatchDirect(g.alias(), 
        54 as ::core::ffi::c_int,
        38 as ::core::ffi::c_int,
        W_CacheLumpName(g, 
            b"M_SKILL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_NewGame(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    if g.g_game.netgame != 0 && g.g_game.demoplayback == 0 {
        M_StartMessage(g, 
            b"you can't start a new game\nwhile in a network game.\n\npress a key.\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            NULL,
            false_0 as boolean,
        );
        return;
    }
    if g.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        || g.doomstat.gameversion as ::core::ffi::c_uint
            == exe_chex as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        M_SetupNextMenu(g, &raw mut NewDef);
    } else {
        M_SetupNextMenu(g, &raw mut EpiDef);
    };
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawEpisode(g: &mut GameState) {
    V_DrawPatchDirect(g.alias(), 
        54 as ::core::ffi::c_int,
        38 as ::core::ffi::c_int,
        W_CacheLumpName(g, 
            b"M_EPISOD\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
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
        M_StartMessage(g, 
            b"are you sure? this skill level\nisn't even remotely fair.\n\npress y or n.\0"
                as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            ::core::mem::transmute::<
                Option<unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()>,
                *mut ::core::ffi::c_void,
            >(Some(
                M_VerifyNightmare as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> (),
            )),
            true_0 as boolean,
        );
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
        M_StartMessage(g, 
            b"this is the shareware version of doom.\n\nyou need to order the entire trilogy.\n\npress a key.\0"
                as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            NULL,
            false_0 as boolean,
        );
        M_SetupNextMenu(g, &raw mut ReadDef1);
        return;
    }
    if g.doomstat.gamemode as ::core::ffi::c_uint == registered as ::core::ffi::c_int as ::core::ffi::c_uint
        && choice > 2 as ::core::ffi::c_int
    {
        fprintf(
            stderr,
            b"M_Episode: 4th episode requires UltimateDOOM\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        choice = 0 as ::core::ffi::c_int;
    }
    g.m_menu.epi = choice;
    M_SetupNextMenu(g, &raw mut NewDef);
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawOptions(g: &mut GameState) {
    V_DrawPatchDirect(g.alias(), 
        108 as ::core::ffi::c_int,
        15 as ::core::ffi::c_int,
        W_CacheLumpName(g, 
            b"M_OPTTTL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
    V_DrawPatchDirect(g.alias(), 
        OptionsDef.x as ::core::ffi::c_int + 175 as ::core::ffi::c_int,
        OptionsDef.y as ::core::ffi::c_int + LINEHEIGHT * detail as ::core::ffi::c_int,
        W_CacheLumpName(g.alias(), 
            g.m_menu.detailNames[g.m_menu.detailLevel as usize],
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
    V_DrawPatchDirect(g.alias(), 
        OptionsDef.x as ::core::ffi::c_int + 120 as ::core::ffi::c_int,
        OptionsDef.y as ::core::ffi::c_int + LINEHEIGHT * messages as ::core::ffi::c_int,
        W_CacheLumpName(g.alias(), 
            g.m_menu.msgNames[g.m_menu.showMessages as usize],
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
    M_DrawThermo(g.alias(), 
        OptionsDef.x as ::core::ffi::c_int,
        OptionsDef.y as ::core::ffi::c_int
            + LINEHEIGHT * (mousesens as ::core::ffi::c_int + 1 as ::core::ffi::c_int),
        10 as ::core::ffi::c_int,
        g.m_menu.mouseSensitivity,
    );
    M_DrawThermo(g.alias(), 
        OptionsDef.x as ::core::ffi::c_int,
        OptionsDef.y as ::core::ffi::c_int
            + LINEHEIGHT * (scrnsize as ::core::ffi::c_int + 1 as ::core::ffi::c_int),
        9 as ::core::ffi::c_int,
        g.m_menu.screenSize,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_Options(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    M_SetupNextMenu(g, &raw mut OptionsDef);
}
#[no_mangle]
pub unsafe extern "C" fn M_ChangeMessages(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    choice = 0 as ::core::ffi::c_int;
    g.m_menu.showMessages = 1 as ::core::ffi::c_int - g.m_menu.showMessages;
    if g.m_menu.showMessages == 0 {
        g.g_game.players[g.g_game.consoleplayer as usize].message = b"Messages OFF\0" as *const u8
            as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    } else {
        g.g_game.players[g.g_game.consoleplayer as usize].message =
            b"Messages ON\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    }
    g.hu_stuff.message_dontfuckwithme = true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn M_EndGameResponse(g: &mut GameState, mut key: ::core::ffi::c_int) {
    if key != g.m_controls.key_menu_confirm {
        return;
    }
    (*g.m_menu.currentMenu).lastOn = g.m_menu.itemOn;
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
        M_StartMessage(g, 
            b"you can't end a netgame!\n\npress a key.\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            NULL,
            false_0 as boolean,
        );
        return;
    }
    M_StartMessage(g, 
        b"are you sure you want to end the game?\n\npress y or n.\0" as *const u8
            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()>,
            *mut ::core::ffi::c_void,
        >(Some(
            M_EndGameResponse as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> (),
        )),
        true_0 as boolean,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_ReadThis(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    choice = 0 as ::core::ffi::c_int;
    M_SetupNextMenu(g, &raw mut ReadDef1);
}
#[no_mangle]
pub unsafe extern "C" fn M_ReadThis2(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    if g.doomstat.gameversion as ::core::ffi::c_uint
        <= exe_doom_1_9 as ::core::ffi::c_int as ::core::ffi::c_uint
        && g.doomstat.gamemode as ::core::ffi::c_uint
            != commercial as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        choice = 0 as ::core::ffi::c_int;
        M_SetupNextMenu(g, &raw mut ReadDef2);
    } else {
        M_FinishReadThis(g, 0 as ::core::ffi::c_int);
    };
}
#[no_mangle]
pub unsafe extern "C" fn M_FinishReadThis(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    choice = 0 as ::core::ffi::c_int;
    M_SetupNextMenu(g, &raw mut MainDef);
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
unsafe extern "C" fn M_SelectEndMessage(g: &mut GameState) -> *mut ::core::ffi::c_char {
    let mut endmsg: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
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
        endmsg = &raw mut g.dstrings.doom1_endmsg as *mut *mut ::core::ffi::c_char;
    } else {
        endmsg = &raw mut g.dstrings.doom2_endmsg as *mut *mut ::core::ffi::c_char;
    }
    return *endmsg.offset((g.d_loop.gametic % NUM_QUITMESSAGES) as isize);
}
#[no_mangle]
pub unsafe extern "C" fn M_QuitDOOM(g: &mut GameState, mut choice: ::core::ffi::c_int) {
    snprintf(
        &raw mut g.m_menu.endstring as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 160]>() as size_t,
        b"%s\n\n(press y to quit to dos.)\0" as *const u8 as *const ::core::ffi::c_char,
        M_SelectEndMessage(g),
    );
    M_StartMessage(g.alias(), 
        &raw mut g.m_menu.endstring as *mut ::core::ffi::c_char,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()>,
            *mut ::core::ffi::c_void,
        >(Some(
            M_QuitResponse as unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> (),
        )),
        true_0 as boolean,
    );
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
            b"High detail\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    } else {
        g.g_game.players[g.g_game.consoleplayer as usize].message =
            b"Low detail\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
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
        W_CacheLumpName(g, 
            b"M_THERML\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
    xx += 8 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < thermWidth {
        V_DrawPatchDirect(g.alias(), 
            xx,
            y,
            W_CacheLumpName(g, 
                b"M_THERMM\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                PU_CACHE as ::core::ffi::c_int,
            ) as *mut patch_t,
        );
        xx += 8 as ::core::ffi::c_int;
        i += 1;
    }
    V_DrawPatchDirect(g.alias(), 
        xx,
        y,
        W_CacheLumpName(g, 
            b"M_THERMR\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
    V_DrawPatchDirect(g.alias(), 
        x + 8 as ::core::ffi::c_int + thermDot * 8 as ::core::ffi::c_int,
        y,
        W_CacheLumpName(g, 
            b"M_THERMO\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawEmptyCell(g: &mut GameState, mut menu: *mut menu_t, mut item: ::core::ffi::c_int) {
    V_DrawPatchDirect(g.alias(), 
        (*menu).x as ::core::ffi::c_int - 10 as ::core::ffi::c_int,
        (*menu).y as ::core::ffi::c_int + item * LINEHEIGHT - 1 as ::core::ffi::c_int,
        W_CacheLumpName(g, 
            b"M_CELL1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawSelCell(g: &mut GameState, mut menu: *mut menu_t, mut item: ::core::ffi::c_int) {
    V_DrawPatchDirect(g.alias(), 
        (*menu).x as ::core::ffi::c_int - 10 as ::core::ffi::c_int,
        (*menu).y as ::core::ffi::c_int + item * LINEHEIGHT - 1 as ::core::ffi::c_int,
        W_CacheLumpName(g, 
            b"M_CELL2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_StartMessage(g: &mut GameState, 
    mut string: *mut ::core::ffi::c_char,
    mut routine: *mut ::core::ffi::c_void,
    mut input: boolean,
) {
    g.m_menu.messageLastMenuActive = g.m_menu.menuactive as ::core::ffi::c_int;
    g.m_menu.messageToPrint = 1 as ::core::ffi::c_int;
    g.m_menu.messageString = string;
    g.m_menu.messageRoutine = ::core::mem::transmute::<
        *mut ::core::ffi::c_void,
        Option<unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()>,
    >(routine);
    g.m_menu.messageNeedsInput = input;
    g.m_menu.menuactive = true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn M_StopMessage(g: &mut GameState) {
    g.m_menu.menuactive = g.m_menu.messageLastMenuActive as boolean;
    g.m_menu.messageToPrint = 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn M_StringWidth(g: &mut GameState, mut string: *mut ::core::ffi::c_char) -> ::core::ffi::c_int {
    let mut i: size_t = 0;
    let mut w: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut c: ::core::ffi::c_int = 0;
    i = 0 as size_t;
    while i < strlen(string) {
        c = ({
            let mut __res: ::core::ffi::c_int = 0;
            if ::core::mem::size_of::<::core::ffi::c_char>() as usize > 1 as usize {
                if 0 != 0 {
                    let mut __c: ::core::ffi::c_int =
                        *string.offset(i as isize) as ::core::ffi::c_int;
                    __res =
                        (if __c < -(128 as ::core::ffi::c_int) || __c > 255 as ::core::ffi::c_int {
                            __c as __int32_t
                        } else {
                            *(*__ctype_toupper_loc()).offset(__c as isize)
                        }) as ::core::ffi::c_int;
                } else {
                    __res = toupper(*string.offset(i as isize) as ::core::ffi::c_int);
                }
            } else {
                __res = *(*__ctype_toupper_loc())
                    .offset(*string.offset(i as isize) as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int;
            }
            __res
        }) - HU_FONTSTART;
        if c < 0 as ::core::ffi::c_int || c >= HU_FONTSIZE {
            w += 4 as ::core::ffi::c_int;
        } else {
            w += (*g.hu_stuff.hu_font[c as usize]).width as ::core::ffi::c_int;
        }
        i = i.wrapping_add(1);
    }
    return w;
}
#[no_mangle]
pub unsafe extern "C" fn M_StringHeight(g: &mut GameState, 
    mut string: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut i: size_t = 0;
    let mut h: ::core::ffi::c_int = 0;
    let mut height: ::core::ffi::c_int =
        (*g.hu_stuff.hu_font[0 as ::core::ffi::c_int as usize]).height as ::core::ffi::c_int;
    h = height;
    i = 0 as size_t;
    while i < strlen(string) {
        if *string.offset(i as isize) as ::core::ffi::c_int == '\n' as i32 {
            h += height;
        }
        i = i.wrapping_add(1);
    }
    return h;
}
#[no_mangle]
pub unsafe extern "C" fn M_WriteText(g: &mut GameState, 
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut string: *mut ::core::ffi::c_char,
) {
    let mut w: ::core::ffi::c_int = 0;
    let mut ch: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut c: ::core::ffi::c_int = 0;
    let mut cx: ::core::ffi::c_int = 0;
    let mut cy: ::core::ffi::c_int = 0;
    ch = string;
    cx = x;
    cy = y;
    loop {
        let fresh1 = ch;
        ch = ch.offset(1);
        c = *fresh1 as ::core::ffi::c_int;
        if c == 0 {
            break;
        }
        if c == '\n' as i32 {
            cx = x;
            cy += 12 as ::core::ffi::c_int;
        } else {
            c = ({
                let mut __res: ::core::ffi::c_int = 0;
                if ::core::mem::size_of::<::core::ffi::c_int>() as usize > 1 as usize {
                    if 0 != 0 {
                        let mut __c: ::core::ffi::c_int = c;
                        __res = (if __c < -(128 as ::core::ffi::c_int)
                            || __c > 255 as ::core::ffi::c_int
                        {
                            __c as __int32_t
                        } else {
                            *(*__ctype_toupper_loc()).offset(__c as isize)
                        }) as ::core::ffi::c_int;
                    } else {
                        __res = toupper(c);
                    }
                } else {
                    __res = *(*__ctype_toupper_loc()).offset(c as isize) as ::core::ffi::c_int;
                }
                __res
            }) - HU_FONTSTART;
            if c < 0 as ::core::ffi::c_int || c >= HU_FONTSIZE {
                cx += 4 as ::core::ffi::c_int;
            } else {
                w = (*g.hu_stuff.hu_font[c as usize]).width as ::core::ffi::c_int;
                if cx + w > SCREENWIDTH {
                    break;
                }
                V_DrawPatchDirect(g.alias(), cx, cy, g.hu_stuff.hu_font[c as usize]);
                cx += w;
            }
        }
    }
}
unsafe extern "C" fn IsNullKey(mut key: ::core::ffi::c_int) -> boolean {
    return (key == KEY_PAUSE || key == KEY_CAPSLOCK || key == KEY_SCRLCK || key == KEY_NUMLOCK)
        as ::core::ffi::c_int as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn M_Responder(g: &mut GameState, mut ev: *mut event_t) -> boolean {
    let mut ch: ::core::ffi::c_int = 0;
    let mut key: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    static mut joywait: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    static mut mousewait: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    static mut mousey: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    static mut lasty: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    static mut mousex: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    static mut lastx: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
        && joywait < I_GetTime(g)
    {
        if (*ev).data3 < 0 as ::core::ffi::c_int {
            key = g.m_controls.key_menu_up;
            joywait = I_GetTime(g) + 5 as ::core::ffi::c_int;
        } else if (*ev).data3 > 0 as ::core::ffi::c_int {
            key = g.m_controls.key_menu_down;
            joywait = I_GetTime(g) + 5 as ::core::ffi::c_int;
        }
        if (*ev).data2 < 0 as ::core::ffi::c_int {
            key = g.m_controls.key_menu_left;
            joywait = I_GetTime(g) + 2 as ::core::ffi::c_int;
        } else if (*ev).data2 > 0 as ::core::ffi::c_int {
            key = g.m_controls.key_menu_right;
            joywait = I_GetTime(g) + 2 as ::core::ffi::c_int;
        }
        if (*ev).data1 & 1 as ::core::ffi::c_int != 0 {
            key = g.m_controls.key_menu_forward;
            joywait = I_GetTime(g) + 5 as ::core::ffi::c_int;
        }
        if (*ev).data1 & 2 as ::core::ffi::c_int != 0 {
            key = g.m_controls.key_menu_back;
            joywait = I_GetTime(g) + 5 as ::core::ffi::c_int;
        }
        if g.m_controls.joybmenu >= 0 as ::core::ffi::c_int
            && (*ev).data1 & (1 as ::core::ffi::c_int) << g.m_controls.joybmenu != 0 as ::core::ffi::c_int
        {
            key = g.m_controls.key_menu_activate;
            joywait = I_GetTime(g) + 5 as ::core::ffi::c_int;
        }
    } else if (*ev).type_0 as ::core::ffi::c_uint
        == ev_mouse as ::core::ffi::c_int as ::core::ffi::c_uint
        && mousewait < I_GetTime(g)
    {
        mousey += (*ev).data3;
        if mousey < lasty - 30 as ::core::ffi::c_int {
            key = g.m_controls.key_menu_down;
            mousewait = I_GetTime(g) + 5 as ::core::ffi::c_int;
            lasty -= 30 as ::core::ffi::c_int;
            mousey = lasty;
        } else if mousey > lasty + 30 as ::core::ffi::c_int {
            key = g.m_controls.key_menu_up;
            mousewait = I_GetTime(g) + 5 as ::core::ffi::c_int;
            lasty += 30 as ::core::ffi::c_int;
            mousey = lasty;
        }
        mousex += (*ev).data2;
        if mousex < lastx - 30 as ::core::ffi::c_int {
            key = g.m_controls.key_menu_left;
            mousewait = I_GetTime(g) + 5 as ::core::ffi::c_int;
            lastx -= 30 as ::core::ffi::c_int;
            mousex = lastx;
        } else if mousex > lastx + 30 as ::core::ffi::c_int {
            key = g.m_controls.key_menu_right;
            mousewait = I_GetTime(g) + 5 as ::core::ffi::c_int;
            lastx += 30 as ::core::ffi::c_int;
            mousex = lastx;
        }
        if (*ev).data1 & 1 as ::core::ffi::c_int != 0 {
            key = g.m_controls.key_menu_forward;
            mousewait = I_GetTime(g) + 15 as ::core::ffi::c_int;
        }
        if (*ev).data1 & 2 as ::core::ffi::c_int != 0 {
            key = g.m_controls.key_menu_back;
            mousewait = I_GetTime(g) + 15 as ::core::ffi::c_int;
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
                    g.m_menu.savegamestrings[g.m_menu.saveSlot as usize][g.m_menu.saveCharIndex as usize] =
                        0 as ::core::ffi::c_char;
                }
            }
            KEY_ESCAPE => {
                g.m_menu.saveStringEnter = 0 as ::core::ffi::c_int;
                M_StringCopy(
                    &raw mut *(&raw mut g.m_menu.savegamestrings as *mut [::core::ffi::c_char; 24])
                        .offset(g.m_menu.saveSlot as isize) as *mut ::core::ffi::c_char,
                    &raw mut g.m_menu.saveOldString as *mut ::core::ffi::c_char,
                    SAVESTRINGSIZE as size_t,
                );
            }
            KEY_ENTER => {
                g.m_menu.saveStringEnter = 0 as ::core::ffi::c_int;
                if g.m_menu.savegamestrings[g.m_menu.saveSlot as usize][0 as ::core::ffi::c_int as usize] != 0 {
                    M_DoSave(g.alias(), g.m_menu.saveSlot);
                }
            }
            _ => {
                if g.i_input.vanilla_keyboard_mapping != 0 {
                    ch = key;
                }
                ch = ({
                    let mut __res: ::core::ffi::c_int = 0;
                    if ::core::mem::size_of::<::core::ffi::c_int>() as usize > 1 as usize {
                        if 0 != 0 {
                            let mut __c: ::core::ffi::c_int = ch;
                            __res = (if __c < -(128 as ::core::ffi::c_int)
                                || __c > 255 as ::core::ffi::c_int
                            {
                                __c as __int32_t
                            } else {
                                *(*__ctype_toupper_loc()).offset(__c as isize)
                            }) as ::core::ffi::c_int;
                        } else {
                            __res = toupper(ch);
                        }
                    } else {
                        __res = *(*__ctype_toupper_loc()).offset(ch as isize) as ::core::ffi::c_int;
                    }
                    __res
                });
                if !(ch != ' ' as i32
                    && (ch - HU_FONTSTART < 0 as ::core::ffi::c_int
                        || ch - HU_FONTSTART >= HU_FONTSIZE))
                {
                    if ch >= 32 as ::core::ffi::c_int
                        && ch <= 127 as ::core::ffi::c_int
                        && g.m_menu.saveCharIndex < SAVESTRINGSIZE - 1 as ::core::ffi::c_int
                        && M_StringWidth(g.alias(), 
                            &raw mut *(&raw mut g.m_menu.savegamestrings as *mut [::core::ffi::c_char; 24])
                                .offset(g.m_menu.saveSlot as isize)
                                as *mut ::core::ffi::c_char,
                        ) < (SAVESTRINGSIZE - 2 as ::core::ffi::c_int) * 8 as ::core::ffi::c_int
                    {
                        let fresh0 = g.m_menu.saveCharIndex;
                        g.m_menu.saveCharIndex = g.m_menu.saveCharIndex + 1;
                        g.m_menu.savegamestrings[g.m_menu.saveSlot as usize][fresh0 as usize] =
                            ch as ::core::ffi::c_char;
                        g.m_menu.savegamestrings[g.m_menu.saveSlot as usize][g.m_menu.saveCharIndex as usize] =
                            0 as ::core::ffi::c_char;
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
                g.m_menu.currentMenu = &raw mut ReadDef2;
            } else {
                g.m_menu.currentMenu = &raw mut ReadDef1;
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
            g.m_menu.currentMenu = &raw mut SoundDef;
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
            g.g_game.players[g.g_game.consoleplayer as usize].message =
                &raw mut *(&raw mut g.m_menu.gammamsg as *mut [::core::ffi::c_char; 26])
                    .offset(g.i_video.usegamma as isize) as *mut ::core::ffi::c_char;
            I_SetPalette(g.alias(), W_CacheLumpName(g, 
                b"PLAYPAL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                PU_CACHE as ::core::ffi::c_int,
            ) as *mut byte);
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
                > (*g.m_menu.currentMenu).numitems as ::core::ffi::c_int - 1 as ::core::ffi::c_int
            {
                g.m_menu.itemOn = 0 as ::core::ffi::c_short;
            } else {
                g.m_menu.itemOn += 1;
            }
            S_StartSound(g, NULL, sfx_pstop as ::core::ffi::c_int);
            if !((*(*g.m_menu.currentMenu).menuitems.offset(g.m_menu.itemOn as isize)).status as ::core::ffi::c_int
                == -(1 as ::core::ffi::c_int))
            {
                break;
            }
        }
        return true_0 as boolean;
    } else if key == g.m_controls.key_menu_up {
        loop {
            if g.m_menu.itemOn == 0 {
                g.m_menu.itemOn = ((*g.m_menu.currentMenu).numitems as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                    as ::core::ffi::c_short;
            } else {
                g.m_menu.itemOn -= 1;
            }
            S_StartSound(g, NULL, sfx_pstop as ::core::ffi::c_int);
            if !((*(*g.m_menu.currentMenu).menuitems.offset(g.m_menu.itemOn as isize)).status as ::core::ffi::c_int
                == -(1 as ::core::ffi::c_int))
            {
                break;
            }
        }
        return true_0 as boolean;
    } else if key == g.m_controls.key_menu_left {
        if (*(*g.m_menu.currentMenu).menuitems.offset(g.m_menu.itemOn as isize))
            .routine
            .is_some()
            && (*(*g.m_menu.currentMenu).menuitems.offset(g.m_menu.itemOn as isize)).status as ::core::ffi::c_int
                == 2 as ::core::ffi::c_int
        {
            S_StartSound(g, NULL, sfx_stnmov as ::core::ffi::c_int);
            (*(*g.m_menu.currentMenu).menuitems.offset(g.m_menu.itemOn as isize))
                .routine
                .expect("non-null function pointer")(g, 0 as ::core::ffi::c_int);
        }
        return true_0 as boolean;
    } else if key == g.m_controls.key_menu_right {
        if (*(*g.m_menu.currentMenu).menuitems.offset(g.m_menu.itemOn as isize))
            .routine
            .is_some()
            && (*(*g.m_menu.currentMenu).menuitems.offset(g.m_menu.itemOn as isize)).status as ::core::ffi::c_int
                == 2 as ::core::ffi::c_int
        {
            S_StartSound(g, NULL, sfx_stnmov as ::core::ffi::c_int);
            (*(*g.m_menu.currentMenu).menuitems.offset(g.m_menu.itemOn as isize))
                .routine
                .expect("non-null function pointer")(g, 1 as ::core::ffi::c_int);
        }
        return true_0 as boolean;
    } else if key == g.m_controls.key_menu_forward {
        if (*(*g.m_menu.currentMenu).menuitems.offset(g.m_menu.itemOn as isize))
            .routine
            .is_some()
            && (*(*g.m_menu.currentMenu).menuitems.offset(g.m_menu.itemOn as isize)).status as ::core::ffi::c_int != 0
        {
            (*g.m_menu.currentMenu).lastOn = g.m_menu.itemOn;
            if (*(*g.m_menu.currentMenu).menuitems.offset(g.m_menu.itemOn as isize)).status as ::core::ffi::c_int
                == 2 as ::core::ffi::c_int
            {
                (*(*g.m_menu.currentMenu).menuitems.offset(g.m_menu.itemOn as isize))
                    .routine
                    .expect("non-null function pointer")(g, 1 as ::core::ffi::c_int);
                S_StartSound(g, NULL, sfx_stnmov as ::core::ffi::c_int);
            } else {
                (*(*g.m_menu.currentMenu).menuitems.offset(g.m_menu.itemOn as isize))
                    .routine
                    .expect("non-null function pointer")(g.alias(), 
                    g.m_menu.itemOn as ::core::ffi::c_int
                );
                S_StartSound(g, NULL, sfx_pistol as ::core::ffi::c_int);
            }
        }
        return true_0 as boolean;
    } else if key == g.m_controls.key_menu_activate {
        (*g.m_menu.currentMenu).lastOn = g.m_menu.itemOn;
        M_ClearMenus(g);
        S_StartSound(g, NULL, sfx_swtchx as ::core::ffi::c_int);
        return true_0 as boolean;
    } else if key == g.m_controls.key_menu_back {
        (*g.m_menu.currentMenu).lastOn = g.m_menu.itemOn;
        if !(*g.m_menu.currentMenu).prevMenu.is_null() {
            g.m_menu.currentMenu = (*g.m_menu.currentMenu).prevMenu as *mut menu_t;
            g.m_menu.itemOn = (*g.m_menu.currentMenu).lastOn;
            S_StartSound(g, NULL, sfx_swtchn as ::core::ffi::c_int);
        }
        return true_0 as boolean;
    } else if ch != 0 as ::core::ffi::c_int || IsNullKey(key) != 0 {
        i = g.m_menu.itemOn as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
        while i < (*g.m_menu.currentMenu).numitems as ::core::ffi::c_int {
            if (*(*g.m_menu.currentMenu).menuitems.offset(i as isize)).alphaKey as ::core::ffi::c_int == ch {
                g.m_menu.itemOn = i as ::core::ffi::c_short;
                S_StartSound(g, NULL, sfx_pstop as ::core::ffi::c_int);
                return true_0 as boolean;
            }
            i += 1;
        }
        i = 0 as ::core::ffi::c_int;
        while i <= g.m_menu.itemOn as ::core::ffi::c_int {
            if (*(*g.m_menu.currentMenu).menuitems.offset(i as isize)).alphaKey as ::core::ffi::c_int == ch {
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
    g.m_menu.currentMenu = &raw mut MainDef;
    g.m_menu.itemOn = (*g.m_menu.currentMenu).lastOn;
}
#[no_mangle]
pub unsafe extern "C" fn M_Drawer(g: &mut GameState) {
    static mut x: ::core::ffi::c_short = 0;
    static mut y: ::core::ffi::c_short = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut max: ::core::ffi::c_uint = 0;
    let mut string: [::core::ffi::c_char; 80] = [0; 80];
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut start: ::core::ffi::c_int = 0;
    g.m_menu.inhelpscreens = false_0 as boolean;
    if g.m_menu.messageToPrint != 0 {
        start = 0 as ::core::ffi::c_int;
        y = (SCREENHEIGHT / 2 as ::core::ffi::c_int
            - M_StringHeight(g.alias(), g.m_menu.messageString) / 2 as ::core::ffi::c_int)
            as ::core::ffi::c_short;
        while *g.m_menu.messageString.offset(start as isize) as ::core::ffi::c_int != '\0' as i32 {
            let mut foundnewline: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            i = 0 as ::core::ffi::c_uint;
            while (i as size_t) < strlen(g.m_menu.messageString.offset(start as isize)) {
                if *g.m_menu.messageString.offset((start as ::core::ffi::c_uint).wrapping_add(i) as isize)
                    as ::core::ffi::c_int
                    == '\n' as i32
                {
                    M_StringCopy(
                        &raw mut string as *mut ::core::ffi::c_char,
                        g.m_menu.messageString.offset(start as isize),
                        ::core::mem::size_of::<[::core::ffi::c_char; 80]>() as size_t,
                    );
                    if (i as usize) < ::core::mem::size_of::<[::core::ffi::c_char; 80]>() as usize {
                        string[i as usize] = '\0' as i32 as ::core::ffi::c_char;
                    }
                    foundnewline = 1 as ::core::ffi::c_int;
                    start = (start as ::core::ffi::c_uint)
                        .wrapping_add(i.wrapping_add(1 as ::core::ffi::c_uint))
                        as ::core::ffi::c_int as ::core::ffi::c_int;
                    break;
                } else {
                    i = i.wrapping_add(1);
                }
            }
            if foundnewline == 0 {
                M_StringCopy(
                    &raw mut string as *mut ::core::ffi::c_char,
                    g.m_menu.messageString.offset(start as isize),
                    ::core::mem::size_of::<[::core::ffi::c_char; 80]>() as size_t,
                );
                start = (start as size_t)
                    .wrapping_add(strlen(&raw mut string as *mut ::core::ffi::c_char))
                    as ::core::ffi::c_int as ::core::ffi::c_int;
            }
            x = (SCREENWIDTH / 2 as ::core::ffi::c_int
                - M_StringWidth(g, &raw mut string as *mut ::core::ffi::c_char)
                    / 2 as ::core::ffi::c_int) as ::core::ffi::c_short;
            M_WriteText(g, 
                x as ::core::ffi::c_int,
                y as ::core::ffi::c_int,
                &raw mut string as *mut ::core::ffi::c_char,
            );
            y = (y as ::core::ffi::c_int
                + (*g.hu_stuff.hu_font[0 as ::core::ffi::c_int as usize]).height as ::core::ffi::c_int)
                as ::core::ffi::c_short;
        }
        return;
    }
    if g.m_menu.menuactive == 0 {
        return;
    }
    if (*g.m_menu.currentMenu).routine.is_some() {
        (*g.m_menu.currentMenu).routine.expect("non-null function pointer")(g);
    }
    x = (*g.m_menu.currentMenu).x;
    y = (*g.m_menu.currentMenu).y;
    max = (*g.m_menu.currentMenu).numitems as ::core::ffi::c_uint;
    i = 0 as ::core::ffi::c_uint;
    while i < max {
        name = &raw mut (*(*g.m_menu.currentMenu).menuitems.offset(i as isize)).name
            as *mut ::core::ffi::c_char;
        if *name.offset(0 as ::core::ffi::c_int as isize) != 0 {
            V_DrawPatchDirect(g.alias(), 
                x as ::core::ffi::c_int,
                y as ::core::ffi::c_int,
                W_CacheLumpName(g, name, PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
            );
        }
        y = (y as ::core::ffi::c_int + LINEHEIGHT) as ::core::ffi::c_short;
        i = i.wrapping_add(1);
    }
    V_DrawPatchDirect(g.alias(), 
        x as ::core::ffi::c_int + SKULLXOFF,
        (*g.m_menu.currentMenu).y as ::core::ffi::c_int - 5 as ::core::ffi::c_int
            + g.m_menu.itemOn as ::core::ffi::c_int * LINEHEIGHT,
        W_CacheLumpName(g.alias(), 
            g.m_menu.skullName[g.m_menu.whichSkull as usize],
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_ClearMenus(g: &mut GameState) {
    g.m_menu.menuactive = 0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn M_SetupNextMenu(g: &mut GameState, mut menudef: *mut menu_t) {
    g.m_menu.currentMenu = menudef;
    g.m_menu.itemOn = (*g.m_menu.currentMenu).lastOn;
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
    g.m_menu.currentMenu = &raw mut MainDef;
    g.m_menu.menuactive = 0 as boolean;
    g.m_menu.itemOn = (*g.m_menu.currentMenu).lastOn;
    g.m_menu.whichSkull = 0 as ::core::ffi::c_short;
    g.m_menu.skullAnimCounter = 10 as ::core::ffi::c_short;
    g.m_menu.screenSize = g.m_menu.screenblocks - 3 as ::core::ffi::c_int;
    g.m_menu.messageToPrint = 0 as ::core::ffi::c_int;
    g.m_menu.messageString = ::core::ptr::null_mut::<::core::ffi::c_char>();
    g.m_menu.messageLastMenuActive = g.m_menu.menuactive as ::core::ffi::c_int;
    g.m_menu.quickSaveSlot = -(1 as ::core::ffi::c_int);
    match g.doomstat.gamemode as ::core::ffi::c_uint {
        2 => {
            MainMenu[readthis as ::core::ffi::c_int as usize] =
                MainMenu[quitdoom as ::core::ffi::c_int as usize];
            MainDef.numitems -= 1;
            MainDef.y =
                (MainDef.y as ::core::ffi::c_int + 8 as ::core::ffi::c_int) as ::core::ffi::c_short;
            NewDef.prevMenu = &raw mut MainDef as *mut menu_s;
        }
        0 => {}
        1 | 3 | _ => {}
    }
    if (g.doomstat.gameversion as ::core::ffi::c_uint)
        < exe_ultimate as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        EpiDef.numitems -= 1;
    }
}

pub struct MMenuState {
    pub mouseSensitivity: ::core::ffi::c_int,
    pub showMessages: ::core::ffi::c_int,
    pub detailLevel: ::core::ffi::c_int,
    pub screenblocks: ::core::ffi::c_int,
    pub screenSize: ::core::ffi::c_int,
    pub quickSaveSlot: ::core::ffi::c_int,
    pub messageToPrint: ::core::ffi::c_int,
    pub messageString: *mut ::core::ffi::c_char,
    pub messx: ::core::ffi::c_int,
    pub messy: ::core::ffi::c_int,
    pub messageLastMenuActive: ::core::ffi::c_int,
    pub messageNeedsInput: boolean,
    pub messageRoutine: Option<unsafe extern "C" fn(&mut GameState, ::core::ffi::c_int) -> ()>,
    pub gammamsg: [[::core::ffi::c_char; 26]; 5],
    pub saveStringEnter: ::core::ffi::c_int,
    pub saveSlot: ::core::ffi::c_int,
    pub saveCharIndex: ::core::ffi::c_int,
    pub saveOldString: [::core::ffi::c_char; 24],
    pub inhelpscreens: boolean,
    pub menuactive: boolean,
    pub savegamestrings: [[::core::ffi::c_char; 24]; 10],
    pub endstring: [::core::ffi::c_char; 160],
    pub itemOn: ::core::ffi::c_short,
    pub skullAnimCounter: ::core::ffi::c_short,
    pub whichSkull: ::core::ffi::c_short,
    pub skullName: [*mut ::core::ffi::c_char; 2],
    pub currentMenu: *mut menu_t,
    pub main_e: C2RustUnnamed_main_end,
    pub episodes_e: C2RustUnnamed_ep1,
    pub newgame_e: C2RustUnnamed_hurtme,
    pub options_e: C2RustUnnamed_scrnsize,
    pub read_e: C2RustUnnamed_read1_end,
    pub read_e2: C2RustUnnamed_read2_end,
    pub sound_e: C2RustUnnamed_music_vol,
    pub load_e: C2RustUnnamed_load_end,
    pub tempstring: [::core::ffi::c_char; 80],
    pub epi: ::core::ffi::c_int,
    pub detailNames: [*mut ::core::ffi::c_char; 2],
    pub msgNames: [*mut ::core::ffi::c_char; 2],
    pub quitsounds: [::core::ffi::c_int; 8],
    pub quitsounds2: [::core::ffi::c_int; 8],
}
impl MMenuState {
    pub const fn new() -> Self {
        Self {
            mouseSensitivity: 5 as ::core::ffi::c_int,
            showMessages: 1 as ::core::ffi::c_int,
            detailLevel: 0 as ::core::ffi::c_int,
            screenblocks: 10 as ::core::ffi::c_int,
            screenSize: 0,
            quickSaveSlot: 0,
            messageToPrint: 0,
            messageString: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
            messx: 0,
            messy: 0,
            messageLastMenuActive: 0,
            messageNeedsInput: 0,
            messageRoutine: None,
            gammamsg: [GAMMALVL0, GAMMALVL1, GAMMALVL2, GAMMALVL3, GAMMALVL4],
            saveStringEnter: 0,
            saveSlot: 0,
            saveCharIndex: 0,
            saveOldString: [0; 24],
            inhelpscreens: 0,
            menuactive: 0,
            savegamestrings: [[0; 24]; 10],
            endstring: [0; 160],
            itemOn: 0,
            skullAnimCounter: 0,
            whichSkull: 0,
            skullName: [
    b"M_SKULL1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    b"M_SKULL2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
],
            currentMenu: ::core::ptr::null::<menu_t>() as *mut menu_t,
            main_e: newgame,
            episodes_e: ep1,
            newgame_e: killthings,
            options_e: endgame,
            read_e: rdthsempty1,
            read_e2: rdthsempty2,
            sound_e: sfx_vol,
            load_e: load1,
            tempstring: [0; 80],
            epi: 0,
            detailNames: [
    b"M_GDHIGH\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    b"M_GDLOW\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
],
            msgNames: [
    b"M_MSGOFF\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    b"M_MSGON\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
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
