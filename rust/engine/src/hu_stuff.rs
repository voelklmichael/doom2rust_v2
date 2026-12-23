//! Heads-up display: messages, chat and level title (C: hu_stuff.c).
use crate::hu_lib::{
    hu_itext_t, hu_stext_t, hu_textline_t, HUlib_addCharToTextLine, HUlib_addMessageToSText,
    HUlib_drawIText, HUlib_drawSText, HUlib_drawTextLine, HUlib_eraseIText, HUlib_eraseSText,
    HUlib_eraseTextLine, HUlib_initIText, HUlib_initSText, HUlib_initTextLine, HUlib_keyInIText,
    HUlib_resetIText,
};
use crate::overlay::Overlay;
use crate::prelude::*;
use crate::types::*;
use crate::w_wad::{patch_height, PatchH, W_Patch};

use crate::game::GameState;
use crate::s_sound::S_StartSoundNoOrigin;
pub fn HU_Init(g: &mut Overlay) {
    let mut j: i32;
    j = HU_FONTSTART;
    for i in 0..HU_FONTSIZE {
        let buffer_s: String = ::alloc::format!("STCFN{:03}", j);
        j += 1;
        g.ui.hud.hu_font[i as usize] = W_Patch(&g.w_wad, &buffer_s);
    }
}
pub fn HU_Stop(g: &mut Overlay) {
    g.ui.hud.headsupactive = false;
}
pub fn HU_Start(g: &mut Overlay) {
    let _i: i32 = 0;
    let mut s: &str;
    if g.ui.hud.headsupactive {
        HU_Stop(g);
    }
    g.ui.hud.plr = g.rules.consoleplayer;
    g.ui.hud.message_on = false;
    g.ui.hud.message_dontfuckwithme = false;
    g.ui.hud.message_nottobefuckedwith = false;
    g.ui.hud.chat_on = false;
    let font_h = patch_height(&g.w_wad, g.ui.hud.hu_font[0]);
    HUlib_initSText(
        &mut g.ui.hud.w_message,
        HU_MSGX,
        HU_MSGY,
        HU_MSGHEIGHT,
        font_h,
        HU_FONTSTART,
    );
    HUlib_initTextLine(&mut g.ui.hud.w_title, HU_TITLEX, 167 - font_h, HU_FONTSTART);
    match if g.doomstat.gamemission == pack_chex {
        doom
    } else if g.doomstat.gamemission == pack_hacx {
        doom2
    } else {
        g.doomstat.gamemission
    } {
        doom => {
            s = MAPNAMES[((g.rules.gameepisode - 1) * 9 + g.rules.gamemap - 1) as usize];
        }
        doom2 => {
            s = MAPNAMES_COMMERCIAL[(g.rules.gamemap - 1) as usize];
        }
        pack_plut => {
            s = MAPNAMES_COMMERCIAL[(g.rules.gamemap - 1 + 32) as usize];
        }
        pack_tnt => {
            s = MAPNAMES_COMMERCIAL[(g.rules.gamemap - 1 + 64) as usize];
        }
        _ => {
            s = "Unknown level";
        }
    }
    if g.doomstat.gameversion == exe_chex {
        s = MAPNAMES[(g.rules.gamemap - 1) as usize];
    }
    for b in s.bytes() {
        HUlib_addCharToTextLine(&mut g.ui.hud.w_title, b);
    }
    HUlib_initIText(
        &mut g.ui.hud.w_chat,
        HU_INPUTX,
        HU_MSGY + HU_MSGHEIGHT * (font_h + 1),
        HU_FONTSTART,
    );
    for w in g.ui.hud.w_inputbuffer.iter_mut().take(MAXPLAYERS) {
        HUlib_initIText(w, 0, 0, 0);
    }
    g.ui.hud.headsupactive = true;
}
pub fn HU_Drawer(g: &mut Overlay) {
    let msg_on = g.ui.hud.message_on;
    let chat_on = g.ui.hud.chat_on;
    let w = ::core::mem::take(&mut g.ui.hud.w_message);
    HUlib_drawSText(g, &w, msg_on);
    g.ui.hud.w_message = w;
    let w = ::core::mem::take(&mut g.ui.hud.w_chat);
    HUlib_drawIText(g, &w, chat_on);
    g.ui.hud.w_chat = w;
    if g.ui.automap.automapactive {
        let w = ::core::mem::take(&mut g.ui.hud.w_title);
        HUlib_drawTextLine(g, &w, false);
        g.ui.hud.w_title = w;
    }
}
pub fn HU_Erase(g: &mut GameState) {
    let msg_on = g.ui.hud.message_on;
    let chat_on = g.ui.hud.chat_on;
    let mut w = ::core::mem::take(&mut g.ui.hud.w_message);
    HUlib_eraseSText(g, &mut w, msg_on);
    g.ui.hud.w_message = w;
    let mut w = ::core::mem::take(&mut g.ui.hud.w_chat);
    HUlib_eraseIText(g, &mut w, chat_on);
    g.ui.hud.w_chat = w;
    let mut w = ::core::mem::take(&mut g.ui.hud.w_title);
    HUlib_eraseTextLine(g, &mut w);
    g.ui.hud.w_title = w;
}
pub fn HU_Ticker(g: &mut Overlay) {
    let mut rc: i32;
    let mut c: u8;
    if g.ui.hud.message_counter != 0 && {
        g.ui.hud.message_counter -= 1;
        g.ui.hud.message_counter == 0
    } {
        g.ui.hud.message_on = false;
        g.ui.hud.message_nottobefuckedwith = false;
    }
    if (g.ui.menu.showMessages != 0 || g.ui.hud.message_dontfuckwithme)
        && (g.world.roster.players[g.ui.hud.plr].message.is_some()
            && !g.ui.hud.message_nottobefuckedwith
            || g.world.roster.players[g.ui.hud.plr].message.is_some()
                && g.ui.hud.message_dontfuckwithme)
    {
        HUlib_addMessageToSText(
            &mut g.ui.hud.w_message,
            None,
            g.world.roster.players[g.ui.hud.plr].message.unwrap_or(""),
        );
        g.world.roster.players[g.ui.hud.plr].message = None;
        g.ui.hud.message_on = true;
        g.ui.hud.message_counter = HU_MSGTIMEOUT;
        g.ui.hud.message_nottobefuckedwith = g.ui.hud.message_dontfuckwithme;
        g.ui.hud.message_dontfuckwithme = false;
    }
    if g.rules.netgame {
        for i in 0..MAXPLAYERS {
            if !(!g.world.roster.playeringame[i]) && i != g.rules.consoleplayer && {
                c = g.world.roster.players[i].cmd.chatchar;
                c != 0
            } {
                if c <= HU_BROADCAST {
                    g.ui.hud.chat_dest[i] = c;
                } else {
                    rc = HUlib_keyInIText(&mut g.ui.hud.w_inputbuffer[i], c) as i32;
                    if rc != 0 && c == KEY_ENTER {
                        if !g.ui.hud.w_inputbuffer[i].l.l.is_empty()
                            && (g.ui.hud.chat_dest[i] as usize == g.rules.consoleplayer + 1
                                || g.ui.hud.chat_dest[i] == HU_BROADCAST)
                        {
                            HUlib_addMessageToSText(
                                &mut g.ui.hud.w_message,
                                Some(PLAYER_NAMES[i]),
                                &String::from_utf8_lossy(&g.ui.hud.w_inputbuffer[i].l.l),
                            );
                            g.ui.hud.message_nottobefuckedwith = true;
                            g.ui.hud.message_on = true;
                            g.ui.hud.message_counter = HU_MSGTIMEOUT;
                            if g.doomstat.gamemode == commercial {
                                S_StartSoundNoOrigin(g, sfx_radio);
                            } else {
                                S_StartSoundNoOrigin(g, sfx_tink);
                            }
                        }
                        HUlib_resetIText(&mut g.ui.hud.w_inputbuffer[i]);
                    }
                }
                g.world.roster.players[i].cmd.chatchar = 0 as byte;
            }
        }
    }
}
pub fn HU_queueChatChar(g: &mut Overlay, c: u8) {
    if (g.ui.hud.head + 1) & (QUEUESIZE - 1) == g.ui.hud.tail {
        g.world.roster.players[g.ui.hud.plr].message = Some("[Message unsent]");
    } else {
        g.ui.hud.chatchars[g.ui.hud.head as usize] = c;
        g.ui.hud.head = (g.ui.hud.head + 1) & (QUEUESIZE - 1);
    };
}
pub fn HU_dequeueChatChar(g: &mut Overlay) -> u8 {
    let c: u8;
    if g.ui.hud.head != g.ui.hud.tail {
        c = g.ui.hud.chatchars[g.ui.hud.tail as usize];
        g.ui.hud.tail = (g.ui.hud.tail + 1) & (QUEUESIZE - 1);
    } else {
        c = 0;
    }
    c
}
pub fn HU_Responder(g: &mut GameState, ev: &Event) -> bool {
    let mut eatkey: bool = false;
    let c: u8;
    let mut numplayers: i32;
    numplayers = 0;
    for i in 0..MAXPLAYERS {
        numplayers = numplayers.wrapping_add(g.world.roster.playeringame[i] as i32);
    }
    let (key, pressed) = match *ev {
        Event::KeyDown { key, .. } => (key, true),
        Event::KeyUp { key } => (key, false),
        _ => return false,
    };
    if key == KEY_RSHIFT {
        return false;
    } else if key == KEY_RALT || key == KEY_LALT {
        g.ui.hud.altdown = pressed;
        return false;
    }
    let Event::KeyDown { typed, .. } = *ev else {
        return false;
    };
    if !g.ui.hud.chat_on {
        if key == crate::m_controls::KEY_MESSAGE_REFRESH {
            g.ui.hud.message_on = true;
            g.ui.hud.message_counter = HU_MSGTIMEOUT;
            eatkey = true;
        } else if g.rules.netgame && typed == crate::m_controls::KEY_MULTI_MSG {
            g.ui.hud.chat_on = true;
            eatkey = g.ui.hud.chat_on;
            HUlib_resetIText(&mut g.ui.hud.w_chat);
            HU_queueChatChar(&mut g.overlay(), HU_BROADCAST);
        } else if g.rules.netgame && numplayers > 2 {
            for i in 0..MAXPLAYERS {
                if typed == g.m_controls.key_multi_msgplayer[i] {
                    if g.world.roster.playeringame[i] && i != g.rules.consoleplayer {
                        g.ui.hud.chat_on = true;
                        eatkey = g.ui.hud.chat_on;
                        HUlib_resetIText(&mut g.ui.hud.w_chat);
                        HU_queueChatChar(&mut g.overlay(), (i + 1) as u8);
                        break;
                    } else if i == g.rules.consoleplayer {
                        g.ui.hud.num_nobrainers += 1;
                        if g.ui.hud.num_nobrainers < 3 {
                            g.world.roster.players[g.ui.hud.plr].message =
                                Some("You mumble to yourself");
                        } else if g.ui.hud.num_nobrainers < 6 {
                            g.world.roster.players[g.ui.hud.plr].message = Some("Who's there?");
                        } else if g.ui.hud.num_nobrainers < 9 {
                            g.world.roster.players[g.ui.hud.plr].message =
                                Some("You scare yourself");
                        } else if g.ui.hud.num_nobrainers < 32 {
                            g.world.roster.players[g.ui.hud.plr].message =
                                Some("You start to rave");
                        } else {
                            g.world.roster.players[g.ui.hud.plr].message =
                                Some("You've lost it...");
                        }
                    }
                }
            }
        }
    } else if g.ui.hud.altdown {
        c = key.wrapping_sub(b'0');
        if c > 9 {
            return false;
        }
        let macromessage = CHAT_MACROS[c as usize];
        HU_queueChatChar(&mut g.overlay(), KEY_ENTER);
        for b in macromessage.bytes() {
            HU_queueChatChar(&mut g.overlay(), b);
        }
        HU_queueChatChar(&mut g.overlay(), KEY_ENTER);
        g.ui.hud.chat_on = false;
        let m = CHAT_MACROS[c as usize];
        g.world.roster.players[g.ui.hud.plr].message =
            Some(crate::cstr::intern(g, crate::cstr::trunc(m, 80)));
        eatkey = true;
    } else {
        c = typed;
        eatkey = HUlib_keyInIText(&mut g.ui.hud.w_chat, c);
        if eatkey {
            HU_queueChatChar(&mut g.overlay(), c);
        }
        if c == KEY_ENTER {
            g.ui.hud.chat_on = false;
            if !g.ui.hud.w_chat.l.l.is_empty() {
                let typed = String::from_utf8_lossy(&g.ui.hud.w_chat.l.l).into_owned();
                let typed = typed.as_str();
                g.world.roster.players[g.ui.hud.plr].message =
                    Some(crate::cstr::intern(g, crate::cstr::trunc(typed, 80)));
            }
        } else if c == KEY_ESCAPE {
            g.ui.hud.chat_on = false;
        }
    }
    eatkey
}

pub struct HuStuffState {
    num_nobrainers: i32,
    altdown: bool,

    #[allow(dead_code)] // multiplayer chat, not wired up yet
    chat_char: i8,
    plr: usize,
    pub hu_font: [PatchH; 63],
    w_title: hu_textline_t,
    pub chat_on: bool,
    w_chat: hu_itext_t,
    chat_dest: [u8; 4],
    w_inputbuffer: [hu_itext_t; 4],
    message_on: bool,
    pub message_dontfuckwithme: bool,
    message_nottobefuckedwith: bool,
    w_message: hu_stext_t,
    message_counter: i32,
    headsupactive: bool,

    chatchars: [u8; 128],
    head: i32,
    tail: i32,
}
const HU_EMPTY_ITEXT: hu_itext_t = hu_itext_t::new();
impl HuStuffState {
    pub const fn new() -> Self {
        Self {
            num_nobrainers: 0,
            altdown: false,

            chat_char: 0,
            plr: 0,
            hu_font: [PatchH::NONE; 63],
            w_title: hu_textline_t::new(),
            chat_on: false,
            w_chat: hu_itext_t::new(),
            chat_dest: [0; 4],
            w_inputbuffer: [HU_EMPTY_ITEXT; 4],
            message_on: false,
            message_dontfuckwithme: false,
            message_nottobefuckedwith: false,
            w_message: hu_stext_t::new(),
            message_counter: 0,
            headsupactive: false,

            chatchars: [0; 128],
            head: 0,
            tail: 0,
        }
    }
}

pub static CHAT_MACROS: [&'static str; 10] = [
    HUSTR_CHATMACRO0,
    HUSTR_CHATMACRO1,
    HUSTR_CHATMACRO2,
    HUSTR_CHATMACRO3,
    HUSTR_CHATMACRO4,
    HUSTR_CHATMACRO5,
    HUSTR_CHATMACRO6,
    HUSTR_CHATMACRO7,
    HUSTR_CHATMACRO8,
    HUSTR_CHATMACRO9,
];
pub static PLAYER_NAMES: [&'static str; 4] = [
    HUSTR_PLRGREEN,
    HUSTR_PLRINDIGO,
    HUSTR_PLRBROWN,
    HUSTR_PLRRED,
];
pub static MAPNAMES: [&'static str; 45] = [
    HUSTR_E1M1, HUSTR_E1M2, HUSTR_E1M3, HUSTR_E1M4, HUSTR_E1M5, HUSTR_E1M6, HUSTR_E1M7, HUSTR_E1M8,
    HUSTR_E1M9, HUSTR_E2M1, HUSTR_E2M2, HUSTR_E2M3, HUSTR_E2M4, HUSTR_E2M5, HUSTR_E2M6, HUSTR_E2M7,
    HUSTR_E2M8, HUSTR_E2M9, HUSTR_E3M1, HUSTR_E3M2, HUSTR_E3M3, HUSTR_E3M4, HUSTR_E3M5, HUSTR_E3M6,
    HUSTR_E3M7, HUSTR_E3M8, HUSTR_E3M9, HUSTR_E4M1, HUSTR_E4M2, HUSTR_E4M3, HUSTR_E4M4, HUSTR_E4M5,
    HUSTR_E4M6, HUSTR_E4M7, HUSTR_E4M8, HUSTR_E4M9, "NEWLEVEL", "NEWLEVEL", "NEWLEVEL", "NEWLEVEL",
    "NEWLEVEL", "NEWLEVEL", "NEWLEVEL", "NEWLEVEL", "NEWLEVEL",
];
pub static MAPNAMES_COMMERCIAL: [&'static str; 96] = [
    HUSTR_1, HUSTR_2, HUSTR_3, HUSTR_4, HUSTR_5, HUSTR_6, HUSTR_7, HUSTR_8, HUSTR_9, HUSTR_10,
    HUSTR_11, HUSTR_12, HUSTR_13, HUSTR_14, HUSTR_15, HUSTR_16, HUSTR_17, HUSTR_18, HUSTR_19,
    HUSTR_20, HUSTR_21, HUSTR_22, HUSTR_23, HUSTR_24, HUSTR_25, HUSTR_26, HUSTR_27, HUSTR_28,
    HUSTR_29, HUSTR_30, HUSTR_31, HUSTR_32, PHUSTR_1, PHUSTR_2, PHUSTR_3, PHUSTR_4, PHUSTR_5,
    PHUSTR_6, PHUSTR_7, PHUSTR_8, PHUSTR_9, PHUSTR_10, PHUSTR_11, PHUSTR_12, PHUSTR_13, PHUSTR_14,
    PHUSTR_15, PHUSTR_16, PHUSTR_17, PHUSTR_18, PHUSTR_19, PHUSTR_20, PHUSTR_21, PHUSTR_22,
    PHUSTR_23, PHUSTR_24, PHUSTR_25, PHUSTR_26, PHUSTR_27, PHUSTR_28, PHUSTR_29, PHUSTR_30,
    PHUSTR_31, PHUSTR_32, THUSTR_1, THUSTR_2, THUSTR_3, THUSTR_4, THUSTR_5, THUSTR_6, THUSTR_7,
    THUSTR_8, THUSTR_9, THUSTR_10, THUSTR_11, THUSTR_12, THUSTR_13, THUSTR_14, THUSTR_15,
    THUSTR_16, THUSTR_17, THUSTR_18, THUSTR_19, THUSTR_20, THUSTR_21, THUSTR_22, THUSTR_23,
    THUSTR_24, THUSTR_25, THUSTR_26, THUSTR_27, THUSTR_28, THUSTR_29, THUSTR_30, THUSTR_31,
    THUSTR_32,
];
