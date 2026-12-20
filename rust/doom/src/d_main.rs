use crate::types::*;
use crate::src::am_map::{AM_Drawer};
use crate::src::d_event::{D_PopEvent};
use crate::src::d_iwad::{D_FindIWAD, D_SaveGameIWADName};
use crate::src::d_loop::{D_StartGameLoop, NetUpdate, TryRunTics};
use crate::src::d_net::{D_CheckNetGame, D_ConnectNetGame};
use crate::src::f_finale::{F_Drawer};
use crate::src::f_wipe::{wipe_EndScreen, wipe_ScreenWipe, wipe_StartScreen};
use crate::src::g_game::{G_BeginRecording, G_CheckDemoStatus, G_DeferedPlayDemo, G_InitNew, G_LoadGame, G_RecordDemo, G_Responder, G_TimeDemo, G_VanillaVersionCode};
use crate::src::hu_stuff::{HU_Drawer, HU_Erase, HU_Init};
use crate::src::i_endoom::{I_Endoom};
use crate::src::i_joystick::{I_BindJoystickVariables, I_InitJoystick};
use crate::src::i_sound::{I_BindSoundVariables, I_InitMusic, I_InitSound};
use crate::src::i_system::{I_AtExit, I_Error, I_PrintBanner, I_PrintDivider, I_PrintStartupBanner};
use crate::src::i_timer::{I_GetTime, I_InitTimer, I_Sleep};
use crate::src::i_video::{I_BindVideoVariables, I_CheckIsScreensaver, I_DisplayFPSDots, I_EnableLoadingDisk, I_FinishUpdate, I_GraphicsCheckCommandLine, I_InitGraphics, I_SetGrabMouseCallback, I_SetPalette, I_SetWindowTitle, I_StartFrame, I_UpdateNoBlit};
use crate::src::m_argv::{M_CheckParm, M_CheckParmWithArgs};
use crate::src::m_config::{M_BindVariable, M_GetSaveGameDir, M_LoadDefaults, M_SaveDefaults, M_SetConfigDir, M_SetConfigFilenames};
use crate::src::m_controls::{M_ApplyPlatformDefaults, M_BindBaseControls, M_BindChatControls, M_BindMapControls, M_BindMenuControls, M_BindWeaponControls};
use crate::src::m_menu::{M_Drawer, M_Init, M_Responder};
use crate::src::m_misc::{M_StringCopy, M_StringEndsWith, M_snprintf};
use crate::src::p_saveg::{P_SaveGameFile};
use crate::src::p_setup::{P_Init};
use crate::src::r_draw::{R_DrawViewBorder, R_FillBackScreen};
use crate::src::r_main::{R_ExecuteSetViewSize, R_Init, R_RenderPlayerView};
use crate::src::s_sound::{S_Init, S_StartMusic, S_UpdateSounds};
use crate::src::st_stuff::{ST_Drawer, ST_Init};
use crate::src::statdump::{StatDump};
use crate::src::v_video::{V_DrawMouseSpeedBox, V_DrawPatch, V_DrawPatchDirect, V_Init, V_RestoreBuffer};
use crate::src::w_main::{W_ParseCommandLine};
use crate::src::w_wad::{W_AddFile, W_CacheLumpName, W_CheckCorrectIWAD, W_CheckNumForName, W_GenerateHashTable, numlumps};
use crate::src::wi_stuff::{WI_Drawer};
use crate::src::z_zone::{Z_Init, Z_Malloc};
use crate::src::game::{GameState};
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
pub unsafe extern "C" fn D_ProcessEvents(g: &mut GameState) {
    let mut ev: *mut event_t = ::core::ptr::null_mut::<event_t>();
    if g.d_main.storedemo != 0 {
        return;
    }
    loop {
        ev = D_PopEvent(g);
        if ev.is_null() {
            break;
        }
        if M_Responder(g, ev) != 0 {
            continue;
        }
        G_Responder(g, ev);
    }
}
#[no_mangle]
pub unsafe extern "C" fn D_Display(g: &mut GameState) {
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
    if g.g_game.nodrawers != 0 {
        return;
    }
    redrawsbar = false_0 as boolean;
    if g.r_main.setsizeneeded != 0 {
        R_ExecuteSetViewSize(g);
        oldgamestate = 4294967295 as gamestate_t;
        borderdrawcount = 3 as ::core::ffi::c_int;
    }
    if g.g_game.gamestate as ::core::ffi::c_uint != g.d_main.wipegamestate as ::core::ffi::c_uint {
        wipe = true_0 as boolean;
        wipe_StartScreen(g, 
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            SCREENWIDTH,
            SCREENHEIGHT,
        );
    } else {
        wipe = false_0 as boolean;
    }
    if g.g_game.gamestate as ::core::ffi::c_uint == GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint
        && g.d_loop.gametic != 0
    {
        HU_Erase(g);
    }
    match g.g_game.gamestate as ::core::ffi::c_uint {
        0 => {
            if !(g.d_loop.gametic == 0) {
                if g.am_map.automapactive != 0 {
                    AM_Drawer(g);
                }
                if wipe != 0 || g.r_draw.viewheight != 200 as ::core::ffi::c_int && fullscreen != 0 {
                    redrawsbar = true_0 as boolean;
                }
                if inhelpscreensstate != 0 && g.m_menu.inhelpscreens == 0 {
                    redrawsbar = true_0 as boolean;
                }
                ST_Drawer(g.alias(), 
                    (g.r_draw.viewheight == 200 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean,
                    redrawsbar,
                );
                fullscreen =
                    (g.r_draw.viewheight == 200 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean;
            }
        }
        1 => {
            WI_Drawer(g);
        }
        2 => {
            F_Drawer(g);
        }
        3 => {
            D_PageDrawer(g);
        }
        _ => {}
    }
    I_UpdateNoBlit();
    if g.g_game.gamestate as ::core::ffi::c_uint == GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint
        && g.am_map.automapactive == 0
        && g.d_loop.gametic != 0
    {
        R_RenderPlayerView(g.alias(), 
            (&raw mut g.g_game.players as *mut player_t).offset(g.g_game.displayplayer as isize) as *mut player_t,
        );
    }
    if g.g_game.gamestate as ::core::ffi::c_uint == GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint
        && g.d_loop.gametic != 0
    {
        HU_Drawer(g);
    }
    if g.g_game.gamestate as ::core::ffi::c_uint != oldgamestate as ::core::ffi::c_uint
        && g.g_game.gamestate as ::core::ffi::c_uint != GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        I_SetPalette(g.alias(), W_CacheLumpName(g, 
            b"PLAYPAL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            PU_CACHE as ::core::ffi::c_int,
        ) as *mut byte);
    }
    if g.g_game.gamestate as ::core::ffi::c_uint == GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint
        && oldgamestate as ::core::ffi::c_uint
            != GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        viewactivestate = false_0 as boolean;
        R_FillBackScreen(g);
    }
    if g.g_game.gamestate as ::core::ffi::c_uint == GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint
        && g.am_map.automapactive == 0
        && g.r_draw.scaledviewwidth != 320 as ::core::ffi::c_int
    {
        if g.m_menu.menuactive != 0 || menuactivestate != 0 || viewactivestate == 0 {
            borderdrawcount = 3 as ::core::ffi::c_int;
        }
        if borderdrawcount != 0 {
            R_DrawViewBorder(g);
            borderdrawcount -= 1;
        }
    }
    if g.g_game.testcontrols != 0 {
        V_DrawMouseSpeedBox(g.alias(), g.g_game.testcontrols_mousespeed);
    }
    menuactivestate = g.m_menu.menuactive;
    viewactivestate = g.g_game.viewactive;
    inhelpscreensstate = g.m_menu.inhelpscreens;
    g.d_main.wipegamestate = g.g_game.gamestate;
    oldgamestate = g.d_main.wipegamestate;
    if g.g_game.paused != 0 {
        if g.am_map.automapactive != 0 {
            y = 4 as ::core::ffi::c_int;
        } else {
            y = g.r_draw.viewwindowy + 4 as ::core::ffi::c_int;
        }
        V_DrawPatchDirect(g.alias(), 
            g.r_draw.viewwindowx + (g.r_draw.scaledviewwidth - 68 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int,
            y,
            W_CacheLumpName(g, 
                b"M_PAUSE\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                PU_CACHE as ::core::ffi::c_int,
            ) as *mut patch_t,
        );
    }
    M_Drawer(g);
    NetUpdate(g);
    if wipe == 0 {
        I_FinishUpdate(g);
        return;
    }
    wipe_EndScreen(g, 
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        SCREENWIDTH,
        SCREENHEIGHT,
    );
    wipestart = I_GetTime(g) - 1 as ::core::ffi::c_int;
    loop {
        loop {
            nowtime = I_GetTime(g);
            tics = nowtime - wipestart;
            I_Sleep(g, 1 as ::core::ffi::c_int);
            if !(tics <= 0 as ::core::ffi::c_int) {
                break;
            }
        }
        wipestart = nowtime;
        done = wipe_ScreenWipe(g, 
            wipe_Melt as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            SCREENWIDTH,
            SCREENHEIGHT,
            tics,
        ) as boolean;
        I_UpdateNoBlit();
        M_Drawer(g);
        I_FinishUpdate(g);
        if !(done == 0) {
            break;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn D_BindVariables(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    M_ApplyPlatformDefaults();
    I_BindVideoVariables();
    I_BindJoystickVariables(g);
    I_BindSoundVariables(g);
    M_BindBaseControls(g);
    M_BindWeaponControls(g);
    M_BindMapControls(g);
    M_BindMenuControls(g);
    M_BindChatControls(g, MAXPLAYERS as ::core::ffi::c_uint);
    g.m_controls.key_multi_msgplayer[0 as ::core::ffi::c_int as usize] = HUSTR_KEYGREEN;
    g.m_controls.key_multi_msgplayer[1 as ::core::ffi::c_int as usize] = HUSTR_KEYINDIGO;
    g.m_controls.key_multi_msgplayer[2 as ::core::ffi::c_int as usize] = HUSTR_KEYBROWN;
    g.m_controls.key_multi_msgplayer[3 as ::core::ffi::c_int as usize] = HUSTR_KEYRED;
    M_BindVariable(g.alias(), 
        b"mouse_sensitivity\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut g.m_menu.mouseSensitivity as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"sfx_volume\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.s_sound.sfxVolume as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"music_volume\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.s_sound.musicVolume as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"show_messages\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_menu.showMessages as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"screenblocks\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_menu.screenblocks as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"detaillevel\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.m_menu.detailLevel as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"snd_channels\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.s_sound.snd_channels as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"vanilla_savegame_limit\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut g.g_game.vanilla_savegame_limit as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"vanilla_demo_limit\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut g.g_game.vanilla_demo_limit as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"show_endoom\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.d_main.show_endoom as *mut ::core::ffi::c_void,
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
        M_BindVariable(g.alias(), 
            &raw mut buf as *mut ::core::ffi::c_char,
            (&raw mut g.hu_stuff.chat_macros as *mut *mut ::core::ffi::c_char).offset(i as isize)
                as *mut *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        );
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn D_GrabMouseCallback(g: &mut GameState) -> boolean {
    if g.dummy.drone != 0 {
        return false_0 as boolean;
    }
    if g.m_menu.menuactive != 0 || g.g_game.paused != 0 {
        return false_0 as boolean;
    }
    return (g.g_game.gamestate as ::core::ffi::c_uint
        == GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint
        && g.g_game.demoplayback == 0
        && g.d_main.advancedemo == 0) as ::core::ffi::c_int as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn doomgeneric_Tick(g: &mut GameState) {
    I_StartFrame();
    TryRunTics(g);
    S_UpdateSounds(g.alias(), g.g_game.players[g.g_game.consoleplayer as usize].mo);
    if g.i_video.screenvisible != 0 {
        D_Display(g);
    }
}
#[no_mangle]
pub unsafe extern "C" fn D_DoomLoop(g: &mut GameState) {
    if g.d_main.bfgedition != 0
        && (g.g_game.demorecording != 0
            || g.g_game.gameaction as ::core::ffi::c_uint
                == ga_playdemo as ::core::ffi::c_int as ::core::ffi::c_uint
            || g.g_game.netgame != 0)
    {
        printf(
            b" WARNING: You are playing using one of the Doom Classic\n IWAD files shipped with the Doom 3: BFG Edition. These are\n known to be incompatible with the regular IWAD files and\n may cause demos and network games to get out of sync.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if g.g_game.demorecording != 0 {
        G_BeginRecording(g);
    }
    g.d_main.main_loop_started = true_0 as boolean;
    TryRunTics(g);
    I_SetWindowTitle(g.doomstat.gamedescription);
    I_GraphicsCheckCommandLine();
    I_SetGrabMouseCallback(Some(
        D_GrabMouseCallback as unsafe extern "C" fn(&mut GameState) -> boolean,
    ));
    I_InitGraphics(g);
    I_EnableLoadingDisk();
    V_RestoreBuffer(g);
    R_ExecuteSetViewSize(g);
    D_StartGameLoop(g);
    if g.g_game.testcontrols != 0 {
        g.d_main.wipegamestate = g.g_game.gamestate;
    }
    doomgeneric_Tick(g);
}
#[no_mangle]
pub unsafe extern "C" fn D_PageTicker(g: &mut GameState) {
    g.d_main.pagetic -= 1;
    if g.d_main.pagetic < 0 as ::core::ffi::c_int {
        D_AdvanceDemo(g);
    }
}
#[no_mangle]
pub unsafe extern "C" fn D_PageDrawer(g: &mut GameState) {
    V_DrawPatch(g.alias(), 
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        W_CacheLumpName(g.alias(), g.d_main.pagename, PU_CACHE as ::core::ffi::c_int) as *mut patch_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn D_AdvanceDemo(g: &mut GameState) {
    g.d_main.advancedemo = true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn D_DoAdvanceDemo(g: &mut GameState) {
    g.g_game.players[g.g_game.consoleplayer as usize].playerstate = PST_LIVE;
    g.d_main.advancedemo = false_0 as boolean;
    g.g_game.usergame = false_0 as boolean;
    g.g_game.paused = false_0 as boolean;
    g.g_game.gameaction = ga_nothing;
    if g.doomstat.gameversion as ::core::ffi::c_uint
        == exe_ultimate as ::core::ffi::c_int as ::core::ffi::c_uint
        || g.doomstat.gameversion as ::core::ffi::c_uint
            == exe_final as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        g.d_main.demosequence = (g.d_main.demosequence + 1 as ::core::ffi::c_int) % 7 as ::core::ffi::c_int;
    } else {
        g.d_main.demosequence = (g.d_main.demosequence + 1 as ::core::ffi::c_int) % 6 as ::core::ffi::c_int;
    }
    match g.d_main.demosequence {
        0 => {
            if g.doomstat.gamemode as ::core::ffi::c_uint
                == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                g.d_main.pagetic = TICRATE * 11 as ::core::ffi::c_int;
            } else {
                g.d_main.pagetic = 170 as ::core::ffi::c_int;
            }
            g.g_game.gamestate = GS_DEMOSCREEN;
            g.d_main.pagename = b"TITLEPIC\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            if g.doomstat.gamemode as ::core::ffi::c_uint
                == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                S_StartMusic(g, mus_dm2ttl as ::core::ffi::c_int);
            } else {
                S_StartMusic(g, mus_intro as ::core::ffi::c_int);
            }
        }
        1 => {
            G_DeferedPlayDemo(g, 
                b"demo1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
        }
        2 => {
            g.d_main.pagetic = 200 as ::core::ffi::c_int;
            g.g_game.gamestate = GS_DEMOSCREEN;
            g.d_main.pagename =
                b"CREDIT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
        3 => {
            G_DeferedPlayDemo(g, 
                b"demo2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
        }
        4 => {
            g.g_game.gamestate = GS_DEMOSCREEN;
            if g.doomstat.gamemode as ::core::ffi::c_uint
                == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                g.d_main.pagetic = TICRATE * 11 as ::core::ffi::c_int;
                g.d_main.pagename = b"TITLEPIC\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                S_StartMusic(g, mus_dm2ttl as ::core::ffi::c_int);
            } else {
                g.d_main.pagetic = 200 as ::core::ffi::c_int;
                if g.doomstat.gamemode as ::core::ffi::c_uint
                    == retail as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    g.d_main.pagename = b"CREDIT\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                } else {
                    g.d_main.pagename = b"HELP2\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                }
            }
        }
        5 => {
            G_DeferedPlayDemo(g, 
                b"demo3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
        }
        6 => {
            G_DeferedPlayDemo(g, 
                b"demo4\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
        }
        _ => {}
    }
    if g.d_main.bfgedition != 0
        && strcasecmp(
            g.d_main.pagename,
            b"TITLEPIC\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
        && W_CheckNumForName(g, 
            b"titlepic\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        ) < 0 as ::core::ffi::c_int
    {
        g.d_main.pagename =
            b"INTERPIC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    }
}
#[no_mangle]
pub unsafe extern "C" fn D_StartTitle(g: &mut GameState) {
    g.g_game.gameaction = ga_nothing;
    g.d_main.demosequence = -(1 as ::core::ffi::c_int);
    D_AdvanceDemo(g);
}
unsafe extern "C" fn GetGameName(g: &mut GameState, 
    mut gamename: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut i: size_t = 0;
    let mut deh_sub: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    i = 0 as size_t;
    while i
        < (::core::mem::size_of::<[*mut ::core::ffi::c_char; 7]>() as usize)
            .wrapping_div(::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize)
    {
        deh_sub = g.d_main.banners[i as usize];
        if deh_sub != g.d_main.banners[i as usize] {
            let mut gamename_size: size_t = 0;
            let mut version: ::core::ffi::c_int = 0;
            gamename_size = strlen(deh_sub).wrapping_add(10 as size_t);
            gamename = Z_Malloc(g, 
                gamename_size as ::core::ffi::c_int,
                PU_STATIC as ::core::ffi::c_int,
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
            ) as *mut ::core::ffi::c_char;
            version = G_VanillaVersionCode(g);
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
unsafe extern "C" fn SetMissionForPackName(g: &mut GameState, mut pack_name: *mut ::core::ffi::c_char) {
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
            g.doomstat.gamemission = packs[i as usize].mission as GameMission_t;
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
    I_Error(g, 
        b"Unknown mission pack name: %s\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        pack_name,
    );
}
#[no_mangle]
pub unsafe extern "C" fn D_IdentifyVersion(g: &mut GameState) {
    if g.doomstat.gamemission as ::core::ffi::c_uint == none as ::core::ffi::c_int as ::core::ffi::c_uint {
        let mut i: ::core::ffi::c_uint = 0;
        i = 0 as ::core::ffi::c_uint;
        while i < numlumps {
            if strncasecmp(
                &raw mut (*g.w_wad.lumpinfo.offset(i as isize)).name as *mut ::core::ffi::c_char,
                b"MAP01\0" as *const u8 as *const ::core::ffi::c_char,
                8 as size_t,
            ) == 0
            {
                g.doomstat.gamemission = doom2;
                break;
            } else if strncasecmp(
                &raw mut (*g.w_wad.lumpinfo.offset(i as isize)).name as *mut ::core::ffi::c_char,
                b"E1M1\0" as *const u8 as *const ::core::ffi::c_char,
                8 as size_t,
            ) == 0
            {
                g.doomstat.gamemission = doom;
                break;
            } else {
                i = i.wrapping_add(1);
            }
        }
        if g.doomstat.gamemission as ::core::ffi::c_uint == none as ::core::ffi::c_int as ::core::ffi::c_uint {
            I_Error(g, 
                b"Unknown or invalid IWAD file.\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
    }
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
        if W_CheckNumForName(g, 
            b"E4M1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        ) > 0 as ::core::ffi::c_int
        {
            g.doomstat.gamemode = retail;
        } else if W_CheckNumForName(g, 
            b"E3M1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        ) > 0 as ::core::ffi::c_int
        {
            g.doomstat.gamemode = registered;
        } else {
            g.doomstat.gamemode = shareware;
        }
    } else {
        let mut p: ::core::ffi::c_int = 0;
        g.doomstat.gamemode = commercial;
        p = M_CheckParmWithArgs(g, 
            b"-pack\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            1 as ::core::ffi::c_int,
        );
        if p > 0 as ::core::ffi::c_int {
            SetMissionForPackName(g.alias(), *g.m_argv.myargv.offset((p + 1 as ::core::ffi::c_int) as isize));
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn D_SetGameDescription(g: &mut GameState) {
    let mut is_freedoom: boolean = (W_CheckNumForName(g, 
        b"FREEDOOM\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) >= 0 as ::core::ffi::c_int) as ::core::ffi::c_int
        as boolean;
    let mut is_freedm: boolean = (W_CheckNumForName(g, 
        b"FREEDM\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) >= 0 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean;
    g.doomstat.gamedescription =
        b"Unknown\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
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
        if is_freedoom != 0 {
            g.doomstat.gamedescription = GetGameName(g, 
                b"Freedoom: Phase 1\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        } else if g.doomstat.gamemode as ::core::ffi::c_uint
            == retail as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            g.doomstat.gamedescription = GetGameName(g, 
                b"The Ultimate DOOM\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        } else if g.doomstat.gamemode as ::core::ffi::c_uint
            == registered as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            g.doomstat.gamedescription = GetGameName(g, 
                b"DOOM Registered\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        } else if g.doomstat.gamemode as ::core::ffi::c_uint
            == shareware as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            g.doomstat.gamedescription = GetGameName(g, 
                b"DOOM Shareware\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
    } else if is_freedoom != 0 {
        if is_freedm != 0 {
            g.doomstat.gamedescription = GetGameName(g, 
                b"FreeDM\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
        } else {
            g.doomstat.gamedescription = GetGameName(g, 
                b"Freedoom: Phase 2\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
    } else if (if g.doomstat.gamemission as ::core::ffi::c_uint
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
    }) == doom2 as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        g.doomstat.gamedescription = GetGameName(g, 
            b"DOOM 2: Hell on Earth\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    } else if (if g.doomstat.gamemission as ::core::ffi::c_uint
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
    }) == pack_plut as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        g.doomstat.gamedescription = GetGameName(g, 
            b"DOOM 2: Plutonia Experiment\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    } else if (if g.doomstat.gamemission as ::core::ffi::c_uint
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
    }) == pack_tnt as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        g.doomstat.gamedescription = GetGameName(g, 
            b"DOOM 2: TNT - Evilution\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
}
unsafe extern "C" fn D_AddFile(g: &mut GameState, mut filename: *mut ::core::ffi::c_char) -> boolean {
    let mut handle: *mut wad_file_t = ::core::ptr::null_mut::<wad_file_t>();
    printf(
        b" adding %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        filename,
    );
    handle = W_AddFile(g, filename);
    return (handle != NULL_0 as *mut wad_file_t) as ::core::ffi::c_int as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn PrintDehackedBanners(g: &mut GameState) {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i
        < (::core::mem::size_of::<[*mut ::core::ffi::c_char; 3]>() as usize)
            .wrapping_div(::core::mem::size_of::<*mut ::core::ffi::c_char>() as usize)
    {
        let mut deh_s: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        deh_s = g.d_main.copyright_banners[i as usize];
        if deh_s != g.d_main.copyright_banners[i as usize] {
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
unsafe extern "C" fn InitGameVersion(g: &mut GameState) {
    let mut p: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    p = M_CheckParmWithArgs(g, 
        b"-gameversion\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    );
    if p != 0 {
        i = 0 as ::core::ffi::c_int;
        while !g.d_main.gameversions[i as usize].description.is_null() {
            if strcmp(
                *g.m_argv.myargv.offset((p + 1 as ::core::ffi::c_int) as isize),
                g.d_main.gameversions[i as usize].cmdline,
            ) == 0
            {
                g.doomstat.gameversion = g.d_main.gameversions[i as usize].version;
                break;
            } else {
                i += 1;
            }
        }
        if g.d_main.gameversions[i as usize].description.is_null() {
            printf(b"Supported game versions:\n\0" as *const u8 as *const ::core::ffi::c_char);
            i = 0 as ::core::ffi::c_int;
            while !g.d_main.gameversions[i as usize].description.is_null() {
                printf(
                    b"\t%s (%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
                    g.d_main.gameversions[i as usize].cmdline,
                    g.d_main.gameversions[i as usize].description,
                );
                i += 1;
            }
            I_Error(g.alias(), 
                b"Unknown game version '%s'\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                *g.m_argv.myargv.offset((p + 1 as ::core::ffi::c_int) as isize),
            );
        }
    } else if g.doomstat.gamemission as ::core::ffi::c_uint
        == pack_chex as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        g.doomstat.gameversion = exe_chex;
    } else if g.doomstat.gamemission as ::core::ffi::c_uint
        == pack_hacx as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        g.doomstat.gameversion = exe_hacx;
    } else if g.doomstat.gamemode as ::core::ffi::c_uint
        == shareware as ::core::ffi::c_int as ::core::ffi::c_uint
        || g.doomstat.gamemode as ::core::ffi::c_uint
            == registered as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        g.doomstat.gameversion = exe_doom_1_9;
    } else if g.doomstat.gamemode as ::core::ffi::c_uint == retail as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        g.doomstat.gameversion = exe_ultimate;
    } else if g.doomstat.gamemode as ::core::ffi::c_uint
        == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if g.doomstat.gamemission as ::core::ffi::c_uint == doom2 as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            g.doomstat.gameversion = exe_doom_1_9;
        } else {
            g.doomstat.gameversion = exe_final;
        }
    }
    if (g.doomstat.gameversion as ::core::ffi::c_uint)
        < exe_ultimate as ::core::ffi::c_int as ::core::ffi::c_uint
        && g.doomstat.gamemode as ::core::ffi::c_uint == retail as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        g.doomstat.gamemode = registered;
    }
    if (g.doomstat.gameversion as ::core::ffi::c_uint) < exe_final as ::core::ffi::c_int as ::core::ffi::c_uint
        && g.doomstat.gamemode as ::core::ffi::c_uint
            == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        && (g.doomstat.gamemission as ::core::ffi::c_uint
            == pack_tnt as ::core::ffi::c_int as ::core::ffi::c_uint
            || g.doomstat.gamemission as ::core::ffi::c_uint
                == pack_plut as ::core::ffi::c_int as ::core::ffi::c_uint)
    {
        g.doomstat.gamemission = doom2;
    }
}
#[no_mangle]
pub unsafe extern "C" fn PrintGameVersion(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while !g.d_main.gameversions[i as usize].description.is_null() {
        if g.d_main.gameversions[i as usize].version as ::core::ffi::c_uint
            == g.doomstat.gameversion as ::core::ffi::c_uint
        {
            printf(
                b"Emulating the behavior of the '%s' executable.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                g.d_main.gameversions[i as usize].description,
            );
            break;
        } else {
            i += 1;
        }
    }
}
unsafe extern "C" fn D_Endoom(g: &mut GameState) {
    let mut endoom: *mut byte = ::core::ptr::null_mut::<byte>();
    if g.d_main.show_endoom == 0
        || g.d_main.main_loop_started == 0
        || g.i_video.screensaver_mode != 0
        || M_CheckParm(g, 
            b"-testcontrols\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        ) > 0 as ::core::ffi::c_int
    {
        return;
    }
    endoom = W_CacheLumpName(g, 
        b"ENDOOM\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        PU_STATIC as ::core::ffi::c_int,
    ) as *mut byte;
    I_Endoom(endoom);
    exit(0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn D_DoomMain(g: &mut GameState) {
    let mut p: ::core::ffi::c_int = 0;
    let mut file: [::core::ffi::c_char; 256] = [0; 256];
    let mut demolumpname: [::core::ffi::c_char; 9] = [0; 9];
    I_AtExit(g, 
        Some(D_Endoom as unsafe extern "C" fn(&mut GameState) -> ()),
        false_0 as boolean,
    );
    I_PrintBanner(PACKAGE_STRING.as_ptr() as *mut ::core::ffi::c_char);
    printf(
        b"Z_Init: Init zone memory allocation daemon. \n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    Z_Init(g);
    g.d_main.nomonsters = M_CheckParm(g, 
        b"-nomonsters\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) as boolean;
    g.d_main.respawnparm = M_CheckParm(g, 
        b"-respawn\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) as boolean;
    g.d_main.fastparm = M_CheckParm(g, 
        b"-fast\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) as boolean;
    g.d_main.devparm = M_CheckParm(g, 
        b"-devparm\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) as boolean;
    I_DisplayFPSDots(g.d_main.devparm);
    if M_CheckParm(g, 
        b"-deathmatch\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) != 0
    {
        g.g_game.deathmatch = 1 as ::core::ffi::c_int;
    }
    if M_CheckParm(g, 
        b"-altdeath\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) != 0
    {
        g.g_game.deathmatch = 2 as ::core::ffi::c_int;
    }
    if g.d_main.devparm != 0 {
        printf(D_DEVSTR.as_ptr());
    }
    M_SetConfigDir(g, ::core::ptr::null_mut::<::core::ffi::c_char>());
    p = M_CheckParm(g, 
        b"-turbo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    if p != 0 {
        let mut scale: ::core::ffi::c_int = 200 as ::core::ffi::c_int;
        if p < g.m_argv.myargc - 1 as ::core::ffi::c_int {
            scale = atoi(*g.m_argv.myargv.offset((p + 1 as ::core::ffi::c_int) as isize));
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
        g.g_game.forwardmove[0 as ::core::ffi::c_int as usize] =
            g.g_game.forwardmove[0 as ::core::ffi::c_int as usize] * scale / 100 as ::core::ffi::c_int;
        g.g_game.forwardmove[1 as ::core::ffi::c_int as usize] =
            g.g_game.forwardmove[1 as ::core::ffi::c_int as usize] * scale / 100 as ::core::ffi::c_int;
        g.g_game.sidemove[0 as ::core::ffi::c_int as usize] =
            g.g_game.sidemove[0 as ::core::ffi::c_int as usize] * scale / 100 as ::core::ffi::c_int;
        g.g_game.sidemove[1 as ::core::ffi::c_int as usize] =
            g.g_game.sidemove[1 as ::core::ffi::c_int as usize] * scale / 100 as ::core::ffi::c_int;
    }
    printf(b"V_Init: allocate screens.\n\0" as *const u8 as *const ::core::ffi::c_char);
    V_Init();
    printf(b"M_LoadDefaults: Load system defaults.\n\0" as *const u8 as *const ::core::ffi::c_char);
    M_SetConfigFilenames(g, 
        b"default.cfg\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"doomgenericdoom.cfg\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    );
    D_BindVariables(g);
    M_LoadDefaults(g);
    I_AtExit(g, 
        Some(M_SaveDefaults as unsafe extern "C" fn(&mut GameState) -> ()),
        false_0 as boolean,
    );
    g.d_main.iwadfile = D_FindIWAD(g.alias(), 
        (1 as ::core::ffi::c_int) << doom as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << doom2 as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << pack_tnt as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << pack_plut as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << pack_chex as ::core::ffi::c_int
            | (1 as ::core::ffi::c_int) << pack_hacx as ::core::ffi::c_int,
        &raw mut g.doomstat.gamemission,
    );
    if g.d_main.iwadfile.is_null() {
        I_Error(g, 
            b"Game mode indeterminate.  No IWAD file was found.  Try\nspecifying one with the '-iwad' command line parameter.\n\0"
                as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
    }
    g.doomstat.modifiedgame = false_0 as boolean;
    printf(b"W_Init: Init WADfiles.\n\0" as *const u8 as *const ::core::ffi::c_char);
    D_AddFile(g.alias(), g.d_main.iwadfile);
    W_CheckCorrectIWAD(g, doom);
    D_IdentifyVersion(g);
    InitGameVersion(g);
    if W_CheckNumForName(g, 
        b"dmenupic\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) >= 0 as ::core::ffi::c_int
    {
        printf(
            b"BFG Edition: Using workarounds as needed.\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        g.d_main.bfgedition = true_0 as boolean;
    }
    g.doomstat.modifiedgame = W_ParseCommandLine(g);
    p = M_CheckParmWithArgs(g, 
        b"-playdemo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    );
    if p == 0 {
        p = M_CheckParmWithArgs(g, 
            b"-timedemo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            1 as ::core::ffi::c_int,
        );
    }
    if p != 0 {
        if M_StringEndsWith(
            *g.m_argv.myargv.offset((p + 1 as ::core::ffi::c_int) as isize),
            b".lmp\0" as *const u8 as *const ::core::ffi::c_char,
        ) != 0
        {
            M_StringCopy(
                &raw mut file as *mut ::core::ffi::c_char,
                *g.m_argv.myargv.offset((p + 1 as ::core::ffi::c_int) as isize),
                ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
            );
        } else {
            snprintf(
                &raw mut file as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
                b"%s.lmp\0" as *const u8 as *const ::core::ffi::c_char,
                *g.m_argv.myargv.offset((p + 1 as ::core::ffi::c_int) as isize),
            );
        }
        if D_AddFile(g, &raw mut file as *mut ::core::ffi::c_char) != 0 {
            M_StringCopy(
                &raw mut demolumpname as *mut ::core::ffi::c_char,
                &raw mut (*g.w_wad.lumpinfo
                    .offset(numlumps.wrapping_sub(1 as ::core::ffi::c_uint) as isize))
                .name as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
            );
        } else {
            M_StringCopy(
                &raw mut demolumpname as *mut ::core::ffi::c_char,
                *g.m_argv.myargv.offset((p + 1 as ::core::ffi::c_int) as isize),
                ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
            );
        }
        printf(
            b"Playing demo %s.\n\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut file as *mut ::core::ffi::c_char,
        );
    }
    I_AtExit(g, 
        ::core::mem::transmute::<Option<unsafe extern "C" fn(&mut GameState) -> boolean>, atexit_func_t>(Some(
            G_CheckDemoStatus as unsafe extern "C" fn(&mut GameState) -> boolean,
        )),
        true_0 as boolean,
    );
    W_GenerateHashTable(g);
    D_SetGameDescription(g);
    g.d_main.savegamedir = M_GetSaveGameDir(g.alias(), D_SaveGameIWADName(g.alias(), g.doomstat.gamemission));
    if g.doomstat.modifiedgame != 0 {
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
        if g.doomstat.gamemode as ::core::ffi::c_uint == shareware as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            I_Error(g, 
                b"\nYou cannot -file with the shareware version. Register!\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
        }
        if g.doomstat.gamemode as ::core::ffi::c_uint
            == registered as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            i = 0 as ::core::ffi::c_int;
            while i < 23 as ::core::ffi::c_int {
                if W_CheckNumForName(g, 
                    &raw mut *(&raw mut name as *mut [::core::ffi::c_char; 8]).offset(i as isize)
                        as *mut ::core::ffi::c_char,
                ) < 0 as ::core::ffi::c_int
                {
                    I_Error(g, 
                        b"\nThis is not the registered version.\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                    );
                }
                i += 1;
            }
        }
    }
    if W_CheckNumForName(g, 
        b"SS_START\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) >= 0 as ::core::ffi::c_int
        || W_CheckNumForName(g, 
            b"FF_END\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        ) >= 0 as ::core::ffi::c_int
    {
        I_PrintDivider();
        printf(
            b" WARNING: The loaded WAD file contains modified sprites or\n floor textures.  You may want to use the '-merge' command\n line option instead of '-file'.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    I_PrintStartupBanner(g.doomstat.gamedescription);
    PrintDehackedBanners(g);
    if W_CheckNumForName(g, 
        b"FREEDOOM\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) >= 0 as ::core::ffi::c_int
        && W_CheckNumForName(g, 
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
    I_InitSound(g, true_0 as boolean);
    I_InitMusic(g);
    D_ConnectNetGame(g);
    g.d_main.startskill = sk_medium;
    g.d_main.startepisode = 1 as ::core::ffi::c_int;
    g.d_main.startmap = 1 as ::core::ffi::c_int;
    g.d_main.autostart = false_0 as boolean;
    p = M_CheckParmWithArgs(g, 
        b"-skill\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    );
    if p != 0 {
        g.d_main.startskill = (*(*g.m_argv.myargv.offset((p + 1 as ::core::ffi::c_int) as isize))
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            - '1' as i32) as skill_t;
        g.d_main.autostart = true_0 as boolean;
    }
    p = M_CheckParmWithArgs(g, 
        b"-episode\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    );
    if p != 0 {
        g.d_main.startepisode = *(*g.m_argv.myargv.offset((p + 1 as ::core::ffi::c_int) as isize))
            .offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            - '0' as i32;
        g.d_main.startmap = 1 as ::core::ffi::c_int;
        g.d_main.autostart = true_0 as boolean;
    }
    g.g_game.timelimit = 0 as ::core::ffi::c_int;
    p = M_CheckParmWithArgs(g, 
        b"-timer\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    );
    if p != 0 {
        g.g_game.timelimit = atoi(*g.m_argv.myargv.offset((p + 1 as ::core::ffi::c_int) as isize));
    }
    p = M_CheckParm(g, 
        b"-avg\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    if p != 0 {
        g.g_game.timelimit = 20 as ::core::ffi::c_int;
    }
    p = M_CheckParmWithArgs(g, 
        b"-warp\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    );
    if p != 0 {
        if g.doomstat.gamemode as ::core::ffi::c_uint
            == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            g.d_main.startmap = atoi(*g.m_argv.myargv.offset((p + 1 as ::core::ffi::c_int) as isize));
        } else {
            g.d_main.startepisode = *(*g.m_argv.myargv.offset((p + 1 as ::core::ffi::c_int) as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                - '0' as i32;
            if (p + 2 as ::core::ffi::c_int) < g.m_argv.myargc {
                g.d_main.startmap = *(*g.m_argv.myargv.offset((p + 2 as ::core::ffi::c_int) as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    - '0' as i32;
            } else {
                g.d_main.startmap = 1 as ::core::ffi::c_int;
            }
        }
        g.d_main.autostart = true_0 as boolean;
    }
    p = M_CheckParm(g, 
        b"-testcontrols\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    if p > 0 as ::core::ffi::c_int {
        g.d_main.startepisode = 1 as ::core::ffi::c_int;
        g.d_main.startmap = 1 as ::core::ffi::c_int;
        g.d_main.autostart = true_0 as boolean;
        g.g_game.testcontrols = true_0 as boolean;
    }
    p = M_CheckParmWithArgs(g, 
        b"-loadgame\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    );
    if p != 0 {
        g.d_main.startloadgame = atoi(*g.m_argv.myargv.offset((p + 1 as ::core::ffi::c_int) as isize));
    } else {
        g.d_main.startloadgame = -(1 as ::core::ffi::c_int);
    }
    printf(b"M_Init: Init miscellaneous info.\n\0" as *const u8 as *const ::core::ffi::c_char);
    M_Init(g);
    printf(b"R_Init: Init DOOM refresh daemon - \0" as *const u8 as *const ::core::ffi::c_char);
    R_Init(g);
    printf(b"\nP_Init: Init Playloop state.\n\0" as *const u8 as *const ::core::ffi::c_char);
    P_Init(g);
    printf(b"S_Init: Setting up sound.\n\0" as *const u8 as *const ::core::ffi::c_char);
    S_Init(g.alias(), 
        g.s_sound.sfxVolume * 8 as ::core::ffi::c_int,
        g.s_sound.musicVolume * 8 as ::core::ffi::c_int,
    );
    printf(
        b"D_CheckNetGame: Checking network game status.\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    D_CheckNetGame(g);
    PrintGameVersion(g);
    printf(b"HU_Init: Setting up heads up display.\n\0" as *const u8 as *const ::core::ffi::c_char);
    HU_Init(g);
    printf(b"ST_Init: Init status bar.\n\0" as *const u8 as *const ::core::ffi::c_char);
    ST_Init(g);
    if g.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        && W_CheckNumForName(g, 
            b"map01\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        ) < 0 as ::core::ffi::c_int
    {
        g.d_main.storedemo = true_0 as boolean;
    }
    if M_CheckParmWithArgs(g, 
        b"-statdump\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    ) != 0
    {
        I_AtExit(g, 
            Some(StatDump as unsafe extern "C" fn(&mut GameState) -> ()),
            true_0 as boolean,
        );
        printf(b"External statistics registered.\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
    p = M_CheckParmWithArgs(g, 
        b"-record\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    );
    if p != 0 {
        G_RecordDemo(g.alias(), *g.m_argv.myargv.offset((p + 1 as ::core::ffi::c_int) as isize));
        g.d_main.autostart = true_0 as boolean;
    }
    p = M_CheckParmWithArgs(g, 
        b"-playdemo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    );
    if p != 0 {
        g.g_game.singledemo = true_0 as boolean;
        G_DeferedPlayDemo(g, &raw mut demolumpname as *mut ::core::ffi::c_char);
        D_DoomLoop(g);
        return;
    }
    p = M_CheckParmWithArgs(g, 
        b"-timedemo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    );
    if p != 0 {
        G_TimeDemo(g, &raw mut demolumpname as *mut ::core::ffi::c_char);
        D_DoomLoop(g);
        return;
    }
    if g.d_main.startloadgame >= 0 as ::core::ffi::c_int {
        M_StringCopy(
            &raw mut file as *mut ::core::ffi::c_char,
            P_SaveGameFile(g.alias(), g.d_main.startloadgame),
            ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
        );
        G_LoadGame(g, &raw mut file as *mut ::core::ffi::c_char);
    }
    if g.g_game.gameaction as ::core::ffi::c_uint != ga_loadgame as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if g.d_main.autostart != 0 || g.g_game.netgame != 0 {
            G_InitNew(g.alias(), g.d_main.startskill, g.d_main.startepisode, g.d_main.startmap);
        } else {
            D_StartTitle(g);
        }
    }
    D_DoomLoop(g);
}

pub struct DMainState {
    pub savegamedir: *mut ::core::ffi::c_char,
    pub iwadfile: *mut ::core::ffi::c_char,
    pub devparm: boolean,
    pub respawnparm: boolean,
    pub fastparm: boolean,
    pub startskill: skill_t,
    pub startepisode: ::core::ffi::c_int,
    pub startmap: ::core::ffi::c_int,
    pub autostart: boolean,
    pub startloadgame: ::core::ffi::c_int,
    pub advancedemo: boolean,
    pub storedemo: boolean,
    pub bfgedition: boolean,
    pub main_loop_started: boolean,
    pub wadfile: [::core::ffi::c_char; 1024],
    pub mapdir: [::core::ffi::c_char; 1024],
    pub show_endoom: ::core::ffi::c_int,
    pub wipegamestate: gamestate_t,
    pub demosequence: ::core::ffi::c_int,
    pub pagetic: ::core::ffi::c_int,
    pub pagename: *mut ::core::ffi::c_char,
    pub banners: [*mut ::core::ffi::c_char; 7],
    pub title: [::core::ffi::c_char; 128],
    pub copyright_banners: [*mut ::core::ffi::c_char; 3],
    pub gameversions: [C2RustUnnamed_5521963f; 10],
    pub nomonsters: boolean,
}
impl DMainState {
    pub const fn new() -> Self {
        Self {
            savegamedir: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
            iwadfile: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
            devparm: 0,
            respawnparm: 0,
            fastparm: 0,
            startskill: sk_baby,
            startepisode: 0,
            startmap: 0,
            autostart: 0,
            startloadgame: 0,
            advancedemo: 0,
            storedemo: 0,
            bfgedition: 0,
            main_loop_started: false_0 as boolean,
            wadfile: [0; 1024],
            mapdir: [0; 1024],
            show_endoom: 1 as ::core::ffi::c_int,
            wipegamestate: GS_DEMOSCREEN,
            demosequence: 0,
            pagetic: 0,
            pagename: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
            banners: [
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
],
            title: [0; 128],
            copyright_banners: [
    b"===========================================================================\nATTENTION:  This version of DOOM has been modified.  If you would like to\nget a copy of the original game, call 1-800-IDGAMES or see the readme file.\n        You will not receive technical support for modified games.\n                      press enter to continue\n===========================================================================\n\0"
        as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    b"===========================================================================\n                 Commercial product - do not distribute!\n         Please report software piracy to the SPA: 1-800-388-PIR8\n===========================================================================\n\0"
        as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    b"===========================================================================\n                                Shareware!\n===========================================================================\n\0"
        as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
],
            gameversions: [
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
],
            nomonsters: 0,
        }
    }
}
