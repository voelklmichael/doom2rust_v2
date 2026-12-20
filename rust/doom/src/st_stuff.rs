use crate::types::*;
extern "C" {
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn I_SetPalette(palette: *mut byte);
    fn Z_Malloc(
        size: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
        ptr: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn M_snprintf(
        buf: *mut ::core::ffi::c_char,
        buf_len: size_t,
        s: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn M_Random() -> ::core::ffi::c_int;
    fn W_GetNumForName(name: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn W_CacheLumpNum(
        lump: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn W_CacheLumpName(
        name: *mut ::core::ffi::c_char,
        tag: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn W_ReleaseLumpName(name: *mut ::core::ffi::c_char);
    fn G_DeferedInitNew(skill: skill_t, episode: ::core::ffi::c_int, map: ::core::ffi::c_int);
    fn cht_CheckCheat(cht: *mut cheatseq_t, key: ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn cht_GetParam(cht: *mut cheatseq_t, buffer: *mut ::core::ffi::c_char);
    fn STlib_init();
    fn STlib_initNum(
        n: *mut st_number_t,
        x: ::core::ffi::c_int,
        y: ::core::ffi::c_int,
        pl: *mut *mut patch_t,
        num: *mut ::core::ffi::c_int,
        on: *mut boolean,
        width: ::core::ffi::c_int,
    );
    fn STlib_updateNum(n: *mut st_number_t, refresh: boolean);
    fn STlib_initPercent(
        p: *mut st_percent_t,
        x: ::core::ffi::c_int,
        y: ::core::ffi::c_int,
        pl: *mut *mut patch_t,
        num: *mut ::core::ffi::c_int,
        on: *mut boolean,
        percent: *mut patch_t,
    );
    fn STlib_updatePercent(per: *mut st_percent_t, refresh: ::core::ffi::c_int);
    fn STlib_initMultIcon(
        mi: *mut st_multicon_t,
        x: ::core::ffi::c_int,
        y: ::core::ffi::c_int,
        il: *mut *mut patch_t,
        inum: *mut ::core::ffi::c_int,
        on: *mut boolean,
    );
    fn STlib_updateMultIcon(mi: *mut st_multicon_t, refresh: boolean);
    fn STlib_initBinIcon(
        b: *mut st_binicon_t,
        x: ::core::ffi::c_int,
        y: ::core::ffi::c_int,
        i: *mut patch_t,
        val: *mut boolean,
        on: *mut boolean,
    );
    fn STlib_updateBinIcon(bi: *mut st_binicon_t, refresh: boolean);
    static mut weaponinfo: [weaponinfo_t; 9];
    fn R_PointToAngle2(x1: fixed_t, y1: fixed_t, x2: fixed_t, y2: fixed_t) -> angle_t;
    fn P_GivePower(_: *mut player_t, _: ::core::ffi::c_int) -> boolean;
    fn S_ChangeMusic(music_id: ::core::ffi::c_int, looping: ::core::ffi::c_int);
    fn V_CopyRect(
        srcx: ::core::ffi::c_int,
        srcy: ::core::ffi::c_int,
        source: *mut byte,
        width: ::core::ffi::c_int,
        height: ::core::ffi::c_int,
        destx: ::core::ffi::c_int,
        desty: ::core::ffi::c_int,
    );
    fn V_DrawPatch(x: ::core::ffi::c_int, y: ::core::ffi::c_int, patch: *mut patch_t);
    fn V_UseBuffer(buffer: *mut byte);
    fn V_RestoreBuffer();
    static mut gamemode: GameMode_t;
    static mut gamemission: GameMission_t;
    static mut gameversion: GameVersion_t;
    static mut gameskill: skill_t;
    static mut netgame: boolean;
    static mut deathmatch: ::core::ffi::c_int;
    static mut automapactive: boolean;
    static mut consoleplayer: ::core::ffi::c_int;
    static mut players: [player_t; 4];
}
pub const AM_MSGENTERED: ::core::ffi::c_int = 1634559232;
pub const AM_MSGEXITED: ::core::ffi::c_int = 1634564096;
#[no_mangle]
pub static mut st_backing_screen: *mut byte = ::core::ptr::null::<byte>() as *mut byte;
static mut plyr: *mut player_t = ::core::ptr::null::<player_t>() as *mut player_t;
static mut st_firsttime: boolean = 0;
static mut lu_palette: ::core::ffi::c_int = 0;
static mut st_clock: ::core::ffi::c_uint = 0;
static mut st_msgcounter: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut st_chatstate: st_chatstateenum_t = StartChatState;
static mut st_gamestate: st_stateenum_t = AutomapState;
static mut st_statusbaron: boolean = 0;
static mut st_chat: boolean = 0;
static mut st_oldchat: boolean = 0;
static mut st_cursoron: boolean = 0;
static mut st_notdeathmatch: boolean = 0;
static mut st_armson: boolean = 0;
static mut st_fragson: boolean = 0;
static mut sbar: *mut patch_t = ::core::ptr::null::<patch_t>() as *mut patch_t;
static mut tallnum: [*mut patch_t; 10] = [::core::ptr::null::<patch_t>() as *mut patch_t; 10];
static mut tallpercent: *mut patch_t = ::core::ptr::null::<patch_t>() as *mut patch_t;
static mut shortnum: [*mut patch_t; 10] = [::core::ptr::null::<patch_t>() as *mut patch_t; 10];
static mut keys: [*mut patch_t; 6] = [::core::ptr::null::<patch_t>() as *mut patch_t; 6];
static mut faces: [*mut patch_t; 42] = [::core::ptr::null::<patch_t>() as *mut patch_t; 42];
static mut faceback: *mut patch_t = ::core::ptr::null::<patch_t>() as *mut patch_t;
static mut armsbg: *mut patch_t = ::core::ptr::null::<patch_t>() as *mut patch_t;
static mut arms: [[*mut patch_t; 2]; 6] = [[::core::ptr::null::<patch_t>() as *mut patch_t; 2]; 6];
static mut w_ready: st_number_t = st_number_t {
    x: 0,
    y: 0,
    width: 0,
    oldnum: 0,
    num: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
    on: ::core::ptr::null::<boolean>() as *mut boolean,
    p: ::core::ptr::null::<*mut patch_t>() as *mut *mut patch_t,
    data: 0,
};
static mut w_frags: st_number_t = st_number_t {
    x: 0,
    y: 0,
    width: 0,
    oldnum: 0,
    num: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
    on: ::core::ptr::null::<boolean>() as *mut boolean,
    p: ::core::ptr::null::<*mut patch_t>() as *mut *mut patch_t,
    data: 0,
};
static mut w_health: st_percent_t = st_percent_t {
    n: st_number_t {
        x: 0,
        y: 0,
        width: 0,
        oldnum: 0,
        num: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
        on: ::core::ptr::null::<boolean>() as *mut boolean,
        p: ::core::ptr::null::<*mut patch_t>() as *mut *mut patch_t,
        data: 0,
    },
    p: ::core::ptr::null::<patch_t>() as *mut patch_t,
};
static mut w_armsbg: st_binicon_t = st_binicon_t {
    x: 0,
    y: 0,
    oldval: 0,
    val: ::core::ptr::null::<boolean>() as *mut boolean,
    on: ::core::ptr::null::<boolean>() as *mut boolean,
    p: ::core::ptr::null::<patch_t>() as *mut patch_t,
    data: 0,
};
static mut w_arms: [st_multicon_t; 6] = [st_multicon_t {
    x: 0,
    y: 0,
    oldinum: 0,
    inum: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
    on: ::core::ptr::null::<boolean>() as *mut boolean,
    p: ::core::ptr::null::<*mut patch_t>() as *mut *mut patch_t,
    data: 0,
}; 6];
static mut w_faces: st_multicon_t = st_multicon_t {
    x: 0,
    y: 0,
    oldinum: 0,
    inum: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
    on: ::core::ptr::null::<boolean>() as *mut boolean,
    p: ::core::ptr::null::<*mut patch_t>() as *mut *mut patch_t,
    data: 0,
};
static mut w_keyboxes: [st_multicon_t; 3] = [st_multicon_t {
    x: 0,
    y: 0,
    oldinum: 0,
    inum: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
    on: ::core::ptr::null::<boolean>() as *mut boolean,
    p: ::core::ptr::null::<*mut patch_t>() as *mut *mut patch_t,
    data: 0,
}; 3];
static mut w_armor: st_percent_t = st_percent_t {
    n: st_number_t {
        x: 0,
        y: 0,
        width: 0,
        oldnum: 0,
        num: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
        on: ::core::ptr::null::<boolean>() as *mut boolean,
        p: ::core::ptr::null::<*mut patch_t>() as *mut *mut patch_t,
        data: 0,
    },
    p: ::core::ptr::null::<patch_t>() as *mut patch_t,
};
static mut w_ammo: [st_number_t; 4] = [st_number_t {
    x: 0,
    y: 0,
    width: 0,
    oldnum: 0,
    num: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
    on: ::core::ptr::null::<boolean>() as *mut boolean,
    p: ::core::ptr::null::<*mut patch_t>() as *mut *mut patch_t,
    data: 0,
}; 4];
static mut w_maxammo: [st_number_t; 4] = [st_number_t {
    x: 0,
    y: 0,
    width: 0,
    oldnum: 0,
    num: ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int,
    on: ::core::ptr::null::<boolean>() as *mut boolean,
    p: ::core::ptr::null::<*mut patch_t>() as *mut *mut patch_t,
    data: 0,
}; 4];
static mut st_fragscount: ::core::ffi::c_int = 0;
static mut st_oldhealth: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
static mut oldweaponsowned: [boolean; 9] = [0; 9];
static mut st_facecount: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut st_faceindex: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut keyboxes: [::core::ffi::c_int; 3] = [0; 3];
static mut st_randomnumber: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut cheat_mus: cheatseq_t = cheatseq_t {
    sequence: [0; 25],
    sequence_len: 0,
    parameter_chars: 0,
    chars_read: 0,
    param_chars_read: 0,
    parameter_buf: [0; 5],
};
#[no_mangle]
pub static mut cheat_god: cheatseq_t = cheatseq_t {
    sequence: [0; 25],
    sequence_len: 0,
    parameter_chars: 0,
    chars_read: 0,
    param_chars_read: 0,
    parameter_buf: [0; 5],
};
#[no_mangle]
pub static mut cheat_ammo: cheatseq_t = cheatseq_t {
    sequence: [0; 25],
    sequence_len: 0,
    parameter_chars: 0,
    chars_read: 0,
    param_chars_read: 0,
    parameter_buf: [0; 5],
};
#[no_mangle]
pub static mut cheat_ammonokey: cheatseq_t = cheatseq_t {
    sequence: [0; 25],
    sequence_len: 0,
    parameter_chars: 0,
    chars_read: 0,
    param_chars_read: 0,
    parameter_buf: [0; 5],
};
#[no_mangle]
pub static mut cheat_noclip: cheatseq_t = cheatseq_t {
    sequence: [0; 25],
    sequence_len: 0,
    parameter_chars: 0,
    chars_read: 0,
    param_chars_read: 0,
    parameter_buf: [0; 5],
};
#[no_mangle]
pub static mut cheat_commercial_noclip: cheatseq_t = cheatseq_t {
    sequence: [0; 25],
    sequence_len: 0,
    parameter_chars: 0,
    chars_read: 0,
    param_chars_read: 0,
    parameter_buf: [0; 5],
};
#[no_mangle]
pub static mut cheat_powerup: [cheatseq_t; 7] = [cheatseq_t {
    sequence: [0; 25],
    sequence_len: 0,
    parameter_chars: 0,
    chars_read: 0,
    param_chars_read: 0,
    parameter_buf: [0; 5],
}; 7];
#[no_mangle]
pub static mut cheat_choppers: cheatseq_t = cheatseq_t {
    sequence: [0; 25],
    sequence_len: 0,
    parameter_chars: 0,
    chars_read: 0,
    param_chars_read: 0,
    parameter_buf: [0; 5],
};
#[no_mangle]
pub static mut cheat_clev: cheatseq_t = cheatseq_t {
    sequence: [0; 25],
    sequence_len: 0,
    parameter_chars: 0,
    chars_read: 0,
    param_chars_read: 0,
    parameter_buf: [0; 5],
};
#[no_mangle]
pub static mut cheat_mypos: cheatseq_t = cheatseq_t {
    sequence: [0; 25],
    sequence_len: 0,
    parameter_chars: 0,
    chars_read: 0,
    param_chars_read: 0,
    parameter_buf: [0; 5],
};
#[no_mangle]
pub unsafe extern "C" fn ST_refreshBackground() {
    if st_statusbaron != 0 {
        V_UseBuffer(st_backing_screen);
        V_DrawPatch(ST_X, 0 as ::core::ffi::c_int, sbar);
        if netgame != 0 {
            V_DrawPatch(ST_FX, 0 as ::core::ffi::c_int, faceback);
        }
        V_RestoreBuffer();
        V_CopyRect(
            ST_X,
            0 as ::core::ffi::c_int,
            st_backing_screen,
            ST_WIDTH,
            ST_HEIGHT,
            ST_X,
            ST_Y,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn ST_Responder(mut ev: *mut event_t) -> boolean {
    let mut i: ::core::ffi::c_int = 0;
    if (*ev).type_0 as ::core::ffi::c_uint == ev_keyup as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*ev).data1 as ::core::ffi::c_uint & 0xffff0000 as ::core::ffi::c_uint
            == AM_MSGHEADER as ::core::ffi::c_uint
    {
        match (*ev).data1 {
            AM_MSGENTERED => {
                st_gamestate = AutomapState;
                st_firsttime = true_0 as boolean;
            }
            AM_MSGEXITED => {
                st_gamestate = FirstPersonState;
            }
            _ => {}
        }
    } else if (*ev).type_0 as ::core::ffi::c_uint
        == ev_keydown as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if netgame == 0 && gameskill as ::core::ffi::c_int != sk_nightmare as ::core::ffi::c_int {
            if cht_CheckCheat(&raw mut cheat_god, (*ev).data2 as ::core::ffi::c_char) != 0 {
                (*plyr).cheats ^= CF_GODMODE as ::core::ffi::c_int;
                if (*plyr).cheats & CF_GODMODE as ::core::ffi::c_int != 0 {
                    if !(*plyr).mo.is_null() {
                        (*(*plyr).mo).health = 100 as ::core::ffi::c_int;
                    }
                    (*plyr).health = deh_god_mode_health;
                    (*plyr).message = b"Degreelessness Mode On\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                } else {
                    (*plyr).message = b"Degreelessness Mode Off\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                }
            } else if cht_CheckCheat(&raw mut cheat_ammonokey, (*ev).data2 as ::core::ffi::c_char)
                != 0
            {
                (*plyr).armorpoints = deh_idfa_armor;
                (*plyr).armortype = deh_idfa_armor_class;
                i = 0 as ::core::ffi::c_int;
                while i < NUMWEAPONS as ::core::ffi::c_int {
                    (*plyr).weaponowned[i as usize] = true_0 as boolean;
                    i += 1;
                }
                i = 0 as ::core::ffi::c_int;
                while i < NUMAMMO as ::core::ffi::c_int {
                    (*plyr).ammo[i as usize] = (*plyr).maxammo[i as usize];
                    i += 1;
                }
                (*plyr).message = b"Ammo (no keys) Added\0" as *const u8
                    as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            } else if cht_CheckCheat(&raw mut cheat_ammo, (*ev).data2 as ::core::ffi::c_char) != 0 {
                (*plyr).armorpoints = deh_idkfa_armor;
                (*plyr).armortype = deh_idkfa_armor_class;
                i = 0 as ::core::ffi::c_int;
                while i < NUMWEAPONS as ::core::ffi::c_int {
                    (*plyr).weaponowned[i as usize] = true_0 as boolean;
                    i += 1;
                }
                i = 0 as ::core::ffi::c_int;
                while i < NUMAMMO as ::core::ffi::c_int {
                    (*plyr).ammo[i as usize] = (*plyr).maxammo[i as usize];
                    i += 1;
                }
                i = 0 as ::core::ffi::c_int;
                while i < NUMCARDS as ::core::ffi::c_int {
                    (*plyr).cards[i as usize] = true_0 as boolean;
                    i += 1;
                }
                (*plyr).message = b"Very Happy Ammo Added\0" as *const u8
                    as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            } else if cht_CheckCheat(&raw mut cheat_mus, (*ev).data2 as ::core::ffi::c_char) != 0 {
                let mut buf: [::core::ffi::c_char; 3] = [0; 3];
                let mut musnum: ::core::ffi::c_int = 0;
                (*plyr).message = b"Music Change\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                cht_GetParam(&raw mut cheat_mus, &raw mut buf as *mut ::core::ffi::c_char);
                if gamemode as ::core::ffi::c_uint
                    == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
                    || (gameversion as ::core::ffi::c_uint)
                        < exe_ultimate as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    musnum = mus_runnin as ::core::ffi::c_int
                        + (buf[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                            - '0' as i32)
                            * 10 as ::core::ffi::c_int
                        + buf[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                        - '0' as i32
                        - 1 as ::core::ffi::c_int;
                    if (buf[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int - '0' as i32)
                        * 10 as ::core::ffi::c_int
                        + buf[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                        - '0' as i32
                        > 35 as ::core::ffi::c_int
                    {
                        (*plyr).message = b"IMPOSSIBLE SELECTION\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char;
                    } else {
                        S_ChangeMusic(musnum, 1 as ::core::ffi::c_int);
                    }
                } else {
                    musnum = mus_e1m1 as ::core::ffi::c_int
                        + (buf[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                            - '1' as i32)
                            * 9 as ::core::ffi::c_int
                        + (buf[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                            - '1' as i32);
                    if (buf[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int - '1' as i32)
                        * 9 as ::core::ffi::c_int
                        + buf[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                        - '1' as i32
                        > 31 as ::core::ffi::c_int
                    {
                        (*plyr).message = b"IMPOSSIBLE SELECTION\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char;
                    } else {
                        S_ChangeMusic(musnum, 1 as ::core::ffi::c_int);
                    }
                }
            } else if (if gamemission as ::core::ffi::c_uint
                == pack_chex as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                doom as ::core::ffi::c_int as ::core::ffi::c_uint
            } else {
                (if gamemission as ::core::ffi::c_uint
                    == pack_hacx as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    doom2 as ::core::ffi::c_int as ::core::ffi::c_uint
                } else {
                    gamemission as ::core::ffi::c_uint
                })
            }) == doom as ::core::ffi::c_int as ::core::ffi::c_uint
                && cht_CheckCheat(&raw mut cheat_noclip, (*ev).data2 as ::core::ffi::c_char) != 0
                || (if gamemission as ::core::ffi::c_uint
                    == pack_chex as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    doom as ::core::ffi::c_int as ::core::ffi::c_uint
                } else {
                    (if gamemission as ::core::ffi::c_uint
                        == pack_hacx as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        doom2 as ::core::ffi::c_int as ::core::ffi::c_uint
                    } else {
                        gamemission as ::core::ffi::c_uint
                    })
                }) != doom as ::core::ffi::c_int as ::core::ffi::c_uint
                    && cht_CheckCheat(
                        &raw mut cheat_commercial_noclip,
                        (*ev).data2 as ::core::ffi::c_char,
                    ) != 0
            {
                (*plyr).cheats ^= CF_NOCLIP as ::core::ffi::c_int;
                if (*plyr).cheats & CF_NOCLIP as ::core::ffi::c_int != 0 {
                    (*plyr).message = b"No Clipping Mode ON\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                } else {
                    (*plyr).message = b"No Clipping Mode OFF\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                }
            }
            i = 0 as ::core::ffi::c_int;
            while i < 6 as ::core::ffi::c_int {
                if cht_CheckCheat(
                    (&raw mut cheat_powerup as *mut cheatseq_t).offset(i as isize)
                        as *mut cheatseq_t,
                    (*ev).data2 as ::core::ffi::c_char,
                ) != 0
                {
                    if (*plyr).powers[i as usize] == 0 {
                        P_GivePower(plyr, i);
                    } else if i != pw_strength as ::core::ffi::c_int {
                        (*plyr).powers[i as usize] = 1 as ::core::ffi::c_int;
                    } else {
                        (*plyr).powers[i as usize] = 0 as ::core::ffi::c_int;
                    }
                    (*plyr).message = b"Power-up Toggled\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                }
                i += 1;
            }
            if cht_CheckCheat(
                (&raw mut cheat_powerup as *mut cheatseq_t).offset(6 as ::core::ffi::c_int as isize)
                    as *mut cheatseq_t,
                (*ev).data2 as ::core::ffi::c_char,
            ) != 0
            {
                (*plyr).message = b"inVuln, Str, Inviso, Rad, Allmap, or Lite-amp\0" as *const u8
                    as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            } else if cht_CheckCheat(&raw mut cheat_choppers, (*ev).data2 as ::core::ffi::c_char)
                != 0
            {
                (*plyr).weaponowned[wp_chainsaw as ::core::ffi::c_int as usize] = true_0 as boolean;
                (*plyr).powers[pw_invulnerability as ::core::ffi::c_int as usize] = true_0;
                (*plyr).message = b"... doesn't suck - GM\0" as *const u8
                    as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            } else if cht_CheckCheat(&raw mut cheat_mypos, (*ev).data2 as ::core::ffi::c_char) != 0
            {
                static mut buf_0: [::core::ffi::c_char; 52] = [0; 52];
                M_snprintf(
                    &raw mut buf_0 as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 52]>() as size_t,
                    b"ang=0x%x;x,y=(0x%x,0x%x)\0" as *const u8 as *const ::core::ffi::c_char,
                    (*players[consoleplayer as usize].mo).angle,
                    (*players[consoleplayer as usize].mo).x,
                    (*players[consoleplayer as usize].mo).y,
                );
                (*plyr).message = &raw mut buf_0 as *mut ::core::ffi::c_char;
            }
        }
        if netgame == 0
            && cht_CheckCheat(&raw mut cheat_clev, (*ev).data2 as ::core::ffi::c_char) != 0
        {
            let mut buf_1: [::core::ffi::c_char; 3] = [0; 3];
            let mut epsd: ::core::ffi::c_int = 0;
            let mut map: ::core::ffi::c_int = 0;
            cht_GetParam(
                &raw mut cheat_clev,
                &raw mut buf_1 as *mut ::core::ffi::c_char,
            );
            if gamemode as ::core::ffi::c_uint
                == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                epsd = 1 as ::core::ffi::c_int;
                map = (buf_1[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int - '0' as i32)
                    * 10 as ::core::ffi::c_int
                    + buf_1[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int
                    - '0' as i32;
            } else {
                epsd = buf_1[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int - '0' as i32;
                map = buf_1[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int - '0' as i32;
            }
            if gameversion as ::core::ffi::c_uint
                == exe_chex as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                epsd = 1 as ::core::ffi::c_int;
            }
            if epsd < 1 as ::core::ffi::c_int {
                return false_0 as boolean;
            }
            if map < 1 as ::core::ffi::c_int {
                return false_0 as boolean;
            }
            if gamemode as ::core::ffi::c_uint
                == retail as ::core::ffi::c_int as ::core::ffi::c_uint
                && (epsd > 4 as ::core::ffi::c_int || map > 9 as ::core::ffi::c_int)
            {
                return false_0 as boolean;
            }
            if gamemode as ::core::ffi::c_uint
                == registered as ::core::ffi::c_int as ::core::ffi::c_uint
                && (epsd > 3 as ::core::ffi::c_int || map > 9 as ::core::ffi::c_int)
            {
                return false_0 as boolean;
            }
            if gamemode as ::core::ffi::c_uint
                == shareware as ::core::ffi::c_int as ::core::ffi::c_uint
                && (epsd > 1 as ::core::ffi::c_int || map > 9 as ::core::ffi::c_int)
            {
                return false_0 as boolean;
            }
            if gamemode as ::core::ffi::c_uint
                == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
                && (epsd > 1 as ::core::ffi::c_int || map > 40 as ::core::ffi::c_int)
            {
                return false_0 as boolean;
            }
            (*plyr).message = b"Changing Level...\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            G_DeferedInitNew(gameskill, epsd, map);
        }
    }
    return false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn ST_calcPainOffset() -> ::core::ffi::c_int {
    let mut health: ::core::ffi::c_int = 0;
    static mut lastcalc: ::core::ffi::c_int = 0;
    static mut oldhealth: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    health = if (*plyr).health > 100 as ::core::ffi::c_int {
        100 as ::core::ffi::c_int
    } else {
        (*plyr).health
    };
    if health != oldhealth {
        lastcalc = ST_FACESTRIDE
            * ((100 as ::core::ffi::c_int - health) * ST_NUMPAINFACES / 101 as ::core::ffi::c_int);
        oldhealth = health;
    }
    return lastcalc;
}
#[no_mangle]
pub unsafe extern "C" fn ST_updateFaceWidget() {
    let mut i: ::core::ffi::c_int = 0;
    let mut badguyangle: angle_t = 0;
    let mut diffang: angle_t = 0;
    static mut lastattackdown: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    static mut priority: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut doevilgrin: boolean = 0;
    if priority < 10 as ::core::ffi::c_int {
        if (*plyr).health == 0 {
            priority = 9 as ::core::ffi::c_int;
            st_faceindex = ST_DEADFACE;
            st_facecount = 1 as ::core::ffi::c_int;
        }
    }
    if priority < 9 as ::core::ffi::c_int {
        if (*plyr).bonuscount != 0 {
            doevilgrin = false_0 as boolean;
            i = 0 as ::core::ffi::c_int;
            while i < NUMWEAPONS as ::core::ffi::c_int {
                if oldweaponsowned[i as usize] != (*plyr).weaponowned[i as usize] {
                    doevilgrin = true_0 as boolean;
                    oldweaponsowned[i as usize] = (*plyr).weaponowned[i as usize];
                }
                i += 1;
            }
            if doevilgrin != 0 {
                priority = 8 as ::core::ffi::c_int;
                st_facecount = ST_EVILGRINCOUNT;
                st_faceindex = ST_calcPainOffset() + ST_EVILGRINOFFSET;
            }
        }
    }
    if priority < 8 as ::core::ffi::c_int {
        if (*plyr).damagecount != 0 && !(*plyr).attacker.is_null() && (*plyr).attacker != (*plyr).mo
        {
            priority = 7 as ::core::ffi::c_int;
            if (*plyr).health - st_oldhealth > ST_MUCHPAIN {
                st_facecount = ST_TURNCOUNT;
                st_faceindex = ST_calcPainOffset() + ST_OUCHOFFSET;
            } else {
                badguyangle = R_PointToAngle2(
                    (*(*plyr).mo).x,
                    (*(*plyr).mo).y,
                    (*(*plyr).attacker).x,
                    (*(*plyr).attacker).y,
                );
                if badguyangle > (*(*plyr).mo).angle {
                    diffang = badguyangle.wrapping_sub((*(*plyr).mo).angle);
                    i = (diffang > ANG180) as ::core::ffi::c_int;
                } else {
                    diffang = (*(*plyr).mo).angle.wrapping_sub(badguyangle);
                    i = (diffang <= ANG180) as ::core::ffi::c_int;
                }
                st_facecount = ST_TURNCOUNT;
                st_faceindex = ST_calcPainOffset();
                if diffang < ANG45 as angle_t {
                    st_faceindex += ST_RAMPAGEOFFSET;
                } else if i != 0 {
                    st_faceindex += ST_TURNOFFSET;
                } else {
                    st_faceindex += ST_TURNOFFSET + 1 as ::core::ffi::c_int;
                }
            }
        }
    }
    if priority < 7 as ::core::ffi::c_int {
        if (*plyr).damagecount != 0 {
            if (*plyr).health - st_oldhealth > ST_MUCHPAIN {
                priority = 7 as ::core::ffi::c_int;
                st_facecount = ST_TURNCOUNT;
                st_faceindex = ST_calcPainOffset() + ST_OUCHOFFSET;
            } else {
                priority = 6 as ::core::ffi::c_int;
                st_facecount = ST_TURNCOUNT;
                st_faceindex = ST_calcPainOffset() + ST_RAMPAGEOFFSET;
            }
        }
    }
    if priority < 6 as ::core::ffi::c_int {
        if (*plyr).attackdown != 0 {
            if lastattackdown == -(1 as ::core::ffi::c_int) {
                lastattackdown = ST_RAMPAGEDELAY;
            } else {
                lastattackdown -= 1;
                if lastattackdown == 0 {
                    priority = 5 as ::core::ffi::c_int;
                    st_faceindex = ST_calcPainOffset() + ST_RAMPAGEOFFSET;
                    st_facecount = 1 as ::core::ffi::c_int;
                    lastattackdown = 1 as ::core::ffi::c_int;
                }
            }
        } else {
            lastattackdown = -(1 as ::core::ffi::c_int);
        }
    }
    if priority < 5 as ::core::ffi::c_int {
        if (*plyr).cheats & CF_GODMODE as ::core::ffi::c_int != 0
            || (*plyr).powers[pw_invulnerability as ::core::ffi::c_int as usize] != 0
        {
            priority = 4 as ::core::ffi::c_int;
            st_faceindex = ST_GODFACE;
            st_facecount = 1 as ::core::ffi::c_int;
        }
    }
    if st_facecount == 0 {
        st_faceindex = ST_calcPainOffset() + st_randomnumber % 3 as ::core::ffi::c_int;
        st_facecount = ST_STRAIGHTFACECOUNT;
        priority = 0 as ::core::ffi::c_int;
    }
    st_facecount -= 1;
}
#[no_mangle]
pub unsafe extern "C" fn ST_updateWidgets() {
    static mut largeammo: ::core::ffi::c_int = 1994 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    if weaponinfo[(*plyr).readyweapon as usize].ammo as ::core::ffi::c_uint
        == am_noammo as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        w_ready.num = &raw mut largeammo;
    } else {
        w_ready.num = (&raw mut (*plyr).ammo as *mut ::core::ffi::c_int).offset(
            (*(&raw mut weaponinfo as *mut weaponinfo_t).offset((*plyr).readyweapon as isize)).ammo
                as isize,
        ) as *mut ::core::ffi::c_int;
    }
    w_ready.data = (*plyr).readyweapon as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < 3 as ::core::ffi::c_int {
        keyboxes[i as usize] = if (*plyr).cards[i as usize] != 0 {
            i
        } else {
            -(1 as ::core::ffi::c_int)
        };
        if (*plyr).cards[(i + 3 as ::core::ffi::c_int) as usize] != 0 {
            keyboxes[i as usize] = i + 3 as ::core::ffi::c_int;
        }
        i += 1;
    }
    ST_updateFaceWidget();
    st_notdeathmatch = (deathmatch == 0) as ::core::ffi::c_int as boolean;
    st_armson = (st_statusbaron != 0 && deathmatch == 0) as ::core::ffi::c_int as boolean;
    st_fragson = (deathmatch != 0 && st_statusbaron != 0) as ::core::ffi::c_int as boolean;
    st_fragscount = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if i != consoleplayer {
            st_fragscount += (*plyr).frags[i as usize];
        } else {
            st_fragscount -= (*plyr).frags[i as usize];
        }
        i += 1;
    }
    st_msgcounter -= 1;
    if st_msgcounter == 0 {
        st_chat = st_oldchat;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ST_Ticker() {
    st_clock = st_clock.wrapping_add(1);
    st_randomnumber = M_Random();
    ST_updateWidgets();
    st_oldhealth = (*plyr).health;
}
static mut st_palette: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn ST_doPaletteStuff() {
    let mut palette: ::core::ffi::c_int = 0;
    let mut pal: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut cnt: ::core::ffi::c_int = 0;
    let mut bzc: ::core::ffi::c_int = 0;
    cnt = (*plyr).damagecount;
    if (*plyr).powers[pw_strength as ::core::ffi::c_int as usize] != 0 {
        bzc = 12 as ::core::ffi::c_int
            - ((*plyr).powers[pw_strength as ::core::ffi::c_int as usize]
                >> 6 as ::core::ffi::c_int);
        if bzc > cnt {
            cnt = bzc;
        }
    }
    if cnt != 0 {
        palette = cnt + 7 as ::core::ffi::c_int >> 3 as ::core::ffi::c_int;
        if palette >= NUMREDPALS {
            palette = NUMREDPALS - 1 as ::core::ffi::c_int;
        }
        palette += STARTREDPALS;
    } else if (*plyr).bonuscount != 0 {
        palette = (*plyr).bonuscount + 7 as ::core::ffi::c_int >> 3 as ::core::ffi::c_int;
        if palette >= NUMBONUSPALS {
            palette = NUMBONUSPALS - 1 as ::core::ffi::c_int;
        }
        palette += STARTBONUSPALS;
    } else if (*plyr).powers[pw_ironfeet as ::core::ffi::c_int as usize]
        > 4 as ::core::ffi::c_int * 32 as ::core::ffi::c_int
        || (*plyr).powers[pw_ironfeet as ::core::ffi::c_int as usize] & 8 as ::core::ffi::c_int != 0
    {
        palette = RADIATIONPAL;
    } else {
        palette = 0 as ::core::ffi::c_int;
    }
    if gameversion as ::core::ffi::c_uint == exe_chex as ::core::ffi::c_int as ::core::ffi::c_uint
        && palette >= STARTREDPALS
        && palette < STARTREDPALS + NUMREDPALS
    {
        palette = RADIATIONPAL;
    }
    if palette != st_palette {
        st_palette = palette;
        pal = (W_CacheLumpNum(lu_palette, PU_CACHE as ::core::ffi::c_int) as *mut byte)
            .offset((palette * 768 as ::core::ffi::c_int) as isize);
        I_SetPalette(pal);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ST_drawWidgets(mut refresh: boolean) {
    let mut i: ::core::ffi::c_int = 0;
    st_armson = (st_statusbaron != 0 && deathmatch == 0) as ::core::ffi::c_int as boolean;
    st_fragson = (deathmatch != 0 && st_statusbaron != 0) as ::core::ffi::c_int as boolean;
    STlib_updateNum(&raw mut w_ready, refresh);
    i = 0 as ::core::ffi::c_int;
    while i < 4 as ::core::ffi::c_int {
        STlib_updateNum(
            (&raw mut w_ammo as *mut st_number_t).offset(i as isize) as *mut st_number_t,
            refresh,
        );
        STlib_updateNum(
            (&raw mut w_maxammo as *mut st_number_t).offset(i as isize) as *mut st_number_t,
            refresh,
        );
        i += 1;
    }
    STlib_updatePercent(&raw mut w_health, refresh as ::core::ffi::c_int);
    STlib_updatePercent(&raw mut w_armor, refresh as ::core::ffi::c_int);
    STlib_updateBinIcon(&raw mut w_armsbg, refresh);
    i = 0 as ::core::ffi::c_int;
    while i < 6 as ::core::ffi::c_int {
        STlib_updateMultIcon(
            (&raw mut w_arms as *mut st_multicon_t).offset(i as isize) as *mut st_multicon_t,
            refresh,
        );
        i += 1;
    }
    STlib_updateMultIcon(&raw mut w_faces, refresh);
    i = 0 as ::core::ffi::c_int;
    while i < 3 as ::core::ffi::c_int {
        STlib_updateMultIcon(
            (&raw mut w_keyboxes as *mut st_multicon_t).offset(i as isize) as *mut st_multicon_t,
            refresh,
        );
        i += 1;
    }
    STlib_updateNum(&raw mut w_frags, refresh);
}
#[no_mangle]
pub unsafe extern "C" fn ST_doRefresh() {
    st_firsttime = false_0 as boolean;
    ST_refreshBackground();
    ST_drawWidgets(true_0 as boolean);
}
#[no_mangle]
pub unsafe extern "C" fn ST_diffDraw() {
    ST_drawWidgets(false_0 as boolean);
}
#[no_mangle]
pub unsafe extern "C" fn ST_Drawer(mut fullscreen: boolean, mut refresh: boolean) {
    st_statusbaron = (fullscreen == 0 || automapactive != 0) as ::core::ffi::c_int as boolean;
    st_firsttime = (st_firsttime != 0 || refresh != 0) as ::core::ffi::c_int as boolean;
    ST_doPaletteStuff();
    if st_firsttime != 0 {
        ST_doRefresh();
    } else {
        ST_diffDraw();
    };
}
unsafe extern "C" fn ST_loadUnloadGraphics(mut callback: load_callback_t) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut facenum: ::core::ffi::c_int = 0;
    let mut namebuf: [::core::ffi::c_char; 9] = [0; 9];
    i = 0 as ::core::ffi::c_int;
    while i < 10 as ::core::ffi::c_int {
        snprintf(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            9 as size_t,
            b"STTNUM%d\0" as *const u8 as *const ::core::ffi::c_char,
            i,
        );
        callback.expect("non-null function pointer")(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            (&raw mut tallnum as *mut *mut patch_t).offset(i as isize) as *mut *mut patch_t,
        );
        snprintf(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            9 as size_t,
            b"STYSNUM%d\0" as *const u8 as *const ::core::ffi::c_char,
            i,
        );
        callback.expect("non-null function pointer")(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            (&raw mut shortnum as *mut *mut patch_t).offset(i as isize) as *mut *mut patch_t,
        );
        i += 1;
    }
    callback.expect("non-null function pointer")(
        b"STTPRCNT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut tallpercent,
    );
    i = 0 as ::core::ffi::c_int;
    while i < NUMCARDS as ::core::ffi::c_int {
        snprintf(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            9 as size_t,
            b"STKEYS%d\0" as *const u8 as *const ::core::ffi::c_char,
            i,
        );
        callback.expect("non-null function pointer")(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            (&raw mut keys as *mut *mut patch_t).offset(i as isize) as *mut *mut patch_t,
        );
        i += 1;
    }
    callback.expect("non-null function pointer")(
        b"STARMS\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut armsbg,
    );
    i = 0 as ::core::ffi::c_int;
    while i < 6 as ::core::ffi::c_int {
        snprintf(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            9 as size_t,
            b"STGNUM%d\0" as *const u8 as *const ::core::ffi::c_char,
            i + 2 as ::core::ffi::c_int,
        );
        callback.expect("non-null function pointer")(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            (&raw mut *(&raw mut arms as *mut [*mut patch_t; 2]).offset(i as isize)
                as *mut *mut patch_t)
                .offset(0 as ::core::ffi::c_int as isize) as *mut *mut patch_t,
        );
        arms[i as usize][1 as ::core::ffi::c_int as usize] =
            shortnum[(i + 2 as ::core::ffi::c_int) as usize];
        i += 1;
    }
    snprintf(
        &raw mut namebuf as *mut ::core::ffi::c_char,
        9 as size_t,
        b"STFB%d\0" as *const u8 as *const ::core::ffi::c_char,
        consoleplayer,
    );
    callback.expect("non-null function pointer")(
        &raw mut namebuf as *mut ::core::ffi::c_char,
        &raw mut faceback,
    );
    callback.expect("non-null function pointer")(
        b"STBAR\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut sbar,
    );
    facenum = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < ST_NUMPAINFACES {
        j = 0 as ::core::ffi::c_int;
        while j < ST_NUMSTRAIGHTFACES {
            snprintf(
                &raw mut namebuf as *mut ::core::ffi::c_char,
                9 as size_t,
                b"STFST%d%d\0" as *const u8 as *const ::core::ffi::c_char,
                i,
                j,
            );
            callback.expect("non-null function pointer")(
                &raw mut namebuf as *mut ::core::ffi::c_char,
                (&raw mut faces as *mut *mut patch_t).offset(facenum as isize) as *mut *mut patch_t,
            );
            facenum += 1;
            j += 1;
        }
        snprintf(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            9 as size_t,
            b"STFTR%d0\0" as *const u8 as *const ::core::ffi::c_char,
            i,
        );
        callback.expect("non-null function pointer")(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            (&raw mut faces as *mut *mut patch_t).offset(facenum as isize) as *mut *mut patch_t,
        );
        facenum += 1;
        snprintf(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            9 as size_t,
            b"STFTL%d0\0" as *const u8 as *const ::core::ffi::c_char,
            i,
        );
        callback.expect("non-null function pointer")(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            (&raw mut faces as *mut *mut patch_t).offset(facenum as isize) as *mut *mut patch_t,
        );
        facenum += 1;
        snprintf(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            9 as size_t,
            b"STFOUCH%d\0" as *const u8 as *const ::core::ffi::c_char,
            i,
        );
        callback.expect("non-null function pointer")(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            (&raw mut faces as *mut *mut patch_t).offset(facenum as isize) as *mut *mut patch_t,
        );
        facenum += 1;
        snprintf(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            9 as size_t,
            b"STFEVL%d\0" as *const u8 as *const ::core::ffi::c_char,
            i,
        );
        callback.expect("non-null function pointer")(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            (&raw mut faces as *mut *mut patch_t).offset(facenum as isize) as *mut *mut patch_t,
        );
        facenum += 1;
        snprintf(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            9 as size_t,
            b"STFKILL%d\0" as *const u8 as *const ::core::ffi::c_char,
            i,
        );
        callback.expect("non-null function pointer")(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            (&raw mut faces as *mut *mut patch_t).offset(facenum as isize) as *mut *mut patch_t,
        );
        facenum += 1;
        i += 1;
    }
    callback.expect("non-null function pointer")(
        b"STFGOD0\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        (&raw mut faces as *mut *mut patch_t).offset(facenum as isize) as *mut *mut patch_t,
    );
    facenum += 1;
    callback.expect("non-null function pointer")(
        b"STFDEAD0\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        (&raw mut faces as *mut *mut patch_t).offset(facenum as isize) as *mut *mut patch_t,
    );
    facenum += 1;
}
unsafe extern "C" fn ST_loadCallback(
    mut lumpname: *mut ::core::ffi::c_char,
    mut variable: *mut *mut patch_t,
) {
    *variable = W_CacheLumpName(lumpname, PU_STATIC as ::core::ffi::c_int) as *mut patch_t;
}
#[no_mangle]
pub unsafe extern "C" fn ST_loadGraphics() {
    ST_loadUnloadGraphics(Some(
        ST_loadCallback as unsafe extern "C" fn(*mut ::core::ffi::c_char, *mut *mut patch_t) -> (),
    ));
}
#[no_mangle]
pub unsafe extern "C" fn ST_loadData() {
    lu_palette = W_GetNumForName(
        b"PLAYPAL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    ST_loadGraphics();
}
unsafe extern "C" fn ST_unloadCallback(
    mut lumpname: *mut ::core::ffi::c_char,
    mut variable: *mut *mut patch_t,
) {
    W_ReleaseLumpName(lumpname);
    *variable = ::core::ptr::null_mut::<patch_t>();
}
#[no_mangle]
pub unsafe extern "C" fn ST_unloadGraphics() {
    ST_loadUnloadGraphics(Some(
        ST_unloadCallback
            as unsafe extern "C" fn(*mut ::core::ffi::c_char, *mut *mut patch_t) -> (),
    ));
}
#[no_mangle]
pub unsafe extern "C" fn ST_unloadData() {
    ST_unloadGraphics();
}
#[no_mangle]
pub unsafe extern "C" fn ST_initData() {
    let mut i: ::core::ffi::c_int = 0;
    st_firsttime = true_0 as boolean;
    plyr = (&raw mut players as *mut player_t).offset(consoleplayer as isize) as *mut player_t;
    st_clock = 0 as ::core::ffi::c_uint;
    st_chatstate = StartChatState;
    st_gamestate = FirstPersonState;
    st_statusbaron = true_0 as boolean;
    st_chat = false_0 as boolean;
    st_oldchat = st_chat;
    st_cursoron = false_0 as boolean;
    st_faceindex = 0 as ::core::ffi::c_int;
    st_palette = -(1 as ::core::ffi::c_int);
    st_oldhealth = -(1 as ::core::ffi::c_int);
    i = 0 as ::core::ffi::c_int;
    while i < NUMWEAPONS as ::core::ffi::c_int {
        oldweaponsowned[i as usize] = (*plyr).weaponowned[i as usize];
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < 3 as ::core::ffi::c_int {
        keyboxes[i as usize] = -(1 as ::core::ffi::c_int);
        i += 1;
    }
    STlib_init();
}
#[no_mangle]
pub unsafe extern "C" fn ST_createWidgets() {
    let mut i: ::core::ffi::c_int = 0;
    STlib_initNum(
        &raw mut w_ready,
        ST_AMMOX,
        ST_AMMOY,
        &raw mut tallnum as *mut *mut patch_t,
        (&raw mut (*plyr).ammo as *mut ::core::ffi::c_int).offset(
            (*(&raw mut weaponinfo as *mut weaponinfo_t).offset((*plyr).readyweapon as isize)).ammo
                as isize,
        ) as *mut ::core::ffi::c_int,
        &raw mut st_statusbaron,
        ST_AMMOWIDTH,
    );
    w_ready.data = (*plyr).readyweapon as ::core::ffi::c_int;
    STlib_initPercent(
        &raw mut w_health,
        ST_HEALTHX,
        ST_HEALTHY,
        &raw mut tallnum as *mut *mut patch_t,
        &raw mut (*plyr).health,
        &raw mut st_statusbaron,
        tallpercent,
    );
    STlib_initBinIcon(
        &raw mut w_armsbg,
        ST_ARMSBGX,
        ST_ARMSBGY,
        armsbg,
        &raw mut st_notdeathmatch,
        &raw mut st_statusbaron,
    );
    i = 0 as ::core::ffi::c_int;
    while i < 6 as ::core::ffi::c_int {
        STlib_initMultIcon(
            (&raw mut w_arms as *mut st_multicon_t).offset(i as isize) as *mut st_multicon_t,
            ST_ARMSX + i % 3 as ::core::ffi::c_int * ST_ARMSXSPACE,
            ST_ARMSY + i / 3 as ::core::ffi::c_int * ST_ARMSYSPACE,
            &raw mut *(&raw mut arms as *mut [*mut patch_t; 2]).offset(i as isize)
                as *mut *mut patch_t,
            (&raw mut (*plyr).weaponowned as *mut boolean)
                .offset((i + 1 as ::core::ffi::c_int) as isize) as *mut boolean
                as *mut ::core::ffi::c_int,
            &raw mut st_armson,
        );
        i += 1;
    }
    STlib_initNum(
        &raw mut w_frags,
        ST_FRAGSX,
        ST_FRAGSY,
        &raw mut tallnum as *mut *mut patch_t,
        &raw mut st_fragscount,
        &raw mut st_fragson,
        ST_FRAGSWIDTH,
    );
    STlib_initMultIcon(
        &raw mut w_faces,
        ST_FACESX,
        ST_FACESY,
        &raw mut faces as *mut *mut patch_t,
        &raw mut st_faceindex,
        &raw mut st_statusbaron,
    );
    STlib_initPercent(
        &raw mut w_armor,
        ST_ARMORX,
        ST_ARMORY,
        &raw mut tallnum as *mut *mut patch_t,
        &raw mut (*plyr).armorpoints,
        &raw mut st_statusbaron,
        tallpercent,
    );
    STlib_initMultIcon(
        (&raw mut w_keyboxes as *mut st_multicon_t).offset(0 as ::core::ffi::c_int as isize)
            as *mut st_multicon_t,
        ST_KEY0X,
        ST_KEY0Y,
        &raw mut keys as *mut *mut patch_t,
        (&raw mut keyboxes as *mut ::core::ffi::c_int).offset(0 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_int,
        &raw mut st_statusbaron,
    );
    STlib_initMultIcon(
        (&raw mut w_keyboxes as *mut st_multicon_t).offset(1 as ::core::ffi::c_int as isize)
            as *mut st_multicon_t,
        ST_KEY1X,
        ST_KEY1Y,
        &raw mut keys as *mut *mut patch_t,
        (&raw mut keyboxes as *mut ::core::ffi::c_int).offset(1 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_int,
        &raw mut st_statusbaron,
    );
    STlib_initMultIcon(
        (&raw mut w_keyboxes as *mut st_multicon_t).offset(2 as ::core::ffi::c_int as isize)
            as *mut st_multicon_t,
        ST_KEY2X,
        ST_KEY2Y,
        &raw mut keys as *mut *mut patch_t,
        (&raw mut keyboxes as *mut ::core::ffi::c_int).offset(2 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_int,
        &raw mut st_statusbaron,
    );
    STlib_initNum(
        (&raw mut w_ammo as *mut st_number_t).offset(0 as ::core::ffi::c_int as isize)
            as *mut st_number_t,
        ST_AMMO0X,
        ST_AMMO0Y,
        &raw mut shortnum as *mut *mut patch_t,
        (&raw mut (*plyr).ammo as *mut ::core::ffi::c_int).offset(0 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_int,
        &raw mut st_statusbaron,
        ST_AMMO0WIDTH,
    );
    STlib_initNum(
        (&raw mut w_ammo as *mut st_number_t).offset(1 as ::core::ffi::c_int as isize)
            as *mut st_number_t,
        ST_AMMO1X,
        ST_AMMO1Y,
        &raw mut shortnum as *mut *mut patch_t,
        (&raw mut (*plyr).ammo as *mut ::core::ffi::c_int).offset(1 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_int,
        &raw mut st_statusbaron,
        ST_AMMO1WIDTH,
    );
    STlib_initNum(
        (&raw mut w_ammo as *mut st_number_t).offset(2 as ::core::ffi::c_int as isize)
            as *mut st_number_t,
        ST_AMMO2X,
        ST_AMMO2Y,
        &raw mut shortnum as *mut *mut patch_t,
        (&raw mut (*plyr).ammo as *mut ::core::ffi::c_int).offset(2 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_int,
        &raw mut st_statusbaron,
        ST_AMMO2WIDTH,
    );
    STlib_initNum(
        (&raw mut w_ammo as *mut st_number_t).offset(3 as ::core::ffi::c_int as isize)
            as *mut st_number_t,
        ST_AMMO3X,
        ST_AMMO3Y,
        &raw mut shortnum as *mut *mut patch_t,
        (&raw mut (*plyr).ammo as *mut ::core::ffi::c_int).offset(3 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_int,
        &raw mut st_statusbaron,
        ST_AMMO3WIDTH,
    );
    STlib_initNum(
        (&raw mut w_maxammo as *mut st_number_t).offset(0 as ::core::ffi::c_int as isize)
            as *mut st_number_t,
        ST_MAXAMMO0X,
        ST_MAXAMMO0Y,
        &raw mut shortnum as *mut *mut patch_t,
        (&raw mut (*plyr).maxammo as *mut ::core::ffi::c_int)
            .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_int,
        &raw mut st_statusbaron,
        ST_MAXAMMO0WIDTH,
    );
    STlib_initNum(
        (&raw mut w_maxammo as *mut st_number_t).offset(1 as ::core::ffi::c_int as isize)
            as *mut st_number_t,
        ST_MAXAMMO1X,
        ST_MAXAMMO1Y,
        &raw mut shortnum as *mut *mut patch_t,
        (&raw mut (*plyr).maxammo as *mut ::core::ffi::c_int)
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_int,
        &raw mut st_statusbaron,
        ST_MAXAMMO1WIDTH,
    );
    STlib_initNum(
        (&raw mut w_maxammo as *mut st_number_t).offset(2 as ::core::ffi::c_int as isize)
            as *mut st_number_t,
        ST_MAXAMMO2X,
        ST_MAXAMMO2Y,
        &raw mut shortnum as *mut *mut patch_t,
        (&raw mut (*plyr).maxammo as *mut ::core::ffi::c_int)
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_int,
        &raw mut st_statusbaron,
        ST_MAXAMMO2WIDTH,
    );
    STlib_initNum(
        (&raw mut w_maxammo as *mut st_number_t).offset(3 as ::core::ffi::c_int as isize)
            as *mut st_number_t,
        ST_MAXAMMO3X,
        ST_MAXAMMO3Y,
        &raw mut shortnum as *mut *mut patch_t,
        (&raw mut (*plyr).maxammo as *mut ::core::ffi::c_int)
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_int,
        &raw mut st_statusbaron,
        ST_MAXAMMO3WIDTH,
    );
}
static mut st_stopped: boolean = true_0 as boolean;
#[no_mangle]
pub unsafe extern "C" fn ST_Start() {
    if st_stopped == 0 {
        ST_Stop();
    }
    ST_initData();
    ST_createWidgets();
    st_stopped = false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn ST_Stop() {
    if st_stopped != 0 {
        return;
    }
    I_SetPalette(W_CacheLumpNum(lu_palette, PU_CACHE as ::core::ffi::c_int) as *mut byte);
    st_stopped = true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn ST_Init() {
    ST_loadData();
    st_backing_screen = Z_Malloc(
        ST_WIDTH * ST_HEIGHT,
        PU_STATIC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut byte;
}
unsafe extern "C" fn run_static_initializers() {
    cheat_clev = cheatseq_t {
        sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
            *b"idclev\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
        sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
        parameter_chars: 2 as ::core::ffi::c_int,
        chars_read: 0 as size_t,
        param_chars_read: 0 as ::core::ffi::c_int,
        parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"\0\0\0\0\0"),
    };
    cheat_mypos = cheatseq_t {
        sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
            *b"idmypos\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
        sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as size_t)
            .wrapping_sub(1 as size_t),
        parameter_chars: 0 as ::core::ffi::c_int,
        chars_read: 0 as size_t,
        param_chars_read: 0 as ::core::ffi::c_int,
        parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"\0\0\0\0\0"),
    };
    cheat_choppers = cheatseq_t {
        sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
            *b"idchoppers\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
        sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        parameter_chars: 0 as ::core::ffi::c_int,
        chars_read: 0 as size_t,
        param_chars_read: 0 as ::core::ffi::c_int,
        parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"\0\0\0\0\0"),
    };
    cheat_powerup = [
        cheatseq_t {
            sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
                *b"idbeholdv\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
            parameter_chars: 0 as ::core::ffi::c_int,
            chars_read: 0 as size_t,
            param_chars_read: 0 as ::core::ffi::c_int,
            parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(
                *b"\0\0\0\0\0",
            ),
        },
        cheatseq_t {
            sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
                *b"idbeholds\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
            parameter_chars: 0 as ::core::ffi::c_int,
            chars_read: 0 as size_t,
            param_chars_read: 0 as ::core::ffi::c_int,
            parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(
                *b"\0\0\0\0\0",
            ),
        },
        cheatseq_t {
            sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
                *b"idbeholdi\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
            parameter_chars: 0 as ::core::ffi::c_int,
            chars_read: 0 as size_t,
            param_chars_read: 0 as ::core::ffi::c_int,
            parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(
                *b"\0\0\0\0\0",
            ),
        },
        cheatseq_t {
            sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
                *b"idbeholdr\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
            parameter_chars: 0 as ::core::ffi::c_int,
            chars_read: 0 as size_t,
            param_chars_read: 0 as ::core::ffi::c_int,
            parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(
                *b"\0\0\0\0\0",
            ),
        },
        cheatseq_t {
            sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
                *b"idbeholda\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
            parameter_chars: 0 as ::core::ffi::c_int,
            chars_read: 0 as size_t,
            param_chars_read: 0 as ::core::ffi::c_int,
            parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(
                *b"\0\0\0\0\0",
            ),
        },
        cheatseq_t {
            sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
                *b"idbeholdl\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as size_t)
                .wrapping_sub(1 as size_t),
            parameter_chars: 0 as ::core::ffi::c_int,
            chars_read: 0 as size_t,
            param_chars_read: 0 as ::core::ffi::c_int,
            parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(
                *b"\0\0\0\0\0",
            ),
        },
        cheatseq_t {
            sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
                *b"idbehold\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t)
                .wrapping_sub(1 as size_t),
            parameter_chars: 0 as ::core::ffi::c_int,
            chars_read: 0 as size_t,
            param_chars_read: 0 as ::core::ffi::c_int,
            parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(
                *b"\0\0\0\0\0",
            ),
        },
    ];
    cheat_commercial_noclip = cheatseq_t {
        sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
            *b"idclip\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
        sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as size_t)
            .wrapping_sub(1 as size_t),
        parameter_chars: 0 as ::core::ffi::c_int,
        chars_read: 0 as size_t,
        param_chars_read: 0 as ::core::ffi::c_int,
        parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"\0\0\0\0\0"),
    };
    cheat_noclip = cheatseq_t {
        sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
            *b"idspispopd\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
        sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as size_t)
            .wrapping_sub(1 as size_t),
        parameter_chars: 0 as ::core::ffi::c_int,
        chars_read: 0 as size_t,
        param_chars_read: 0 as ::core::ffi::c_int,
        parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"\0\0\0\0\0"),
    };
    cheat_mus = cheatseq_t {
        sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
            *b"idmus\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
        sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
        parameter_chars: 2 as ::core::ffi::c_int,
        chars_read: 0 as size_t,
        param_chars_read: 0 as ::core::ffi::c_int,
        parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"\0\0\0\0\0"),
    };
    cheat_ammo = cheatseq_t {
        sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
            *b"idkfa\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
        sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
        parameter_chars: 0 as ::core::ffi::c_int,
        chars_read: 0 as size_t,
        param_chars_read: 0 as ::core::ffi::c_int,
        parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"\0\0\0\0\0"),
    };
    cheat_ammonokey = cheatseq_t {
        sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
            *b"idfa\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
        sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
            .wrapping_sub(1 as size_t),
        parameter_chars: 0 as ::core::ffi::c_int,
        chars_read: 0 as size_t,
        param_chars_read: 0 as ::core::ffi::c_int,
        parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"\0\0\0\0\0"),
    };
    cheat_god = cheatseq_t {
        sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
            *b"iddqd\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
        sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as size_t)
            .wrapping_sub(1 as size_t),
        parameter_chars: 0 as ::core::ffi::c_int,
        chars_read: 0 as size_t,
        param_chars_read: 0 as ::core::ffi::c_int,
        parameter_buf: ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"\0\0\0\0\0"),
    };
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
