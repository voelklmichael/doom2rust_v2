#[allow(unused_imports)]
use crate::src::w_wad::{PatchH, W_Patch, W_PatchNum, patch_width, patch_height, patch_leftoffset, patch_topoffset};
use crate::src::g_game::{G_WorldDone};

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
use crate::src::game::GameState;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct anim_t {
    pub type_0: animenum_t,
    pub period: ::core::ffi::c_int,
    pub nanims: ::core::ffi::c_int,
    pub loc: point_t,
    pub data1: ::core::ffi::c_int,
    pub data2: ::core::ffi::c_int,
    pub p: [PatchH; 3],
    pub nexttic: ::core::ffi::c_int,
    pub lastdrawn: ::core::ffi::c_int,
    pub ctr: ::core::ffi::c_int,
    pub state: ::core::ffi::c_int,
}
const EPSD0ANIMINFO: [anim_t; 10] = [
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
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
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
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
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
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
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
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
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
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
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
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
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
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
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
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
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
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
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
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
];
const EPSD1ANIMINFO: [anim_t; 9] = [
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
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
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
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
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
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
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
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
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
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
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
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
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
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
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
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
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
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
];
const EPSD2ANIMINFO: [anim_t; 6] = [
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
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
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
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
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
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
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
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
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
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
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
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0 as ::core::ffi::c_int,
        lastdrawn: 0 as ::core::ffi::c_int,
        ctr: 0 as ::core::ffi::c_int,
        state: 0 as ::core::ffi::c_int,
    },
];
pub unsafe fn WI_slamBackground(g: &mut GameState) {
    { let __a2 = g.wi_stuff.background; V_DrawPatch(g, 0 as ::core::ffi::c_int, 0 as ::core::ffi::c_int, __a2); };
}
pub unsafe fn WI_drawLF(g: &mut GameState) {
    let mut y: ::core::ffi::c_int = WI_TITLEY;
    if g.doomstat.gamemode as ::core::ffi::c_uint != commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        || g.g_game.wminfo.last < g.wi_stuff.NUMCMAPS
    {
        { let __a0 = (SCREENWIDTH - patch_width(g, g.wi_stuff.lnames[g.g_game.wminfo.last as usize]))
                / 2 as ::core::ffi::c_int; let __a2 = g.wi_stuff.lnames[g.g_game.wminfo.last as usize]; V_DrawPatch(g, __a0, y, __a2); };
        y += 5 as ::core::ffi::c_int
            * patch_height(g, g.wi_stuff.lnames[g.g_game.wminfo.last as usize])
            / 4 as ::core::ffi::c_int;
        { let __a0 = (SCREENWIDTH - patch_width(g, g.wi_stuff.finished)) / 2 as ::core::ffi::c_int; let __a2 = g.wi_stuff.finished; V_DrawPatch(g, __a0, y, __a2); };
    } else if !(g.g_game.wminfo.last == g.wi_stuff.NUMCMAPS) {
        if g.g_game.wminfo.last > g.wi_stuff.NUMCMAPS {
            // vanilla drew a fake patch whose column table pointed into the stack (undefined behaviour); nothing sensible is drawn (see docs/DEVIATIONS.md)

        }
    }
}
pub unsafe fn WI_drawEL(g: &mut GameState) {
    let mut y: ::core::ffi::c_int = WI_TITLEY;
    { let __a0 = (SCREENWIDTH - patch_width(g, g.wi_stuff.entering)) / 2 as ::core::ffi::c_int; let __a2 = g.wi_stuff.entering; V_DrawPatch(g, __a0, y, __a2); };
    y += 5 as ::core::ffi::c_int
        * patch_height(g, g.wi_stuff.lnames[g.g_game.wminfo.next as usize])
        / 4 as ::core::ffi::c_int;
    { let __a0 = (SCREENWIDTH - patch_width(g, g.wi_stuff.lnames[g.g_game.wminfo.next as usize]))
            / 2 as ::core::ffi::c_int; let __a2 = g.wi_stuff.lnames[g.g_game.wminfo.next as usize]; V_DrawPatch(g, __a0, y, __a2); };
}
pub unsafe fn WI_drawOnLnode(g: &mut GameState, mut n: ::core::ffi::c_int, c: &[PatchH]) {
    let mut i: ::core::ffi::c_int = 0;
    let mut left: ::core::ffi::c_int = 0;
    let mut top: ::core::ffi::c_int = 0;
    let mut right: ::core::ffi::c_int = 0;
    let mut bottom: ::core::ffi::c_int = 0;
    let mut fits: boolean = false_0 as boolean;
    i = 0 as ::core::ffi::c_int;
    loop {
        left = g.wi_stuff.lnodes[g.g_game.wminfo.epsd as usize][n as usize].x
            - patch_leftoffset(g, c[i as usize]);
        top = g.wi_stuff.lnodes[g.g_game.wminfo.epsd as usize][n as usize].y
            - patch_topoffset(g, c[i as usize]);
        right = left + patch_width(g, c[i as usize]);
        bottom = top + patch_height(g, c[i as usize]);
        if left >= 0 as ::core::ffi::c_int
            && right < SCREENWIDTH
            && top >= 0 as ::core::ffi::c_int
            && bottom < SCREENHEIGHT
        {
            fits = true_0 as boolean;
        } else {
            i += 1;
        }
        if !(fits == 0 && i != 2 as ::core::ffi::c_int && c[i as usize] != PatchH::NONE) {
            break;
        }
    }
    if fits != 0 && i < 2 as ::core::ffi::c_int {
        { let __a0 = g.wi_stuff.lnodes[g.g_game.wminfo.epsd as usize][n as usize].x; let __a1 = g.wi_stuff.lnodes[g.g_game.wminfo.epsd as usize][n as usize].y; V_DrawPatch(g, __a0, __a1, c[i as usize]); };
    } else {
        ::std::print!("Could not place patch on level {}", n + 1 as ::core::ffi::c_int);
    };
}
pub unsafe fn WI_initAnimatedBack(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    let mut a: *mut anim_t = ::core::ptr::null_mut::<anim_t>();
    if g.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        return;
    }
    if g.g_game.wminfo.epsd > 2 as ::core::ffi::c_int {
        return;
    }
    i = 0 as ::core::ffi::c_int;
    while i < g.wi_stuff.NUMANIMS[g.g_game.wminfo.epsd as usize] {
        a = g.wi_stuff.anims[g.g_game.wminfo.epsd as usize].as_mut_ptr().add(i as usize);
        (*a).ctr = -(1 as ::core::ffi::c_int);
        if (*a).type_0 as ::core::ffi::c_uint
            == ANIM_ALWAYS as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*a).nexttic = g.wi_stuff.bcnt + 1 as ::core::ffi::c_int + M_Random(g) % (*a).period;
        } else if (*a).type_0 as ::core::ffi::c_uint
            == ANIM_RANDOM as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*a).nexttic = g.wi_stuff.bcnt + 1 as ::core::ffi::c_int + (*a).data2 + M_Random(g) % (*a).data1;
        } else if (*a).type_0 as ::core::ffi::c_uint
            == ANIM_LEVEL as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*a).nexttic = g.wi_stuff.bcnt + 1 as ::core::ffi::c_int;
        }
        i += 1;
    }
}
pub unsafe fn WI_updateAnimatedBack(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    let mut a: *mut anim_t = ::core::ptr::null_mut::<anim_t>();
    if g.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        return;
    }
    if g.g_game.wminfo.epsd > 2 as ::core::ffi::c_int {
        return;
    }
    i = 0 as ::core::ffi::c_int;
    while i < g.wi_stuff.NUMANIMS[g.g_game.wminfo.epsd as usize] {
        a = g.wi_stuff.anims[g.g_game.wminfo.epsd as usize].as_mut_ptr().add(i as usize);
        if g.wi_stuff.bcnt == (*a).nexttic {
            match (*a).type_0 as ::core::ffi::c_uint {
                0 => {
                    (*a).ctr += 1;
                    if (*a).ctr >= (*a).nanims {
                        (*a).ctr = 0 as ::core::ffi::c_int;
                    }
                    (*a).nexttic = g.wi_stuff.bcnt + (*a).period;
                }
                1 => {
                    (*a).ctr += 1;
                    if (*a).ctr == (*a).nanims {
                        (*a).ctr = -(1 as ::core::ffi::c_int);
                        (*a).nexttic = g.wi_stuff.bcnt + (*a).data2 + M_Random(g) % (*a).data1;
                    } else {
                        (*a).nexttic = g.wi_stuff.bcnt + (*a).period;
                    }
                }
                2 => {
                    if !(g.wi_stuff.state as ::core::ffi::c_int == StatCount as ::core::ffi::c_int
                        && i == 7 as ::core::ffi::c_int)
                        && g.g_game.wminfo.next == (*a).data1
                    {
                        (*a).ctr += 1;
                        if (*a).ctr == (*a).nanims {
                            (*a).ctr -= 1;
                        }
                        (*a).nexttic = g.wi_stuff.bcnt + (*a).period;
                    }
                }
                _ => {}
            }
        }
        i += 1;
    }
}
pub unsafe fn WI_drawAnimatedBack(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    let mut a: *mut anim_t = ::core::ptr::null_mut::<anim_t>();
    if g.doomstat.gamemode as ::core::ffi::c_uint == commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        return;
    }
    if g.g_game.wminfo.epsd > 2 as ::core::ffi::c_int {
        return;
    }
    i = 0 as ::core::ffi::c_int;
    while i < g.wi_stuff.NUMANIMS[g.g_game.wminfo.epsd as usize] {
        a = g.wi_stuff.anims[g.g_game.wminfo.epsd as usize].as_mut_ptr().add(i as usize);
        if (*a).ctr >= 0 as ::core::ffi::c_int {
            V_DrawPatch(g, (*a).loc.x, (*a).loc.y, (*a).p[(*a).ctr as usize]);
        }
        i += 1;
    }
}
pub unsafe fn WI_drawNum(g: &mut GameState, 
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
    mut digits: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut fontwidth: ::core::ffi::c_int =
        patch_width(g, g.wi_stuff.num[0 as ::core::ffi::c_int as usize]);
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
        { let __a2 = g.wi_stuff.num[(n % 10 as ::core::ffi::c_int) as usize]; V_DrawPatch(g, x, y, __a2); };
        n /= 10 as ::core::ffi::c_int;
    }
    if neg != 0 {
        x -= 8 as ::core::ffi::c_int;
        { let __a2 = g.wi_stuff.wiminus; V_DrawPatch(g, x, y, __a2); };
    }
    return x;
}
pub unsafe fn WI_drawPercent(g: &mut GameState, 
    mut x: ::core::ffi::c_int,
    mut y: ::core::ffi::c_int,
    mut p_0: ::core::ffi::c_int,
) {
    if p_0 < 0 as ::core::ffi::c_int {
        return;
    }
    { let __a2 = g.wi_stuff.percent; V_DrawPatch(g, x, y, __a2); };
    WI_drawNum(g, x, y, p_0, -(1 as ::core::ffi::c_int));
}
pub unsafe fn WI_drawTime(g: &mut GameState, 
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
            x = WI_drawNum(g, x, y, n, 2 as ::core::ffi::c_int) - patch_width(g, g.wi_stuff.colon);
            div *= 60 as ::core::ffi::c_int;
            if div == 60 as ::core::ffi::c_int || t / div != 0 {
                { let __a2 = g.wi_stuff.colon; V_DrawPatch(g, x, y, __a2); };
            }
            if !(t / div != 0) {
                break;
            }
        }
    } else {
        { let __a0 = x - patch_width(g, g.wi_stuff.sucks); let __a2 = g.wi_stuff.sucks; V_DrawPatch(g, __a0, y, __a2); };
    };
}
pub unsafe fn WI_End(g: &mut GameState) {
    WI_loadUnloadData(g, false);
}
pub fn WI_initNoState(g: &mut GameState) {
    g.wi_stuff.state = NoState;
    g.wi_stuff.acceleratestage = 0 as ::core::ffi::c_int;
    g.wi_stuff.cnt = 10 as ::core::ffi::c_int;
}
pub unsafe fn WI_updateNoState(g: &mut GameState) {
    WI_updateAnimatedBack(g);
    g.wi_stuff.cnt -= 1;
    if g.wi_stuff.cnt == 0 {
        G_WorldDone(g);
    }
}
pub unsafe fn WI_initShowNextLoc(g: &mut GameState) {
    g.wi_stuff.state = ShowNextLoc;
    g.wi_stuff.acceleratestage = 0 as ::core::ffi::c_int;
    g.wi_stuff.cnt = SHOWNEXTLOCDELAY * TICRATE;
    WI_initAnimatedBack(g);
}
pub unsafe fn WI_updateShowNextLoc(g: &mut GameState) {
    WI_updateAnimatedBack(g);
    g.wi_stuff.cnt -= 1;
    if g.wi_stuff.cnt == 0 || g.wi_stuff.acceleratestage != 0 {
        WI_initNoState(g);
    } else {
        g.wi_stuff.snl_pointeron = ((g.wi_stuff.cnt & 31 as ::core::ffi::c_int) < 20 as ::core::ffi::c_int)
            as ::core::ffi::c_int as boolean;
    };
}
pub unsafe fn WI_drawShowNextLoc(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    let mut last: ::core::ffi::c_int = 0;
    WI_slamBackground(g);
    WI_drawAnimatedBack(g);
    if g.doomstat.gamemode as ::core::ffi::c_uint != commercial as ::core::ffi::c_int as ::core::ffi::c_uint {
        if g.g_game.wminfo.epsd > 2 as ::core::ffi::c_int {
            WI_drawEL(g);
            return;
        }
        last = if g.g_game.wminfo.last == 8 as ::core::ffi::c_int {
            g.g_game.wminfo.next - 1 as ::core::ffi::c_int
        } else {
            g.g_game.wminfo.last
        };
        i = 0 as ::core::ffi::c_int;
        while i <= last {
            { let __a1 = g.wi_stuff.splat; WI_drawOnLnode(g, i, &__a1); };
            i += 1;
        }
        if g.g_game.wminfo.didsecret != 0 {
            { let __a1 = g.wi_stuff.splat; WI_drawOnLnode(g, 8 as ::core::ffi::c_int, &__a1); };
        }
        if g.wi_stuff.snl_pointeron != 0 {
            { let __a0 = g.g_game.wminfo.next; let __a1 = g.wi_stuff.yah; WI_drawOnLnode(g, __a0, &__a1); };
        }
    }
    if g.doomstat.gamemode as ::core::ffi::c_uint != commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        || g.g_game.wminfo.next != 30 as ::core::ffi::c_int
    {
        WI_drawEL(g);
    }
}
pub unsafe fn WI_drawNoState(g: &mut GameState) {
    g.wi_stuff.snl_pointeron = true_0 as boolean;
    WI_drawShowNextLoc(g);
}
pub fn WI_fragSum(g: &mut GameState, mut playernum: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut frags_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if g.g_game.playeringame[i as usize] != 0 && i != playernum {
            frags_0 += g.g_game.wminfo.plyr[playernum as usize].frags[i as usize];
        }
        i += 1;
    }
    frags_0 -= g.g_game.wminfo.plyr[playernum as usize].frags[playernum as usize];
    return frags_0;
}
pub unsafe fn WI_initDeathmatchStats(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    g.wi_stuff.state = StatCount;
    g.wi_stuff.acceleratestage = 0 as ::core::ffi::c_int;
    g.wi_stuff.dm_state = 1 as ::core::ffi::c_int;
    g.wi_stuff.cnt_pause = TICRATE;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if g.g_game.playeringame[i as usize] != 0 {
            j = 0 as ::core::ffi::c_int;
            while j < MAXPLAYERS {
                if g.g_game.playeringame[j as usize] != 0 {
                    g.wi_stuff.dm_frags[i as usize][j as usize] = 0 as ::core::ffi::c_int;
                }
                j += 1;
            }
            g.wi_stuff.dm_totals[i as usize] = 0 as ::core::ffi::c_int;
        }
        i += 1;
    }
    WI_initAnimatedBack(g);
}
pub unsafe fn WI_updateDeathmatchStats(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut stillticking: boolean = 0;
    WI_updateAnimatedBack(g);
    if g.wi_stuff.acceleratestage != 0 && g.wi_stuff.dm_state != 4 as ::core::ffi::c_int {
        g.wi_stuff.acceleratestage = 0 as ::core::ffi::c_int;
        i = 0 as ::core::ffi::c_int;
        while i < MAXPLAYERS {
            if g.g_game.playeringame[i as usize] != 0 {
                j = 0 as ::core::ffi::c_int;
                while j < MAXPLAYERS {
                    if g.g_game.playeringame[j as usize] != 0 {
                        g.wi_stuff.dm_frags[i as usize][j as usize] =
                            g.g_game.wminfo.plyr[i as usize].frags[j as usize];
                    }
                    j += 1;
                }
                g.wi_stuff.dm_totals[i as usize] = WI_fragSum(g, i);
            }
            i += 1;
        }
        S_StartSound(g, 
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            sfx_barexp as ::core::ffi::c_int,
        );
        g.wi_stuff.dm_state = 4 as ::core::ffi::c_int;
    }
    if g.wi_stuff.dm_state == 2 as ::core::ffi::c_int {
        if g.wi_stuff.bcnt & 3 as ::core::ffi::c_int == 0 {
            S_StartSound(g, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_pistol as ::core::ffi::c_int,
            );
        }
        stillticking = false_0 as boolean;
        i = 0 as ::core::ffi::c_int;
        while i < MAXPLAYERS {
            if g.g_game.playeringame[i as usize] != 0 {
                j = 0 as ::core::ffi::c_int;
                while j < MAXPLAYERS {
                    if g.g_game.playeringame[j as usize] != 0
                        && g.wi_stuff.dm_frags[i as usize][j as usize]
                            != g.g_game.wminfo.plyr[i as usize].frags[j as usize]
                    {
                        if g.g_game.wminfo.plyr[i as usize].frags[j as usize] < 0 as ::core::ffi::c_int {
                            g.wi_stuff.dm_frags[i as usize][j as usize] -= 1;
                        } else {
                            g.wi_stuff.dm_frags[i as usize][j as usize] += 1;
                        }
                        if g.wi_stuff.dm_frags[i as usize][j as usize] > 99 as ::core::ffi::c_int {
                            g.wi_stuff.dm_frags[i as usize][j as usize] = 99 as ::core::ffi::c_int;
                        }
                        if g.wi_stuff.dm_frags[i as usize][j as usize] < -(99 as ::core::ffi::c_int) {
                            g.wi_stuff.dm_frags[i as usize][j as usize] = -(99 as ::core::ffi::c_int);
                        }
                        stillticking = true_0 as boolean;
                    }
                    j += 1;
                }
                g.wi_stuff.dm_totals[i as usize] = WI_fragSum(g, i);
                if g.wi_stuff.dm_totals[i as usize] > 99 as ::core::ffi::c_int {
                    g.wi_stuff.dm_totals[i as usize] = 99 as ::core::ffi::c_int;
                }
                if g.wi_stuff.dm_totals[i as usize] < -(99 as ::core::ffi::c_int) {
                    g.wi_stuff.dm_totals[i as usize] = -(99 as ::core::ffi::c_int);
                }
            }
            i += 1;
        }
        if stillticking == 0 {
            S_StartSound(g, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_barexp as ::core::ffi::c_int,
            );
            g.wi_stuff.dm_state += 1;
        }
    } else if g.wi_stuff.dm_state == 4 as ::core::ffi::c_int {
        if g.wi_stuff.acceleratestage != 0 {
            S_StartSound(g, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_slop as ::core::ffi::c_int,
            );
            if g.doomstat.gamemode as ::core::ffi::c_uint
                == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                WI_initNoState(g);
            } else {
                WI_initShowNextLoc(g);
            }
        }
    } else if g.wi_stuff.dm_state & 1 as ::core::ffi::c_int != 0 {
        g.wi_stuff.cnt_pause -= 1;
        if g.wi_stuff.cnt_pause == 0 {
            g.wi_stuff.dm_state += 1;
            g.wi_stuff.cnt_pause = TICRATE;
        }
    }
}
pub unsafe fn WI_drawDeathmatchStats(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut w: ::core::ffi::c_int = 0;
    WI_slamBackground(g);
    WI_drawAnimatedBack(g);
    WI_drawLF(g);
    { let __a0 = DM_TOTALSX - patch_width(g, g.wi_stuff.total) / 2 as ::core::ffi::c_int; let __a2 = g.wi_stuff.total; V_DrawPatch(g, __a0, DM_MATRIXY - WI_SPACINGY + 10 as ::core::ffi::c_int, __a2); };
    { let __a2 = g.wi_stuff.killers; V_DrawPatch(g, DM_KILLERSX, DM_KILLERSY, __a2); };
    { let __a2 = g.wi_stuff.victims; V_DrawPatch(g, DM_VICTIMSX, DM_VICTIMSY, __a2); };
    x = DM_MATRIXX + DM_SPACINGX;
    y = DM_MATRIXY;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if g.g_game.playeringame[i as usize] != 0 {
            V_DrawPatch(g, 
                x - patch_width(g, g.wi_stuff.p[i as usize]) / 2 as ::core::ffi::c_int,
                DM_MATRIXY - WI_SPACINGY,
                g.wi_stuff.p[i as usize],
            );
            V_DrawPatch(g, 
                DM_MATRIXX - patch_width(g, g.wi_stuff.p[i as usize]) / 2 as ::core::ffi::c_int,
                y,
                g.wi_stuff.p[i as usize],
            );
            if i == g.wi_stuff.me {
                { let __a0 = x - patch_width(g, g.wi_stuff.p[i as usize]) / 2 as ::core::ffi::c_int; let __a2 = g.wi_stuff.bstar; V_DrawPatch(g, __a0, DM_MATRIXY - WI_SPACINGY, __a2); };
                { let __a0 = DM_MATRIXX
                        - patch_width(g, g.wi_stuff.p[i as usize]) / 2 as ::core::ffi::c_int; let __a2 = g.wi_stuff.star; V_DrawPatch(g, __a0, y, __a2); };
            }
        }
        x += DM_SPACINGX;
        y += WI_SPACINGY;
        i += 1;
    }
    y = DM_MATRIXY + 10 as ::core::ffi::c_int;
    w = patch_width(g, g.wi_stuff.num[0 as ::core::ffi::c_int as usize]);
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        x = DM_MATRIXX + DM_SPACINGX;
        if g.g_game.playeringame[i as usize] != 0 {
            j = 0 as ::core::ffi::c_int;
            while j < MAXPLAYERS {
                if g.g_game.playeringame[j as usize] != 0 {
                    { let __a2 = g.wi_stuff.dm_frags[i as usize][j as usize]; WI_drawNum(g, x + w, y, __a2, 2 as ::core::ffi::c_int); };
                }
                x += DM_SPACINGX;
                j += 1;
            }
            { let __a2 = g.wi_stuff.dm_totals[i as usize]; WI_drawNum(g, DM_TOTALSX + w, y, __a2, 2 as ::core::ffi::c_int); };
        }
        y += WI_SPACINGY;
        i += 1;
    }
}
pub unsafe fn WI_initNetgameStats(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    g.wi_stuff.state = StatCount;
    g.wi_stuff.acceleratestage = 0 as ::core::ffi::c_int;
    g.wi_stuff.ng_state = 1 as ::core::ffi::c_int;
    g.wi_stuff.cnt_pause = TICRATE;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if !(g.g_game.playeringame[i as usize] == 0) {
            g.wi_stuff.cnt_frags[i as usize] = 0 as ::core::ffi::c_int;
            g.wi_stuff.cnt_secret[i as usize] = g.wi_stuff.cnt_frags[i as usize];
            g.wi_stuff.cnt_items[i as usize] = g.wi_stuff.cnt_secret[i as usize];
            g.wi_stuff.cnt_kills[i as usize] = g.wi_stuff.cnt_items[i as usize];
            g.wi_stuff.dofrags += WI_fragSum(g, i);
        }
        i += 1;
    }
    g.wi_stuff.dofrags = (g.wi_stuff.dofrags != 0) as ::core::ffi::c_int;
    WI_initAnimatedBack(g);
}
pub unsafe fn WI_updateNetgameStats(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    let mut fsum: ::core::ffi::c_int = 0;
    let mut stillticking: boolean = 0;
    WI_updateAnimatedBack(g);
    if g.wi_stuff.acceleratestage != 0 && g.wi_stuff.ng_state != 10 as ::core::ffi::c_int {
        g.wi_stuff.acceleratestage = 0 as ::core::ffi::c_int;
        i = 0 as ::core::ffi::c_int;
        while i < MAXPLAYERS {
            if !(g.g_game.playeringame[i as usize] == 0) {
                g.wi_stuff.cnt_kills[i as usize] =
                    g.g_game.wminfo.plyr[i as usize].skills * 100 as ::core::ffi::c_int / g.g_game.wminfo.maxkills;
                g.wi_stuff.cnt_items[i as usize] =
                    g.g_game.wminfo.plyr[i as usize].sitems * 100 as ::core::ffi::c_int / g.g_game.wminfo.maxitems;
                g.wi_stuff.cnt_secret[i as usize] = g.g_game.wminfo.plyr[i as usize].ssecret
                    * 100 as ::core::ffi::c_int
                    / g.g_game.wminfo.maxsecret;
                if g.wi_stuff.dofrags != 0 {
                    g.wi_stuff.cnt_frags[i as usize] = WI_fragSum(g, i);
                }
            }
            i += 1;
        }
        S_StartSound(g, 
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            sfx_barexp as ::core::ffi::c_int,
        );
        g.wi_stuff.ng_state = 10 as ::core::ffi::c_int;
    }
    if g.wi_stuff.ng_state == 2 as ::core::ffi::c_int {
        if g.wi_stuff.bcnt & 3 as ::core::ffi::c_int == 0 {
            S_StartSound(g, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_pistol as ::core::ffi::c_int,
            );
        }
        stillticking = false_0 as boolean;
        i = 0 as ::core::ffi::c_int;
        while i < MAXPLAYERS {
            if !(g.g_game.playeringame[i as usize] == 0) {
                g.wi_stuff.cnt_kills[i as usize] += 2 as ::core::ffi::c_int;
                if g.wi_stuff.cnt_kills[i as usize]
                    >= g.g_game.wminfo.plyr[i as usize].skills * 100 as ::core::ffi::c_int
                        / g.g_game.wminfo.maxkills
                {
                    g.wi_stuff.cnt_kills[i as usize] = g.g_game.wminfo.plyr[i as usize].skills
                        * 100 as ::core::ffi::c_int
                        / g.g_game.wminfo.maxkills;
                } else {
                    stillticking = true_0 as boolean;
                }
            }
            i += 1;
        }
        if stillticking == 0 {
            S_StartSound(g, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_barexp as ::core::ffi::c_int,
            );
            g.wi_stuff.ng_state += 1;
        }
    } else if g.wi_stuff.ng_state == 4 as ::core::ffi::c_int {
        if g.wi_stuff.bcnt & 3 as ::core::ffi::c_int == 0 {
            S_StartSound(g, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_pistol as ::core::ffi::c_int,
            );
        }
        stillticking = false_0 as boolean;
        i = 0 as ::core::ffi::c_int;
        while i < MAXPLAYERS {
            if !(g.g_game.playeringame[i as usize] == 0) {
                g.wi_stuff.cnt_items[i as usize] += 2 as ::core::ffi::c_int;
                if g.wi_stuff.cnt_items[i as usize]
                    >= g.g_game.wminfo.plyr[i as usize].sitems * 100 as ::core::ffi::c_int
                        / g.g_game.wminfo.maxitems
                {
                    g.wi_stuff.cnt_items[i as usize] = g.g_game.wminfo.plyr[i as usize].sitems
                        * 100 as ::core::ffi::c_int
                        / g.g_game.wminfo.maxitems;
                } else {
                    stillticking = true_0 as boolean;
                }
            }
            i += 1;
        }
        if stillticking == 0 {
            S_StartSound(g, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_barexp as ::core::ffi::c_int,
            );
            g.wi_stuff.ng_state += 1;
        }
    } else if g.wi_stuff.ng_state == 6 as ::core::ffi::c_int {
        if g.wi_stuff.bcnt & 3 as ::core::ffi::c_int == 0 {
            S_StartSound(g, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_pistol as ::core::ffi::c_int,
            );
        }
        stillticking = false_0 as boolean;
        i = 0 as ::core::ffi::c_int;
        while i < MAXPLAYERS {
            if !(g.g_game.playeringame[i as usize] == 0) {
                g.wi_stuff.cnt_secret[i as usize] += 2 as ::core::ffi::c_int;
                if g.wi_stuff.cnt_secret[i as usize]
                    >= g.g_game.wminfo.plyr[i as usize].ssecret * 100 as ::core::ffi::c_int
                        / g.g_game.wminfo.maxsecret
                {
                    g.wi_stuff.cnt_secret[i as usize] = g.g_game.wminfo.plyr[i as usize].ssecret
                        * 100 as ::core::ffi::c_int
                        / g.g_game.wminfo.maxsecret;
                } else {
                    stillticking = true_0 as boolean;
                }
            }
            i += 1;
        }
        if stillticking == 0 {
            S_StartSound(g, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_barexp as ::core::ffi::c_int,
            );
            g.wi_stuff.ng_state += 1 as ::core::ffi::c_int
                + 2 as ::core::ffi::c_int * (g.wi_stuff.dofrags == 0) as ::core::ffi::c_int;
        }
    } else if g.wi_stuff.ng_state == 8 as ::core::ffi::c_int {
        if g.wi_stuff.bcnt & 3 as ::core::ffi::c_int == 0 {
            S_StartSound(g, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_pistol as ::core::ffi::c_int,
            );
        }
        stillticking = false_0 as boolean;
        i = 0 as ::core::ffi::c_int;
        while i < MAXPLAYERS {
            if !(g.g_game.playeringame[i as usize] == 0) {
                g.wi_stuff.cnt_frags[i as usize] += 1 as ::core::ffi::c_int;
                fsum = WI_fragSum(g, i);
                if g.wi_stuff.cnt_frags[i as usize] >= fsum {
                    g.wi_stuff.cnt_frags[i as usize] = fsum;
                } else {
                    stillticking = true_0 as boolean;
                }
            }
            i += 1;
        }
        if stillticking == 0 {
            S_StartSound(g, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_pldeth as ::core::ffi::c_int,
            );
            g.wi_stuff.ng_state += 1;
        }
    } else if g.wi_stuff.ng_state == 10 as ::core::ffi::c_int {
        if g.wi_stuff.acceleratestage != 0 {
            S_StartSound(g, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_sgcock as ::core::ffi::c_int,
            );
            if g.doomstat.gamemode as ::core::ffi::c_uint
                == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                WI_initNoState(g);
            } else {
                WI_initShowNextLoc(g);
            }
        }
    } else if g.wi_stuff.ng_state & 1 as ::core::ffi::c_int != 0 {
        g.wi_stuff.cnt_pause -= 1;
        if g.wi_stuff.cnt_pause == 0 {
            g.wi_stuff.ng_state += 1;
            g.wi_stuff.cnt_pause = TICRATE;
        }
    }
}
pub unsafe fn WI_drawNetgameStats(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_int = 0;
    let mut y: ::core::ffi::c_int = 0;
    let mut pwidth: ::core::ffi::c_int = patch_width(g, g.wi_stuff.percent);
    WI_slamBackground(g);
    WI_drawAnimatedBack(g);
    WI_drawLF(g);
    { let __a0 = 32 as ::core::ffi::c_int
            + patch_width(g, g.wi_stuff.star) / 2 as ::core::ffi::c_int
            + 32 as ::core::ffi::c_int * (g.wi_stuff.dofrags == 0) as ::core::ffi::c_int
            + NG_SPACINGX
            - patch_width(g, g.wi_stuff.kills); let __a2 = g.wi_stuff.kills; V_DrawPatch(g, __a0, NG_STATSY, __a2); };
    { let __a0 = 32 as ::core::ffi::c_int
            + patch_width(g, g.wi_stuff.star) / 2 as ::core::ffi::c_int
            + 32 as ::core::ffi::c_int * (g.wi_stuff.dofrags == 0) as ::core::ffi::c_int
            + 2 as ::core::ffi::c_int * NG_SPACINGX
            - patch_width(g, g.wi_stuff.items); let __a2 = g.wi_stuff.items; V_DrawPatch(g, __a0, NG_STATSY, __a2); };
    { let __a0 = 32 as ::core::ffi::c_int
            + patch_width(g, g.wi_stuff.star) / 2 as ::core::ffi::c_int
            + 32 as ::core::ffi::c_int * (g.wi_stuff.dofrags == 0) as ::core::ffi::c_int
            + 3 as ::core::ffi::c_int * NG_SPACINGX
            - patch_width(g, g.wi_stuff.secret); let __a2 = g.wi_stuff.secret; V_DrawPatch(g, __a0, NG_STATSY, __a2); };
    if g.wi_stuff.dofrags != 0 {
        { let __a0 = 32 as ::core::ffi::c_int
                + patch_width(g, g.wi_stuff.star) / 2 as ::core::ffi::c_int
                + 32 as ::core::ffi::c_int * (g.wi_stuff.dofrags == 0) as ::core::ffi::c_int
                + 4 as ::core::ffi::c_int * NG_SPACINGX
                - patch_width(g, g.wi_stuff.frags); let __a2 = g.wi_stuff.frags; V_DrawPatch(g, __a0, NG_STATSY, __a2); };
    }
    y = NG_STATSY + patch_height(g, g.wi_stuff.kills);
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if !(g.g_game.playeringame[i as usize] == 0) {
            x = 32 as ::core::ffi::c_int
                + patch_width(g, g.wi_stuff.star) / 2 as ::core::ffi::c_int
                + 32 as ::core::ffi::c_int * (g.wi_stuff.dofrags == 0) as ::core::ffi::c_int;
            V_DrawPatch(g, 
                x - patch_width(g, g.wi_stuff.p[i as usize]),
                y,
                g.wi_stuff.p[i as usize],
            );
            if i == g.wi_stuff.me {
                { let __a0 = x - patch_width(g, g.wi_stuff.p[i as usize]); let __a2 = g.wi_stuff.star; V_DrawPatch(g, __a0, y, __a2); };
            }
            x += NG_SPACINGX;
            { let __a2 = g.wi_stuff.cnt_kills[i as usize]; WI_drawPercent(g, x - pwidth, y + 10 as ::core::ffi::c_int, __a2); };
            x += NG_SPACINGX;
            { let __a2 = g.wi_stuff.cnt_items[i as usize]; WI_drawPercent(g, x - pwidth, y + 10 as ::core::ffi::c_int, __a2); };
            x += NG_SPACINGX;
            { let __a2 = g.wi_stuff.cnt_secret[i as usize]; WI_drawPercent(g, x - pwidth, y + 10 as ::core::ffi::c_int, __a2); };
            x += NG_SPACINGX;
            if g.wi_stuff.dofrags != 0 {
                { let __a2 = g.wi_stuff.cnt_frags[i as usize]; WI_drawNum(g, x, y + 10 as ::core::ffi::c_int, __a2, -(1 as ::core::ffi::c_int)); };
            }
            y += WI_SPACINGY;
        }
        i += 1;
    }
}
pub unsafe fn WI_initStats(g: &mut GameState) {
    g.wi_stuff.state = StatCount;
    g.wi_stuff.acceleratestage = 0 as ::core::ffi::c_int;
    g.wi_stuff.sp_state = 1 as ::core::ffi::c_int;
    g.wi_stuff.cnt_secret[0 as ::core::ffi::c_int as usize] = -(1 as ::core::ffi::c_int);
    g.wi_stuff.cnt_items[0 as ::core::ffi::c_int as usize] = g.wi_stuff.cnt_secret[0 as ::core::ffi::c_int as usize];
    g.wi_stuff.cnt_kills[0 as ::core::ffi::c_int as usize] = g.wi_stuff.cnt_items[0 as ::core::ffi::c_int as usize];
    g.wi_stuff.cnt_par = -(1 as ::core::ffi::c_int);
    g.wi_stuff.cnt_time = g.wi_stuff.cnt_par;
    g.wi_stuff.cnt_pause = TICRATE;
    WI_initAnimatedBack(g);
}
pub unsafe fn WI_updateStats(g: &mut GameState) {
    WI_updateAnimatedBack(g);
    if g.wi_stuff.acceleratestage != 0 && g.wi_stuff.sp_state != 10 as ::core::ffi::c_int {
        g.wi_stuff.acceleratestage = 0 as ::core::ffi::c_int;
        g.wi_stuff.cnt_kills[0 as ::core::ffi::c_int as usize] =
            g.g_game.wminfo.plyr[g.wi_stuff.me as usize].skills * 100 as ::core::ffi::c_int / g.g_game.wminfo.maxkills;
        g.wi_stuff.cnt_items[0 as ::core::ffi::c_int as usize] =
            g.g_game.wminfo.plyr[g.wi_stuff.me as usize].sitems * 100 as ::core::ffi::c_int / g.g_game.wminfo.maxitems;
        g.wi_stuff.cnt_secret[0 as ::core::ffi::c_int as usize] =
            g.g_game.wminfo.plyr[g.wi_stuff.me as usize].ssecret * 100 as ::core::ffi::c_int / g.g_game.wminfo.maxsecret;
        g.wi_stuff.cnt_time = g.g_game.wminfo.plyr[g.wi_stuff.me as usize].stime / TICRATE;
        g.wi_stuff.cnt_par = g.g_game.wminfo.partime / TICRATE;
        S_StartSound(g, 
            ::core::ptr::null_mut::<::core::ffi::c_void>(),
            sfx_barexp as ::core::ffi::c_int,
        );
        g.wi_stuff.sp_state = 10 as ::core::ffi::c_int;
    }
    if g.wi_stuff.sp_state == 2 as ::core::ffi::c_int {
        g.wi_stuff.cnt_kills[0 as ::core::ffi::c_int as usize] += 2 as ::core::ffi::c_int;
        if g.wi_stuff.bcnt & 3 as ::core::ffi::c_int == 0 {
            S_StartSound(g, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_pistol as ::core::ffi::c_int,
            );
        }
        if g.wi_stuff.cnt_kills[0 as ::core::ffi::c_int as usize]
            >= g.g_game.wminfo.plyr[g.wi_stuff.me as usize].skills * 100 as ::core::ffi::c_int / g.g_game.wminfo.maxkills
        {
            g.wi_stuff.cnt_kills[0 as ::core::ffi::c_int as usize] =
                g.g_game.wminfo.plyr[g.wi_stuff.me as usize].skills * 100 as ::core::ffi::c_int / g.g_game.wminfo.maxkills;
            S_StartSound(g, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_barexp as ::core::ffi::c_int,
            );
            g.wi_stuff.sp_state += 1;
        }
    } else if g.wi_stuff.sp_state == 4 as ::core::ffi::c_int {
        g.wi_stuff.cnt_items[0 as ::core::ffi::c_int as usize] += 2 as ::core::ffi::c_int;
        if g.wi_stuff.bcnt & 3 as ::core::ffi::c_int == 0 {
            S_StartSound(g, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_pistol as ::core::ffi::c_int,
            );
        }
        if g.wi_stuff.cnt_items[0 as ::core::ffi::c_int as usize]
            >= g.g_game.wminfo.plyr[g.wi_stuff.me as usize].sitems * 100 as ::core::ffi::c_int / g.g_game.wminfo.maxitems
        {
            g.wi_stuff.cnt_items[0 as ::core::ffi::c_int as usize] =
                g.g_game.wminfo.plyr[g.wi_stuff.me as usize].sitems * 100 as ::core::ffi::c_int / g.g_game.wminfo.maxitems;
            S_StartSound(g, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_barexp as ::core::ffi::c_int,
            );
            g.wi_stuff.sp_state += 1;
        }
    } else if g.wi_stuff.sp_state == 6 as ::core::ffi::c_int {
        g.wi_stuff.cnt_secret[0 as ::core::ffi::c_int as usize] += 2 as ::core::ffi::c_int;
        if g.wi_stuff.bcnt & 3 as ::core::ffi::c_int == 0 {
            S_StartSound(g, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_pistol as ::core::ffi::c_int,
            );
        }
        if g.wi_stuff.cnt_secret[0 as ::core::ffi::c_int as usize]
            >= g.g_game.wminfo.plyr[g.wi_stuff.me as usize].ssecret * 100 as ::core::ffi::c_int / g.g_game.wminfo.maxsecret
        {
            g.wi_stuff.cnt_secret[0 as ::core::ffi::c_int as usize] =
                g.g_game.wminfo.plyr[g.wi_stuff.me as usize].ssecret * 100 as ::core::ffi::c_int / g.g_game.wminfo.maxsecret;
            S_StartSound(g, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_barexp as ::core::ffi::c_int,
            );
            g.wi_stuff.sp_state += 1;
        }
    } else if g.wi_stuff.sp_state == 8 as ::core::ffi::c_int {
        if g.wi_stuff.bcnt & 3 as ::core::ffi::c_int == 0 {
            S_StartSound(g, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_pistol as ::core::ffi::c_int,
            );
        }
        g.wi_stuff.cnt_time += 3 as ::core::ffi::c_int;
        if g.wi_stuff.cnt_time >= g.g_game.wminfo.plyr[g.wi_stuff.me as usize].stime / TICRATE {
            g.wi_stuff.cnt_time = g.g_game.wminfo.plyr[g.wi_stuff.me as usize].stime / TICRATE;
        }
        g.wi_stuff.cnt_par += 3 as ::core::ffi::c_int;
        if g.wi_stuff.cnt_par >= g.g_game.wminfo.partime / TICRATE {
            g.wi_stuff.cnt_par = g.g_game.wminfo.partime / TICRATE;
            if g.wi_stuff.cnt_time >= g.g_game.wminfo.plyr[g.wi_stuff.me as usize].stime / TICRATE {
                S_StartSound(g, 
                    ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    sfx_barexp as ::core::ffi::c_int,
                );
                g.wi_stuff.sp_state += 1;
            }
        }
    } else if g.wi_stuff.sp_state == 10 as ::core::ffi::c_int {
        if g.wi_stuff.acceleratestage != 0 {
            S_StartSound(g, 
                ::core::ptr::null_mut::<::core::ffi::c_void>(),
                sfx_sgcock as ::core::ffi::c_int,
            );
            if g.doomstat.gamemode as ::core::ffi::c_uint
                == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                WI_initNoState(g);
            } else {
                WI_initShowNextLoc(g);
            }
        }
    } else if g.wi_stuff.sp_state & 1 as ::core::ffi::c_int != 0 {
        g.wi_stuff.cnt_pause -= 1;
        if g.wi_stuff.cnt_pause == 0 {
            g.wi_stuff.sp_state += 1;
            g.wi_stuff.cnt_pause = TICRATE;
        }
    }
}
pub unsafe fn WI_drawStats(g: &mut GameState) {
    let mut lh: ::core::ffi::c_int = 0;
    lh = 3 as ::core::ffi::c_int
        * patch_height(g, g.wi_stuff.num[0 as ::core::ffi::c_int as usize])
        / 2 as ::core::ffi::c_int;
    WI_slamBackground(g);
    WI_drawAnimatedBack(g);
    WI_drawLF(g);
    { let __a2 = g.wi_stuff.kills; V_DrawPatch(g, SP_STATSX, SP_STATSY, __a2); };
    { let __a2 = g.wi_stuff.cnt_kills[0 as ::core::ffi::c_int as usize]; WI_drawPercent(g, SCREENWIDTH - SP_STATSX, SP_STATSY, __a2); };
    { let __a2 = g.wi_stuff.items; V_DrawPatch(g, SP_STATSX, SP_STATSY + lh, __a2); };
    { let __a2 = g.wi_stuff.cnt_items[0 as ::core::ffi::c_int as usize]; WI_drawPercent(g, SCREENWIDTH - SP_STATSX, SP_STATSY + lh, __a2); };
    { let __a2 = g.wi_stuff.sp_secret; V_DrawPatch(g, SP_STATSX, SP_STATSY + 2 as ::core::ffi::c_int * lh, __a2); };
    { let __a2 = g.wi_stuff.cnt_secret[0 as ::core::ffi::c_int as usize]; WI_drawPercent(g, SCREENWIDTH - SP_STATSX, SP_STATSY + 2 as ::core::ffi::c_int * lh, __a2); };
    { let __a2 = g.wi_stuff.timepatch; V_DrawPatch(g, SP_TIMEX, SP_TIMEY, __a2); };
    { let __a2 = g.wi_stuff.cnt_time; WI_drawTime(g, SCREENWIDTH / 2 as ::core::ffi::c_int - SP_TIMEX, SP_TIMEY, __a2); };
    if g.g_game.wminfo.epsd < 3 as ::core::ffi::c_int {
        { let __a2 = g.wi_stuff.par; V_DrawPatch(g, SCREENWIDTH / 2 as ::core::ffi::c_int + SP_TIMEX, SP_TIMEY, __a2); };
        { let __a2 = g.wi_stuff.cnt_par; WI_drawTime(g, SCREENWIDTH - SP_TIMEX, SP_TIMEY, __a2); };
    }
}
pub unsafe fn WI_checkForAccelerate(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    let mut player: *mut player_t = ::core::ptr::null_mut::<player_t>();
    i = 0 as ::core::ffi::c_int;
    player = &raw mut g.g_game.players as *mut player_t;
    while i < MAXPLAYERS {
        if g.g_game.playeringame[i as usize] != 0 {
            if (*player).cmd.buttons as ::core::ffi::c_int & BT_ATTACK as ::core::ffi::c_int != 0 {
                if (*player).attackdown == 0 {
                    g.wi_stuff.acceleratestage = 1 as ::core::ffi::c_int;
                }
                (*player).attackdown = true_0;
            } else {
                (*player).attackdown = false_0;
            }
            if (*player).cmd.buttons as ::core::ffi::c_int & BT_USE as ::core::ffi::c_int != 0 {
                if (*player).usedown == 0 {
                    g.wi_stuff.acceleratestage = 1 as ::core::ffi::c_int;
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
pub unsafe fn WI_Ticker(g: &mut GameState) {
    g.wi_stuff.bcnt += 1;
    if g.wi_stuff.bcnt == 1 as ::core::ffi::c_int {
        if g.doomstat.gamemode as ::core::ffi::c_uint
            == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            S_ChangeMusic(g, mus_dm2int as ::core::ffi::c_int, true_0);
        } else {
            S_ChangeMusic(g, mus_inter as ::core::ffi::c_int, true_0);
        }
    }
    WI_checkForAccelerate(g);
    match g.wi_stuff.state as ::core::ffi::c_int {
        0 => {
            if g.g_game.deathmatch != 0 {
                WI_updateDeathmatchStats(g);
            } else if g.g_game.netgame != 0 {
                WI_updateNetgameStats(g);
            } else {
                WI_updateStats(g);
            }
        }
        1 => {
            WI_updateShowNextLoc(g);
        }
        -1 => {
            WI_updateNoState(g);
        }
        _ => {}
    };
}
fn wi_patch(g: &mut GameState, load: bool, name: &str) -> PatchH {
    if load {
        W_Patch(g, name)
    } else {
        W_ReleaseLumpName(g, name);
        PatchH::NONE
    }
}
/// Loads (`load`) or releases the intermission patches.
fn WI_loadUnloadData(g: &mut GameState, load: bool) {
    if g.doomstat.gamemode == commercial {
        for i in 0..g.wi_stuff.NUMCMAPS {
            let name_s: String = ::std::format!("CWILV{:02}", i);
            let p = wi_patch(g, load, &name_s);
            g.wi_stuff.lnames[i as usize] = p;
        }
    } else {
        for i in 0..NUMMAPS {
            let name_s: String = ::std::format!("WILV{}{}", g.g_game.wminfo.epsd, i);
            let p = wi_patch(g, load, &name_s);
            g.wi_stuff.lnames[i as usize] = p;
        }
        g.wi_stuff.yah[0] = wi_patch(g, load, "WIURH0");
        g.wi_stuff.yah[1] = wi_patch(g, load, "WIURH1");
        g.wi_stuff.splat[0] = wi_patch(g, load, "WISPLAT");
        if g.g_game.wminfo.epsd < 3 {
            let e = g.g_game.wminfo.epsd as usize;
            for j in 0..g.wi_stuff.NUMANIMS[e] as usize {
                for i in 0..g.wi_stuff.anims[e][j].nanims as usize {
                    if e != 1 || j != 8 {
                        let name_s: String = ::std::format!("WIA{}{:02}{:02}", e, j, i);
                        let p = wi_patch(g, load, &name_s);
                        g.wi_stuff.anims[e][j].p[i] = p;
                    } else {
                        g.wi_stuff.anims[e][j].p[i] = g.wi_stuff.anims[1][4].p[i];
                    }
                }
            }
        }
    }
    g.wi_stuff.wiminus = wi_patch(g, load, "WIMINUS");
    for i in 0..10usize {
        let name_s: String = ::std::format!("WINUM{}", i);
        g.wi_stuff.num[i] = wi_patch(g, load, &name_s);
    }
    g.wi_stuff.percent = wi_patch(g, load, "WIPCNT");
    g.wi_stuff.finished = wi_patch(g, load, "WIF");
    g.wi_stuff.entering = wi_patch(g, load, "WIENTER");
    g.wi_stuff.kills = wi_patch(g, load, "WIOSTK");
    g.wi_stuff.secret = wi_patch(g, load, "WIOSTS");
    g.wi_stuff.sp_secret = wi_patch(g, load, "WISCRT2");
    let items = if W_CheckNumForName(g, "WIOBJ") >= 0 && g.g_game.netgame != 0 && g.g_game.deathmatch == 0 { "WIOBJ" } else { "WIOSTI" };
    g.wi_stuff.items = wi_patch(g, load, items);
    g.wi_stuff.frags = wi_patch(g, load, "WIFRGS");
    g.wi_stuff.colon = wi_patch(g, load, "WICOLON");
    g.wi_stuff.timepatch = wi_patch(g, load, "WITIME");
    g.wi_stuff.sucks = wi_patch(g, load, "WISUCKS");
    g.wi_stuff.par = wi_patch(g, load, "WIPAR");
    g.wi_stuff.killers = wi_patch(g, load, "WIKILRS");
    g.wi_stuff.victims = wi_patch(g, load, "WIVCTMS");
    g.wi_stuff.total = wi_patch(g, load, "WIMSTT");
    for i in 0..MAXPLAYERS as usize {
        let name_s: String = ::std::format!("STPB{}", i);
        g.wi_stuff.p[i] = wi_patch(g, load, &name_s);
        let name_s: String = ::std::format!("WIBP{}", i + 1);
        g.wi_stuff.bp[i] = wi_patch(g, load, &name_s);
    }
    let name_s: String = if g.doomstat.gamemode == commercial || (g.doomstat.gamemode == retail && g.g_game.wminfo.epsd == 3) {
        ::std::string::String::from("INTERPIC")
    } else {
        ::std::format!("WIMAP{}", g.g_game.wminfo.epsd)
    };
    g.wi_stuff.background = wi_patch(g, load, &name_s);
}
pub fn WI_loadData(g: &mut GameState) {
    let n = if g.doomstat.gamemode == commercial { 32 } else { NUMMAPS };
    if g.doomstat.gamemode == commercial {
        g.wi_stuff.NUMCMAPS = 32;
    }
    g.wi_stuff.lnames = vec![PatchH::NONE; n as usize];
    WI_loadUnloadData(g, true);
    g.wi_stuff.star = W_Patch(g, "STFST01");
    g.wi_stuff.bstar = W_Patch(g, "STFDEAD0");
}
pub unsafe fn WI_Drawer(g: &mut GameState) {
    match g.wi_stuff.state as ::core::ffi::c_int {
        0 => {
            if g.g_game.deathmatch != 0 {
                WI_drawDeathmatchStats(g);
            } else if g.g_game.netgame != 0 {
                WI_drawNetgameStats(g);
            } else {
                WI_drawStats(g);
            }
        }
        1 => {
            WI_drawShowNextLoc(g);
        }
        -1 => {
            WI_drawNoState(g);
        }
        _ => {}
    };
}
pub fn WI_initVariables(g: &mut GameState) {
    g.wi_stuff.acceleratestage = 0 as ::core::ffi::c_int;
    g.wi_stuff.bcnt = 0 as ::core::ffi::c_int;
    g.wi_stuff.cnt = g.wi_stuff.bcnt;
    g.wi_stuff.firstrefresh = 1 as ::core::ffi::c_int;
    g.wi_stuff.me = g.g_game.wminfo.pnum;
    if g.g_game.wminfo.maxkills == 0 {
        g.g_game.wminfo.maxkills = 1 as ::core::ffi::c_int;
    }
    if g.g_game.wminfo.maxitems == 0 {
        g.g_game.wminfo.maxitems = 1 as ::core::ffi::c_int;
    }
    if g.g_game.wminfo.maxsecret == 0 {
        g.g_game.wminfo.maxsecret = 1 as ::core::ffi::c_int;
    }
    if g.doomstat.gamemode as ::core::ffi::c_uint != retail as ::core::ffi::c_int as ::core::ffi::c_uint {
        if g.g_game.wminfo.epsd > 2 as ::core::ffi::c_int {
            g.g_game.wminfo.epsd -= 3 as ::core::ffi::c_int;
        }
    }
}
pub unsafe fn WI_Start(g: &mut GameState) {
    WI_initVariables(g);
    WI_loadData(g);
    if g.g_game.deathmatch != 0 {
        WI_initDeathmatchStats(g);
    } else if g.g_game.netgame != 0 {
        WI_initNetgameStats(g);
    } else {
        WI_initStats(g);
    };
}
pub fn wi_stuff_static_init(g: &mut GameState) {
    g.wi_stuff.anims = [EPSD0ANIMINFO.to_vec(), EPSD1ANIMINFO.to_vec(), EPSD2ANIMINFO.to_vec()];
    g.wi_stuff.NUMANIMS = [
        (::core::mem::size_of::<[anim_t; 10]>() as usize)
            .wrapping_div(::core::mem::size_of::<anim_t>() as usize) as ::core::ffi::c_int,
        (::core::mem::size_of::<[anim_t; 9]>() as usize)
            .wrapping_div(::core::mem::size_of::<anim_t>() as usize) as ::core::ffi::c_int,
        (::core::mem::size_of::<[anim_t; 6]>() as usize)
            .wrapping_div(::core::mem::size_of::<anim_t>() as usize) as ::core::ffi::c_int,
        0,
    ];
}

pub struct WiStuffState {
    pub anims: [Vec<anim_t>; 3],
    pub p: [PatchH; 4],
    pub state: stateenum_t,
    pub lnodes: [[point_t; 9]; 4],
    pub NUMANIMS: [::core::ffi::c_int; 4],
    pub acceleratestage: ::core::ffi::c_int,
    pub me: ::core::ffi::c_int,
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
    pub yah: [PatchH; 3],
    pub splat: [PatchH; 2],
    pub percent: PatchH,
    pub colon: PatchH,
    pub num: [PatchH; 10],
    pub wiminus: PatchH,
    pub finished: PatchH,
    pub entering: PatchH,
    pub sp_secret: PatchH,
    pub kills: PatchH,
    pub secret: PatchH,
    pub items: PatchH,
    pub frags: PatchH,
    pub timepatch: PatchH,
    pub par: PatchH,
    pub sucks: PatchH,
    pub killers: PatchH,
    pub victims: PatchH,
    pub total: PatchH,
    pub star: PatchH,
    pub bstar: PatchH,
    pub bp: [PatchH; 4],
    pub lnames: Vec<PatchH>,
    pub background: PatchH,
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
            anims: [Vec::new(), Vec::new(), Vec::new()],
            p: [PatchH::NONE; 4],
            state: StatCount,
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
    PatchH::NONE,
    PatchH::NONE,
    PatchH::NONE,
],
            splat: [
    PatchH::NONE,
    PatchH::NONE,
],
            percent: PatchH::NONE,
            colon: PatchH::NONE,
            num: [PatchH::NONE; 10],
            wiminus: PatchH::NONE,
            finished: PatchH::NONE,
            entering: PatchH::NONE,
            sp_secret: PatchH::NONE,
            kills: PatchH::NONE,
            secret: PatchH::NONE,
            items: PatchH::NONE,
            frags: PatchH::NONE,
            timepatch: PatchH::NONE,
            par: PatchH::NONE,
            sucks: PatchH::NONE,
            killers: PatchH::NONE,
            victims: PatchH::NONE,
            total: PatchH::NONE,
            star: PatchH::NONE,
            bstar: PatchH::NONE,
            bp: [PatchH::NONE; 4],
            lnames: Vec::new(),
            background: PatchH::NONE,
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
