use crate::types::*;
use crate::src::i_system::{I_AtExit, I_Error};
use crate::src::i_timer::{I_GetTime, I_GetTimeMS, I_Sleep};
use crate::src::i_video::{I_StartTic};
use crate::src::game::GAME;
extern "C" {
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn D_GetMakeTic() -> ::core::ffi::c_int {
    return GAME.d_loop.maketic;
}
unsafe extern "C" fn GetAdjustedTime() -> ::core::ffi::c_int {
    let mut time_ms: ::core::ffi::c_int = 0;
    time_ms = I_GetTimeMS(&mut GAME);
    if GAME.d_loop.new_sync != 0 {
        time_ms += GAME.d_loop.offsetms as ::core::ffi::c_int / FRACUNIT;
    }
    return time_ms * TICRATE / 1000 as ::core::ffi::c_int;
}
unsafe extern "C" fn BuildNewTic() -> boolean {
    let mut gameticdiv: ::core::ffi::c_int = 0;
    let mut cmd: ticcmd_t = ticcmd_t {
        forwardmove: 0,
        sidemove: 0,
        angleturn: 0,
        chatchar: 0,
        buttons: 0,
        consistancy: 0,
        buttons2: 0,
        inventory: 0,
        lookfly: 0,
        arti: 0,
    };
    gameticdiv = GAME.d_loop.gametic / GAME.d_loop.ticdup;
    I_StartTic(&mut GAME);
    ::core::mem::transmute::<_, fn()>(
        (*GAME.d_loop.loop_interface)
            .ProcessEvents
            .expect("non-null function pointer"),
    )();
    ::core::mem::transmute::<_, fn()>(
        (*GAME.d_loop.loop_interface)
            .RunMenu
            .expect("non-null function pointer"),
    )();
    if GAME.dummy.drone != 0 {
        return false_0 as boolean;
    }
    if GAME.d_loop.new_sync != 0 {
        if GAME.dummy.net_client_connected == 0 && GAME.d_loop.maketic - gameticdiv > 2 as ::core::ffi::c_int {
            return false_0 as boolean;
        }
        if GAME.d_loop.maketic - gameticdiv > 8 as ::core::ffi::c_int {
            return false_0 as boolean;
        }
    } else if GAME.d_loop.maketic - gameticdiv >= 5 as ::core::ffi::c_int {
        return false_0 as boolean;
    }
    memset(
        &raw mut cmd as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ticcmd_t>() as size_t,
    );
    (*GAME.d_loop.loop_interface)
        .BuildTiccmd
        .expect("non-null function pointer")(&raw mut cmd, GAME.d_loop.maketic);
    GAME.d_loop.ticdata[(GAME.d_loop.maketic % BACKUPTICS) as usize].cmds[GAME.d_loop.localplayer as usize] = cmd;
    GAME.d_loop.ticdata[(GAME.d_loop.maketic % BACKUPTICS) as usize].ingame[GAME.d_loop.localplayer as usize] = true_0 as boolean;
    GAME.d_loop.maketic += 1;
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn NetUpdate() {
    let mut nowtime: ::core::ffi::c_int = 0;
    let mut newtics: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    if GAME.d_loop.singletics != 0 {
        return;
    }
    nowtime = GetAdjustedTime() / GAME.d_loop.ticdup;
    newtics = nowtime - GAME.d_loop.lasttime;
    GAME.d_loop.lasttime = nowtime;
    if GAME.d_loop.skiptics <= newtics {
        newtics -= GAME.d_loop.skiptics;
        GAME.d_loop.skiptics = 0 as ::core::ffi::c_int;
    } else {
        GAME.d_loop.skiptics -= newtics;
        newtics = 0 as ::core::ffi::c_int;
    }
    i = 0 as ::core::ffi::c_int;
    while i < newtics {
        if BuildNewTic() == 0 {
            break;
        }
        i += 1;
    }
}
unsafe extern "C" fn D_Disconnected() {
    if GAME.dummy.drone != 0 {
        I_Error(
            b"Disconnected from server in drone mode.\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    printf(b"Disconnected from server.\n\0" as *const u8 as *const ::core::ffi::c_char);
}
#[no_mangle]
pub unsafe extern "C" fn D_ReceiveTic(mut ticcmds: *mut ticcmd_t, mut players_mask: *mut boolean) {
    let mut i: ::core::ffi::c_int = 0;
    if ticcmds.is_null() && players_mask.is_null() {
        D_Disconnected();
        return;
    }
    i = 0 as ::core::ffi::c_int;
    while i < NET_MAXPLAYERS {
        if !(GAME.dummy.drone == 0 && i == GAME.d_loop.localplayer) {
            GAME.d_loop.ticdata[(GAME.d_loop.recvtic % BACKUPTICS) as usize].cmds[i as usize] = *ticcmds.offset(i as isize);
            GAME.d_loop.ticdata[(GAME.d_loop.recvtic % BACKUPTICS) as usize].ingame[i as usize] =
                *players_mask.offset(i as isize);
        }
        i += 1;
    }
    GAME.d_loop.recvtic += 1;
}
#[no_mangle]
pub unsafe extern "C" fn D_StartGameLoop() {
    GAME.d_loop.lasttime = GetAdjustedTime() / GAME.d_loop.ticdup;
}
#[no_mangle]
pub unsafe extern "C" fn D_StartNetGame(
    mut settings: *mut net_gamesettings_t,
    mut callback: netgame_startup_callback_t,
) {
    (*settings).consoleplayer = 0 as ::core::ffi::c_int;
    (*settings).num_players = 1 as ::core::ffi::c_int;
    (*settings).player_classes[0 as ::core::ffi::c_int as usize] = GAME.d_loop.player_class;
    (*settings).new_sync = 0 as ::core::ffi::c_int;
    (*settings).extratics = 1 as ::core::ffi::c_int;
    (*settings).ticdup = 1 as ::core::ffi::c_int;
    GAME.d_loop.ticdup = (*settings).ticdup;
    GAME.d_loop.new_sync = (*settings).new_sync as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn D_InitNetGame(mut connect_data: *mut net_connect_data_t) -> boolean {
    let mut result: boolean = false_0 as boolean;
    I_AtExit(&mut GAME, 
        Some(D_QuitNetGame as unsafe extern "C" fn() -> ()),
        true_0 as boolean,
    );
    GAME.d_loop.player_class = (*connect_data).player_class;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn D_QuitNetGame() {}
unsafe extern "C" fn GetLowTic() -> ::core::ffi::c_int {
    let mut lowtic: ::core::ffi::c_int = 0;
    lowtic = GAME.d_loop.maketic;
    return lowtic;
}
unsafe extern "C" fn OldNetSync() {
    let mut i: ::core::ffi::c_uint = 0;
    let mut keyplayer: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    GAME.d_loop.frameon += 1;
    i = 0 as ::core::ffi::c_uint;
    while i < NET_MAXPLAYERS as ::core::ffi::c_uint {
        if GAME.d_loop.local_playeringame[i as usize] != 0 {
            keyplayer = i as ::core::ffi::c_int;
            break;
        } else {
            i = i.wrapping_add(1);
        }
    }
    if keyplayer < 0 as ::core::ffi::c_int {
        return;
    }
    if !(GAME.d_loop.localplayer == keyplayer) {
        if GAME.d_loop.maketic <= GAME.d_loop.recvtic {
            GAME.d_loop.lasttime -= 1;
        }
        GAME.d_loop.frameskip[(GAME.d_loop.frameon & 3 as ::core::ffi::c_int) as usize] =
            (GAME.d_loop.oldnettics > GAME.d_loop.recvtic) as ::core::ffi::c_int;
        GAME.d_loop.oldnettics = GAME.d_loop.maketic;
        if GAME.d_loop.frameskip[0 as ::core::ffi::c_int as usize] != 0
            && GAME.d_loop.frameskip[1 as ::core::ffi::c_int as usize] != 0
            && GAME.d_loop.frameskip[2 as ::core::ffi::c_int as usize] != 0
            && GAME.d_loop.frameskip[3 as ::core::ffi::c_int as usize] != 0
        {
            GAME.d_loop.skiptics = 1 as ::core::ffi::c_int;
        }
    }
}
unsafe extern "C" fn PlayersInGame() -> boolean {
    let mut result: boolean = false_0 as boolean;
    let mut i: ::core::ffi::c_uint = 0;
    if GAME.dummy.net_client_connected != 0 {
        i = 0 as ::core::ffi::c_uint;
        while i < NET_MAXPLAYERS as ::core::ffi::c_uint {
            result = (result != 0 || GAME.d_loop.local_playeringame[i as usize] != 0) as ::core::ffi::c_int
                as boolean;
            i = i.wrapping_add(1);
        }
    }
    if GAME.dummy.drone == 0 {
        result = true_0 as boolean;
    }
    return result;
}
unsafe extern "C" fn TicdupSquash(mut set: *mut ticcmd_set_t) {
    let mut cmd: *mut ticcmd_t = ::core::ptr::null_mut::<ticcmd_t>();
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < NET_MAXPLAYERS as ::core::ffi::c_uint {
        cmd = (&raw mut (*set).cmds as *mut ticcmd_t).offset(i as isize) as *mut ticcmd_t;
        (*cmd).chatchar = 0 as byte;
        if (*cmd).buttons as ::core::ffi::c_int & BT_SPECIAL as ::core::ffi::c_int != 0 {
            (*cmd).buttons = 0 as byte;
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn SinglePlayerClear(mut set: *mut ticcmd_set_t) {
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < NET_MAXPLAYERS as ::core::ffi::c_uint {
        if i != GAME.d_loop.localplayer as ::core::ffi::c_uint {
            (*set).ingame[i as usize] = false_0 as boolean;
        }
        i = i.wrapping_add(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn TryRunTics() {
    let mut i: ::core::ffi::c_int = 0;
    let mut lowtic: ::core::ffi::c_int = 0;
    let mut entertic: ::core::ffi::c_int = 0;
    static mut oldentertics: ::core::ffi::c_int = 0;
    let mut realtics: ::core::ffi::c_int = 0;
    let mut availabletics: ::core::ffi::c_int = 0;
    let mut counts: ::core::ffi::c_int = 0;
    entertic = I_GetTime(&mut GAME) / GAME.d_loop.ticdup;
    realtics = entertic - oldentertics;
    oldentertics = entertic;
    if GAME.d_loop.singletics != 0 {
        BuildNewTic();
    } else {
        NetUpdate();
    }
    lowtic = GetLowTic();
    availabletics = lowtic - GAME.d_loop.gametic / GAME.d_loop.ticdup;
    if GAME.d_loop.new_sync != 0 {
        counts = availabletics;
    } else {
        if realtics < availabletics - 1 as ::core::ffi::c_int {
            counts = realtics + 1 as ::core::ffi::c_int;
        } else if realtics < availabletics {
            counts = realtics;
        } else {
            counts = availabletics;
        }
        if counts < 1 as ::core::ffi::c_int {
            counts = 1 as ::core::ffi::c_int;
        }
        if GAME.dummy.net_client_connected != 0 {
            OldNetSync();
        }
    }
    if counts < 1 as ::core::ffi::c_int {
        counts = 1 as ::core::ffi::c_int;
    }
    while PlayersInGame() == 0 || lowtic < GAME.d_loop.gametic / GAME.d_loop.ticdup + counts {
        NetUpdate();
        lowtic = GetLowTic();
        if lowtic < GAME.d_loop.gametic / GAME.d_loop.ticdup {
            I_Error(
                b"TryRunTics: lowtic < gametic\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
            );
        }
        if I_GetTime(&mut GAME) / GAME.d_loop.ticdup - entertic > 0 as ::core::ffi::c_int {
            return;
        }
        I_Sleep(1 as ::core::ffi::c_int);
    }
    loop {
        let fresh0 = counts;
        counts = counts - 1;
        if !(fresh0 != 0) {
            break;
        }
        let mut set: *mut ticcmd_set_t = ::core::ptr::null_mut::<ticcmd_set_t>();
        if PlayersInGame() == 0 {
            return;
        }
        set = (&raw mut GAME.d_loop.ticdata as *mut ticcmd_set_t)
            .offset((GAME.d_loop.gametic / GAME.d_loop.ticdup % BACKUPTICS) as isize) as *mut ticcmd_set_t;
        if GAME.dummy.net_client_connected == 0 {
            SinglePlayerClear(set);
        }
        i = 0 as ::core::ffi::c_int;
        while i < GAME.d_loop.ticdup {
            if GAME.d_loop.gametic / GAME.d_loop.ticdup > lowtic {
                I_Error(
                    b"gametic>lowtic\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                );
            }
            memcpy(
                &raw mut GAME.d_loop.local_playeringame as *mut boolean as *mut ::core::ffi::c_void,
                &raw mut (*set).ingame as *mut boolean as *const ::core::ffi::c_void,
                ::core::mem::size_of::<[boolean; 8]>() as size_t,
            );
            (*GAME.d_loop.loop_interface).RunTic.expect("non-null function pointer")(
                &raw mut (*set).cmds as *mut ticcmd_t,
                &raw mut (*set).ingame as *mut boolean,
            );
            GAME.d_loop.gametic += 1;
            TicdupSquash(set);
            i += 1;
        }
        NetUpdate();
    }
}
#[no_mangle]
pub unsafe extern "C" fn D_RegisterLoopCallbacks(mut i: *mut loop_interface_t) {
    GAME.d_loop.loop_interface = i;
}

pub struct DLoopState {
    pub ticdata: [ticcmd_set_t; 128],
    pub maketic: ::core::ffi::c_int,
    pub recvtic: ::core::ffi::c_int,
    pub gametic: ::core::ffi::c_int,
    pub singletics: boolean,
    pub localplayer: ::core::ffi::c_int,
    pub skiptics: ::core::ffi::c_int,
    pub ticdup: ::core::ffi::c_int,
    pub offsetms: fixed_t,
    pub new_sync: boolean,
    pub loop_interface: *mut loop_interface_t,
    pub local_playeringame: [boolean; 8],
    pub player_class: ::core::ffi::c_int,
    pub lasttime: ::core::ffi::c_int,
    pub frameon: ::core::ffi::c_int,
    pub frameskip: [::core::ffi::c_int; 4],
    pub oldnettics: ::core::ffi::c_int,
}
impl DLoopState {
    pub const fn new() -> Self {
        Self {
            ticdata: [ticcmd_set_t {
    cmds: [ticcmd_t {
        forwardmove: 0,
        sidemove: 0,
        angleturn: 0,
        chatchar: 0,
        buttons: 0,
        consistancy: 0,
        buttons2: 0,
        inventory: 0,
        lookfly: 0,
        arti: 0,
    }; 8],
    ingame: [0; 8],
}; 128],
            maketic: 0,
            recvtic: 0,
            gametic: 0,
            singletics: false_0 as boolean,
            localplayer: 0,
            skiptics: 0 as ::core::ffi::c_int,
            ticdup: 0,
            offsetms: 0,
            new_sync: true_0 as boolean,
            loop_interface: ::core::ptr::null::<loop_interface_t>() as *mut loop_interface_t,
            local_playeringame: [0; 8],
            player_class: 0,
            lasttime: 0,
            frameon: 0,
            frameskip: [0; 4],
            oldnettics: 0,
        }
    }
}
