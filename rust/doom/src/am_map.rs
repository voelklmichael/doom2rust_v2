use crate::types::*;
use crate::src::m_cheat::{cht_CheckCheat};
use crate::src::m_fixed::{FixedDiv, FixedMul};
use crate::src::m_misc::{M_snprintf};
use crate::src::p_setup::{bmaporgx, bmaporgy};
use crate::src::st_stuff::{ST_Responder};
use crate::src::v_video::{V_DrawPatch, V_MarkRect};
use crate::src::w_wad::{W_CacheLumpName, W_ReleaseLumpName};
use crate::src::game::GAME;
extern "C" {
    static mut stderr: *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
}
pub const AM_MSGENTERED: ::core::ffi::c_int =
    AM_MSGHEADER | ('e' as i32) << 8 as ::core::ffi::c_int;
pub const AM_MSGEXITED: ::core::ffi::c_int = AM_MSGHEADER | ('x' as i32) << 8 as ::core::ffi::c_int;
#[no_mangle]
pub static mut triangle_guy: [mline_t; 3] = [
    mline_t {
        a: mpoint_t {
            x: (-0.867f64 * R_2 as ::core::ffi::c_double) as fixed_t,
            y: (-0.5f64 * R_2 as ::core::ffi::c_double) as fixed_t,
        },
        b: mpoint_t {
            x: (0.867f64 * R_2 as ::core::ffi::c_double) as fixed_t,
            y: (-0.5f64 * R_2 as ::core::ffi::c_double) as fixed_t,
        },
    },
    mline_t {
        a: mpoint_t {
            x: (0.867f64 * R_2 as ::core::ffi::c_double) as fixed_t,
            y: (-0.5f64 * R_2 as ::core::ffi::c_double) as fixed_t,
        },
        b: mpoint_t {
            x: 0 as ::core::ffi::c_int,
            y: (1 as ::core::ffi::c_int) << FRACBITS,
        },
    },
    mline_t {
        a: mpoint_t {
            x: 0 as ::core::ffi::c_int,
            y: (1 as ::core::ffi::c_int) << FRACBITS,
        },
        b: mpoint_t {
            x: (-0.867f64 * R_2 as ::core::ffi::c_double) as fixed_t,
            y: (-0.5f64 * R_2 as ::core::ffi::c_double) as fixed_t,
        },
    },
];
#[no_mangle]
pub static mut thintriangle_guy: [mline_t; 3] = [
    mline_t {
        a: mpoint_t {
            x: (-0.5f64 * R as ::core::ffi::c_double) as fixed_t,
            y: (-0.7f64 * R as ::core::ffi::c_double) as fixed_t,
        },
        b: mpoint_t {
            x: (1 as ::core::ffi::c_int) << FRACBITS,
            y: 0 as ::core::ffi::c_int,
        },
    },
    mline_t {
        a: mpoint_t {
            x: (1 as ::core::ffi::c_int) << FRACBITS,
            y: 0 as ::core::ffi::c_int,
        },
        b: mpoint_t {
            x: (-0.5f64 * R as ::core::ffi::c_double) as fixed_t,
            y: (0.7f64 * R as ::core::ffi::c_double) as fixed_t,
        },
    },
    mline_t {
        a: mpoint_t {
            x: (-0.5f64 * R as ::core::ffi::c_double) as fixed_t,
            y: (0.7f64 * R as ::core::ffi::c_double) as fixed_t,
        },
        b: mpoint_t {
            x: (-0.5f64 * R as ::core::ffi::c_double) as fixed_t,
            y: (-0.7f64 * R as ::core::ffi::c_double) as fixed_t,
        },
    },
];
#[no_mangle]
pub unsafe extern "C" fn AM_getIslope(mut ml: *mut mline_t, mut is: *mut islope_t) {
    let mut dx: ::core::ffi::c_int = 0;
    let mut dy: ::core::ffi::c_int = 0;
    dy = ((*ml).a.y - (*ml).b.y) as ::core::ffi::c_int;
    dx = ((*ml).b.x - (*ml).a.x) as ::core::ffi::c_int;
    if dy == 0 {
        (*is).islp = (if dx < 0 as ::core::ffi::c_int {
            -INT_MAX
        } else {
            INT_MAX
        }) as fixed_t;
    } else {
        (*is).islp = FixedDiv(dx as fixed_t, dy as fixed_t);
    }
    if dx == 0 {
        (*is).slp = (if dy < 0 as ::core::ffi::c_int {
            -INT_MAX
        } else {
            INT_MAX
        }) as fixed_t;
    } else {
        (*is).slp = FixedDiv(dy as fixed_t, dx as fixed_t);
    };
}
#[no_mangle]
pub unsafe extern "C" fn AM_activateNewScale() {
    GAME.am_map.m_x += GAME.am_map.m_w as ::core::ffi::c_int / 2 as ::core::ffi::c_int;
    GAME.am_map.m_y += GAME.am_map.m_h as ::core::ffi::c_int / 2 as ::core::ffi::c_int;
    GAME.am_map.m_w = FixedMul((GAME.am_map.f_w as fixed_t) << 16 as ::core::ffi::c_int, GAME.am_map.scale_ftom);
    GAME.am_map.m_h = FixedMul((GAME.am_map.f_h as fixed_t) << 16 as ::core::ffi::c_int, GAME.am_map.scale_ftom);
    GAME.am_map.m_x -= GAME.am_map.m_w as ::core::ffi::c_int / 2 as ::core::ffi::c_int;
    GAME.am_map.m_y -= GAME.am_map.m_h as ::core::ffi::c_int / 2 as ::core::ffi::c_int;
    GAME.am_map.m_x2 = GAME.am_map.m_x + GAME.am_map.m_w;
    GAME.am_map.m_y2 = GAME.am_map.m_y + GAME.am_map.m_h;
}
#[no_mangle]
pub unsafe extern "C" fn AM_saveScaleAndLoc() {
    GAME.am_map.old_m_x = GAME.am_map.m_x;
    GAME.am_map.old_m_y = GAME.am_map.m_y;
    GAME.am_map.old_m_w = GAME.am_map.m_w;
    GAME.am_map.old_m_h = GAME.am_map.m_h;
}
#[no_mangle]
pub unsafe extern "C" fn AM_restoreScaleAndLoc() {
    GAME.am_map.m_w = GAME.am_map.old_m_w;
    GAME.am_map.m_h = GAME.am_map.old_m_h;
    if GAME.am_map.followplayer == 0 {
        GAME.am_map.m_x = GAME.am_map.old_m_x;
        GAME.am_map.m_y = GAME.am_map.old_m_y;
    } else {
        GAME.am_map.m_x = ((*(*GAME.am_map.plr).mo).x as ::core::ffi::c_int
            - GAME.am_map.m_w as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as fixed_t;
        GAME.am_map.m_y = ((*(*GAME.am_map.plr).mo).y as ::core::ffi::c_int
            - GAME.am_map.m_h as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as fixed_t;
    }
    GAME.am_map.m_x2 = GAME.am_map.m_x + GAME.am_map.m_w;
    GAME.am_map.m_y2 = GAME.am_map.m_y + GAME.am_map.m_h;
    GAME.am_map.scale_mtof = FixedDiv((GAME.am_map.f_w as fixed_t) << FRACBITS, GAME.am_map.m_w);
    GAME.am_map.scale_ftom = FixedDiv(FRACUNIT, GAME.am_map.scale_mtof);
}
#[no_mangle]
pub unsafe extern "C" fn AM_addMark() {
    GAME.am_map.markpoints[GAME.am_map.markpointnum as usize].x = (GAME.am_map.m_x as ::core::ffi::c_int
        + GAME.am_map.m_w as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
        as fixed_t;
    GAME.am_map.markpoints[GAME.am_map.markpointnum as usize].y = (GAME.am_map.m_y as ::core::ffi::c_int
        + GAME.am_map.m_h as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
        as fixed_t;
    GAME.am_map.markpointnum = (GAME.am_map.markpointnum + 1 as ::core::ffi::c_int) % AM_NUMMARKPOINTS;
}
#[no_mangle]
pub unsafe extern "C" fn AM_findMinMaxBoundaries() {
    let mut i: ::core::ffi::c_int = 0;
    let mut a: fixed_t = 0;
    let mut b: fixed_t = 0;
    GAME.am_map.min_y = INT_MAX as fixed_t;
    GAME.am_map.min_x = GAME.am_map.min_y;
    GAME.am_map.max_y = -INT_MAX as fixed_t;
    GAME.am_map.max_x = GAME.am_map.max_y;
    i = 0 as ::core::ffi::c_int;
    while i < GAME.p_setup.numvertexes {
        if (*GAME.p_setup.vertexes.offset(i as isize)).x < GAME.am_map.min_x {
            GAME.am_map.min_x = (*GAME.p_setup.vertexes.offset(i as isize)).x;
        } else if (*GAME.p_setup.vertexes.offset(i as isize)).x > GAME.am_map.max_x {
            GAME.am_map.max_x = (*GAME.p_setup.vertexes.offset(i as isize)).x;
        }
        if (*GAME.p_setup.vertexes.offset(i as isize)).y < GAME.am_map.min_y {
            GAME.am_map.min_y = (*GAME.p_setup.vertexes.offset(i as isize)).y;
        } else if (*GAME.p_setup.vertexes.offset(i as isize)).y > GAME.am_map.max_y {
            GAME.am_map.max_y = (*GAME.p_setup.vertexes.offset(i as isize)).y;
        }
        i += 1;
    }
    GAME.am_map.max_w = GAME.am_map.max_x - GAME.am_map.min_x;
    GAME.am_map.max_h = GAME.am_map.max_y - GAME.am_map.min_y;
    GAME.am_map.min_w = (2 as ::core::ffi::c_int * 16 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    GAME.am_map.min_h = (2 as ::core::ffi::c_int * 16 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    a = FixedDiv((GAME.am_map.f_w as fixed_t) << FRACBITS, GAME.am_map.max_w);
    b = FixedDiv((GAME.am_map.f_h as fixed_t) << FRACBITS, GAME.am_map.max_h);
    GAME.am_map.min_scale_mtof = if a < b { a } else { b };
    GAME.am_map.max_scale_mtof = FixedDiv(
        (GAME.am_map.f_h as fixed_t) << FRACBITS,
        2 as fixed_t * 16 as fixed_t * FRACUNIT,
    );
}
#[no_mangle]
pub unsafe extern "C" fn AM_changeWindowLoc() {
    if GAME.am_map.m_paninc.x != 0 || GAME.am_map.m_paninc.y != 0 {
        GAME.am_map.followplayer = 0 as ::core::ffi::c_int;
        GAME.am_map.f_oldloc.x = INT_MAX as fixed_t;
    }
    GAME.am_map.m_x += GAME.am_map.m_paninc.x;
    GAME.am_map.m_y += GAME.am_map.m_paninc.y;
    if GAME.am_map.m_x as ::core::ffi::c_int + GAME.am_map.m_w as ::core::ffi::c_int / 2 as ::core::ffi::c_int > GAME.am_map.max_x {
        GAME.am_map.m_x = (GAME.am_map.max_x as ::core::ffi::c_int - GAME.am_map.m_w as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
            as fixed_t;
    } else if (GAME.am_map.m_x as ::core::ffi::c_int + GAME.am_map.m_w as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
        < GAME.am_map.min_x
    {
        GAME.am_map.m_x = (GAME.am_map.min_x as ::core::ffi::c_int - GAME.am_map.m_w as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
            as fixed_t;
    }
    if GAME.am_map.m_y as ::core::ffi::c_int + GAME.am_map.m_h as ::core::ffi::c_int / 2 as ::core::ffi::c_int > GAME.am_map.max_y {
        GAME.am_map.m_y = (GAME.am_map.max_y as ::core::ffi::c_int - GAME.am_map.m_h as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
            as fixed_t;
    } else if (GAME.am_map.m_y as ::core::ffi::c_int + GAME.am_map.m_h as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
        < GAME.am_map.min_y
    {
        GAME.am_map.m_y = (GAME.am_map.min_y as ::core::ffi::c_int - GAME.am_map.m_h as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
            as fixed_t;
    }
    GAME.am_map.m_x2 = GAME.am_map.m_x + GAME.am_map.m_w;
    GAME.am_map.m_y2 = GAME.am_map.m_y + GAME.am_map.m_h;
}
#[no_mangle]
pub unsafe extern "C" fn AM_initVariables() {
    let mut pnum: ::core::ffi::c_int = 0;
    static mut st_notify: event_t = event_t {
        type_0: ev_keyup,
        data1: AM_MSGENTERED,
        data2: 0 as ::core::ffi::c_int,
        data3: 0 as ::core::ffi::c_int,
        data4: 0,
    };
    GAME.am_map.automapactive = true_0 as boolean;
    GAME.am_map.fb = GAME.i_video.I_VideoBuffer;
    GAME.am_map.f_oldloc.x = INT_MAX as fixed_t;
    GAME.am_map.amclock = 0 as ::core::ffi::c_int;
    GAME.am_map.lightlev = 0 as ::core::ffi::c_int;
    GAME.am_map.m_paninc.y = 0 as ::core::ffi::c_int as fixed_t;
    GAME.am_map.m_paninc.x = GAME.am_map.m_paninc.y;
    GAME.am_map.ftom_zoommul = FRACUNIT as fixed_t;
    GAME.am_map.mtof_zoommul = FRACUNIT as fixed_t;
    GAME.am_map.m_w = FixedMul((GAME.am_map.f_w as fixed_t) << 16 as ::core::ffi::c_int, GAME.am_map.scale_ftom);
    GAME.am_map.m_h = FixedMul((GAME.am_map.f_h as fixed_t) << 16 as ::core::ffi::c_int, GAME.am_map.scale_ftom);
    if GAME.g_game.playeringame[GAME.g_game.consoleplayer as usize] != 0 {
        GAME.am_map.plr = (&raw mut GAME.g_game.players as *mut player_t).offset(GAME.g_game.consoleplayer as isize) as *mut player_t;
    } else {
        GAME.am_map.plr = (&raw mut GAME.g_game.players as *mut player_t).offset(0 as ::core::ffi::c_int as isize)
            as *mut player_t;
        pnum = 0 as ::core::ffi::c_int;
        while pnum < MAXPLAYERS {
            if GAME.g_game.playeringame[pnum as usize] != 0 {
                GAME.am_map.plr = (&raw mut GAME.g_game.players as *mut player_t).offset(pnum as isize) as *mut player_t;
                break;
            } else {
                pnum += 1;
            }
        }
    }
    GAME.am_map.m_x = ((*(*GAME.am_map.plr).mo).x as ::core::ffi::c_int
        - GAME.am_map.m_w as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as fixed_t;
    GAME.am_map.m_y = ((*(*GAME.am_map.plr).mo).y as ::core::ffi::c_int
        - GAME.am_map.m_h as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as fixed_t;
    AM_changeWindowLoc();
    GAME.am_map.old_m_x = GAME.am_map.m_x;
    GAME.am_map.old_m_y = GAME.am_map.m_y;
    GAME.am_map.old_m_w = GAME.am_map.m_w;
    GAME.am_map.old_m_h = GAME.am_map.m_h;
    ST_Responder(&raw mut st_notify);
}
#[no_mangle]
pub unsafe extern "C" fn AM_loadPics() {
    let mut i: ::core::ffi::c_int = 0;
    let mut namebuf: [::core::ffi::c_char; 9] = [0; 9];
    i = 0 as ::core::ffi::c_int;
    while i < 10 as ::core::ffi::c_int {
        snprintf(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            9 as size_t,
            b"AMMNUM%d\0" as *const u8 as *const ::core::ffi::c_char,
            i,
        );
        GAME.am_map.marknums[i as usize] = W_CacheLumpName(&mut GAME, 
            &raw mut namebuf as *mut ::core::ffi::c_char,
            PU_STATIC as ::core::ffi::c_int,
        ) as *mut patch_t;
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn AM_unloadPics() {
    let mut i: ::core::ffi::c_int = 0;
    let mut namebuf: [::core::ffi::c_char; 9] = [0; 9];
    i = 0 as ::core::ffi::c_int;
    while i < 10 as ::core::ffi::c_int {
        snprintf(
            &raw mut namebuf as *mut ::core::ffi::c_char,
            9 as size_t,
            b"AMMNUM%d\0" as *const u8 as *const ::core::ffi::c_char,
            i,
        );
        W_ReleaseLumpName(&mut GAME, &raw mut namebuf as *mut ::core::ffi::c_char);
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn AM_clearMarks() {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < AM_NUMMARKPOINTS {
        GAME.am_map.markpoints[i as usize].x = -(1 as ::core::ffi::c_int) as fixed_t;
        i += 1;
    }
    GAME.am_map.markpointnum = 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn AM_LevelInit() {
    GAME.am_map.leveljuststarted = 0 as ::core::ffi::c_int;
    GAME.am_map.f_y = 0 as ::core::ffi::c_int;
    GAME.am_map.f_x = GAME.am_map.f_y;
    GAME.am_map.f_w = GAME.am_map.finit_width;
    GAME.am_map.f_h = GAME.am_map.finit_height;
    AM_clearMarks();
    AM_findMinMaxBoundaries();
    GAME.am_map.scale_mtof = FixedDiv(
        GAME.am_map.min_scale_mtof,
        (0.7f64 * FRACUNIT as ::core::ffi::c_double) as fixed_t,
    );
    if GAME.am_map.scale_mtof > GAME.am_map.max_scale_mtof {
        GAME.am_map.scale_mtof = GAME.am_map.min_scale_mtof;
    }
    GAME.am_map.scale_ftom = FixedDiv(FRACUNIT, GAME.am_map.scale_mtof);
}
#[no_mangle]
pub unsafe extern "C" fn AM_Stop() {
    static mut st_notify: event_t = event_t {
        type_0: ev_keydown,
        data1: ev_keyup as ::core::ffi::c_int,
        data2: AM_MSGEXITED,
        data3: 0 as ::core::ffi::c_int,
        data4: 0,
    };
    AM_unloadPics();
    GAME.am_map.automapactive = false_0 as boolean;
    ST_Responder(&raw mut st_notify);
    GAME.am_map.stopped = true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn AM_Start() {
    static mut lastlevel: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    static mut lastepisode: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    if GAME.am_map.stopped == 0 {
        AM_Stop();
    }
    GAME.am_map.stopped = false_0 as boolean;
    if lastlevel != GAME.g_game.gamemap || lastepisode != GAME.g_game.gameepisode {
        AM_LevelInit();
        lastlevel = GAME.g_game.gamemap;
        lastepisode = GAME.g_game.gameepisode;
    }
    AM_initVariables();
    AM_loadPics();
}
#[no_mangle]
pub unsafe extern "C" fn AM_minOutWindowScale() {
    GAME.am_map.scale_mtof = GAME.am_map.min_scale_mtof;
    GAME.am_map.scale_ftom = FixedDiv(FRACUNIT, GAME.am_map.scale_mtof);
    AM_activateNewScale();
}
#[no_mangle]
pub unsafe extern "C" fn AM_maxOutWindowScale() {
    GAME.am_map.scale_mtof = GAME.am_map.max_scale_mtof;
    GAME.am_map.scale_ftom = FixedDiv(FRACUNIT, GAME.am_map.scale_mtof);
    AM_activateNewScale();
}
#[no_mangle]
pub unsafe extern "C" fn AM_Responder(mut ev: *mut event_t) -> boolean {
    let mut rc: ::core::ffi::c_int = 0;
    static mut bigstate: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    static mut buffer: [::core::ffi::c_char; 20] = [0; 20];
    let mut key: ::core::ffi::c_int = 0;
    rc = false_0;
    if GAME.am_map.automapactive == 0 {
        if (*ev).type_0 as ::core::ffi::c_uint
            == ev_keydown as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*ev).data1 == GAME.m_controls.key_map_toggle
        {
            AM_Start();
            GAME.g_game.viewactive = false_0 as boolean;
            rc = true_0;
        }
    } else if (*ev).type_0 as ::core::ffi::c_uint
        == ev_keydown as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        rc = true_0;
        key = (*ev).data1;
        if key == GAME.m_controls.key_map_east {
            if GAME.am_map.followplayer == 0 {
                GAME.am_map.m_paninc.x = FixedMul((4 as fixed_t) << 16 as ::core::ffi::c_int, GAME.am_map.scale_ftom);
            } else {
                rc = false_0;
            }
        } else if key == GAME.m_controls.key_map_west {
            if GAME.am_map.followplayer == 0 {
                GAME.am_map.m_paninc.x = -FixedMul((4 as fixed_t) << 16 as ::core::ffi::c_int, GAME.am_map.scale_ftom);
            } else {
                rc = false_0;
            }
        } else if key == GAME.m_controls.key_map_north {
            if GAME.am_map.followplayer == 0 {
                GAME.am_map.m_paninc.y = FixedMul((4 as fixed_t) << 16 as ::core::ffi::c_int, GAME.am_map.scale_ftom);
            } else {
                rc = false_0;
            }
        } else if key == GAME.m_controls.key_map_south {
            if GAME.am_map.followplayer == 0 {
                GAME.am_map.m_paninc.y = -FixedMul((4 as fixed_t) << 16 as ::core::ffi::c_int, GAME.am_map.scale_ftom);
            } else {
                rc = false_0;
            }
        } else if key == GAME.m_controls.key_map_zoomout {
            GAME.am_map.mtof_zoommul = M_ZOOMOUT as fixed_t;
            GAME.am_map.ftom_zoommul = M_ZOOMIN as fixed_t;
        } else if key == GAME.m_controls.key_map_zoomin {
            GAME.am_map.mtof_zoommul = M_ZOOMIN as fixed_t;
            GAME.am_map.ftom_zoommul = M_ZOOMOUT as fixed_t;
        } else if key == GAME.m_controls.key_map_toggle {
            bigstate = 0 as ::core::ffi::c_int;
            GAME.g_game.viewactive = true_0 as boolean;
            AM_Stop();
        } else if key == GAME.m_controls.key_map_maxzoom {
            bigstate = (bigstate == 0) as ::core::ffi::c_int;
            if bigstate != 0 {
                AM_saveScaleAndLoc();
                AM_minOutWindowScale();
            } else {
                AM_restoreScaleAndLoc();
            }
        } else if key == GAME.m_controls.key_map_follow {
            GAME.am_map.followplayer = (GAME.am_map.followplayer == 0) as ::core::ffi::c_int;
            GAME.am_map.f_oldloc.x = INT_MAX as fixed_t;
            if GAME.am_map.followplayer != 0 {
                (*GAME.am_map.plr).message = b"Follow Mode ON\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            } else {
                (*GAME.am_map.plr).message = b"Follow Mode OFF\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
        } else if key == GAME.m_controls.key_map_grid {
            GAME.am_map.grid = (GAME.am_map.grid == 0) as ::core::ffi::c_int;
            if GAME.am_map.grid != 0 {
                (*GAME.am_map.plr).message = b"Grid ON\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            } else {
                (*GAME.am_map.plr).message = b"Grid OFF\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
        } else if key == GAME.m_controls.key_map_mark {
            M_snprintf(
                &raw mut buffer as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t,
                b"%s %d\0" as *const u8 as *const ::core::ffi::c_char,
                b"Marked Spot\0" as *const u8 as *const ::core::ffi::c_char,
                GAME.am_map.markpointnum,
            );
            (*GAME.am_map.plr).message = &raw mut buffer as *mut ::core::ffi::c_char;
            AM_addMark();
        } else if key == GAME.m_controls.key_map_clearmark {
            AM_clearMarks();
            (*GAME.am_map.plr).message = b"All Marks Cleared\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        } else {
            rc = false_0;
        }
        if GAME.g_game.deathmatch == 0
            && cht_CheckCheat(&raw mut GAME.am_map.cheat_amap, (*ev).data2 as ::core::ffi::c_char) != 0
        {
            rc = false_0;
            GAME.am_map.cheating = (GAME.am_map.cheating + 1 as ::core::ffi::c_int) % 3 as ::core::ffi::c_int;
        }
    } else if (*ev).type_0 as ::core::ffi::c_uint
        == ev_keyup as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        rc = false_0;
        key = (*ev).data1;
        if key == GAME.m_controls.key_map_east {
            if GAME.am_map.followplayer == 0 {
                GAME.am_map.m_paninc.x = 0 as ::core::ffi::c_int as fixed_t;
            }
        } else if key == GAME.m_controls.key_map_west {
            if GAME.am_map.followplayer == 0 {
                GAME.am_map.m_paninc.x = 0 as ::core::ffi::c_int as fixed_t;
            }
        } else if key == GAME.m_controls.key_map_north {
            if GAME.am_map.followplayer == 0 {
                GAME.am_map.m_paninc.y = 0 as ::core::ffi::c_int as fixed_t;
            }
        } else if key == GAME.m_controls.key_map_south {
            if GAME.am_map.followplayer == 0 {
                GAME.am_map.m_paninc.y = 0 as ::core::ffi::c_int as fixed_t;
            }
        } else if key == GAME.m_controls.key_map_zoomout || key == GAME.m_controls.key_map_zoomin {
            GAME.am_map.mtof_zoommul = FRACUNIT as fixed_t;
            GAME.am_map.ftom_zoommul = FRACUNIT as fixed_t;
        }
    }
    return rc as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn AM_changeWindowScale() {
    GAME.am_map.scale_mtof = FixedMul(GAME.am_map.scale_mtof, GAME.am_map.mtof_zoommul);
    GAME.am_map.scale_ftom = FixedDiv(FRACUNIT, GAME.am_map.scale_mtof);
    if GAME.am_map.scale_mtof < GAME.am_map.min_scale_mtof {
        AM_minOutWindowScale();
    } else if GAME.am_map.scale_mtof > GAME.am_map.max_scale_mtof {
        AM_maxOutWindowScale();
    } else {
        AM_activateNewScale();
    };
}
#[no_mangle]
pub unsafe extern "C" fn AM_doFollowPlayer() {
    if GAME.am_map.f_oldloc.x != (*(*GAME.am_map.plr).mo).x || GAME.am_map.f_oldloc.y != (*(*GAME.am_map.plr).mo).y {
        GAME.am_map.m_x = (FixedMul(
            (FixedMul((*(*GAME.am_map.plr).mo).x, GAME.am_map.scale_mtof) >> 16 as ::core::ffi::c_int)
                << 16 as ::core::ffi::c_int,
            GAME.am_map.scale_ftom,
        ) as ::core::ffi::c_int
            - GAME.am_map.m_w as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as fixed_t;
        GAME.am_map.m_y = (FixedMul(
            (FixedMul((*(*GAME.am_map.plr).mo).y, GAME.am_map.scale_mtof) >> 16 as ::core::ffi::c_int)
                << 16 as ::core::ffi::c_int,
            GAME.am_map.scale_ftom,
        ) as ::core::ffi::c_int
            - GAME.am_map.m_h as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as fixed_t;
        GAME.am_map.m_x2 = GAME.am_map.m_x + GAME.am_map.m_w;
        GAME.am_map.m_y2 = GAME.am_map.m_y + GAME.am_map.m_h;
        GAME.am_map.f_oldloc.x = (*(*GAME.am_map.plr).mo).x;
        GAME.am_map.f_oldloc.y = (*(*GAME.am_map.plr).mo).y;
    }
}
#[no_mangle]
pub unsafe extern "C" fn AM_updateLightLev() {
    static mut nexttic: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    static mut litelevels: [::core::ffi::c_int; 8] = [
        0 as ::core::ffi::c_int,
        4 as ::core::ffi::c_int,
        7 as ::core::ffi::c_int,
        10 as ::core::ffi::c_int,
        12 as ::core::ffi::c_int,
        14 as ::core::ffi::c_int,
        15 as ::core::ffi::c_int,
        15 as ::core::ffi::c_int,
    ];
    static mut litelevelscnt: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if GAME.am_map.amclock > nexttic {
        let fresh1 = litelevelscnt;
        litelevelscnt = litelevelscnt + 1;
        GAME.am_map.lightlev = litelevels[fresh1 as usize];
        if litelevelscnt as usize
            == (::core::mem::size_of::<[::core::ffi::c_int; 8]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_int>() as usize)
        {
            litelevelscnt = 0 as ::core::ffi::c_int;
        }
        nexttic = GAME.am_map.amclock + 6 as ::core::ffi::c_int - GAME.am_map.amclock % 6 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn AM_Ticker() {
    if GAME.am_map.automapactive == 0 {
        return;
    }
    GAME.am_map.amclock += 1;
    if GAME.am_map.followplayer != 0 {
        AM_doFollowPlayer();
    }
    if GAME.am_map.ftom_zoommul != FRACUNIT {
        AM_changeWindowScale();
    }
    if GAME.am_map.m_paninc.x != 0 || GAME.am_map.m_paninc.y != 0 {
        AM_changeWindowLoc();
    }
}
#[no_mangle]
pub unsafe extern "C" fn AM_clearFB(mut color: ::core::ffi::c_int) {
    memset(GAME.am_map.fb as *mut ::core::ffi::c_void, color, (GAME.am_map.f_w * GAME.am_map.f_h) as size_t);
}
#[no_mangle]
pub unsafe extern "C" fn AM_clipMline(mut ml: *mut mline_t, mut fl: *mut fline_t) -> boolean {
    let mut outcode1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut outcode2: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut outside: ::core::ffi::c_int = 0;
    let mut tmp: fpoint_t = fpoint_t { x: 0, y: 0 };
    let mut dx: ::core::ffi::c_int = 0;
    let mut dy: ::core::ffi::c_int = 0;
    if (*ml).a.y > GAME.am_map.m_y2 {
        outcode1 = TOP as ::core::ffi::c_int;
    } else if (*ml).a.y < GAME.am_map.m_y {
        outcode1 = BOTTOM as ::core::ffi::c_int;
    }
    if (*ml).b.y > GAME.am_map.m_y2 {
        outcode2 = TOP as ::core::ffi::c_int;
    } else if (*ml).b.y < GAME.am_map.m_y {
        outcode2 = BOTTOM as ::core::ffi::c_int;
    }
    if outcode1 & outcode2 != 0 {
        return false_0 as boolean;
    }
    if (*ml).a.x < GAME.am_map.m_x {
        outcode1 |= LEFT as ::core::ffi::c_int;
    } else if (*ml).a.x > GAME.am_map.m_x2 {
        outcode1 |= RIGHT as ::core::ffi::c_int;
    }
    if (*ml).b.x < GAME.am_map.m_x {
        outcode2 |= LEFT as ::core::ffi::c_int;
    } else if (*ml).b.x > GAME.am_map.m_x2 {
        outcode2 |= RIGHT as ::core::ffi::c_int;
    }
    if outcode1 & outcode2 != 0 {
        return false_0 as boolean;
    }
    (*fl).a.x = (GAME.am_map.f_x as fixed_t
        + (FixedMul((*ml).a.x - GAME.am_map.m_x, GAME.am_map.scale_mtof) >> 16 as ::core::ffi::c_int))
        as ::core::ffi::c_int;
    (*fl).a.y = (GAME.am_map.f_y as fixed_t
        + (GAME.am_map.f_h as fixed_t - (FixedMul((*ml).a.y - GAME.am_map.m_y, GAME.am_map.scale_mtof) >> 16 as ::core::ffi::c_int)))
        as ::core::ffi::c_int;
    (*fl).b.x = (GAME.am_map.f_x as fixed_t
        + (FixedMul((*ml).b.x - GAME.am_map.m_x, GAME.am_map.scale_mtof) >> 16 as ::core::ffi::c_int))
        as ::core::ffi::c_int;
    (*fl).b.y = (GAME.am_map.f_y as fixed_t
        + (GAME.am_map.f_h as fixed_t - (FixedMul((*ml).b.y - GAME.am_map.m_y, GAME.am_map.scale_mtof) >> 16 as ::core::ffi::c_int)))
        as ::core::ffi::c_int;
    outcode1 = 0 as ::core::ffi::c_int;
    if (*fl).a.y < 0 as ::core::ffi::c_int {
        outcode1 |= TOP as ::core::ffi::c_int;
    } else if (*fl).a.y >= GAME.am_map.f_h {
        outcode1 |= BOTTOM as ::core::ffi::c_int;
    }
    if (*fl).a.x < 0 as ::core::ffi::c_int {
        outcode1 |= LEFT as ::core::ffi::c_int;
    } else if (*fl).a.x >= GAME.am_map.f_w {
        outcode1 |= RIGHT as ::core::ffi::c_int;
    }
    outcode2 = 0 as ::core::ffi::c_int;
    if (*fl).b.y < 0 as ::core::ffi::c_int {
        outcode2 |= TOP as ::core::ffi::c_int;
    } else if (*fl).b.y >= GAME.am_map.f_h {
        outcode2 |= BOTTOM as ::core::ffi::c_int;
    }
    if (*fl).b.x < 0 as ::core::ffi::c_int {
        outcode2 |= LEFT as ::core::ffi::c_int;
    } else if (*fl).b.x >= GAME.am_map.f_w {
        outcode2 |= RIGHT as ::core::ffi::c_int;
    }
    if outcode1 & outcode2 != 0 {
        return false_0 as boolean;
    }
    while outcode1 | outcode2 != 0 {
        if outcode1 != 0 {
            outside = outcode1;
        } else {
            outside = outcode2;
        }
        if outside & TOP as ::core::ffi::c_int != 0 {
            dy = (*fl).a.y - (*fl).b.y;
            dx = (*fl).b.x - (*fl).a.x;
            tmp.x = (*fl).a.x + dx * (*fl).a.y / dy;
            tmp.y = 0 as ::core::ffi::c_int;
        } else if outside & BOTTOM as ::core::ffi::c_int != 0 {
            dy = (*fl).a.y - (*fl).b.y;
            dx = (*fl).b.x - (*fl).a.x;
            tmp.x = (*fl).a.x + dx * ((*fl).a.y - GAME.am_map.f_h) / dy;
            tmp.y = GAME.am_map.f_h - 1 as ::core::ffi::c_int;
        } else if outside & RIGHT as ::core::ffi::c_int != 0 {
            dy = (*fl).b.y - (*fl).a.y;
            dx = (*fl).b.x - (*fl).a.x;
            tmp.y = (*fl).a.y + dy * (GAME.am_map.f_w - 1 as ::core::ffi::c_int - (*fl).a.x) / dx;
            tmp.x = GAME.am_map.f_w - 1 as ::core::ffi::c_int;
        } else if outside & LEFT as ::core::ffi::c_int != 0 {
            dy = (*fl).b.y - (*fl).a.y;
            dx = (*fl).b.x - (*fl).a.x;
            tmp.y = (*fl).a.y + dy * -(*fl).a.x / dx;
            tmp.x = 0 as ::core::ffi::c_int;
        } else {
            tmp.x = 0 as ::core::ffi::c_int;
            tmp.y = 0 as ::core::ffi::c_int;
        }
        if outside == outcode1 {
            (*fl).a = tmp;
            outcode1 = 0 as ::core::ffi::c_int;
            if (*fl).a.y < 0 as ::core::ffi::c_int {
                outcode1 |= TOP as ::core::ffi::c_int;
            } else if (*fl).a.y >= GAME.am_map.f_h {
                outcode1 |= BOTTOM as ::core::ffi::c_int;
            }
            if (*fl).a.x < 0 as ::core::ffi::c_int {
                outcode1 |= LEFT as ::core::ffi::c_int;
            } else if (*fl).a.x >= GAME.am_map.f_w {
                outcode1 |= RIGHT as ::core::ffi::c_int;
            }
        } else {
            (*fl).b = tmp;
            outcode2 = 0 as ::core::ffi::c_int;
            if (*fl).b.y < 0 as ::core::ffi::c_int {
                outcode2 |= TOP as ::core::ffi::c_int;
            } else if (*fl).b.y >= GAME.am_map.f_h {
                outcode2 |= BOTTOM as ::core::ffi::c_int;
            }
            if (*fl).b.x < 0 as ::core::ffi::c_int {
                outcode2 |= LEFT as ::core::ffi::c_int;
            } else if (*fl).b.x >= GAME.am_map.f_w {
                outcode2 |= RIGHT as ::core::ffi::c_int;
            }
        }
        if outcode1 & outcode2 != 0 {
            return false_0 as boolean;
        }
    }
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn AM_drawFline(mut fl: *mut fline_t, mut color: ::core::ffi::c_int) {
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut dx: ::core::ffi::c_int = 0;
    let mut dy: ::core::ffi::c_int = 0;
    let mut sx: ::core::ffi::c_int = 0;
    let mut sy: ::core::ffi::c_int = 0;
    let mut ax: ::core::ffi::c_int = 0;
    let mut ay: ::core::ffi::c_int = 0;
    let mut d: ::core::ffi::c_int = 0;
    static mut fuck: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if (*fl).a.x < 0 as ::core::ffi::c_int
        || (*fl).a.x >= GAME.am_map.f_w
        || (*fl).a.y < 0 as ::core::ffi::c_int
        || (*fl).a.y >= GAME.am_map.f_h
        || (*fl).b.x < 0 as ::core::ffi::c_int
        || (*fl).b.x >= GAME.am_map.f_w
        || (*fl).b.y < 0 as ::core::ffi::c_int
        || (*fl).b.y >= GAME.am_map.f_h
    {
        let fresh0 = fuck;
        fuck = fuck + 1;
        fprintf(
            stderr,
            b"fuck %d \r\0" as *const u8 as *const ::core::ffi::c_char,
            fresh0,
        );
        return;
    }
    dx = (*fl).b.x - (*fl).a.x;
    ax = 2 as ::core::ffi::c_int
        * (if dx < 0 as ::core::ffi::c_int {
            -dx
        } else {
            dx
        });
    sx = if dx < 0 as ::core::ffi::c_int {
        -(1 as ::core::ffi::c_int)
    } else {
        1 as ::core::ffi::c_int
    };
    dy = (*fl).b.y - (*fl).a.y;
    ay = 2 as ::core::ffi::c_int
        * (if dy < 0 as ::core::ffi::c_int {
            -dy
        } else {
            dy
        });
    sy = if dy < 0 as ::core::ffi::c_int {
        -(1 as ::core::ffi::c_int)
    } else {
        1 as ::core::ffi::c_int
    };
    x = (*fl).a.x;
    y = (*fl).a.y;
    if ax > ay {
        d = ay - ax / 2 as ::core::ffi::c_int;
        loop {
            *GAME.am_map.fb.offset((y * GAME.am_map.f_w + x) as isize) = color as byte;
            if x == (*fl).b.x {
                return;
            }
            if d >= 0 as ::core::ffi::c_int {
                y += sy;
                d -= ax;
            }
            x += sx;
            d += ay;
        }
    } else {
        d = ax - ay / 2 as ::core::ffi::c_int;
        loop {
            *GAME.am_map.fb.offset((y * GAME.am_map.f_w + x) as isize) = color as byte;
            if y == (*fl).b.y {
                return;
            }
            if d >= 0 as ::core::ffi::c_int {
                x += sx;
                d -= ay;
            }
            y += sy;
            d += ax;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn AM_drawMline(mut ml: *mut mline_t, mut color: ::core::ffi::c_int) {
    static mut fl: fline_t = fline_t {
        a: fpoint_t { x: 0, y: 0 },
        b: fpoint_t { x: 0, y: 0 },
    };
    if AM_clipMline(ml, &raw mut fl) != 0 {
        AM_drawFline(&raw mut fl, color);
    }
}
#[no_mangle]
pub unsafe extern "C" fn AM_drawGrid(mut color: ::core::ffi::c_int) {
    let mut x: fixed_t = 0;
    let mut y: fixed_t = 0;
    let mut start: fixed_t = 0;
    let mut end: fixed_t = 0;
    let mut ml: mline_t = mline_t {
        a: mpoint_t { x: 0, y: 0 },
        b: mpoint_t { x: 0, y: 0 },
    };
    start = GAME.am_map.m_x;
    if (start as ::core::ffi::c_int - bmaporgx as ::core::ffi::c_int) % (MAPBLOCKUNITS << FRACBITS)
        != 0
    {
        start += (MAPBLOCKUNITS << FRACBITS)
            - (start as ::core::ffi::c_int - bmaporgx as ::core::ffi::c_int)
                % (MAPBLOCKUNITS << FRACBITS);
    }
    end = GAME.am_map.m_x + GAME.am_map.m_w;
    ml.a.y = GAME.am_map.m_y;
    ml.b.y = GAME.am_map.m_y + GAME.am_map.m_h;
    x = start;
    while x < end {
        ml.a.x = x;
        ml.b.x = x;
        AM_drawMline(&raw mut ml, color);
        x += MAPBLOCKUNITS << FRACBITS;
    }
    start = GAME.am_map.m_y;
    if (start as ::core::ffi::c_int - bmaporgy as ::core::ffi::c_int) % (MAPBLOCKUNITS << FRACBITS)
        != 0
    {
        start += (MAPBLOCKUNITS << FRACBITS)
            - (start as ::core::ffi::c_int - bmaporgy as ::core::ffi::c_int)
                % (MAPBLOCKUNITS << FRACBITS);
    }
    end = GAME.am_map.m_y + GAME.am_map.m_h;
    ml.a.x = GAME.am_map.m_x;
    ml.b.x = GAME.am_map.m_x + GAME.am_map.m_w;
    y = start;
    while y < end {
        ml.a.y = y;
        ml.b.y = y;
        AM_drawMline(&raw mut ml, color);
        y += MAPBLOCKUNITS << FRACBITS;
    }
}
#[no_mangle]
pub unsafe extern "C" fn AM_drawWalls() {
    let mut i: ::core::ffi::c_int = 0;
    static mut l: mline_t = mline_t {
        a: mpoint_t { x: 0, y: 0 },
        b: mpoint_t { x: 0, y: 0 },
    };
    i = 0 as ::core::ffi::c_int;
    while i < GAME.p_setup.numlines {
        l.a.x = (*(*GAME.p_setup.lines.offset(i as isize)).v1).x;
        l.a.y = (*(*GAME.p_setup.lines.offset(i as isize)).v1).y;
        l.b.x = (*(*GAME.p_setup.lines.offset(i as isize)).v2).x;
        l.b.y = (*(*GAME.p_setup.lines.offset(i as isize)).v2).y;
        if GAME.am_map.cheating != 0 || (*GAME.p_setup.lines.offset(i as isize)).flags as ::core::ffi::c_int & ML_MAPPED != 0
        {
            if !((*GAME.p_setup.lines.offset(i as isize)).flags as ::core::ffi::c_int & LINE_NEVERSEE != 0
                && GAME.am_map.cheating == 0)
            {
                if (*GAME.p_setup.lines.offset(i as isize)).backsector.is_null() {
                    AM_drawMline(&raw mut l, WALLCOLORS + GAME.am_map.lightlev);
                } else if (*GAME.p_setup.lines.offset(i as isize)).special as ::core::ffi::c_int
                    == 39 as ::core::ffi::c_int
                {
                    AM_drawMline(&raw mut l, WALLCOLORS + WALLRANGE / 2 as ::core::ffi::c_int);
                } else if (*GAME.p_setup.lines.offset(i as isize)).flags as ::core::ffi::c_int & ML_SECRET != 0 {
                    if GAME.am_map.cheating != 0 {
                        AM_drawMline(&raw mut l, SECRETWALLCOLORS + GAME.am_map.lightlev);
                    } else {
                        AM_drawMline(&raw mut l, WALLCOLORS + GAME.am_map.lightlev);
                    }
                } else if (*(*GAME.p_setup.lines.offset(i as isize)).backsector).floorheight
                    != (*(*GAME.p_setup.lines.offset(i as isize)).frontsector).floorheight
                {
                    AM_drawMline(&raw mut l, FDWALLCOLORS + GAME.am_map.lightlev);
                } else if (*(*GAME.p_setup.lines.offset(i as isize)).backsector).ceilingheight
                    != (*(*GAME.p_setup.lines.offset(i as isize)).frontsector).ceilingheight
                {
                    AM_drawMline(&raw mut l, CDWALLCOLORS + GAME.am_map.lightlev);
                } else if GAME.am_map.cheating != 0 {
                    AM_drawMline(&raw mut l, TSWALLCOLORS + GAME.am_map.lightlev);
                }
            }
        } else if (*GAME.am_map.plr).powers[pw_allmap as ::core::ffi::c_int as usize] != 0 {
            if (*GAME.p_setup.lines.offset(i as isize)).flags as ::core::ffi::c_int & LINE_NEVERSEE == 0 {
                AM_drawMline(&raw mut l, GRAYS + 3 as ::core::ffi::c_int);
            }
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn AM_rotate(mut x: *mut fixed_t, mut y: *mut fixed_t, mut a: angle_t) {
    let mut tmpx: fixed_t = 0;
    tmpx = FixedMul(*x, *GAME.tables.finecosine.offset((a >> ANGLETOFINESHIFT) as isize))
        - FixedMul(*y, GAME.tables.finesine[(a >> ANGLETOFINESHIFT) as usize]);
    *y = FixedMul(*x, GAME.tables.finesine[(a >> ANGLETOFINESHIFT) as usize])
        + FixedMul(*y, *GAME.tables.finecosine.offset((a >> ANGLETOFINESHIFT) as isize));
    *x = tmpx;
}
#[no_mangle]
pub unsafe extern "C" fn AM_drawLineCharacter(
    mut lineguy: *mut mline_t,
    mut lineguylines: ::core::ffi::c_int,
    mut scale: fixed_t,
    mut angle: angle_t,
    mut color: ::core::ffi::c_int,
    mut x: fixed_t,
    mut y: fixed_t,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut l: mline_t = mline_t {
        a: mpoint_t { x: 0, y: 0 },
        b: mpoint_t { x: 0, y: 0 },
    };
    i = 0 as ::core::ffi::c_int;
    while i < lineguylines {
        l.a.x = (*lineguy.offset(i as isize)).a.x;
        l.a.y = (*lineguy.offset(i as isize)).a.y;
        if scale != 0 {
            l.a.x = FixedMul(scale, l.a.x);
            l.a.y = FixedMul(scale, l.a.y);
        }
        if angle != 0 {
            AM_rotate(&raw mut l.a.x, &raw mut l.a.y, angle);
        }
        l.a.x += x;
        l.a.y += y;
        l.b.x = (*lineguy.offset(i as isize)).b.x;
        l.b.y = (*lineguy.offset(i as isize)).b.y;
        if scale != 0 {
            l.b.x = FixedMul(scale, l.b.x);
            l.b.y = FixedMul(scale, l.b.y);
        }
        if angle != 0 {
            AM_rotate(&raw mut l.b.x, &raw mut l.b.y, angle);
        }
        l.b.x += x;
        l.b.y += y;
        AM_drawMline(&raw mut l, color);
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn AM_drawPlayers() {
    let mut i: ::core::ffi::c_int = 0;
    let mut p: *mut player_t = ::core::ptr::null_mut::<player_t>();
    static mut their_colors: [::core::ffi::c_int; 4] = [GREENS, GRAYS, BROWNS, REDS];
    let mut their_color: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut color: ::core::ffi::c_int = 0;
    if GAME.g_game.netgame == 0 {
        if GAME.am_map.cheating != 0 {
            AM_drawLineCharacter(
                &raw mut GAME.am_map.cheat_player_arrow as *mut mline_t,
                (::core::mem::size_of::<[mline_t; 16]>() as usize)
                    .wrapping_div(::core::mem::size_of::<mline_t>() as usize)
                    as ::core::ffi::c_int,
                0 as fixed_t,
                (*(*GAME.am_map.plr).mo).angle,
                WHITE,
                (*(*GAME.am_map.plr).mo).x,
                (*(*GAME.am_map.plr).mo).y,
            );
        } else {
            AM_drawLineCharacter(
                &raw mut GAME.am_map.player_arrow as *mut mline_t,
                (::core::mem::size_of::<[mline_t; 7]>() as usize)
                    .wrapping_div(::core::mem::size_of::<mline_t>() as usize)
                    as ::core::ffi::c_int,
                0 as fixed_t,
                (*(*GAME.am_map.plr).mo).angle,
                WHITE,
                (*(*GAME.am_map.plr).mo).x,
                (*(*GAME.am_map.plr).mo).y,
            );
        }
        return;
    }
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        their_color += 1;
        p = (&raw mut GAME.g_game.players as *mut player_t).offset(i as isize) as *mut player_t;
        if !(GAME.g_game.deathmatch != 0 && GAME.g_game.singledemo == 0 && p != GAME.am_map.plr) {
            if !(GAME.g_game.playeringame[i as usize] == 0) {
                if (*p).powers[pw_invisibility as ::core::ffi::c_int as usize] != 0 {
                    color = 246 as ::core::ffi::c_int;
                } else {
                    color = their_colors[their_color as usize];
                }
                AM_drawLineCharacter(
                    &raw mut GAME.am_map.player_arrow as *mut mline_t,
                    (::core::mem::size_of::<[mline_t; 7]>() as usize)
                        .wrapping_div(::core::mem::size_of::<mline_t>() as usize)
                        as ::core::ffi::c_int,
                    0 as fixed_t,
                    (*(*p).mo).angle,
                    color,
                    (*(*p).mo).x,
                    (*(*p).mo).y,
                );
            }
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn AM_drawThings(
    mut colors: ::core::ffi::c_int,
    mut colorrange: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut t: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    i = 0 as ::core::ffi::c_int;
    while i < GAME.p_setup.numsectors {
        t = (*GAME.p_setup.sectors.offset(i as isize)).thinglist;
        while !t.is_null() {
            AM_drawLineCharacter(
                &raw mut thintriangle_guy as *mut mline_t,
                (::core::mem::size_of::<[mline_t; 3]>() as usize)
                    .wrapping_div(::core::mem::size_of::<mline_t>() as usize)
                    as ::core::ffi::c_int,
                (16 as fixed_t) << FRACBITS,
                (*t).angle,
                colors + GAME.am_map.lightlev,
                (*t).x,
                (*t).y,
            );
            t = (*t).snext as *mut mobj_t;
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn AM_drawMarks() {
    let mut i: ::core::ffi::c_int = 0;
    let mut fx: ::core::ffi::c_int = 0;
    let mut fy: ::core::ffi::c_int = 0;
    let mut w: ::core::ffi::c_int = 0;
    let mut h: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < AM_NUMMARKPOINTS {
        if GAME.am_map.markpoints[i as usize].x != -(1 as ::core::ffi::c_int) {
            w = 5 as ::core::ffi::c_int;
            h = 6 as ::core::ffi::c_int;
            fx = (GAME.am_map.f_x as fixed_t
                + (FixedMul(GAME.am_map.markpoints[i as usize].x - GAME.am_map.m_x, GAME.am_map.scale_mtof)
                    >> 16 as ::core::ffi::c_int)) as ::core::ffi::c_int;
            fy = (GAME.am_map.f_y as fixed_t
                + (GAME.am_map.f_h as fixed_t
                    - (FixedMul(GAME.am_map.markpoints[i as usize].y - GAME.am_map.m_y, GAME.am_map.scale_mtof)
                        >> 16 as ::core::ffi::c_int))) as ::core::ffi::c_int;
            if fx >= GAME.am_map.f_x && fx <= GAME.am_map.f_w - w && fy >= GAME.am_map.f_y && fy <= GAME.am_map.f_h - h {
                V_DrawPatch(GAME.alias(), fx, fy, GAME.am_map.marknums[i as usize]);
            }
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn AM_drawCrosshair(mut color: ::core::ffi::c_int) {
    *GAME.am_map.fb.offset((GAME.am_map.f_w * (GAME.am_map.f_h + 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int) as isize) =
        color as byte;
}
#[no_mangle]
pub unsafe extern "C" fn AM_Drawer() {
    if GAME.am_map.automapactive == 0 {
        return;
    }
    AM_clearFB(BACKGROUND);
    if GAME.am_map.grid != 0 {
        AM_drawGrid(GRIDCOLORS);
    }
    AM_drawWalls();
    AM_drawPlayers();
    if GAME.am_map.cheating == 2 as ::core::ffi::c_int {
        AM_drawThings(THINGCOLORS, THINGRANGE);
    }
    AM_drawCrosshair(XHAIRCOLORS);
    AM_drawMarks();
    V_MarkRect(GAME.alias(), GAME.am_map.f_x, GAME.am_map.f_y, GAME.am_map.f_w, GAME.am_map.f_h);
}
unsafe extern "C" fn run_static_initializers() {
    GAME.am_map.cheat_amap = cheatseq_t {
        sequence: ::core::mem::transmute::<[u8; 25], [::core::ffi::c_char; 25]>(
            *b"iddt\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
        sequence_len: (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as size_t)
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

pub struct AmMapState {
    pub player_arrow: [mline_t; 7],
    pub cheat_player_arrow: [mline_t; 16],
    pub cheating: ::core::ffi::c_int,
    pub grid: ::core::ffi::c_int,
    pub leveljuststarted: ::core::ffi::c_int,
    pub automapactive: boolean,
    pub finit_width: ::core::ffi::c_int,
    pub finit_height: ::core::ffi::c_int,
    pub f_x: ::core::ffi::c_int,
    pub f_y: ::core::ffi::c_int,
    pub f_w: ::core::ffi::c_int,
    pub f_h: ::core::ffi::c_int,
    pub lightlev: ::core::ffi::c_int,
    pub fb: *mut byte,
    pub amclock: ::core::ffi::c_int,
    pub m_paninc: mpoint_t,
    pub mtof_zoommul: fixed_t,
    pub ftom_zoommul: fixed_t,
    pub m_y: fixed_t,
    pub m_x: fixed_t,
    pub m_y2: fixed_t,
    pub m_x2: fixed_t,
    pub m_w: fixed_t,
    pub m_h: fixed_t,
    pub min_x: fixed_t,
    pub min_y: fixed_t,
    pub max_x: fixed_t,
    pub max_y: fixed_t,
    pub max_w: fixed_t,
    pub max_h: fixed_t,
    pub min_w: fixed_t,
    pub min_h: fixed_t,
    pub min_scale_mtof: fixed_t,
    pub max_scale_mtof: fixed_t,
    pub old_m_h: fixed_t,
    pub old_m_w: fixed_t,
    pub old_m_y: fixed_t,
    pub old_m_x: fixed_t,
    pub f_oldloc: mpoint_t,
    pub scale_mtof: fixed_t,
    pub scale_ftom: fixed_t,
    pub plr: *mut player_t,
    pub marknums: [*mut patch_t; 10],
    pub markpoints: [mpoint_t; 10],
    pub markpointnum: ::core::ffi::c_int,
    pub followplayer: ::core::ffi::c_int,
    pub cheat_amap: cheatseq_t,
    pub stopped: boolean,
}
impl AmMapState {
    pub const fn new() -> Self {
        Self {
            player_arrow: [
    mline_t {
        a: mpoint_t {
            x: -R_0 + R_0 / 8 as fixed_t,
            y: 0 as fixed_t,
        },
        b: mpoint_t {
            x: R_0,
            y: 0 as fixed_t,
        },
    },
    mline_t {
        a: mpoint_t {
            x: R_0,
            y: 0 as fixed_t,
        },
        b: mpoint_t {
            x: R_0 - R_0 / 2 as fixed_t,
            y: R_0 / 4 as fixed_t,
        },
    },
    mline_t {
        a: mpoint_t {
            x: R_0,
            y: 0 as fixed_t,
        },
        b: mpoint_t {
            x: R_0 - R_0 / 2 as fixed_t,
            y: -R_0 / 4 as fixed_t,
        },
    },
    mline_t {
        a: mpoint_t {
            x: -R_0 + R_0 / 8 as fixed_t,
            y: 0 as fixed_t,
        },
        b: mpoint_t {
            x: -R_0 - R_0 / 8 as fixed_t,
            y: R_0 / 4 as fixed_t,
        },
    },
    mline_t {
        a: mpoint_t {
            x: -R_0 + R_0 / 8 as fixed_t,
            y: 0 as fixed_t,
        },
        b: mpoint_t {
            x: -R_0 - R_0 / 8 as fixed_t,
            y: -R_0 / 4 as fixed_t,
        },
    },
    mline_t {
        a: mpoint_t {
            x: -R_0 + 3 as fixed_t * R_0 / 8 as fixed_t,
            y: 0 as fixed_t,
        },
        b: mpoint_t {
            x: -R_0 + R_0 / 8 as fixed_t,
            y: R_0 / 4 as fixed_t,
        },
    },
    mline_t {
        a: mpoint_t {
            x: -R_0 + 3 as fixed_t * R_0 / 8 as fixed_t,
            y: 0 as fixed_t,
        },
        b: mpoint_t {
            x: -R_0 + R_0 / 8 as fixed_t,
            y: -R_0 / 4 as fixed_t,
        },
    },
],
            cheat_player_arrow: [
    mline_t {
        a: mpoint_t {
            x: -R_1 + R_1 / 8 as fixed_t,
            y: 0 as fixed_t,
        },
        b: mpoint_t {
            x: R_1,
            y: 0 as fixed_t,
        },
    },
    mline_t {
        a: mpoint_t {
            x: R_1,
            y: 0 as fixed_t,
        },
        b: mpoint_t {
            x: R_1 - R_1 / 2 as fixed_t,
            y: R_1 / 6 as fixed_t,
        },
    },
    mline_t {
        a: mpoint_t {
            x: R_1,
            y: 0 as fixed_t,
        },
        b: mpoint_t {
            x: R_1 - R_1 / 2 as fixed_t,
            y: -R_1 / 6 as fixed_t,
        },
    },
    mline_t {
        a: mpoint_t {
            x: -R_1 + R_1 / 8 as fixed_t,
            y: 0 as fixed_t,
        },
        b: mpoint_t {
            x: -R_1 - R_1 / 8 as fixed_t,
            y: R_1 / 6 as fixed_t,
        },
    },
    mline_t {
        a: mpoint_t {
            x: -R_1 + R_1 / 8 as fixed_t,
            y: 0 as fixed_t,
        },
        b: mpoint_t {
            x: -R_1 - R_1 / 8 as fixed_t,
            y: -R_1 / 6 as fixed_t,
        },
    },
    mline_t {
        a: mpoint_t {
            x: -R_1 + 3 as fixed_t * R_1 / 8 as fixed_t,
            y: 0 as fixed_t,
        },
        b: mpoint_t {
            x: -R_1 + R_1 / 8 as fixed_t,
            y: R_1 / 6 as fixed_t,
        },
    },
    mline_t {
        a: mpoint_t {
            x: -R_1 + 3 as fixed_t * R_1 / 8 as fixed_t,
            y: 0 as fixed_t,
        },
        b: mpoint_t {
            x: -R_1 + R_1 / 8 as fixed_t,
            y: -R_1 / 6 as fixed_t,
        },
    },
    mline_t {
        a: mpoint_t {
            x: -R_1 / 2 as fixed_t,
            y: 0 as fixed_t,
        },
        b: mpoint_t {
            x: -R_1 / 2 as fixed_t,
            y: -R_1 / 6 as fixed_t,
        },
    },
    mline_t {
        a: mpoint_t {
            x: -R_1 / 2 as fixed_t,
            y: -R_1 / 6 as fixed_t,
        },
        b: mpoint_t {
            x: -R_1 / 2 as fixed_t + R_1 / 6 as fixed_t,
            y: -R_1 / 6 as fixed_t,
        },
    },
    mline_t {
        a: mpoint_t {
            x: -R_1 / 2 as fixed_t + R_1 / 6 as fixed_t,
            y: -R_1 / 6 as fixed_t,
        },
        b: mpoint_t {
            x: -R_1 / 2 as fixed_t + R_1 / 6 as fixed_t,
            y: R_1 / 4 as fixed_t,
        },
    },
    mline_t {
        a: mpoint_t {
            x: -R_1 / 6 as fixed_t,
            y: 0 as fixed_t,
        },
        b: mpoint_t {
            x: -R_1 / 6 as fixed_t,
            y: -R_1 / 6 as fixed_t,
        },
    },
    mline_t {
        a: mpoint_t {
            x: -R_1 / 6 as fixed_t,
            y: -R_1 / 6 as fixed_t,
        },
        b: mpoint_t {
            x: 0 as fixed_t,
            y: -R_1 / 6 as fixed_t,
        },
    },
    mline_t {
        a: mpoint_t {
            x: 0 as fixed_t,
            y: -R_1 / 6 as fixed_t,
        },
        b: mpoint_t {
            x: 0 as fixed_t,
            y: R_1 / 4 as fixed_t,
        },
    },
    mline_t {
        a: mpoint_t {
            x: R_1 / 6 as fixed_t,
            y: R_1 / 4 as fixed_t,
        },
        b: mpoint_t {
            x: R_1 / 6 as fixed_t,
            y: -R_1 / 7 as fixed_t,
        },
    },
    mline_t {
        a: mpoint_t {
            x: R_1 / 6 as fixed_t,
            y: -R_1 / 7 as fixed_t,
        },
        b: mpoint_t {
            x: R_1 / 6 as fixed_t + R_1 / 32 as fixed_t,
            y: -R_1 / 7 as fixed_t - R_1 / 32 as fixed_t,
        },
    },
    mline_t {
        a: mpoint_t {
            x: R_1 / 6 as fixed_t + R_1 / 32 as fixed_t,
            y: -R_1 / 7 as fixed_t - R_1 / 32 as fixed_t,
        },
        b: mpoint_t {
            x: R_1 / 6 as fixed_t + R_1 / 10 as fixed_t,
            y: -R_1 / 7 as fixed_t,
        },
    },
],
            cheating: 0 as ::core::ffi::c_int,
            grid: 0 as ::core::ffi::c_int,
            leveljuststarted: 1 as ::core::ffi::c_int,
            automapactive: false_0 as boolean,
            finit_width: SCREENWIDTH,
            finit_height: SCREENHEIGHT - 32 as ::core::ffi::c_int,
            f_x: 0,
            f_y: 0,
            f_w: 0,
            f_h: 0,
            lightlev: 0,
            fb: ::core::ptr::null::<byte>() as *mut byte,
            amclock: 0,
            m_paninc: mpoint_t { x: 0, y: 0 },
            mtof_zoommul: 0,
            ftom_zoommul: 0,
            m_y: 0,
            m_x: 0,
            m_y2: 0,
            m_x2: 0,
            m_w: 0,
            m_h: 0,
            min_x: 0,
            min_y: 0,
            max_x: 0,
            max_y: 0,
            max_w: 0,
            max_h: 0,
            min_w: 0,
            min_h: 0,
            min_scale_mtof: 0,
            max_scale_mtof: 0,
            old_m_h: 0,
            old_m_w: 0,
            old_m_y: 0,
            old_m_x: 0,
            f_oldloc: mpoint_t { x: 0, y: 0 },
            scale_mtof: INITSCALEMTOF as fixed_t,
            scale_ftom: 0,
            plr: ::core::ptr::null::<player_t>() as *mut player_t,
            marknums: [::core::ptr::null::<patch_t>() as *mut patch_t; 10],
            markpoints: [mpoint_t { x: 0, y: 0 }; 10],
            markpointnum: 0 as ::core::ffi::c_int,
            followplayer: 1 as ::core::ffi::c_int,
            cheat_amap: cheatseq_t {
    sequence: [0; 25],
    sequence_len: 0,
    parameter_chars: 0,
    chars_read: 0,
    param_chars_read: 0,
    parameter_buf: [0; 5],
},
            stopped: true_0 as boolean,
        }
    }
}
