use crate::types::*;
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
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strtol(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_long;
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn remove(__filename: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn rename(
        __old: *const ::core::ffi::c_char,
        __new: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn ftell(__stream: *mut FILE) -> ::core::ffi::c_long;
    fn I_GetTime() -> ::core::ffi::c_int;
    static mut singletics: boolean;
    static mut ticdup: ::core::ffi::c_int;
    static mut gametic: ::core::ffi::c_int;
    static finesine: [fixed_t; 10240];
    static mut finecosine: *const fixed_t;
    static finetangent: [fixed_t; 4096];
    static mut states: [state_t; 967];
    static mut mobjinfo: [mobjinfo_t; 137];
    static mut nomonsters: boolean;
    static mut respawnparm: boolean;
    static mut fastparm: boolean;
    static mut gamemode: GameMode_t;
    static mut gamemission: GameMission_t;
    static mut gameversion: GameVersion_t;
    static mut automapactive: boolean;
    static mut leveltime: ::core::ffi::c_int;
    static mut deathmatchstarts: [mapthing_t; 10];
    static mut deathmatch_p: *mut mapthing_t;
    static mut playerstarts: [mapthing_t; 4];
    static mut wipegamestate: gamestate_t;
    static mut mouseSensitivity: ::core::ffi::c_int;
    static mut skyflatnum: ::core::ffi::c_int;
    static mut rndindex: ::core::ffi::c_int;
    static mut netcmds: *mut ticcmd_t;
    fn P_SpawnPlayer(mthing: *mut mapthing_t);
    static mut setsizeneeded: boolean;
    fn R_ExecuteSetViewSize();
    fn Z_Malloc(
        size: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
        ptr: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn Z_Free(ptr: *mut ::core::ffi::c_void);
    fn Z_CheckHeap();
    static mut myargv: *mut *mut ::core::ffi::c_char;
    fn M_CheckParm(check: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn M_CheckParmWithArgs(
        check: *mut ::core::ffi::c_char,
        num_args: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    static mut key_right: ::core::ffi::c_int;
    static mut key_left: ::core::ffi::c_int;
    static mut key_up: ::core::ffi::c_int;
    static mut key_down: ::core::ffi::c_int;
    static mut key_strafeleft: ::core::ffi::c_int;
    static mut key_straferight: ::core::ffi::c_int;
    static mut key_fire: ::core::ffi::c_int;
    static mut key_use: ::core::ffi::c_int;
    static mut key_strafe: ::core::ffi::c_int;
    static mut key_speed: ::core::ffi::c_int;
    static mut key_pause: ::core::ffi::c_int;
    static mut key_weapon1: ::core::ffi::c_int;
    static mut key_weapon2: ::core::ffi::c_int;
    static mut key_weapon3: ::core::ffi::c_int;
    static mut key_weapon4: ::core::ffi::c_int;
    static mut key_weapon5: ::core::ffi::c_int;
    static mut key_weapon6: ::core::ffi::c_int;
    static mut key_weapon7: ::core::ffi::c_int;
    static mut key_weapon8: ::core::ffi::c_int;
    static mut key_demo_quit: ::core::ffi::c_int;
    static mut key_spy: ::core::ffi::c_int;
    static mut key_prevweapon: ::core::ffi::c_int;
    static mut key_nextweapon: ::core::ffi::c_int;
    static mut mousebfire: ::core::ffi::c_int;
    static mut mousebstrafe: ::core::ffi::c_int;
    static mut mousebforward: ::core::ffi::c_int;
    static mut mousebstrafeleft: ::core::ffi::c_int;
    static mut mousebstraferight: ::core::ffi::c_int;
    static mut mousebbackward: ::core::ffi::c_int;
    static mut mousebuse: ::core::ffi::c_int;
    static mut mousebprevweapon: ::core::ffi::c_int;
    static mut mousebnextweapon: ::core::ffi::c_int;
    static mut joybfire: ::core::ffi::c_int;
    static mut joybstrafe: ::core::ffi::c_int;
    static mut joybuse: ::core::ffi::c_int;
    static mut joybspeed: ::core::ffi::c_int;
    static mut joybstrafeleft: ::core::ffi::c_int;
    static mut joybstraferight: ::core::ffi::c_int;
    static mut joybprevweapon: ::core::ffi::c_int;
    static mut joybnextweapon: ::core::ffi::c_int;
    static mut dclick_use: ::core::ffi::c_int;
    fn M_WriteFile(
        name: *mut ::core::ffi::c_char,
        source: *mut ::core::ffi::c_void,
        length: ::core::ffi::c_int,
    ) -> boolean;
    fn M_TempFile(s: *mut ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn M_StringCopy(
        dest: *mut ::core::ffi::c_char,
        src: *const ::core::ffi::c_char,
        dest_size: size_t,
    ) -> boolean;
    fn M_snprintf(
        buf: *mut ::core::ffi::c_char,
        buf_len: size_t,
        s: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn M_StartControlPanel();
    fn P_Random() -> ::core::ffi::c_int;
    fn M_ClearRandom();
    fn I_Quit();
    fn I_Error(error: *mut ::core::ffi::c_char, ...);
    fn P_SetupLevel(
        episode: ::core::ffi::c_int,
        map: ::core::ffi::c_int,
        playermask: ::core::ffi::c_int,
        skill: skill_t,
    );
    fn P_TempSaveGameFile() -> *mut ::core::ffi::c_char;
    fn P_SaveGameFile(slot: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn P_ReadSaveGameHeader() -> boolean;
    fn P_WriteSaveGameHeader(description: *mut ::core::ffi::c_char);
    fn P_ReadSaveGameEOF() -> boolean;
    fn P_WriteSaveGameEOF();
    fn P_ArchivePlayers();
    fn P_UnArchivePlayers();
    fn P_ArchiveWorld();
    fn P_UnArchiveWorld();
    fn P_ArchiveThinkers();
    fn P_UnArchiveThinkers();
    fn P_ArchiveSpecials();
    fn P_UnArchiveSpecials();
    static mut save_stream: *mut FILE;
    static mut savegame_error: boolean;
    fn P_Ticker();
    fn D_PageTicker();
    fn D_AdvanceDemo();
    fn WI_Ticker();
    fn WI_Start(wbstartstruct: *mut wbstartstruct_t);
    fn WI_End();
    fn HU_Responder(ev: *mut event_t) -> boolean;
    fn HU_Ticker();
    fn HU_dequeueChatChar() -> ::core::ffi::c_char;
    fn ST_Responder(ev: *mut event_t) -> boolean;
    fn ST_Ticker();
    fn AM_Responder(ev: *mut event_t) -> boolean;
    fn AM_Ticker();
    fn AM_Stop();
    fn StatCopy(stats: *mut wbstartstruct_t);
    fn V_ScreenShot(format: *mut ::core::ffi::c_char);
    fn W_CheckNumForName(name: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn W_CacheLumpName(
        name: *mut ::core::ffi::c_char,
        tag: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn W_ReleaseLumpName(name: *mut ::core::ffi::c_char);
    fn R_FlatNumForName(name: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn R_TextureNumForName(name: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn R_PointInSubsector(x: fixed_t, y: fixed_t) -> *mut subsector_t;
    fn R_FillBackScreen();
    fn P_SpawnMobj(x: fixed_t, y: fixed_t, z: fixed_t, type_0: mobjtype_t) -> *mut mobj_t;
    fn P_RemoveMobj(th: *mut mobj_t);
    fn P_CheckPosition(thing: *mut mobj_t, x: fixed_t, y: fixed_t) -> boolean;
    static mut maxammo: [::core::ffi::c_int; 4];
    fn S_StartSound(origin: *mut ::core::ffi::c_void, sound_id: ::core::ffi::c_int);
    fn S_PauseSound();
    fn S_ResumeSound();
    static mut skytexture: ::core::ffi::c_int;
    fn F_Responder(ev: *mut event_t) -> boolean;
    fn F_Ticker();
    fn F_StartFinale();
}
#[inline]
unsafe extern "C" fn atoi(mut __nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return strtol(
        __nptr,
        NULL as *mut *mut ::core::ffi::c_char,
        10 as ::core::ffi::c_int,
    ) as ::core::ffi::c_int;
}
#[no_mangle]
pub static mut oldgamestate: gamestate_t = GS_LEVEL;
#[no_mangle]
pub static mut gameaction: gameaction_t = ga_nothing;
#[no_mangle]
pub static mut gamestate: gamestate_t = GS_LEVEL;
#[no_mangle]
pub static mut gameskill: skill_t = sk_baby;
#[no_mangle]
pub static mut respawnmonsters: boolean = 0;
#[no_mangle]
pub static mut gameepisode: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut gamemap: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut timelimit: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut paused: boolean = 0;
#[no_mangle]
pub static mut sendpause: boolean = 0;
#[no_mangle]
pub static mut sendsave: boolean = 0;
#[no_mangle]
pub static mut usergame: boolean = 0;
#[no_mangle]
pub static mut timingdemo: boolean = 0;
#[no_mangle]
pub static mut nodrawers: boolean = 0;
#[no_mangle]
pub static mut starttime: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut viewactive: boolean = 0;
#[no_mangle]
pub static mut deathmatch: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut netgame: boolean = 0;
#[no_mangle]
pub static mut playeringame: [boolean; 4] = [0; 4];
#[no_mangle]
pub static mut players: [player_t; 4] = [player_s {
    mo: ::core::ptr::null::<mobj_t>() as *mut mobj_t,
    playerstate: PST_LIVE,
    cmd: ticcmd_t {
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
    },
    viewz: 0,
    viewheight: 0,
    deltaviewheight: 0,
    bob: 0,
    health: 0,
    armorpoints: 0,
    armortype: 0,
    powers: [0; 6],
    cards: [0; 6],
    backpack: 0,
    frags: [0; 4],
    readyweapon: wp_fist,
    pendingweapon: wp_fist,
    weaponowned: [0; 9],
    ammo: [0; 4],
    maxammo: [0; 4],
    attackdown: 0,
    usedown: 0,
    cheats: 0,
    refire: 0,
    killcount: 0,
    itemcount: 0,
    secretcount: 0,
    message: ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char,
    damagecount: 0,
    bonuscount: 0,
    attacker: ::core::ptr::null::<mobj_t>() as *mut mobj_t,
    extralight: 0,
    fixedcolormap: 0,
    colormap: 0,
    psprites: [pspdef_t {
        state: ::core::ptr::null::<state_t>() as *mut state_t,
        tics: 0,
        sx: 0,
        sy: 0,
    }; 2],
    didsecret: 0,
}; 4];
#[no_mangle]
pub static mut turbodetected: [boolean; 4] = [0; 4];
#[no_mangle]
pub static mut consoleplayer: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut displayplayer: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut levelstarttic: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut totalkills: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut totalitems: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut totalsecret: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut demoname: *mut ::core::ffi::c_char =
    ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
#[no_mangle]
pub static mut demorecording: boolean = 0;
#[no_mangle]
pub static mut longtics: boolean = 0;
#[no_mangle]
pub static mut lowres_turn: boolean = 0;
#[no_mangle]
pub static mut demoplayback: boolean = 0;
#[no_mangle]
pub static mut netdemo: boolean = 0;
#[no_mangle]
pub static mut demobuffer: *mut byte = ::core::ptr::null::<byte>() as *mut byte;
#[no_mangle]
pub static mut demo_p: *mut byte = ::core::ptr::null::<byte>() as *mut byte;
#[no_mangle]
pub static mut demoend: *mut byte = ::core::ptr::null::<byte>() as *mut byte;
#[no_mangle]
pub static mut singledemo: boolean = 0;
#[no_mangle]
pub static mut precache: boolean = true_0 as boolean;
#[no_mangle]
pub static mut testcontrols: boolean = false_0 as boolean;
#[no_mangle]
pub static mut testcontrols_mousespeed: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut wminfo: wbstartstruct_t = wbstartstruct_t {
    epsd: 0,
    didsecret: 0,
    last: 0,
    next: 0,
    maxkills: 0,
    maxitems: 0,
    maxsecret: 0,
    maxfrags: 0,
    partime: 0,
    pnum: 0,
    plyr: [wbplayerstruct_t {
        in_0: 0,
        skills: 0,
        sitems: 0,
        ssecret: 0,
        stime: 0,
        frags: [0; 4],
        score: 0,
    }; 4],
};
#[no_mangle]
pub static mut consistancy: [[byte; 128]; 4] = [[0; 128]; 4];
#[no_mangle]
pub static mut forwardmove: [fixed_t; 2] = [0x19 as ::core::ffi::c_int, 0x32 as ::core::ffi::c_int];
#[no_mangle]
pub static mut sidemove: [fixed_t; 2] = [0x18 as ::core::ffi::c_int, 0x28 as ::core::ffi::c_int];
#[no_mangle]
pub static mut angleturn: [fixed_t; 3] = [
    640 as ::core::ffi::c_int,
    1280 as ::core::ffi::c_int,
    320 as ::core::ffi::c_int,
];
static mut weapon_keys: [*mut ::core::ffi::c_int; 8] = unsafe {
    [
        &raw const key_weapon1 as *mut ::core::ffi::c_int,
        &raw const key_weapon2 as *mut ::core::ffi::c_int,
        &raw const key_weapon3 as *mut ::core::ffi::c_int,
        &raw const key_weapon4 as *mut ::core::ffi::c_int,
        &raw const key_weapon5 as *mut ::core::ffi::c_int,
        &raw const key_weapon6 as *mut ::core::ffi::c_int,
        &raw const key_weapon7 as *mut ::core::ffi::c_int,
        &raw const key_weapon8 as *mut ::core::ffi::c_int,
    ]
};
static mut next_weapon: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut weapon_order_table: [C2RustUnnamed_8f3a1846; 9] = [
    C2RustUnnamed_8f3a1846 {
        weapon: wp_fist,
        weapon_num: wp_fist,
    },
    C2RustUnnamed_8f3a1846 {
        weapon: wp_chainsaw,
        weapon_num: wp_fist,
    },
    C2RustUnnamed_8f3a1846 {
        weapon: wp_pistol,
        weapon_num: wp_pistol,
    },
    C2RustUnnamed_8f3a1846 {
        weapon: wp_shotgun,
        weapon_num: wp_shotgun,
    },
    C2RustUnnamed_8f3a1846 {
        weapon: wp_supershotgun,
        weapon_num: wp_shotgun,
    },
    C2RustUnnamed_8f3a1846 {
        weapon: wp_chaingun,
        weapon_num: wp_chaingun,
    },
    C2RustUnnamed_8f3a1846 {
        weapon: wp_missile,
        weapon_num: wp_missile,
    },
    C2RustUnnamed_8f3a1846 {
        weapon: wp_plasma,
        weapon_num: wp_plasma,
    },
    C2RustUnnamed_8f3a1846 {
        weapon: wp_bfg,
        weapon_num: wp_bfg,
    },
];
static mut gamekeydown: [boolean; 256] = [0; 256];
static mut turnheld: ::core::ffi::c_int = 0;
static mut mousearray: [boolean; 9] = [0; 9];
static mut mousebuttons: *mut boolean = ::core::ptr::null::<boolean>() as *mut boolean;
#[no_mangle]
pub static mut mousex: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut mousey: ::core::ffi::c_int = 0;
static mut dclicktime: ::core::ffi::c_int = 0;
static mut dclickstate: boolean = 0;
static mut dclicks: ::core::ffi::c_int = 0;
static mut dclicktime2: ::core::ffi::c_int = 0;
static mut dclickstate2: boolean = 0;
static mut dclicks2: ::core::ffi::c_int = 0;
static mut joyxmove: ::core::ffi::c_int = 0;
static mut joyymove: ::core::ffi::c_int = 0;
static mut joystrafemove: ::core::ffi::c_int = 0;
static mut joyarray: [boolean; 21] = [0; 21];
static mut joybuttons: *mut boolean = ::core::ptr::null::<boolean>() as *mut boolean;
static mut savegameslot: ::core::ffi::c_int = 0;
static mut savedescription: [::core::ffi::c_char; 32] = [0; 32];
#[no_mangle]
pub static mut bodyque: [*mut mobj_t; 32] = [::core::ptr::null::<mobj_t>() as *mut mobj_t; 32];
#[no_mangle]
pub static mut bodyqueslot: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut vanilla_savegame_limit: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub static mut vanilla_demo_limit: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn G_CmdChecksum(mut cmd: *mut ticcmd_t) -> ::core::ffi::c_int {
    let mut i: size_t = 0;
    let mut sum: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    i = 0 as size_t;
    while i
        < (::core::mem::size_of::<ticcmd_t>() as usize)
            .wrapping_div(4 as usize)
            .wrapping_sub(1 as usize)
    {
        sum += *(cmd as *mut ::core::ffi::c_int).offset(i as isize);
        i = i.wrapping_add(1);
    }
    return sum;
}
unsafe extern "C" fn WeaponSelectable(mut weapon: weapontype_t) -> boolean {
    if weapon as ::core::ffi::c_uint == wp_supershotgun as ::core::ffi::c_int as ::core::ffi::c_uint
        && (if gamemission as ::core::ffi::c_uint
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
    {
        return false_0 as boolean;
    }
    if (weapon as ::core::ffi::c_uint == wp_plasma as ::core::ffi::c_int as ::core::ffi::c_uint
        || weapon as ::core::ffi::c_uint == wp_bfg as ::core::ffi::c_int as ::core::ffi::c_uint)
        && gamemission as ::core::ffi::c_uint == doom as ::core::ffi::c_int as ::core::ffi::c_uint
        && gamemode as ::core::ffi::c_uint == shareware as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return false_0 as boolean;
    }
    if players[consoleplayer as usize].weaponowned[weapon as usize] == 0 {
        return false_0 as boolean;
    }
    if weapon as ::core::ffi::c_uint == wp_fist as ::core::ffi::c_int as ::core::ffi::c_uint
        && players[consoleplayer as usize].weaponowned[wp_chainsaw as ::core::ffi::c_int as usize]
            != 0
        && players[consoleplayer as usize].powers[pw_strength as ::core::ffi::c_int as usize] == 0
    {
        return false_0 as boolean;
    }
    return true_0 as boolean;
}
unsafe extern "C" fn G_NextWeapon(mut direction: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut weapon: weapontype_t = wp_fist;
    let mut start_i: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    if players[consoleplayer as usize].pendingweapon as ::core::ffi::c_uint
        == wp_nochange as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        weapon = players[consoleplayer as usize].readyweapon;
    } else {
        weapon = players[consoleplayer as usize].pendingweapon;
    }
    i = 0 as ::core::ffi::c_int;
    while (i as usize)
        < (::core::mem::size_of::<[C2RustUnnamed_8f3a1846; 9]>() as usize)
            .wrapping_div(::core::mem::size_of::<C2RustUnnamed_8f3a1846>() as usize)
    {
        if weapon_order_table[i as usize].weapon as ::core::ffi::c_uint
            == weapon as ::core::ffi::c_uint
        {
            break;
        }
        i += 1;
    }
    start_i = i;
    loop {
        i += direction;
        i = (i as usize)
            .wrapping_add(
                (::core::mem::size_of::<[C2RustUnnamed_8f3a1846; 9]>() as usize)
                    .wrapping_div(::core::mem::size_of::<C2RustUnnamed_8f3a1846>() as usize),
            )
            .wrapping_rem(
                (::core::mem::size_of::<[C2RustUnnamed_8f3a1846; 9]>() as usize)
                    .wrapping_div(::core::mem::size_of::<C2RustUnnamed_8f3a1846>() as usize),
            ) as ::core::ffi::c_int;
        if !(i != start_i && WeaponSelectable(weapon_order_table[i as usize].weapon) == 0) {
            break;
        }
    }
    return weapon_order_table[i as usize].weapon_num as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn G_BuildTiccmd(mut cmd: *mut ticcmd_t, mut maketic: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    let mut strafe: boolean = 0;
    let mut bstrafe: boolean = 0;
    let mut speed: ::core::ffi::c_int = 0;
    let mut tspeed: ::core::ffi::c_int = 0;
    let mut forward: ::core::ffi::c_int = 0;
    let mut side: ::core::ffi::c_int = 0;
    memset(
        cmd as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ticcmd_t>() as size_t,
    );
    (*cmd).consistancy = consistancy[consoleplayer as usize][(maketic % BACKUPTICS) as usize];
    strafe = (gamekeydown[key_strafe as usize] != 0
        || *mousebuttons.offset(mousebstrafe as isize) != 0
        || *joybuttons.offset(joybstrafe as isize) != 0) as ::core::ffi::c_int
        as boolean;
    speed = (key_speed >= NUMKEYS
        || joybspeed >= MAX_JOY_BUTTONS
        || gamekeydown[key_speed as usize] != 0
        || *joybuttons.offset(joybspeed as isize) != 0) as ::core::ffi::c_int;
    side = 0 as ::core::ffi::c_int;
    forward = side;
    if joyxmove < 0 as ::core::ffi::c_int
        || joyxmove > 0 as ::core::ffi::c_int
        || gamekeydown[key_right as usize] != 0
        || gamekeydown[key_left as usize] != 0
    {
        turnheld += ticdup;
    } else {
        turnheld = 0 as ::core::ffi::c_int;
    }
    if turnheld < SLOWTURNTICS {
        tspeed = 2 as ::core::ffi::c_int;
    } else {
        tspeed = speed;
    }
    if strafe != 0 {
        if gamekeydown[key_right as usize] != 0 {
            side += sidemove[speed as usize] as ::core::ffi::c_int;
        }
        if gamekeydown[key_left as usize] != 0 {
            side -= sidemove[speed as usize] as ::core::ffi::c_int;
        }
        if joyxmove > 0 as ::core::ffi::c_int {
            side += sidemove[speed as usize] as ::core::ffi::c_int;
        }
        if joyxmove < 0 as ::core::ffi::c_int {
            side -= sidemove[speed as usize] as ::core::ffi::c_int;
        }
    } else {
        if gamekeydown[key_right as usize] != 0 {
            (*cmd).angleturn = ((*cmd).angleturn as ::core::ffi::c_int
                - angleturn[tspeed as usize] as ::core::ffi::c_int)
                as ::core::ffi::c_short;
        }
        if gamekeydown[key_left as usize] != 0 {
            (*cmd).angleturn = ((*cmd).angleturn as ::core::ffi::c_int
                + angleturn[tspeed as usize] as ::core::ffi::c_int)
                as ::core::ffi::c_short;
        }
        if joyxmove > 0 as ::core::ffi::c_int {
            (*cmd).angleturn = ((*cmd).angleturn as ::core::ffi::c_int
                - angleturn[tspeed as usize] as ::core::ffi::c_int)
                as ::core::ffi::c_short;
        }
        if joyxmove < 0 as ::core::ffi::c_int {
            (*cmd).angleturn = ((*cmd).angleturn as ::core::ffi::c_int
                + angleturn[tspeed as usize] as ::core::ffi::c_int)
                as ::core::ffi::c_short;
        }
    }
    if gamekeydown[key_up as usize] != 0 {
        forward += forwardmove[speed as usize] as ::core::ffi::c_int;
    }
    if gamekeydown[key_down as usize] != 0 {
        forward -= forwardmove[speed as usize] as ::core::ffi::c_int;
    }
    if joyymove < 0 as ::core::ffi::c_int {
        forward += forwardmove[speed as usize] as ::core::ffi::c_int;
    }
    if joyymove > 0 as ::core::ffi::c_int {
        forward -= forwardmove[speed as usize] as ::core::ffi::c_int;
    }
    if gamekeydown[key_strafeleft as usize] != 0
        || *joybuttons.offset(joybstrafeleft as isize) != 0
        || *mousebuttons.offset(mousebstrafeleft as isize) != 0
        || joystrafemove < 0 as ::core::ffi::c_int
    {
        side -= sidemove[speed as usize] as ::core::ffi::c_int;
    }
    if gamekeydown[key_straferight as usize] != 0
        || *joybuttons.offset(joybstraferight as isize) != 0
        || *mousebuttons.offset(mousebstraferight as isize) != 0
        || joystrafemove > 0 as ::core::ffi::c_int
    {
        side += sidemove[speed as usize] as ::core::ffi::c_int;
    }
    (*cmd).chatchar = HU_dequeueChatChar() as byte;
    if gamekeydown[key_fire as usize] != 0
        || *mousebuttons.offset(mousebfire as isize) != 0
        || *joybuttons.offset(joybfire as isize) != 0
    {
        (*cmd).buttons =
            ((*cmd).buttons as ::core::ffi::c_int | BT_ATTACK as ::core::ffi::c_int) as byte;
    }
    if gamekeydown[key_use as usize] != 0
        || *joybuttons.offset(joybuse as isize) != 0
        || *mousebuttons.offset(mousebuse as isize) != 0
    {
        (*cmd).buttons =
            ((*cmd).buttons as ::core::ffi::c_int | BT_USE as ::core::ffi::c_int) as byte;
        dclicks = 0 as ::core::ffi::c_int;
    }
    if gamestate as ::core::ffi::c_uint == GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint
        && next_weapon != 0 as ::core::ffi::c_int
    {
        i = G_NextWeapon(next_weapon);
        (*cmd).buttons =
            ((*cmd).buttons as ::core::ffi::c_int | BT_CHANGE as ::core::ffi::c_int) as byte;
        (*cmd).buttons = ((*cmd).buttons as ::core::ffi::c_int
            | i << BT_WEAPONSHIFT as ::core::ffi::c_int) as byte;
    } else {
        i = 0 as ::core::ffi::c_int;
        while (i as usize)
            < (::core::mem::size_of::<[*mut ::core::ffi::c_int; 8]>() as usize)
                .wrapping_div(::core::mem::size_of::<*mut ::core::ffi::c_int>() as usize)
        {
            let mut key: ::core::ffi::c_int = *weapon_keys[i as usize];
            if gamekeydown[key as usize] != 0 {
                (*cmd).buttons = ((*cmd).buttons as ::core::ffi::c_int
                    | BT_CHANGE as ::core::ffi::c_int) as byte;
                (*cmd).buttons = ((*cmd).buttons as ::core::ffi::c_int
                    | i << BT_WEAPONSHIFT as ::core::ffi::c_int)
                    as byte;
                break;
            } else {
                i += 1;
            }
        }
    }
    next_weapon = 0 as ::core::ffi::c_int;
    if *mousebuttons.offset(mousebforward as isize) != 0 {
        forward += forwardmove[speed as usize] as ::core::ffi::c_int;
    }
    if *mousebuttons.offset(mousebbackward as isize) != 0 {
        forward -= forwardmove[speed as usize] as ::core::ffi::c_int;
    }
    if dclick_use != 0 {
        if *mousebuttons.offset(mousebforward as isize) != dclickstate
            && dclicktime > 1 as ::core::ffi::c_int
        {
            dclickstate = *mousebuttons.offset(mousebforward as isize);
            if dclickstate != 0 {
                dclicks += 1;
            }
            if dclicks == 2 as ::core::ffi::c_int {
                (*cmd).buttons =
                    ((*cmd).buttons as ::core::ffi::c_int | BT_USE as ::core::ffi::c_int) as byte;
                dclicks = 0 as ::core::ffi::c_int;
            } else {
                dclicktime = 0 as ::core::ffi::c_int;
            }
        } else {
            dclicktime += ticdup;
            if dclicktime > 20 as ::core::ffi::c_int {
                dclicks = 0 as ::core::ffi::c_int;
                dclickstate = 0 as boolean;
            }
        }
        bstrafe = (*mousebuttons.offset(mousebstrafe as isize) != 0
            || *joybuttons.offset(joybstrafe as isize) != 0) as ::core::ffi::c_int
            as boolean;
        if bstrafe != dclickstate2 && dclicktime2 > 1 as ::core::ffi::c_int {
            dclickstate2 = bstrafe;
            if dclickstate2 != 0 {
                dclicks2 += 1;
            }
            if dclicks2 == 2 as ::core::ffi::c_int {
                (*cmd).buttons =
                    ((*cmd).buttons as ::core::ffi::c_int | BT_USE as ::core::ffi::c_int) as byte;
                dclicks2 = 0 as ::core::ffi::c_int;
            } else {
                dclicktime2 = 0 as ::core::ffi::c_int;
            }
        } else {
            dclicktime2 += ticdup;
            if dclicktime2 > 20 as ::core::ffi::c_int {
                dclicks2 = 0 as ::core::ffi::c_int;
                dclickstate2 = 0 as boolean;
            }
        }
    }
    forward += mousey;
    if strafe != 0 {
        side += mousex * 2 as ::core::ffi::c_int;
    } else {
        (*cmd).angleturn = ((*cmd).angleturn as ::core::ffi::c_int
            - mousex * 0x8 as ::core::ffi::c_int)
            as ::core::ffi::c_short;
    }
    if mousex == 0 as ::core::ffi::c_int {
        testcontrols_mousespeed = 0 as ::core::ffi::c_int;
    }
    mousey = 0 as ::core::ffi::c_int;
    mousex = mousey;
    if forward > forwardmove[1 as ::core::ffi::c_int as usize] {
        forward = forwardmove[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
    } else if forward < -forwardmove[1 as ::core::ffi::c_int as usize] {
        forward = -forwardmove[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
    }
    if side > forwardmove[1 as ::core::ffi::c_int as usize] {
        side = forwardmove[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
    } else if side < -forwardmove[1 as ::core::ffi::c_int as usize] {
        side = -forwardmove[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
    }
    (*cmd).forwardmove =
        ((*cmd).forwardmove as ::core::ffi::c_int + forward) as ::core::ffi::c_schar;
    (*cmd).sidemove = ((*cmd).sidemove as ::core::ffi::c_int + side) as ::core::ffi::c_schar;
    if sendpause != 0 {
        sendpause = false_0 as boolean;
        (*cmd).buttons =
            (BT_SPECIAL as ::core::ffi::c_int | BTS_PAUSE as ::core::ffi::c_int) as byte;
    }
    if sendsave != 0 {
        sendsave = false_0 as boolean;
        (*cmd).buttons = (BT_SPECIAL as ::core::ffi::c_int
            | BTS_SAVEGAME as ::core::ffi::c_int
            | savegameslot << BTS_SAVESHIFT as ::core::ffi::c_int) as byte;
    }
    if lowres_turn != 0 {
        static mut carry: ::core::ffi::c_short = 0 as ::core::ffi::c_short;
        let mut desired_angleturn: ::core::ffi::c_short = 0;
        desired_angleturn = ((*cmd).angleturn as ::core::ffi::c_int + carry as ::core::ffi::c_int)
            as ::core::ffi::c_short;
        (*cmd).angleturn = (desired_angleturn as ::core::ffi::c_int + 128 as ::core::ffi::c_int
            & 0xff00 as ::core::ffi::c_int) as ::core::ffi::c_short;
        carry = (desired_angleturn as ::core::ffi::c_int - (*cmd).angleturn as ::core::ffi::c_int)
            as ::core::ffi::c_short;
    }
}
#[no_mangle]
pub unsafe extern "C" fn G_DoLoadLevel() {
    let mut i: ::core::ffi::c_int = 0;
    skyflatnum = R_FlatNumForName(
        b"F_SKY1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    if gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        && (gameversion as ::core::ffi::c_uint
            == exe_final2 as ::core::ffi::c_int as ::core::ffi::c_uint
            || gameversion as ::core::ffi::c_uint
                == exe_chex as ::core::ffi::c_int as ::core::ffi::c_uint)
    {
        let mut skytexturename: *mut ::core::ffi::c_char =
            ::core::ptr::null_mut::<::core::ffi::c_char>();
        if gamemap < 12 as ::core::ffi::c_int {
            skytexturename =
                b"SKY1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        } else if gamemap < 21 as ::core::ffi::c_int {
            skytexturename =
                b"SKY2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        } else {
            skytexturename =
                b"SKY3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
        skytexturename = skytexturename;
        skytexture = R_TextureNumForName(skytexturename);
    }
    levelstarttic = gametic;
    if wipegamestate as ::core::ffi::c_uint == GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        wipegamestate = 4294967295 as gamestate_t;
    }
    gamestate = GS_LEVEL;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        turbodetected[i as usize] = false_0 as boolean;
        if playeringame[i as usize] != 0
            && players[i as usize].playerstate as ::core::ffi::c_uint
                == PST_DEAD as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            players[i as usize].playerstate = PST_REBORN;
        }
        memset(
            &raw mut (*(&raw mut players as *mut player_t).offset(i as isize)).frags
                as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<[::core::ffi::c_int; 4]>() as size_t,
        );
        i += 1;
    }
    P_SetupLevel(gameepisode, gamemap, 0 as ::core::ffi::c_int, gameskill);
    displayplayer = consoleplayer;
    gameaction = ga_nothing;
    Z_CheckHeap();
    memset(
        &raw mut gamekeydown as *mut boolean as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[boolean; 256]>() as size_t,
    );
    joystrafemove = 0 as ::core::ffi::c_int;
    joyymove = joystrafemove;
    joyxmove = joyymove;
    mousey = 0 as ::core::ffi::c_int;
    mousex = mousey;
    paused = false_0 as boolean;
    sendsave = paused;
    sendpause = sendsave;
    memset(
        &raw mut mousearray as *mut boolean as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[boolean; 9]>() as size_t,
    );
    memset(
        &raw mut joyarray as *mut boolean as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[boolean; 21]>() as size_t,
    );
    if testcontrols != 0 {
        players[consoleplayer as usize].message = b"Press escape to quit.\0" as *const u8
            as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    }
}
unsafe extern "C" fn SetJoyButtons(mut buttons_mask: ::core::ffi::c_uint) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < MAX_JOY_BUTTONS {
        let mut button_on: ::core::ffi::c_int =
            (buttons_mask & ((1 as ::core::ffi::c_int) << i) as ::core::ffi::c_uint
                != 0 as ::core::ffi::c_uint) as ::core::ffi::c_int;
        if *joybuttons.offset(i as isize) == 0 && button_on != 0 {
            if i == joybprevweapon {
                next_weapon = -(1 as ::core::ffi::c_int);
            } else if i == joybnextweapon {
                next_weapon = 1 as ::core::ffi::c_int;
            }
        }
        *joybuttons.offset(i as isize) = button_on as boolean;
        i += 1;
    }
}
unsafe extern "C" fn SetMouseButtons(mut buttons_mask: ::core::ffi::c_uint) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < MAX_MOUSE_BUTTONS {
        let mut button_on: ::core::ffi::c_uint =
            (buttons_mask & ((1 as ::core::ffi::c_int) << i) as ::core::ffi::c_uint
                != 0 as ::core::ffi::c_uint) as ::core::ffi::c_int
                as ::core::ffi::c_uint;
        if *mousebuttons.offset(i as isize) == 0 && button_on != 0 {
            if i == mousebprevweapon {
                next_weapon = -(1 as ::core::ffi::c_int);
            } else if i == mousebnextweapon {
                next_weapon = 1 as ::core::ffi::c_int;
            }
        }
        *mousebuttons.offset(i as isize) = button_on as boolean;
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn G_Responder(mut ev: *mut event_t) -> boolean {
    if gamestate as ::core::ffi::c_uint == GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*ev).type_0 as ::core::ffi::c_uint
            == ev_keydown as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*ev).data1 == key_spy
        && (singledemo != 0 || deathmatch == 0)
    {
        loop {
            displayplayer += 1;
            if displayplayer == MAXPLAYERS {
                displayplayer = 0 as ::core::ffi::c_int;
            }
            if !(playeringame[displayplayer as usize] == 0 && displayplayer != consoleplayer) {
                break;
            }
        }
        return true_0 as boolean;
    }
    if gameaction as ::core::ffi::c_uint == ga_nothing as ::core::ffi::c_int as ::core::ffi::c_uint
        && singledemo == 0
        && (demoplayback != 0
            || gamestate as ::core::ffi::c_uint
                == GS_DEMOSCREEN as ::core::ffi::c_int as ::core::ffi::c_uint)
    {
        if (*ev).type_0 as ::core::ffi::c_uint
            == ev_keydown as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*ev).type_0 as ::core::ffi::c_uint
                == ev_mouse as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*ev).data1 != 0
            || (*ev).type_0 as ::core::ffi::c_uint
                == ev_joystick as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*ev).data1 != 0
        {
            M_StartControlPanel();
            return true_0 as boolean;
        }
        return false_0 as boolean;
    }
    if gamestate as ::core::ffi::c_uint == GS_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint {
        if HU_Responder(ev) != 0 {
            return true_0 as boolean;
        }
        if ST_Responder(ev) != 0 {
            return true_0 as boolean;
        }
        if AM_Responder(ev) != 0 {
            return true_0 as boolean;
        }
    }
    if gamestate as ::core::ffi::c_uint == GS_FINALE as ::core::ffi::c_int as ::core::ffi::c_uint {
        if F_Responder(ev) != 0 {
            return true_0 as boolean;
        }
    }
    if testcontrols != 0
        && (*ev).type_0 as ::core::ffi::c_uint
            == ev_mouse as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        testcontrols_mousespeed = abs((*ev).data2);
    }
    if (*ev).type_0 as ::core::ffi::c_uint
        == ev_keydown as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*ev).data1 == key_prevweapon
    {
        next_weapon = -(1 as ::core::ffi::c_int);
    } else if (*ev).type_0 as ::core::ffi::c_uint
        == ev_keydown as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*ev).data1 == key_nextweapon
    {
        next_weapon = 1 as ::core::ffi::c_int;
    }
    match (*ev).type_0 as ::core::ffi::c_uint {
        0 => {
            if (*ev).data1 == key_pause {
                sendpause = true_0 as boolean;
            } else if (*ev).data1 < NUMKEYS {
                gamekeydown[(*ev).data1 as usize] = true_0 as boolean;
            }
            return true_0 as boolean;
        }
        1 => {
            if (*ev).data1 < NUMKEYS {
                gamekeydown[(*ev).data1 as usize] = false_0 as boolean;
            }
            return false_0 as boolean;
        }
        2 => {
            SetMouseButtons((*ev).data1 as ::core::ffi::c_uint);
            mousex = (*ev).data2 * (mouseSensitivity + 5 as ::core::ffi::c_int)
                / 10 as ::core::ffi::c_int;
            mousey = (*ev).data3 * (mouseSensitivity + 5 as ::core::ffi::c_int)
                / 10 as ::core::ffi::c_int;
            return true_0 as boolean;
        }
        3 => {
            SetJoyButtons((*ev).data1 as ::core::ffi::c_uint);
            joyxmove = (*ev).data2;
            joyymove = (*ev).data3;
            joystrafemove = (*ev).data4;
            return true_0 as boolean;
        }
        _ => {}
    }
    return false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn G_Ticker() {
    let mut i: ::core::ffi::c_int = 0;
    let mut buf: ::core::ffi::c_int = 0;
    let mut cmd: *mut ticcmd_t = ::core::ptr::null_mut::<ticcmd_t>();
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if playeringame[i as usize] != 0
            && players[i as usize].playerstate as ::core::ffi::c_uint
                == PST_REBORN as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            G_DoReborn(i);
        }
        i += 1;
    }
    while gameaction as ::core::ffi::c_uint
        != ga_nothing as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        match gameaction as ::core::ffi::c_uint {
            1 => {
                G_DoLoadLevel();
            }
            2 => {
                G_DoNewGame();
            }
            3 => {
                G_DoLoadGame();
            }
            4 => {
                G_DoSaveGame();
            }
            5 => {
                G_DoPlayDemo();
            }
            6 => {
                G_DoCompleted();
            }
            7 => {
                F_StartFinale();
            }
            8 => {
                G_DoWorldDone();
            }
            9 => {
                V_ScreenShot(
                    b"DOOM%02i.%s\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                );
                players[consoleplayer as usize].message = b"screen shot\0" as *const u8
                    as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
                gameaction = ga_nothing;
            }
            0 | _ => {}
        }
    }
    buf = gametic / ticdup % BACKUPTICS;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if playeringame[i as usize] != 0 {
            cmd = &raw mut (*(&raw mut players as *mut player_t).offset(i as isize)).cmd;
            memcpy(
                cmd as *mut ::core::ffi::c_void,
                netcmds.offset(i as isize) as *mut ticcmd_t as *const ::core::ffi::c_void,
                ::core::mem::size_of::<ticcmd_t>() as size_t,
            );
            if demoplayback != 0 {
                G_ReadDemoTiccmd(cmd);
            }
            if demorecording != 0 {
                G_WriteDemoTiccmd(cmd);
            }
            if (*cmd).forwardmove as ::core::ffi::c_int > TURBOTHRESHOLD {
                turbodetected[i as usize] = true_0 as boolean;
            }
            if gametic & 31 as ::core::ffi::c_int == 0 as ::core::ffi::c_int
                && (gametic >> 5 as ::core::ffi::c_int) % MAXPLAYERS == i
                && turbodetected[i as usize] != 0
            {
                static mut turbomessage: [::core::ffi::c_char; 80] = [0; 80];
                extern "C" {
                    static mut player_names: [*mut ::core::ffi::c_char; 4];
                }
                M_snprintf(
                    &raw mut turbomessage as *mut ::core::ffi::c_char,
                    ::core::mem::size_of::<[::core::ffi::c_char; 80]>() as size_t,
                    b"%s is turbo!\0" as *const u8 as *const ::core::ffi::c_char,
                    player_names[i as usize],
                );
                players[consoleplayer as usize].message =
                    &raw mut turbomessage as *mut ::core::ffi::c_char;
                turbodetected[i as usize] = false_0 as boolean;
            }
            if netgame != 0 && netdemo == 0 && gametic % ticdup == 0 {
                if gametic > BACKUPTICS
                    && consistancy[i as usize][buf as usize] as ::core::ffi::c_int
                        != (*cmd).consistancy as ::core::ffi::c_int
                {
                    I_Error(
                        b"consistency failure (%i should be %i)\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (*cmd).consistancy as ::core::ffi::c_int,
                        consistancy[i as usize][buf as usize] as ::core::ffi::c_int,
                    );
                }
                if !players[i as usize].mo.is_null() {
                    consistancy[i as usize][buf as usize] = (*players[i as usize].mo).x as byte;
                } else {
                    consistancy[i as usize][buf as usize] = rndindex as byte;
                }
            }
        }
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if playeringame[i as usize] != 0 {
            if players[i as usize].cmd.buttons as ::core::ffi::c_int
                & BT_SPECIAL as ::core::ffi::c_int
                != 0
            {
                match players[i as usize].cmd.buttons as ::core::ffi::c_int
                    & BT_SPECIALMASK as ::core::ffi::c_int
                {
                    1 => {
                        paused ^= 1 as boolean;
                        if paused != 0 {
                            S_PauseSound();
                        } else {
                            S_ResumeSound();
                        }
                    }
                    2 => {
                        if savedescription[0 as ::core::ffi::c_int as usize] == 0 {
                            M_StringCopy(
                                &raw mut savedescription as *mut ::core::ffi::c_char,
                                b"NET GAME\0" as *const u8 as *const ::core::ffi::c_char,
                                ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
                            );
                        }
                        savegameslot = (players[i as usize].cmd.buttons as ::core::ffi::c_int
                            & BTS_SAVEMASK as ::core::ffi::c_int)
                            >> BTS_SAVESHIFT as ::core::ffi::c_int;
                        gameaction = ga_savegame;
                    }
                    _ => {}
                }
            }
        }
        i += 1;
    }
    if oldgamestate as ::core::ffi::c_uint
        == GS_INTERMISSION as ::core::ffi::c_int as ::core::ffi::c_uint
        && gamestate as ::core::ffi::c_uint
            != GS_INTERMISSION as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        WI_End();
    }
    oldgamestate = gamestate;
    match gamestate as ::core::ffi::c_uint {
        0 => {
            P_Ticker();
            ST_Ticker();
            AM_Ticker();
            HU_Ticker();
        }
        1 => {
            WI_Ticker();
        }
        2 => {
            F_Ticker();
        }
        3 => {
            D_PageTicker();
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn G_InitPlayer(mut player: ::core::ffi::c_int) {
    G_PlayerReborn(player);
}
#[no_mangle]
pub unsafe extern "C" fn G_PlayerFinishLevel(mut player: ::core::ffi::c_int) {
    let mut p: *mut player_t = ::core::ptr::null_mut::<player_t>();
    p = (&raw mut players as *mut player_t).offset(player as isize) as *mut player_t;
    memset(
        &raw mut (*p).powers as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[::core::ffi::c_int; 6]>() as size_t,
    );
    memset(
        &raw mut (*p).cards as *mut boolean as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[boolean; 6]>() as size_t,
    );
    (*(*p).mo).flags &= !(MF_SHADOW as ::core::ffi::c_int);
    (*p).extralight = 0 as ::core::ffi::c_int;
    (*p).fixedcolormap = 0 as ::core::ffi::c_int;
    (*p).damagecount = 0 as ::core::ffi::c_int;
    (*p).bonuscount = 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn G_PlayerReborn(mut player: ::core::ffi::c_int) {
    let mut p: *mut player_t = ::core::ptr::null_mut::<player_t>();
    let mut i: ::core::ffi::c_int = 0;
    let mut frags: [::core::ffi::c_int; 4] = [0; 4];
    let mut killcount: ::core::ffi::c_int = 0;
    let mut itemcount: ::core::ffi::c_int = 0;
    let mut secretcount: ::core::ffi::c_int = 0;
    memcpy(
        &raw mut frags as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
        &raw mut (*(&raw mut players as *mut player_t).offset(player as isize)).frags
            as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_int; 4]>() as size_t,
    );
    killcount = players[player as usize].killcount;
    itemcount = players[player as usize].itemcount;
    secretcount = players[player as usize].secretcount;
    p = (&raw mut players as *mut player_t).offset(player as isize) as *mut player_t;
    memset(
        p as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<player_t>() as size_t,
    );
    memcpy(
        &raw mut (*(&raw mut players as *mut player_t).offset(player as isize)).frags
            as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
        &raw mut frags as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_int; 4]>() as size_t,
    );
    players[player as usize].killcount = killcount;
    players[player as usize].itemcount = itemcount;
    players[player as usize].secretcount = secretcount;
    (*p).attackdown = true_0;
    (*p).usedown = (*p).attackdown;
    (*p).playerstate = PST_LIVE;
    (*p).health = deh_initial_health;
    (*p).pendingweapon = wp_pistol;
    (*p).readyweapon = (*p).pendingweapon;
    (*p).weaponowned[wp_fist as ::core::ffi::c_int as usize] = true_0 as boolean;
    (*p).weaponowned[wp_pistol as ::core::ffi::c_int as usize] = true_0 as boolean;
    (*p).ammo[am_clip as ::core::ffi::c_int as usize] = deh_initial_bullets;
    i = 0 as ::core::ffi::c_int;
    while i < NUMAMMO as ::core::ffi::c_int {
        (*p).maxammo[i as usize] = maxammo[i as usize];
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn G_CheckSpot(
    mut playernum: ::core::ffi::c_int,
    mut mthing: *mut mapthing_t,
) -> boolean {
    let mut x: fixed_t = 0;
    let mut y: fixed_t = 0;
    let mut ss: *mut subsector_t = ::core::ptr::null_mut::<subsector_t>();
    let mut mo: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut i: ::core::ffi::c_int = 0;
    if players[playernum as usize].mo.is_null() {
        i = 0 as ::core::ffi::c_int;
        while i < playernum {
            if (*players[i as usize].mo).x == ((*mthing).x as ::core::ffi::c_int) << FRACBITS
                && (*players[i as usize].mo).y == ((*mthing).y as ::core::ffi::c_int) << FRACBITS
            {
                return false_0 as boolean;
            }
            i += 1;
        }
        return true_0 as boolean;
    }
    x = (((*mthing).x as ::core::ffi::c_int) << FRACBITS) as fixed_t;
    y = (((*mthing).y as ::core::ffi::c_int) << FRACBITS) as fixed_t;
    if P_CheckPosition(players[playernum as usize].mo, x, y) == 0 {
        return false_0 as boolean;
    }
    if bodyqueslot >= BODYQUESIZE {
        P_RemoveMobj(bodyque[(bodyqueslot % BODYQUESIZE) as usize]);
    }
    bodyque[(bodyqueslot % BODYQUESIZE) as usize] = players[playernum as usize].mo;
    bodyqueslot += 1;
    ss = R_PointInSubsector(x, y);
    let mut xa: fixed_t = 0;
    let mut ya: fixed_t = 0;
    let mut an: ::core::ffi::c_int = 0;
    an = (ANG45 >> ANGLETOFINESHIFT)
        * ((*mthing).angle as ::core::ffi::c_int / 45 as ::core::ffi::c_int);
    match an {
        4096 => {
            xa = finetangent[2048 as ::core::ffi::c_int as usize];
            ya = finetangent[0 as ::core::ffi::c_int as usize];
        }
        5120 => {
            xa = finetangent[3072 as ::core::ffi::c_int as usize];
            ya = finetangent[1024 as ::core::ffi::c_int as usize];
        }
        6144 => {
            xa = finesine[0 as ::core::ffi::c_int as usize];
            ya = finetangent[2048 as ::core::ffi::c_int as usize];
        }
        7168 => {
            xa = finesine[1024 as ::core::ffi::c_int as usize];
            ya = finetangent[3072 as ::core::ffi::c_int as usize];
        }
        0 | 1024 | 2048 | 3072 => {
            xa = *finecosine.offset(an as isize);
            ya = finesine[an as usize];
        }
        _ => {
            I_Error(
                b"G_CheckSpot: unexpected angle %d\n\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                an,
            );
            ya = 0 as ::core::ffi::c_int as fixed_t;
            xa = ya;
        }
    }
    mo = P_SpawnMobj(
        x + 20 as fixed_t * xa,
        y + 20 as fixed_t * ya,
        (*(*ss).sector).floorheight,
        MT_TFOG,
    );
    if players[consoleplayer as usize].viewz != 1 as ::core::ffi::c_int {
        S_StartSound(
            mo as *mut ::core::ffi::c_void,
            sfx_telept as ::core::ffi::c_int,
        );
    }
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn G_DeathMatchSpawnPlayer(mut playernum: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut selections: ::core::ffi::c_int = 0;
    selections = deathmatch_p.offset_from(&raw mut deathmatchstarts as *mut mapthing_t)
        as ::core::ffi::c_long as ::core::ffi::c_int;
    if selections < 4 as ::core::ffi::c_int {
        I_Error(
            b"Only %i deathmatch spots, 4 required\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            selections,
        );
    }
    j = 0 as ::core::ffi::c_int;
    while j < 20 as ::core::ffi::c_int {
        i = P_Random() % selections;
        if G_CheckSpot(
            playernum,
            (&raw mut deathmatchstarts as *mut mapthing_t).offset(i as isize) as *mut mapthing_t,
        ) != 0
        {
            deathmatchstarts[i as usize].type_0 =
                (playernum + 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
            P_SpawnPlayer(
                (&raw mut deathmatchstarts as *mut mapthing_t).offset(i as isize)
                    as *mut mapthing_t,
            );
            return;
        }
        j += 1;
    }
    P_SpawnPlayer(
        (&raw mut playerstarts as *mut mapthing_t).offset(playernum as isize) as *mut mapthing_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn G_DoReborn(mut playernum: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    if netgame == 0 {
        gameaction = ga_loadlevel;
    } else {
        (*players[playernum as usize].mo).player = ::core::ptr::null_mut::<player_s>();
        if deathmatch != 0 {
            G_DeathMatchSpawnPlayer(playernum);
            return;
        }
        if G_CheckSpot(
            playernum,
            (&raw mut playerstarts as *mut mapthing_t).offset(playernum as isize)
                as *mut mapthing_t,
        ) != 0
        {
            P_SpawnPlayer(
                (&raw mut playerstarts as *mut mapthing_t).offset(playernum as isize)
                    as *mut mapthing_t,
            );
            return;
        }
        i = 0 as ::core::ffi::c_int;
        while i < MAXPLAYERS {
            if G_CheckSpot(
                playernum,
                (&raw mut playerstarts as *mut mapthing_t).offset(i as isize) as *mut mapthing_t,
            ) != 0
            {
                playerstarts[i as usize].type_0 =
                    (playernum + 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
                P_SpawnPlayer(
                    (&raw mut playerstarts as *mut mapthing_t).offset(i as isize)
                        as *mut mapthing_t,
                );
                playerstarts[i as usize].type_0 =
                    (i + 1 as ::core::ffi::c_int) as ::core::ffi::c_short;
                return;
            }
            i += 1;
        }
        P_SpawnPlayer(
            (&raw mut playerstarts as *mut mapthing_t).offset(playernum as isize)
                as *mut mapthing_t,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn G_ScreenShot() {
    gameaction = ga_screenshot;
}
#[no_mangle]
pub static mut pars: [[::core::ffi::c_int; 10]; 4] = [
    [0 as ::core::ffi::c_int; 10],
    [
        0 as ::core::ffi::c_int,
        30 as ::core::ffi::c_int,
        75 as ::core::ffi::c_int,
        120 as ::core::ffi::c_int,
        90 as ::core::ffi::c_int,
        165 as ::core::ffi::c_int,
        180 as ::core::ffi::c_int,
        180 as ::core::ffi::c_int,
        30 as ::core::ffi::c_int,
        165 as ::core::ffi::c_int,
    ],
    [
        0 as ::core::ffi::c_int,
        90 as ::core::ffi::c_int,
        90 as ::core::ffi::c_int,
        90 as ::core::ffi::c_int,
        120 as ::core::ffi::c_int,
        90 as ::core::ffi::c_int,
        360 as ::core::ffi::c_int,
        240 as ::core::ffi::c_int,
        30 as ::core::ffi::c_int,
        170 as ::core::ffi::c_int,
    ],
    [
        0 as ::core::ffi::c_int,
        90 as ::core::ffi::c_int,
        45 as ::core::ffi::c_int,
        90 as ::core::ffi::c_int,
        150 as ::core::ffi::c_int,
        90 as ::core::ffi::c_int,
        90 as ::core::ffi::c_int,
        165 as ::core::ffi::c_int,
        30 as ::core::ffi::c_int,
        135 as ::core::ffi::c_int,
    ],
];
#[no_mangle]
pub static mut cpars: [::core::ffi::c_int; 32] = [
    30 as ::core::ffi::c_int,
    90 as ::core::ffi::c_int,
    120 as ::core::ffi::c_int,
    120 as ::core::ffi::c_int,
    90 as ::core::ffi::c_int,
    150 as ::core::ffi::c_int,
    120 as ::core::ffi::c_int,
    120 as ::core::ffi::c_int,
    270 as ::core::ffi::c_int,
    90 as ::core::ffi::c_int,
    210 as ::core::ffi::c_int,
    150 as ::core::ffi::c_int,
    150 as ::core::ffi::c_int,
    150 as ::core::ffi::c_int,
    210 as ::core::ffi::c_int,
    150 as ::core::ffi::c_int,
    420 as ::core::ffi::c_int,
    150 as ::core::ffi::c_int,
    210 as ::core::ffi::c_int,
    150 as ::core::ffi::c_int,
    240 as ::core::ffi::c_int,
    150 as ::core::ffi::c_int,
    180 as ::core::ffi::c_int,
    150 as ::core::ffi::c_int,
    150 as ::core::ffi::c_int,
    300 as ::core::ffi::c_int,
    330 as ::core::ffi::c_int,
    420 as ::core::ffi::c_int,
    300 as ::core::ffi::c_int,
    180 as ::core::ffi::c_int,
    120 as ::core::ffi::c_int,
    30 as ::core::ffi::c_int,
];
#[no_mangle]
pub static mut secretexit: boolean = 0;
#[no_mangle]
pub unsafe extern "C" fn G_ExitLevel() {
    secretexit = false_0 as boolean;
    gameaction = ga_completed;
}
#[no_mangle]
pub unsafe extern "C" fn G_SecretExitLevel() {
    if gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        && W_CheckNumForName(
            b"map31\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        ) < 0 as ::core::ffi::c_int
    {
        secretexit = false_0 as boolean;
    } else {
        secretexit = true_0 as boolean;
    }
    gameaction = ga_completed;
}
#[no_mangle]
pub unsafe extern "C" fn G_DoCompleted() {
    let mut i: ::core::ffi::c_int = 0;
    gameaction = ga_nothing;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if playeringame[i as usize] != 0 {
            G_PlayerFinishLevel(i);
        }
        i += 1;
    }
    if automapactive != 0 {
        AM_Stop();
    }
    if gamemode as ::core::ffi::c_uint != commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        if gameversion as ::core::ffi::c_uint
            == exe_chex as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            if gamemap == 5 as ::core::ffi::c_int {
                gameaction = ga_victory;
                return;
            }
        } else {
            match gamemap {
                8 => {
                    gameaction = ga_victory;
                    return;
                }
                9 => {
                    i = 0 as ::core::ffi::c_int;
                    while i < MAXPLAYERS {
                        players[i as usize].didsecret = true_0 as boolean;
                        i += 1;
                    }
                }
                _ => {}
            }
        }
    }
    if gamemap == 8 as ::core::ffi::c_int
        && gamemode as ::core::ffi::c_uint
            != commercial as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        gameaction = ga_victory;
        return;
    }
    if gamemap == 9 as ::core::ffi::c_int
        && gamemode as ::core::ffi::c_uint
            != commercial as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        i = 0 as ::core::ffi::c_int;
        while i < MAXPLAYERS {
            players[i as usize].didsecret = true_0 as boolean;
            i += 1;
        }
    }
    wminfo.didsecret = players[consoleplayer as usize].didsecret;
    wminfo.epsd = gameepisode - 1 as ::core::ffi::c_int;
    wminfo.last = gamemap - 1 as ::core::ffi::c_int;
    if gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        if secretexit != 0 {
            match gamemap {
                15 => {
                    wminfo.next = 30 as ::core::ffi::c_int;
                }
                31 => {
                    wminfo.next = 31 as ::core::ffi::c_int;
                }
                _ => {}
            }
        } else {
            match gamemap {
                31 | 32 => {
                    wminfo.next = 15 as ::core::ffi::c_int;
                }
                _ => {
                    wminfo.next = gamemap;
                }
            }
        }
    } else if secretexit != 0 {
        wminfo.next = 8 as ::core::ffi::c_int;
    } else if gamemap == 9 as ::core::ffi::c_int {
        match gameepisode {
            1 => {
                wminfo.next = 3 as ::core::ffi::c_int;
            }
            2 => {
                wminfo.next = 5 as ::core::ffi::c_int;
            }
            3 => {
                wminfo.next = 6 as ::core::ffi::c_int;
            }
            4 => {
                wminfo.next = 2 as ::core::ffi::c_int;
            }
            _ => {}
        }
    } else {
        wminfo.next = gamemap;
    }
    wminfo.maxkills = totalkills;
    wminfo.maxitems = totalitems;
    wminfo.maxsecret = totalsecret;
    wminfo.maxfrags = 0 as ::core::ffi::c_int;
    if gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        wminfo.partime = TICRATE * cpars[(gamemap - 1 as ::core::ffi::c_int) as usize];
    } else if gameepisode < 4 as ::core::ffi::c_int {
        wminfo.partime = TICRATE * pars[gameepisode as usize][gamemap as usize];
    } else {
        wminfo.partime = TICRATE * cpars[gamemap as usize];
    }
    wminfo.pnum = consoleplayer;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        wminfo.plyr[i as usize].in_0 = playeringame[i as usize];
        wminfo.plyr[i as usize].skills = players[i as usize].killcount;
        wminfo.plyr[i as usize].sitems = players[i as usize].itemcount;
        wminfo.plyr[i as usize].ssecret = players[i as usize].secretcount;
        wminfo.plyr[i as usize].stime = leveltime;
        memcpy(
            &raw mut (*(&raw mut wminfo.plyr as *mut wbplayerstruct_t).offset(i as isize)).frags
                as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
            &raw mut (*(&raw mut players as *mut player_t).offset(i as isize)).frags
                as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[::core::ffi::c_int; 4]>() as size_t,
        );
        i += 1;
    }
    gamestate = GS_INTERMISSION;
    viewactive = false_0 as boolean;
    automapactive = false_0 as boolean;
    StatCopy(&raw mut wminfo);
    WI_Start(&raw mut wminfo);
}
#[no_mangle]
pub unsafe extern "C" fn G_WorldDone() {
    gameaction = ga_worlddone;
    if secretexit != 0 {
        players[consoleplayer as usize].didsecret = true_0 as boolean;
    }
    if gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        let mut current_block_3: u64;
        match gamemap {
            15 | 31 => {
                if secretexit == 0 {
                    current_block_3 = 6937071982253665452;
                } else {
                    current_block_3 = 13866612752861702745;
                }
            }
            6 | 11 | 20 | 30 => {
                current_block_3 = 13866612752861702745;
            }
            _ => {
                current_block_3 = 6937071982253665452;
            }
        }
        match current_block_3 {
            13866612752861702745 => {
                F_StartFinale();
            }
            _ => {}
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn G_DoWorldDone() {
    gamestate = GS_LEVEL;
    gamemap = wminfo.next + 1 as ::core::ffi::c_int;
    G_DoLoadLevel();
    gameaction = ga_nothing;
    viewactive = true_0 as boolean;
}
#[no_mangle]
pub static mut savename: [::core::ffi::c_char; 256] = [0; 256];
#[no_mangle]
pub unsafe extern "C" fn G_LoadGame(mut name: *mut ::core::ffi::c_char) {
    M_StringCopy(
        &raw mut savename as *mut ::core::ffi::c_char,
        name,
        ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as size_t,
    );
    gameaction = ga_loadgame;
}
#[no_mangle]
pub unsafe extern "C" fn G_DoLoadGame() {
    let mut savedleveltime: ::core::ffi::c_int = 0;
    gameaction = ga_nothing;
    save_stream = fopen(
        &raw mut savename as *mut ::core::ffi::c_char,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if save_stream.is_null() {
        return;
    }
    savegame_error = false_0 as boolean;
    if P_ReadSaveGameHeader() == 0 {
        fclose(save_stream);
        return;
    }
    savedleveltime = leveltime;
    G_InitNew(gameskill, gameepisode, gamemap);
    leveltime = savedleveltime;
    P_UnArchivePlayers();
    P_UnArchiveWorld();
    P_UnArchiveThinkers();
    P_UnArchiveSpecials();
    if P_ReadSaveGameEOF() == 0 {
        I_Error(
            b"Bad savegame\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    fclose(save_stream);
    if setsizeneeded != 0 {
        R_ExecuteSetViewSize();
    }
    R_FillBackScreen();
}
#[no_mangle]
pub unsafe extern "C" fn G_SaveGame(
    mut slot: ::core::ffi::c_int,
    mut description: *mut ::core::ffi::c_char,
) {
    savegameslot = slot;
    M_StringCopy(
        &raw mut savedescription as *mut ::core::ffi::c_char,
        description,
        ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
    );
    sendsave = true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn G_DoSaveGame() {
    let mut savegame_file: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut temp_savegame_file: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut recovery_savegame_file: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    recovery_savegame_file = ::core::ptr::null_mut::<::core::ffi::c_char>();
    temp_savegame_file = P_TempSaveGameFile();
    savegame_file = P_SaveGameFile(savegameslot);
    save_stream = fopen(
        temp_savegame_file,
        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if save_stream.is_null() {
        recovery_savegame_file = M_TempFile(
            b"recovery.dsg\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
        save_stream = fopen(
            recovery_savegame_file,
            b"wb\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut FILE;
        if save_stream.is_null() {
            I_Error(
                b"Failed to open either '%s' or '%s' to write savegame.\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                temp_savegame_file,
                recovery_savegame_file,
            );
        }
    }
    savegame_error = false_0 as boolean;
    P_WriteSaveGameHeader(&raw mut savedescription as *mut ::core::ffi::c_char);
    P_ArchivePlayers();
    P_ArchiveWorld();
    P_ArchiveThinkers();
    P_ArchiveSpecials();
    P_WriteSaveGameEOF();
    if vanilla_savegame_limit != 0 && ftell(save_stream) > SAVEGAMESIZE as ::core::ffi::c_long {
        I_Error(
            b"Savegame buffer overrun\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
        );
    }
    fclose(save_stream);
    if !recovery_savegame_file.is_null() {
        I_Error(
            b"Failed to open savegame file '%s' for writing.\nBut your game has been saved to '%s' for recovery.\0"
                as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            temp_savegame_file,
            recovery_savegame_file,
        );
    }
    remove(savegame_file);
    rename(temp_savegame_file, savegame_file);
    gameaction = ga_nothing;
    M_StringCopy(
        &raw mut savedescription as *mut ::core::ffi::c_char,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 32]>() as size_t,
    );
    players[consoleplayer as usize].message =
        b"game saved.\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    R_FillBackScreen();
}
#[no_mangle]
pub static mut d_skill: skill_t = sk_baby;
#[no_mangle]
pub static mut d_episode: ::core::ffi::c_int = 0;
#[no_mangle]
pub static mut d_map: ::core::ffi::c_int = 0;
#[no_mangle]
pub unsafe extern "C" fn G_DeferedInitNew(
    mut skill: skill_t,
    mut episode: ::core::ffi::c_int,
    mut map: ::core::ffi::c_int,
) {
    d_skill = skill;
    d_episode = episode;
    d_map = map;
    gameaction = ga_newgame;
}
#[no_mangle]
pub unsafe extern "C" fn G_DoNewGame() {
    demoplayback = false_0 as boolean;
    netdemo = false_0 as boolean;
    netgame = false_0 as boolean;
    deathmatch = false_0;
    playeringame[3 as ::core::ffi::c_int as usize] = 0 as boolean;
    playeringame[2 as ::core::ffi::c_int as usize] = playeringame[3 as ::core::ffi::c_int as usize];
    playeringame[1 as ::core::ffi::c_int as usize] = playeringame[2 as ::core::ffi::c_int as usize];
    respawnparm = false_0 as boolean;
    fastparm = false_0 as boolean;
    nomonsters = false_0 as boolean;
    consoleplayer = 0 as ::core::ffi::c_int;
    G_InitNew(d_skill, d_episode, d_map);
    gameaction = ga_nothing;
}
#[no_mangle]
pub unsafe extern "C" fn G_InitNew(
    mut skill: skill_t,
    mut episode: ::core::ffi::c_int,
    mut map: ::core::ffi::c_int,
) {
    let mut skytexturename: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut i: ::core::ffi::c_int = 0;
    if paused != 0 {
        paused = false_0 as boolean;
        S_ResumeSound();
    }
    if skill as ::core::ffi::c_int > sk_nightmare as ::core::ffi::c_int {
        skill = sk_nightmare;
    }
    if gameversion as ::core::ffi::c_uint
        >= exe_ultimate as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if episode == 0 as ::core::ffi::c_int {
            episode = 4 as ::core::ffi::c_int;
        }
    } else {
        if episode < 1 as ::core::ffi::c_int {
            episode = 1 as ::core::ffi::c_int;
        }
        if episode > 3 as ::core::ffi::c_int {
            episode = 3 as ::core::ffi::c_int;
        }
    }
    if episode > 1 as ::core::ffi::c_int
        && gamemode as ::core::ffi::c_uint == shareware as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        episode = 1 as ::core::ffi::c_int;
    }
    if map < 1 as ::core::ffi::c_int {
        map = 1 as ::core::ffi::c_int;
    }
    if map > 9 as ::core::ffi::c_int
        && gamemode as ::core::ffi::c_uint
            != commercial as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        map = 9 as ::core::ffi::c_int;
    }
    M_ClearRandom();
    if skill as ::core::ffi::c_int == sk_nightmare as ::core::ffi::c_int || respawnparm != 0 {
        respawnmonsters = true_0 as boolean;
    } else {
        respawnmonsters = false_0 as boolean;
    }
    if fastparm != 0
        || skill as ::core::ffi::c_int == sk_nightmare as ::core::ffi::c_int
            && gameskill as ::core::ffi::c_int != sk_nightmare as ::core::ffi::c_int
    {
        i = S_SARG_RUN1 as ::core::ffi::c_int;
        while i <= S_SARG_PAIN2 as ::core::ffi::c_int {
            states[i as usize].tics >>= 1 as ::core::ffi::c_int;
            i += 1;
        }
        mobjinfo[MT_BRUISERSHOT as ::core::ffi::c_int as usize].speed =
            20 as ::core::ffi::c_int * FRACUNIT;
        mobjinfo[MT_HEADSHOT as ::core::ffi::c_int as usize].speed =
            20 as ::core::ffi::c_int * FRACUNIT;
        mobjinfo[MT_TROOPSHOT as ::core::ffi::c_int as usize].speed =
            20 as ::core::ffi::c_int * FRACUNIT;
    } else if skill as ::core::ffi::c_int != sk_nightmare as ::core::ffi::c_int
        && gameskill as ::core::ffi::c_int == sk_nightmare as ::core::ffi::c_int
    {
        i = S_SARG_RUN1 as ::core::ffi::c_int;
        while i <= S_SARG_PAIN2 as ::core::ffi::c_int {
            states[i as usize].tics <<= 1 as ::core::ffi::c_int;
            i += 1;
        }
        mobjinfo[MT_BRUISERSHOT as ::core::ffi::c_int as usize].speed =
            15 as ::core::ffi::c_int * FRACUNIT;
        mobjinfo[MT_HEADSHOT as ::core::ffi::c_int as usize].speed =
            10 as ::core::ffi::c_int * FRACUNIT;
        mobjinfo[MT_TROOPSHOT as ::core::ffi::c_int as usize].speed =
            10 as ::core::ffi::c_int * FRACUNIT;
    }
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        players[i as usize].playerstate = PST_REBORN;
        i += 1;
    }
    usergame = true_0 as boolean;
    paused = false_0 as boolean;
    demoplayback = false_0 as boolean;
    automapactive = false_0 as boolean;
    viewactive = true_0 as boolean;
    gameepisode = episode;
    gamemap = map;
    gameskill = skill;
    viewactive = true_0 as boolean;
    if gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        if gamemap < 12 as ::core::ffi::c_int {
            skytexturename =
                b"SKY1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        } else if gamemap < 21 as ::core::ffi::c_int {
            skytexturename =
                b"SKY2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        } else {
            skytexturename =
                b"SKY3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        }
    } else {
        match gameepisode {
            2 => {
                skytexturename = b"SKY2\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
            3 => {
                skytexturename = b"SKY3\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
            4 => {
                skytexturename = b"SKY4\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
            1 | _ => {
                skytexturename = b"SKY1\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
        }
    }
    skytexturename = skytexturename;
    skytexture = R_TextureNumForName(skytexturename);
    G_DoLoadLevel();
}
#[no_mangle]
pub unsafe extern "C" fn G_ReadDemoTiccmd(mut cmd: *mut ticcmd_t) {
    if *demo_p as ::core::ffi::c_int == DEMOMARKER {
        G_CheckDemoStatus();
        return;
    }
    let fresh18 = demo_p;
    demo_p = demo_p.offset(1);
    (*cmd).forwardmove = *fresh18 as ::core::ffi::c_schar;
    let fresh19 = demo_p;
    demo_p = demo_p.offset(1);
    (*cmd).sidemove = *fresh19 as ::core::ffi::c_schar;
    if longtics != 0 {
        let fresh20 = demo_p;
        demo_p = demo_p.offset(1);
        (*cmd).angleturn = *fresh20 as ::core::ffi::c_short;
        let fresh21 = demo_p;
        demo_p = demo_p.offset(1);
        (*cmd).angleturn = ((*cmd).angleturn as ::core::ffi::c_int
            | (*fresh21 as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
            as ::core::ffi::c_short;
    } else {
        let fresh22 = demo_p;
        demo_p = demo_p.offset(1);
        (*cmd).angleturn = ((*fresh22 as ::core::ffi::c_uchar as ::core::ffi::c_int)
            << 8 as ::core::ffi::c_int) as ::core::ffi::c_short;
    }
    let fresh23 = demo_p;
    demo_p = demo_p.offset(1);
    (*cmd).buttons = *fresh23 as ::core::ffi::c_uchar as byte;
}
unsafe extern "C" fn IncreaseDemoBuffer() {
    let mut current_length: ::core::ffi::c_int = 0;
    let mut new_demobuffer: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut new_demop: *mut byte = ::core::ptr::null_mut::<byte>();
    let mut new_length: ::core::ffi::c_int = 0;
    current_length = demoend.offset_from(demobuffer) as ::core::ffi::c_long as ::core::ffi::c_int;
    new_length = current_length * 2 as ::core::ffi::c_int;
    new_demobuffer = Z_Malloc(
        new_length,
        PU_STATIC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut byte;
    new_demop =
        new_demobuffer.offset(demo_p.offset_from(demobuffer) as ::core::ffi::c_long as isize);
    memcpy(
        new_demobuffer as *mut ::core::ffi::c_void,
        demobuffer as *const ::core::ffi::c_void,
        current_length as size_t,
    );
    Z_Free(demobuffer as *mut ::core::ffi::c_void);
    demobuffer = new_demobuffer;
    demo_p = new_demop;
    demoend = demobuffer.offset(new_length as isize);
}
#[no_mangle]
pub unsafe extern "C" fn G_WriteDemoTiccmd(mut cmd: *mut ticcmd_t) {
    let mut demo_start: *mut byte = ::core::ptr::null_mut::<byte>();
    if gamekeydown[key_demo_quit as usize] != 0 {
        G_CheckDemoStatus();
    }
    demo_start = demo_p;
    let fresh12 = demo_p;
    demo_p = demo_p.offset(1);
    *fresh12 = (*cmd).forwardmove as byte;
    let fresh13 = demo_p;
    demo_p = demo_p.offset(1);
    *fresh13 = (*cmd).sidemove as byte;
    if longtics != 0 {
        let fresh14 = demo_p;
        demo_p = demo_p.offset(1);
        *fresh14 = ((*cmd).angleturn as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) as byte;
        let fresh15 = demo_p;
        demo_p = demo_p.offset(1);
        *fresh15 = ((*cmd).angleturn as ::core::ffi::c_int >> 8 as ::core::ffi::c_int
            & 0xff as ::core::ffi::c_int) as byte;
    } else {
        let fresh16 = demo_p;
        demo_p = demo_p.offset(1);
        *fresh16 = ((*cmd).angleturn as ::core::ffi::c_int >> 8 as ::core::ffi::c_int) as byte;
    }
    let fresh17 = demo_p;
    demo_p = demo_p.offset(1);
    *fresh17 = (*cmd).buttons;
    demo_p = demo_start;
    if demo_p > demoend.offset(-(16 as ::core::ffi::c_int as isize)) {
        if vanilla_demo_limit != 0 {
            G_CheckDemoStatus();
            return;
        } else {
            IncreaseDemoBuffer();
        }
    }
    G_ReadDemoTiccmd(cmd);
}
#[no_mangle]
pub unsafe extern "C" fn G_RecordDemo(mut name: *mut ::core::ffi::c_char) {
    let mut demoname_size: size_t = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut maxsize: ::core::ffi::c_int = 0;
    usergame = false_0 as boolean;
    demoname_size = strlen(name).wrapping_add(5 as size_t);
    demoname = Z_Malloc(
        demoname_size as ::core::ffi::c_int,
        PU_STATIC as ::core::ffi::c_int,
        NULL_0,
    ) as *mut ::core::ffi::c_char;
    M_snprintf(
        demoname,
        demoname_size,
        b"%s.lmp\0" as *const u8 as *const ::core::ffi::c_char,
        name,
    );
    maxsize = 0x20000 as ::core::ffi::c_int;
    i = M_CheckParmWithArgs(
        b"-maxdemo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        1 as ::core::ffi::c_int,
    );
    if i != 0 {
        maxsize = atoi(*myargv.offset((i + 1 as ::core::ffi::c_int) as isize))
            * 1024 as ::core::ffi::c_int;
    }
    demobuffer = Z_Malloc(maxsize, PU_STATIC as ::core::ffi::c_int, NULL_0) as *mut byte;
    demoend = demobuffer.offset(maxsize as isize);
    demorecording = true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn G_VanillaVersionCode() -> ::core::ffi::c_int {
    match gameversion as ::core::ffi::c_uint {
        0 => {
            I_Error(
                b"Doom 1.2 does not have a version code!\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
        }
        1 => {}
        2 => return 107 as ::core::ffi::c_int,
        3 => return 108 as ::core::ffi::c_int,
        4 | _ => return 109 as ::core::ffi::c_int,
    }
    return 106 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn G_BeginRecording() {
    let mut i: ::core::ffi::c_int = 0;
    longtics = (M_CheckParm(
        b"-longtics\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) != 0 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean;
    lowres_turn = (longtics == 0) as ::core::ffi::c_int as boolean;
    demo_p = demobuffer;
    if longtics != 0 {
        let fresh0 = demo_p;
        demo_p = demo_p.offset(1);
        *fresh0 = DOOM_191_VERSION as byte;
    } else {
        let fresh1 = demo_p;
        demo_p = demo_p.offset(1);
        *fresh1 = G_VanillaVersionCode() as byte;
    }
    let fresh2 = demo_p;
    demo_p = demo_p.offset(1);
    *fresh2 = gameskill as byte;
    let fresh3 = demo_p;
    demo_p = demo_p.offset(1);
    *fresh3 = gameepisode as byte;
    let fresh4 = demo_p;
    demo_p = demo_p.offset(1);
    *fresh4 = gamemap as byte;
    let fresh5 = demo_p;
    demo_p = demo_p.offset(1);
    *fresh5 = deathmatch as byte;
    let fresh6 = demo_p;
    demo_p = demo_p.offset(1);
    *fresh6 = respawnparm as byte;
    let fresh7 = demo_p;
    demo_p = demo_p.offset(1);
    *fresh7 = fastparm as byte;
    let fresh8 = demo_p;
    demo_p = demo_p.offset(1);
    *fresh8 = nomonsters as byte;
    let fresh9 = demo_p;
    demo_p = demo_p.offset(1);
    *fresh9 = consoleplayer as byte;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        let fresh10 = demo_p;
        demo_p = demo_p.offset(1);
        *fresh10 = playeringame[i as usize] as byte;
        i += 1;
    }
}
#[no_mangle]
pub static mut defdemoname: *mut ::core::ffi::c_char =
    ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
#[no_mangle]
pub unsafe extern "C" fn G_DeferedPlayDemo(mut name: *mut ::core::ffi::c_char) {
    defdemoname = name;
    gameaction = ga_playdemo;
}
unsafe extern "C" fn DemoVersionDescription(
    mut version: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    static mut resultbuf: [::core::ffi::c_char; 16] = [0; 16];
    match version {
        104 => {
            return b"v1.4\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        105 => {
            return b"v1.5\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        106 => {
            return b"v1.6/v1.666\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        107 => {
            return b"v1.7/v1.7a\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        108 => {
            return b"v1.8\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        109 => {
            return b"v1.9\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
        _ => {}
    }
    if version >= 0 as ::core::ffi::c_int && version <= 4 as ::core::ffi::c_int {
        return b"v1.0/v1.1/v1.2\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char;
    } else {
        M_snprintf(
            &raw mut resultbuf as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t,
            b"%i.%i (unknown)\0" as *const u8 as *const ::core::ffi::c_char,
            version / 100 as ::core::ffi::c_int,
            version % 100 as ::core::ffi::c_int,
        );
        return &raw mut resultbuf as *mut ::core::ffi::c_char;
    };
}
#[no_mangle]
pub unsafe extern "C" fn G_DoPlayDemo() {
    let mut skill: skill_t = sk_baby;
    let mut i: ::core::ffi::c_int = 0;
    let mut episode: ::core::ffi::c_int = 0;
    let mut map: ::core::ffi::c_int = 0;
    let mut demoversion: ::core::ffi::c_int = 0;
    gameaction = ga_nothing;
    demo_p = W_CacheLumpName(defdemoname, PU_STATIC as ::core::ffi::c_int) as *mut byte;
    demobuffer = demo_p;
    let fresh24 = demo_p;
    demo_p = demo_p.offset(1);
    demoversion = *fresh24 as ::core::ffi::c_int;
    if demoversion == G_VanillaVersionCode() {
        longtics = false_0 as boolean;
    } else if demoversion == DOOM_191_VERSION {
        longtics = true_0 as boolean;
    } else {
        let mut message: *mut ::core::ffi::c_char = b"Demo is from a different game version!\n(read %i, should be %i)\n\n*** You may need to upgrade your version of Doom to v1.9. ***\n    See: https://www.doomworld.com/classicdoom/info/patches.php\n    This appears to be %s.\0"
            as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        printf(
            message,
            demoversion,
            G_VanillaVersionCode(),
            DemoVersionDescription(demoversion),
        );
    }
    let fresh25 = demo_p;
    demo_p = demo_p.offset(1);
    skill = *fresh25 as skill_t;
    let fresh26 = demo_p;
    demo_p = demo_p.offset(1);
    episode = *fresh26 as ::core::ffi::c_int;
    let fresh27 = demo_p;
    demo_p = demo_p.offset(1);
    map = *fresh27 as ::core::ffi::c_int;
    let fresh28 = demo_p;
    demo_p = demo_p.offset(1);
    deathmatch = *fresh28 as ::core::ffi::c_int;
    let fresh29 = demo_p;
    demo_p = demo_p.offset(1);
    respawnparm = *fresh29 as boolean;
    let fresh30 = demo_p;
    demo_p = demo_p.offset(1);
    fastparm = *fresh30 as boolean;
    let fresh31 = demo_p;
    demo_p = demo_p.offset(1);
    nomonsters = *fresh31 as boolean;
    let fresh32 = demo_p;
    demo_p = demo_p.offset(1);
    consoleplayer = *fresh32 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        let fresh33 = demo_p;
        demo_p = demo_p.offset(1);
        playeringame[i as usize] = *fresh33 as boolean;
        i += 1;
    }
    if playeringame[1 as ::core::ffi::c_int as usize] != 0
        || M_CheckParm(
            b"-solo-net\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        ) > 0 as ::core::ffi::c_int
        || M_CheckParm(
            b"-netdemo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        ) > 0 as ::core::ffi::c_int
    {
        netgame = true_0 as boolean;
        netdemo = true_0 as boolean;
    }
    precache = false_0 as boolean;
    G_InitNew(skill, episode, map);
    precache = true_0 as boolean;
    starttime = I_GetTime();
    usergame = false_0 as boolean;
    demoplayback = true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn G_TimeDemo(mut name: *mut ::core::ffi::c_char) {
    nodrawers = M_CheckParm(
        b"-nodraw\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) as boolean;
    timingdemo = true_0 as boolean;
    singletics = true_0 as boolean;
    defdemoname = name;
    gameaction = ga_playdemo;
}
#[no_mangle]
pub unsafe extern "C" fn G_CheckDemoStatus() -> boolean {
    let mut endtime: ::core::ffi::c_int = 0;
    if timingdemo != 0 {
        let mut fps: ::core::ffi::c_float = 0.;
        let mut realtics: ::core::ffi::c_int = 0;
        endtime = I_GetTime();
        realtics = endtime - starttime;
        fps = gametic as ::core::ffi::c_float * TICRATE as ::core::ffi::c_float
            / realtics as ::core::ffi::c_float;
        timingdemo = false_0 as boolean;
        demoplayback = false_0 as boolean;
        I_Error(
            b"timed %i gametics in %i realtics (%f fps)\0" as *const u8
                as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            gametic,
            realtics,
            fps as ::core::ffi::c_double,
        );
    }
    if demoplayback != 0 {
        W_ReleaseLumpName(defdemoname);
        demoplayback = false_0 as boolean;
        netdemo = false_0 as boolean;
        netgame = false_0 as boolean;
        deathmatch = false_0;
        playeringame[3 as ::core::ffi::c_int as usize] = 0 as boolean;
        playeringame[2 as ::core::ffi::c_int as usize] =
            playeringame[3 as ::core::ffi::c_int as usize];
        playeringame[1 as ::core::ffi::c_int as usize] =
            playeringame[2 as ::core::ffi::c_int as usize];
        respawnparm = false_0 as boolean;
        fastparm = false_0 as boolean;
        nomonsters = false_0 as boolean;
        consoleplayer = 0 as ::core::ffi::c_int;
        if singledemo != 0 {
            I_Quit();
        } else {
            D_AdvanceDemo();
        }
        return true_0 as boolean;
    }
    if demorecording != 0 {
        let fresh11 = demo_p;
        demo_p = demo_p.offset(1);
        *fresh11 = DEMOMARKER as byte;
        M_WriteFile(
            demoname,
            demobuffer as *mut ::core::ffi::c_void,
            demo_p.offset_from(demobuffer) as ::core::ffi::c_long as ::core::ffi::c_int,
        );
        Z_Free(demobuffer as *mut ::core::ffi::c_void);
        demorecording = false_0 as boolean;
        I_Error(
            b"Demo %s recorded\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            demoname,
        );
    }
    return false_0 as boolean;
}
unsafe extern "C" fn run_static_initializers() {
    joybuttons = (&raw mut joyarray as *mut boolean).offset(1 as ::core::ffi::c_int as isize)
        as *mut boolean;
    mousebuttons = (&raw mut mousearray as *mut boolean).offset(1 as ::core::ffi::c_int as isize)
        as *mut boolean;
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
