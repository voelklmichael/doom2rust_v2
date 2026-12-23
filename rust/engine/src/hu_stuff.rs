//! Heads-up display: messages, chat and level title (C: hu_stuff.c).
use crate::hu_lib::{
    add_char_to_text_line, add_message_to_s_text, draw_i_text, draw_s_text, draw_text_line,
    erase_i_text, erase_s_text, erase_text_line, init_i_text, init_s_text, init_text_line,
    key_in_i_text, reset_i_text, HuItext, HuStext, HuTextline,
};
use crate::overlay::Overlay;
use crate::prelude::*;
use crate::types::*;
use crate::w_wad::{patch_height, w_patch, PatchH};

use crate::game::GameState;
use crate::s_sound::start_sound_no_origin;
pub fn hu_init(g: &mut Overlay) {
    let mut j: i32 = HU_FONTSTART;
    for i in 0..HU_FONTSIZE {
        let buffer_s: String = ::alloc::format!("STCFN{:03}", j);
        j += 1;
        g.ui.hud.hu_font[i as usize] = w_patch(g.w_wad, &buffer_s);
    }
}
pub fn hu_stop(g: &mut Overlay) {
    g.ui.hud.headsupactive = false;
}
pub fn hu_start(g: &mut Overlay) {
    let _i: i32 = 0;
    let mut s: &str;
    if g.ui.hud.headsupactive {
        hu_stop(g);
    }
    g.ui.hud.plr = g.rules.consoleplayer;
    g.ui.hud.message_on = false;
    g.ui.hud.message_dontfuckwithme = false;
    g.ui.hud.message_nottobefuckedwith = false;
    g.ui.hud.chat_on = false;
    let font_h = patch_height(g.w_wad, g.ui.hud.hu_font[0]);
    init_s_text(
        &mut g.ui.hud.w_message,
        HU_MSGX,
        HU_MSGY,
        HU_MSGHEIGHT,
        font_h,
        HU_FONTSTART,
    );
    init_text_line(&mut g.ui.hud.w_title, HU_TITLEX, 167 - font_h, HU_FONTSTART);
    match if g.doomstat.gamemission == GameMission::PackChex {
        GameMission::Doom
    } else if g.doomstat.gamemission == GameMission::PackHacx {
        GameMission::Doom2
    } else {
        g.doomstat.gamemission
    } {
        GameMission::Doom => {
            s = MAPNAMES[(g.rules.gameepisode - 1) * 9 + g.rules.gamemap - 1];
        }
        GameMission::Doom2 => {
            s = MAPNAMES_COMMERCIAL[g.rules.gamemap - 1];
        }
        GameMission::PackPlut => {
            s = MAPNAMES_COMMERCIAL[g.rules.gamemap - 1 + 32];
        }
        GameMission::PackTnt => {
            s = MAPNAMES_COMMERCIAL[g.rules.gamemap - 1 + 64];
        }
        _ => {
            s = "Unknown level";
        }
    }
    if g.doomstat.gameversion == GameVersion::Chex {
        s = MAPNAMES[g.rules.gamemap - 1];
    }
    for b in s.bytes() {
        add_char_to_text_line(&mut g.ui.hud.w_title, b);
    }
    init_i_text(
        &mut g.ui.hud.w_chat,
        HU_INPUTX,
        HU_MSGY + HU_MSGHEIGHT * (font_h + 1),
        HU_FONTSTART,
    );
    for w in g.ui.hud.w_inputbuffer.iter_mut().take(MAXPLAYERS) {
        init_i_text(w, 0, 0, 0);
    }
    g.ui.hud.headsupactive = true;
}
pub fn hu_drawer(g: &mut Overlay) {
    let msg_on = g.ui.hud.message_on;
    let chat_on = g.ui.hud.chat_on;
    let w = ::core::mem::take(&mut g.ui.hud.w_message);
    draw_s_text(g, &w, msg_on);
    g.ui.hud.w_message = w;
    let w = ::core::mem::take(&mut g.ui.hud.w_chat);
    draw_i_text(g, &w, chat_on);
    g.ui.hud.w_chat = w;
    if g.ui.automap.automapactive {
        let w = ::core::mem::take(&mut g.ui.hud.w_title);
        draw_text_line(g, &w, false);
        g.ui.hud.w_title = w;
    }
}
pub fn hu_erase(g: &mut GameState) {
    let msg_on = g.ui.hud.message_on;
    let chat_on = g.ui.hud.chat_on;
    let mut w = ::core::mem::take(&mut g.ui.hud.w_message);
    erase_s_text(g, &mut w, msg_on);
    g.ui.hud.w_message = w;
    let mut w = ::core::mem::take(&mut g.ui.hud.w_chat);
    erase_i_text(g, &mut w, chat_on);
    g.ui.hud.w_chat = w;
    let mut w = ::core::mem::take(&mut g.ui.hud.w_title);
    erase_text_line(g, &mut w);
    g.ui.hud.w_title = w;
}
pub fn hu_ticker(g: &mut Overlay) {
    if g.ui.hud.message_counter != 0 && {
        g.ui.hud.message_counter -= 1;
        g.ui.hud.message_counter == 0
    } {
        g.ui.hud.message_on = false;
        g.ui.hud.message_nottobefuckedwith = false;
    }
    if (g.ui.menu.show_messages != 0 || g.ui.hud.message_dontfuckwithme)
        && (g.world.roster.players[g.ui.hud.plr].message.is_some()
            && !g.ui.hud.message_nottobefuckedwith
            || g.world.roster.players[g.ui.hud.plr].message.is_some()
                && g.ui.hud.message_dontfuckwithme)
    {
        add_message_to_s_text(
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
            let c: u8;
            if !(!g.world.roster.playeringame[i]) && i != g.rules.consoleplayer && {
                c = g.world.roster.players[i].cmd.chatchar;
                c != 0
            } {
                if c <= HU_BROADCAST {
                    g.ui.hud.chat_dest[i] = c;
                } else {
                    let rc: i32 = key_in_i_text(&mut g.ui.hud.w_inputbuffer[i], c) as i32;
                    if rc != 0 && c == KEY_ENTER {
                        if !g.ui.hud.w_inputbuffer[i].l.l.is_empty()
                            && (g.ui.hud.chat_dest[i] as usize == g.rules.consoleplayer + 1
                                || g.ui.hud.chat_dest[i] == HU_BROADCAST)
                        {
                            add_message_to_s_text(
                                &mut g.ui.hud.w_message,
                                Some(PLAYER_NAMES[i]),
                                &String::from_utf8_lossy(&g.ui.hud.w_inputbuffer[i].l.l),
                            );
                            g.ui.hud.message_nottobefuckedwith = true;
                            g.ui.hud.message_on = true;
                            g.ui.hud.message_counter = HU_MSGTIMEOUT;
                            if g.doomstat.gamemode == GameMode::Commercial {
                                start_sound_no_origin(g, SFX_RADIO);
                            } else {
                                start_sound_no_origin(g, SFX_TINK);
                            }
                        }
                        reset_i_text(&mut g.ui.hud.w_inputbuffer[i]);
                    }
                }
                g.world.roster.players[i].cmd.chatchar = 0;
            }
        }
    }
}
pub fn queue_chat_char(g: &mut Overlay, c: u8) {
    if (g.ui.hud.head + 1) & (QUEUESIZE - 1) == g.ui.hud.tail {
        g.world.roster.players[g.ui.hud.plr].message = Some("[Message unsent]");
    } else {
        g.ui.hud.chatchars[g.ui.hud.head as usize] = c;
        g.ui.hud.head = (g.ui.hud.head + 1) & (QUEUESIZE - 1);
    };
}
pub fn dequeue_chat_char(g: &mut Overlay) -> u8 {
    let c: u8;
    if g.ui.hud.head != g.ui.hud.tail {
        c = g.ui.hud.chatchars[g.ui.hud.tail as usize];
        g.ui.hud.tail = (g.ui.hud.tail + 1) & (QUEUESIZE - 1);
    } else {
        c = 0;
    }
    c
}
pub fn hu_responder(g: &mut GameState, ev: &Event) -> bool {
    let mut eatkey: bool = false;
    let c: u8;
    let mut numplayers: i32 = 0;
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
            reset_i_text(&mut g.ui.hud.w_chat);
            queue_chat_char(&mut g.overlay(), HU_BROADCAST);
        } else if g.rules.netgame && numplayers > 2 {
            for i in 0..MAXPLAYERS {
                if typed == g.m_controls.key_multi_msgplayer[i] {
                    if g.world.roster.playeringame[i] && i != g.rules.consoleplayer {
                        g.ui.hud.chat_on = true;
                        eatkey = g.ui.hud.chat_on;
                        reset_i_text(&mut g.ui.hud.w_chat);
                        queue_chat_char(&mut g.overlay(), (i + 1) as u8);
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
        queue_chat_char(&mut g.overlay(), KEY_ENTER);
        for b in macromessage.bytes() {
            queue_chat_char(&mut g.overlay(), b);
        }
        queue_chat_char(&mut g.overlay(), KEY_ENTER);
        g.ui.hud.chat_on = false;
        let m = CHAT_MACROS[c as usize];
        g.world.roster.players[g.ui.hud.plr].message =
            Some(crate::cstr::intern(g, crate::cstr::trunc(m, 80)));
        eatkey = true;
    } else {
        c = typed;
        eatkey = key_in_i_text(&mut g.ui.hud.w_chat, c);
        if eatkey {
            queue_chat_char(&mut g.overlay(), c);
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

pub struct HudState {
    num_nobrainers: i32,
    altdown: bool,

    #[allow(dead_code)] // multiplayer chat, not wired up yet
    chat_char: i8,
    plr: usize,
    pub hu_font: [PatchH; 63],
    w_title: HuTextline,
    pub chat_on: bool,
    w_chat: HuItext,
    chat_dest: [u8; 4],
    w_inputbuffer: [HuItext; 4],
    message_on: bool,
    pub message_dontfuckwithme: bool,
    message_nottobefuckedwith: bool,
    w_message: HuStext,
    message_counter: i32,
    headsupactive: bool,

    chatchars: [u8; 128],
    head: i32,
    tail: i32,
}
const HU_EMPTY_ITEXT: HuItext = HuItext::new();
impl HudState {
    pub const fn new() -> Self {
        Self {
            num_nobrainers: 0,
            altdown: false,

            chat_char: 0,
            plr: 0,
            hu_font: [PatchH::NONE; 63],
            w_title: HuTextline::new(),
            chat_on: false,
            w_chat: HuItext::new(),
            chat_dest: [0; 4],
            w_inputbuffer: [HU_EMPTY_ITEXT; 4],
            message_on: false,
            message_dontfuckwithme: false,
            message_nottobefuckedwith: false,
            w_message: HuStext::new(),
            message_counter: 0,
            headsupactive: false,

            chatchars: [0; 128],
            head: 0,
            tail: 0,
        }
    }
}

pub static CHAT_MACROS: [&str; 10] = [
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
pub static PLAYER_NAMES: [&str; 4] = [
    HUSTR_PLRGREEN,
    HUSTR_PLRINDIGO,
    HUSTR_PLRBROWN,
    HUSTR_PLRRED,
];
pub static MAPNAMES: [&str; 45] = [
    HUSTR_E1M1, HUSTR_E1M2, HUSTR_E1M3, HUSTR_E1M4, HUSTR_E1M5, HUSTR_E1M6, HUSTR_E1M7, HUSTR_E1M8,
    HUSTR_E1M9, HUSTR_E2M1, HUSTR_E2M2, HUSTR_E2M3, HUSTR_E2M4, HUSTR_E2M5, HUSTR_E2M6, HUSTR_E2M7,
    HUSTR_E2M8, HUSTR_E2M9, HUSTR_E3M1, HUSTR_E3M2, HUSTR_E3M3, HUSTR_E3M4, HUSTR_E3M5, HUSTR_E3M6,
    HUSTR_E3M7, HUSTR_E3M8, HUSTR_E3M9, HUSTR_E4M1, HUSTR_E4M2, HUSTR_E4M3, HUSTR_E4M4, HUSTR_E4M5,
    HUSTR_E4M6, HUSTR_E4M7, HUSTR_E4M8, HUSTR_E4M9, "NEWLEVEL", "NEWLEVEL", "NEWLEVEL", "NEWLEVEL",
    "NEWLEVEL", "NEWLEVEL", "NEWLEVEL", "NEWLEVEL", "NEWLEVEL",
];
pub static MAPNAMES_COMMERCIAL: [&str; 96] = [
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

pub const SFX_RADIO: SfxId = 108;
pub const SFX_TINK: SfxId = 87;
pub const KEY_LALT: u8 = KEY_RALT;
pub const HU_BROADCAST: u8 = 5;
pub const HU_MSGX: i32 = 0;
pub const HU_MSGY: i32 = 0;
pub const HU_MSGHEIGHT: i32 = 1;
pub const HU_MSGTIMEOUT: i32 = 4 * TICRATE;
pub const HUSTR_E1M1: &str = "E1M1: Hangar";
pub const HUSTR_E1M2: &str = "E1M2: Nuclear Plant";
pub const HUSTR_E1M3: &str = "E1M3: Toxin Refinery";
pub const HUSTR_E1M4: &str = "E1M4: Command Control";
pub const HUSTR_E1M5: &str = "E1M5: Phobos Lab";
pub const HUSTR_E1M6: &str = "E1M6: Central Processing";
pub const HUSTR_E1M7: &str = "E1M7: Computer Station";
pub const HUSTR_E1M8: &str = "E1M8: Phobos Anomaly";
pub const HUSTR_E1M9: &str = "E1M9: Military Base";
pub const HUSTR_E2M1: &str = "E2M1: Deimos Anomaly";
pub const HUSTR_E2M2: &str = "E2M2: Containment Area";
pub const HUSTR_E2M3: &str = "E2M3: Refinery";
pub const HUSTR_E2M4: &str = "E2M4: Deimos Lab";
pub const HUSTR_E2M5: &str = "E2M5: Command Center";
pub const HUSTR_E2M6: &str = "E2M6: Halls of the Damned";
pub const HUSTR_E2M7: &str = "E2M7: Spawning Vats";
pub const HUSTR_E2M8: &str = "E2M8: Tower of Babel";
pub const HUSTR_E2M9: &str = "E2M9: Fortress of Mystery";
pub const HUSTR_E3M1: &str = "E3M1: Hell Keep";
pub const HUSTR_E3M2: &str = "E3M2: Slough of Despair";
pub const HUSTR_E3M3: &str = "E3M3: Pandemonium";
pub const HUSTR_E3M4: &str = "E3M4: House of Pain";
pub const HUSTR_E3M5: &str = "E3M5: Unholy Cathedral";
pub const HUSTR_E3M6: &str = "E3M6: Mt. Erebus";
pub const HUSTR_E3M7: &str = "E3M7: Limbo";
pub const HUSTR_E3M8: &str = "E3M8: Dis";
pub const HUSTR_E3M9: &str = "E3M9: Warrens";
pub const HUSTR_E4M1: &str = "E4M1: Hell Beneath";
pub const HUSTR_E4M2: &str = "E4M2: Perfect Hatred";
pub const HUSTR_E4M3: &str = "E4M3: Sever The Wicked";
pub const HUSTR_E4M4: &str = "E4M4: Unruly Evil";
pub const HUSTR_E4M5: &str = "E4M5: They Will Repent";
pub const HUSTR_E4M6: &str = "E4M6: Against Thee Wickedly";
pub const HUSTR_E4M7: &str = "E4M7: And Hell Followed";
pub const HUSTR_E4M8: &str = "E4M8: Unto The Cruel";
pub const HUSTR_E4M9: &str = "E4M9: Fear";
pub const HUSTR_1: &str = "level 1: entryway";
pub const HUSTR_2: &str = "level 2: underhalls";
pub const HUSTR_3: &str = "level 3: the gantlet";
pub const HUSTR_4: &str = "level 4: the focus";
pub const HUSTR_5: &str = "level 5: the waste tunnels";
pub const HUSTR_6: &str = "level 6: the crusher";
pub const HUSTR_7: &str = "level 7: dead simple";
pub const HUSTR_8: &str = "level 8: tricks and traps";
pub const HUSTR_9: &str = "level 9: the pit";
pub const HUSTR_10: &str = "level 10: refueling base";
pub const HUSTR_11: &str = "level 11: 'o' of destruction!";
pub const HUSTR_12: &str = "level 12: the factory";
pub const HUSTR_13: &str = "level 13: downtown";
pub const HUSTR_14: &str = "level 14: the inmost dens";
pub const HUSTR_15: &str = "level 15: industrial zone";
pub const HUSTR_16: &str = "level 16: suburbs";
pub const HUSTR_17: &str = "level 17: tenements";
pub const HUSTR_18: &str = "level 18: the courtyard";
pub const HUSTR_19: &str = "level 19: the citadel";
pub const HUSTR_20: &str = "level 20: gotcha!";
pub const HUSTR_21: &str = "level 21: nirvana";
pub const HUSTR_22: &str = "level 22: the catacombs";
pub const HUSTR_23: &str = "level 23: barrels o' fun";
pub const HUSTR_24: &str = "level 24: the chasm";
pub const HUSTR_25: &str = "level 25: bloodfalls";
pub const HUSTR_26: &str = "level 26: the abandoned mines";
pub const HUSTR_27: &str = "level 27: monster condo";
pub const HUSTR_28: &str = "level 28: the spirit world";
pub const HUSTR_29: &str = "level 29: the living end";
pub const HUSTR_30: &str = "level 30: icon of sin";
pub const HUSTR_31: &str = "level 31: wolfenstein";
pub const HUSTR_32: &str = "level 32: grosse";
pub const PHUSTR_1: &str = "level 1: congo";
pub const PHUSTR_2: &str = "level 2: well of souls";
pub const PHUSTR_3: &str = "level 3: aztec";
pub const PHUSTR_4: &str = "level 4: caged";
pub const PHUSTR_5: &str = "level 5: ghost town";
pub const PHUSTR_6: &str = "level 6: baron's lair";
pub const PHUSTR_7: &str = "level 7: caughtyard";
pub const PHUSTR_8: &str = "level 8: realm";
pub const PHUSTR_9: &str = "level 9: abattoire";
pub const PHUSTR_10: &str = "level 10: onslaught";
pub const PHUSTR_11: &str = "level 11: hunted";
pub const PHUSTR_12: &str = "level 12: speed";
pub const PHUSTR_13: &str = "level 13: the crypt";
pub const PHUSTR_14: &str = "level 14: genesis";
pub const PHUSTR_15: &str = "level 15: the twilight";
pub const PHUSTR_16: &str = "level 16: the omen";
pub const PHUSTR_17: &str = "level 17: compound";
pub const PHUSTR_18: &str = "level 18: neurosphere";
pub const PHUSTR_19: &str = "level 19: nme";
pub const PHUSTR_20: &str = "level 20: the death domain";
pub const PHUSTR_21: &str = "level 21: slayer";
pub const PHUSTR_22: &str = "level 22: impossible mission";
pub const PHUSTR_23: &str = "level 23: tombstone";
pub const PHUSTR_24: &str = "level 24: the final frontier";
pub const PHUSTR_25: &str = "level 25: the temple of darkness";
pub const PHUSTR_26: &str = "level 26: bunker";
pub const PHUSTR_27: &str = "level 27: anti-christ";
pub const PHUSTR_28: &str = "level 28: the sewers";
pub const PHUSTR_29: &str = "level 29: odyssey of noises";
pub const PHUSTR_30: &str = "level 30: the gateway of hell";
pub const PHUSTR_31: &str = "level 31: cyberden";
pub const PHUSTR_32: &str = "level 32: go 2 it";
pub const THUSTR_1: &str = "level 1: system control";
pub const THUSTR_2: &str = "level 2: human bbq";
pub const THUSTR_3: &str = "level 3: power control";
pub const THUSTR_4: &str = "level 4: wormhole";
pub const THUSTR_5: &str = "level 5: hanger";
pub const THUSTR_6: &str = "level 6: open season";
pub const THUSTR_7: &str = "level 7: prison";
pub const THUSTR_8: &str = "level 8: metal";
pub const THUSTR_9: &str = "level 9: stronghold";
pub const THUSTR_10: &str = "level 10: redemption";
pub const THUSTR_11: &str = "level 11: storage facility";
pub const THUSTR_12: &str = "level 12: crater";
pub const THUSTR_13: &str = "level 13: nukage processing";
pub const THUSTR_14: &str = "level 14: steel works";
pub const THUSTR_15: &str = "level 15: dead zone";
pub const THUSTR_16: &str = "level 16: deepest reaches";
pub const THUSTR_17: &str = "level 17: processing area";
pub const THUSTR_18: &str = "level 18: mill";
pub const THUSTR_19: &str = "level 19: shipping/respawning";
pub const THUSTR_20: &str = "level 20: central processing";
pub const THUSTR_21: &str = "level 21: administration center";
pub const THUSTR_22: &str = "level 22: habitat";
pub const THUSTR_23: &str = "level 23: lunar mining project";
pub const THUSTR_24: &str = "level 24: quarry";
pub const THUSTR_25: &str = "level 25: baron's den";
pub const THUSTR_26: &str = "level 26: ballistyx";
pub const THUSTR_27: &str = "level 27: mount pain";
pub const THUSTR_28: &str = "level 28: heck";
pub const THUSTR_29: &str = "level 29: river styx";
pub const THUSTR_30: &str = "level 30: last call";
pub const THUSTR_31: &str = "level 31: pharaoh";
pub const THUSTR_32: &str = "level 32: caribbean";
pub const HUSTR_CHATMACRO1: &str = "I'm ready to kick butt!";
pub const HUSTR_CHATMACRO2: &str = "I'm OK.";
pub const HUSTR_CHATMACRO3: &str = "I'm not looking too good!";
pub const HUSTR_CHATMACRO4: &str = "Help!";
pub const HUSTR_CHATMACRO5: &str = "You suck!";
pub const HUSTR_CHATMACRO6: &str = "Next time, scumbag...";
pub const HUSTR_CHATMACRO7: &str = "Come here!";
pub const HUSTR_CHATMACRO8: &str = "I'll take care of it.";
pub const HUSTR_CHATMACRO9: &str = "Yes";
pub const HUSTR_CHATMACRO0: &str = "No";
pub const HUSTR_PLRGREEN: &str = "Green: ";
pub const HUSTR_PLRINDIGO: &str = "Indigo: ";
pub const HUSTR_PLRBROWN: &str = "Brown: ";
pub const HUSTR_PLRRED: &str = "Red: ";
pub const HU_TITLEX: i32 = 0;
pub const HU_INPUTX: i32 = HU_MSGX;
pub const QUEUESIZE: i32 = 128;
