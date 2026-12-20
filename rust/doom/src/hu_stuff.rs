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
        if (*g.hu_stuff.plr).message.is_some() && g.hu_stuff.message_nottobefuckedwith == 0
            || (*g.hu_stuff.plr).message.is_some() && g.hu_stuff.message_dontfuckwithme != 0
        {
            let msg = ::std::ffi::CString::new((*g.hu_stuff.plr).message.unwrap_or("")).unwrap_or_default();
            HUlib_addMessageToSText(
                &raw mut g.hu_stuff.w_message,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                msg.as_ptr() as *mut ::core::ffi::c_char,
            );
            (*g.hu_stuff.plr).message = None;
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
        (*g.hu_stuff.plr).message = Some("[Message unsent]");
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
                            (*g.hu_stuff.plr).message = Some("You mumble to yourself");
                        } else if num_nobrainers < 6 as ::core::ffi::c_int {
                            (*g.hu_stuff.plr).message = Some("Who's there?");
                        } else if num_nobrainers < 9 as ::core::ffi::c_int {
                            (*g.hu_stuff.plr).message = Some("You scare yourself");
                        } else if num_nobrainers < 32 as ::core::ffi::c_int {
                            (*g.hu_stuff.plr).message = Some("You start to rave");
                        } else {
                            (*g.hu_stuff.plr).message = Some("You've lost it...");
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
        (*g.hu_stuff.plr).message = Some(crate::src::cstr::as_str(&raw mut lastmessage as *mut ::core::ffi::c_char));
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
                (*g.hu_stuff.plr).message = Some(crate::src::cstr::as_str(&raw mut lastmessage as *mut ::core::ffi::c_char));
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
    HUSTR_E1M1,
    HUSTR_E1M2,
    HUSTR_E1M3,
    HUSTR_E1M4,
    HUSTR_E1M5,
    HUSTR_E1M6,
    HUSTR_E1M7,
    HUSTR_E1M8,
    HUSTR_E1M9,
    HUSTR_E2M1,
    HUSTR_E2M2,
    HUSTR_E2M3,
    HUSTR_E2M4,
    HUSTR_E2M5,
    HUSTR_E2M6,
    HUSTR_E2M7,
    HUSTR_E2M8,
    HUSTR_E2M9,
    HUSTR_E3M1,
    HUSTR_E3M2,
    HUSTR_E3M3,
    HUSTR_E3M4,
    HUSTR_E3M5,
    HUSTR_E3M6,
    HUSTR_E3M7,
    HUSTR_E3M8,
    HUSTR_E3M9,
    HUSTR_E4M1,
    HUSTR_E4M2,
    HUSTR_E4M3,
    HUSTR_E4M4,
    HUSTR_E4M5,
    HUSTR_E4M6,
    HUSTR_E4M7,
    HUSTR_E4M8,
    HUSTR_E4M9,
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
    HUSTR_1,
    HUSTR_2,
    HUSTR_3,
    HUSTR_4,
    HUSTR_5,
    HUSTR_6,
    HUSTR_7,
    HUSTR_8,
    HUSTR_9,
    HUSTR_10,
    HUSTR_11,
    HUSTR_12,
    HUSTR_13,
    HUSTR_14,
    HUSTR_15,
    HUSTR_16,
    HUSTR_17,
    HUSTR_18,
    HUSTR_19,
    HUSTR_20,
    HUSTR_21,
    HUSTR_22,
    HUSTR_23,
    HUSTR_24,
    HUSTR_25,
    HUSTR_26,
    HUSTR_27,
    HUSTR_28,
    HUSTR_29,
    HUSTR_30,
    HUSTR_31,
    HUSTR_32,
    PHUSTR_1,
    PHUSTR_2,
    PHUSTR_3,
    PHUSTR_4,
    PHUSTR_5,
    PHUSTR_6,
    PHUSTR_7,
    PHUSTR_8,
    PHUSTR_9,
    PHUSTR_10,
    PHUSTR_11,
    PHUSTR_12,
    PHUSTR_13,
    PHUSTR_14,
    PHUSTR_15,
    PHUSTR_16,
    PHUSTR_17,
    PHUSTR_18,
    PHUSTR_19,
    PHUSTR_20,
    PHUSTR_21,
    PHUSTR_22,
    PHUSTR_23,
    PHUSTR_24,
    PHUSTR_25,
    PHUSTR_26,
    PHUSTR_27,
    PHUSTR_28,
    PHUSTR_29,
    PHUSTR_30,
    PHUSTR_31,
    PHUSTR_32,
    THUSTR_1,
    THUSTR_2,
    THUSTR_3,
    THUSTR_4,
    THUSTR_5,
    THUSTR_6,
    THUSTR_7,
    THUSTR_8,
    THUSTR_9,
    THUSTR_10,
    THUSTR_11,
    THUSTR_12,
    THUSTR_13,
    THUSTR_14,
    THUSTR_15,
    THUSTR_16,
    THUSTR_17,
    THUSTR_18,
    THUSTR_19,
    THUSTR_20,
    THUSTR_21,
    THUSTR_22,
    THUSTR_23,
    THUSTR_24,
    THUSTR_25,
    THUSTR_26,
    THUSTR_27,
    THUSTR_28,
    THUSTR_29,
    THUSTR_30,
    THUSTR_31,
    THUSTR_32,
],
            chatchars: [0; 128],
            head: 0 as ::core::ffi::c_int,
            tail: 0 as ::core::ffi::c_int,
        }
    }
}
