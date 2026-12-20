use crate::types::*;
extern "C" {
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn HUlib_initTextLine(
        t: *mut hu_textline_t,
        x: ::core::ffi::c_int,
        y: ::core::ffi::c_int,
        f: *mut *mut patch_t,
        sc: ::core::ffi::c_int,
    );
    fn HUlib_addCharToTextLine(t: *mut hu_textline_t, ch: ::core::ffi::c_char) -> boolean;
    fn HUlib_drawTextLine(l: *mut hu_textline_t, drawcursor: boolean);
    fn HUlib_eraseTextLine(l: *mut hu_textline_t);
    fn HUlib_initSText(
        s: *mut hu_stext_t,
        x: ::core::ffi::c_int,
        y: ::core::ffi::c_int,
        h: ::core::ffi::c_int,
        font: *mut *mut patch_t,
        startchar: ::core::ffi::c_int,
        on: *mut boolean,
    );
    fn HUlib_addMessageToSText(
        s: *mut hu_stext_t,
        prefix: *mut ::core::ffi::c_char,
        msg: *mut ::core::ffi::c_char,
    );
    fn HUlib_drawSText(s: *mut hu_stext_t);
    fn HUlib_eraseSText(s: *mut hu_stext_t);
    fn HUlib_initIText(
        it: *mut hu_itext_t,
        x: ::core::ffi::c_int,
        y: ::core::ffi::c_int,
        font: *mut *mut patch_t,
        startchar: ::core::ffi::c_int,
        on: *mut boolean,
    );
    fn HUlib_resetIText(it: *mut hu_itext_t);
    fn HUlib_keyInIText(it: *mut hu_itext_t, ch: ::core::ffi::c_uchar) -> boolean;
    fn HUlib_drawIText(it: *mut hu_itext_t);
    fn HUlib_eraseIText(it: *mut hu_itext_t);
    static mut key_message_refresh: ::core::ffi::c_int;
    static mut key_multi_msg: ::core::ffi::c_int;
    static mut key_multi_msgplayer: [::core::ffi::c_int; 8];
    fn M_StringCopy(
        dest: *mut ::core::ffi::c_char,
        src: *const ::core::ffi::c_char,
        dest_size: size_t,
    ) -> boolean;
    fn W_CacheLumpName(
        name: *mut ::core::ffi::c_char,
        tag: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn S_StartSound(origin: *mut ::core::ffi::c_void, sound_id: ::core::ffi::c_int);
    static mut gamemode: GameMode_t;
    static mut gamemission: GameMission_t;
    static mut gameversion: GameVersion_t;
    static mut gameepisode: ::core::ffi::c_int;
    static mut gamemap: ::core::ffi::c_int;
    static mut netgame: boolean;
    static mut automapactive: boolean;
    static mut consoleplayer: ::core::ffi::c_int;
    static mut players: [player_t; 4];
    static mut playeringame: [boolean; 4];
    static mut showMessages: ::core::ffi::c_int;
}
pub const KEY_ENTER: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
#[no_mangle]
pub static mut chat_macros: [*mut ::core::ffi::c_char; 10] = [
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
];
#[no_mangle]
pub static mut player_names: [*mut ::core::ffi::c_char; 4] = [
    HUSTR_PLRGREEN.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_PLRINDIGO.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_PLRBROWN.as_ptr() as *mut ::core::ffi::c_char,
    HUSTR_PLRRED.as_ptr() as *mut ::core::ffi::c_char,
];
#[no_mangle]
pub static mut chat_char: ::core::ffi::c_char = 0;
static mut plr: *mut player_t = ::core::ptr::null::<player_t>() as *mut player_t;
#[no_mangle]
pub static mut hu_font: [*mut patch_t; 63] = [::core::ptr::null::<patch_t>() as *mut patch_t; 63];
static mut w_title: hu_textline_t = hu_textline_t {
    x: 0,
    y: 0,
    f: ::core::ptr::null::<*mut patch_t>() as *mut *mut patch_t,
    sc: 0,
    l: [0; 81],
    len: 0,
    needsupdate: 0,
};
#[no_mangle]
pub static mut chat_on: boolean = 0;
static mut w_chat: hu_itext_t = hu_itext_t {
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
};
static mut always_off: boolean = false_0 as boolean;
static mut chat_dest: [::core::ffi::c_char; 4] = [0; 4];
static mut w_inputbuffer: [hu_itext_t; 4] = [hu_itext_t {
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
}; 4];
static mut message_on: boolean = 0;
#[no_mangle]
pub static mut message_dontfuckwithme: boolean = 0;
static mut message_nottobefuckedwith: boolean = 0;
static mut w_message: hu_stext_t = hu_stext_t {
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
};
static mut message_counter: ::core::ffi::c_int = 0;
static mut headsupactive: boolean = false_0 as boolean;
#[no_mangle]
pub static mut mapnames: [*mut ::core::ffi::c_char; 45] = [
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
];
#[no_mangle]
pub static mut mapnames_commercial: [*mut ::core::ffi::c_char; 96] = [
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
];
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
        hu_font[i as usize] = W_CacheLumpName(
            &raw mut buffer as *mut ::core::ffi::c_char,
            PU_STATIC as ::core::ffi::c_int,
        ) as *mut patch_t;
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn HU_Stop() {
    headsupactive = false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn HU_Start() {
    let mut i: ::core::ffi::c_int = 0;
    let mut s: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    if headsupactive != 0 {
        HU_Stop();
    }
    plr = (&raw mut players as *mut player_t).offset(consoleplayer as isize) as *mut player_t;
    message_on = false_0 as boolean;
    message_dontfuckwithme = false_0 as boolean;
    message_nottobefuckedwith = false_0 as boolean;
    chat_on = false_0 as boolean;
    HUlib_initSText(
        &raw mut w_message,
        HU_MSGX,
        HU_MSGY,
        HU_MSGHEIGHT,
        &raw mut hu_font as *mut *mut patch_t,
        HU_FONTSTART,
        &raw mut message_on,
    );
    HUlib_initTextLine(
        &raw mut w_title,
        HU_TITLEX,
        167 as ::core::ffi::c_int
            - (*hu_font[0 as ::core::ffi::c_int as usize]).height as ::core::ffi::c_int,
        &raw mut hu_font as *mut *mut patch_t,
        HU_FONTSTART,
    );
    match if gamemission as ::core::ffi::c_uint
        == pack_chex as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        doom as ::core::ffi::c_int as ::core::ffi::c_uint
    } else if gamemission as ::core::ffi::c_uint
        == pack_hacx as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        doom2 as ::core::ffi::c_int as ::core::ffi::c_uint
    } else {
        gamemission as ::core::ffi::c_uint
    } {
        0 => {
            s = mapnames[((gameepisode - 1 as ::core::ffi::c_int) * 9 as ::core::ffi::c_int
                + gamemap
                - 1 as ::core::ffi::c_int) as usize];
        }
        1 => {
            s = mapnames_commercial[(gamemap - 1 as ::core::ffi::c_int) as usize];
        }
        3 => {
            s = mapnames_commercial
                [(gamemap - 1 as ::core::ffi::c_int + 32 as ::core::ffi::c_int) as usize];
        }
        2 => {
            s = mapnames_commercial
                [(gamemap - 1 as ::core::ffi::c_int + 64 as ::core::ffi::c_int) as usize];
        }
        _ => {
            s = b"Unknown level\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
    }
    if gameversion as ::core::ffi::c_uint == exe_chex as ::core::ffi::c_int as ::core::ffi::c_uint {
        s = mapnames[(gamemap - 1 as ::core::ffi::c_int) as usize];
    }
    s = s;
    while *s != 0 {
        let fresh1 = s;
        s = s.offset(1);
        HUlib_addCharToTextLine(&raw mut w_title, *fresh1);
    }
    HUlib_initIText(
        &raw mut w_chat,
        HU_INPUTX,
        HU_MSGY
            + HU_MSGHEIGHT
                * ((*hu_font[0 as ::core::ffi::c_int as usize]).height as ::core::ffi::c_int
                    + 1 as ::core::ffi::c_int),
        &raw mut hu_font as *mut *mut patch_t,
        HU_FONTSTART,
        &raw mut chat_on,
    );
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        HUlib_initIText(
            (&raw mut w_inputbuffer as *mut hu_itext_t).offset(i as isize) as *mut hu_itext_t,
            0 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            ::core::ptr::null_mut::<*mut patch_t>(),
            0 as ::core::ffi::c_int,
            &raw mut always_off,
        );
        i += 1;
    }
    headsupactive = true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn HU_Drawer() {
    HUlib_drawSText(&raw mut w_message);
    HUlib_drawIText(&raw mut w_chat);
    if automapactive != 0 {
        HUlib_drawTextLine(&raw mut w_title, false_0 as boolean);
    }
}
#[no_mangle]
pub unsafe extern "C" fn HU_Erase() {
    HUlib_eraseSText(&raw mut w_message);
    HUlib_eraseIText(&raw mut w_chat);
    HUlib_eraseTextLine(&raw mut w_title);
}
#[no_mangle]
pub unsafe extern "C" fn HU_Ticker() {
    let mut i: ::core::ffi::c_int = 0;
    let mut rc: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_char = 0;
    if message_counter != 0 && {
        message_counter -= 1;
        message_counter == 0
    } {
        message_on = false_0 as boolean;
        message_nottobefuckedwith = false_0 as boolean;
    }
    if showMessages != 0 || message_dontfuckwithme != 0 {
        if !(*plr).message.is_null() && message_nottobefuckedwith == 0
            || !(*plr).message.is_null() && message_dontfuckwithme != 0
        {
            HUlib_addMessageToSText(
                &raw mut w_message,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                (*plr).message,
            );
            (*plr).message = ::core::ptr::null_mut::<::core::ffi::c_char>();
            message_on = true_0 as boolean;
            message_counter = HU_MSGTIMEOUT;
            message_nottobefuckedwith = message_dontfuckwithme;
            message_dontfuckwithme = 0 as boolean;
        }
    }
    if netgame != 0 {
        i = 0 as ::core::ffi::c_int;
        while i < MAXPLAYERS {
            if !(playeringame[i as usize] == 0) {
                if i != consoleplayer && {
                    c = players[i as usize].cmd.chatchar as ::core::ffi::c_char;
                    c as ::core::ffi::c_int != 0
                } {
                    if c as ::core::ffi::c_int <= HU_BROADCAST {
                        chat_dest[i as usize] = c;
                    } else {
                        rc = HUlib_keyInIText(
                            (&raw mut w_inputbuffer as *mut hu_itext_t).offset(i as isize)
                                as *mut hu_itext_t,
                            c as ::core::ffi::c_uchar,
                        ) as ::core::ffi::c_int;
                        if rc != 0 && c as ::core::ffi::c_int == KEY_ENTER {
                            if w_inputbuffer[i as usize].l.len != 0
                                && (chat_dest[i as usize] as ::core::ffi::c_int
                                    == consoleplayer + 1 as ::core::ffi::c_int
                                    || chat_dest[i as usize] as ::core::ffi::c_int == HU_BROADCAST)
                            {
                                HUlib_addMessageToSText(
                                    &raw mut w_message,
                                    player_names[i as usize],
                                    &raw mut (*(&raw mut w_inputbuffer as *mut hu_itext_t)
                                        .offset(i as isize))
                                    .l
                                    .l
                                        as *mut ::core::ffi::c_char,
                                );
                                message_nottobefuckedwith = true_0 as boolean;
                                message_on = true_0 as boolean;
                                message_counter = HU_MSGTIMEOUT;
                                if gamemode as ::core::ffi::c_uint
                                    == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
                                {
                                    S_StartSound(
                                        ::core::ptr::null_mut::<::core::ffi::c_void>(),
                                        sfx_radio as ::core::ffi::c_int,
                                    );
                                } else {
                                    S_StartSound(
                                        ::core::ptr::null_mut::<::core::ffi::c_void>(),
                                        sfx_tink as ::core::ffi::c_int,
                                    );
                                }
                            }
                            HUlib_resetIText(
                                (&raw mut w_inputbuffer as *mut hu_itext_t).offset(i as isize)
                                    as *mut hu_itext_t,
                            );
                        }
                    }
                    players[i as usize].cmd.chatchar = 0 as byte;
                }
            }
            i += 1;
        }
    }
}
static mut chatchars: [::core::ffi::c_char; 128] = [0; 128];
static mut head: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut tail: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn HU_queueChatChar(mut c: ::core::ffi::c_char) {
    if head + 1 as ::core::ffi::c_int & QUEUESIZE - 1 as ::core::ffi::c_int == tail {
        (*plr).message = b"[Message unsent]\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    } else {
        chatchars[head as usize] = c;
        head = head + 1 as ::core::ffi::c_int & QUEUESIZE - 1 as ::core::ffi::c_int;
    };
}
#[no_mangle]
pub unsafe extern "C" fn HU_dequeueChatChar() -> ::core::ffi::c_char {
    let mut c: ::core::ffi::c_char = 0;
    if head != tail {
        c = chatchars[tail as usize];
        tail = tail + 1 as ::core::ffi::c_int & QUEUESIZE - 1 as ::core::ffi::c_int;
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
        numplayers = (numplayers as boolean).wrapping_add(playeringame[i as usize])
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
    if chat_on == 0 {
        if (*ev).data1 == key_message_refresh {
            message_on = true_0 as boolean;
            message_counter = HU_MSGTIMEOUT;
            eatkey = true_0 as boolean;
        } else if netgame != 0 && (*ev).data2 == key_multi_msg {
            chat_on = true_0 as boolean;
            eatkey = chat_on;
            HUlib_resetIText(&raw mut w_chat);
            HU_queueChatChar(HU_BROADCAST as ::core::ffi::c_char);
        } else if netgame != 0 && numplayers > 2 as ::core::ffi::c_int {
            i = 0 as ::core::ffi::c_int;
            while i < MAXPLAYERS {
                if (*ev).data2 == key_multi_msgplayer[i as usize] {
                    if playeringame[i as usize] != 0 && i != consoleplayer {
                        chat_on = true_0 as boolean;
                        eatkey = chat_on;
                        HUlib_resetIText(&raw mut w_chat);
                        HU_queueChatChar((i + 1 as ::core::ffi::c_int) as ::core::ffi::c_char);
                        break;
                    } else if i == consoleplayer {
                        num_nobrainers += 1;
                        if num_nobrainers < 3 as ::core::ffi::c_int {
                            (*plr).message = b"You mumble to yourself\0" as *const u8
                                as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                        } else if num_nobrainers < 6 as ::core::ffi::c_int {
                            (*plr).message = b"Who's there?\0" as *const u8
                                as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                        } else if num_nobrainers < 9 as ::core::ffi::c_int {
                            (*plr).message = b"You scare yourself\0" as *const u8
                                as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                        } else if num_nobrainers < 32 as ::core::ffi::c_int {
                            (*plr).message = b"You start to rave\0" as *const u8
                                as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                        } else {
                            (*plr).message = b"You've lost it...\0" as *const u8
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
        macromessage = chat_macros[c as usize];
        HU_queueChatChar(KEY_ENTER as ::core::ffi::c_char);
        while *macromessage != 0 {
            let fresh2 = macromessage;
            macromessage = macromessage.offset(1);
            HU_queueChatChar(*fresh2);
        }
        HU_queueChatChar(KEY_ENTER as ::core::ffi::c_char);
        chat_on = false_0 as boolean;
        M_StringCopy(
            &raw mut lastmessage as *mut ::core::ffi::c_char,
            chat_macros[c as usize],
            ::core::mem::size_of::<[::core::ffi::c_char; 81]>() as size_t,
        );
        (*plr).message = &raw mut lastmessage as *mut ::core::ffi::c_char;
        eatkey = true_0 as boolean;
    } else {
        c = (*ev).data2 as ::core::ffi::c_uchar;
        eatkey = HUlib_keyInIText(&raw mut w_chat, c);
        if eatkey != 0 {
            HU_queueChatChar(c as ::core::ffi::c_char);
        }
        if c as ::core::ffi::c_int == KEY_ENTER {
            chat_on = false_0 as boolean;
            if w_chat.l.len != 0 {
                M_StringCopy(
                    &raw mut lastmessage as *mut ::core::ffi::c_char,
                    &raw mut w_chat.l.l as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 81]>() as size_t,
                );
                (*plr).message = &raw mut lastmessage as *mut ::core::ffi::c_char;
            }
        } else if c as ::core::ffi::c_int == KEY_ESCAPE {
            chat_on = false_0 as boolean;
        }
    }
    return eatkey;
}
