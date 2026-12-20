use crate::types::*;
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
    fn I_GetTime() -> ::core::ffi::c_int;
    fn I_WaitVBL(count: ::core::ffi::c_int);
    static mut doom1_endmsg: [*mut ::core::ffi::c_char; 0];
    static mut doom2_endmsg: [*mut ::core::ffi::c_char; 0];
    fn D_StartTitle();
    fn I_Quit();
    fn I_Error(error: *mut ::core::ffi::c_char, ...);
    fn I_SetPalette(palette: *mut byte);
    static mut vanilla_keyboard_mapping: ::core::ffi::c_int;
    static mut usegamma: ::core::ffi::c_int;
    fn M_StringCopy(
        dest: *mut ::core::ffi::c_char,
        src: *const ::core::ffi::c_char,
        dest_size: size_t,
    ) -> boolean;
    fn V_DrawPatchDirect(x: ::core::ffi::c_int, y: ::core::ffi::c_int, patch: *mut patch_t);
    fn W_CacheLumpName(
        name: *mut ::core::ffi::c_char,
        tag: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn R_SetViewSize(blocks: ::core::ffi::c_int, detail_0: ::core::ffi::c_int);
    fn G_DeferedInitNew(skill: skill_t, episode: ::core::ffi::c_int, map: ::core::ffi::c_int);
    fn G_LoadGame(name: *mut ::core::ffi::c_char);
    fn G_SaveGame(slot: ::core::ffi::c_int, description: *mut ::core::ffi::c_char);
    fn G_ScreenShot();
    static mut key_menu_activate: ::core::ffi::c_int;
    static mut key_menu_up: ::core::ffi::c_int;
    static mut key_menu_down: ::core::ffi::c_int;
    static mut key_menu_left: ::core::ffi::c_int;
    static mut key_menu_right: ::core::ffi::c_int;
    static mut key_menu_back: ::core::ffi::c_int;
    static mut key_menu_forward: ::core::ffi::c_int;
    static mut key_menu_confirm: ::core::ffi::c_int;
    static mut key_menu_abort: ::core::ffi::c_int;
    static mut key_menu_help: ::core::ffi::c_int;
    static mut key_menu_save: ::core::ffi::c_int;
    static mut key_menu_load: ::core::ffi::c_int;
    static mut key_menu_volume: ::core::ffi::c_int;
    static mut key_menu_detail: ::core::ffi::c_int;
    static mut key_menu_qsave: ::core::ffi::c_int;
    static mut key_menu_endgame: ::core::ffi::c_int;
    static mut key_menu_messages: ::core::ffi::c_int;
    static mut key_menu_qload: ::core::ffi::c_int;
    static mut key_menu_quit: ::core::ffi::c_int;
    static mut key_menu_gamma: ::core::ffi::c_int;
    static mut key_menu_incscreen: ::core::ffi::c_int;
    static mut key_menu_decscreen: ::core::ffi::c_int;
    static mut key_menu_screenshot: ::core::ffi::c_int;
    static mut joybmenu: ::core::ffi::c_int;
    fn P_SaveGameFile(slot: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn S_StartSound(origin: *mut ::core::ffi::c_void, sound_id: ::core::ffi::c_int);
    fn S_SetMusicVolume(volume: ::core::ffi::c_int);
    fn S_SetSfxVolume(volume: ::core::ffi::c_int);
    static mut gametic: ::core::ffi::c_int;
    static mut devparm: boolean;
    static mut gamemode: GameMode_t;
    static mut gamemission: GameMission_t;
    static mut gameversion: GameVersion_t;
    static mut netgame: boolean;
    static mut sfxVolume: ::core::ffi::c_int;
    static mut musicVolume: ::core::ffi::c_int;
    static mut automapactive: boolean;
    static mut testcontrols: boolean;
    static mut consoleplayer: ::core::ffi::c_int;
    static mut usergame: boolean;
    static mut demoplayback: boolean;
    static mut gamestate: gamestate_t;
    static mut players: [player_t; 4];
    static mut hu_font: [*mut patch_t; 63];
    static mut message_dontfuckwithme: boolean;
    static mut chat_on: boolean;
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
pub static mut mouseSensitivity: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
#[no_mangle]
pub static mut showMessages: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub static mut detailLevel: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut screenblocks: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
#[no_mangle]
pub static mut screenSize: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut quickSaveSlot: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut messageToPrint: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut messageString: *mut ::core::ffi::c_char =
    ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
#[no_mangle]
pub static mut messx: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut messy: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut messageLastMenuActive: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut messageNeedsInput: boolean = 0;
#[no_mangle]
pub static mut messageRoutine: Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()> = None;
#[no_mangle]
pub static mut gammamsg: [[::core::ffi::c_char; 26]; 5] =
    [GAMMALVL0, GAMMALVL1, GAMMALVL2, GAMMALVL3, GAMMALVL4];
#[no_mangle]
pub static mut saveStringEnter: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut saveSlot: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut saveCharIndex: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut saveOldString: [::core::ffi::c_char; 24] = [0; 24];
#[no_mangle]
pub static mut inhelpscreens: boolean = 0;
#[no_mangle]
pub static mut menuactive: boolean = 0;
#[no_mangle]
pub static mut savegamestrings: [[::core::ffi::c_char; 24]; 10] = [[0; 24]; 10];
#[no_mangle]
pub static mut endstring: [::core::ffi::c_char; 160] = [0; 160];
#[no_mangle]
pub static mut itemOn: ::core::ffi::c_short = 0;
#[no_mangle]
pub static mut skullAnimCounter: ::core::ffi::c_short = 0;
#[no_mangle]
pub static mut whichSkull: ::core::ffi::c_short = 0;
#[no_mangle]
pub static mut skullName: [*mut ::core::ffi::c_char; 2] = [
    b"M_SKULL1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    b"M_SKULL2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
];
#[no_mangle]
pub static mut currentMenu: *mut menu_t = ::core::ptr::null::<menu_t>() as *mut menu_t;
#[no_mangle]
pub static mut main_e: C2RustUnnamed_main_end = newgame;
#[no_mangle]
pub static mut MainMenu: [menuitem_t; 6] = unsafe {
    [
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_NGAME\0\0\0"),
            routine: Some(M_NewGame as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
            alphaKey: 'n' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_OPTION\0\0"),
            routine: Some(M_Options as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
            alphaKey: 'o' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_LOADG\0\0\0"),
            routine: Some(M_LoadGame as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
            alphaKey: 'l' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_SAVEG\0\0\0"),
            routine: Some(M_SaveGame as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
            alphaKey: 's' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_RDTHIS\0\0"),
            routine: Some(M_ReadThis as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
            alphaKey: 'r' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_QUITG\0\0\0"),
            routine: Some(M_QuitDOOM as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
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
        routine: Some(M_DrawMainMenu as unsafe extern "C" fn() -> ()),
        x: 97 as ::core::ffi::c_short,
        y: 64 as ::core::ffi::c_short,
        lastOn: 0 as ::core::ffi::c_short,
    }
};
#[no_mangle]
pub static mut episodes_e: C2RustUnnamed_ep1 = ep1;
#[no_mangle]
pub static mut EpisodeMenu: [menuitem_t; 4] = unsafe {
    [
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_EPI1\0\0\0\0"),
            routine: Some(M_Episode as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
            alphaKey: 'k' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_EPI2\0\0\0\0"),
            routine: Some(M_Episode as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
            alphaKey: 't' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_EPI3\0\0\0\0"),
            routine: Some(M_Episode as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
            alphaKey: 'i' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_EPI4\0\0\0\0"),
            routine: Some(M_Episode as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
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
        routine: Some(M_DrawEpisode as unsafe extern "C" fn() -> ()),
        x: 48 as ::core::ffi::c_short,
        y: 63 as ::core::ffi::c_short,
        lastOn: ep1 as ::core::ffi::c_int as ::core::ffi::c_short,
    }
};
#[no_mangle]
pub static mut newgame_e: C2RustUnnamed_hurtme = killthings;
#[no_mangle]
pub static mut NewGameMenu: [menuitem_t; 5] = unsafe {
    [
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_JKILL\0\0\0"),
            routine: Some(M_ChooseSkill as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
            alphaKey: 'i' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_ROUGH\0\0\0"),
            routine: Some(M_ChooseSkill as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
            alphaKey: 'h' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_HURT\0\0\0\0"),
            routine: Some(M_ChooseSkill as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
            alphaKey: 'h' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_ULTRA\0\0\0"),
            routine: Some(M_ChooseSkill as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
            alphaKey: 'u' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_NMARE\0\0\0"),
            routine: Some(M_ChooseSkill as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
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
        routine: Some(M_DrawNewGame as unsafe extern "C" fn() -> ()),
        x: 48 as ::core::ffi::c_short,
        y: 63 as ::core::ffi::c_short,
        lastOn: hurtme as ::core::ffi::c_int as ::core::ffi::c_short,
    }
};
#[no_mangle]
pub static mut options_e: C2RustUnnamed_scrnsize = endgame;
#[no_mangle]
pub static mut OptionsMenu: [menuitem_t; 8] = unsafe {
    [
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_ENDGAM\0\0"),
            routine: Some(M_EndGame as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
            alphaKey: 'e' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_MESSG\0\0\0"),
            routine: Some(M_ChangeMessages as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
            alphaKey: 'm' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_DETAIL\0\0"),
            routine: Some(M_ChangeDetail as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
            alphaKey: 'g' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 2 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_SCRNSZ\0\0"),
            routine: Some(M_SizeDisplay as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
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
            routine: Some(M_ChangeSensitivity as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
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
            routine: Some(M_Sound as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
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
        routine: Some(M_DrawOptions as unsafe extern "C" fn() -> ()),
        x: 60 as ::core::ffi::c_short,
        y: 37 as ::core::ffi::c_short,
        lastOn: 0 as ::core::ffi::c_short,
    }
};
#[no_mangle]
pub static mut read_e: C2RustUnnamed_read1_end = rdthsempty1;
#[no_mangle]
pub static mut ReadMenu1: [menuitem_t; 1] = unsafe {
    [menuitem_t {
        status: 1 as ::core::ffi::c_short,
        name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
            *b"\0\0\0\0\0\0\0\0\0\0",
        ),
        routine: Some(M_ReadThis2 as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
        alphaKey: 0 as ::core::ffi::c_char,
    }]
};
#[no_mangle]
pub static mut ReadDef1: menu_t = unsafe {
    menu_s {
        numitems: read1_end as ::core::ffi::c_int as ::core::ffi::c_short,
        prevMenu: &raw const MainDef as *mut menu_s,
        menuitems: &raw const ReadMenu1 as *mut menuitem_t,
        routine: Some(M_DrawReadThis1 as unsafe extern "C" fn() -> ()),
        x: 280 as ::core::ffi::c_short,
        y: 185 as ::core::ffi::c_short,
        lastOn: 0 as ::core::ffi::c_short,
    }
};
#[no_mangle]
pub static mut read_e2: C2RustUnnamed_read2_end = rdthsempty2;
#[no_mangle]
pub static mut ReadMenu2: [menuitem_t; 1] = unsafe {
    [menuitem_t {
        status: 1 as ::core::ffi::c_short,
        name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
            *b"\0\0\0\0\0\0\0\0\0\0",
        ),
        routine: Some(M_FinishReadThis as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
        alphaKey: 0 as ::core::ffi::c_char,
    }]
};
#[no_mangle]
pub static mut ReadDef2: menu_t = unsafe {
    menu_s {
        numitems: read2_end as ::core::ffi::c_int as ::core::ffi::c_short,
        prevMenu: &raw const ReadDef1 as *mut menu_s,
        menuitems: &raw const ReadMenu2 as *mut menuitem_t,
        routine: Some(M_DrawReadThis2 as unsafe extern "C" fn() -> ()),
        x: 330 as ::core::ffi::c_short,
        y: 175 as ::core::ffi::c_short,
        lastOn: 0 as ::core::ffi::c_short,
    }
};
#[no_mangle]
pub static mut sound_e: C2RustUnnamed_music_vol = sfx_vol;
#[no_mangle]
pub static mut SoundMenu: [menuitem_t; 4] = unsafe {
    [
        menuitem_t {
            status: 2 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(*b"M_SFXVOL\0\0"),
            routine: Some(M_SfxVol as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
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
            routine: Some(M_MusicVol as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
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
        routine: Some(M_DrawSound as unsafe extern "C" fn() -> ()),
        x: 80 as ::core::ffi::c_short,
        y: 64 as ::core::ffi::c_short,
        lastOn: 0 as ::core::ffi::c_short,
    }
};
#[no_mangle]
pub static mut load_e: C2RustUnnamed_load_end = load1;
#[no_mangle]
pub static mut LoadMenu: [menuitem_t; 6] = unsafe {
    [
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: Some(M_LoadSelect as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
            alphaKey: '1' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: Some(M_LoadSelect as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
            alphaKey: '2' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: Some(M_LoadSelect as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
            alphaKey: '3' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: Some(M_LoadSelect as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
            alphaKey: '4' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: Some(M_LoadSelect as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
            alphaKey: '5' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: Some(M_LoadSelect as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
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
        routine: Some(M_DrawLoad as unsafe extern "C" fn() -> ()),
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
            routine: Some(M_SaveSelect as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
            alphaKey: '1' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: Some(M_SaveSelect as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
            alphaKey: '2' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: Some(M_SaveSelect as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
            alphaKey: '3' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: Some(M_SaveSelect as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
            alphaKey: '4' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: Some(M_SaveSelect as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
            alphaKey: '5' as i32 as ::core::ffi::c_char,
        },
        menuitem_t {
            status: 1 as ::core::ffi::c_short,
            name: ::core::mem::transmute::<[u8; 10], [::core::ffi::c_char; 10]>(
                *b"\0\0\0\0\0\0\0\0\0\0",
            ),
            routine: Some(M_SaveSelect as unsafe extern "C" fn(::core::ffi::c_int) -> ()),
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
        routine: Some(M_DrawSave as unsafe extern "C" fn() -> ()),
        x: 80 as ::core::ffi::c_short,
        y: 54 as ::core::ffi::c_short,
        lastOn: 0 as ::core::ffi::c_short,
    }
};
#[no_mangle]
pub unsafe extern "C" fn M_ReadSaveStrings() {
    let mut handle: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_int = 0;
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    i = 0 as ::core::ffi::c_int;
    while i < load_end as ::core::ffi::c_int {
        M_StringCopy(
            &raw mut name as *mut ::core::ffi::c_char,
            P_SaveGameFile(i),
            ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
        );
        handle = fopen(
            &raw mut name as *mut ::core::ffi::c_char,
            b"rb\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut FILE;
        if handle.is_null() {
            M_StringCopy(
                &raw mut *(&raw mut savegamestrings as *mut [::core::ffi::c_char; 24])
                    .offset(i as isize) as *mut ::core::ffi::c_char,
                EMPTYSTRING.as_ptr(),
                SAVESTRINGSIZE as size_t,
            );
            LoadMenu[i as usize].status = 0 as ::core::ffi::c_short;
        } else {
            fread(
                (&raw mut savegamestrings as *mut [::core::ffi::c_char; 24]).offset(i as isize)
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
pub unsafe extern "C" fn M_DrawLoad() {
    let mut i: ::core::ffi::c_int = 0;
    V_DrawPatchDirect(
        72 as ::core::ffi::c_int,
        28 as ::core::ffi::c_int,
        W_CacheLumpName(
            b"M_LOADG\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
    i = 0 as ::core::ffi::c_int;
    while i < load_end as ::core::ffi::c_int {
        M_DrawSaveLoadBorder(
            LoadDef.x as ::core::ffi::c_int,
            LoadDef.y as ::core::ffi::c_int + LINEHEIGHT * i,
        );
        M_WriteText(
            LoadDef.x as ::core::ffi::c_int,
            LoadDef.y as ::core::ffi::c_int + LINEHEIGHT * i,
            &raw mut *(&raw mut savegamestrings as *mut [::core::ffi::c_char; 24])
                .offset(i as isize) as *mut ::core::ffi::c_char,
        );
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawSaveLoadBorder(
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    V_DrawPatchDirect(
        x - 8 as ::core::ffi::c_int,
        y + 7 as ::core::ffi::c_int,
        W_CacheLumpName(
            b"M_LSLEFT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
    i = 0 as ::core::ffi::c_int;
    while i < 24 as ::core::ffi::c_int {
        V_DrawPatchDirect(
            x,
            y + 7 as ::core::ffi::c_int,
            W_CacheLumpName(
                b"M_LSCNTR\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                PU_CACHE as ::core::ffi::c_int,
            ) as *mut patch_t,
        );
        x += 8 as ::core::ffi::c_int;
        i += 1;
    }
    V_DrawPatchDirect(
        x,
        y + 7 as ::core::ffi::c_int,
        W_CacheLumpName(
            b"M_LSRGHT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_LoadSelect(mut choice: ::core::ffi::c_int) {
    let mut name: [::core::ffi::c_char; 256] = [0; 256];
    M_StringCopy(
        &raw mut name as *mut ::core::ffi::c_char,
        P_SaveGameFile(choice),
        ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
    );
    G_LoadGame(&raw mut name as *mut ::core::ffi::c_char);
    M_ClearMenus();
}
#[no_mangle]
pub unsafe extern "C" fn M_LoadGame(mut choice: ::core::ffi::c_int) {
    if netgame != 0 {
        M_StartMessage(
            b"you can't do load while in a net game!\n\npress a key.\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            NULL,
            false_0 as boolean,
        );
        return;
    }
    M_SetupNextMenu(&raw mut LoadDef);
    M_ReadSaveStrings();
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawSave() {
    let mut i: ::core::ffi::c_int = 0;
    V_DrawPatchDirect(
        72 as ::core::ffi::c_int,
        28 as ::core::ffi::c_int,
        W_CacheLumpName(
            b"M_SAVEG\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
    i = 0 as ::core::ffi::c_int;
    while i < load_end as ::core::ffi::c_int {
        M_DrawSaveLoadBorder(
            LoadDef.x as ::core::ffi::c_int,
            LoadDef.y as ::core::ffi::c_int + LINEHEIGHT * i,
        );
        M_WriteText(
            LoadDef.x as ::core::ffi::c_int,
            LoadDef.y as ::core::ffi::c_int + LINEHEIGHT * i,
            &raw mut *(&raw mut savegamestrings as *mut [::core::ffi::c_char; 24])
                .offset(i as isize) as *mut ::core::ffi::c_char,
        );
        i += 1;
    }
    if saveStringEnter != 0 {
        i = M_StringWidth(
            &raw mut *(&raw mut savegamestrings as *mut [::core::ffi::c_char; 24])
                .offset(saveSlot as isize) as *mut ::core::ffi::c_char,
        );
        M_WriteText(
            LoadDef.x as ::core::ffi::c_int + i,
            LoadDef.y as ::core::ffi::c_int + LINEHEIGHT * saveSlot,
            b"_\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn M_DoSave(mut slot: ::core::ffi::c_int) {
    G_SaveGame(
        slot,
        &raw mut *(&raw mut savegamestrings as *mut [::core::ffi::c_char; 24]).offset(slot as isize)
            as *mut ::core::ffi::c_char,
    );
    M_ClearMenus();
    if quickSaveSlot == -(2 as ::core::ffi::c_int) {
        quickSaveSlot = slot;
    }
}
#[no_mangle]
pub unsafe extern "C" fn M_SaveSelect(mut choice: ::core::ffi::c_int) {
    saveStringEnter = 1 as ::core::ffi::c_int;
    saveSlot = choice;
    M_StringCopy(
        &raw mut saveOldString as *mut ::core::ffi::c_char,
        &raw mut *(&raw mut savegamestrings as *mut [::core::ffi::c_char; 24])
            .offset(choice as isize) as *mut ::core::ffi::c_char,
        SAVESTRINGSIZE as size_t,
    );
    if strcmp(
        &raw mut *(&raw mut savegamestrings as *mut [::core::ffi::c_char; 24])
            .offset(choice as isize) as *mut ::core::ffi::c_char,
        EMPTYSTRING.as_ptr(),
    ) == 0
    {
        savegamestrings[choice as usize][0 as ::core::ffi::c_int as usize] =
            0 as ::core::ffi::c_char;
    }
    saveCharIndex = strlen(
        &raw mut *(&raw mut savegamestrings as *mut [::core::ffi::c_char; 24])
            .offset(choice as isize) as *mut ::core::ffi::c_char,
    ) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn M_SaveGame(mut choice: ::core::ffi::c_int) {
    if usergame == 0 {
        M_StartMessage(
            b"you can't save if you aren't playing!\n\npress a key.\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            NULL,
            false_0 as boolean,
        );
        return;
    }
    if gamestate as ::core::ffi::c_uint != GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint {
        return;
    }
    M_SetupNextMenu(&raw mut SaveDef);
    M_ReadSaveStrings();
}
#[no_mangle]
pub static mut tempstring: [::core::ffi::c_char; 80] = [0; 80];
#[no_mangle]
pub unsafe extern "C" fn M_QuickSaveResponse(mut key: ::core::ffi::c_int) {
    if key == key_menu_confirm {
        M_DoSave(quickSaveSlot);
        S_StartSound(NULL, sfx_swtchx as ::core::ffi::c_int);
    }
}
#[no_mangle]
pub unsafe extern "C" fn M_QuickSave() {
    if usergame == 0 {
        S_StartSound(NULL, sfx_oof as ::core::ffi::c_int);
        return;
    }
    if gamestate as ::core::ffi::c_uint != GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint {
        return;
    }
    if quickSaveSlot < 0 as ::core::ffi::c_int {
        M_StartControlPanel();
        M_ReadSaveStrings();
        M_SetupNextMenu(&raw mut SaveDef);
        quickSaveSlot = -(2 as ::core::ffi::c_int);
        return;
    }
    snprintf(
        &raw mut tempstring as *mut ::core::ffi::c_char,
        80 as size_t,
        b"quicksave over your game named\n\n'%s'?\n\npress y or n.\0" as *const u8
            as *const ::core::ffi::c_char,
        &raw mut *(&raw mut savegamestrings as *mut [::core::ffi::c_char; 24])
            .offset(quickSaveSlot as isize) as *mut ::core::ffi::c_char,
    );
    M_StartMessage(
        &raw mut tempstring as *mut ::core::ffi::c_char,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>,
            *mut ::core::ffi::c_void,
        >(Some(
            M_QuickSaveResponse as unsafe extern "C" fn(::core::ffi::c_int) -> (),
        )),
        true_0 as boolean,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_QuickLoadResponse(mut key: ::core::ffi::c_int) {
    if key == key_menu_confirm {
        M_LoadSelect(quickSaveSlot);
        S_StartSound(NULL, sfx_swtchx as ::core::ffi::c_int);
    }
}
#[no_mangle]
pub unsafe extern "C" fn M_QuickLoad() {
    if netgame != 0 {
        M_StartMessage(
            b"you can't quickload during a netgame!\n\npress a key.\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            NULL,
            false_0 as boolean,
        );
        return;
    }
    if quickSaveSlot < 0 as ::core::ffi::c_int {
        M_StartMessage(
            b"you haven't picked a quicksave slot yet!\n\npress a key.\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            NULL,
            false_0 as boolean,
        );
        return;
    }
    snprintf(
        &raw mut tempstring as *mut ::core::ffi::c_char,
        80 as size_t,
        b"do you want to quickload the game named\n\n'%s'?\n\npress y or n.\0" as *const u8
            as *const ::core::ffi::c_char,
        &raw mut *(&raw mut savegamestrings as *mut [::core::ffi::c_char; 24])
            .offset(quickSaveSlot as isize) as *mut ::core::ffi::c_char,
    );
    M_StartMessage(
        &raw mut tempstring as *mut ::core::ffi::c_char,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>,
            *mut ::core::ffi::c_void,
        >(Some(
            M_QuickLoadResponse as unsafe extern "C" fn(::core::ffi::c_int) -> (),
        )),
        true_0 as boolean,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawReadThis1() {
    let mut lumpname: *mut ::core::ffi::c_char =
        b"CREDIT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut skullx: ::core::ffi::c_int = 330 as ::core::ffi::c_int;
    let mut skully: ::core::ffi::c_int = 175 as ::core::ffi::c_int;
    inhelpscreens = true_0 as boolean;
    match gameversion as ::core::ffi::c_uint {
        1 | 2 | 3 | 4 | 5 => {
            if gamemode as ::core::ffi::c_uint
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
            I_Error(
                b"Unhandled game version\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
    }
    lumpname = lumpname;
    V_DrawPatchDirect(
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        W_CacheLumpName(lumpname, PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
    );
    ReadDef1.x = skullx as ::core::ffi::c_short;
    ReadDef1.y = skully as ::core::ffi::c_short;
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawReadThis2() {
    inhelpscreens = true_0 as boolean;
    V_DrawPatchDirect(
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        W_CacheLumpName(
            b"HELP1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawSound() {
    V_DrawPatchDirect(
        60 as ::core::ffi::c_int,
        38 as ::core::ffi::c_int,
        W_CacheLumpName(
            b"M_SVOL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
    M_DrawThermo(
        SoundDef.x as ::core::ffi::c_int,
        SoundDef.y as ::core::ffi::c_int
            + LINEHEIGHT * (sfx_vol as ::core::ffi::c_int + 1 as ::core::ffi::c_int),
        16 as ::core::ffi::c_int,
        sfxVolume,
    );
    M_DrawThermo(
        SoundDef.x as ::core::ffi::c_int,
        SoundDef.y as ::core::ffi::c_int
            + LINEHEIGHT * (music_vol as ::core::ffi::c_int + 1 as ::core::ffi::c_int),
        16 as ::core::ffi::c_int,
        musicVolume,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_Sound(mut choice: ::core::ffi::c_int) {
    M_SetupNextMenu(&raw mut SoundDef);
}
#[no_mangle]
pub unsafe extern "C" fn M_SfxVol(mut choice: ::core::ffi::c_int) {
    match choice {
        0 => {
            if sfxVolume != 0 {
                sfxVolume -= 1;
            }
        }
        1 => {
            if sfxVolume < 15 as ::core::ffi::c_int {
                sfxVolume += 1;
            }
        }
        _ => {}
    }
    S_SetSfxVolume(sfxVolume * 8 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn M_MusicVol(mut choice: ::core::ffi::c_int) {
    match choice {
        0 => {
            if musicVolume != 0 {
                musicVolume -= 1;
            }
        }
        1 => {
            if musicVolume < 15 as ::core::ffi::c_int {
                musicVolume += 1;
            }
        }
        _ => {}
    }
    S_SetMusicVolume(musicVolume * 8 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawMainMenu() {
    V_DrawPatchDirect(
        94 as ::core::ffi::c_int,
        2 as ::core::ffi::c_int,
        W_CacheLumpName(
            b"M_DOOM\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawNewGame() {
    V_DrawPatchDirect(
        96 as ::core::ffi::c_int,
        14 as ::core::ffi::c_int,
        W_CacheLumpName(
            b"M_NEWG\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
    V_DrawPatchDirect(
        54 as ::core::ffi::c_int,
        38 as ::core::ffi::c_int,
        W_CacheLumpName(
            b"M_SKILL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_NewGame(mut choice: ::core::ffi::c_int) {
    if netgame != 0 && demoplayback == 0 {
        M_StartMessage(
            b"you can't start a new game\nwhile in a network game.\n\npress a key.\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            NULL,
            false_0 as boolean,
        );
        return;
    }
    if gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        || gameversion as ::core::ffi::c_uint
            == exe_chex as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        M_SetupNextMenu(&raw mut NewDef);
    } else {
        M_SetupNextMenu(&raw mut EpiDef);
    };
}
#[no_mangle]
pub static mut epi: ::core::ffi::c_int = 0;
#[no_mangle]
pub unsafe extern "C" fn M_DrawEpisode() {
    V_DrawPatchDirect(
        54 as ::core::ffi::c_int,
        38 as ::core::ffi::c_int,
        W_CacheLumpName(
            b"M_EPISOD\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_VerifyNightmare(mut key: ::core::ffi::c_int) {
    if key != key_menu_confirm {
        return;
    }
    G_DeferedInitNew(
        nightmare as ::core::ffi::c_int as skill_t,
        epi + 1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    M_ClearMenus();
}
#[no_mangle]
pub unsafe extern "C" fn M_ChooseSkill(mut choice: ::core::ffi::c_int) {
    if choice == nightmare as ::core::ffi::c_int {
        M_StartMessage(
            b"are you sure? this skill level\nisn't even remotely fair.\n\npress y or n.\0"
                as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            ::core::mem::transmute::<
                Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>,
                *mut ::core::ffi::c_void,
            >(Some(
                M_VerifyNightmare as unsafe extern "C" fn(::core::ffi::c_int) -> (),
            )),
            true_0 as boolean,
        );
        return;
    }
    G_DeferedInitNew(
        choice as skill_t,
        epi + 1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
    );
    M_ClearMenus();
}
#[no_mangle]
pub unsafe extern "C" fn M_Episode(mut choice: ::core::ffi::c_int) {
    if gamemode as ::core::ffi::c_uint == shareware as ::core::ffi::c_int as ::core::ffi::c_uint
        && choice != 0
    {
        M_StartMessage(
            b"this is the shareware version of doom.\n\nyou need to order the entire trilogy.\n\npress a key.\0"
                as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            NULL,
            false_0 as boolean,
        );
        M_SetupNextMenu(&raw mut ReadDef1);
        return;
    }
    if gamemode as ::core::ffi::c_uint == registered as ::core::ffi::c_int as ::core::ffi::c_uint
        && choice > 2 as ::core::ffi::c_int
    {
        fprintf(
            stderr,
            b"M_Episode: 4th episode requires UltimateDOOM\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        choice = 0 as ::core::ffi::c_int;
    }
    epi = choice;
    M_SetupNextMenu(&raw mut NewDef);
}
static mut detailNames: [*mut ::core::ffi::c_char; 2] = [
    b"M_GDHIGH\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    b"M_GDLOW\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
];
static mut msgNames: [*mut ::core::ffi::c_char; 2] = [
    b"M_MSGOFF\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    b"M_MSGON\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
];
#[no_mangle]
pub unsafe extern "C" fn M_DrawOptions() {
    V_DrawPatchDirect(
        108 as ::core::ffi::c_int,
        15 as ::core::ffi::c_int,
        W_CacheLumpName(
            b"M_OPTTTL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
    V_DrawPatchDirect(
        OptionsDef.x as ::core::ffi::c_int + 175 as ::core::ffi::c_int,
        OptionsDef.y as ::core::ffi::c_int + LINEHEIGHT * detail as ::core::ffi::c_int,
        W_CacheLumpName(
            detailNames[detailLevel as usize],
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
    V_DrawPatchDirect(
        OptionsDef.x as ::core::ffi::c_int + 120 as ::core::ffi::c_int,
        OptionsDef.y as ::core::ffi::c_int + LINEHEIGHT * messages as ::core::ffi::c_int,
        W_CacheLumpName(
            msgNames[showMessages as usize],
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
    M_DrawThermo(
        OptionsDef.x as ::core::ffi::c_int,
        OptionsDef.y as ::core::ffi::c_int
            + LINEHEIGHT * (mousesens as ::core::ffi::c_int + 1 as ::core::ffi::c_int),
        10 as ::core::ffi::c_int,
        mouseSensitivity,
    );
    M_DrawThermo(
        OptionsDef.x as ::core::ffi::c_int,
        OptionsDef.y as ::core::ffi::c_int
            + LINEHEIGHT * (scrnsize as ::core::ffi::c_int + 1 as ::core::ffi::c_int),
        9 as ::core::ffi::c_int,
        screenSize,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_Options(mut choice: ::core::ffi::c_int) {
    M_SetupNextMenu(&raw mut OptionsDef);
}
#[no_mangle]
pub unsafe extern "C" fn M_ChangeMessages(mut choice: ::core::ffi::c_int) {
    choice = 0 as ::core::ffi::c_int;
    showMessages = 1 as ::core::ffi::c_int - showMessages;
    if showMessages == 0 {
        players[consoleplayer as usize].message = b"Messages OFF\0" as *const u8
            as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    } else {
        players[consoleplayer as usize].message =
            b"Messages ON\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    }
    message_dontfuckwithme = true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn M_EndGameResponse(mut key: ::core::ffi::c_int) {
    if key != key_menu_confirm {
        return;
    }
    (*currentMenu).lastOn = itemOn;
    M_ClearMenus();
    D_StartTitle();
}
#[no_mangle]
pub unsafe extern "C" fn M_EndGame(mut choice: ::core::ffi::c_int) {
    choice = 0 as ::core::ffi::c_int;
    if usergame == 0 {
        S_StartSound(NULL, sfx_oof as ::core::ffi::c_int);
        return;
    }
    if netgame != 0 {
        M_StartMessage(
            b"you can't end a netgame!\n\npress a key.\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            NULL,
            false_0 as boolean,
        );
        return;
    }
    M_StartMessage(
        b"are you sure you want to end the game?\n\npress y or n.\0" as *const u8
            as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>,
            *mut ::core::ffi::c_void,
        >(Some(
            M_EndGameResponse as unsafe extern "C" fn(::core::ffi::c_int) -> (),
        )),
        true_0 as boolean,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_ReadThis(mut choice: ::core::ffi::c_int) {
    choice = 0 as ::core::ffi::c_int;
    M_SetupNextMenu(&raw mut ReadDef1);
}
#[no_mangle]
pub unsafe extern "C" fn M_ReadThis2(mut choice: ::core::ffi::c_int) {
    if gameversion as ::core::ffi::c_uint
        <= exe_doom_1_9 as ::core::ffi::c_int as ::core::ffi::c_uint
        && gamemode as ::core::ffi::c_uint
            != commercial as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        choice = 0 as ::core::ffi::c_int;
        M_SetupNextMenu(&raw mut ReadDef2);
    } else {
        M_FinishReadThis(0 as ::core::ffi::c_int);
    };
}
#[no_mangle]
pub unsafe extern "C" fn M_FinishReadThis(mut choice: ::core::ffi::c_int) {
    choice = 0 as ::core::ffi::c_int;
    M_SetupNextMenu(&raw mut MainDef);
}
#[no_mangle]
pub static mut quitsounds: [::core::ffi::c_int; 8] = [
    sfx_pldeth as ::core::ffi::c_int,
    sfx_dmpain as ::core::ffi::c_int,
    sfx_popain as ::core::ffi::c_int,
    sfx_slop as ::core::ffi::c_int,
    sfx_telept as ::core::ffi::c_int,
    sfx_posit1 as ::core::ffi::c_int,
    sfx_posit3 as ::core::ffi::c_int,
    sfx_sgtatk as ::core::ffi::c_int,
];
#[no_mangle]
pub static mut quitsounds2: [::core::ffi::c_int; 8] = [
    sfx_vilact as ::core::ffi::c_int,
    sfx_getpow as ::core::ffi::c_int,
    sfx_boscub as ::core::ffi::c_int,
    sfx_slop as ::core::ffi::c_int,
    sfx_skeswg as ::core::ffi::c_int,
    sfx_kntdth as ::core::ffi::c_int,
    sfx_bspact as ::core::ffi::c_int,
    sfx_sgtatk as ::core::ffi::c_int,
];
#[no_mangle]
pub unsafe extern "C" fn M_QuitResponse(mut key: ::core::ffi::c_int) {
    if key != key_menu_confirm {
        return;
    }
    if netgame == 0 {
        if gamemode as ::core::ffi::c_uint
            == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            S_StartSound(
                NULL,
                quitsounds2
                    [(gametic >> 2 as ::core::ffi::c_int & 7 as ::core::ffi::c_int) as usize],
            );
        } else {
            S_StartSound(
                NULL,
                quitsounds[(gametic >> 2 as ::core::ffi::c_int & 7 as ::core::ffi::c_int) as usize],
            );
        }
        I_WaitVBL(105 as ::core::ffi::c_int);
    }
    I_Quit();
}
unsafe extern "C" fn M_SelectEndMessage() -> *mut ::core::ffi::c_char {
    let mut endmsg: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    if (if gamemission as ::core::ffi::c_uint
        == pack_chex as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        doom as ::core::ffi::c_int as ::core::ffi::c_uint
    } else {
        (if gamemission as ::core::ffi::c_uint
            == pack_hacx as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            doom2 as ::core::ffi::c_int as ::core::ffi::c_uint
        } else {
            gamemission as ::core::ffi::c_uint
        })
    }) == doom as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        endmsg = &raw mut doom1_endmsg as *mut *mut ::core::ffi::c_char;
    } else {
        endmsg = &raw mut doom2_endmsg as *mut *mut ::core::ffi::c_char;
    }
    return *endmsg.offset((gametic % NUM_QUITMESSAGES) as isize);
}
#[no_mangle]
pub unsafe extern "C" fn M_QuitDOOM(mut choice: ::core::ffi::c_int) {
    snprintf(
        &raw mut endstring as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 160]>() as size_t,
        b"%s\n\n(press y to quit to dos.)\0" as *const u8 as *const ::core::ffi::c_char,
        M_SelectEndMessage(),
    );
    M_StartMessage(
        &raw mut endstring as *mut ::core::ffi::c_char,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>,
            *mut ::core::ffi::c_void,
        >(Some(
            M_QuitResponse as unsafe extern "C" fn(::core::ffi::c_int) -> (),
        )),
        true_0 as boolean,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_ChangeSensitivity(mut choice: ::core::ffi::c_int) {
    match choice {
        0 => {
            if mouseSensitivity != 0 {
                mouseSensitivity -= 1;
            }
        }
        1 => {
            if mouseSensitivity < 9 as ::core::ffi::c_int {
                mouseSensitivity += 1;
            }
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn M_ChangeDetail(mut choice: ::core::ffi::c_int) {
    choice = 0 as ::core::ffi::c_int;
    detailLevel = 1 as ::core::ffi::c_int - detailLevel;
    R_SetViewSize(screenblocks, detailLevel);
    if detailLevel == 0 {
        players[consoleplayer as usize].message =
            b"High detail\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    } else {
        players[consoleplayer as usize].message =
            b"Low detail\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    };
}
#[no_mangle]
pub unsafe extern "C" fn M_SizeDisplay(mut choice: ::core::ffi::c_int) {
    match choice {
        0 => {
            if screenSize > 0 as ::core::ffi::c_int {
                screenblocks -= 1;
                screenSize -= 1;
            }
        }
        1 => {
            if screenSize < 8 as ::core::ffi::c_int {
                screenblocks += 1;
                screenSize += 1;
            }
        }
        _ => {}
    }
    R_SetViewSize(screenblocks, detailLevel);
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawThermo(
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut thermWidth: ::core::ffi::c_int,
    mut thermDot: ::core::ffi::c_int,
) {
    let mut xx: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    xx = x;
    V_DrawPatchDirect(
        xx,
        y,
        W_CacheLumpName(
            b"M_THERML\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
    xx += 8 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < thermWidth {
        V_DrawPatchDirect(
            xx,
            y,
            W_CacheLumpName(
                b"M_THERMM\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                PU_CACHE as ::core::ffi::c_int,
            ) as *mut patch_t,
        );
        xx += 8 as ::core::ffi::c_int;
        i += 1;
    }
    V_DrawPatchDirect(
        xx,
        y,
        W_CacheLumpName(
            b"M_THERMR\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
    V_DrawPatchDirect(
        x + 8 as ::core::ffi::c_int + thermDot * 8 as ::core::ffi::c_int,
        y,
        W_CacheLumpName(
            b"M_THERMO\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawEmptyCell(mut menu: *mut menu_t, mut item: ::core::ffi::c_int) {
    V_DrawPatchDirect(
        (*menu).x as ::core::ffi::c_int - 10 as ::core::ffi::c_int,
        (*menu).y as ::core::ffi::c_int + item * LINEHEIGHT - 1 as ::core::ffi::c_int,
        W_CacheLumpName(
            b"M_CELL1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_DrawSelCell(mut menu: *mut menu_t, mut item: ::core::ffi::c_int) {
    V_DrawPatchDirect(
        (*menu).x as ::core::ffi::c_int - 10 as ::core::ffi::c_int,
        (*menu).y as ::core::ffi::c_int + item * LINEHEIGHT - 1 as ::core::ffi::c_int,
        W_CacheLumpName(
            b"M_CELL2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_StartMessage(
    mut string: *mut ::core::ffi::c_char,
    mut routine: *mut ::core::ffi::c_void,
    mut input: boolean,
) {
    messageLastMenuActive = menuactive as ::core::ffi::c_int;
    messageToPrint = 1 as ::core::ffi::c_int;
    messageString = string;
    messageRoutine = ::core::mem::transmute::<
        *mut ::core::ffi::c_void,
        Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>,
    >(routine);
    messageNeedsInput = input;
    menuactive = true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn M_StopMessage() {
    menuactive = messageLastMenuActive as boolean;
    messageToPrint = 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn M_StringWidth(mut string: *mut ::core::ffi::c_char) -> ::core::ffi::c_int {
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
            w += (*hu_font[c as usize]).width as ::core::ffi::c_int;
        }
        i = i.wrapping_add(1);
    }
    return w;
}
#[no_mangle]
pub unsafe extern "C" fn M_StringHeight(
    mut string: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut i: size_t = 0;
    let mut h: ::core::ffi::c_int = 0;
    let mut height: ::core::ffi::c_int =
        (*hu_font[0 as ::core::ffi::c_int as usize]).height as ::core::ffi::c_int;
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
pub unsafe extern "C" fn M_WriteText(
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
                w = (*hu_font[c as usize]).width as ::core::ffi::c_int;
                if cx + w > SCREENWIDTH {
                    break;
                }
                V_DrawPatchDirect(cx, cy, hu_font[c as usize]);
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
pub unsafe extern "C" fn M_Responder(mut ev: *mut event_t) -> boolean {
    let mut ch: ::core::ffi::c_int = 0;
    let mut key: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    static mut joywait: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    static mut mousewait: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    static mut mousey: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    static mut lasty: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    static mut mousex: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    static mut lastx: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if testcontrols != 0 {
        if (*ev).type_0 as ::core::ffi::c_uint
            == ev_quit as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*ev).type_0 as ::core::ffi::c_uint
                == ev_keydown as ::core::ffi::c_int as ::core::ffi::c_uint
                && ((*ev).data1 == key_menu_activate || (*ev).data1 == key_menu_quit)
        {
            I_Quit();
            return true_0 as boolean;
        }
        return false_0 as boolean;
    }
    if (*ev).type_0 as ::core::ffi::c_uint == ev_quit as ::core::ffi::c_int as ::core::ffi::c_uint {
        if menuactive != 0
            && messageToPrint != 0
            && messageRoutine
                == Some(M_QuitResponse as unsafe extern "C" fn(::core::ffi::c_int) -> ())
        {
            M_QuitResponse(key_menu_confirm);
        } else {
            S_StartSound(NULL, sfx_swtchn as ::core::ffi::c_int);
            M_QuitDOOM(0 as ::core::ffi::c_int);
        }
        return true_0 as boolean;
    }
    ch = 0 as ::core::ffi::c_int;
    key = -(1 as ::core::ffi::c_int);
    if (*ev).type_0 as ::core::ffi::c_uint
        == ev_joystick as ::core::ffi::c_int as ::core::ffi::c_uint
        && joywait < I_GetTime()
    {
        if (*ev).data3 < 0 as ::core::ffi::c_int {
            key = key_menu_up;
            joywait = I_GetTime() + 5 as ::core::ffi::c_int;
        } else if (*ev).data3 > 0 as ::core::ffi::c_int {
            key = key_menu_down;
            joywait = I_GetTime() + 5 as ::core::ffi::c_int;
        }
        if (*ev).data2 < 0 as ::core::ffi::c_int {
            key = key_menu_left;
            joywait = I_GetTime() + 2 as ::core::ffi::c_int;
        } else if (*ev).data2 > 0 as ::core::ffi::c_int {
            key = key_menu_right;
            joywait = I_GetTime() + 2 as ::core::ffi::c_int;
        }
        if (*ev).data1 & 1 as ::core::ffi::c_int != 0 {
            key = key_menu_forward;
            joywait = I_GetTime() + 5 as ::core::ffi::c_int;
        }
        if (*ev).data1 & 2 as ::core::ffi::c_int != 0 {
            key = key_menu_back;
            joywait = I_GetTime() + 5 as ::core::ffi::c_int;
        }
        if joybmenu >= 0 as ::core::ffi::c_int
            && (*ev).data1 & (1 as ::core::ffi::c_int) << joybmenu != 0 as ::core::ffi::c_int
        {
            key = key_menu_activate;
            joywait = I_GetTime() + 5 as ::core::ffi::c_int;
        }
    } else if (*ev).type_0 as ::core::ffi::c_uint
        == ev_mouse as ::core::ffi::c_int as ::core::ffi::c_uint
        && mousewait < I_GetTime()
    {
        mousey += (*ev).data3;
        if mousey < lasty - 30 as ::core::ffi::c_int {
            key = key_menu_down;
            mousewait = I_GetTime() + 5 as ::core::ffi::c_int;
            lasty -= 30 as ::core::ffi::c_int;
            mousey = lasty;
        } else if mousey > lasty + 30 as ::core::ffi::c_int {
            key = key_menu_up;
            mousewait = I_GetTime() + 5 as ::core::ffi::c_int;
            lasty += 30 as ::core::ffi::c_int;
            mousey = lasty;
        }
        mousex += (*ev).data2;
        if mousex < lastx - 30 as ::core::ffi::c_int {
            key = key_menu_left;
            mousewait = I_GetTime() + 5 as ::core::ffi::c_int;
            lastx -= 30 as ::core::ffi::c_int;
            mousex = lastx;
        } else if mousex > lastx + 30 as ::core::ffi::c_int {
            key = key_menu_right;
            mousewait = I_GetTime() + 5 as ::core::ffi::c_int;
            lastx += 30 as ::core::ffi::c_int;
            mousex = lastx;
        }
        if (*ev).data1 & 1 as ::core::ffi::c_int != 0 {
            key = key_menu_forward;
            mousewait = I_GetTime() + 15 as ::core::ffi::c_int;
        }
        if (*ev).data1 & 2 as ::core::ffi::c_int != 0 {
            key = key_menu_back;
            mousewait = I_GetTime() + 15 as ::core::ffi::c_int;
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
    if saveStringEnter != 0 {
        match key {
            KEY_BACKSPACE => {
                if saveCharIndex > 0 as ::core::ffi::c_int {
                    saveCharIndex -= 1;
                    savegamestrings[saveSlot as usize][saveCharIndex as usize] =
                        0 as ::core::ffi::c_char;
                }
            }
            KEY_ESCAPE => {
                saveStringEnter = 0 as ::core::ffi::c_int;
                M_StringCopy(
                    &raw mut *(&raw mut savegamestrings as *mut [::core::ffi::c_char; 24])
                        .offset(saveSlot as isize) as *mut ::core::ffi::c_char,
                    &raw mut saveOldString as *mut ::core::ffi::c_char,
                    SAVESTRINGSIZE as size_t,
                );
            }
            KEY_ENTER => {
                saveStringEnter = 0 as ::core::ffi::c_int;
                if savegamestrings[saveSlot as usize][0 as ::core::ffi::c_int as usize] != 0 {
                    M_DoSave(saveSlot);
                }
            }
            _ => {
                if vanilla_keyboard_mapping != 0 {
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
                        && saveCharIndex < SAVESTRINGSIZE - 1 as ::core::ffi::c_int
                        && M_StringWidth(
                            &raw mut *(&raw mut savegamestrings as *mut [::core::ffi::c_char; 24])
                                .offset(saveSlot as isize)
                                as *mut ::core::ffi::c_char,
                        ) < (SAVESTRINGSIZE - 2 as ::core::ffi::c_int) * 8 as ::core::ffi::c_int
                    {
                        let fresh0 = saveCharIndex;
                        saveCharIndex = saveCharIndex + 1;
                        savegamestrings[saveSlot as usize][fresh0 as usize] =
                            ch as ::core::ffi::c_char;
                        savegamestrings[saveSlot as usize][saveCharIndex as usize] =
                            0 as ::core::ffi::c_char;
                    }
                }
            }
        }
        return true_0 as boolean;
    }
    if messageToPrint != 0 {
        if messageNeedsInput != 0 {
            if key != ' ' as i32
                && key != KEY_ESCAPE
                && key != key_menu_confirm
                && key != key_menu_abort
            {
                return false_0 as boolean;
            }
        }
        menuactive = messageLastMenuActive as boolean;
        messageToPrint = 0 as ::core::ffi::c_int;
        if messageRoutine.is_some() {
            messageRoutine.expect("non-null function pointer")(key);
        }
        menuactive = false_0 as boolean;
        S_StartSound(NULL, sfx_swtchx as ::core::ffi::c_int);
        return true_0 as boolean;
    }
    if devparm != 0 && key == key_menu_help
        || key != 0 as ::core::ffi::c_int && key == key_menu_screenshot
    {
        G_ScreenShot();
        return true_0 as boolean;
    }
    if menuactive == 0 {
        if key == key_menu_decscreen {
            if automapactive != 0 || chat_on != 0 {
                return false_0 as boolean;
            }
            M_SizeDisplay(0 as ::core::ffi::c_int);
            S_StartSound(NULL, sfx_stnmov as ::core::ffi::c_int);
            return true_0 as boolean;
        } else if key == key_menu_incscreen {
            if automapactive != 0 || chat_on != 0 {
                return false_0 as boolean;
            }
            M_SizeDisplay(1 as ::core::ffi::c_int);
            S_StartSound(NULL, sfx_stnmov as ::core::ffi::c_int);
            return true_0 as boolean;
        } else if key == key_menu_help {
            M_StartControlPanel();
            if gamemode as ::core::ffi::c_uint
                == retail as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                currentMenu = &raw mut ReadDef2;
            } else {
                currentMenu = &raw mut ReadDef1;
            }
            itemOn = 0 as ::core::ffi::c_short;
            S_StartSound(NULL, sfx_swtchn as ::core::ffi::c_int);
            return true_0 as boolean;
        } else if key == key_menu_save {
            M_StartControlPanel();
            S_StartSound(NULL, sfx_swtchn as ::core::ffi::c_int);
            M_SaveGame(0 as ::core::ffi::c_int);
            return true_0 as boolean;
        } else if key == key_menu_load {
            M_StartControlPanel();
            S_StartSound(NULL, sfx_swtchn as ::core::ffi::c_int);
            M_LoadGame(0 as ::core::ffi::c_int);
            return true_0 as boolean;
        } else if key == key_menu_volume {
            M_StartControlPanel();
            currentMenu = &raw mut SoundDef;
            itemOn = sfx_vol as ::core::ffi::c_int as ::core::ffi::c_short;
            S_StartSound(NULL, sfx_swtchn as ::core::ffi::c_int);
            return true_0 as boolean;
        } else if key == key_menu_detail {
            M_ChangeDetail(0 as ::core::ffi::c_int);
            S_StartSound(NULL, sfx_swtchn as ::core::ffi::c_int);
            return true_0 as boolean;
        } else if key == key_menu_qsave {
            S_StartSound(NULL, sfx_swtchn as ::core::ffi::c_int);
            M_QuickSave();
            return true_0 as boolean;
        } else if key == key_menu_endgame {
            S_StartSound(NULL, sfx_swtchn as ::core::ffi::c_int);
            M_EndGame(0 as ::core::ffi::c_int);
            return true_0 as boolean;
        } else if key == key_menu_messages {
            M_ChangeMessages(0 as ::core::ffi::c_int);
            S_StartSound(NULL, sfx_swtchn as ::core::ffi::c_int);
            return true_0 as boolean;
        } else if key == key_menu_qload {
            S_StartSound(NULL, sfx_swtchn as ::core::ffi::c_int);
            M_QuickLoad();
            return true_0 as boolean;
        } else if key == key_menu_quit {
            S_StartSound(NULL, sfx_swtchn as ::core::ffi::c_int);
            M_QuitDOOM(0 as ::core::ffi::c_int);
            return true_0 as boolean;
        } else if key == key_menu_gamma {
            usegamma += 1;
            if usegamma > 4 as ::core::ffi::c_int {
                usegamma = 0 as ::core::ffi::c_int;
            }
            players[consoleplayer as usize].message =
                &raw mut *(&raw mut gammamsg as *mut [::core::ffi::c_char; 26])
                    .offset(usegamma as isize) as *mut ::core::ffi::c_char;
            I_SetPalette(W_CacheLumpName(
                b"PLAYPAL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                PU_CACHE as ::core::ffi::c_int,
            ) as *mut byte);
            return true_0 as boolean;
        }
    }
    if menuactive == 0 {
        if key == key_menu_activate {
            M_StartControlPanel();
            S_StartSound(NULL, sfx_swtchn as ::core::ffi::c_int);
            return true_0 as boolean;
        }
        return false_0 as boolean;
    }
    if key == key_menu_down {
        loop {
            if itemOn as ::core::ffi::c_int + 1 as ::core::ffi::c_int
                > (*currentMenu).numitems as ::core::ffi::c_int - 1 as ::core::ffi::c_int
            {
                itemOn = 0 as ::core::ffi::c_short;
            } else {
                itemOn += 1;
            }
            S_StartSound(NULL, sfx_pstop as ::core::ffi::c_int);
            if !((*(*currentMenu).menuitems.offset(itemOn as isize)).status as ::core::ffi::c_int
                == -(1 as ::core::ffi::c_int))
            {
                break;
            }
        }
        return true_0 as boolean;
    } else if key == key_menu_up {
        loop {
            if itemOn == 0 {
                itemOn = ((*currentMenu).numitems as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                    as ::core::ffi::c_short;
            } else {
                itemOn -= 1;
            }
            S_StartSound(NULL, sfx_pstop as ::core::ffi::c_int);
            if !((*(*currentMenu).menuitems.offset(itemOn as isize)).status as ::core::ffi::c_int
                == -(1 as ::core::ffi::c_int))
            {
                break;
            }
        }
        return true_0 as boolean;
    } else if key == key_menu_left {
        if (*(*currentMenu).menuitems.offset(itemOn as isize))
            .routine
            .is_some()
            && (*(*currentMenu).menuitems.offset(itemOn as isize)).status as ::core::ffi::c_int
                == 2 as ::core::ffi::c_int
        {
            S_StartSound(NULL, sfx_stnmov as ::core::ffi::c_int);
            (*(*currentMenu).menuitems.offset(itemOn as isize))
                .routine
                .expect("non-null function pointer")(0 as ::core::ffi::c_int);
        }
        return true_0 as boolean;
    } else if key == key_menu_right {
        if (*(*currentMenu).menuitems.offset(itemOn as isize))
            .routine
            .is_some()
            && (*(*currentMenu).menuitems.offset(itemOn as isize)).status as ::core::ffi::c_int
                == 2 as ::core::ffi::c_int
        {
            S_StartSound(NULL, sfx_stnmov as ::core::ffi::c_int);
            (*(*currentMenu).menuitems.offset(itemOn as isize))
                .routine
                .expect("non-null function pointer")(1 as ::core::ffi::c_int);
        }
        return true_0 as boolean;
    } else if key == key_menu_forward {
        if (*(*currentMenu).menuitems.offset(itemOn as isize))
            .routine
            .is_some()
            && (*(*currentMenu).menuitems.offset(itemOn as isize)).status as ::core::ffi::c_int != 0
        {
            (*currentMenu).lastOn = itemOn;
            if (*(*currentMenu).menuitems.offset(itemOn as isize)).status as ::core::ffi::c_int
                == 2 as ::core::ffi::c_int
            {
                (*(*currentMenu).menuitems.offset(itemOn as isize))
                    .routine
                    .expect("non-null function pointer")(1 as ::core::ffi::c_int);
                S_StartSound(NULL, sfx_stnmov as ::core::ffi::c_int);
            } else {
                (*(*currentMenu).menuitems.offset(itemOn as isize))
                    .routine
                    .expect("non-null function pointer")(
                    itemOn as ::core::ffi::c_int
                );
                S_StartSound(NULL, sfx_pistol as ::core::ffi::c_int);
            }
        }
        return true_0 as boolean;
    } else if key == key_menu_activate {
        (*currentMenu).lastOn = itemOn;
        M_ClearMenus();
        S_StartSound(NULL, sfx_swtchx as ::core::ffi::c_int);
        return true_0 as boolean;
    } else if key == key_menu_back {
        (*currentMenu).lastOn = itemOn;
        if !(*currentMenu).prevMenu.is_null() {
            currentMenu = (*currentMenu).prevMenu as *mut menu_t;
            itemOn = (*currentMenu).lastOn;
            S_StartSound(NULL, sfx_swtchn as ::core::ffi::c_int);
        }
        return true_0 as boolean;
    } else if ch != 0 as ::core::ffi::c_int || IsNullKey(key) != 0 {
        i = itemOn as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
        while i < (*currentMenu).numitems as ::core::ffi::c_int {
            if (*(*currentMenu).menuitems.offset(i as isize)).alphaKey as ::core::ffi::c_int == ch {
                itemOn = i as ::core::ffi::c_short;
                S_StartSound(NULL, sfx_pstop as ::core::ffi::c_int);
                return true_0 as boolean;
            }
            i += 1;
        }
        i = 0 as ::core::ffi::c_int;
        while i <= itemOn as ::core::ffi::c_int {
            if (*(*currentMenu).menuitems.offset(i as isize)).alphaKey as ::core::ffi::c_int == ch {
                itemOn = i as ::core::ffi::c_short;
                S_StartSound(NULL, sfx_pstop as ::core::ffi::c_int);
                return true_0 as boolean;
            }
            i += 1;
        }
    }
    return false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn M_StartControlPanel() {
    if menuactive != 0 {
        return;
    }
    menuactive = 1 as boolean;
    currentMenu = &raw mut MainDef;
    itemOn = (*currentMenu).lastOn;
}
#[no_mangle]
pub unsafe extern "C" fn M_Drawer() {
    static mut x: ::core::ffi::c_short = 0;
    static mut y: ::core::ffi::c_short = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut max: ::core::ffi::c_uint = 0;
    let mut string: [::core::ffi::c_char; 80] = [0; 80];
    let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut start: ::core::ffi::c_int = 0;
    inhelpscreens = false_0 as boolean;
    if messageToPrint != 0 {
        start = 0 as ::core::ffi::c_int;
        y = (SCREENHEIGHT / 2 as ::core::ffi::c_int
            - M_StringHeight(messageString) / 2 as ::core::ffi::c_int)
            as ::core::ffi::c_short;
        while *messageString.offset(start as isize) as ::core::ffi::c_int != '\0' as i32 {
            let mut foundnewline: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            i = 0 as ::core::ffi::c_uint;
            while (i as size_t) < strlen(messageString.offset(start as isize)) {
                if *messageString.offset((start as ::core::ffi::c_uint).wrapping_add(i) as isize)
                    as ::core::ffi::c_int
                    == '\n' as i32
                {
                    M_StringCopy(
                        &raw mut string as *mut ::core::ffi::c_char,
                        messageString.offset(start as isize),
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
                    messageString.offset(start as isize),
                    ::core::mem::size_of::<[::core::ffi::c_char; 80]>() as size_t,
                );
                start = (start as size_t)
                    .wrapping_add(strlen(&raw mut string as *mut ::core::ffi::c_char))
                    as ::core::ffi::c_int as ::core::ffi::c_int;
            }
            x = (SCREENWIDTH / 2 as ::core::ffi::c_int
                - M_StringWidth(&raw mut string as *mut ::core::ffi::c_char)
                    / 2 as ::core::ffi::c_int) as ::core::ffi::c_short;
            M_WriteText(
                x as ::core::ffi::c_int,
                y as ::core::ffi::c_int,
                &raw mut string as *mut ::core::ffi::c_char,
            );
            y = (y as ::core::ffi::c_int
                + (*hu_font[0 as ::core::ffi::c_int as usize]).height as ::core::ffi::c_int)
                as ::core::ffi::c_short;
        }
        return;
    }
    if menuactive == 0 {
        return;
    }
    if (*currentMenu).routine.is_some() {
        ::core::mem::transmute::<_, fn()>(
            (*currentMenu).routine.expect("non-null function pointer"),
        )();
    }
    x = (*currentMenu).x;
    y = (*currentMenu).y;
    max = (*currentMenu).numitems as ::core::ffi::c_uint;
    i = 0 as ::core::ffi::c_uint;
    while i < max {
        name = &raw mut (*(*currentMenu).menuitems.offset(i as isize)).name
            as *mut ::core::ffi::c_char;
        if *name.offset(0 as ::core::ffi::c_int as isize) != 0 {
            V_DrawPatchDirect(
                x as ::core::ffi::c_int,
                y as ::core::ffi::c_int,
                W_CacheLumpName(name, PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
            );
        }
        y = (y as ::core::ffi::c_int + LINEHEIGHT) as ::core::ffi::c_short;
        i = i.wrapping_add(1);
    }
    V_DrawPatchDirect(
        x as ::core::ffi::c_int + SKULLXOFF,
        (*currentMenu).y as ::core::ffi::c_int - 5 as ::core::ffi::c_int
            + itemOn as ::core::ffi::c_int * LINEHEIGHT,
        W_CacheLumpName(
            skullName[whichSkull as usize],
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut patch_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn M_ClearMenus() {
    menuactive = 0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn M_SetupNextMenu(mut menudef: *mut menu_t) {
    currentMenu = menudef;
    itemOn = (*currentMenu).lastOn;
}
#[no_mangle]
pub unsafe extern "C" fn M_Ticker() {
    skullAnimCounter -= 1;
    if skullAnimCounter as ::core::ffi::c_int <= 0 as ::core::ffi::c_int {
        whichSkull =
            (whichSkull as ::core::ffi::c_int ^ 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
        skullAnimCounter = 8 as ::core::ffi::c_short;
    }
}
#[no_mangle]
pub unsafe extern "C" fn M_Init() {
    currentMenu = &raw mut MainDef;
    menuactive = 0 as boolean;
    itemOn = (*currentMenu).lastOn;
    whichSkull = 0 as ::core::ffi::c_short;
    skullAnimCounter = 10 as ::core::ffi::c_short;
    screenSize = screenblocks - 3 as ::core::ffi::c_int;
    messageToPrint = 0 as ::core::ffi::c_int;
    messageString = ::core::ptr::null_mut::<::core::ffi::c_char>();
    messageLastMenuActive = menuactive as ::core::ffi::c_int;
    quickSaveSlot = -(1 as ::core::ffi::c_int);
    match gamemode as ::core::ffi::c_uint {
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
    if (gameversion as ::core::ffi::c_uint)
        < exe_ultimate as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        EpiDef.numitems -= 1;
    }
}
