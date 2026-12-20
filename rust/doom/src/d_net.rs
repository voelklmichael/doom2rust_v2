use crate::types::*;
use crate::src::d_loop::{D_InitNetGame, D_RegisterLoopCallbacks, D_StartNetGame};
use crate::src::d_main::{D_DoAdvanceDemo, D_ProcessEvents};
use crate::src::g_game::{G_BuildTiccmd, G_CheckDemoStatus, G_Ticker};
use crate::src::m_argv::{M_CheckParm};
use crate::src::m_menu::{M_Ticker};
use crate::src::m_misc::{M_StringCopy};
use crate::src::w_checksum::{W_Checksum};
use crate::src::w_wad::{W_CheckNumForName};
use crate::src::game::{GameState};
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
}
unsafe extern "C" fn PlayerQuitGame(g: &mut GameState, mut player: *mut player_t) {
    static mut exitmsg: [::core::ffi::c_char; 80] = [0; 80];
    let mut player_num: ::core::ffi::c_uint = 0;
    player_num = player.offset_from(&raw mut g.g_game.players as *mut player_t) as ::core::ffi::c_long
        as ::core::ffi::c_uint;
    M_StringCopy(
        &raw mut exitmsg as *mut ::core::ffi::c_char,
        b"Player 1 left the game\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 80]>() as size_t,
    );
    exitmsg[7 as ::core::ffi::c_int as usize] =
        (exitmsg[7 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint).wrapping_add(player_num)
            as ::core::ffi::c_char as ::core::ffi::c_char;
    g.g_game.playeringame[player_num as usize] = false_0 as boolean;
    g.g_game.players[g.g_game.consoleplayer as usize].message = &raw mut exitmsg as *mut ::core::ffi::c_char;
    if g.g_game.demorecording != 0 {
        G_CheckDemoStatus(g);
    }
}
unsafe extern "C" fn RunTic(g: &mut GameState, mut cmds: *mut ticcmd_t, mut ingame: *mut boolean) {
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < MAXPLAYERS as ::core::ffi::c_uint {
        if g.g_game.demoplayback == 0 && g.g_game.playeringame[i as usize] != 0 && *ingame.offset(i as isize) == 0 {
            PlayerQuitGame(g.alias(), (&raw mut g.g_game.players as *mut player_t).offset(i as isize) as *mut player_t);
        }
        i = i.wrapping_add(1);
    }
    g.d_net.netcmds = cmds;
    if g.d_main.advancedemo != 0 {
        D_DoAdvanceDemo(g);
    }
    G_Ticker(g);
}
unsafe extern "C" fn LoadGameSettings(g: &mut GameState, mut settings: *mut net_gamesettings_t) {
    let mut i: ::core::ffi::c_uint = 0;
    g.g_game.deathmatch = (*settings).deathmatch;
    g.d_main.startepisode = (*settings).episode;
    g.d_main.startmap = (*settings).map;
    g.d_main.startskill = (*settings).skill as skill_t;
    g.d_main.startloadgame = (*settings).loadgame;
    g.g_game.lowres_turn = (*settings).lowres_turn as boolean;
    g.d_main.nomonsters = (*settings).nomonsters as boolean;
    g.d_main.fastparm = (*settings).fast_monsters as boolean;
    g.d_main.respawnparm = (*settings).respawn_monsters as boolean;
    g.g_game.timelimit = (*settings).timelimit;
    g.g_game.consoleplayer = (*settings).consoleplayer;
    if g.g_game.lowres_turn != 0 {
        printf(
            b"NOTE: Turning resolution is reduced; this is probably because there is a client recording a Vanilla demo.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    i = 0 as ::core::ffi::c_uint;
    while i < MAXPLAYERS as ::core::ffi::c_uint {
        g.g_game.playeringame[i as usize] =
            (i < (*settings).num_players as ::core::ffi::c_uint) as ::core::ffi::c_int as boolean;
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn SaveGameSettings(g: &mut GameState, mut settings: *mut net_gamesettings_t) {
    (*settings).deathmatch = g.g_game.deathmatch;
    (*settings).episode = g.d_main.startepisode;
    (*settings).map = g.d_main.startmap;
    (*settings).skill = g.d_main.startskill as ::core::ffi::c_int;
    (*settings).loadgame = g.d_main.startloadgame;
    (*settings).gameversion = g.doomstat.gameversion as ::core::ffi::c_int;
    (*settings).nomonsters = g.d_main.nomonsters as ::core::ffi::c_int;
    (*settings).fast_monsters = g.d_main.fastparm as ::core::ffi::c_int;
    (*settings).respawn_monsters = g.d_main.respawnparm as ::core::ffi::c_int;
    (*settings).timelimit = g.g_game.timelimit;
    (*settings).lowres_turn = (M_CheckParm(g, 
        b"-record\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) > 0 as ::core::ffi::c_int
        && M_CheckParm(g, 
            b"-longtics\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
}
unsafe extern "C" fn InitConnectData(g: &mut GameState, mut connect_data: *mut net_connect_data_t) {
    (*connect_data).max_players = MAXPLAYERS;
    (*connect_data).drone = false_0;
    if M_CheckParm(g, 
        b"-left\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) > 0 as ::core::ffi::c_int
    {
        g.r_main.viewangleoffset = ANG90;
        (*connect_data).drone = true_0;
    }
    if M_CheckParm(g, 
        b"-right\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) > 0 as ::core::ffi::c_int
    {
        g.r_main.viewangleoffset = ANG270 as ::core::ffi::c_int;
        (*connect_data).drone = true_0;
    }
    (*connect_data).gamemode = g.doomstat.gamemode as ::core::ffi::c_int;
    (*connect_data).gamemission = g.doomstat.gamemission as ::core::ffi::c_int;
    (*connect_data).lowres_turn = (M_CheckParm(g, 
        b"-record\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) > 0 as ::core::ffi::c_int
        && M_CheckParm(g, 
            b"-longtics\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    W_Checksum(g, &raw mut (*connect_data).wad_sha1sum as *mut byte);
    (*connect_data).is_freedoom = (W_CheckNumForName(g, 
        b"FREEDOOM\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) >= 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn D_ConnectNetGame(g: &mut GameState) {
    let mut connect_data: net_connect_data_t = net_connect_data_t {
        gamemode: 0,
        gamemission: 0,
        lowres_turn: 0,
        drone: 0,
        max_players: 0,
        is_freedoom: 0,
        wad_sha1sum: [0; 20],
        deh_sha1sum: [0; 20],
        player_class: 0,
    };
    InitConnectData(g, &raw mut connect_data);
    g.g_game.netgame = D_InitNetGame(g, &raw mut connect_data);
    if M_CheckParm(g, 
        b"-solo-net\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) > 0 as ::core::ffi::c_int
    {
        g.g_game.netgame = true_0 as boolean;
    }
}
#[no_mangle]
pub unsafe extern "C" fn D_CheckNetGame(g: &mut GameState) {
    let mut settings: net_gamesettings_t = net_gamesettings_t {
        ticdup: 0,
        extratics: 0,
        deathmatch: 0,
        episode: 0,
        nomonsters: 0,
        fast_monsters: 0,
        respawn_monsters: 0,
        map: 0,
        skill: 0,
        gameversion: 0,
        lowres_turn: 0,
        new_sync: 0,
        timelimit: 0,
        loadgame: 0,
        random: 0,
        num_players: 0,
        consoleplayer: 0,
        player_classes: [0; 8],
    };
    if g.g_game.netgame != 0 {
        g.d_main.autostart = true_0 as boolean;
    }
    D_RegisterLoopCallbacks(g.alias(), &raw mut g.d_net.doom_loop_interface);
    SaveGameSettings(g, &raw mut settings);
    D_StartNetGame(g, &raw mut settings, None);
    LoadGameSettings(g, &raw mut settings);
    printf(
        b"startskill %i  deathmatch: %i  startmap: %i  startepisode: %i\n\0" as *const u8
            as *const ::core::ffi::c_char,
        g.d_main.startskill as ::core::ffi::c_int,
        g.g_game.deathmatch,
        g.d_main.startmap,
        g.d_main.startepisode,
    );
    printf(
        b"player %i of %i (%i nodes)\n\0" as *const u8 as *const ::core::ffi::c_char,
        g.g_game.consoleplayer + 1 as ::core::ffi::c_int,
        settings.num_players,
        settings.num_players,
    );
    if g.g_game.timelimit > 0 as ::core::ffi::c_int && g.g_game.deathmatch != 0 {
        if g.g_game.timelimit == 20 as ::core::ffi::c_int
            && M_CheckParm(g, 
                b"-avg\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            ) != 0
        {
            printf(
                b"Austin Virtual Gaming: Levels will end after 20 minutes\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        } else {
            printf(
                b"Levels will end after %d minute\0" as *const u8 as *const ::core::ffi::c_char,
                g.g_game.timelimit,
            );
            if g.g_game.timelimit > 1 as ::core::ffi::c_int {
                printf(b"s\0" as *const u8 as *const ::core::ffi::c_char);
            }
            printf(b".\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
}

pub struct DNetState {
    pub netcmds: *mut ticcmd_t,
    pub doom_loop_interface: loop_interface_t,
}
impl DNetState {
    pub const fn new() -> Self {
        Self {
            netcmds: ::core::ptr::null::<ticcmd_t>() as *mut ticcmd_t,
            doom_loop_interface: unsafe {
    loop_interface_t {
        ProcessEvents: Some(D_ProcessEvents as unsafe extern "C" fn(&mut GameState) -> ()),
        BuildTiccmd: Some(
            G_BuildTiccmd as unsafe extern "C" fn(&mut GameState, *mut ticcmd_t, ::core::ffi::c_int) -> (),
        ),
        RunTic: Some(RunTic as unsafe extern "C" fn(&mut GameState, *mut ticcmd_t, *mut boolean) -> ()),
        RunMenu: Some(M_Ticker as unsafe extern "C" fn(&mut GameState) -> ()),
    }
},
        }
    }
}
