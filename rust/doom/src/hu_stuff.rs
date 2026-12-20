use crate::types::*;
use crate::src::hu_lib::{HUlib_addCharToTextLine, HUlib_addMessageToSText, HUlib_drawIText, HUlib_drawSText, HUlib_drawTextLine, HUlib_eraseIText, HUlib_eraseSText, HUlib_eraseTextLine, HUlib_initIText, HUlib_initSText, HUlib_initTextLine, HUlib_keyInIText, HUlib_resetIText};
use crate::src::m_misc::{M_StringCopy};
use crate::src::s_sound::{S_StartSound};
use crate::src::w_wad::{W_CacheLumpName};
use crate::src::game::{GameState};
pub const KEY_ENTER: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn HU_Init(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut buffer: [::core::ffi::c_char; 9] = [0; 9];
    j = HU_FONTSTART;
    i = 0 as ::core::ffi::c_int;
    while i < HU_FONTSIZE {
        let fresh0 = j;
        j = j + 1;
        crate::src::m_misc::M_snprintf_str(&raw mut buffer as *mut ::core::ffi::c_char, 9 as size_t, &::std::format!("STCFN{:03}", fresh0));
        g.hu_stuff.hu_font[i as usize] = W_CacheLumpName(g, crate::src::cstr::as_str(&raw mut buffer as *mut ::core::ffi::c_char), PU_STATIC as ::core::ffi::c_int) as *mut patch_t;
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn HU_Stop(g: &mut GameState) {
    g.hu_stuff.headsupactive = false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn HU_Start(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    let mut s: &str = "";
    if g.hu_stuff.headsupactive != 0 {
        HU_Stop(g);
    }
    g.hu_stuff.plr = (&raw mut g.g_game.players as *mut player_t).offset(g.g_game.consoleplayer as isize) as *mut player_t;
    g.hu_stuff.message_on = false_0 as boolean;
    g.hu_stuff.message_dontfuckwithme = false_0 as boolean;
    g.hu_stuff.message_nottobefuckedwith = false_0 as boolean;
    g.hu_stuff.chat_on = false_0 as boolean;
    HUlib_initSText(
        &raw mut g.hu_stuff.w_message,
        HU_MSGX,
        HU_MSGY,
        HU_MSGHEIGHT,
        &raw mut g.hu_stuff.hu_font as *mut *mut patch_t,
        HU_FONTSTART,
        &raw mut g.hu_stuff.message_on,
    );
    HUlib_initTextLine(
        &raw mut g.hu_stuff.w_title,
        HU_TITLEX,
        167 as ::core::ffi::c_int
            - (*g.hu_stuff.hu_font[0 as ::core::ffi::c_int as usize]).height as ::core::ffi::c_int,
        &raw mut g.hu_stuff.hu_font as *mut *mut patch_t,
        HU_FONTSTART,
    );
    match if g.doomstat.gamemission as ::core::ffi::c_uint
        == pack_chex as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        doom as ::core::ffi::c_int as ::core::ffi::c_uint
    } else if g.doomstat.gamemission as ::core::ffi::c_uint
        == pack_hacx as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        doom2 as ::core::ffi::c_int as ::core::ffi::c_uint
    } else {
        g.doomstat.gamemission as ::core::ffi::c_uint
    } {
        0 => {
            s = g.hu_stuff.mapnames[((g.g_game.gameepisode - 1 as ::core::ffi::c_int) * 9 as ::core::ffi::c_int
                + g.g_game.gamemap
                - 1 as ::core::ffi::c_int) as usize];
        }
        1 => {
            s = g.hu_stuff.mapnames_commercial[(g.g_game.gamemap - 1 as ::core::ffi::c_int) as usize];
        }
        3 => {
            s = g.hu_stuff.mapnames_commercial
                [(g.g_game.gamemap - 1 as ::core::ffi::c_int + 32 as ::core::ffi::c_int) as usize];
        }
        2 => {
            s = g.hu_stuff.mapnames_commercial
                [(g.g_game.gamemap - 1 as ::core::ffi::c_int + 64 as ::core::ffi::c_int) as usize];
        }
        _ => {
            s = "Unknown level";
        }
    }
    if g.doomstat.gameversion as ::core::ffi::c_uint == exe_chex as ::core::ffi::c_int as ::core::ffi::c_uint {
        s = g.hu_stuff.mapnames[(g.g_game.gamemap - 1 as ::core::ffi::c_int) as usize];
    }
    for b in s.bytes() {
        HUlib_addCharToTextLine(&raw mut g.hu_stuff.w_title, b as ::core::ffi::c_char);
    }
    HUlib_initIText(
        &raw mut g.hu_stuff.w_chat,
        HU_INPUTX,
        HU_MSGY
            + HU_MSGHEIGHT
                * ((*g.hu_stuff.hu_font[0 as ::core::ffi::c_int as usize]).height as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int),
        &raw mut g.hu_stuff.hu_font as *mut *mut patch_t,
        HU_FONTSTART,
        &raw mut g.hu_stuff.chat_on,
    );
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        HUlib_initIText(
            (&raw mut g.hu_stuff.w_inputbuffer as *mut hu_itext_t).offset(i as isize) as *mut hu_itext_t,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<*mut patch_t>(),
            0 as ::core::ffi::c_int,
            &raw mut g.hu_stuff.always_off,
        );
        i += 1;
    }
    g.hu_stuff.headsupactive = true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn HU_Drawer(g: &mut GameState) {
    HUlib_drawSText(g.alias(), &raw mut g.hu_stuff.w_message);
    HUlib_drawIText(g.alias(), &raw mut g.hu_stuff.w_chat);
    if g.am_map.automapactive != 0 {
        HUlib_drawTextLine(g.alias(), &raw mut g.hu_stuff.w_title, false_0 as boolean);
    }
}
#[no_mangle]
pub unsafe extern "C" fn HU_Erase(g: &mut GameState) {
    HUlib_eraseSText(g.alias(), &raw mut g.hu_stuff.w_message);
    HUlib_eraseIText(g.alias(), &raw mut g.hu_stuff.w_chat);
    HUlib_eraseTextLine(g.alias(), &raw mut g.hu_stuff.w_title);
}
#[no_mangle]
pub unsafe extern "C" fn HU_Ticker(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    let mut rc: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_char = 0;
    if g.hu_stuff.message_counter != 0 && {
        g.hu_stuff.message_counter -= 1;
        g.hu_stuff.message_counter == 0
    } {
        g.hu_stuff.message_on = false_0 as boolean;
        g.hu_stuff.message_nottobefuckedwith = false_0 as boolean;
    }
    if g.m_menu.showMessages != 0 || g.hu_stuff.message_dontfuckwithme != 0 {
        if !(*g.hu_stuff.plr).message.is_null() && g.hu_stuff.message_nottobefuckedwith == 0
            || !(*g.hu_stuff.plr).message.is_null() && g.hu_stuff.message_dontfuckwithme != 0
        {
            HUlib_addMessageToSText(
                &raw mut g.hu_stuff.w_message,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                (*g.hu_stuff.plr).message,
            );
            (*g.hu_stuff.plr).message = ::core::ptr::null_mut::<::core::ffi::c_char>();
            g.hu_stuff.message_on = true_0 as boolean;
            g.hu_stuff.message_counter = HU_MSGTIMEOUT;
            g.hu_stuff.message_nottobefuckedwith = g.hu_stuff.message_dontfuckwithme;
            g.hu_stuff.message_dontfuckwithme = 0 as boolean;
        }
    }
    if g.g_game.netgame != 0 {
        i = 0 as ::core::ffi::c_int;
        while i < MAXPLAYERS {
            if !(g.g_game.playeringame[i as usize] == 0) {
                if i != g.g_game.consoleplayer && {
                    c = g.g_game.players[i as usize].cmd.chatchar as ::core::ffi::c_char;
                    c as ::core::ffi::c_int != 0
                } {
                    if c as ::core::ffi::c_int <= HU_BROADCAST {
                        g.hu_stuff.chat_dest[i as usize] = c;
                    } else {
                        rc = HUlib_keyInIText(
                            (&raw mut g.hu_stuff.w_inputbuffer as *mut hu_itext_t).offset(i as isize)
                                as *mut hu_itext_t,
                            c as ::core::ffi::c_uchar,
                        ) as ::core::ffi::c_int;
                        if rc != 0 && c as ::core::ffi::c_int == KEY_ENTER {
                            if g.hu_stuff.w_inputbuffer[i as usize].l.len != 0
                                && (g.hu_stuff.chat_dest[i as usize] as ::core::ffi::c_int
                                    == g.g_game.consoleplayer + 1 as ::core::ffi::c_int
                                    || g.hu_stuff.chat_dest[i as usize] as ::core::ffi::c_int == HU_BROADCAST)
                            {
                                HUlib_addMessageToSText(
                                    &raw mut g.hu_stuff.w_message,
                                    g.hu_stuff.player_names[i as usize],
                                    &raw mut (*(&raw mut g.hu_stuff.w_inputbuffer as *mut hu_itext_t)
                                        .offset(i as isize))
                                    .l
                                    .l
                                        as *mut ::core::ffi::c_char,
                                );
                                g.hu_stuff.message_nottobefuckedwith = true_0 as boolean;
                                g.hu_stuff.message_on = true_0 as boolean;
                                g.hu_stuff.message_counter = HU_MSGTIMEOUT;
                                if g.doomstat.gamemode as ::core::ffi::c_uint
                                    == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
                                {
                                    S_StartSound(g, 
                                        ::core::ptr::null_mut::<::core::ffi::c_void>(),
                                        sfx_radio as ::core::ffi::c_int,
                                    );
                                } else {
                                    S_StartSound(g, 
                                        ::core::ptr::null_mut::<::core::ffi::c_void>(),
                                        sfx_tink as ::core::ffi::c_int,
                                    );
                                }
                            }
                            HUlib_resetIText(
                                (&raw mut g.hu_stuff.w_inputbuffer as *mut hu_itext_t).offset(i as isize)
                                    as *mut hu_itext_t,
                            );
                        }
                    }
                    g.g_game.players[i as usize].cmd.chatchar = 0 as byte;
                }
            }
            i += 1;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn HU_queueChatChar(g: &mut GameState, mut c: ::core::ffi::c_char) {
    if g.hu_stuff.head + 1 as ::core::ffi::c_int & QUEUESIZE - 1 as ::core::ffi::c_int == g.hu_stuff.tail {
        (*g.hu_stuff.plr).message = b"[Message unsent]\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    } else {
        g.hu_stuff.chatchars[g.hu_stuff.head as usize] = c;
        g.hu_stuff.head = g.hu_stuff.head + 1 as ::core::ffi::c_int & QUEUESIZE - 1 as ::core::ffi::c_int;
    };
}
#[no_mangle]
pub unsafe extern "C" fn HU_dequeueChatChar(g: &mut GameState) -> ::core::ffi::c_char {
    let mut c: ::core::ffi::c_char = 0;
    if g.hu_stuff.head != g.hu_stuff.tail {
        c = g.hu_stuff.chatchars[g.hu_stuff.tail as usize];
        g.hu_stuff.tail = g.hu_stuff.tail + 1 as ::core::ffi::c_int & QUEUESIZE - 1 as ::core::ffi::c_int;
    } else {
        c = 0 as ::core::ffi::c_char;
    }
    return c;
}
#[no_mangle]
pub unsafe extern "C" fn HU_Responder(g: &mut GameState, mut ev: *mut event_t) -> boolean {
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
        numplayers = (numplayers as boolean).wrapping_add(g.g_game.playeringame[i as usize])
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
    if g.hu_stuff.chat_on == 0 {
        if (*ev).data1 == g.m_controls.key_message_refresh {
            g.hu_stuff.message_on = true_0 as boolean;
            g.hu_stuff.message_counter = HU_MSGTIMEOUT;
            eatkey = true_0 as boolean;
        } else if g.g_game.netgame != 0 && (*ev).data2 == g.m_controls.key_multi_msg {
            g.hu_stuff.chat_on = true_0 as boolean;
            eatkey = g.hu_stuff.chat_on;
            HUlib_resetIText(&raw mut g.hu_stuff.w_chat);
            HU_queueChatChar(g, HU_BROADCAST as ::core::ffi::c_char);
        } else if g.g_game.netgame != 0 && numplayers > 2 as ::core::ffi::c_int {
            i = 0 as ::core::ffi::c_int;
            while i < MAXPLAYERS {
                if (*ev).data2 == g.m_controls.key_multi_msgplayer[i as usize] {
                    if g.g_game.playeringame[i as usize] != 0 && i != g.g_game.consoleplayer {
                        g.hu_stuff.chat_on = true_0 as boolean;
                        eatkey = g.hu_stuff.chat_on;
                        HUlib_resetIText(&raw mut g.hu_stuff.w_chat);
                        HU_queueChatChar(g, (i + 1 as ::core::ffi::c_int) as ::core::ffi::c_char);
                        break;
                    } else if i == g.g_game.consoleplayer {
                        num_nobrainers += 1;
                        if num_nobrainers < 3 as ::core::ffi::c_int {
                            (*g.hu_stuff.plr).message = b"You mumble to yourself\0" as *const u8
                                as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                        } else if num_nobrainers < 6 as ::core::ffi::c_int {
                            (*g.hu_stuff.plr).message = b"Who's there?\0" as *const u8
                                as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                        } else if num_nobrainers < 9 as ::core::ffi::c_int {
                            (*g.hu_stuff.plr).message = b"You scare yourself\0" as *const u8
                                as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                        } else if num_nobrainers < 32 as ::core::ffi::c_int {
                            (*g.hu_stuff.plr).message = b"You start to rave\0" as *const u8
                                as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                        } else {
                            (*g.hu_stuff.plr).message = b"You've lost it...\0" as *const u8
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
        macromessage = g.hu_stuff.chat_macros[c as usize];
        HU_queueChatChar(g, KEY_ENTER as ::core::ffi::c_char);
        while *macromessage != 0 {
            let fresh2 = macromessage;
            macromessage = macromessage.offset(1);
            HU_queueChatChar(g, *fresh2);
        }
        HU_queueChatChar(g, KEY_ENTER as ::core::ffi::c_char);
        g.hu_stuff.chat_on = false_0 as boolean;
        M_StringCopy(
            &raw mut lastmessage as *mut ::core::ffi::c_char,
            g.hu_stuff.chat_macros[c as usize],
            ::core::mem::size_of::<[::core::ffi::c_char; 81]>() as size_t,
        );
        (*g.hu_stuff.plr).message = &raw mut lastmessage as *mut ::core::ffi::c_char;
        eatkey = true_0 as boolean;
    } else {
        c = (*ev).data2 as ::core::ffi::c_uchar;
        eatkey = HUlib_keyInIText(&raw mut g.hu_stuff.w_chat, c);
        if eatkey != 0 {
            HU_queueChatChar(g, c as ::core::ffi::c_char);
        }
        if c as ::core::ffi::c_int == KEY_ENTER {
            g.hu_stuff.chat_on = false_0 as boolean;
            if g.hu_stuff.w_chat.l.len != 0 {
                M_StringCopy(
                    &raw mut lastmessage as *mut ::core::ffi::c_char,
                    &raw mut g.hu_stuff.w_chat.l.l as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 81]>() as size_t,
                );
                (*g.hu_stuff.plr).message = &raw mut lastmessage as *mut ::core::ffi::c_char;
            }
        } else if c as ::core::ffi::c_int == KEY_ESCAPE {
            g.hu_stuff.chat_on = false_0 as boolean;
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
    pub mapnames: [&'static str; 45],
    pub mapnames_commercial: [&'static str; 96],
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
    crate::src::cstr::const_str(&HUSTR_E1M1),
    crate::src::cstr::const_str(&HUSTR_E1M2),
    crate::src::cstr::const_str(&HUSTR_E1M3),
    crate::src::cstr::const_str(&HUSTR_E1M4),
    crate::src::cstr::const_str(&HUSTR_E1M5),
    crate::src::cstr::const_str(&HUSTR_E1M6),
    crate::src::cstr::const_str(&HUSTR_E1M7),
    crate::src::cstr::const_str(&HUSTR_E1M8),
    crate::src::cstr::const_str(&HUSTR_E1M9),
    crate::src::cstr::const_str(&HUSTR_E2M1),
    crate::src::cstr::const_str(&HUSTR_E2M2),
    crate::src::cstr::const_str(&HUSTR_E2M3),
    crate::src::cstr::const_str(&HUSTR_E2M4),
    crate::src::cstr::const_str(&HUSTR_E2M5),
    crate::src::cstr::const_str(&HUSTR_E2M6),
    crate::src::cstr::const_str(&HUSTR_E2M7),
    crate::src::cstr::const_str(&HUSTR_E2M8),
    crate::src::cstr::const_str(&HUSTR_E2M9),
    crate::src::cstr::const_str(&HUSTR_E3M1),
    crate::src::cstr::const_str(&HUSTR_E3M2),
    crate::src::cstr::const_str(&HUSTR_E3M3),
    crate::src::cstr::const_str(&HUSTR_E3M4),
    crate::src::cstr::const_str(&HUSTR_E3M5),
    crate::src::cstr::const_str(&HUSTR_E3M6),
    crate::src::cstr::const_str(&HUSTR_E3M7),
    crate::src::cstr::const_str(&HUSTR_E3M8),
    crate::src::cstr::const_str(&HUSTR_E3M9),
    crate::src::cstr::const_str(&HUSTR_E4M1),
    crate::src::cstr::const_str(&HUSTR_E4M2),
    crate::src::cstr::const_str(&HUSTR_E4M3),
    crate::src::cstr::const_str(&HUSTR_E4M4),
    crate::src::cstr::const_str(&HUSTR_E4M5),
    crate::src::cstr::const_str(&HUSTR_E4M6),
    crate::src::cstr::const_str(&HUSTR_E4M7),
    crate::src::cstr::const_str(&HUSTR_E4M8),
    crate::src::cstr::const_str(&HUSTR_E4M9),
    "NEWLEVEL",
    "NEWLEVEL",
    "NEWLEVEL",
    "NEWLEVEL",
    "NEWLEVEL",
    "NEWLEVEL",
    "NEWLEVEL",
    "NEWLEVEL",
    "NEWLEVEL",
],
            mapnames_commercial: [
    crate::src::cstr::const_str(&HUSTR_1),
    crate::src::cstr::const_str(&HUSTR_2),
    crate::src::cstr::const_str(&HUSTR_3),
    crate::src::cstr::const_str(&HUSTR_4),
    crate::src::cstr::const_str(&HUSTR_5),
    crate::src::cstr::const_str(&HUSTR_6),
    crate::src::cstr::const_str(&HUSTR_7),
    crate::src::cstr::const_str(&HUSTR_8),
    crate::src::cstr::const_str(&HUSTR_9),
    crate::src::cstr::const_str(&HUSTR_10),
    crate::src::cstr::const_str(&HUSTR_11),
    crate::src::cstr::const_str(&HUSTR_12),
    crate::src::cstr::const_str(&HUSTR_13),
    crate::src::cstr::const_str(&HUSTR_14),
    crate::src::cstr::const_str(&HUSTR_15),
    crate::src::cstr::const_str(&HUSTR_16),
    crate::src::cstr::const_str(&HUSTR_17),
    crate::src::cstr::const_str(&HUSTR_18),
    crate::src::cstr::const_str(&HUSTR_19),
    crate::src::cstr::const_str(&HUSTR_20),
    crate::src::cstr::const_str(&HUSTR_21),
    crate::src::cstr::const_str(&HUSTR_22),
    crate::src::cstr::const_str(&HUSTR_23),
    crate::src::cstr::const_str(&HUSTR_24),
    crate::src::cstr::const_str(&HUSTR_25),
    crate::src::cstr::const_str(&HUSTR_26),
    crate::src::cstr::const_str(&HUSTR_27),
    crate::src::cstr::const_str(&HUSTR_28),
    crate::src::cstr::const_str(&HUSTR_29),
    crate::src::cstr::const_str(&HUSTR_30),
    crate::src::cstr::const_str(&HUSTR_31),
    crate::src::cstr::const_str(&HUSTR_32),
    crate::src::cstr::const_str(&PHUSTR_1),
    crate::src::cstr::const_str(&PHUSTR_2),
    crate::src::cstr::const_str(&PHUSTR_3),
    crate::src::cstr::const_str(&PHUSTR_4),
    crate::src::cstr::const_str(&PHUSTR_5),
    crate::src::cstr::const_str(&PHUSTR_6),
    crate::src::cstr::const_str(&PHUSTR_7),
    crate::src::cstr::const_str(&PHUSTR_8),
    crate::src::cstr::const_str(&PHUSTR_9),
    crate::src::cstr::const_str(&PHUSTR_10),
    crate::src::cstr::const_str(&PHUSTR_11),
    crate::src::cstr::const_str(&PHUSTR_12),
    crate::src::cstr::const_str(&PHUSTR_13),
    crate::src::cstr::const_str(&PHUSTR_14),
    crate::src::cstr::const_str(&PHUSTR_15),
    crate::src::cstr::const_str(&PHUSTR_16),
    crate::src::cstr::const_str(&PHUSTR_17),
    crate::src::cstr::const_str(&PHUSTR_18),
    crate::src::cstr::const_str(&PHUSTR_19),
    crate::src::cstr::const_str(&PHUSTR_20),
    crate::src::cstr::const_str(&PHUSTR_21),
    crate::src::cstr::const_str(&PHUSTR_22),
    crate::src::cstr::const_str(&PHUSTR_23),
    crate::src::cstr::const_str(&PHUSTR_24),
    crate::src::cstr::const_str(&PHUSTR_25),
    crate::src::cstr::const_str(&PHUSTR_26),
    crate::src::cstr::const_str(&PHUSTR_27),
    crate::src::cstr::const_str(&PHUSTR_28),
    crate::src::cstr::const_str(&PHUSTR_29),
    crate::src::cstr::const_str(&PHUSTR_30),
    crate::src::cstr::const_str(&PHUSTR_31),
    crate::src::cstr::const_str(&PHUSTR_32),
    crate::src::cstr::const_str(&THUSTR_1),
    crate::src::cstr::const_str(&THUSTR_2),
    crate::src::cstr::const_str(&THUSTR_3),
    crate::src::cstr::const_str(&THUSTR_4),
    crate::src::cstr::const_str(&THUSTR_5),
    crate::src::cstr::const_str(&THUSTR_6),
    crate::src::cstr::const_str(&THUSTR_7),
    crate::src::cstr::const_str(&THUSTR_8),
    crate::src::cstr::const_str(&THUSTR_9),
    crate::src::cstr::const_str(&THUSTR_10),
    crate::src::cstr::const_str(&THUSTR_11),
    crate::src::cstr::const_str(&THUSTR_12),
    crate::src::cstr::const_str(&THUSTR_13),
    crate::src::cstr::const_str(&THUSTR_14),
    crate::src::cstr::const_str(&THUSTR_15),
    crate::src::cstr::const_str(&THUSTR_16),
    crate::src::cstr::const_str(&THUSTR_17),
    crate::src::cstr::const_str(&THUSTR_18),
    crate::src::cstr::const_str(&THUSTR_19),
    crate::src::cstr::const_str(&THUSTR_20),
    crate::src::cstr::const_str(&THUSTR_21),
    crate::src::cstr::const_str(&THUSTR_22),
    crate::src::cstr::const_str(&THUSTR_23),
    crate::src::cstr::const_str(&THUSTR_24),
    crate::src::cstr::const_str(&THUSTR_25),
    crate::src::cstr::const_str(&THUSTR_26),
    crate::src::cstr::const_str(&THUSTR_27),
    crate::src::cstr::const_str(&THUSTR_28),
    crate::src::cstr::const_str(&THUSTR_29),
    crate::src::cstr::const_str(&THUSTR_30),
    crate::src::cstr::const_str(&THUSTR_31),
    crate::src::cstr::const_str(&THUSTR_32),
],
            chatchars: [0; 128],
            head: 0 as ::core::ffi::c_int,
            tail: 0 as ::core::ffi::c_int,
        }
    }
}
