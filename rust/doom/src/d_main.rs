use crate::types::*;
extern "C" {
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn memmove(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn I_GetTime() -> ::core::ffi::c_int;
    fn I_Sleep(ms: ::core::ffi::c_int);
    fn I_InitTimer();
    fn NetUpdate();
    fn TryRunTics();
    fn D_StartGameLoop();
    static mut gametic: ::core::ffi::c_int;
    static mut gamemode: GameMode_t;
    static mut gamemission: GameMission_t;
    static mut gameversion: GameVersion_t;
    static mut gamedescription: *mut ::core::ffi::c_char;
    static mut modifiedgame: boolean;
    static mut timelimit: ::core::ffi::c_int;
    static mut netgame: boolean;
    static mut deathmatch: ::core::ffi::c_int;
    static mut sfxVolume: ::core::ffi::c_int;
    static mut musicVolume: ::core::ffi::c_int;
    static mut automapactive: boolean;
    static mut menuactive: boolean;
    static mut paused: boolean;
    static mut viewactive: boolean;
    static mut nodrawers: boolean;
    static mut testcontrols: boolean;
    static mut testcontrols_mousespeed: ::core::ffi::c_int;
    static mut consoleplayer: ::core::ffi::c_int;
    static mut displayplayer: ::core::ffi::c_int;
    static mut usergame: boolean;
    static mut demoplayback: boolean;
    static mut demorecording: boolean;
    static mut singledemo: boolean;
    static mut gamestate: gamestate_t;
    static mut players: [player_t; 4];
    static mut mouseSensitivity: ::core::ffi::c_int;
    fn I_InitSound(use_sfx_prefix: boolean);
    fn I_InitMusic();
    fn I_BindSoundVariables();
    fn D_FindIWAD(
        mask: ::core::ffi::c_int,
        mission: *mut GameMission_t,
    ) -> *mut ::core::ffi::c_char;
    fn D_SaveGameIWADName(gamemission_0: GameMission_t) -> *mut ::core::ffi::c_char;
    fn Z_Init();
    fn Z_Malloc(
        size: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
        ptr: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn W_ParseCommandLine() -> boolean;
    static mut lumpinfo: *mut lumpinfo_t;
    static mut numlumps: ::core::ffi::c_uint;
    fn W_AddFile(filename: *mut ::core::ffi::c_char) -> *mut wad_file_t;
    fn W_CheckNumForName(name: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn W_CacheLumpName(
        name: *mut ::core::ffi::c_char,
        tag: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn W_GenerateHashTable();
    fn W_CheckCorrectIWAD(mission: GameMission_t);
    fn S_Init(sfxVolume_0: ::core::ffi::c_int, musicVolume_0: ::core::ffi::c_int);
    fn S_StartMusic(music_id: ::core::ffi::c_int);
    fn S_UpdateSounds(listener: *mut mobj_t);
    static mut snd_channels: ::core::ffi::c_int;
    fn V_Init();
    fn V_DrawPatch(x: ::core::ffi::c_int, y: ::core::ffi::c_int, patch: *mut patch_t);
    fn V_DrawPatchDirect(x: ::core::ffi::c_int, y: ::core::ffi::c_int, patch: *mut patch_t);
    fn V_RestoreBuffer();
    fn V_DrawMouseSpeedBox(speed: ::core::ffi::c_int);
    fn D_PopEvent() -> *mut event_t;
    fn F_Drawer();
    fn wipe_StartScreen(
        x: ::core::ffi::c_int,
        y: ::core::ffi::c_int,
        width: ::core::ffi::c_int,
        height: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn wipe_EndScreen(
        x: ::core::ffi::c_int,
        y: ::core::ffi::c_int,
        width: ::core::ffi::c_int,
        height: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn wipe_ScreenWipe(
        wipeno: ::core::ffi::c_int,
        x: ::core::ffi::c_int,
        y: ::core::ffi::c_int,
        width: ::core::ffi::c_int,
        height: ::core::ffi::c_int,
        ticks: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut myargc: ::core::ffi::c_int;
    static mut myargv: *mut *mut ::core::ffi::c_char;
    fn M_CheckParm(check: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn M_CheckParmWithArgs(
        check: *mut ::core::ffi::c_char,
        num_args: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn M_LoadDefaults();
    fn M_SaveDefaults();
    fn M_SetConfigDir(dir: *mut ::core::ffi::c_char);
    fn M_BindVariable(name: *mut ::core::ffi::c_char, variable: *mut ::core::ffi::c_void);
    fn M_SetConfigFilenames(
        main_config: *mut ::core::ffi::c_char,
        extra_config: *mut ::core::ffi::c_char,
    );
    fn M_GetSaveGameDir(iwadname: *mut ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    static mut key_multi_msgplayer: [::core::ffi::c_int; 8];
    fn M_BindBaseControls();
    fn M_BindWeaponControls();
    fn M_BindMapControls();
    fn M_BindMenuControls();
    fn M_BindChatControls(num_players: ::core::ffi::c_uint);
    fn M_ApplyPlatformDefaults();
    fn M_StringCopy(
        dest: *mut ::core::ffi::c_char,
        src: *const ::core::ffi::c_char,
        dest_size: size_t,
    ) -> boolean;
    fn M_StringEndsWith(
        s: *const ::core::ffi::c_char,
        suffix: *const ::core::ffi::c_char,
    ) -> boolean;
    fn M_snprintf(
        buf: *mut ::core::ffi::c_char,
        buf_len: size_t,
        s: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn M_Responder(ev: *mut event_t) -> boolean;
    fn M_Drawer();
    fn M_Init();
    static mut detailLevel: ::core::ffi::c_int;
    static mut screenblocks: ::core::ffi::c_int;
    fn P_SaveGameFile(slot: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn I_Endoom(data: *mut byte);
    fn I_InitJoystick();
    fn I_BindJoystickVariables();
    fn I_Error(error: *mut ::core::ffi::c_char, ...);
    fn I_AtExit(func: atexit_func_t, run_if_error: boolean);
    fn I_PrintStartupBanner(gamedescription_0: *mut ::core::ffi::c_char);
    fn I_PrintBanner(text: *mut ::core::ffi::c_char);
    fn I_PrintDivider();
    fn I_InitGraphics();
    fn I_GraphicsCheckCommandLine();
    fn I_SetPalette(palette: *mut byte);
    fn I_UpdateNoBlit();
    fn I_FinishUpdate();
    fn I_SetWindowTitle(title_0: *mut ::core::ffi::c_char);
    fn I_CheckIsScreensaver();
    fn I_SetGrabMouseCallback(func: grabmouse_callback_t);
    fn I_DisplayFPSDots(dots_on: boolean);
    fn I_BindVideoVariables();
    fn I_StartFrame();
    fn I_EnableLoadingDisk();
    static mut screenvisible: boolean;
    static mut screensaver_mode: boolean;
    fn G_InitNew(skill: skill_t, episode: ::core::ffi::c_int, map: ::core::ffi::c_int);
    fn G_DeferedPlayDemo(demo: *mut ::core::ffi::c_char);
    fn G_LoadGame(name: *mut ::core::ffi::c_char);
    fn G_RecordDemo(name: *mut ::core::ffi::c_char);
    fn G_BeginRecording();
    fn G_TimeDemo(name: *mut ::core::ffi::c_char);
    fn G_CheckDemoStatus() -> boolean;
    fn G_Responder(ev: *mut event_t) -> boolean;
    fn G_VanillaVersionCode() -> ::core::ffi::c_int;
    static mut vanilla_savegame_limit: ::core::ffi::c_int;
    static mut vanilla_demo_limit: ::core::ffi::c_int;
    fn HU_Init();
    fn HU_Drawer();
    fn HU_Erase();
    static mut chat_macros: [*mut ::core::ffi::c_char; 10];
    fn WI_Drawer();
    fn ST_Drawer(fullscreen: boolean, refresh: boolean);
    fn ST_Init();
    fn AM_Drawer();
    static mut drone: boolean;
    fn P_Init();
    static mut scaledviewwidth: ::core::ffi::c_int;
    static mut viewheight: ::core::ffi::c_int;
    static mut viewwindowx: ::core::ffi::c_int;
    static mut viewwindowy: ::core::ffi::c_int;
    fn R_RenderPlayerView(player: *mut player_t);
    fn R_Init();
    fn R_FillBackScreen();
    fn R_DrawViewBorder();
    fn StatDump();
    static mut gameaction: gameaction_t;
    static mut inhelpscreens: boolean;
    fn D_ConnectNetGame();
    fn D_CheckNetGame();
    static mut setsizeneeded: boolean;
    static mut showMessages: ::core::ffi::c_int;
    fn R_ExecuteSetViewSize();
}
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
#[no_mangle]
pub static mut savegamedir: *mut ::core::ffi::c_char =
    ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
#[no_mangle]
pub static mut iwadfile: *mut ::core::ffi::c_char =
    ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
#[no_mangle]
pub static mut devparm: boolean = 0;
#[no_mangle]
pub static mut nomonsters: boolean = 0;
#[no_mangle]
pub static mut respawnparm: boolean = 0;
#[no_mangle]
pub static mut fastparm: boolean = 0;
#[no_mangle]
pub static mut startskill: skill_t = sk_baby;
#[no_mangle]
pub static mut startepisode: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut startmap: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut autostart: boolean = 0;
#[no_mangle]
pub static mut startloadgame: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut advancedemo: boolean = 0;
#[no_mangle]
pub static mut storedemo: boolean = 0;
#[no_mangle]
pub static mut bfgedition: boolean = 0;
#[no_mangle]
pub static mut main_loop_started: boolean = false_0 as boolean;
#[no_mangle]
pub static mut wadfile: [::core::ffi::c_char; 1024] = [0; 1024];
#[no_mangle]
pub static mut mapdir: [::core::ffi::c_char; 1024] = [0; 1024];
#[no_mangle]
pub static mut show_endoom: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn D_ProcessEvents() {
    let mut ev: *mut event_t = ::core::ptr::null_mut::<event_t>();
    if storedemo != 0 {
        return;
    }
    loop {
        ev = D_PopEvent();
        if ev.is_null() {
            break;
        }
        if M_Responder(ev) != 0 {
            continue;
        }
        G_Responder(ev);
    }
}
#[no_mangle]
pub static mut wipegamestate: gamestate_t = GS_DEMOSCREEN;
#[no_mangle]
pub unsafe extern "C" fn D_Display() {
    static mut viewactivestate: boolean = false_0 as boolean;
    static mut menuactivestate: boolean = false_0 as boolean;
    static mut inhelpscreensstate: boolean = false_0 as boolean;
    static mut fullscreen: boolean = false_0 as boolean;
    static mut oldgamestate: gamestate_t = 4294967295 as gamestate_t;
    static mut borderdrawcount: ::core::ffi::c_int = 0;
    let mut nowtime: ::core::ffi::c_int = 0;
    let mut tics: ::core::ffi::c_int = 0;
    let mut wipestart: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut done: boolean = 0;
    let mut wipe: boolean = 0;
    let mut redrawsbar: boolean = 0;
    if nodrawers != 0 {
        return;
    }
    redrawsbar = false_0 as boolean;
    if setsizeneeded != 0 {
        R_ExecuteSetViewSize();
        oldgamestate = 4294967295 as gamestate_t;
        borderdrawcount = 3 as ::core::ffi::c_int;
    }
    if gamestate as ::core::ffi::c_uint != wipegamestate as ::core::ffi::c_uint {
        wipe = true_0 as boolean;
        wipe_StartScreen(
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            SCREENWIDTH,
            SCREENHEIGHT,
        );
    } else {
        wipe = false_0 as boolean;
    }
    if gamestate as ::core::ffi::c_uint == GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint
        && gametic != 0
    {
        HU_Erase();
    }
    match gamestate as ::core::ffi::c_uint {
        0 => {
            if !(gametic == 0) {
                if automapactive != 0 {
                    AM_Drawer();
                }
                if wipe != 0 || viewheight != 200 as ::core::ffi::c_int && fullscreen != 0 {
                    redrawsbar = true_0 as boolean;
                }
                if inhelpscreensstate != 0 && inhelpscreens == 0 {
                    redrawsbar = true_0 as boolean;
                }
                ST_Drawer(
                    (viewheight == 200 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean,
                    redrawsbar,
                );
                fullscreen =
                    (viewheight == 200 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean;
            }
        }
        1 => {
            WI_Drawer();
        }
        2 => {
            F_Drawer();
        }
        3 => {
            D_PageDrawer();
        }
        _ => {}
    }
    I_UpdateNoBlit();
    if gamestate as ::core::ffi::c_uint == GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint
        && automapactive == 0
        && gametic != 0
    {
        R_RenderPlayerView(
            (&raw mut players as *mut player_t).offset(displayplayer as isize) as *mut player_t,
        );
    }
    if gamestate as ::core::ffi::c_uint == GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint
        && gametic != 0
    {
        HU_Drawer();
    }
    if gamestate as ::core::ffi::c_uint != oldgamestate as ::core::ffi::c_uint
        && gamestate as ::core::ffi::c_uint != GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        I_SetPalette(W_CacheLumpName(
            b"PLAYPAL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut byte);
    }
    if gamestate as ::core::ffi::c_uint == GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint
        && oldgamestate as ::core::ffi::c_uint
            != GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        viewactivestate = false_0 as boolean;
        R_FillBackScreen();
    }
    if gamestate as ::core::ffi::c_uint == GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint
        && automapactive == 0
        && scaledviewwidth != 320 as ::core::ffi::c_int
    {
        if menuactive != 0 || menuactivestate != 0 || viewactivestate == 0 {
            borderdrawcount = 3 as ::core::ffi::c_int;
        }
        if borderdrawcount != 0 {
            R_DrawViewBorder();
            borderdrawcount -= 1;
        }
    }
    if testcontrols != 0 {
        V_DrawMouseSpeedBox(testcontrols_mousespeed);
    }
    menuactivestate = menuactive;
    viewactivestate = viewactive;
    inhelpscreensstate = inhelpscreens;
    wipegamestate = gamestate;
    oldgamestate = wipegamestate;
    if paused != 0 {
        if automapactive != 0 {
            y = 4 as ::core::ffi::c_int;
        } else {
            y = viewwindowy + 4 as ::core::ffi::c_int;
        }
        V_DrawPatchDirect(
            viewwindowx + (scaledviewwidth - 68 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int,
            y,
            W_CacheLumpName(
                b"M_PAUSE\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                PU_CACHE as ::core::ffi::c_int,
            ) as *mut patch_t,
        );
    }
    M_Drawer();
    NetUpdate();
    if wipe == 0 {
        I_FinishUpdate();
        return;
    }
    wipe_EndScreen(
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        SCREENWIDTH,
        SCREENHEIGHT,
    );
    wipestart = I_GetTime() - 1 as ::core::ffi::c_int;
    loop {
        loop {
            nowtime = I_GetTime();
            tics = nowtime - wipestart;
            I_Sleep(1 as ::core::ffi::c_int);
            if !(tics <= 0 as ::core::ffi::c_int) {
                break;
            }
        }
        wipestart = nowtime;
        done = wipe_ScreenWipe(
            wipe_Melt as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            SCREENWIDTH,
            SCREENHEIGHT,
            tics,
        ) as boolean;
        I_UpdateNoBlit();
        M_Drawer();
        I_FinishUpdate();
        if !(done == 0) {
            break;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn D_BindVariables() {
    let mut i: ::core::ffi::c_int = 0;
    M_ApplyPlatformDefaults();
    I_BindVideoVariables();
    I_BindJoystickVariables();
    I_BindSoundVariables();
    M_BindBaseControls();
    M_BindWeaponControls();
    M_BindMapControls();
    M_BindMenuControls();
    M_BindChatControls(MAXPLAYERS as ::core::ffi::c_uint);
    key_multi_msgplayer[0 as ::core::ffi::c_int as usize] = HUSTR_KEYGREEN;
    key_multi_msgplayer[1 as ::core::ffi::c_int as usize] = HUSTR_KEYINDIGO;
    key_multi_msgplayer[2 as ::core::ffi::c_int as usize] = HUSTR_KEYBROWN;
    key_multi_msgplayer[3 as ::core::ffi::c_int as usize] = HUSTR_KEYRED;
    M_BindVariable(
        b"mouse_sensitivity\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut mouseSensitivity as *mut ::core::ffi::c_void,
    );
    M_BindVariable(
        b"sfx_volume\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut sfxVolume as *mut ::core::ffi::c_void,
    );
    M_BindVariable(
        b"music_volume\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut musicVolume as *mut ::core::ffi::c_void,
    );
    M_BindVariable(
        b"show_messages\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut showMessages as *mut ::core::ffi::c_void,
    );
    M_BindVariable(
        b"screenblocks\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut screenblocks as *mut ::core::ffi::c_void,
    );
    M_BindVariable(
        b"detaillevel\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut detailLevel as *mut ::core::ffi::c_void,
    );
    M_BindVariable(
        b"snd_channels\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut snd_channels as *mut ::core::ffi::c_void,
    );
    M_BindVariable(
        b"vanilla_savegame_limit\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut vanilla_savegame_limit as *mut ::core::ffi::c_void,
    );
    M_BindVariable(
        b"vanilla_demo_limit\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut vanilla_demo_limit as *mut ::core::ffi::c_void,
    );
    M_BindVariable(
        b"show_endoom\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut show_endoom as *mut ::core::ffi::c_void,
    );
    i = 0 as ::core::ffi::c_int;
    while i < 10 as ::core::ffi::c_int {
        let mut buf: [::core::ffi::c_char; 12] = [0; 12];
        M_snprintf(
            &raw mut buf as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 12]>() as size_t,
            b"chatmacro%i\0" as *const u8 as *const ::core::ffi::c_char,
            i,
        );
        M_BindVariable(
            &raw mut buf as *mut ::core::ffi::c_char,
            (&raw mut chat_macros as *mut *mut ::core::ffi::c_char).offset(i as isize)
                as *mut *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        );
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn D_GrabMouseCallback() -> boolean {
    if drone != 0 {
        return false_0 as boolean;
    }
    if menuactive != 0 || paused != 0 {
        return false_0 as boolean;
    }
    return (gamestate as ::core::ffi::c_uint
        == GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint
        && demoplayback == 0
        && advancedemo == 0) as ::core::ffi::c_int as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn doomgeneric_Tick() {
    I_StartFrame();
    TryRunTics();
    S_UpdateSounds(players[consoleplayer as usize].mo);
    if screenvisible != 0 {
        D_Display();
    }
}
#[no_mangle]
pub unsafe extern "C" fn D_DoomLoop() {
    if bfgedition != 0
        && (demorecording != 0
            || gameaction as ::core::ffi::c_uint
                == ga_playdemo as ::core::ffi::c_int as ::core::ffi::c_uint
            || netgame != 0)
    {
        printf(
            b" WARNING: You are playing using one of the Doom Classic\n IWAD files shipped with the Doom 3: BFG Edition. These are\n known to be incompatible with the regular IWAD files and\n may cause demos and network games to get out of sync.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if demorecording != 0 {
        G_BeginRecording();
    }
    main_loop_started = true_0 as boolean;
    TryRunTics();
    I_SetWindowTitle(gamedescription);
    I_GraphicsCheckCommandLine();
    I_SetGrabMouseCallback(Some(
        D_GrabMouseCallback as unsafe extern "C" fn() -> boolean,
    ));
    I_InitGraphics();
    I_EnableLoadingDisk();
    V_RestoreBuffer();
    R_ExecuteSetViewSize();
    D_StartGameLoop();
    if testcontrols != 0 {
        wipegamestate = gamestate;
    }
    doomgeneric_Tick();
}
#[no_mangle]
pub static mut demosequence: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut pagetic: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut pagename: *mut ::core::ffi::c_char =
    ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
#[no_mangle]
pub unsafe extern "C" fn D_PageTicker() {
    pagetic -= 1;
    if pagetic < 0 as ::core::ffi::c_int {
        D_AdvanceDemo();
    }
}
#[no_mangle]
pub unsafe extern "C" fn D_PageDrawer() {
    V_DrawPatch(
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        W_CacheLumpName(pagename, PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn D_AdvanceDemo() {
    advancedemo = true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn D_DoAdvanceDemo() {
    players[consoleplayer as usize].playerstate = PST_LIVE;
    advancedemo = false_0 as boolean;
    usergame = false_0 as boolean;
    paused = false_0 as boolean;
    gameaction = ga_nothing;
    if gameversion as ::core::ffi::c_uint
        == exe_ultimate as ::core::ffi::c_int as ::core::ffi::c_uint
        || gameversion as ::core::ffi::c_uint
            == exe_final as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        demosequence = (demosequence + 1 as ::core::ffi::c_int) % 7 as ::core::ffi::c_int;
    } else {
        demosequence = (demosequence + 1 as ::core::ffi::c_int) % 6 as ::core::ffi::c_int;
    }
    match demosequence {
        0 => {
            if gamemode as ::core::ffi::c_uint
                == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                pagetic = TICRATE * 11 as ::core::ffi::c_int;
            } else {
                pagetic = 170 as ::core::ffi::c_int;
            }
            gamestate = GS_DEMOSCREEN;
            pagename = b"TITLEPIC\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            if gamemode as ::core::ffi::c_uint
                == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                S_StartMusic(mus_dm2ttl as ::core::ffi::c_int);
            } else {
                S_StartMusic(mus_intro as ::core::ffi::c_int);
            }
        }
        1 => {
            G_DeferedPlayDemo(
                b"demo1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
        }
        2 => {
            pagetic = 200 as ::core::ffi::c_int;
            gamestate = GS_DEMOSCREEN;
            pagename =
                b"CREDIT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
        3 => {
            G_DeferedPlayDemo(
                b"demo2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
        }
        4 => {
            gamestate = GS_DEMOSCREEN;
            if gamemode as ::core::ffi::c_uint
                == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                pagetic = TICRATE * 11 as ::core::ffi::c_int;
                pagename = b"TITLEPIC\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                S_StartMusic(mus_dm2ttl as ::core::ffi::c_int);
            } else {
                pagetic = 200 as ::core::ffi::c_int;
                if gamemode as ::core::ffi::c_uint
                    == retail as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    pagename = b"CREDIT\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                } else {
                    pagename = b"HELP2\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                }
            }
        }
        5 => {
            G_DeferedPlayDemo(
                b"demo3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
        }
        6 => {
            G_DeferedPlayDemo(
                b"demo4\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
        }
        _ => {}
    }
    if bfgedition != 0
        && strcasecmp(
            pagename,
            b"TITLEPIC\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
        && W_CheckNumForName(
            b"titlepic\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        ) < 0 as ::core::ffi::c_int
    {
        pagename =
            b"INTERPIC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    }
}
#[no_mangle]
pub unsafe extern "C" fn D_StartTitle() {
    gameaction = ga_nothing;
    demosequence = -(1 as ::core::ffi::c_int);
    D_AdvanceDemo();
}
static mut banners: [*mut ::core::ffi::c_char; 7] = [
    b"                         DOOM 2: Hell on Earth v%i.%i                           \0"
        as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    b"                            DOOM Shareware Startup v%i.%i                           \0"
        as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    b"                            DOOM Registered Startup v%i.%i                           \0"
        as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    b"                          DOOM System Startup v%i.%i                          \0" as *const u8
        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    b"                         The Ultimate DOOM Startup v%i.%i                        \0"
        as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    b"                     DOOM 2: TNT - Evilution v%i.%i                           \0" as *const u8
        as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    b"                   DOOM 2: Plutonia Experiment v%i.%i                           \0"
        as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
];
unsafe extern "C" fn GetGameName(
    mut gamename: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut i: size_t = 0;
    let mut deh_sub: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    i = 0 as size_t;
    while i
        < (::core::mem::size_of::<[*mut ::core::ffi::c_char; 7]>() as usize)
            .wrapping_div(::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize)
    {
        deh_sub = banners[i as usize];
        if deh_sub != banners[i as usize] {
            let mut gamename_size: size_t = 0;
            let mut version: ::core::ffi::c_int = 0;
            gamename_size = strlen(deh_sub).wrapping_add(10 as size_t);
            gamename = Z_Malloc(
                gamename_size as ::core::ffi::c_int,
                PU_STATIC as ::core::ffi::c_int,
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
            ) as *mut ::core::ffi::c_char;
            version = G_VanillaVersionCode();
            M_snprintf(
                gamename,
                gamename_size,
                deh_sub,
                version / 100 as ::core::ffi::c_int,
                version % 100 as ::core::ffi::c_int,
            );
            while *gamename.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                != '\0' as i32
                && *(*__ctype_b_loc()).offset(*gamename.offset(0 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                    != 0
            {
                memmove(
                    gamename as *mut ::core::ffi::c_void,
                    gamename.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_void,
                    gamename_size.wrapping_sub(1 as size_t),
                );
            }
            while *gamename.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                != '\0' as i32
                && *(*__ctype_b_loc()).offset(
                    *gamename.offset(strlen(gamename).wrapping_sub(1 as size_t) as isize)
                        as ::core::ffi::c_int as isize,
                ) as ::core::ffi::c_int
                    & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                    != 0
            {
                *gamename.offset(strlen(gamename).wrapping_sub(1 as size_t) as isize) =
                    '\0' as i32 as ::core::ffi::c_char;
            }
            return gamename;
        }
        i = i.wrapping_add(1);
    }
    return gamename;
}
unsafe extern "C" fn SetMissionForPackName(mut pack_name: *mut ::core::ffi::c_char) {
    let mut i: ::core::ffi::c_int = 0;
    static mut packs: [C2RustUnnamed_4ec6a346; 3] = [
        C2RustUnnamed_4ec6a346 {
            name: b"doom2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            mission: doom2 as ::core::ffi::c_int,
        },
        C2RustUnnamed_4ec6a346 {
            name: b"tnt\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            mission: pack_tnt as ::core::ffi::c_int,
        },
        C2RustUnnamed_4ec6a346 {
            name: b"plutonia\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            mission: pack_plut as ::core::ffi::c_int,
        },
    ];
    i = 0 as ::core::ffi::c_int;
    while (i as usize)
        < (::core::mem::size_of::<[C2RustUnnamed_4ec6a346; 3]>() as usize)
            .wrapping_div(::core::mem::size_of::<C2RustUnnamed_4ec6a346>() as usize)
    {
        if strcasecmp(pack_name, packs[i as usize].name) == 0 {
            gamemission = packs[i as usize].mission as GameMission_t;
            return;
        }
        i += 1;
    }
    printf(b"Valid mission packs are:\n\0" as *const u8 as *const ::core::ffi::c_char);
    i = 0 as ::core::ffi::c_int;
    while (i as usize)
        < (::core::mem::size_of::<[C2RustUnnamed_4ec6a346; 3]>() as usize)
            .wrapping_div(::core::mem::size_of::<C2RustUnnamed_4ec6a346>() as usize)
    {
        printf(
            b"\t%s\n\0" as *const u8 as *const ::core::ffi::c_char,
            packs[i as usize].name,
        );
        i += 1;
    }
    I_Error(
        b"Unknown mission pack name: %s\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        pack_name,
    );
}
#[no_mangle]
pub unsafe extern "C" fn D_IdentifyVersion() {
    if gamemission as ::core::ffi::c_uint == none as ::core::ffi::c_int as ::core::ffi::c_uint {
        let mut i: ::core::ffi::c_uint = 0;
        i = 0 as ::core::ffi::c_uint;
        while i < numlumps {
            if strncasecmp(
                &raw mut (*lumpinfo.offset(i as isize)).name as *mut ::core::ffi::c_char,
                b"MAP01\0" as *const u8 as *const ::core::ffi::c_char,
                8 as size_t,
            ) == 0
            {
                gamemission = doom2;
                break;
            } else if strncasecmp(
                &raw mut (*lumpinfo.offset(i as isize)).name as *mut ::core::ffi::c_char,
                b"E1M1\0" as *const u8 as *const ::core::ffi::c_char,
                8 as size_t,
            ) == 0
            {
                gamemission = doom;
                break;
            } else {
                i = i.wrapping_add(1);
            }
        }
        if gamemission as ::core::ffi::c_uint == none as ::core::ffi::c_int as ::core::ffi::c_uint {
            I_Error(
                b"Unknown or invalid IWAD file.\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
    }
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
        if W_CheckNumForName(
            b"E4M1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        ) > 0 as ::core::ffi::c_int
        {
            gamemode = retail;
        } else if W_CheckNumForName(
            b"E3M1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        ) > 0 as ::core::ffi::c_int
        {
            gamemode = registered;
        } else {
            gamemode = shareware;
        }
    } else {
        let mut p: ::core::ffi::c_int = 0;
        gamemode = commercial;
        p = M_CheckParmWithArgs(
            b"-pack\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            1 as ::core::ffi::c_int,
        );
        if p > 0 as ::core::ffi::c_int {
            SetMissionForPackName(*myargv.offset((p + 1 as ::core::ffi::c_int) as isize));
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn D_SetGameDescription() {
    let mut is_freedoom: boolean = (W_CheckNumForName(
        b"FREEDOOM\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) >= 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as boolean;
    let mut is_freedm: boolean = (W_CheckNumForName(
        b"FREEDM\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) >= 0 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean;
    gamedescription =
        b"Unknown\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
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
        if is_freedoom != 0 {
            gamedescription = GetGameName(
                b"Freedoom: Phase 1\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        } else if gamemode as ::core::ffi::c_uint
            == retail as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            gamedescription = GetGameName(
                b"The Ultimate DOOM\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        } else if gamemode as ::core::ffi::c_uint
            == registered as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            gamedescription = GetGameName(
                b"DOOM Registered\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        } else if gamemode as ::core::ffi::c_uint
            == shareware as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            gamedescription = GetGameName(
                b"DOOM Shareware\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
    } else if is_freedoom != 0 {
        if is_freedm != 0 {
            gamedescription = GetGameName(
                b"FreeDM\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
        } else {
            gamedescription = GetGameName(
                b"Freedoom: Phase 2\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
    } else if (if gamemission as ::core::ffi::c_uint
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
    }) == doom2 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        gamedescription = GetGameName(
            b"DOOM 2: Hell on Earth\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    } else if (if gamemission as ::core::ffi::c_uint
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
    }) == pack_plut as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        gamedescription = GetGameName(
            b"DOOM 2: Plutonia Experiment\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    } else if (if gamemission as ::core::ffi::c_uint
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
    }) == pack_tnt as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        gamedescription = GetGameName(
            b"DOOM 2: TNT - Evilution\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
}
#[no_mangle]
pub static mut title: [::core::ffi::c_char; 128] = [0; 128];
unsafe extern "C" fn D_AddFile(mut filename: *mut ::core::ffi::c_char) -> boolean {
    let mut handle: *mut wad_file_t = ::core::ptr::null_mut::<wad_file_t>();
    printf(
        b" adding %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        filename,
    );
    handle = W_AddFile(filename);
    return (handle != NULL_0 as *mut wad_file_t) as ::core::ffi::c_int as boolean;
}
static mut copyright_banners: [*mut ::core::ffi::c_char; 3] = [
    b"===========================================================================\nATTENTION:  This version of DOOM has been modified.  If you would like to\nget a copy of the original game, call 1-800-IDGAMES or see the readme file.\n        You will not receive technical support for modified games.\n                      press enter to continue\n===========================================================================\n\0"
        as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    b"===========================================================================\n                 Commercial product - do not distribute!\n         Please report software piracy to the SPA: 1-800-388-PIR8\n===========================================================================\n\0"
        as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    b"===========================================================================\n                                Shareware!\n===========================================================================\n\0"
        as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
];
#[no_mangle]
pub unsafe extern "C" fn PrintDehackedBanners() {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i
        < (::core::mem::size_of::<[*mut ::core::ffi::c_char; 3]>() as usize)
            .wrapping_div(::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize)
    {
        let mut deh_s: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        deh_s = copyright_banners[i as usize];
        if deh_s != copyright_banners[i as usize] {
            printf(b"%s\0" as *const u8 as *const ::core::ffi::c_char, deh_s);
            if *deh_s.offset(strlen(deh_s).wrapping_sub(1 as size_t) as isize) as ::core::ffi::c_int
                != '\n' as i32
            {
                printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
        }
        i = i.wrapping_add(1);
    }
}
static mut gameversions: [C2RustUnnamed_5521963f; 10] = [
    C2RustUnnamed_5521963f {
        description: b"Doom 1.666\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        cmdline: b"1.666\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        version: exe_doom_1_666,
    },
    C2RustUnnamed_5521963f {
        description: b"Doom 1.7/1.7a\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        cmdline: b"1.7\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        version: exe_doom_1_7,
    },
    C2RustUnnamed_5521963f {
        description: b"Doom 1.8\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        cmdline: b"1.8\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        version: exe_doom_1_8,
    },
    C2RustUnnamed_5521963f {
        description: b"Doom 1.9\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        cmdline: b"1.9\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        version: exe_doom_1_9,
    },
    C2RustUnnamed_5521963f {
        description: b"Hacx\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        cmdline: b"hacx\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        version: exe_hacx,
    },
    C2RustUnnamed_5521963f {
        description: b"Ultimate Doom\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        cmdline: b"ultimate\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        version: exe_ultimate,
    },
    C2RustUnnamed_5521963f {
        description: b"Final Doom\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        cmdline: b"final\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        version: exe_final,
    },
    C2RustUnnamed_5521963f {
        description: b"Final Doom (alt)\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        cmdline: b"final2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        version: exe_final2,
    },
    C2RustUnnamed_5521963f {
        description: b"Chex Quest\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        cmdline: b"chex\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        version: exe_chex,
    },
    C2RustUnnamed_5521963f {
        description: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        cmdline: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
        version: exe_doom_1_2,
    },
];
unsafe extern "C" fn InitGameVersion() {
    let mut p: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    p = M_CheckParmWithArgs(
        b"-gameversion\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    );
    if p != 0 {
        i = 0 as ::core::ffi::c_int;
        while !gameversions[i as usize].description.is_null() {
            if strcmp(
                *myargv.offset((p + 1 as ::core::ffi::c_int) as isize),
                gameversions[i as usize].cmdline,
            ) == 0
            {
                gameversion = gameversions[i as usize].version;
                break;
            } else {
                i += 1;
            }
        }
        if gameversions[i as usize].description.is_null() {
            printf(b"Supported game versions:\n\0" as *const u8 as *const ::core::ffi::c_char);
            i = 0 as ::core::ffi::c_int;
            while !gameversions[i as usize].description.is_null() {
                printf(
                    b"\t%s (%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
                    gameversions[i as usize].cmdline,
                    gameversions[i as usize].description,
                );
                i += 1;
            }
            I_Error(
                b"Unknown game version '%s'\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                *myargv.offset((p + 1 as ::core::ffi::c_int) as isize),
            );
        }
    } else if gamemission as ::core::ffi::c_uint
        == pack_chex as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        gameversion = exe_chex;
    } else if gamemission as ::core::ffi::c_uint
        == pack_hacx as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        gameversion = exe_hacx;
    } else if gamemode as ::core::ffi::c_uint
        == shareware as ::core::ffi::c_int as ::core::ffi::c_uint
        || gamemode as ::core::ffi::c_uint
            == registered as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        gameversion = exe_doom_1_9;
    } else if gamemode as ::core::ffi::c_uint == retail as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        gameversion = exe_ultimate;
    } else if gamemode as ::core::ffi::c_uint
        == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if gamemission as ::core::ffi::c_uint == doom2 as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            gameversion = exe_doom_1_9;
        } else {
            gameversion = exe_final;
        }
    }
    if (gameversion as ::core::ffi::c_uint)
        < exe_ultimate as ::core::ffi::c_int as ::core::ffi::c_uint
        && gamemode as ::core::ffi::c_uint == retail as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        gamemode = registered;
    }
    if (gameversion as ::core::ffi::c_uint) < exe_final as ::core::ffi::c_int as ::core::ffi::c_uint
        && gamemode as ::core::ffi::c_uint
            == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        && (gamemission as ::core::ffi::c_uint
            == pack_tnt as ::core::ffi::c_int as ::core::ffi::c_uint
            || gamemission as ::core::ffi::c_uint
                == pack_plut as ::core::ffi::c_int as ::core::ffi::c_uint)
    {
        gamemission = doom2;
    }
}
#[no_mangle]
pub unsafe extern "C" fn PrintGameVersion() {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while !gameversions[i as usize].description.is_null() {
        if gameversions[i as usize].version as ::core::ffi::c_uint
            == gameversion as ::core::ffi::c_uint
        {
            printf(
                b"Emulating the behavior of the '%s' executable.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                gameversions[i as usize].description,
            );
            break;
        } else {
            i += 1;
        }
    }
}
unsafe extern "C" fn D_Endoom() {
    let mut endoom: *mut byte = ::core::ptr::null_mut::<byte>();
    if show_endoom == 0
        || main_loop_started == 0
        || screensaver_mode != 0
        || M_CheckParm(
            b"-testcontrols\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        ) > 0 as ::core::ffi::c_int
    {
        return;
    }
    endoom = W_CacheLumpName(
        b"ENDOOM\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        PU_STATIC as ::core::ffi::c_int,
    ) as *mut byte;
    I_Endoom(endoom);
    exit(0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn D_DoomMain() {
    let mut p: ::core::ffi::c_int = 0;
    let mut file: [::core::ffi::c_char; 256] = [0; 256];
    let mut demolumpname: [::core::ffi::c_char; 9] = [0; 9];
    I_AtExit(
        Some(D_Endoom as unsafe extern "C" fn() -> ()),
        false_0 as boolean,
    );
    I_PrintBanner(PACKAGE_STRING.as_ptr() as *mut ::core::ffi::c_char);
    printf(
        b"Z_Init: Init zone memory allocation daemon. \n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    Z_Init();
    nomonsters = M_CheckParm(
        b"-nomonsters\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) as boolean;
    respawnparm = M_CheckParm(
        b"-respawn\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) as boolean;
    fastparm = M_CheckParm(
        b"-fast\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) as boolean;
    devparm = M_CheckParm(
        b"-devparm\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) as boolean;
    I_DisplayFPSDots(devparm);
    if M_CheckParm(
        b"-deathmatch\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) != 0
    {
        deathmatch = 1 as ::core::ffi::c_int;
    }
    if M_CheckParm(
        b"-altdeath\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) != 0
    {
        deathmatch = 2 as ::core::ffi::c_int;
    }
    if devparm != 0 {
        printf(D_DEVSTR.as_ptr());
    }
    M_SetConfigDir(::core::ptr::null_mut::<::core::ffi::c_char>());
    p = M_CheckParm(
        b"-turbo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    if p != 0 {
        let mut scale: ::core::ffi::c_int = 200 as ::core::ffi::c_int;
        extern "C" {
            static mut forwardmove: [::core::ffi::c_int; 2];
        }
        extern "C" {
            static mut sidemove: [::core::ffi::c_int; 2];
        }
        if p < myargc - 1 as ::core::ffi::c_int {
            scale = atoi(*myargv.offset((p + 1 as ::core::ffi::c_int) as isize));
        }
        if scale < 10 as ::core::ffi::c_int {
            scale = 10 as ::core::ffi::c_int;
        }
        if scale > 400 as ::core::ffi::c_int {
            scale = 400 as ::core::ffi::c_int;
        }
        printf(
            b"turbo scale: %i%%\n\0" as *const u8 as *const ::core::ffi::c_char,
            scale,
        );
        forwardmove[0 as ::core::ffi::c_int as usize] =
            forwardmove[0 as ::core::ffi::c_int as usize] * scale / 100 as ::core::ffi::c_int;
        forwardmove[1 as ::core::ffi::c_int as usize] =
            forwardmove[1 as ::core::ffi::c_int as usize] * scale / 100 as ::core::ffi::c_int;
        sidemove[0 as ::core::ffi::c_int as usize] =
            sidemove[0 as ::core::ffi::c_int as usize] * scale / 100 as ::core::ffi::c_int;
        sidemove[1 as ::core::ffi::c_int as usize] =
            sidemove[1 as ::core::ffi::c_int as usize] * scale / 100 as ::core::ffi::c_int;
    }
    printf(b"V_Init: allocate screens.\n\0" as *const u8 as *const ::core::ffi::c_char);
    V_Init();
    printf(b"M_LoadDefaults: Load system defaults.\n\0" as *const u8 as *const ::core::ffi::c_char);
    M_SetConfigFilenames(
        b"default.cfg\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"doomgenericdoom.cfg\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    );
    D_BindVariables();
    M_LoadDefaults();
    I_AtExit(
        Some(M_SaveDefaults as unsafe extern "C" fn() -> ()),
        false_0 as boolean,
    );
    iwadfile = D_FindIWAD(
        (1 as ::core::ffi::c_int) << doom as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << doom2 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << pack_tnt as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << pack_plut as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << pack_chex as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << pack_hacx as ::core::ffi::c_int,
        &raw mut gamemission,
    );
    if iwadfile.is_null() {
        I_Error(
            b"Game mode indeterminate.  No IWAD file was found.  Try\nspecifying one with the '-iwad' command line parameter.\n\0"
                as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
    }
    modifiedgame = false_0 as boolean;
    printf(b"W_Init: Init WADfiles.\n\0" as *const u8 as *const ::core::ffi::c_char);
    D_AddFile(iwadfile);
    W_CheckCorrectIWAD(doom);
    D_IdentifyVersion();
    InitGameVersion();
    if W_CheckNumForName(
        b"dmenupic\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) >= 0 as ::core::ffi::c_int
    {
        printf(
            b"BFG Edition: Using workarounds as needed.\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        bfgedition = true_0 as boolean;
    }
    modifiedgame = W_ParseCommandLine();
    p = M_CheckParmWithArgs(
        b"-playdemo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    );
    if p == 0 {
        p = M_CheckParmWithArgs(
            b"-timedemo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            1 as ::core::ffi::c_int,
        );
    }
    if p != 0 {
        if M_StringEndsWith(
            *myargv.offset((p + 1 as ::core::ffi::c_int) as isize),
            b".lmp\0" as *const u8 as *const ::core::ffi::c_char,
        ) != 0
        {
            M_StringCopy(
                &raw mut file as *mut ::core::ffi::c_char,
                *myargv.offset((p + 1 as ::core::ffi::c_int) as isize),
                ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
            );
        } else {
            snprintf(
                &raw mut file as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
                b"%s.lmp\0" as *const u8 as *const ::core::ffi::c_char,
                *myargv.offset((p + 1 as ::core::ffi::c_int) as isize),
            );
        }
        if D_AddFile(&raw mut file as *mut ::core::ffi::c_char) != 0 {
            M_StringCopy(
                &raw mut demolumpname as *mut ::core::ffi::c_char,
                &raw mut (*lumpinfo
                    .offset(numlumps.wrapping_sub(1 as ::core::ffi::c_uint) as isize))
                .name as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
            );
        } else {
            M_StringCopy(
                &raw mut demolumpname as *mut ::core::ffi::c_char,
                *myargv.offset((p + 1 as ::core::ffi::c_int) as isize),
                ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
            );
        }
        printf(
            b"Playing demo %s.\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut file as *mut ::core::ffi::c_char,
        );
    }
    I_AtExit(
        ::core::mem::transmute::<Option<unsafe extern "C" fn() -> boolean>, atexit_func_t>(Some(
            G_CheckDemoStatus as unsafe extern "C" fn() -> boolean,
        )),
        true_0 as boolean,
    );
    W_GenerateHashTable();
    D_SetGameDescription();
    savegamedir = M_GetSaveGameDir(D_SaveGameIWADName(gamemission));
    if modifiedgame != 0 {
        let mut name: [[::core::ffi::c_char; 8]; 23] = [
            ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"e2m1\0\0\0\0"),
            ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"e2m2\0\0\0\0"),
            ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"e2m3\0\0\0\0"),
            ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"e2m4\0\0\0\0"),
            ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"e2m5\0\0\0\0"),
            ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"e2m6\0\0\0\0"),
            ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"e2m7\0\0\0\0"),
            ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"e2m8\0\0\0\0"),
            ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"e2m9\0\0\0\0"),
            ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"e3m1\0\0\0\0"),
            ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"e3m3\0\0\0\0"),
            ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"e3m3\0\0\0\0"),
            ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"e3m4\0\0\0\0"),
            ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"e3m5\0\0\0\0"),
            ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"e3m6\0\0\0\0"),
            ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"e3m7\0\0\0\0"),
            ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"e3m8\0\0\0\0"),
            ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"e3m9\0\0\0\0"),
            ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"dphoof\0\0"),
            ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"bfgga0\0\0"),
            ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"heada1\0\0"),
            ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"cybra1\0\0"),
            ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"spida1d1"),
        ];
        let mut i: ::core::ffi::c_int = 0;
        if gamemode as ::core::ffi::c_uint == shareware as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            I_Error(
                b"\nYou cannot -file with the shareware version. Register!\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
        }
        if gamemode as ::core::ffi::c_uint
            == registered as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            i = 0 as ::core::ffi::c_int;
            while i < 23 as ::core::ffi::c_int {
                if W_CheckNumForName(
                    &raw mut *(&raw mut name as *mut [::core::ffi::c_char; 8]).offset(i as isize)
                        as *mut ::core::ffi::c_char,
                ) < 0 as ::core::ffi::c_int
                {
                    I_Error(
                        b"\nThis is not the registered version.\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                    );
                }
                i += 1;
            }
        }
    }
    if W_CheckNumForName(
        b"SS_START\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) >= 0 as ::core::ffi::c_int
        || W_CheckNumForName(
            b"FF_END\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        ) >= 0 as ::core::ffi::c_int
    {
        I_PrintDivider();
        printf(
            b" WARNING: The loaded WAD file contains modified sprites or\n floor textures.  You may want to use the '-merge' command\n line option instead of '-file'.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    I_PrintStartupBanner(gamedescription);
    PrintDehackedBanners();
    if W_CheckNumForName(
        b"FREEDOOM\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) >= 0 as ::core::ffi::c_int
        && W_CheckNumForName(
            b"FREEDM\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        ) < 0 as ::core::ffi::c_int
    {
        printf(
            b" WARNING: You are playing using one of the Freedoom IWAD\n files, which might not work in this port. See this page\n for more information on how to play using Freedoom:\n   http://www.chocolate-doom.org/wiki/index.php/Freedoom\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        I_PrintDivider();
    }
    printf(b"I_Init: Setting up machine state.\n\0" as *const u8 as *const ::core::ffi::c_char);
    I_CheckIsScreensaver();
    I_InitTimer();
    I_InitJoystick();
    I_InitSound(true_0 as boolean);
    I_InitMusic();
    D_ConnectNetGame();
    startskill = sk_medium;
    startepisode = 1 as ::core::ffi::c_int;
    startmap = 1 as ::core::ffi::c_int;
    autostart = false_0 as boolean;
    p = M_CheckParmWithArgs(
        b"-skill\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    );
    if p != 0 {
        startskill = (*(*myargv.offset((p + 1 as ::core::ffi::c_int) as isize))
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            - '1' as i32) as skill_t;
        autostart = true_0 as boolean;
    }
    p = M_CheckParmWithArgs(
        b"-episode\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    );
    if p != 0 {
        startepisode = *(*myargv.offset((p + 1 as ::core::ffi::c_int) as isize))
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            - '0' as i32;
        startmap = 1 as ::core::ffi::c_int;
        autostart = true_0 as boolean;
    }
    timelimit = 0 as ::core::ffi::c_int;
    p = M_CheckParmWithArgs(
        b"-timer\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    );
    if p != 0 {
        timelimit = atoi(*myargv.offset((p + 1 as ::core::ffi::c_int) as isize));
    }
    p = M_CheckParm(
        b"-avg\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    if p != 0 {
        timelimit = 20 as ::core::ffi::c_int;
    }
    p = M_CheckParmWithArgs(
        b"-warp\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    );
    if p != 0 {
        if gamemode as ::core::ffi::c_uint
            == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            startmap = atoi(*myargv.offset((p + 1 as ::core::ffi::c_int) as isize));
        } else {
            startepisode = *(*myargv.offset((p + 1 as ::core::ffi::c_int) as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                - '0' as i32;
            if (p + 2 as ::core::ffi::c_int) < myargc {
                startmap = *(*myargv.offset((p + 2 as ::core::ffi::c_int) as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    - '0' as i32;
            } else {
                startmap = 1 as ::core::ffi::c_int;
            }
        }
        autostart = true_0 as boolean;
    }
    p = M_CheckParm(
        b"-testcontrols\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    if p > 0 as ::core::ffi::c_int {
        startepisode = 1 as ::core::ffi::c_int;
        startmap = 1 as ::core::ffi::c_int;
        autostart = true_0 as boolean;
        testcontrols = true_0 as boolean;
    }
    p = M_CheckParmWithArgs(
        b"-loadgame\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    );
    if p != 0 {
        startloadgame = atoi(*myargv.offset((p + 1 as ::core::ffi::c_int) as isize));
    } else {
        startloadgame = -(1 as ::core::ffi::c_int);
    }
    printf(b"M_Init: Init miscellaneous info.\n\0" as *const u8 as *const ::core::ffi::c_char);
    M_Init();
    printf(b"R_Init: Init DOOM refresh daemon - \0" as *const u8 as *const ::core::ffi::c_char);
    R_Init();
    printf(b"\nP_Init: Init Playloop state.\n\0" as *const u8 as *const ::core::ffi::c_char);
    P_Init();
    printf(b"S_Init: Setting up sound.\n\0" as *const u8 as *const ::core::ffi::c_char);
    S_Init(
        sfxVolume * 8 as ::core::ffi::c_int,
        musicVolume * 8 as ::core::ffi::c_int,
    );
    printf(
        b"D_CheckNetGame: Checking network game status.\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    D_CheckNetGame();
    PrintGameVersion();
    printf(b"HU_Init: Setting up heads up display.\n\0" as *const u8 as *const ::core::ffi::c_char);
    HU_Init();
    printf(b"ST_Init: Init status bar.\n\0" as *const u8 as *const ::core::ffi::c_char);
    ST_Init();
    if gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        && W_CheckNumForName(
            b"map01\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        ) < 0 as ::core::ffi::c_int
    {
        storedemo = true_0 as boolean;
    }
    if M_CheckParmWithArgs(
        b"-statdump\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    ) != 0
    {
        I_AtExit(
            Some(StatDump as unsafe extern "C" fn() -> ()),
            true_0 as boolean,
        );
        printf(b"External statistics registered.\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
    p = M_CheckParmWithArgs(
        b"-record\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    );
    if p != 0 {
        G_RecordDemo(*myargv.offset((p + 1 as ::core::ffi::c_int) as isize));
        autostart = true_0 as boolean;
    }
    p = M_CheckParmWithArgs(
        b"-playdemo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    );
    if p != 0 {
        singledemo = true_0 as boolean;
        G_DeferedPlayDemo(&raw mut demolumpname as *mut ::core::ffi::c_char);
        D_DoomLoop();
        return;
    }
    p = M_CheckParmWithArgs(
        b"-timedemo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    );
    if p != 0 {
        G_TimeDemo(&raw mut demolumpname as *mut ::core::ffi::c_char);
        D_DoomLoop();
        return;
    }
    if startloadgame >= 0 as ::core::ffi::c_int {
        M_StringCopy(
            &raw mut file as *mut ::core::ffi::c_char,
            P_SaveGameFile(startloadgame),
            ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
        );
        G_LoadGame(&raw mut file as *mut ::core::ffi::c_char);
    }
    if gameaction as ::core::ffi::c_uint != ga_loadgame as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if autostart != 0 || netgame != 0 {
            G_InitNew(startskill, startepisode, startmap);
        } else {
            D_StartTitle();
        }
    }
    D_DoomLoop();
}
