use crate::types::*;
use crate::src::hu_lib::{HUlib_addCharToTextLine, HUlib_addMessageToSText, HUlib_drawIText, HUlib_drawSText, HUlib_drawTextLine, HUlib_eraseIText, HUlib_eraseSText, HUlib_eraseTextLine, HUlib_initIText, HUlib_initSText, HUlib_initTextLine, HUlib_keyInIText, HUlib_resetIText};
use crate::src::m_misc::{M_StringCopy};
use crate::src::s_sound::{S_StartSound};
use crate::src::w_wad::{W_CacheLumpName};
use crate::src::game::GAME;
extern "C" {
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
}
pub const KEY_ENTER: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn HU_Init() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut buffer: [::core::ffi::c_char; 9] = [0; 9];
    j = HU_FONTSTART;
    i = 0 as ::core::ffi::c_int;
    while i < HU_FONTSIZE {
        let fresh0 = j;
        j = j + 1;
        snprintf(
            &raw mut buffer as *mut ::core::ffi::c_char,
            9 as size_t,
            b"STCFN%.3d\0" as *const u8 as *const ::core::ffi::c_char,
            fresh0,
        );
        GAME.hu_stuff.hu_font[i as usize] = W_CacheLumpName(&mut GAME, 
            &raw mut buffer as *mut ::core::ffi::c_char,
            PU_STATIC as ::core::ffi::c_int,
        ) as *mut patch_t;
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn HU_Stop() {
    GAME.hu_stuff.headsupactive = false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn HU_Start() {
    let mut i: ::core::ffi::c_int = 0;
    let mut s: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if GAME.hu_stuff.headsupactive != 0 {
        HU_Stop();
    }
    GAME.hu_stuff.plr = (&raw mut GAME.g_game.players as *mut player_t).offset(GAME.g_game.consoleplayer as isize) as *mut player_t;
    GAME.hu_stuff.message_on = false_0 as boolean;
    GAME.hu_stuff.message_dontfuckwithme = false_0 as boolean;
    GAME.hu_stuff.message_nottobefuckedwith = false_0 as boolean;
    GAME.hu_stuff.chat_on = false_0 as boolean;
    HUlib_initSText(
        &raw mut GAME.hu_stuff.w_message,
        HU_MSGX,
        HU_MSGY,
        HU_MSGHEIGHT,
        &raw mut GAME.hu_stuff.hu_font as *mut *mut patch_t,
        HU_FONTSTART,
        &raw mut GAME.hu_stuff.message_on,
    );
    HUlib_initTextLine(
        &raw mut GAME.hu_stuff.w_title,
        HU_TITLEX,
        167 as ::core::ffi::c_int
            - (*GAME.hu_stuff.hu_font[0 as ::core::ffi::c_int as usize]).height as ::core::ffi::c_int,
        &raw mut GAME.hu_stuff.hu_font as *mut *mut patch_t,
        HU_FONTSTART,
    );
    match if GAME.doomstat.gamemission as ::core::ffi::c_uint
        == pack_chex as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        doom as ::core::ffi::c_int as ::core::ffi::c_uint
    } else if GAME.doomstat.gamemission as ::core::ffi::c_uint
        == pack_hacx as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        doom2 as ::core::ffi::c_int as ::core::ffi::c_uint
    } else {
        GAME.doomstat.gamemission as ::core::ffi::c_uint
    } {
        0 => {
            s = GAME.hu_stuff.mapnames[((GAME.g_game.gameepisode - 1 as ::core::ffi::c_int) * 9 as ::core::ffi::c_int
                + GAME.g_game.gamemap
                - 1 as ::core::ffi::c_int) as usize];
        }
        1 => {
            s = GAME.hu_stuff.mapnames_commercial[(GAME.g_game.gamemap - 1 as ::core::ffi::c_int) as usize];
        }
        3 => {
            s = GAME.hu_stuff.mapnames_commercial
                [(GAME.g_game.gamemap - 1 as ::core::ffi::c_int + 32 as ::core::ffi::c_int) as usize];
        }
        2 => {
            s = GAME.hu_stuff.mapnames_commercial
                [(GAME.g_game.gamemap - 1 as ::core::ffi::c_int + 64 as ::core::ffi::c_int) as usize];
        }
        _ => {
            s = b"Unknown level\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
    }
    if GAME.doomstat.gameversion as ::core::ffi::c_uint == exe_chex as ::core::ffi::c_int as ::core::ffi::c_uint {
        s = GAME.hu_stuff.mapnames[(GAME.g_game.gamemap - 1 as ::core::ffi::c_int) as usize];
    }
    s = s;
    while *s != 0 {
        let fresh1 = s;
        s = s.offset(1);
        HUlib_addCharToTextLine(&raw mut GAME.hu_stuff.w_title, *fresh1);
    }
    HUlib_initIText(
        &raw mut GAME.hu_stuff.w_chat,
        HU_INPUTX,
        HU_MSGY
            + HU_MSGHEIGHT
                * ((*GAME.hu_stuff.hu_font[0 as ::core::ffi::c_int as usize]).height as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int),
        &raw mut GAME.hu_stuff.hu_font as *mut *mut patch_t,
        HU_FONTSTART,
        &raw mut GAME.hu_stuff.chat_on,
    );
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        HUlib_initIText(
            (&raw mut GAME.hu_stuff.w_inputbuffer as *mut hu_itext_t).offset(i as isize) as *mut hu_itext_t,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<*mut patch_t>(),
            0 as ::core::ffi::c_int,
            &raw mut GAME.hu_stuff.always_off,
        );
        i += 1;
    }
    GAME.hu_stuff.headsupactive = true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn HU_Drawer() {
    HUlib_drawSText(&raw mut GAME.hu_stuff.w_message);
    HUlib_drawIText(&raw mut GAME.hu_stuff.w_chat);
    if GAME.am_map.automapactive != 0 {
        HUlib_drawTextLine(&raw mut GAME.hu_stuff.w_title, false_0 as boolean);
    }
}
#[no_mangle]
pub unsafe extern "C" fn HU_Erase() {
    HUlib_eraseSText(&raw mut GAME.hu_stuff.w_message);
    HUlib_eraseIText(&raw mut GAME.hu_stuff.w_chat);
    HUlib_eraseTextLine(&raw mut GAME.hu_stuff.w_title);
}
#[no_mangle]
pub unsafe extern "C" fn HU_Ticker() {
    let mut i: ::core::ffi::c_int = 0;
    let mut rc: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_char = 0;
    if GAME.hu_stuff.message_counter != 0 && {
        GAME.hu_stuff.message_counter -= 1;
        GAME.hu_stuff.message_counter == 0
    } {
        GAME.hu_stuff.message_on = false_0 as boolean;
        GAME.hu_stuff.message_nottobefuckedwith = false_0 as boolean;
    }
    if GAME.m_menu.showMessages != 0 || GAME.hu_stuff.message_dontfuckwithme != 0 {
        if !(*GAME.hu_stuff.plr).message.is_null() && GAME.hu_stuff.message_nottobefuckedwith == 0
            || !(*GAME.hu_stuff.plr).message.is_null() && GAME.hu_stuff.message_dontfuckwithme != 0
        {
            HUlib_addMessageToSText(
                &raw mut GAME.hu_stuff.w_message,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                (*GAME.hu_stuff.plr).message,
            );
            (*GAME.hu_stuff.plr).message = ::core::ptr::null_mut::<::core::ffi::c_char>();
            GAME.hu_stuff.message_on = true_0 as boolean;
            GAME.hu_stuff.message_counter = HU_MSGTIMEOUT;
            GAME.hu_stuff.message_nottobefuckedwith = GAME.hu_stuff.message_dontfuckwithme;
            GAME.hu_stuff.message_dontfuckwithme = 0 as boolean;
        }
    }
    if GAME.g_game.netgame != 0 {
        i = 0 as ::core::ffi::c_int;
        while i < MAXPLAYERS {
            if !(GAME.g_game.playeringame[i as usize] == 0) {
                if i != GAME.g_game.consoleplayer && {
                    c = GAME.g_game.players[i as usize].cmd.chatchar as ::core::ffi::c_char;
                    c as ::core::ffi::c_int != 0
                } {
                    if c as ::core::ffi::c_int <= HU_BROADCAST {
                        GAME.hu_stuff.chat_dest[i as usize] = c;
                    } else {
                        rc = HUlib_keyInIText(
                            (&raw mut GAME.hu_stuff.w_inputbuffer as *mut hu_itext_t).offset(i as isize)
                                as *mut hu_itext_t,
                            c as ::core::ffi::c_uchar,
                        ) as ::core::ffi::c_int;
                        if rc != 0 && c as ::core::ffi::c_int == KEY_ENTER {
                            if GAME.hu_stuff.w_inputbuffer[i as usize].l.len != 0
                                && (GAME.hu_stuff.chat_dest[i as usize] as ::core::ffi::c_int
                                    == GAME.g_game.consoleplayer + 1 as ::core::ffi::c_int
                                    || GAME.hu_stuff.chat_dest[i as usize] as ::core::ffi::c_int == HU_BROADCAST)
                            {
                                HUlib_addMessageToSText(
                                    &raw mut GAME.hu_stuff.w_message,
                                    GAME.hu_stuff.player_names[i as usize],
                                    &raw mut (*(&raw mut GAME.hu_stuff.w_inputbuffer as *mut hu_itext_t)
                                        .offset(i as isize))
                                    .l
                                    .l
                                        as *mut ::core::ffi::c_char,
                                );
                                GAME.hu_stuff.message_nottobefuckedwith = true_0 as boolean;
                                GAME.hu_stuff.message_on = true_0 as boolean;
                                GAME.hu_stuff.message_counter = HU_MSGTIMEOUT;
                                if GAME.doomstat.gamemode as ::core::ffi::c_uint
                                    == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
                                {
                                    S_StartSound(&mut GAME, 
                                        ::core::ptr::null_mut::<::core::ffi::c_void>(),
                                        sfx_radio as ::core::ffi::c_int,
                                    );
                                } else {
                                    S_StartSound(&mut GAME, 
                                        ::core::ptr::null_mut::<::core::ffi::c_void>(),
                                        sfx_tink as ::core::ffi::c_int,
                                    );
                                }
                            }
                            HUlib_resetIText(
                                (&raw mut GAME.hu_stuff.w_inputbuffer as *mut hu_itext_t).offset(i as isize)
                                    as *mut hu_itext_t,
                            );
                        }
                    }
                    GAME.g_game.players[i as usize].cmd.chatchar = 0 as byte;
                }
            }
            i += 1;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn HU_queueChatChar(mut c: ::core::ffi::c_char) {
    if GAME.hu_stuff.head + 1 as ::core::ffi::c_int & QUEUESIZE - 1 as ::core::ffi::c_int == GAME.hu_stuff.tail {
        (*GAME.hu_stuff.plr).message = b"[Message unsent]\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    } else {
        GAME.hu_stuff.chatchars[GAME.hu_stuff.head as usize] = c;
        GAME.hu_stuff.head = GAME.hu_stuff.head + 1 as ::core::ffi::c_int & QUEUESIZE - 1 as ::core::ffi::c_int;
    };
}
#[no_mangle]
pub unsafe extern "C" fn HU_dequeueChatChar() -> ::core::ffi::c_char {
    let mut c: ::core::ffi::c_char = 0;
    if GAME.hu_stuff.head != GAME.hu_stuff.tail {
        c = GAME.hu_stuff.chatchars[GAME.hu_stuff.tail as usize];
        GAME.hu_stuff.tail = GAME.hu_stuff.tail + 1 as ::core::ffi::c_int & QUEUESIZE - 1 as ::core::ffi::c_int;
    } else {
        c = 0 as ::core::ffi::c_char;
    }
    return c;
}
#[no_mangle]
pub unsafe extern "C" fn HU_Responder(mut ev: *mut event_t) -> boolean {
    static mut lastmessage: [::core::ffi::c_char; 81] = [0; 81];
    let mut macromessage: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut eatkey: boolean = false_0 as boolean;
    static mut altdown: boolean = false_0 as boolean;
    let mut c: ::core::ffi::c_uchar = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut numplayers: ::core::ffi::c_int = 0;
    static mut num_nobrainers: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    numplayers = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        numplayers = (numplayers as boolean).wrapping_add(GAME.g_game.playeringame[i as usize])
            as ::core::ffi::c_int as ::core::ffi::c_int;
        i += 1;
    }
    if (*ev).data1 == KEY_RSHIFT {
        return false_0 as boolean;
    } else if (*ev).data1 == KEY_RALT || (*ev).data1 == KEY_LALT {
        altdown = ((*ev).type_0 as ::core::ffi::c_uint
            == ev_keydown as ::core::ffi::c_int as ::core::ffi::c_uint)
            as ::core::ffi::c_int as boolean;
        return false_0 as boolean;
    }
    if (*ev).type_0 as ::core::ffi::c_uint
        != ev_keydown as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return false_0 as boolean;
    }
    if GAME.hu_stuff.chat_on == 0 {
        if (*ev).data1 == GAME.m_controls.key_message_refresh {
            GAME.hu_stuff.message_on = true_0 as boolean;
            GAME.hu_stuff.message_counter = HU_MSGTIMEOUT;
            eatkey = true_0 as boolean;
        } else if GAME.g_game.netgame != 0 && (*ev).data2 == GAME.m_controls.key_multi_msg {
            GAME.hu_stuff.chat_on = true_0 as boolean;
            eatkey = GAME.hu_stuff.chat_on;
            HUlib_resetIText(&raw mut GAME.hu_stuff.w_chat);
            HU_queueChatChar(HU_BROADCAST as ::core::ffi::c_char);
        } else if GAME.g_game.netgame != 0 && numplayers > 2 as ::core::ffi::c_int {
            i = 0 as ::core::ffi::c_int;
            while i < MAXPLAYERS {
                if (*ev).data2 == GAME.m_controls.key_multi_msgplayer[i as usize] {
                    if GAME.g_game.playeringame[i as usize] != 0 && i != GAME.g_game.consoleplayer {
                        GAME.hu_stuff.chat_on = true_0 as boolean;
                        eatkey = GAME.hu_stuff.chat_on;
                        HUlib_resetIText(&raw mut GAME.hu_stuff.w_chat);
                        HU_queueChatChar((i + 1 as ::core::ffi::c_int) as ::core::ffi::c_char);
                        break;
                    } else if i == GAME.g_game.consoleplayer {
                        num_nobrainers += 1;
                        if num_nobrainers < 3 as ::core::ffi::c_int {
                            (*GAME.hu_stuff.plr).message = b"You mumble to yourself\0" as *const u8
                                as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                        } else if num_nobrainers < 6 as ::core::ffi::c_int {
                            (*GAME.hu_stuff.plr).message = b"Who's there?\0" as *const u8
                                as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                        } else if num_nobrainers < 9 as ::core::ffi::c_int {
                            (*GAME.hu_stuff.plr).message = b"You scare yourself\0" as *const u8
                                as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                        } else if num_nobrainers < 32 as ::core::ffi::c_int {
                            (*GAME.hu_stuff.plr).message = b"You start to rave\0" as *const u8
                                as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                        } else {
                            (*GAME.hu_stuff.plr).message = b"You've lost it...\0" as *const u8
                                as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                        }
                    }
                }
                i += 1;
            }
        }
    } else if altdown != 0 {
        c = ((*ev).data1 - '0' as i32) as ::core::ffi::c_uchar;
        if c as ::core::ffi::c_int > 9 as ::core::ffi::c_int {
            return false_0 as boolean;
        }
        macromessage = GAME.hu_stuff.chat_macros[c as usize];
        HU_queueChatChar(KEY_ENTER as ::core::ffi::c_char);
        while *macromessage != 0 {
            let fresh2 = macromessage;
            macromessage = macromessage.offset(1);
            HU_queueChatChar(*fresh2);
        }
        HU_queueChatChar(KEY_ENTER as ::core::ffi::c_char);
        GAME.hu_stuff.chat_on = false_0 as boolean;
        M_StringCopy(
            &raw mut lastmessage as *mut ::core::ffi::c_char,
            GAME.hu_stuff.chat_macros[c as usize],
            ::core::mem::size_of::<[::core::ffi::c_char; 81]>() as size_t,
        );
        (*GAME.hu_stuff.plr).message = &raw mut lastmessage as *mut ::core::ffi::c_char;
        eatkey = true_0 as boolean;
    } else {
        c = (*ev).data2 as ::core::ffi::c_uchar;
        eatkey = HUlib_keyInIText(&raw mut GAME.hu_stuff.w_chat, c);
        if eatkey != 0 {
            HU_queueChatChar(c as ::core::ffi::c_char);
        }
        if c as ::core::ffi::c_int == KEY_ENTER {
            GAME.hu_stuff.chat_on = false_0 as boolean;
            if GAME.hu_stuff.w_chat.l.len != 0 {
                M_StringCopy(
                    &raw mut lastmessage as *mut ::core::ffi::c_char,
                    &raw mut GAME.hu_stuff.w_chat.l.l as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 81]>() as size_t,
                );
                (*GAME.hu_stuff.plr).message = &raw mut lastmessage as *mut ::core::ffi::c_char;
            }
        } else if c as ::core::ffi::c_int == KEY_ESCAPE {
            GAME.hu_stuff.chat_on = false_0 as boolean;
        }
    }
    return eatkey;
}

pub struct HuStuffState {
    pub chat_macros: [*mut ::core::ffi::c_char; 10],
    pub player_names: [*mut ::core::ffi::c_char; 4],
    pub chat_char: ::core::ffi::c_char,
    pub plr: *mut player_t,
    pub hu_font: [*mut patch_t; 63],
    pub w_title: hu_textline_t,
    pub chat_on: boolean,
    pub w_chat: hu_itext_t,
    pub always_off: boolean,
    pub chat_dest: [::core::ffi::c_char; 4],
    pub w_inputbuffer: [hu_itext_t; 4],
    pub message_on: boolean,
    pub message_dontfuckwithme: boolean,
    pub message_nottobefuckedwith: boolean,
    pub w_message: hu_stext_t,
    pub message_counter: ::core::ffi::c_int,
    pub headsupactive: boolean,
    pub mapnames: [*mut ::core::ffi::c_char; 45],
    pub mapnames_commercial: [*mut ::core::ffi::c_char; 96],
    pub chatchars: [::core::ffi::c_char; 128],
    pub head: ::core::ffi::c_int,
    pub tail: ::core::ffi::c_int,
}
impl HuStuffState {
    pub const fn new() -> Self {
        Self {
            chat_macros: [
    HUSTR_CHATMACRO0.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_CHATMACRO1.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_CHATMACRO2.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_CHATMACRO3.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_CHATMACRO4.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_CHATMACRO5.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_CHATMACRO6.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_CHATMACRO7.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_CHATMACRO8.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_CHATMACRO9.as_ptr() as *mut ::core::ffi::c_char,
],
            player_names: [
    HUSTR_PLRGREEN.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_PLRINDIGO.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_PLRBROWN.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_PLRRED.as_ptr() as *mut ::core::ffi::c_char,
],
            chat_char: 0,
            plr: ::core::ptr::null::<player_t>() as *mut player_t,
            hu_font: [::core::ptr::null::<patch_t>() as *mut patch_t; 63],
            w_title: hu_textline_t {
    x: 0,
    y: 0,
    f: ::core::ptr::null::<*mut patch_t>() as *mut *mut patch_t,
    sc: 0,
    l: [0; 81],
    len: 0,
    needsupdate: 0,
},
            chat_on: 0,
            w_chat: hu_itext_t {
    l: hu_textline_t {
        x: 0,
        y: 0,
        f: ::core::ptr::null::<*mut patch_t>() as *mut *mut patch_t,
        sc: 0,
        l: [0; 81],
        len: 0,
        needsupdate: 0,
    },
    lm: 0,
    on: ::core::ptr::null::<boolean>() as *mut boolean,
    laston: 0,
},
            always_off: false_0 as boolean,
            chat_dest: [0; 4],
            w_inputbuffer: [hu_itext_t {
    l: hu_textline_t {
        x: 0,
        y: 0,
        f: ::core::ptr::null::<*mut patch_t>() as *mut *mut patch_t,
        sc: 0,
        l: [0; 81],
        len: 0,
        needsupdate: 0,
    },
    lm: 0,
    on: ::core::ptr::null::<boolean>() as *mut boolean,
    laston: 0,
}; 4],
            message_on: 0,
            message_dontfuckwithme: 0,
            message_nottobefuckedwith: 0,
            w_message: hu_stext_t {
    l: [hu_textline_t {
        x: 0,
        y: 0,
        f: ::core::ptr::null::<*mut patch_t>() as *mut *mut patch_t,
        sc: 0,
        l: [0; 81],
        len: 0,
        needsupdate: 0,
    }; 4],
    h: 0,
    cl: 0,
    on: ::core::ptr::null::<boolean>() as *mut boolean,
    laston: 0,
},
            message_counter: 0,
            headsupactive: false_0 as boolean,
            mapnames: [
    HUSTR_E1M1.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E1M2.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E1M3.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E1M4.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E1M5.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E1M6.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E1M7.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E1M8.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E1M9.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E2M1.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E2M2.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E2M3.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E2M4.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E2M5.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E2M6.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E2M7.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E2M8.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E2M9.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E3M1.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E3M2.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E3M3.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E3M4.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E3M5.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E3M6.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E3M7.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E3M8.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E3M9.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E4M1.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E4M2.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E4M3.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E4M4.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E4M5.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E4M6.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E4M7.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E4M8.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_E4M9.as_ptr() as *mut ::core::ffi::c_char,
    b"NEWLEVEL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    b"NEWLEVEL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    b"NEWLEVEL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    b"NEWLEVEL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    b"NEWLEVEL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    b"NEWLEVEL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    b"NEWLEVEL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    b"NEWLEVEL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    b"NEWLEVEL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
],
            mapnames_commercial: [
    HUSTR_1.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_2.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_3.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_4.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_5.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_6.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_7.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_8.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_9.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_10.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_11.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_12.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_13.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_14.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_15.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_16.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_17.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_18.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_19.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_20.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_21.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_22.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_23.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_24.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_25.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_26.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_27.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_28.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_29.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_30.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_31.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_32.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_1.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_2.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_3.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_4.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_5.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_6.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_7.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_8.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_9.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_10.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_11.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_12.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_13.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_14.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_15.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_16.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_17.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_18.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_19.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_20.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_21.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_22.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_23.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_24.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_25.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_26.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_27.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_28.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_29.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_30.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_31.as_ptr() as *mut ::core::ffi::c_char,
    PHUSTR_32.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_1.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_2.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_3.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_4.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_5.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_6.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_7.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_8.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_9.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_10.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_11.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_12.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_13.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_14.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_15.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_16.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_17.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_18.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_19.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_20.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_21.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_22.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_23.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_24.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_25.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_26.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_27.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_28.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_29.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_30.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_31.as_ptr() as *mut ::core::ffi::c_char,
    THUSTR_32.as_ptr() as *mut ::core::ffi::c_char,
],
            chatchars: [0; 128],
            head: 0 as ::core::ffi::c_int,
            tail: 0 as ::core::ffi::c_int,
        }
    }
}
