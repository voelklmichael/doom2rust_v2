use crate::types::*;
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn D_ProcessEvents();
    fn D_DoAdvanceDemo();
    fn M_CheckParm(check: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn M_Ticker();
    fn M_StringCopy(
        dest: *mut ::core::ffi::c_char,
        src: *const ::core::ffi::c_char,
        dest_size: size_t,
    ) -> boolean;
    fn G_CheckDemoStatus() -> boolean;
    fn G_BuildTiccmd(cmd: *mut ticcmd_t, maketic: ::core::ffi::c_int);
    fn G_Ticker();
    fn D_RegisterLoopCallbacks(i: *mut loop_interface_t);
    fn D_InitNetGame(connect_data: *mut net_connect_data_t) -> boolean;
    fn D_StartNetGame(settings: *mut net_gamesettings_t, callback: netgame_startup_callback_t);
    static mut nomonsters: boolean;
    static mut respawnparm: boolean;
    static mut fastparm: boolean;
    static mut gamemode: GameMode_t;
    static mut gamemission: GameMission_t;
    static mut gameversion: GameVersion_t;
    static mut startskill: skill_t;
    static mut startepisode: ::core::ffi::c_int;
    static mut startmap: ::core::ffi::c_int;
    static mut startloadgame: ::core::ffi::c_int;
    static mut autostart: boolean;
    static mut timelimit: ::core::ffi::c_int;
    static mut netgame: boolean;
    static mut deathmatch: ::core::ffi::c_int;
    static mut viewangleoffset: ::core::ffi::c_int;
    static mut consoleplayer: ::core::ffi::c_int;
    static mut demoplayback: boolean;
    static mut demorecording: boolean;
    static mut lowres_turn: boolean;
    static mut players: [player_t; 4];
    static mut playeringame: [boolean; 4];
    fn W_Checksum(digest: *mut byte);
    fn W_CheckNumForName(name: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
}
#[no_mangle]
pub static mut netcmds: *mut ticcmd_t = ::core::ptr::null::<ticcmd_t>() as *mut ticcmd_t;
unsafe extern "C" fn PlayerQuitGame(mut player: *mut player_t) {
    static mut exitmsg: [::core::ffi::c_char; 80] = [0; 80];
    let mut player_num: ::core::ffi::c_uint = 0;
    player_num = player.offset_from(&raw mut players as *mut player_t) as ::core::ffi::c_long
        as ::core::ffi::c_uint;
    M_StringCopy(
        &raw mut exitmsg as *mut ::core::ffi::c_char,
        b"Player 1 left the game\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 80]>() as size_t,
    );
    exitmsg[7 as ::core::ffi::c_int as usize] =
        (exitmsg[7 as ::core::ffi::c_int as usize] as ::core::ffi::c_uint).wrapping_add(player_num)
            as ::core::ffi::c_char as ::core::ffi::c_char;
    playeringame[player_num as usize] = false_0 as boolean;
    players[consoleplayer as usize].message = &raw mut exitmsg as *mut ::core::ffi::c_char;
    if demorecording != 0 {
        G_CheckDemoStatus();
    }
}
unsafe extern "C" fn RunTic(mut cmds: *mut ticcmd_t, mut ingame: *mut boolean) {
    extern "C" {
        static mut advancedemo: boolean;
    }
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < MAXPLAYERS as ::core::ffi::c_uint {
        if demoplayback == 0 && playeringame[i as usize] != 0 && *ingame.offset(i as isize) == 0 {
            PlayerQuitGame((&raw mut players as *mut player_t).offset(i as isize) as *mut player_t);
        }
        i = i.wrapping_add(1);
    }
    netcmds = cmds;
    if advancedemo != 0 {
        D_DoAdvanceDemo();
    }
    G_Ticker();
}
static mut doom_loop_interface: loop_interface_t = unsafe {
    loop_interface_t {
        ProcessEvents: Some(D_ProcessEvents as unsafe extern "C" fn() -> ()),
        BuildTiccmd: Some(
            G_BuildTiccmd as unsafe extern "C" fn(*mut ticcmd_t, ::core::ffi::c_int) -> (),
        ),
        RunTic: Some(RunTic as unsafe extern "C" fn(*mut ticcmd_t, *mut boolean) -> ()),
        RunMenu: Some(M_Ticker as unsafe extern "C" fn() -> ()),
    }
};
unsafe extern "C" fn LoadGameSettings(mut settings: *mut net_gamesettings_t) {
    let mut i: ::core::ffi::c_uint = 0;
    deathmatch = (*settings).deathmatch;
    startepisode = (*settings).episode;
    startmap = (*settings).map;
    startskill = (*settings).skill as skill_t;
    startloadgame = (*settings).loadgame;
    lowres_turn = (*settings).lowres_turn as boolean;
    nomonsters = (*settings).nomonsters as boolean;
    fastparm = (*settings).fast_monsters as boolean;
    respawnparm = (*settings).respawn_monsters as boolean;
    timelimit = (*settings).timelimit;
    consoleplayer = (*settings).consoleplayer;
    if lowres_turn != 0 {
        printf(
            b"NOTE: Turning resolution is reduced; this is probably because there is a client recording a Vanilla demo.\n\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
    }
    i = 0 as ::core::ffi::c_uint;
    while i < MAXPLAYERS as ::core::ffi::c_uint {
        playeringame[i as usize] =
            (i < (*settings).num_players as ::core::ffi::c_uint) as ::core::ffi::c_int as boolean;
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn SaveGameSettings(mut settings: *mut net_gamesettings_t) {
    (*settings).deathmatch = deathmatch;
    (*settings).episode = startepisode;
    (*settings).map = startmap;
    (*settings).skill = startskill as ::core::ffi::c_int;
    (*settings).loadgame = startloadgame;
    (*settings).gameversion = gameversion as ::core::ffi::c_int;
    (*settings).nomonsters = nomonsters as ::core::ffi::c_int;
    (*settings).fast_monsters = fastparm as ::core::ffi::c_int;
    (*settings).respawn_monsters = respawnparm as ::core::ffi::c_int;
    (*settings).timelimit = timelimit;
    (*settings).lowres_turn = (M_CheckParm(
        b"-record\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) > 0 as ::core::ffi::c_int
        && M_CheckParm(
            b"-longtics\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
}
unsafe extern "C" fn InitConnectData(mut connect_data: *mut net_connect_data_t) {
    (*connect_data).max_players = MAXPLAYERS;
    (*connect_data).drone = false_0;
    if M_CheckParm(
        b"-left\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) > 0 as ::core::ffi::c_int
    {
        viewangleoffset = ANG90;
        (*connect_data).drone = true_0;
    }
    if M_CheckParm(
        b"-right\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) > 0 as ::core::ffi::c_int
    {
        viewangleoffset = ANG270 as ::core::ffi::c_int;
        (*connect_data).drone = true_0;
    }
    (*connect_data).gamemode = gamemode as ::core::ffi::c_int;
    (*connect_data).gamemission = gamemission as ::core::ffi::c_int;
    (*connect_data).lowres_turn = (M_CheckParm(
        b"-record\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) > 0 as ::core::ffi::c_int
        && M_CheckParm(
            b"-longtics\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    W_Checksum(&raw mut (*connect_data).wad_sha1sum as *mut byte);
    (*connect_data).is_freedoom = (W_CheckNumForName(
        b"FREEDOOM\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) >= 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn D_ConnectNetGame() {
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
    InitConnectData(&raw mut connect_data);
    netgame = D_InitNetGame(&raw mut connect_data);
    if M_CheckParm(
        b"-solo-net\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) > 0 as ::core::ffi::c_int
    {
        netgame = true_0 as boolean;
    }
}
#[no_mangle]
pub unsafe extern "C" fn D_CheckNetGame() {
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
    if netgame != 0 {
        autostart = true_0 as boolean;
    }
    D_RegisterLoopCallbacks(&raw mut doom_loop_interface);
    SaveGameSettings(&raw mut settings);
    D_StartNetGame(&raw mut settings, None);
    LoadGameSettings(&raw mut settings);
    printf(
        b"startskill %i  deathmatch: %i  startmap: %i  startepisode: %i\n\0" as *const u8
            as *const ::core::ffi::c_char,
        startskill as ::core::ffi::c_int,
        deathmatch,
        startmap,
        startepisode,
    );
    printf(
        b"player %i of %i (%i nodes)\n\0" as *const u8 as *const ::core::ffi::c_char,
        consoleplayer + 1 as ::core::ffi::c_int,
        settings.num_players,
        settings.num_players,
    );
    if timelimit > 0 as ::core::ffi::c_int && deathmatch != 0 {
        if timelimit == 20 as ::core::ffi::c_int
            && M_CheckParm(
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
                timelimit,
            );
            if timelimit > 1 as ::core::ffi::c_int {
                printf(b"s\0" as *const u8 as *const ::core::ffi::c_char);
            }
            printf(b".\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
}
