use crate::types::*;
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
    fn cht_CheckCheat(cht: *mut cheatseq_t, key: ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn ST_Responder(ev: *mut event_t) -> boolean;
    fn FixedMul(a: fixed_t, b: fixed_t) -> fixed_t;
    fn FixedDiv(a: fixed_t, b: fixed_t) -> fixed_t;
    static finesine: [fixed_t; 10240];
    static mut finecosine: *const fixed_t;
    static mut I_VideoBuffer: *mut byte;
    static mut numvertexes: ::core::ffi::c_int;
    static mut vertexes: *mut vertex_t;
    static mut numsectors: ::core::ffi::c_int;
    static mut sectors: *mut sector_t;
    static mut numlines: ::core::ffi::c_int;
    static mut lines: *mut line_t;
    static mut bmaporgx: fixed_t;
    static mut bmaporgy: fixed_t;
    fn W_CacheLumpName(
        name: *mut ::core::ffi::c_char,
        tag: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn W_ReleaseLumpName(name: *mut ::core::ffi::c_char);
    static mut key_map_north: ::core::ffi::c_int;
    static mut key_map_south: ::core::ffi::c_int;
    static mut key_map_east: ::core::ffi::c_int;
    static mut key_map_west: ::core::ffi::c_int;
    static mut key_map_zoomin: ::core::ffi::c_int;
    static mut key_map_zoomout: ::core::ffi::c_int;
    static mut key_map_toggle: ::core::ffi::c_int;
    static mut key_map_maxzoom: ::core::ffi::c_int;
    static mut key_map_follow: ::core::ffi::c_int;
    static mut key_map_grid: ::core::ffi::c_int;
    static mut key_map_mark: ::core::ffi::c_int;
    static mut key_map_clearmark: ::core::ffi::c_int;
    fn M_snprintf(
        buf: *mut ::core::ffi::c_char,
        buf_len: size_t,
        s: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn V_DrawPatch(x: ::core::ffi::c_int, y: ::core::ffi::c_int, patch: *mut patch_t);
    fn V_MarkRect(
        x: ::core::ffi::c_int,
        y: ::core::ffi::c_int,
        width: ::core::ffi::c_int,
        height: ::core::ffi::c_int,
    );
    static mut gameepisode: ::core::ffi::c_int;
    static mut gamemap: ::core::ffi::c_int;
    static mut netgame: boolean;
    static mut deathmatch: ::core::ffi::c_int;
    static mut viewactive: boolean;
    static mut consoleplayer: ::core::ffi::c_int;
    static mut singledemo: boolean;
    static mut players: [player_t; 4];
    static mut playeringame: [boolean; 4];
}
pub const AM_MSGENTERED: ::core::ffi::c_int =
    AM_MSGHEADER | ('e' as i32) << 8 as ::core::ffi::c_int;
pub const AM_MSGEXITED: ::core::ffi::c_int = AM_MSGHEADER | ('x' as i32) << 8 as ::core::ffi::c_int;
#[no_mangle]
pub static mut player_arrow: [mline_t; 7] = [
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
];
#[no_mangle]
pub static mut cheat_player_arrow: [mline_t; 16] = [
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
];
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
static mut cheating: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut grid: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut leveljuststarted: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub static mut automapactive: boolean = false_0 as boolean;
static mut finit_width: ::core::ffi::c_int = SCREENWIDTH;
static mut finit_height: ::core::ffi::c_int = SCREENHEIGHT - 32 as ::core::ffi::c_int;
static mut f_x: ::core::ffi::c_int = 0;
static mut f_y: ::core::ffi::c_int = 0;
static mut f_w: ::core::ffi::c_int = 0;
static mut f_h: ::core::ffi::c_int = 0;
static mut lightlev: ::core::ffi::c_int = 0;
static mut fb: *mut byte = ::core::ptr::null::<byte>() as *mut byte;
static mut amclock: ::core::ffi::c_int = 0;
static mut m_paninc: mpoint_t = mpoint_t { x: 0, y: 0 };
static mut mtof_zoommul: fixed_t = 0;
static mut ftom_zoommul: fixed_t = 0;
static mut m_y: fixed_t = 0;
static mut m_x: fixed_t = 0;
static mut m_y2: fixed_t = 0;
static mut m_x2: fixed_t = 0;
static mut m_w: fixed_t = 0;
static mut m_h: fixed_t = 0;
static mut min_x: fixed_t = 0;
static mut min_y: fixed_t = 0;
static mut max_x: fixed_t = 0;
static mut max_y: fixed_t = 0;
static mut max_w: fixed_t = 0;
static mut max_h: fixed_t = 0;
static mut min_w: fixed_t = 0;
static mut min_h: fixed_t = 0;
static mut min_scale_mtof: fixed_t = 0;
static mut max_scale_mtof: fixed_t = 0;
static mut old_m_h: fixed_t = 0;
static mut old_m_w: fixed_t = 0;
static mut old_m_y: fixed_t = 0;
static mut old_m_x: fixed_t = 0;
static mut f_oldloc: mpoint_t = mpoint_t { x: 0, y: 0 };
static mut scale_mtof: fixed_t = INITSCALEMTOF as fixed_t;
static mut scale_ftom: fixed_t = 0;
static mut plr: *mut player_t = ::core::ptr::null::<player_t>() as *mut player_t;
static mut marknums: [*mut patch_t; 10] = [::core::ptr::null::<patch_t>() as *mut patch_t; 10];
static mut markpoints: [mpoint_t; 10] = [mpoint_t { x: 0, y: 0 }; 10];
static mut markpointnum: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut followplayer: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub static mut cheat_amap: cheatseq_t = cheatseq_t {
    sequence: [0; 25],
    sequence_len: 0,
    parameter_chars: 0,
    chars_read: 0,
    param_chars_read: 0,
    parameter_buf: [0; 5],
};
static mut stopped: boolean = true_0 as boolean;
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
    m_x += m_w as ::core::ffi::c_int / 2 as ::core::ffi::c_int;
    m_y += m_h as ::core::ffi::c_int / 2 as ::core::ffi::c_int;
    m_w = FixedMul((f_w as fixed_t) << 16 as ::core::ffi::c_int, scale_ftom);
    m_h = FixedMul((f_h as fixed_t) << 16 as ::core::ffi::c_int, scale_ftom);
    m_x -= m_w as ::core::ffi::c_int / 2 as ::core::ffi::c_int;
    m_y -= m_h as ::core::ffi::c_int / 2 as ::core::ffi::c_int;
    m_x2 = m_x + m_w;
    m_y2 = m_y + m_h;
}
#[no_mangle]
pub unsafe extern "C" fn AM_saveScaleAndLoc() {
    old_m_x = m_x;
    old_m_y = m_y;
    old_m_w = m_w;
    old_m_h = m_h;
}
#[no_mangle]
pub unsafe extern "C" fn AM_restoreScaleAndLoc() {
    m_w = old_m_w;
    m_h = old_m_h;
    if followplayer == 0 {
        m_x = old_m_x;
        m_y = old_m_y;
    } else {
        m_x = ((*(*plr).mo).x as ::core::ffi::c_int
            - m_w as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as fixed_t;
        m_y = ((*(*plr).mo).y as ::core::ffi::c_int
            - m_h as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as fixed_t;
    }
    m_x2 = m_x + m_w;
    m_y2 = m_y + m_h;
    scale_mtof = FixedDiv((f_w as fixed_t) << FRACBITS, m_w);
    scale_ftom = FixedDiv(FRACUNIT, scale_mtof);
}
#[no_mangle]
pub unsafe extern "C" fn AM_addMark() {
    markpoints[markpointnum as usize].x = (m_x as ::core::ffi::c_int
        + m_w as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
        as fixed_t;
    markpoints[markpointnum as usize].y = (m_y as ::core::ffi::c_int
        + m_h as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
        as fixed_t;
    markpointnum = (markpointnum + 1 as ::core::ffi::c_int) % AM_NUMMARKPOINTS;
}
#[no_mangle]
pub unsafe extern "C" fn AM_findMinMaxBoundaries() {
    let mut i: ::core::ffi::c_int = 0;
    let mut a: fixed_t = 0;
    let mut b: fixed_t = 0;
    min_y = INT_MAX as fixed_t;
    min_x = min_y;
    max_y = -INT_MAX as fixed_t;
    max_x = max_y;
    i = 0 as ::core::ffi::c_int;
    while i < numvertexes {
        if (*vertexes.offset(i as isize)).x < min_x {
            min_x = (*vertexes.offset(i as isize)).x;
        } else if (*vertexes.offset(i as isize)).x > max_x {
            max_x = (*vertexes.offset(i as isize)).x;
        }
        if (*vertexes.offset(i as isize)).y < min_y {
            min_y = (*vertexes.offset(i as isize)).y;
        } else if (*vertexes.offset(i as isize)).y > max_y {
            max_y = (*vertexes.offset(i as isize)).y;
        }
        i += 1;
    }
    max_w = max_x - min_x;
    max_h = max_y - min_y;
    min_w = (2 as ::core::ffi::c_int * 16 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    min_h = (2 as ::core::ffi::c_int * 16 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    a = FixedDiv((f_w as fixed_t) << FRACBITS, max_w);
    b = FixedDiv((f_h as fixed_t) << FRACBITS, max_h);
    min_scale_mtof = if a < b { a } else { b };
    max_scale_mtof = FixedDiv(
        (f_h as fixed_t) << FRACBITS,
        2 as fixed_t * 16 as fixed_t * FRACUNIT,
    );
}
#[no_mangle]
pub unsafe extern "C" fn AM_changeWindowLoc() {
    if m_paninc.x != 0 || m_paninc.y != 0 {
        followplayer = 0 as ::core::ffi::c_int;
        f_oldloc.x = INT_MAX as fixed_t;
    }
    m_x += m_paninc.x;
    m_y += m_paninc.y;
    if m_x as ::core::ffi::c_int + m_w as ::core::ffi::c_int / 2 as ::core::ffi::c_int > max_x {
        m_x = (max_x as ::core::ffi::c_int - m_w as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
            as fixed_t;
    } else if (m_x as ::core::ffi::c_int + m_w as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
        < min_x
    {
        m_x = (min_x as ::core::ffi::c_int - m_w as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
            as fixed_t;
    }
    if m_y as ::core::ffi::c_int + m_h as ::core::ffi::c_int / 2 as ::core::ffi::c_int > max_y {
        m_y = (max_y as ::core::ffi::c_int - m_h as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
            as fixed_t;
    } else if (m_y as ::core::ffi::c_int + m_h as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
        < min_y
    {
        m_y = (min_y as ::core::ffi::c_int - m_h as ::core::ffi::c_int / 2 as ::core::ffi::c_int)
            as fixed_t;
    }
    m_x2 = m_x + m_w;
    m_y2 = m_y + m_h;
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
    automapactive = true_0 as boolean;
    fb = I_VideoBuffer;
    f_oldloc.x = INT_MAX as fixed_t;
    amclock = 0 as ::core::ffi::c_int;
    lightlev = 0 as ::core::ffi::c_int;
    m_paninc.y = 0 as ::core::ffi::c_int as fixed_t;
    m_paninc.x = m_paninc.y;
    ftom_zoommul = FRACUNIT as fixed_t;
    mtof_zoommul = FRACUNIT as fixed_t;
    m_w = FixedMul((f_w as fixed_t) << 16 as ::core::ffi::c_int, scale_ftom);
    m_h = FixedMul((f_h as fixed_t) << 16 as ::core::ffi::c_int, scale_ftom);
    if playeringame[consoleplayer as usize] != 0 {
        plr = (&raw mut players as *mut player_t).offset(consoleplayer as isize) as *mut player_t;
    } else {
        plr = (&raw mut players as *mut player_t).offset(0 as ::core::ffi::c_int as isize)
            as *mut player_t;
        pnum = 0 as ::core::ffi::c_int;
        while pnum < MAXPLAYERS {
            if playeringame[pnum as usize] != 0 {
                plr = (&raw mut players as *mut player_t).offset(pnum as isize) as *mut player_t;
                break;
            } else {
                pnum += 1;
            }
        }
    }
    m_x = ((*(*plr).mo).x as ::core::ffi::c_int
        - m_w as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as fixed_t;
    m_y = ((*(*plr).mo).y as ::core::ffi::c_int
        - m_h as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as fixed_t;
    AM_changeWindowLoc();
    old_m_x = m_x;
    old_m_y = m_y;
    old_m_w = m_w;
    old_m_h = m_h;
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
        marknums[i as usize] = W_CacheLumpName(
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
        W_ReleaseLumpName(&raw mut namebuf as *mut ::core::ffi::c_char);
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn AM_clearMarks() {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < AM_NUMMARKPOINTS {
        markpoints[i as usize].x = -(1 as ::core::ffi::c_int) as fixed_t;
        i += 1;
    }
    markpointnum = 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn AM_LevelInit() {
    leveljuststarted = 0 as ::core::ffi::c_int;
    f_y = 0 as ::core::ffi::c_int;
    f_x = f_y;
    f_w = finit_width;
    f_h = finit_height;
    AM_clearMarks();
    AM_findMinMaxBoundaries();
    scale_mtof = FixedDiv(
        min_scale_mtof,
        (0.7f64 * FRACUNIT as ::core::ffi::c_double) as fixed_t,
    );
    if scale_mtof > max_scale_mtof {
        scale_mtof = min_scale_mtof;
    }
    scale_ftom = FixedDiv(FRACUNIT, scale_mtof);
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
    automapactive = false_0 as boolean;
    ST_Responder(&raw mut st_notify);
    stopped = true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn AM_Start() {
    static mut lastlevel: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    static mut lastepisode: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    if stopped == 0 {
        AM_Stop();
    }
    stopped = false_0 as boolean;
    if lastlevel != gamemap || lastepisode != gameepisode {
        AM_LevelInit();
        lastlevel = gamemap;
        lastepisode = gameepisode;
    }
    AM_initVariables();
    AM_loadPics();
}
#[no_mangle]
pub unsafe extern "C" fn AM_minOutWindowScale() {
    scale_mtof = min_scale_mtof;
    scale_ftom = FixedDiv(FRACUNIT, scale_mtof);
    AM_activateNewScale();
}
#[no_mangle]
pub unsafe extern "C" fn AM_maxOutWindowScale() {
    scale_mtof = max_scale_mtof;
    scale_ftom = FixedDiv(FRACUNIT, scale_mtof);
    AM_activateNewScale();
}
#[no_mangle]
pub unsafe extern "C" fn AM_Responder(mut ev: *mut event_t) -> boolean {
    let mut rc: ::core::ffi::c_int = 0;
    static mut bigstate: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    static mut buffer: [::core::ffi::c_char; 20] = [0; 20];
    let mut key: ::core::ffi::c_int = 0;
    rc = false_0;
    if automapactive == 0 {
        if (*ev).type_0 as ::core::ffi::c_uint
            == ev_keydown as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*ev).data1 == key_map_toggle
        {
            AM_Start();
            viewactive = false_0 as boolean;
            rc = true_0;
        }
    } else if (*ev).type_0 as ::core::ffi::c_uint
        == ev_keydown as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        rc = true_0;
        key = (*ev).data1;
        if key == key_map_east {
            if followplayer == 0 {
                m_paninc.x = FixedMul((4 as fixed_t) << 16 as ::core::ffi::c_int, scale_ftom);
            } else {
                rc = false_0;
            }
        } else if key == key_map_west {
            if followplayer == 0 {
                m_paninc.x = -FixedMul((4 as fixed_t) << 16 as ::core::ffi::c_int, scale_ftom);
            } else {
                rc = false_0;
            }
        } else if key == key_map_north {
            if followplayer == 0 {
                m_paninc.y = FixedMul((4 as fixed_t) << 16 as ::core::ffi::c_int, scale_ftom);
            } else {
                rc = false_0;
            }
        } else if key == key_map_south {
            if followplayer == 0 {
                m_paninc.y = -FixedMul((4 as fixed_t) << 16 as ::core::ffi::c_int, scale_ftom);
            } else {
                rc = false_0;
            }
        } else if key == key_map_zoomout {
            mtof_zoommul = M_ZOOMOUT as fixed_t;
            ftom_zoommul = M_ZOOMIN as fixed_t;
        } else if key == key_map_zoomin {
            mtof_zoommul = M_ZOOMIN as fixed_t;
            ftom_zoommul = M_ZOOMOUT as fixed_t;
        } else if key == key_map_toggle {
            bigstate = 0 as ::core::ffi::c_int;
            viewactive = true_0 as boolean;
            AM_Stop();
        } else if key == key_map_maxzoom {
            bigstate = (bigstate == 0) as ::core::ffi::c_int;
            if bigstate != 0 {
                AM_saveScaleAndLoc();
                AM_minOutWindowScale();
            } else {
                AM_restoreScaleAndLoc();
            }
        } else if key == key_map_follow {
            followplayer = (followplayer == 0) as ::core::ffi::c_int;
            f_oldloc.x = INT_MAX as fixed_t;
            if followplayer != 0 {
                (*plr).message = b"Follow Mode ON\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            } else {
                (*plr).message = b"Follow Mode OFF\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
        } else if key == key_map_grid {
            grid = (grid == 0) as ::core::ffi::c_int;
            if grid != 0 {
                (*plr).message = b"Grid ON\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            } else {
                (*plr).message = b"Grid OFF\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char;
            }
        } else if key == key_map_mark {
            M_snprintf(
                &raw mut buffer as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as size_t,
                b"%s %d\0" as *const u8 as *const ::core::ffi::c_char,
                b"Marked Spot\0" as *const u8 as *const ::core::ffi::c_char,
                markpointnum,
            );
            (*plr).message = &raw mut buffer as *mut ::core::ffi::c_char;
            AM_addMark();
        } else if key == key_map_clearmark {
            AM_clearMarks();
            (*plr).message = b"All Marks Cleared\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        } else {
            rc = false_0;
        }
        if deathmatch == 0
            && cht_CheckCheat(&raw mut cheat_amap, (*ev).data2 as ::core::ffi::c_char) != 0
        {
            rc = false_0;
            cheating = (cheating + 1 as ::core::ffi::c_int) % 3 as ::core::ffi::c_int;
        }
    } else if (*ev).type_0 as ::core::ffi::c_uint
        == ev_keyup as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        rc = false_0;
        key = (*ev).data1;
        if key == key_map_east {
            if followplayer == 0 {
                m_paninc.x = 0 as ::core::ffi::c_int as fixed_t;
            }
        } else if key == key_map_west {
            if followplayer == 0 {
                m_paninc.x = 0 as ::core::ffi::c_int as fixed_t;
            }
        } else if key == key_map_north {
            if followplayer == 0 {
                m_paninc.y = 0 as ::core::ffi::c_int as fixed_t;
            }
        } else if key == key_map_south {
            if followplayer == 0 {
                m_paninc.y = 0 as ::core::ffi::c_int as fixed_t;
            }
        } else if key == key_map_zoomout || key == key_map_zoomin {
            mtof_zoommul = FRACUNIT as fixed_t;
            ftom_zoommul = FRACUNIT as fixed_t;
        }
    }
    return rc as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn AM_changeWindowScale() {
    scale_mtof = FixedMul(scale_mtof, mtof_zoommul);
    scale_ftom = FixedDiv(FRACUNIT, scale_mtof);
    if scale_mtof < min_scale_mtof {
        AM_minOutWindowScale();
    } else if scale_mtof > max_scale_mtof {
        AM_maxOutWindowScale();
    } else {
        AM_activateNewScale();
    };
}
#[no_mangle]
pub unsafe extern "C" fn AM_doFollowPlayer() {
    if f_oldloc.x != (*(*plr).mo).x || f_oldloc.y != (*(*plr).mo).y {
        m_x = (FixedMul(
            (FixedMul((*(*plr).mo).x, scale_mtof) >> 16 as ::core::ffi::c_int)
                << 16 as ::core::ffi::c_int,
            scale_ftom,
        ) as ::core::ffi::c_int
            - m_w as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as fixed_t;
        m_y = (FixedMul(
            (FixedMul((*(*plr).mo).y, scale_mtof) >> 16 as ::core::ffi::c_int)
                << 16 as ::core::ffi::c_int,
            scale_ftom,
        ) as ::core::ffi::c_int
            - m_h as ::core::ffi::c_int / 2 as ::core::ffi::c_int) as fixed_t;
        m_x2 = m_x + m_w;
        m_y2 = m_y + m_h;
        f_oldloc.x = (*(*plr).mo).x;
        f_oldloc.y = (*(*plr).mo).y;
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
    if amclock > nexttic {
        let fresh1 = litelevelscnt;
        litelevelscnt = litelevelscnt + 1;
        lightlev = litelevels[fresh1 as usize];
        if litelevelscnt as usize
            == (::core::mem::size_of::<[::core::ffi::c_int; 8]>() as usize)
                .wrapping_div(::core::mem::size_of::<::core::ffi::c_int>() as usize)
        {
            litelevelscnt = 0 as ::core::ffi::c_int;
        }
        nexttic = amclock + 6 as ::core::ffi::c_int - amclock % 6 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn AM_Ticker() {
    if automapactive == 0 {
        return;
    }
    amclock += 1;
    if followplayer != 0 {
        AM_doFollowPlayer();
    }
    if ftom_zoommul != FRACUNIT {
        AM_changeWindowScale();
    }
    if m_paninc.x != 0 || m_paninc.y != 0 {
        AM_changeWindowLoc();
    }
}
#[no_mangle]
pub unsafe extern "C" fn AM_clearFB(mut color: ::core::ffi::c_int) {
    memset(fb as *mut ::core::ffi::c_void, color, (f_w * f_h) as size_t);
}
#[no_mangle]
pub unsafe extern "C" fn AM_clipMline(mut ml: *mut mline_t, mut fl: *mut fline_t) -> boolean {
    let mut outcode1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut outcode2: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut outside: ::core::ffi::c_int = 0;
    let mut tmp: fpoint_t = fpoint_t { x: 0, y: 0 };
    let mut dx: ::core::ffi::c_int = 0;
    let mut dy: ::core::ffi::c_int = 0;
    if (*ml).a.y > m_y2 {
        outcode1 = TOP as ::core::ffi::c_int;
    } else if (*ml).a.y < m_y {
        outcode1 = BOTTOM as ::core::ffi::c_int;
    }
    if (*ml).b.y > m_y2 {
        outcode2 = TOP as ::core::ffi::c_int;
    } else if (*ml).b.y < m_y {
        outcode2 = BOTTOM as ::core::ffi::c_int;
    }
    if outcode1 & outcode2 != 0 {
        return false_0 as boolean;
    }
    if (*ml).a.x < m_x {
        outcode1 |= LEFT as ::core::ffi::c_int;
    } else if (*ml).a.x > m_x2 {
        outcode1 |= RIGHT as ::core::ffi::c_int;
    }
    if (*ml).b.x < m_x {
        outcode2 |= LEFT as ::core::ffi::c_int;
    } else if (*ml).b.x > m_x2 {
        outcode2 |= RIGHT as ::core::ffi::c_int;
    }
    if outcode1 & outcode2 != 0 {
        return false_0 as boolean;
    }
    (*fl).a.x = (f_x as fixed_t
        + (FixedMul((*ml).a.x - m_x, scale_mtof) >> 16 as ::core::ffi::c_int))
        as ::core::ffi::c_int;
    (*fl).a.y = (f_y as fixed_t
        + (f_h as fixed_t - (FixedMul((*ml).a.y - m_y, scale_mtof) >> 16 as ::core::ffi::c_int)))
        as ::core::ffi::c_int;
    (*fl).b.x = (f_x as fixed_t
        + (FixedMul((*ml).b.x - m_x, scale_mtof) >> 16 as ::core::ffi::c_int))
        as ::core::ffi::c_int;
    (*fl).b.y = (f_y as fixed_t
        + (f_h as fixed_t - (FixedMul((*ml).b.y - m_y, scale_mtof) >> 16 as ::core::ffi::c_int)))
        as ::core::ffi::c_int;
    outcode1 = 0 as ::core::ffi::c_int;
    if (*fl).a.y < 0 as ::core::ffi::c_int {
        outcode1 |= TOP as ::core::ffi::c_int;
    } else if (*fl).a.y >= f_h {
        outcode1 |= BOTTOM as ::core::ffi::c_int;
    }
    if (*fl).a.x < 0 as ::core::ffi::c_int {
        outcode1 |= LEFT as ::core::ffi::c_int;
    } else if (*fl).a.x >= f_w {
        outcode1 |= RIGHT as ::core::ffi::c_int;
    }
    outcode2 = 0 as ::core::ffi::c_int;
    if (*fl).b.y < 0 as ::core::ffi::c_int {
        outcode2 |= TOP as ::core::ffi::c_int;
    } else if (*fl).b.y >= f_h {
        outcode2 |= BOTTOM as ::core::ffi::c_int;
    }
    if (*fl).b.x < 0 as ::core::ffi::c_int {
        outcode2 |= LEFT as ::core::ffi::c_int;
    } else if (*fl).b.x >= f_w {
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
            tmp.x = (*fl).a.x + dx * ((*fl).a.y - f_h) / dy;
            tmp.y = f_h - 1 as ::core::ffi::c_int;
        } else if outside & RIGHT as ::core::ffi::c_int != 0 {
            dy = (*fl).b.y - (*fl).a.y;
            dx = (*fl).b.x - (*fl).a.x;
            tmp.y = (*fl).a.y + dy * (f_w - 1 as ::core::ffi::c_int - (*fl).a.x) / dx;
            tmp.x = f_w - 1 as ::core::ffi::c_int;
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
            } else if (*fl).a.y >= f_h {
                outcode1 |= BOTTOM as ::core::ffi::c_int;
            }
            if (*fl).a.x < 0 as ::core::ffi::c_int {
                outcode1 |= LEFT as ::core::ffi::c_int;
            } else if (*fl).a.x >= f_w {
                outcode1 |= RIGHT as ::core::ffi::c_int;
            }
        } else {
            (*fl).b = tmp;
            outcode2 = 0 as ::core::ffi::c_int;
            if (*fl).b.y < 0 as ::core::ffi::c_int {
                outcode2 |= TOP as ::core::ffi::c_int;
            } else if (*fl).b.y >= f_h {
                outcode2 |= BOTTOM as ::core::ffi::c_int;
            }
            if (*fl).b.x < 0 as ::core::ffi::c_int {
                outcode2 |= LEFT as ::core::ffi::c_int;
            } else if (*fl).b.x >= f_w {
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
        || (*fl).a.x >= f_w
        || (*fl).a.y < 0 as ::core::ffi::c_int
        || (*fl).a.y >= f_h
        || (*fl).b.x < 0 as ::core::ffi::c_int
        || (*fl).b.x >= f_w
        || (*fl).b.y < 0 as ::core::ffi::c_int
        || (*fl).b.y >= f_h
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
            *fb.offset((y * f_w + x) as isize) = color as byte;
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
            *fb.offset((y * f_w + x) as isize) = color as byte;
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
    start = m_x;
    if (start as ::core::ffi::c_int - bmaporgx as ::core::ffi::c_int) % (MAPBLOCKUNITS << FRACBITS)
        != 0
    {
        start += (MAPBLOCKUNITS << FRACBITS)
            - (start as ::core::ffi::c_int - bmaporgx as ::core::ffi::c_int)
                % (MAPBLOCKUNITS << FRACBITS);
    }
    end = m_x + m_w;
    ml.a.y = m_y;
    ml.b.y = m_y + m_h;
    x = start;
    while x < end {
        ml.a.x = x;
        ml.b.x = x;
        AM_drawMline(&raw mut ml, color);
        x += MAPBLOCKUNITS << FRACBITS;
    }
    start = m_y;
    if (start as ::core::ffi::c_int - bmaporgy as ::core::ffi::c_int) % (MAPBLOCKUNITS << FRACBITS)
        != 0
    {
        start += (MAPBLOCKUNITS << FRACBITS)
            - (start as ::core::ffi::c_int - bmaporgy as ::core::ffi::c_int)
                % (MAPBLOCKUNITS << FRACBITS);
    }
    end = m_y + m_h;
    ml.a.x = m_x;
    ml.b.x = m_x + m_w;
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
    while i < numlines {
        l.a.x = (*(*lines.offset(i as isize)).v1).x;
        l.a.y = (*(*lines.offset(i as isize)).v1).y;
        l.b.x = (*(*lines.offset(i as isize)).v2).x;
        l.b.y = (*(*lines.offset(i as isize)).v2).y;
        if cheating != 0 || (*lines.offset(i as isize)).flags as ::core::ffi::c_int & ML_MAPPED != 0
        {
            if !((*lines.offset(i as isize)).flags as ::core::ffi::c_int & LINE_NEVERSEE != 0
                && cheating == 0)
            {
                if (*lines.offset(i as isize)).backsector.is_null() {
                    AM_drawMline(&raw mut l, WALLCOLORS + lightlev);
                } else if (*lines.offset(i as isize)).special as ::core::ffi::c_int
                    == 39 as ::core::ffi::c_int
                {
                    AM_drawMline(&raw mut l, WALLCOLORS + WALLRANGE / 2 as ::core::ffi::c_int);
                } else if (*lines.offset(i as isize)).flags as ::core::ffi::c_int & ML_SECRET != 0 {
                    if cheating != 0 {
                        AM_drawMline(&raw mut l, SECRETWALLCOLORS + lightlev);
                    } else {
                        AM_drawMline(&raw mut l, WALLCOLORS + lightlev);
                    }
                } else if (*(*lines.offset(i as isize)).backsector).floorheight
                    != (*(*lines.offset(i as isize)).frontsector).floorheight
                {
                    AM_drawMline(&raw mut l, FDWALLCOLORS + lightlev);
                } else if (*(*lines.offset(i as isize)).backsector).ceilingheight
                    != (*(*lines.offset(i as isize)).frontsector).ceilingheight
                {
                    AM_drawMline(&raw mut l, CDWALLCOLORS + lightlev);
                } else if cheating != 0 {
                    AM_drawMline(&raw mut l, TSWALLCOLORS + lightlev);
                }
            }
        } else if (*plr).powers[pw_allmap as ::core::ffi::c_int as usize] != 0 {
            if (*lines.offset(i as isize)).flags as ::core::ffi::c_int & LINE_NEVERSEE == 0 {
                AM_drawMline(&raw mut l, GRAYS + 3 as ::core::ffi::c_int);
            }
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn AM_rotate(mut x: *mut fixed_t, mut y: *mut fixed_t, mut a: angle_t) {
    let mut tmpx: fixed_t = 0;
    tmpx = FixedMul(*x, *finecosine.offset((a >> ANGLETOFINESHIFT) as isize))
        - FixedMul(*y, finesine[(a >> ANGLETOFINESHIFT) as usize]);
    *y = FixedMul(*x, finesine[(a >> ANGLETOFINESHIFT) as usize])
        + FixedMul(*y, *finecosine.offset((a >> ANGLETOFINESHIFT) as isize));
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
    if netgame == 0 {
        if cheating != 0 {
            AM_drawLineCharacter(
                &raw mut cheat_player_arrow as *mut mline_t,
                (::core::mem::size_of::<[mline_t; 16]>() as usize)
                    .wrapping_div(::core::mem::size_of::<mline_t>() as usize)
                    as ::core::ffi::c_int,
                0 as fixed_t,
                (*(*plr).mo).angle,
                WHITE,
                (*(*plr).mo).x,
                (*(*plr).mo).y,
            );
        } else {
            AM_drawLineCharacter(
                &raw mut player_arrow as *mut mline_t,
                (::core::mem::size_of::<[mline_t; 7]>() as usize)
                    .wrapping_div(::core::mem::size_of::<mline_t>() as usize)
                    as ::core::ffi::c_int,
                0 as fixed_t,
                (*(*plr).mo).angle,
                WHITE,
                (*(*plr).mo).x,
                (*(*plr).mo).y,
            );
        }
        return;
    }
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        their_color += 1;
        p = (&raw mut players as *mut player_t).offset(i as isize) as *mut player_t;
        if !(deathmatch != 0 && singledemo == 0 && p != plr) {
            if !(playeringame[i as usize] == 0) {
                if (*p).powers[pw_invisibility as ::core::ffi::c_int as usize] != 0 {
                    color = 246 as ::core::ffi::c_int;
                } else {
                    color = their_colors[their_color as usize];
                }
                AM_drawLineCharacter(
                    &raw mut player_arrow as *mut mline_t,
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
    while i < numsectors {
        t = (*sectors.offset(i as isize)).thinglist;
        while !t.is_null() {
            AM_drawLineCharacter(
                &raw mut thintriangle_guy as *mut mline_t,
                (::core::mem::size_of::<[mline_t; 3]>() as usize)
                    .wrapping_div(::core::mem::size_of::<mline_t>() as usize)
                    as ::core::ffi::c_int,
                (16 as fixed_t) << FRACBITS,
                (*t).angle,
                colors + lightlev,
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
        if markpoints[i as usize].x != -(1 as ::core::ffi::c_int) {
            w = 5 as ::core::ffi::c_int;
            h = 6 as ::core::ffi::c_int;
            fx = (f_x as fixed_t
                + (FixedMul(markpoints[i as usize].x - m_x, scale_mtof)
                    >> 16 as ::core::ffi::c_int)) as ::core::ffi::c_int;
            fy = (f_y as fixed_t
                + (f_h as fixed_t
                    - (FixedMul(markpoints[i as usize].y - m_y, scale_mtof)
                        >> 16 as ::core::ffi::c_int))) as ::core::ffi::c_int;
            if fx >= f_x && fx <= f_w - w && fy >= f_y && fy <= f_h - h {
                V_DrawPatch(fx, fy, marknums[i as usize]);
            }
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn AM_drawCrosshair(mut color: ::core::ffi::c_int) {
    *fb.offset((f_w * (f_h + 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int) as isize) =
        color as byte;
}
#[no_mangle]
pub unsafe extern "C" fn AM_Drawer() {
    if automapactive == 0 {
        return;
    }
    AM_clearFB(BACKGROUND);
    if grid != 0 {
        AM_drawGrid(GRIDCOLORS);
    }
    AM_drawWalls();
    AM_drawPlayers();
    if cheating == 2 as ::core::ffi::c_int {
        AM_drawThings(THINGCOLORS, THINGRANGE);
    }
    AM_drawCrosshair(XHAIRCOLORS);
    AM_drawMarks();
    V_MarkRect(f_x, f_y, f_w, f_h);
}
unsafe extern "C" fn run_static_initializers() {
    cheat_amap = cheatseq_t {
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
