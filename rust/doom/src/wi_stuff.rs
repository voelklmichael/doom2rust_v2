use crate::src::g_game::{G_WorldDone};
use crate::src::m_misc::{M_StringCopy};
use crate::src::m_random::{M_Random};
use crate::src::s_sound::{S_ChangeMusic, S_StartSound};
use crate::src::v_video::{V_DrawPatch};
use crate::src::w_wad::{W_CacheLumpName, W_CheckNumForName, W_ReleaseLumpName};
use crate::src::z_zone::{Z_Malloc};
use crate::types::{
    ANIM_ALWAYS,
    ANIM_LEVEL,
    ANIM_RANDOM,
    BT_ATTACK,
    BT_USE,
    DM_KILLERSX,
    DM_KILLERSY,
    DM_MATRIXX,
    DM_MATRIXY,
    DM_SPACINGX,
    DM_TOTALSX,
    DM_VICTIMSX,
    DM_VICTIMSY,
    GameMode_t,
    MAXPLAYERS,
    NG_SPACINGX,
    NG_STATSY,
    NULL,
    NUMMAPS,
    NoState,
    PU_STATIC,
    SCREENHEIGHT,
    SCREENWIDTH,
    SHOWNEXTLOCDELAY,
    SP_STATSX,
    SP_STATSY,
    SP_TIMEX,
    SP_TIMEY,
    ShowNextLoc,
    StatCount,
    TICRATE,
    WI_SPACINGY,
    WI_TITLEY,
    animenum_t,
    boolean,
    commercial,
    event_t,
    false_0,
    load_callback_t,
    mus_dm2int,
    mus_inter,
    patch_t,
    player_t,
    point_t,
    retail,
    sfx_barexp,
    sfx_pistol,
    sfx_pldeth,
    sfx_sgcock,
    sfx_slop,
    size_t,
    stateenum_t,
    true_0,
    wbplayerstruct_t,
    wbstartstruct_t,
};
use crate::src::game::GAME;
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct anim_t {
    pub type_0: animenum_t,
    pub period: ::core::ffi::c_int,
    pub nanims: ::core::ffi::c_int,
    pub loc: point_t,
    pub data1: ::core::ffi::c_int,
    pub data2: ::core::ffi::c_int,
    pub p: [*mut patch_t; 3],
    pub nexttic: ::core::ffi::c_int,
    pub lastdrawn: ::core::ffi::c_int,
    pub ctr: ::core::ffi::c_int,
    pub state: ::core::ffi::c_int,
}
static mut epsd0animinfo: [anim_t; 10] = [
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 as ::core::ffi::c_int / 3 as ::core::ffi::c_int,
        nanims: 3 as ::core::ffi::c_int,
        loc: point_t {
            x: 224 as ::core::ffi::c_int,
            y: 104 as ::core::ffi::c_int,
        },
        data1: 0 as ::core::ffi::c_int,
        data2: 0 as ::core::ffi::c_int,
        p: [
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 as ::core::ffi::c_int / 3 as ::core::ffi::c_int,
        nanims: 3 as ::core::ffi::c_int,
        loc: point_t {
            x: 184 as ::core::ffi::c_int,
            y: 160 as ::core::ffi::c_int,
        },
        data1: 0 as ::core::ffi::c_int,
        data2: 0 as ::core::ffi::c_int,
        p: [
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 as ::core::ffi::c_int / 3 as ::core::ffi::c_int,
        nanims: 3 as ::core::ffi::c_int,
        loc: point_t {
            x: 112 as ::core::ffi::c_int,
            y: 136 as ::core::ffi::c_int,
        },
        data1: 0 as ::core::ffi::c_int,
        data2: 0 as ::core::ffi::c_int,
        p: [
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 as ::core::ffi::c_int / 3 as ::core::ffi::c_int,
        nanims: 3 as ::core::ffi::c_int,
        loc: point_t {
            x: 72 as ::core::ffi::c_int,
            y: 112 as ::core::ffi::c_int,
        },
        data1: 0 as ::core::ffi::c_int,
        data2: 0 as ::core::ffi::c_int,
        p: [
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 as ::core::ffi::c_int / 3 as ::core::ffi::c_int,
        nanims: 3 as ::core::ffi::c_int,
        loc: point_t {
            x: 88 as ::core::ffi::c_int,
            y: 96 as ::core::ffi::c_int,
        },
        data1: 0 as ::core::ffi::c_int,
        data2: 0 as ::core::ffi::c_int,
        p: [
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 as ::core::ffi::c_int / 3 as ::core::ffi::c_int,
        nanims: 3 as ::core::ffi::c_int,
        loc: point_t {
            x: 64 as ::core::ffi::c_int,
            y: 48 as ::core::ffi::c_int,
        },
        data1: 0 as ::core::ffi::c_int,
        data2: 0 as ::core::ffi::c_int,
        p: [
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 as ::core::ffi::c_int / 3 as ::core::ffi::c_int,
        nanims: 3 as ::core::ffi::c_int,
        loc: point_t {
            x: 192 as ::core::ffi::c_int,
            y: 40 as ::core::ffi::c_int,
        },
        data1: 0 as ::core::ffi::c_int,
        data2: 0 as ::core::ffi::c_int,
        p: [
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 as ::core::ffi::c_int / 3 as ::core::ffi::c_int,
        nanims: 3 as ::core::ffi::c_int,
        loc: point_t {
            x: 136 as ::core::ffi::c_int,
            y: 16 as ::core::ffi::c_int,
        },
        data1: 0 as ::core::ffi::c_int,
        data2: 0 as ::core::ffi::c_int,
        p: [
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 as ::core::ffi::c_int / 3 as ::core::ffi::c_int,
        nanims: 3 as ::core::ffi::c_int,
        loc: point_t {
            x: 80 as ::core::ffi::c_int,
            y: 16 as ::core::ffi::c_int,
        },
        data1: 0 as ::core::ffi::c_int,
        data2: 0 as ::core::ffi::c_int,
        p: [
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 as ::core::ffi::c_int / 3 as ::core::ffi::c_int,
        nanims: 3 as ::core::ffi::c_int,
        loc: point_t {
            x: 64 as ::core::ffi::c_int,
            y: 24 as ::core::ffi::c_int,
        },
        data1: 0 as ::core::ffi::c_int,
        data2: 0 as ::core::ffi::c_int,
        p: [
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
];
static mut epsd1animinfo: [anim_t; 9] = [
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 as ::core::ffi::c_int / 3 as ::core::ffi::c_int,
        nanims: 1 as ::core::ffi::c_int,
        loc: point_t {
            x: 128 as ::core::ffi::c_int,
            y: 136 as ::core::ffi::c_int,
        },
        data1: 1 as ::core::ffi::c_int,
        data2: 0 as ::core::ffi::c_int,
        p: [
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 as ::core::ffi::c_int / 3 as ::core::ffi::c_int,
        nanims: 1 as ::core::ffi::c_int,
        loc: point_t {
            x: 128 as ::core::ffi::c_int,
            y: 136 as ::core::ffi::c_int,
        },
        data1: 2 as ::core::ffi::c_int,
        data2: 0 as ::core::ffi::c_int,
        p: [
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 as ::core::ffi::c_int / 3 as ::core::ffi::c_int,
        nanims: 1 as ::core::ffi::c_int,
        loc: point_t {
            x: 128 as ::core::ffi::c_int,
            y: 136 as ::core::ffi::c_int,
        },
        data1: 3 as ::core::ffi::c_int,
        data2: 0 as ::core::ffi::c_int,
        p: [
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 as ::core::ffi::c_int / 3 as ::core::ffi::c_int,
        nanims: 1 as ::core::ffi::c_int,
        loc: point_t {
            x: 128 as ::core::ffi::c_int,
            y: 136 as ::core::ffi::c_int,
        },
        data1: 4 as ::core::ffi::c_int,
        data2: 0 as ::core::ffi::c_int,
        p: [
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 as ::core::ffi::c_int / 3 as ::core::ffi::c_int,
        nanims: 1 as ::core::ffi::c_int,
        loc: point_t {
            x: 128 as ::core::ffi::c_int,
            y: 136 as ::core::ffi::c_int,
        },
        data1: 5 as ::core::ffi::c_int,
        data2: 0 as ::core::ffi::c_int,
        p: [
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 as ::core::ffi::c_int / 3 as ::core::ffi::c_int,
        nanims: 1 as ::core::ffi::c_int,
        loc: point_t {
            x: 128 as ::core::ffi::c_int,
            y: 136 as ::core::ffi::c_int,
        },
        data1: 6 as ::core::ffi::c_int,
        data2: 0 as ::core::ffi::c_int,
        p: [
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 as ::core::ffi::c_int / 3 as ::core::ffi::c_int,
        nanims: 1 as ::core::ffi::c_int,
        loc: point_t {
            x: 128 as ::core::ffi::c_int,
            y: 136 as ::core::ffi::c_int,
        },
        data1: 7 as ::core::ffi::c_int,
        data2: 0 as ::core::ffi::c_int,
        p: [
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 as ::core::ffi::c_int / 3 as ::core::ffi::c_int,
        nanims: 3 as ::core::ffi::c_int,
        loc: point_t {
            x: 192 as ::core::ffi::c_int,
            y: 144 as ::core::ffi::c_int,
        },
        data1: 8 as ::core::ffi::c_int,
        data2: 0 as ::core::ffi::c_int,
        p: [
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 as ::core::ffi::c_int / 3 as ::core::ffi::c_int,
        nanims: 1 as ::core::ffi::c_int,
        loc: point_t {
            x: 128 as ::core::ffi::c_int,
            y: 136 as ::core::ffi::c_int,
        },
        data1: 8 as ::core::ffi::c_int,
        data2: 0 as ::core::ffi::c_int,
        p: [
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
];
static mut epsd2animinfo: [anim_t; 6] = [
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 as ::core::ffi::c_int / 3 as ::core::ffi::c_int,
        nanims: 3 as ::core::ffi::c_int,
        loc: point_t {
            x: 104 as ::core::ffi::c_int,
            y: 168 as ::core::ffi::c_int,
        },
        data1: 0 as ::core::ffi::c_int,
        data2: 0 as ::core::ffi::c_int,
        p: [
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 as ::core::ffi::c_int / 3 as ::core::ffi::c_int,
        nanims: 3 as ::core::ffi::c_int,
        loc: point_t {
            x: 40 as ::core::ffi::c_int,
            y: 136 as ::core::ffi::c_int,
        },
        data1: 0 as ::core::ffi::c_int,
        data2: 0 as ::core::ffi::c_int,
        p: [
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 as ::core::ffi::c_int / 3 as ::core::ffi::c_int,
        nanims: 3 as ::core::ffi::c_int,
        loc: point_t {
            x: 160 as ::core::ffi::c_int,
            y: 96 as ::core::ffi::c_int,
        },
        data1: 0 as ::core::ffi::c_int,
        data2: 0 as ::core::ffi::c_int,
        p: [
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 as ::core::ffi::c_int / 3 as ::core::ffi::c_int,
        nanims: 3 as ::core::ffi::c_int,
        loc: point_t {
            x: 104 as ::core::ffi::c_int,
            y: 80 as ::core::ffi::c_int,
        },
        data1: 0 as ::core::ffi::c_int,
        data2: 0 as ::core::ffi::c_int,
        p: [
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 as ::core::ffi::c_int / 3 as ::core::ffi::c_int,
        nanims: 3 as ::core::ffi::c_int,
        loc: point_t {
            x: 120 as ::core::ffi::c_int,
            y: 32 as ::core::ffi::c_int,
        },
        data1: 0 as ::core::ffi::c_int,
        data2: 0 as ::core::ffi::c_int,
        p: [
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 as ::core::ffi::c_int / 4 as ::core::ffi::c_int,
        nanims: 3 as ::core::ffi::c_int,
        loc: point_t {
            x: 40 as ::core::ffi::c_int,
            y: 0 as ::core::ffi::c_int,
        },
        data1: 0 as ::core::ffi::c_int,
        data2: 0 as ::core::ffi::c_int,
        p: [
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
            ::core::ptr::null::<patch_t>() as *mut patch_t,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
];
static mut anims: [*mut anim_t; 4] = unsafe {
    [
        &raw const epsd0animinfo as *mut anim_t,
        &raw const epsd1animinfo as *mut anim_t,
        &raw const epsd2animinfo as *mut anim_t,
        ::core::ptr::null::<anim_t>() as *mut anim_t,
    ]
};
static mut state: stateenum_t = StatCount;
static mut p: [*mut patch_t; 4] = [::core::ptr::null::<patch_t>() as *mut patch_t; 4];
#[no_mangle]
pub unsafe extern "C" fn WI_slamBackground() {
    V_DrawPatch(GAME.alias(), 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int, GAME.wi_stuff.background);
}
#[no_mangle]
pub unsafe extern "C" fn WI_Responder(mut ev: *mut event_t) -> boolean {
    return false_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn WI_drawLF() {
    let mut y: ::core::ffi::c_int = WI_TITLEY;
    if GAME.doomstat.gamemode as ::core::ffi::c_uint != commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*GAME.wi_stuff.wbs).last < GAME.wi_stuff.NUMCMAPS
    {
        V_DrawPatch(GAME.alias(), 
            (SCREENWIDTH - (**GAME.wi_stuff.lnames.offset((*GAME.wi_stuff.wbs).last as isize)).width as ::core::ffi::c_int)
                / 2 as ::core::ffi::c_int,
            y,
            *GAME.wi_stuff.lnames.offset((*GAME.wi_stuff.wbs).last as isize),
        );
        y += 5 as ::core::ffi::c_int
            * (**GAME.wi_stuff.lnames.offset((*GAME.wi_stuff.wbs).last as isize)).height as ::core::ffi::c_int
            / 4 as ::core::ffi::c_int;
        V_DrawPatch(GAME.alias(), 
            (SCREENWIDTH - (*GAME.wi_stuff.finished).width as ::core::ffi::c_int) / 2 as ::core::ffi::c_int,
            y,
            GAME.wi_stuff.finished,
        );
    } else if !((*GAME.wi_stuff.wbs).last == GAME.wi_stuff.NUMCMAPS) {
        if (*GAME.wi_stuff.wbs).last > GAME.wi_stuff.NUMCMAPS {
            let mut tmp: patch_t = patch_t {
                width: SCREENWIDTH as ::core::ffi::c_short,
                height: SCREENHEIGHT as ::core::ffi::c_short,
                leftoffset: 1 as ::core::ffi::c_short,
                topoffset: 1 as ::core::ffi::c_short,
                columnofs: [
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                    0 as ::core::ffi::c_int,
                ],
            };
            V_DrawPatch(&mut GAME, 0 as ::core::ffi::c_int, y, &raw mut tmp);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn WI_drawEL() {
    let mut y: ::core::ffi::c_int = WI_TITLEY;
    V_DrawPatch(GAME.alias(), 
        (SCREENWIDTH - (*GAME.wi_stuff.entering).width as ::core::ffi::c_int) / 2 as ::core::ffi::c_int,
        y,
        GAME.wi_stuff.entering,
    );
    y += 5 as ::core::ffi::c_int
        * (**GAME.wi_stuff.lnames.offset((*GAME.wi_stuff.wbs).next as isize)).height as ::core::ffi::c_int
        / 4 as ::core::ffi::c_int;
    V_DrawPatch(GAME.alias(), 
        (SCREENWIDTH - (**GAME.wi_stuff.lnames.offset((*GAME.wi_stuff.wbs).next as isize)).width as ::core::ffi::c_int)
            / 2 as ::core::ffi::c_int,
        y,
        *GAME.wi_stuff.lnames.offset((*GAME.wi_stuff.wbs).next as isize),
    );
}
#[no_mangle]
pub unsafe extern "C" fn WI_drawOnLnode(mut n: ::core::ffi::c_int, mut c: *mut *mut patch_t) {
    let mut i: ::core::ffi::c_int = 0;
    let mut left: ::core::ffi::c_int = 0;
    let mut top: ::core::ffi::c_int = 0;
    let mut right: ::core::ffi::c_int = 0;
    let mut bottom: ::core::ffi::c_int = 0;
    let mut fits: boolean = false_0 as boolean;
    i = 0 as ::core::ffi::c_int;
    loop {
        left = GAME.wi_stuff.lnodes[(*GAME.wi_stuff.wbs).epsd as usize][n as usize].x
            - (**c.offset(i as isize)).leftoffset as ::core::ffi::c_int;
        top = GAME.wi_stuff.lnodes[(*GAME.wi_stuff.wbs).epsd as usize][n as usize].y
            - (**c.offset(i as isize)).topoffset as ::core::ffi::c_int;
        right = left + (**c.offset(i as isize)).width as ::core::ffi::c_int;
        bottom = top + (**c.offset(i as isize)).height as ::core::ffi::c_int;
        if left >= 0 as ::core::ffi::c_int
            && right < SCREENWIDTH
            && top >= 0 as ::core::ffi::c_int
            && bottom < SCREENHEIGHT
        {
            fits = true_0 as boolean;
        } else {
            i += 1;
        }
        if !(fits == 0 && i != 2 as ::core::ffi::c_int && !(*c.offset(i as isize)).is_null()) {
            break;
        }
    }
    if fits != 0 && i < 2 as ::core::ffi::c_int {
        V_DrawPatch(GAME.alias(), 
            GAME.wi_stuff.lnodes[(*GAME.wi_stuff.wbs).epsd as usize][n as usize].x,
            GAME.wi_stuff.lnodes[(*GAME.wi_stuff.wbs).epsd as usize][n as usize].y,
            *c.offset(i as isize),
        );
    } else {
        printf(
            b"Could not place patch on level %d\0" as *const u8 as *const ::core::ffi::c_char,
            n + 1 as ::core::ffi::c_int,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn WI_initAnimatedBack() {
    let mut i: ::core::ffi::c_int = 0;
    let mut a: *mut anim_t = ::core::ptr::null_mut::<anim_t>();
    if GAME.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        return;
    }
    if (*GAME.wi_stuff.wbs).epsd > 2 as ::core::ffi::c_int {
        return;
    }
    i = 0 as ::core::ffi::c_int;
    while i < GAME.wi_stuff.NUMANIMS[(*GAME.wi_stuff.wbs).epsd as usize] {
        a = (*(&raw mut anims as *mut *mut anim_t).offset((*GAME.wi_stuff.wbs).epsd as isize)).offset(i as isize)
            as *mut anim_t;
        (*a).ctr = -(1 as ::core::ffi::c_int);
        if (*a).type_0 as ::core::ffi::c_uint
            == ANIM_ALWAYS as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*a).nexttic = GAME.wi_stuff.bcnt + 1 as ::core::ffi::c_int + M_Random(&mut GAME) % (*a).period;
        } else if (*a).type_0 as ::core::ffi::c_uint
            == ANIM_RANDOM as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*a).nexttic = GAME.wi_stuff.bcnt + 1 as ::core::ffi::c_int + (*a).data2 + M_Random(&mut GAME) % (*a).data1;
        } else if (*a).type_0 as ::core::ffi::c_uint
            == ANIM_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*a).nexttic = GAME.wi_stuff.bcnt + 1 as ::core::ffi::c_int;
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn WI_updateAnimatedBack() {
    let mut i: ::core::ffi::c_int = 0;
    let mut a: *mut anim_t = ::core::ptr::null_mut::<anim_t>();
    if GAME.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        return;
    }
    if (*GAME.wi_stuff.wbs).epsd > 2 as ::core::ffi::c_int {
        return;
    }
    i = 0 as ::core::ffi::c_int;
    while i < GAME.wi_stuff.NUMANIMS[(*GAME.wi_stuff.wbs).epsd as usize] {
        a = (*(&raw mut anims as *mut *mut anim_t).offset((*GAME.wi_stuff.wbs).epsd as isize)).offset(i as isize)
            as *mut anim_t;
        if GAME.wi_stuff.bcnt == (*a).nexttic {
            match (*a).type_0 as ::core::ffi::c_uint {
                0 => {
                    (*a).ctr += 1;
                    if (*a).ctr >= (*a).nanims {
                        (*a).ctr = 0 as ::core::ffi::c_int;
                    }
                    (*a).nexttic = GAME.wi_stuff.bcnt + (*a).period;
                }
                1 => {
                    (*a).ctr += 1;
                    if (*a).ctr == (*a).nanims {
                        (*a).ctr = -(1 as ::core::ffi::c_int);
                        (*a).nexttic = GAME.wi_stuff.bcnt + (*a).data2 + M_Random(&mut GAME) % (*a).data1;
                    } else {
                        (*a).nexttic = GAME.wi_stuff.bcnt + (*a).period;
                    }
                }
                2 => {
                    if !(state as ::core::ffi::c_int == StatCount as ::core::ffi::c_int
                        && i == 7 as ::core::ffi::c_int)
                        && (*GAME.wi_stuff.wbs).next == (*a).data1
                    {
                        (*a).ctr += 1;
                        if (*a).ctr == (*a).nanims {
                            (*a).ctr -= 1;
                        }
                        (*a).nexttic = GAME.wi_stuff.bcnt + (*a).period;
                    }
                }
                _ => {}
            }
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn WI_drawAnimatedBack() {
    let mut i: ::core::ffi::c_int = 0;
    let mut a: *mut anim_t = ::core::ptr::null_mut::<anim_t>();
    if GAME.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        return;
    }
    if (*GAME.wi_stuff.wbs).epsd > 2 as ::core::ffi::c_int {
        return;
    }
    i = 0 as ::core::ffi::c_int;
    while i < GAME.wi_stuff.NUMANIMS[(*GAME.wi_stuff.wbs).epsd as usize] {
        a = (*(&raw mut anims as *mut *mut anim_t).offset((*GAME.wi_stuff.wbs).epsd as isize)).offset(i as isize)
            as *mut anim_t;
        if (*a).ctr >= 0 as ::core::ffi::c_int {
            V_DrawPatch(&mut GAME, (*a).loc.x, (*a).loc.y, (*a).p[(*a).ctr as usize]);
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn WI_drawNum(
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
    mut digits: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut fontwidth: ::core::ffi::c_int =
        (*GAME.wi_stuff.num[0 as ::core::ffi::c_int as usize]).width as ::core::ffi::c_int;
    let mut neg: ::core::ffi::c_int = 0;
    let mut temp: ::core::ffi::c_int = 0;
    if digits < 0 as ::core::ffi::c_int {
        if n == 0 {
            digits = 1 as ::core::ffi::c_int;
        } else {
            digits = 0 as ::core::ffi::c_int;
            temp = n;
            while temp != 0 {
                temp /= 10 as ::core::ffi::c_int;
                digits += 1;
            }
        }
    }
    neg = (n < 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
    if neg != 0 {
        n = -n;
    }
    if n == 1994 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    loop {
        let fresh0 = digits;
        digits = digits - 1;
        if !(fresh0 != 0) {
            break;
        }
        x -= fontwidth;
        V_DrawPatch(GAME.alias(), x, y, GAME.wi_stuff.num[(n % 10 as ::core::ffi::c_int) as usize]);
        n /= 10 as ::core::ffi::c_int;
    }
    if neg != 0 {
        x -= 8 as ::core::ffi::c_int;
        V_DrawPatch(GAME.alias(), x, y, GAME.wi_stuff.wiminus);
    }
    return x;
}
#[no_mangle]
pub unsafe extern "C" fn WI_drawPercent(
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut p_0: ::core::ffi::c_int,
) {
    if p_0 < 0 as ::core::ffi::c_int {
        return;
    }
    V_DrawPatch(GAME.alias(), x, y, GAME.wi_stuff.percent);
    WI_drawNum(x, y, p_0, -(1 as ::core::ffi::c_int));
}
#[no_mangle]
pub unsafe extern "C" fn WI_drawTime(
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut t: ::core::ffi::c_int,
) {
    let mut div: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    if t < 0 as ::core::ffi::c_int {
        return;
    }
    if t <= 61 as ::core::ffi::c_int * 59 as ::core::ffi::c_int {
        div = 1 as ::core::ffi::c_int;
        loop {
            n = t / div % 60 as ::core::ffi::c_int;
            x = WI_drawNum(x, y, n, 2 as ::core::ffi::c_int) - (*GAME.wi_stuff.colon).width as ::core::ffi::c_int;
            div *= 60 as ::core::ffi::c_int;
            if div == 60 as ::core::ffi::c_int || t / div != 0 {
                V_DrawPatch(GAME.alias(), x, y, GAME.wi_stuff.colon);
            }
            if !(t / div != 0) {
                break;
            }
        }
    } else {
        V_DrawPatch(GAME.alias(), x - (*GAME.wi_stuff.sucks).width as ::core::ffi::c_int, y, GAME.wi_stuff.sucks);
    };
}
#[no_mangle]
pub unsafe extern "C" fn WI_End() {
    #[export_name = "WI_unloadData"]
    pub unsafe extern "C" fn WI_unloadData_0() {
        WI_loadUnloadData(Some(
            WI_unloadCallback
                as unsafe extern "C" fn(*mut ::core::ffi::c_char, *mut *mut patch_t) -> (),
        ));
    }
    WI_unloadData_0();
}
#[no_mangle]
pub unsafe extern "C" fn WI_initNoState() {
    state = NoState;
    GAME.wi_stuff.acceleratestage = 0 as ::core::ffi::c_int;
    GAME.wi_stuff.cnt = 10 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn WI_updateNoState() {
    WI_updateAnimatedBack();
    GAME.wi_stuff.cnt -= 1;
    if GAME.wi_stuff.cnt == 0 {
        G_WorldDone(&mut GAME);
    }
}
#[no_mangle]
pub unsafe extern "C" fn WI_initShowNextLoc() {
    state = ShowNextLoc;
    GAME.wi_stuff.acceleratestage = 0 as ::core::ffi::c_int;
    GAME.wi_stuff.cnt = SHOWNEXTLOCDELAY * TICRATE;
    WI_initAnimatedBack();
}
#[no_mangle]
pub unsafe extern "C" fn WI_updateShowNextLoc() {
    WI_updateAnimatedBack();
    GAME.wi_stuff.cnt -= 1;
    if GAME.wi_stuff.cnt == 0 || GAME.wi_stuff.acceleratestage != 0 {
        WI_initNoState();
    } else {
        GAME.wi_stuff.snl_pointeron = ((GAME.wi_stuff.cnt & 31 as ::core::ffi::c_int) < 20 as ::core::ffi::c_int)
            as ::core::ffi::c_int as boolean;
    };
}
#[no_mangle]
pub unsafe extern "C" fn WI_drawShowNextLoc() {
    let mut i: ::core::ffi::c_int = 0;
    let mut last: ::core::ffi::c_int = 0;
    WI_slamBackground();
    WI_drawAnimatedBack();
    if GAME.doomstat.gamemode as ::core::ffi::c_uint != commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        if (*GAME.wi_stuff.wbs).epsd > 2 as ::core::ffi::c_int {
            WI_drawEL();
            return;
        }
        last = if (*GAME.wi_stuff.wbs).last == 8 as ::core::ffi::c_int {
            (*GAME.wi_stuff.wbs).next - 1 as ::core::ffi::c_int
        } else {
            (*GAME.wi_stuff.wbs).last
        };
        i = 0 as ::core::ffi::c_int;
        while i <= last {
            WI_drawOnLnode(i, &raw mut GAME.wi_stuff.splat as *mut *mut patch_t);
            i += 1;
        }
        if (*GAME.wi_stuff.wbs).didsecret != 0 {
            WI_drawOnLnode(8 as ::core::ffi::c_int, &raw mut GAME.wi_stuff.splat as *mut *mut patch_t);
        }
        if GAME.wi_stuff.snl_pointeron != 0 {
            WI_drawOnLnode((*GAME.wi_stuff.wbs).next, &raw mut GAME.wi_stuff.yah as *mut *mut patch_t);
        }
    }
    if GAME.doomstat.gamemode as ::core::ffi::c_uint != commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*GAME.wi_stuff.wbs).next != 30 as ::core::ffi::c_int
    {
        WI_drawEL();
    }
}
#[no_mangle]
pub unsafe extern "C" fn WI_drawNoState() {
    GAME.wi_stuff.snl_pointeron = true_0 as boolean;
    WI_drawShowNextLoc();
}
#[no_mangle]
pub unsafe extern "C" fn WI_fragSum(mut playernum: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut frags_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if GAME.g_game.playeringame[i as usize] != 0 && i != playernum {
            frags_0 += (*GAME.wi_stuff.plrs.offset(playernum as isize)).frags[i as usize];
        }
        i += 1;
    }
    frags_0 -= (*GAME.wi_stuff.plrs.offset(playernum as isize)).frags[playernum as usize];
    return frags_0;
}
#[no_mangle]
pub unsafe extern "C" fn WI_initDeathmatchStats() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    state = StatCount;
    GAME.wi_stuff.acceleratestage = 0 as ::core::ffi::c_int;
    GAME.wi_stuff.dm_state = 1 as ::core::ffi::c_int;
    GAME.wi_stuff.cnt_pause = TICRATE;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if GAME.g_game.playeringame[i as usize] != 0 {
            j = 0 as ::core::ffi::c_int;
            while j < MAXPLAYERS {
                if GAME.g_game.playeringame[j as usize] != 0 {
                    GAME.wi_stuff.dm_frags[i as usize][j as usize] = 0 as ::core::ffi::c_int;
                }
                j += 1;
            }
            GAME.wi_stuff.dm_totals[i as usize] = 0 as ::core::ffi::c_int;
        }
        i += 1;
    }
    WI_initAnimatedBack();
}
#[no_mangle]
pub unsafe extern "C" fn WI_updateDeathmatchStats() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut stillticking: boolean = 0;
    WI_updateAnimatedBack();
    if GAME.wi_stuff.acceleratestage != 0 && GAME.wi_stuff.dm_state != 4 as ::core::ffi::c_int {
        GAME.wi_stuff.acceleratestage = 0 as ::core::ffi::c_int;
        i = 0 as ::core::ffi::c_int;
        while i < MAXPLAYERS {
            if GAME.g_game.playeringame[i as usize] != 0 {
                j = 0 as ::core::ffi::c_int;
                while j < MAXPLAYERS {
                    if GAME.g_game.playeringame[j as usize] != 0 {
                        GAME.wi_stuff.dm_frags[i as usize][j as usize] =
                            (*GAME.wi_stuff.plrs.offset(i as isize)).frags[j as usize];
                    }
                    j += 1;
                }
                GAME.wi_stuff.dm_totals[i as usize] = WI_fragSum(i);
            }
            i += 1;
        }
        S_StartSound(&mut GAME, 
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            sfx_barexp as ::core::ffi::c_int,
        );
        GAME.wi_stuff.dm_state = 4 as ::core::ffi::c_int;
    }
    if GAME.wi_stuff.dm_state == 2 as ::core::ffi::c_int {
        if GAME.wi_stuff.bcnt & 3 as ::core::ffi::c_int == 0 {
            S_StartSound(&mut GAME, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_pistol as ::core::ffi::c_int,
            );
        }
        stillticking = false_0 as boolean;
        i = 0 as ::core::ffi::c_int;
        while i < MAXPLAYERS {
            if GAME.g_game.playeringame[i as usize] != 0 {
                j = 0 as ::core::ffi::c_int;
                while j < MAXPLAYERS {
                    if GAME.g_game.playeringame[j as usize] != 0
                        && GAME.wi_stuff.dm_frags[i as usize][j as usize]
                            != (*GAME.wi_stuff.plrs.offset(i as isize)).frags[j as usize]
                    {
                        if (*GAME.wi_stuff.plrs.offset(i as isize)).frags[j as usize] < 0 as ::core::ffi::c_int {
                            GAME.wi_stuff.dm_frags[i as usize][j as usize] -= 1;
                        } else {
                            GAME.wi_stuff.dm_frags[i as usize][j as usize] += 1;
                        }
                        if GAME.wi_stuff.dm_frags[i as usize][j as usize] > 99 as ::core::ffi::c_int {
                            GAME.wi_stuff.dm_frags[i as usize][j as usize] = 99 as ::core::ffi::c_int;
                        }
                        if GAME.wi_stuff.dm_frags[i as usize][j as usize] < -(99 as ::core::ffi::c_int) {
                            GAME.wi_stuff.dm_frags[i as usize][j as usize] = -(99 as ::core::ffi::c_int);
                        }
                        stillticking = true_0 as boolean;
                    }
                    j += 1;
                }
                GAME.wi_stuff.dm_totals[i as usize] = WI_fragSum(i);
                if GAME.wi_stuff.dm_totals[i as usize] > 99 as ::core::ffi::c_int {
                    GAME.wi_stuff.dm_totals[i as usize] = 99 as ::core::ffi::c_int;
                }
                if GAME.wi_stuff.dm_totals[i as usize] < -(99 as ::core::ffi::c_int) {
                    GAME.wi_stuff.dm_totals[i as usize] = -(99 as ::core::ffi::c_int);
                }
            }
            i += 1;
        }
        if stillticking == 0 {
            S_StartSound(&mut GAME, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_barexp as ::core::ffi::c_int,
            );
            GAME.wi_stuff.dm_state += 1;
        }
    } else if GAME.wi_stuff.dm_state == 4 as ::core::ffi::c_int {
        if GAME.wi_stuff.acceleratestage != 0 {
            S_StartSound(&mut GAME, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_slop as ::core::ffi::c_int,
            );
            if GAME.doomstat.gamemode as ::core::ffi::c_uint
                == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                WI_initNoState();
            } else {
                WI_initShowNextLoc();
            }
        }
    } else if GAME.wi_stuff.dm_state & 1 as ::core::ffi::c_int != 0 {
        GAME.wi_stuff.cnt_pause -= 1;
        if GAME.wi_stuff.cnt_pause == 0 {
            GAME.wi_stuff.dm_state += 1;
            GAME.wi_stuff.cnt_pause = TICRATE;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn WI_drawDeathmatchStats() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut w: ::core::ffi::c_int = 0;
    WI_slamBackground();
    WI_drawAnimatedBack();
    WI_drawLF();
    V_DrawPatch(GAME.alias(), 
        DM_TOTALSX - (*GAME.wi_stuff.total).width as ::core::ffi::c_int / 2 as ::core::ffi::c_int,
        DM_MATRIXY - WI_SPACINGY + 10 as ::core::ffi::c_int,
        GAME.wi_stuff.total,
    );
    V_DrawPatch(GAME.alias(), DM_KILLERSX, DM_KILLERSY, GAME.wi_stuff.killers);
    V_DrawPatch(GAME.alias(), DM_VICTIMSX, DM_VICTIMSY, GAME.wi_stuff.victims);
    x = DM_MATRIXX + DM_SPACINGX;
    y = DM_MATRIXY;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if GAME.g_game.playeringame[i as usize] != 0 {
            V_DrawPatch(&mut GAME, 
                x - (*p[i as usize]).width as ::core::ffi::c_int / 2 as ::core::ffi::c_int,
                DM_MATRIXY - WI_SPACINGY,
                p[i as usize],
            );
            V_DrawPatch(&mut GAME, 
                DM_MATRIXX - (*p[i as usize]).width as ::core::ffi::c_int / 2 as ::core::ffi::c_int,
                y,
                p[i as usize],
            );
            if i == GAME.wi_stuff.me {
                V_DrawPatch(GAME.alias(), 
                    x - (*p[i as usize]).width as ::core::ffi::c_int / 2 as ::core::ffi::c_int,
                    DM_MATRIXY - WI_SPACINGY,
                    GAME.wi_stuff.bstar,
                );
                V_DrawPatch(GAME.alias(), 
                    DM_MATRIXX
                        - (*p[i as usize]).width as ::core::ffi::c_int / 2 as ::core::ffi::c_int,
                    y,
                    GAME.wi_stuff.star,
                );
            }
        }
        x += DM_SPACINGX;
        y += WI_SPACINGY;
        i += 1;
    }
    y = DM_MATRIXY + 10 as ::core::ffi::c_int;
    w = (*GAME.wi_stuff.num[0 as ::core::ffi::c_int as usize]).width as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        x = DM_MATRIXX + DM_SPACINGX;
        if GAME.g_game.playeringame[i as usize] != 0 {
            j = 0 as ::core::ffi::c_int;
            while j < MAXPLAYERS {
                if GAME.g_game.playeringame[j as usize] != 0 {
                    WI_drawNum(
                        x + w,
                        y,
                        GAME.wi_stuff.dm_frags[i as usize][j as usize],
                        2 as ::core::ffi::c_int,
                    );
                }
                x += DM_SPACINGX;
                j += 1;
            }
            WI_drawNum(
                DM_TOTALSX + w,
                y,
                GAME.wi_stuff.dm_totals[i as usize],
                2 as ::core::ffi::c_int,
            );
        }
        y += WI_SPACINGY;
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn WI_initNetgameStats() {
    let mut i: ::core::ffi::c_int = 0;
    state = StatCount;
    GAME.wi_stuff.acceleratestage = 0 as ::core::ffi::c_int;
    GAME.wi_stuff.ng_state = 1 as ::core::ffi::c_int;
    GAME.wi_stuff.cnt_pause = TICRATE;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if !(GAME.g_game.playeringame[i as usize] == 0) {
            GAME.wi_stuff.cnt_frags[i as usize] = 0 as ::core::ffi::c_int;
            GAME.wi_stuff.cnt_secret[i as usize] = GAME.wi_stuff.cnt_frags[i as usize];
            GAME.wi_stuff.cnt_items[i as usize] = GAME.wi_stuff.cnt_secret[i as usize];
            GAME.wi_stuff.cnt_kills[i as usize] = GAME.wi_stuff.cnt_items[i as usize];
            GAME.wi_stuff.dofrags += WI_fragSum(i);
        }
        i += 1;
    }
    GAME.wi_stuff.dofrags = (GAME.wi_stuff.dofrags != 0) as ::core::ffi::c_int;
    WI_initAnimatedBack();
}
#[no_mangle]
pub unsafe extern "C" fn WI_updateNetgameStats() {
    let mut i: ::core::ffi::c_int = 0;
    let mut fsum: ::core::ffi::c_int = 0;
    let mut stillticking: boolean = 0;
    WI_updateAnimatedBack();
    if GAME.wi_stuff.acceleratestage != 0 && GAME.wi_stuff.ng_state != 10 as ::core::ffi::c_int {
        GAME.wi_stuff.acceleratestage = 0 as ::core::ffi::c_int;
        i = 0 as ::core::ffi::c_int;
        while i < MAXPLAYERS {
            if !(GAME.g_game.playeringame[i as usize] == 0) {
                GAME.wi_stuff.cnt_kills[i as usize] =
                    (*GAME.wi_stuff.plrs.offset(i as isize)).skills * 100 as ::core::ffi::c_int / (*GAME.wi_stuff.wbs).maxkills;
                GAME.wi_stuff.cnt_items[i as usize] =
                    (*GAME.wi_stuff.plrs.offset(i as isize)).sitems * 100 as ::core::ffi::c_int / (*GAME.wi_stuff.wbs).maxitems;
                GAME.wi_stuff.cnt_secret[i as usize] = (*GAME.wi_stuff.plrs.offset(i as isize)).ssecret
                    * 100 as ::core::ffi::c_int
                    / (*GAME.wi_stuff.wbs).maxsecret;
                if GAME.wi_stuff.dofrags != 0 {
                    GAME.wi_stuff.cnt_frags[i as usize] = WI_fragSum(i);
                }
            }
            i += 1;
        }
        S_StartSound(&mut GAME, 
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            sfx_barexp as ::core::ffi::c_int,
        );
        GAME.wi_stuff.ng_state = 10 as ::core::ffi::c_int;
    }
    if GAME.wi_stuff.ng_state == 2 as ::core::ffi::c_int {
        if GAME.wi_stuff.bcnt & 3 as ::core::ffi::c_int == 0 {
            S_StartSound(&mut GAME, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_pistol as ::core::ffi::c_int,
            );
        }
        stillticking = false_0 as boolean;
        i = 0 as ::core::ffi::c_int;
        while i < MAXPLAYERS {
            if !(GAME.g_game.playeringame[i as usize] == 0) {
                GAME.wi_stuff.cnt_kills[i as usize] += 2 as ::core::ffi::c_int;
                if GAME.wi_stuff.cnt_kills[i as usize]
                    >= (*GAME.wi_stuff.plrs.offset(i as isize)).skills * 100 as ::core::ffi::c_int
                        / (*GAME.wi_stuff.wbs).maxkills
                {
                    GAME.wi_stuff.cnt_kills[i as usize] = (*GAME.wi_stuff.plrs.offset(i as isize)).skills
                        * 100 as ::core::ffi::c_int
                        / (*GAME.wi_stuff.wbs).maxkills;
                } else {
                    stillticking = true_0 as boolean;
                }
            }
            i += 1;
        }
        if stillticking == 0 {
            S_StartSound(&mut GAME, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_barexp as ::core::ffi::c_int,
            );
            GAME.wi_stuff.ng_state += 1;
        }
    } else if GAME.wi_stuff.ng_state == 4 as ::core::ffi::c_int {
        if GAME.wi_stuff.bcnt & 3 as ::core::ffi::c_int == 0 {
            S_StartSound(&mut GAME, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_pistol as ::core::ffi::c_int,
            );
        }
        stillticking = false_0 as boolean;
        i = 0 as ::core::ffi::c_int;
        while i < MAXPLAYERS {
            if !(GAME.g_game.playeringame[i as usize] == 0) {
                GAME.wi_stuff.cnt_items[i as usize] += 2 as ::core::ffi::c_int;
                if GAME.wi_stuff.cnt_items[i as usize]
                    >= (*GAME.wi_stuff.plrs.offset(i as isize)).sitems * 100 as ::core::ffi::c_int
                        / (*GAME.wi_stuff.wbs).maxitems
                {
                    GAME.wi_stuff.cnt_items[i as usize] = (*GAME.wi_stuff.plrs.offset(i as isize)).sitems
                        * 100 as ::core::ffi::c_int
                        / (*GAME.wi_stuff.wbs).maxitems;
                } else {
                    stillticking = true_0 as boolean;
                }
            }
            i += 1;
        }
        if stillticking == 0 {
            S_StartSound(&mut GAME, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_barexp as ::core::ffi::c_int,
            );
            GAME.wi_stuff.ng_state += 1;
        }
    } else if GAME.wi_stuff.ng_state == 6 as ::core::ffi::c_int {
        if GAME.wi_stuff.bcnt & 3 as ::core::ffi::c_int == 0 {
            S_StartSound(&mut GAME, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_pistol as ::core::ffi::c_int,
            );
        }
        stillticking = false_0 as boolean;
        i = 0 as ::core::ffi::c_int;
        while i < MAXPLAYERS {
            if !(GAME.g_game.playeringame[i as usize] == 0) {
                GAME.wi_stuff.cnt_secret[i as usize] += 2 as ::core::ffi::c_int;
                if GAME.wi_stuff.cnt_secret[i as usize]
                    >= (*GAME.wi_stuff.plrs.offset(i as isize)).ssecret * 100 as ::core::ffi::c_int
                        / (*GAME.wi_stuff.wbs).maxsecret
                {
                    GAME.wi_stuff.cnt_secret[i as usize] = (*GAME.wi_stuff.plrs.offset(i as isize)).ssecret
                        * 100 as ::core::ffi::c_int
                        / (*GAME.wi_stuff.wbs).maxsecret;
                } else {
                    stillticking = true_0 as boolean;
                }
            }
            i += 1;
        }
        if stillticking == 0 {
            S_StartSound(&mut GAME, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_barexp as ::core::ffi::c_int,
            );
            GAME.wi_stuff.ng_state += 1 as ::core::ffi::c_int
                + 2 as ::core::ffi::c_int * (GAME.wi_stuff.dofrags == 0) as ::core::ffi::c_int;
        }
    } else if GAME.wi_stuff.ng_state == 8 as ::core::ffi::c_int {
        if GAME.wi_stuff.bcnt & 3 as ::core::ffi::c_int == 0 {
            S_StartSound(&mut GAME, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_pistol as ::core::ffi::c_int,
            );
        }
        stillticking = false_0 as boolean;
        i = 0 as ::core::ffi::c_int;
        while i < MAXPLAYERS {
            if !(GAME.g_game.playeringame[i as usize] == 0) {
                GAME.wi_stuff.cnt_frags[i as usize] += 1 as ::core::ffi::c_int;
                fsum = WI_fragSum(i);
                if GAME.wi_stuff.cnt_frags[i as usize] >= fsum {
                    GAME.wi_stuff.cnt_frags[i as usize] = fsum;
                } else {
                    stillticking = true_0 as boolean;
                }
            }
            i += 1;
        }
        if stillticking == 0 {
            S_StartSound(&mut GAME, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_pldeth as ::core::ffi::c_int,
            );
            GAME.wi_stuff.ng_state += 1;
        }
    } else if GAME.wi_stuff.ng_state == 10 as ::core::ffi::c_int {
        if GAME.wi_stuff.acceleratestage != 0 {
            S_StartSound(&mut GAME, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_sgcock as ::core::ffi::c_int,
            );
            if GAME.doomstat.gamemode as ::core::ffi::c_uint
                == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                WI_initNoState();
            } else {
                WI_initShowNextLoc();
            }
        }
    } else if GAME.wi_stuff.ng_state & 1 as ::core::ffi::c_int != 0 {
        GAME.wi_stuff.cnt_pause -= 1;
        if GAME.wi_stuff.cnt_pause == 0 {
            GAME.wi_stuff.ng_state += 1;
            GAME.wi_stuff.cnt_pause = TICRATE;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn WI_drawNetgameStats() {
    let mut i: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut pwidth: ::core::ffi::c_int = (*GAME.wi_stuff.percent).width as ::core::ffi::c_int;
    WI_slamBackground();
    WI_drawAnimatedBack();
    WI_drawLF();
    V_DrawPatch(GAME.alias(), 
        32 as ::core::ffi::c_int
            + (*GAME.wi_stuff.star).width as ::core::ffi::c_int / 2 as ::core::ffi::c_int
            + 32 as ::core::ffi::c_int * (GAME.wi_stuff.dofrags == 0) as ::core::ffi::c_int
            + NG_SPACINGX
            - (*GAME.wi_stuff.kills).width as ::core::ffi::c_int,
        NG_STATSY,
        GAME.wi_stuff.kills,
    );
    V_DrawPatch(GAME.alias(), 
        32 as ::core::ffi::c_int
            + (*GAME.wi_stuff.star).width as ::core::ffi::c_int / 2 as ::core::ffi::c_int
            + 32 as ::core::ffi::c_int * (GAME.wi_stuff.dofrags == 0) as ::core::ffi::c_int
            + 2 as ::core::ffi::c_int * NG_SPACINGX
            - (*GAME.wi_stuff.items).width as ::core::ffi::c_int,
        NG_STATSY,
        GAME.wi_stuff.items,
    );
    V_DrawPatch(GAME.alias(), 
        32 as ::core::ffi::c_int
            + (*GAME.wi_stuff.star).width as ::core::ffi::c_int / 2 as ::core::ffi::c_int
            + 32 as ::core::ffi::c_int * (GAME.wi_stuff.dofrags == 0) as ::core::ffi::c_int
            + 3 as ::core::ffi::c_int * NG_SPACINGX
            - (*GAME.wi_stuff.secret).width as ::core::ffi::c_int,
        NG_STATSY,
        GAME.wi_stuff.secret,
    );
    if GAME.wi_stuff.dofrags != 0 {
        V_DrawPatch(GAME.alias(), 
            32 as ::core::ffi::c_int
                + (*GAME.wi_stuff.star).width as ::core::ffi::c_int / 2 as ::core::ffi::c_int
                + 32 as ::core::ffi::c_int * (GAME.wi_stuff.dofrags == 0) as ::core::ffi::c_int
                + 4 as ::core::ffi::c_int * NG_SPACINGX
                - (*GAME.wi_stuff.frags).width as ::core::ffi::c_int,
            NG_STATSY,
            GAME.wi_stuff.frags,
        );
    }
    y = NG_STATSY + (*GAME.wi_stuff.kills).height as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if !(GAME.g_game.playeringame[i as usize] == 0) {
            x = 32 as ::core::ffi::c_int
                + (*GAME.wi_stuff.star).width as ::core::ffi::c_int / 2 as ::core::ffi::c_int
                + 32 as ::core::ffi::c_int * (GAME.wi_stuff.dofrags == 0) as ::core::ffi::c_int;
            V_DrawPatch(&mut GAME, 
                x - (*p[i as usize]).width as ::core::ffi::c_int,
                y,
                p[i as usize],
            );
            if i == GAME.wi_stuff.me {
                V_DrawPatch(GAME.alias(), x - (*p[i as usize]).width as ::core::ffi::c_int, y, GAME.wi_stuff.star);
            }
            x += NG_SPACINGX;
            WI_drawPercent(
                x - pwidth,
                y + 10 as ::core::ffi::c_int,
                GAME.wi_stuff.cnt_kills[i as usize],
            );
            x += NG_SPACINGX;
            WI_drawPercent(
                x - pwidth,
                y + 10 as ::core::ffi::c_int,
                GAME.wi_stuff.cnt_items[i as usize],
            );
            x += NG_SPACINGX;
            WI_drawPercent(
                x - pwidth,
                y + 10 as ::core::ffi::c_int,
                GAME.wi_stuff.cnt_secret[i as usize],
            );
            x += NG_SPACINGX;
            if GAME.wi_stuff.dofrags != 0 {
                WI_drawNum(
                    x,
                    y + 10 as ::core::ffi::c_int,
                    GAME.wi_stuff.cnt_frags[i as usize],
                    -(1 as ::core::ffi::c_int),
                );
            }
            y += WI_SPACINGY;
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn WI_initStats() {
    state = StatCount;
    GAME.wi_stuff.acceleratestage = 0 as ::core::ffi::c_int;
    GAME.wi_stuff.sp_state = 1 as ::core::ffi::c_int;
    GAME.wi_stuff.cnt_secret[0 as ::core::ffi::c_int as usize] = -(1 as ::core::ffi::c_int);
    GAME.wi_stuff.cnt_items[0 as ::core::ffi::c_int as usize] = GAME.wi_stuff.cnt_secret[0 as ::core::ffi::c_int as usize];
    GAME.wi_stuff.cnt_kills[0 as ::core::ffi::c_int as usize] = GAME.wi_stuff.cnt_items[0 as ::core::ffi::c_int as usize];
    GAME.wi_stuff.cnt_par = -(1 as ::core::ffi::c_int);
    GAME.wi_stuff.cnt_time = GAME.wi_stuff.cnt_par;
    GAME.wi_stuff.cnt_pause = TICRATE;
    WI_initAnimatedBack();
}
#[no_mangle]
pub unsafe extern "C" fn WI_updateStats() {
    WI_updateAnimatedBack();
    if GAME.wi_stuff.acceleratestage != 0 && GAME.wi_stuff.sp_state != 10 as ::core::ffi::c_int {
        GAME.wi_stuff.acceleratestage = 0 as ::core::ffi::c_int;
        GAME.wi_stuff.cnt_kills[0 as ::core::ffi::c_int as usize] =
            (*GAME.wi_stuff.plrs.offset(GAME.wi_stuff.me as isize)).skills * 100 as ::core::ffi::c_int / (*GAME.wi_stuff.wbs).maxkills;
        GAME.wi_stuff.cnt_items[0 as ::core::ffi::c_int as usize] =
            (*GAME.wi_stuff.plrs.offset(GAME.wi_stuff.me as isize)).sitems * 100 as ::core::ffi::c_int / (*GAME.wi_stuff.wbs).maxitems;
        GAME.wi_stuff.cnt_secret[0 as ::core::ffi::c_int as usize] =
            (*GAME.wi_stuff.plrs.offset(GAME.wi_stuff.me as isize)).ssecret * 100 as ::core::ffi::c_int / (*GAME.wi_stuff.wbs).maxsecret;
        GAME.wi_stuff.cnt_time = (*GAME.wi_stuff.plrs.offset(GAME.wi_stuff.me as isize)).stime / TICRATE;
        GAME.wi_stuff.cnt_par = (*GAME.wi_stuff.wbs).partime / TICRATE;
        S_StartSound(&mut GAME, 
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            sfx_barexp as ::core::ffi::c_int,
        );
        GAME.wi_stuff.sp_state = 10 as ::core::ffi::c_int;
    }
    if GAME.wi_stuff.sp_state == 2 as ::core::ffi::c_int {
        GAME.wi_stuff.cnt_kills[0 as ::core::ffi::c_int as usize] += 2 as ::core::ffi::c_int;
        if GAME.wi_stuff.bcnt & 3 as ::core::ffi::c_int == 0 {
            S_StartSound(&mut GAME, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_pistol as ::core::ffi::c_int,
            );
        }
        if GAME.wi_stuff.cnt_kills[0 as ::core::ffi::c_int as usize]
            >= (*GAME.wi_stuff.plrs.offset(GAME.wi_stuff.me as isize)).skills * 100 as ::core::ffi::c_int / (*GAME.wi_stuff.wbs).maxkills
        {
            GAME.wi_stuff.cnt_kills[0 as ::core::ffi::c_int as usize] =
                (*GAME.wi_stuff.plrs.offset(GAME.wi_stuff.me as isize)).skills * 100 as ::core::ffi::c_int / (*GAME.wi_stuff.wbs).maxkills;
            S_StartSound(&mut GAME, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_barexp as ::core::ffi::c_int,
            );
            GAME.wi_stuff.sp_state += 1;
        }
    } else if GAME.wi_stuff.sp_state == 4 as ::core::ffi::c_int {
        GAME.wi_stuff.cnt_items[0 as ::core::ffi::c_int as usize] += 2 as ::core::ffi::c_int;
        if GAME.wi_stuff.bcnt & 3 as ::core::ffi::c_int == 0 {
            S_StartSound(&mut GAME, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_pistol as ::core::ffi::c_int,
            );
        }
        if GAME.wi_stuff.cnt_items[0 as ::core::ffi::c_int as usize]
            >= (*GAME.wi_stuff.plrs.offset(GAME.wi_stuff.me as isize)).sitems * 100 as ::core::ffi::c_int / (*GAME.wi_stuff.wbs).maxitems
        {
            GAME.wi_stuff.cnt_items[0 as ::core::ffi::c_int as usize] =
                (*GAME.wi_stuff.plrs.offset(GAME.wi_stuff.me as isize)).sitems * 100 as ::core::ffi::c_int / (*GAME.wi_stuff.wbs).maxitems;
            S_StartSound(&mut GAME, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_barexp as ::core::ffi::c_int,
            );
            GAME.wi_stuff.sp_state += 1;
        }
    } else if GAME.wi_stuff.sp_state == 6 as ::core::ffi::c_int {
        GAME.wi_stuff.cnt_secret[0 as ::core::ffi::c_int as usize] += 2 as ::core::ffi::c_int;
        if GAME.wi_stuff.bcnt & 3 as ::core::ffi::c_int == 0 {
            S_StartSound(&mut GAME, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_pistol as ::core::ffi::c_int,
            );
        }
        if GAME.wi_stuff.cnt_secret[0 as ::core::ffi::c_int as usize]
            >= (*GAME.wi_stuff.plrs.offset(GAME.wi_stuff.me as isize)).ssecret * 100 as ::core::ffi::c_int / (*GAME.wi_stuff.wbs).maxsecret
        {
            GAME.wi_stuff.cnt_secret[0 as ::core::ffi::c_int as usize] =
                (*GAME.wi_stuff.plrs.offset(GAME.wi_stuff.me as isize)).ssecret * 100 as ::core::ffi::c_int / (*GAME.wi_stuff.wbs).maxsecret;
            S_StartSound(&mut GAME, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_barexp as ::core::ffi::c_int,
            );
            GAME.wi_stuff.sp_state += 1;
        }
    } else if GAME.wi_stuff.sp_state == 8 as ::core::ffi::c_int {
        if GAME.wi_stuff.bcnt & 3 as ::core::ffi::c_int == 0 {
            S_StartSound(&mut GAME, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_pistol as ::core::ffi::c_int,
            );
        }
        GAME.wi_stuff.cnt_time += 3 as ::core::ffi::c_int;
        if GAME.wi_stuff.cnt_time >= (*GAME.wi_stuff.plrs.offset(GAME.wi_stuff.me as isize)).stime / TICRATE {
            GAME.wi_stuff.cnt_time = (*GAME.wi_stuff.plrs.offset(GAME.wi_stuff.me as isize)).stime / TICRATE;
        }
        GAME.wi_stuff.cnt_par += 3 as ::core::ffi::c_int;
        if GAME.wi_stuff.cnt_par >= (*GAME.wi_stuff.wbs).partime / TICRATE {
            GAME.wi_stuff.cnt_par = (*GAME.wi_stuff.wbs).partime / TICRATE;
            if GAME.wi_stuff.cnt_time >= (*GAME.wi_stuff.plrs.offset(GAME.wi_stuff.me as isize)).stime / TICRATE {
                S_StartSound(&mut GAME, 
                    ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    sfx_barexp as ::core::ffi::c_int,
                );
                GAME.wi_stuff.sp_state += 1;
            }
        }
    } else if GAME.wi_stuff.sp_state == 10 as ::core::ffi::c_int {
        if GAME.wi_stuff.acceleratestage != 0 {
            S_StartSound(&mut GAME, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_sgcock as ::core::ffi::c_int,
            );
            if GAME.doomstat.gamemode as ::core::ffi::c_uint
                == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                WI_initNoState();
            } else {
                WI_initShowNextLoc();
            }
        }
    } else if GAME.wi_stuff.sp_state & 1 as ::core::ffi::c_int != 0 {
        GAME.wi_stuff.cnt_pause -= 1;
        if GAME.wi_stuff.cnt_pause == 0 {
            GAME.wi_stuff.sp_state += 1;
            GAME.wi_stuff.cnt_pause = TICRATE;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn WI_drawStats() {
    let mut lh: ::core::ffi::c_int = 0;
    lh = 3 as ::core::ffi::c_int
        * (*GAME.wi_stuff.num[0 as ::core::ffi::c_int as usize]).height as ::core::ffi::c_int
        / 2 as ::core::ffi::c_int;
    WI_slamBackground();
    WI_drawAnimatedBack();
    WI_drawLF();
    V_DrawPatch(GAME.alias(), SP_STATSX, SP_STATSY, GAME.wi_stuff.kills);
    WI_drawPercent(
        SCREENWIDTH - SP_STATSX,
        SP_STATSY,
        GAME.wi_stuff.cnt_kills[0 as ::core::ffi::c_int as usize],
    );
    V_DrawPatch(GAME.alias(), SP_STATSX, SP_STATSY + lh, GAME.wi_stuff.items);
    WI_drawPercent(
        SCREENWIDTH - SP_STATSX,
        SP_STATSY + lh,
        GAME.wi_stuff.cnt_items[0 as ::core::ffi::c_int as usize],
    );
    V_DrawPatch(GAME.alias(), 
        SP_STATSX,
        SP_STATSY + 2 as ::core::ffi::c_int * lh,
        GAME.wi_stuff.sp_secret,
    );
    WI_drawPercent(
        SCREENWIDTH - SP_STATSX,
        SP_STATSY + 2 as ::core::ffi::c_int * lh,
        GAME.wi_stuff.cnt_secret[0 as ::core::ffi::c_int as usize],
    );
    V_DrawPatch(GAME.alias(), SP_TIMEX, SP_TIMEY, GAME.wi_stuff.timepatch);
    WI_drawTime(
        SCREENWIDTH / 2 as ::core::ffi::c_int - SP_TIMEX,
        SP_TIMEY,
        GAME.wi_stuff.cnt_time,
    );
    if (*GAME.wi_stuff.wbs).epsd < 3 as ::core::ffi::c_int {
        V_DrawPatch(GAME.alias(), 
            SCREENWIDTH / 2 as ::core::ffi::c_int + SP_TIMEX,
            SP_TIMEY,
            GAME.wi_stuff.par,
        );
        WI_drawTime(SCREENWIDTH - SP_TIMEX, SP_TIMEY, GAME.wi_stuff.cnt_par);
    }
}
#[no_mangle]
pub unsafe extern "C" fn WI_checkForAccelerate() {
    let mut i: ::core::ffi::c_int = 0;
    let mut player: *mut player_t = ::core::ptr::null_mut::<player_t>();
    i = 0 as ::core::ffi::c_int;
    player = &raw mut GAME.g_game.players as *mut player_t;
    while i < MAXPLAYERS {
        if GAME.g_game.playeringame[i as usize] != 0 {
            if (*player).cmd.buttons as ::core::ffi::c_int & BT_ATTACK as ::core::ffi::c_int != 0 {
                if (*player).attackdown == 0 {
                    GAME.wi_stuff.acceleratestage = 1 as ::core::ffi::c_int;
                }
                (*player).attackdown = true_0;
            } else {
                (*player).attackdown = false_0;
            }
            if (*player).cmd.buttons as ::core::ffi::c_int & BT_USE as ::core::ffi::c_int != 0 {
                if (*player).usedown == 0 {
                    GAME.wi_stuff.acceleratestage = 1 as ::core::ffi::c_int;
                }
                (*player).usedown = true_0;
            } else {
                (*player).usedown = false_0;
            }
        }
        i += 1;
        player = player.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn WI_Ticker() {
    GAME.wi_stuff.bcnt += 1;
    if GAME.wi_stuff.bcnt == 1 as ::core::ffi::c_int {
        if GAME.doomstat.gamemode as ::core::ffi::c_uint
            == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            S_ChangeMusic(&mut GAME, mus_dm2int as ::core::ffi::c_int, true_0);
        } else {
            S_ChangeMusic(&mut GAME, mus_inter as ::core::ffi::c_int, true_0);
        }
    }
    WI_checkForAccelerate();
    match state as ::core::ffi::c_int {
        0 => {
            if GAME.g_game.deathmatch != 0 {
                WI_updateDeathmatchStats();
            } else if GAME.g_game.netgame != 0 {
                WI_updateNetgameStats();
            } else {
                WI_updateStats();
            }
        }
        1 => {
            WI_updateShowNextLoc();
        }
        -1 => {
            WI_updateNoState();
        }
        _ => {}
    };
}
unsafe extern "C" fn WI_loadUnloadData(mut callback: load_callback_t) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut name: [::core::ffi::c_char; 9] = [0; 9];
    let mut a: *mut anim_t = ::core::ptr::null_mut::<anim_t>();
    if GAME.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        i = 0 as ::core::ffi::c_int;
        while i < GAME.wi_stuff.NUMCMAPS {
            snprintf(
                &raw mut name as *mut ::core::ffi::c_char,
                9 as size_t,
                b"CWILV%2.2d\0" as *const u8 as *const ::core::ffi::c_char,
                i,
            );
            callback.expect("non-null function pointer")(
                &raw mut name as *mut ::core::ffi::c_char,
                GAME.wi_stuff.lnames.offset(i as isize) as *mut *mut patch_t,
            );
            i += 1;
        }
    } else {
        i = 0 as ::core::ffi::c_int;
        while i < NUMMAPS {
            snprintf(
                &raw mut name as *mut ::core::ffi::c_char,
                9 as size_t,
                b"WILV%d%d\0" as *const u8 as *const ::core::ffi::c_char,
                (*GAME.wi_stuff.wbs).epsd,
                i,
            );
            callback.expect("non-null function pointer")(
                &raw mut name as *mut ::core::ffi::c_char,
                GAME.wi_stuff.lnames.offset(i as isize) as *mut *mut patch_t,
            );
            i += 1;
        }
        callback.expect("non-null function pointer")(
            b"WIURH0\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            (&raw mut GAME.wi_stuff.yah as *mut *mut patch_t).offset(0 as ::core::ffi::c_int as isize)
                as *mut *mut patch_t,
        );
        callback.expect("non-null function pointer")(
            b"WIURH1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            (&raw mut GAME.wi_stuff.yah as *mut *mut patch_t).offset(1 as ::core::ffi::c_int as isize)
                as *mut *mut patch_t,
        );
        callback.expect("non-null function pointer")(
            b"WISPLAT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            (&raw mut GAME.wi_stuff.splat as *mut *mut patch_t).offset(0 as ::core::ffi::c_int as isize)
                as *mut *mut patch_t,
        );
        if (*GAME.wi_stuff.wbs).epsd < 3 as ::core::ffi::c_int {
            j = 0 as ::core::ffi::c_int;
            while j < GAME.wi_stuff.NUMANIMS[(*GAME.wi_stuff.wbs).epsd as usize] {
                a = (*(&raw mut anims as *mut *mut anim_t).offset((*GAME.wi_stuff.wbs).epsd as isize))
                    .offset(j as isize) as *mut anim_t;
                i = 0 as ::core::ffi::c_int;
                while i < (*a).nanims {
                    if (*GAME.wi_stuff.wbs).epsd != 1 as ::core::ffi::c_int || j != 8 as ::core::ffi::c_int {
                        snprintf(
                            &raw mut name as *mut ::core::ffi::c_char,
                            9 as size_t,
                            b"WIA%d%.2d%.2d\0" as *const u8 as *const ::core::ffi::c_char,
                            (*GAME.wi_stuff.wbs).epsd,
                            j,
                            i,
                        );
                        callback.expect("non-null function pointer")(
                            &raw mut name as *mut ::core::ffi::c_char,
                            (&raw mut (*a).p as *mut *mut patch_t).offset(i as isize)
                                as *mut *mut patch_t,
                        );
                    } else {
                        (*a).p[i as usize] = (*anims[1 as ::core::ffi::c_int as usize]
                            .offset(4 as ::core::ffi::c_int as isize))
                        .p[i as usize];
                    }
                    i += 1;
                }
                j += 1;
            }
        }
    }
    callback.expect("non-null function pointer")(
        b"WIMINUS\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut GAME.wi_stuff.wiminus,
    );
    i = 0 as ::core::ffi::c_int;
    while i < 10 as ::core::ffi::c_int {
        snprintf(
            &raw mut name as *mut ::core::ffi::c_char,
            9 as size_t,
            b"WINUM%d\0" as *const u8 as *const ::core::ffi::c_char,
            i,
        );
        callback.expect("non-null function pointer")(
            &raw mut name as *mut ::core::ffi::c_char,
            (&raw mut GAME.wi_stuff.num as *mut *mut patch_t).offset(i as isize) as *mut *mut patch_t,
        );
        i += 1;
    }
    callback.expect("non-null function pointer")(
        b"WIPCNT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut GAME.wi_stuff.percent,
    );
    callback.expect("non-null function pointer")(
        b"WIF\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut GAME.wi_stuff.finished,
    );
    callback.expect("non-null function pointer")(
        b"WIENTER\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut GAME.wi_stuff.entering,
    );
    callback.expect("non-null function pointer")(
        b"WIOSTK\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut GAME.wi_stuff.kills,
    );
    callback.expect("non-null function pointer")(
        b"WIOSTS\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut GAME.wi_stuff.secret,
    );
    callback.expect("non-null function pointer")(
        b"WISCRT2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut GAME.wi_stuff.sp_secret,
    );
    if W_CheckNumForName(&mut GAME, 
        b"WIOBJ\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) >= 0 as ::core::ffi::c_int
    {
        if GAME.g_game.netgame != 0 && GAME.g_game.deathmatch == 0 {
            callback.expect("non-null function pointer")(
                b"WIOBJ\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                &raw mut GAME.wi_stuff.items,
            );
        } else {
            callback.expect("non-null function pointer")(
                b"WIOSTI\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                &raw mut GAME.wi_stuff.items,
            );
        }
    } else {
        callback.expect("non-null function pointer")(
            b"WIOSTI\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut GAME.wi_stuff.items,
        );
    }
    callback.expect("non-null function pointer")(
        b"WIFRGS\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut GAME.wi_stuff.frags,
    );
    callback.expect("non-null function pointer")(
        b"WICOLON\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut GAME.wi_stuff.colon,
    );
    callback.expect("non-null function pointer")(
        b"WITIME\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut GAME.wi_stuff.timepatch,
    );
    callback.expect("non-null function pointer")(
        b"WISUCKS\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut GAME.wi_stuff.sucks,
    );
    callback.expect("non-null function pointer")(
        b"WIPAR\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut GAME.wi_stuff.par,
    );
    callback.expect("non-null function pointer")(
        b"WIKILRS\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut GAME.wi_stuff.killers,
    );
    callback.expect("non-null function pointer")(
        b"WIVCTMS\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut GAME.wi_stuff.victims,
    );
    callback.expect("non-null function pointer")(
        b"WIMSTT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut GAME.wi_stuff.total,
    );
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        snprintf(
            &raw mut name as *mut ::core::ffi::c_char,
            9 as size_t,
            b"STPB%d\0" as *const u8 as *const ::core::ffi::c_char,
            i,
        );
        callback.expect("non-null function pointer")(
            &raw mut name as *mut ::core::ffi::c_char,
            (&raw mut p as *mut *mut patch_t).offset(i as isize) as *mut *mut patch_t,
        );
        snprintf(
            &raw mut name as *mut ::core::ffi::c_char,
            9 as size_t,
            b"WIBP%d\0" as *const u8 as *const ::core::ffi::c_char,
            i + 1 as ::core::ffi::c_int,
        );
        callback.expect("non-null function pointer")(
            &raw mut name as *mut ::core::ffi::c_char,
            (&raw mut GAME.wi_stuff.bp as *mut *mut patch_t).offset(i as isize) as *mut *mut patch_t,
        );
        i += 1;
    }
    if GAME.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        M_StringCopy(
            &raw mut name as *mut ::core::ffi::c_char,
            b"INTERPIC\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
        );
    } else if GAME.doomstat.gamemode as ::core::ffi::c_uint == retail as ::core::ffi::c_int as ::core::ffi::c_uint
        && (*GAME.wi_stuff.wbs).epsd == 3 as ::core::ffi::c_int
    {
        M_StringCopy(
            &raw mut name as *mut ::core::ffi::c_char,
            b"INTERPIC\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
        );
    } else {
        snprintf(
            &raw mut name as *mut ::core::ffi::c_char,
            ::core::mem::size_of::<[::core::ffi::c_char; 9]>() as size_t,
            b"WIMAP%d\0" as *const u8 as *const ::core::ffi::c_char,
            (*GAME.wi_stuff.wbs).epsd,
        );
    }
    callback.expect("non-null function pointer")(
        &raw mut name as *mut ::core::ffi::c_char,
        &raw mut GAME.wi_stuff.background,
    );
}
unsafe extern "C" fn WI_loadCallback(
    mut name: *mut ::core::ffi::c_char,
    mut variable: *mut *mut patch_t,
) {
    *variable = W_CacheLumpName(&mut GAME, name, PU_STATIC as ::core::ffi::c_int) as *mut patch_t;
}
#[no_mangle]
pub unsafe extern "C" fn WI_loadData() {
    if GAME.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        GAME.wi_stuff.NUMCMAPS = 32 as ::core::ffi::c_int;
        GAME.wi_stuff.lnames = Z_Malloc(GAME.alias(), 
            (::core::mem::size_of::<*mut patch_t>() as usize).wrapping_mul(GAME.wi_stuff.NUMCMAPS as usize)
                as ::core::ffi::c_int,
            PU_STATIC as ::core::ffi::c_int,
            NULL,
        ) as *mut *mut patch_t;
    } else {
        GAME.wi_stuff.lnames = Z_Malloc(&mut GAME, 
            (::core::mem::size_of::<*mut patch_t>() as usize).wrapping_mul(NUMMAPS as usize)
                as ::core::ffi::c_int,
            PU_STATIC as ::core::ffi::c_int,
            NULL,
        ) as *mut *mut patch_t;
    }
    WI_loadUnloadData(Some(
        WI_loadCallback as unsafe extern "C" fn(*mut ::core::ffi::c_char, *mut *mut patch_t) -> (),
    ));
    GAME.wi_stuff.star = W_CacheLumpName(&mut GAME, 
        b"STFST01\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        PU_STATIC as ::core::ffi::c_int,
    ) as *mut patch_t;
    GAME.wi_stuff.bstar = W_CacheLumpName(&mut GAME, 
        b"STFDEAD0\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        PU_STATIC as ::core::ffi::c_int,
    ) as *mut patch_t;
}
unsafe extern "C" fn WI_unloadCallback(
    mut name: *mut ::core::ffi::c_char,
    mut variable: *mut *mut patch_t,
) {
    W_ReleaseLumpName(&mut GAME, name);
    *variable = ::core::ptr::null_mut::<patch_t>();
}
#[no_mangle]
pub unsafe extern "C" fn WI_Drawer() {
    match state as ::core::ffi::c_int {
        0 => {
            if GAME.g_game.deathmatch != 0 {
                WI_drawDeathmatchStats();
            } else if GAME.g_game.netgame != 0 {
                WI_drawNetgameStats();
            } else {
                WI_drawStats();
            }
        }
        1 => {
            WI_drawShowNextLoc();
        }
        -1 => {
            WI_drawNoState();
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn WI_initVariables(mut wbstartstruct: *mut wbstartstruct_t) {
    GAME.wi_stuff.wbs = wbstartstruct;
    GAME.wi_stuff.acceleratestage = 0 as ::core::ffi::c_int;
    GAME.wi_stuff.bcnt = 0 as ::core::ffi::c_int;
    GAME.wi_stuff.cnt = GAME.wi_stuff.bcnt;
    GAME.wi_stuff.firstrefresh = 1 as ::core::ffi::c_int;
    GAME.wi_stuff.me = (*GAME.wi_stuff.wbs).pnum;
    GAME.wi_stuff.plrs = &raw mut (*GAME.wi_stuff.wbs).plyr as *mut wbplayerstruct_t;
    if (*GAME.wi_stuff.wbs).maxkills == 0 {
        (*GAME.wi_stuff.wbs).maxkills = 1 as ::core::ffi::c_int;
    }
    if (*GAME.wi_stuff.wbs).maxitems == 0 {
        (*GAME.wi_stuff.wbs).maxitems = 1 as ::core::ffi::c_int;
    }
    if (*GAME.wi_stuff.wbs).maxsecret == 0 {
        (*GAME.wi_stuff.wbs).maxsecret = 1 as ::core::ffi::c_int;
    }
    if GAME.doomstat.gamemode as ::core::ffi::c_uint != retail as ::core::ffi::c_int as ::core::ffi::c_uint {
        if (*GAME.wi_stuff.wbs).epsd > 2 as ::core::ffi::c_int {
            (*GAME.wi_stuff.wbs).epsd -= 3 as ::core::ffi::c_int;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn WI_Start(mut wbstartstruct: *mut wbstartstruct_t) {
    WI_initVariables(wbstartstruct);
    WI_loadData();
    if GAME.g_game.deathmatch != 0 {
        WI_initDeathmatchStats();
    } else if GAME.g_game.netgame != 0 {
        WI_initNetgameStats();
    } else {
        WI_initStats();
    };
}
unsafe extern "C" fn run_static_initializers() {
    GAME.wi_stuff.NUMANIMS = [
        (::core::mem::size_of::<[anim_t; 10]>() as usize)
            .wrapping_div(::core::mem::size_of::<anim_t>() as usize) as ::core::ffi::c_int,
        (::core::mem::size_of::<[anim_t; 9]>() as usize)
            .wrapping_div(::core::mem::size_of::<anim_t>() as usize) as ::core::ffi::c_int,
        (::core::mem::size_of::<[anim_t; 6]>() as usize)
            .wrapping_div(::core::mem::size_of::<anim_t>() as usize) as ::core::ffi::c_int,
        0,
    ];
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];

pub struct WiStuffState {
    pub lnodes: [[point_t; 9]; 4],
    pub NUMANIMS: [::core::ffi::c_int; 4],
    pub acceleratestage: ::core::ffi::c_int,
    pub me: ::core::ffi::c_int,
    pub wbs: *mut wbstartstruct_t,
    pub plrs: *mut wbplayerstruct_t,
    pub cnt: ::core::ffi::c_int,
    pub bcnt: ::core::ffi::c_int,
    pub firstrefresh: ::core::ffi::c_int,
    pub cnt_kills: [::core::ffi::c_int; 4],
    pub cnt_items: [::core::ffi::c_int; 4],
    pub cnt_secret: [::core::ffi::c_int; 4],
    pub cnt_time: ::core::ffi::c_int,
    pub cnt_par: ::core::ffi::c_int,
    pub cnt_pause: ::core::ffi::c_int,
    pub NUMCMAPS: ::core::ffi::c_int,
    pub yah: [*mut patch_t; 3],
    pub splat: [*mut patch_t; 2],
    pub percent: *mut patch_t,
    pub colon: *mut patch_t,
    pub num: [*mut patch_t; 10],
    pub wiminus: *mut patch_t,
    pub finished: *mut patch_t,
    pub entering: *mut patch_t,
    pub sp_secret: *mut patch_t,
    pub kills: *mut patch_t,
    pub secret: *mut patch_t,
    pub items: *mut patch_t,
    pub frags: *mut patch_t,
    pub timepatch: *mut patch_t,
    pub par: *mut patch_t,
    pub sucks: *mut patch_t,
    pub killers: *mut patch_t,
    pub victims: *mut patch_t,
    pub total: *mut patch_t,
    pub star: *mut patch_t,
    pub bstar: *mut patch_t,
    pub bp: [*mut patch_t; 4],
    pub lnames: *mut *mut patch_t,
    pub background: *mut patch_t,
    pub snl_pointeron: boolean,
    pub dm_state: ::core::ffi::c_int,
    pub dm_frags: [[::core::ffi::c_int; 4]; 4],
    pub dm_totals: [::core::ffi::c_int; 4],
    pub cnt_frags: [::core::ffi::c_int; 4],
    pub dofrags: ::core::ffi::c_int,
    pub ng_state: ::core::ffi::c_int,
    pub sp_state: ::core::ffi::c_int,
}
impl WiStuffState {
    pub const fn new() -> Self {
        Self {
            lnodes: [
    [
        point_t {
            x: 185 as ::core::ffi::c_int,
            y: 164 as ::core::ffi::c_int,
        },
        point_t {
            x: 148 as ::core::ffi::c_int,
            y: 143 as ::core::ffi::c_int,
        },
        point_t {
            x: 69 as ::core::ffi::c_int,
            y: 122 as ::core::ffi::c_int,
        },
        point_t {
            x: 209 as ::core::ffi::c_int,
            y: 102 as ::core::ffi::c_int,
        },
        point_t {
            x: 116 as ::core::ffi::c_int,
            y: 89 as ::core::ffi::c_int,
        },
        point_t {
            x: 166 as ::core::ffi::c_int,
            y: 55 as ::core::ffi::c_int,
        },
        point_t {
            x: 71 as ::core::ffi::c_int,
            y: 56 as ::core::ffi::c_int,
        },
        point_t {
            x: 135 as ::core::ffi::c_int,
            y: 29 as ::core::ffi::c_int,
        },
        point_t {
            x: 71 as ::core::ffi::c_int,
            y: 24 as ::core::ffi::c_int,
        },
    ],
    [
        point_t {
            x: 254 as ::core::ffi::c_int,
            y: 25 as ::core::ffi::c_int,
        },
        point_t {
            x: 97 as ::core::ffi::c_int,
            y: 50 as ::core::ffi::c_int,
        },
        point_t {
            x: 188 as ::core::ffi::c_int,
            y: 64 as ::core::ffi::c_int,
        },
        point_t {
            x: 128 as ::core::ffi::c_int,
            y: 78 as ::core::ffi::c_int,
        },
        point_t {
            x: 214 as ::core::ffi::c_int,
            y: 92 as ::core::ffi::c_int,
        },
        point_t {
            x: 133 as ::core::ffi::c_int,
            y: 130 as ::core::ffi::c_int,
        },
        point_t {
            x: 208 as ::core::ffi::c_int,
            y: 136 as ::core::ffi::c_int,
        },
        point_t {
            x: 148 as ::core::ffi::c_int,
            y: 140 as ::core::ffi::c_int,
        },
        point_t {
            x: 235 as ::core::ffi::c_int,
            y: 158 as ::core::ffi::c_int,
        },
    ],
    [
        point_t {
            x: 156 as ::core::ffi::c_int,
            y: 168 as ::core::ffi::c_int,
        },
        point_t {
            x: 48 as ::core::ffi::c_int,
            y: 154 as ::core::ffi::c_int,
        },
        point_t {
            x: 174 as ::core::ffi::c_int,
            y: 95 as ::core::ffi::c_int,
        },
        point_t {
            x: 265 as ::core::ffi::c_int,
            y: 75 as ::core::ffi::c_int,
        },
        point_t {
            x: 130 as ::core::ffi::c_int,
            y: 48 as ::core::ffi::c_int,
        },
        point_t {
            x: 279 as ::core::ffi::c_int,
            y: 23 as ::core::ffi::c_int,
        },
        point_t {
            x: 198 as ::core::ffi::c_int,
            y: 48 as ::core::ffi::c_int,
        },
        point_t {
            x: 140 as ::core::ffi::c_int,
            y: 25 as ::core::ffi::c_int,
        },
        point_t {
            x: 281 as ::core::ffi::c_int,
            y: 136 as ::core::ffi::c_int,
        },
    ],
    [point_t { x: 0, y: 0 }; 9],
],
            NUMANIMS: [0; 4],
            acceleratestage: 0,
            me: 0,
            wbs: ::core::ptr::null::<wbstartstruct_t>() as *mut wbstartstruct_t,
            plrs: ::core::ptr::null::<wbplayerstruct_t>() as *mut wbplayerstruct_t,
            cnt: 0,
            bcnt: 0,
            firstrefresh: 0,
            cnt_kills: [0; 4],
            cnt_items: [0; 4],
            cnt_secret: [0; 4],
            cnt_time: 0,
            cnt_par: 0,
            cnt_pause: 0,
            NUMCMAPS: 0,
            yah: [
    ::core::ptr::null::<patch_t>() as *mut patch_t,
    ::core::ptr::null::<patch_t>() as *mut patch_t,
    ::core::ptr::null::<patch_t>() as *mut patch_t,
],
            splat: [
    ::core::ptr::null::<patch_t>() as *mut patch_t,
    ::core::ptr::null::<patch_t>() as *mut patch_t,
],
            percent: ::core::ptr::null::<patch_t>() as *mut patch_t,
            colon: ::core::ptr::null::<patch_t>() as *mut patch_t,
            num: [::core::ptr::null::<patch_t>() as *mut patch_t; 10],
            wiminus: ::core::ptr::null::<patch_t>() as *mut patch_t,
            finished: ::core::ptr::null::<patch_t>() as *mut patch_t,
            entering: ::core::ptr::null::<patch_t>() as *mut patch_t,
            sp_secret: ::core::ptr::null::<patch_t>() as *mut patch_t,
            kills: ::core::ptr::null::<patch_t>() as *mut patch_t,
            secret: ::core::ptr::null::<patch_t>() as *mut patch_t,
            items: ::core::ptr::null::<patch_t>() as *mut patch_t,
            frags: ::core::ptr::null::<patch_t>() as *mut patch_t,
            timepatch: ::core::ptr::null::<patch_t>() as *mut patch_t,
            par: ::core::ptr::null::<patch_t>() as *mut patch_t,
            sucks: ::core::ptr::null::<patch_t>() as *mut patch_t,
            killers: ::core::ptr::null::<patch_t>() as *mut patch_t,
            victims: ::core::ptr::null::<patch_t>() as *mut patch_t,
            total: ::core::ptr::null::<patch_t>() as *mut patch_t,
            star: ::core::ptr::null::<patch_t>() as *mut patch_t,
            bstar: ::core::ptr::null::<patch_t>() as *mut patch_t,
            bp: [::core::ptr::null::<patch_t>() as *mut patch_t; 4],
            lnames: ::core::ptr::null::<*mut patch_t>() as *mut *mut patch_t,
            background: ::core::ptr::null::<patch_t>() as *mut patch_t,
            snl_pointeron: false_0 as boolean,
            dm_state: 0,
            dm_frags: [[0; 4]; 4],
            dm_totals: [0; 4],
            cnt_frags: [0; 4],
            dofrags: 0,
            ng_state: 0,
            sp_state: 0,
        }
    }
}
