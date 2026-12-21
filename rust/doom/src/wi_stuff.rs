#![forbid(unsafe_code)]
#[allow(unused_imports)]
use crate::src::w_wad::{PatchH, W_Patch, W_PatchNum, patch_width, patch_height, patch_leftoffset, patch_topoffset};
use crate::src::g_game::{G_WorldDone};

use crate::src::m_random::{M_Random};
use crate::src::s_sound::{S_ChangeMusic, S_StartSoundNoOrigin};
use crate::src::v_video::{V_DrawPatch};
use crate::src::w_wad::{W_CheckNumForName, W_ReleaseLumpName};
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
    MAXPLAYERS,
    NG_SPACINGX,
    NG_STATSY,
    NUMMAPS,
    NoState,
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
    false_0,
    mus_dm2int,
    mus_inter,
    point_t,
    retail,
    sfx_barexp,
    sfx_pistol,
    sfx_pldeth,
    sfx_sgcock,
    sfx_slop,
    stateenum_t,
    true_0,
};
use crate::src::game::GameState;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct anim_t {
    pub type_0: animenum_t,
    pub period: i32,
    pub nanims: i32,
    pub loc: point_t,
    pub data1: i32,
    pub data2: i32,
    pub p: [PatchH; 3],
    pub nexttic: i32,
    pub lastdrawn: i32,
    pub ctr: i32,
    pub state: i32,
}
const EPSD0ANIMINFO: [anim_t; 10] = [
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t {
            x: 224,
            y: 104,
        },
        data1: 0,
        data2: 0,
        p: [
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0,
        lastdrawn: 0,
        ctr: 0,
        state: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t {
            x: 184,
            y: 160,
        },
        data1: 0,
        data2: 0,
        p: [
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0,
        lastdrawn: 0,
        ctr: 0,
        state: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t {
            x: 112,
            y: 136,
        },
        data1: 0,
        data2: 0,
        p: [
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0,
        lastdrawn: 0,
        ctr: 0,
        state: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t {
            x: 72,
            y: 112,
        },
        data1: 0,
        data2: 0,
        p: [
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0,
        lastdrawn: 0,
        ctr: 0,
        state: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t {
            x: 88,
            y: 96,
        },
        data1: 0,
        data2: 0,
        p: [
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0,
        lastdrawn: 0,
        ctr: 0,
        state: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t {
            x: 64,
            y: 48,
        },
        data1: 0,
        data2: 0,
        p: [
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0,
        lastdrawn: 0,
        ctr: 0,
        state: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t {
            x: 192,
            y: 40,
        },
        data1: 0,
        data2: 0,
        p: [
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0,
        lastdrawn: 0,
        ctr: 0,
        state: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t {
            x: 136,
            y: 16,
        },
        data1: 0,
        data2: 0,
        p: [
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0,
        lastdrawn: 0,
        ctr: 0,
        state: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t {
            x: 80,
            y: 16,
        },
        data1: 0,
        data2: 0,
        p: [
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0,
        lastdrawn: 0,
        ctr: 0,
        state: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t {
            x: 64,
            y: 24,
        },
        data1: 0,
        data2: 0,
        p: [
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0,
        lastdrawn: 0,
        ctr: 0,
        state: 0,
    },
];
const EPSD1ANIMINFO: [anim_t; 9] = [
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 / 3,
        nanims: 1,
        loc: point_t {
            x: 128,
            y: 136,
        },
        data1: 1,
        data2: 0,
        p: [
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0,
        lastdrawn: 0,
        ctr: 0,
        state: 0,
    },
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 / 3,
        nanims: 1,
        loc: point_t {
            x: 128,
            y: 136,
        },
        data1: 2,
        data2: 0,
        p: [
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0,
        lastdrawn: 0,
        ctr: 0,
        state: 0,
    },
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 / 3,
        nanims: 1,
        loc: point_t {
            x: 128,
            y: 136,
        },
        data1: 3,
        data2: 0,
        p: [
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0,
        lastdrawn: 0,
        ctr: 0,
        state: 0,
    },
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 / 3,
        nanims: 1,
        loc: point_t {
            x: 128,
            y: 136,
        },
        data1: 4,
        data2: 0,
        p: [
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0,
        lastdrawn: 0,
        ctr: 0,
        state: 0,
    },
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 / 3,
        nanims: 1,
        loc: point_t {
            x: 128,
            y: 136,
        },
        data1: 5,
        data2: 0,
        p: [
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0,
        lastdrawn: 0,
        ctr: 0,
        state: 0,
    },
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 / 3,
        nanims: 1,
        loc: point_t {
            x: 128,
            y: 136,
        },
        data1: 6,
        data2: 0,
        p: [
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0,
        lastdrawn: 0,
        ctr: 0,
        state: 0,
    },
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 / 3,
        nanims: 1,
        loc: point_t {
            x: 128,
            y: 136,
        },
        data1: 7,
        data2: 0,
        p: [
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0,
        lastdrawn: 0,
        ctr: 0,
        state: 0,
    },
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 / 3,
        nanims: 3,
        loc: point_t {
            x: 192,
            y: 144,
        },
        data1: 8,
        data2: 0,
        p: [
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0,
        lastdrawn: 0,
        ctr: 0,
        state: 0,
    },
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 / 3,
        nanims: 1,
        loc: point_t {
            x: 128,
            y: 136,
        },
        data1: 8,
        data2: 0,
        p: [
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0,
        lastdrawn: 0,
        ctr: 0,
        state: 0,
    },
];
const EPSD2ANIMINFO: [anim_t; 6] = [
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t {
            x: 104,
            y: 168,
        },
        data1: 0,
        data2: 0,
        p: [
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0,
        lastdrawn: 0,
        ctr: 0,
        state: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t {
            x: 40,
            y: 136,
        },
        data1: 0,
        data2: 0,
        p: [
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0,
        lastdrawn: 0,
        ctr: 0,
        state: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t {
            x: 160,
            y: 96,
        },
        data1: 0,
        data2: 0,
        p: [
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0,
        lastdrawn: 0,
        ctr: 0,
        state: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t {
            x: 104,
            y: 80,
        },
        data1: 0,
        data2: 0,
        p: [
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0,
        lastdrawn: 0,
        ctr: 0,
        state: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t {
            x: 120,
            y: 32,
        },
        data1: 0,
        data2: 0,
        p: [
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0,
        lastdrawn: 0,
        ctr: 0,
        state: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 4,
        nanims: 3,
        loc: point_t {
            x: 40,
            y: 0,
        },
        data1: 0,
        data2: 0,
        p: [
            PatchH::NONE,
            PatchH::NONE,
            PatchH::NONE,
        ],
        nexttic: 0,
        lastdrawn: 0,
        ctr: 0,
        state: 0,
    },
];
pub fn WI_slamBackground(g: &mut GameState) {
    { let __a2 = g.wi_stuff.background; V_DrawPatch(g, 0, 0, __a2); };
}
pub fn WI_drawLF(g: &mut GameState) {
    let mut y: i32 = WI_TITLEY;
    if g.doomstat.gamemode != commercial as i32 as u32
        || g.g_game.wminfo.last < g.wi_stuff.NUMCMAPS
    {
        { let __a0 = (SCREENWIDTH - patch_width(g, g.wi_stuff.lnames[g.g_game.wminfo.last as usize]))
                / 2; let __a2 = g.wi_stuff.lnames[g.g_game.wminfo.last as usize]; V_DrawPatch(g, __a0, y, __a2); };
        y += 5
            * patch_height(g, g.wi_stuff.lnames[g.g_game.wminfo.last as usize])
            / 4;
        { let __a0 = (SCREENWIDTH - patch_width(g, g.wi_stuff.finished)) / 2; let __a2 = g.wi_stuff.finished; V_DrawPatch(g, __a0, y, __a2); };
    } else if !(g.g_game.wminfo.last == g.wi_stuff.NUMCMAPS) {
        if g.g_game.wminfo.last > g.wi_stuff.NUMCMAPS {
            // vanilla drew a fake patch whose column table pointed into the stack (undefined behaviour); nothing sensible is drawn (see docs/DEVIATIONS.md)

        }
    }
}
pub fn WI_drawEL(g: &mut GameState) {
    let mut y: i32 = WI_TITLEY;
    { let __a0 = (SCREENWIDTH - patch_width(g, g.wi_stuff.entering)) / 2; let __a2 = g.wi_stuff.entering; V_DrawPatch(g, __a0, y, __a2); };
    y += 5
        * patch_height(g, g.wi_stuff.lnames[g.g_game.wminfo.next as usize])
        / 4;
    { let __a0 = (SCREENWIDTH - patch_width(g, g.wi_stuff.lnames[g.g_game.wminfo.next as usize]))
            / 2; let __a2 = g.wi_stuff.lnames[g.g_game.wminfo.next as usize]; V_DrawPatch(g, __a0, y, __a2); };
}
pub fn WI_drawOnLnode(g: &mut GameState, n: i32, c: &[PatchH]) {
    let mut i: i32 = 0;
    let mut left: i32 = 0;
    let mut top: i32 = 0;
    let mut right: i32 = 0;
    let mut bottom: i32 = 0;
    let mut fits: boolean = false_0 as boolean;
    i = 0;
    loop {
        left = g.wi_stuff.lnodes[g.g_game.wminfo.epsd as usize][n as usize].x
            - patch_leftoffset(g, c[i as usize]);
        top = g.wi_stuff.lnodes[g.g_game.wminfo.epsd as usize][n as usize].y
            - patch_topoffset(g, c[i as usize]);
        right = left + patch_width(g, c[i as usize]);
        bottom = top + patch_height(g, c[i as usize]);
        if left >= 0
            && right < SCREENWIDTH
            && top >= 0
            && bottom < SCREENHEIGHT
        {
            fits = true_0 as boolean;
        } else {
            i += 1;
        }
        if !(fits == 0 && i != 2 && c[i as usize] != PatchH::NONE) {
            break;
        }
    }
    if fits != 0 && i < 2 {
        { let __a0 = g.wi_stuff.lnodes[g.g_game.wminfo.epsd as usize][n as usize].x; let __a1 = g.wi_stuff.lnodes[g.g_game.wminfo.epsd as usize][n as usize].y; V_DrawPatch(g, __a0, __a1, c[i as usize]); };
    } else {
        ::std::print!("Could not place patch on level {}", n + 1);
    };
}
pub fn WI_initAnimatedBack(g: &mut GameState) {
    let mut i: i32 = 0;
    let mut a: anim_t;
    if g.doomstat.gamemode == commercial as i32 as u32 {
        return;
    }
    if g.g_game.wminfo.epsd > 2 {
        return;
    }
    i = 0;
    while i < g.wi_stuff.NUMANIMS[g.g_game.wminfo.epsd as usize] {
        a = g.wi_stuff.anims[g.g_game.wminfo.epsd as usize][i as usize];
        a.ctr = -1;
        if a.type_0
            == ANIM_ALWAYS as i32 as u32
        {
            a.nexttic = g.wi_stuff.bcnt + 1 + M_Random(g) % a.period;
        } else if a.type_0
            == ANIM_RANDOM as i32 as u32
        {
            a.nexttic = g.wi_stuff.bcnt + 1 + a.data2 + M_Random(g) % a.data1;
        } else if a.type_0
            == ANIM_LEVEL as i32 as u32
        {
            a.nexttic = g.wi_stuff.bcnt + 1;
        }
        g.wi_stuff.anims[g.g_game.wminfo.epsd as usize][i as usize] = a;
        i += 1;
    }
}
pub fn WI_updateAnimatedBack(g: &mut GameState) {
    let mut i: i32 = 0;
    let mut a: anim_t;
    if g.doomstat.gamemode == commercial as i32 as u32 {
        return;
    }
    if g.g_game.wminfo.epsd > 2 {
        return;
    }
    i = 0;
    while i < g.wi_stuff.NUMANIMS[g.g_game.wminfo.epsd as usize] {
        a = g.wi_stuff.anims[g.g_game.wminfo.epsd as usize][i as usize];
        if g.wi_stuff.bcnt == a.nexttic {
            match a.type_0 {
                0 => {
                    a.ctr += 1;
                    if a.ctr >= a.nanims {
                        a.ctr = 0;
                    }
                    a.nexttic = g.wi_stuff.bcnt + a.period;
                }
                1 => {
                    a.ctr += 1;
                    if a.ctr == a.nanims {
                        a.ctr = -1;
                        a.nexttic = g.wi_stuff.bcnt + a.data2 + M_Random(g) % a.data1;
                    } else {
                        a.nexttic = g.wi_stuff.bcnt + a.period;
                    }
                }
                2 => {
                    if !(g.wi_stuff.state == StatCount
                        && i == 7)
                        && g.g_game.wminfo.next == a.data1
                    {
                        a.ctr += 1;
                        if a.ctr == a.nanims {
                            a.ctr -= 1;
                        }
                        a.nexttic = g.wi_stuff.bcnt + a.period;
                    }
                }
                _ => {}
            }
        }
        g.wi_stuff.anims[g.g_game.wminfo.epsd as usize][i as usize] = a;
        i += 1;
    }
}
pub fn WI_drawAnimatedBack(g: &mut GameState) {
    let mut i: i32 = 0;
    let mut a: anim_t;
    if g.doomstat.gamemode == commercial as i32 as u32 {
        return;
    }
    if g.g_game.wminfo.epsd > 2 {
        return;
    }
    i = 0;
    while i < g.wi_stuff.NUMANIMS[g.g_game.wminfo.epsd as usize] {
        a = g.wi_stuff.anims[g.g_game.wminfo.epsd as usize][i as usize];
        if a.ctr >= 0 {
            V_DrawPatch(g, a.loc.x, a.loc.y, a.p[a.ctr as usize]);
        }
        g.wi_stuff.anims[g.g_game.wminfo.epsd as usize][i as usize] = a;
        i += 1;
    }
}
pub fn WI_drawNum(g: &mut GameState, 
    mut x: i32,
    y: i32,
    mut n: i32,
    mut digits: i32,
) -> i32 {
    let fontwidth: i32 =
        patch_width(g, g.wi_stuff.num[0 as usize]);
    let mut neg: i32 = 0;
    let mut temp: i32 = 0;
    if digits < 0 {
        if n == 0 {
            digits = 1;
        } else {
            digits = 0;
            temp = n;
            while temp != 0 {
                temp /= 10;
                digits += 1;
            }
        }
    }
    neg = (n < 0) as i32;
    if neg != 0 {
        n = -n;
    }
    if n == 1994 {
        return 0;
    }
    loop {
        let fresh0 = digits;
        digits = digits - 1;
        if !(fresh0 != 0) {
            break;
        }
        x -= fontwidth;
        { let __a2 = g.wi_stuff.num[(n % 10) as usize]; V_DrawPatch(g, x, y, __a2); };
        n /= 10;
    }
    if neg != 0 {
        x -= 8;
        { let __a2 = g.wi_stuff.wiminus; V_DrawPatch(g, x, y, __a2); };
    }
    return x;
}
pub fn WI_drawPercent(g: &mut GameState, 
    x: i32,
    y: i32,
    p_0: i32,
) {
    if p_0 < 0 {
        return;
    }
    { let __a2 = g.wi_stuff.percent; V_DrawPatch(g, x, y, __a2); };
    WI_drawNum(g, x, y, p_0, -1);
}
pub fn WI_drawTime(g: &mut GameState, 
    mut x: i32,
    y: i32,
    t: i32,
) {
    let mut div: i32 = 0;
    let mut n: i32 = 0;
    if t < 0 {
        return;
    }
    if t <= 61 * 59 {
        div = 1;
        loop {
            n = t / div % 60;
            x = WI_drawNum(g, x, y, n, 2) - patch_width(g, g.wi_stuff.colon);
            div *= 60;
            if div == 60 || t / div != 0 {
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
pub fn WI_End(g: &mut GameState) {
    WI_loadUnloadData(g, false);
}
pub fn WI_initNoState(g: &mut GameState) {
    g.wi_stuff.state = NoState;
    g.wi_stuff.acceleratestage = 0;
    g.wi_stuff.cnt = 10;
}
pub fn WI_updateNoState(g: &mut GameState) {
    WI_updateAnimatedBack(g);
    g.wi_stuff.cnt -= 1;
    if g.wi_stuff.cnt == 0 {
        G_WorldDone(g);
    }
}
pub fn WI_initShowNextLoc(g: &mut GameState) {
    g.wi_stuff.state = ShowNextLoc;
    g.wi_stuff.acceleratestage = 0;
    g.wi_stuff.cnt = SHOWNEXTLOCDELAY * TICRATE;
    WI_initAnimatedBack(g);
}
pub fn WI_updateShowNextLoc(g: &mut GameState) {
    WI_updateAnimatedBack(g);
    g.wi_stuff.cnt -= 1;
    if g.wi_stuff.cnt == 0 || g.wi_stuff.acceleratestage != 0 {
        WI_initNoState(g);
    } else {
        g.wi_stuff.snl_pointeron = ((g.wi_stuff.cnt & 31) < 20)
            as i32 as boolean;
    };
}
pub fn WI_drawShowNextLoc(g: &mut GameState) {
    let mut i: i32 = 0;
    let mut last: i32 = 0;
    WI_slamBackground(g);
    WI_drawAnimatedBack(g);
    if g.doomstat.gamemode != commercial as i32 as u32 {
        if g.g_game.wminfo.epsd > 2 {
            WI_drawEL(g);
            return;
        }
        last = if g.g_game.wminfo.last == 8 {
            g.g_game.wminfo.next - 1
        } else {
            g.g_game.wminfo.last
        };
        i = 0;
        while i <= last {
            { let __a1 = g.wi_stuff.splat; WI_drawOnLnode(g, i, &__a1); };
            i += 1;
        }
        if g.g_game.wminfo.didsecret != 0 {
            { let __a1 = g.wi_stuff.splat; WI_drawOnLnode(g, 8, &__a1); };
        }
        if g.wi_stuff.snl_pointeron != 0 {
            { let __a0 = g.g_game.wminfo.next; let __a1 = g.wi_stuff.yah; WI_drawOnLnode(g, __a0, &__a1); };
        }
    }
    if g.doomstat.gamemode != commercial as i32 as u32
        || g.g_game.wminfo.next != 30
    {
        WI_drawEL(g);
    }
}
pub fn WI_drawNoState(g: &mut GameState) {
    g.wi_stuff.snl_pointeron = true_0 as boolean;
    WI_drawShowNextLoc(g);
}
pub fn WI_fragSum(g: &mut GameState, playernum: i32) -> i32 {
    let mut i: i32 = 0;
    let mut frags_0: i32 = 0;
    i = 0;
    while i < MAXPLAYERS {
        if g.g_game.playeringame[i as usize] != 0 && i != playernum {
            frags_0 += g.g_game.wminfo.plyr[playernum as usize].frags[i as usize];
        }
        i += 1;
    }
    frags_0 -= g.g_game.wminfo.plyr[playernum as usize].frags[playernum as usize];
    return frags_0;
}
pub fn WI_initDeathmatchStats(g: &mut GameState) {
    let mut i: i32 = 0;
    let mut j: i32 = 0;
    g.wi_stuff.state = StatCount;
    g.wi_stuff.acceleratestage = 0;
    g.wi_stuff.dm_state = 1;
    g.wi_stuff.cnt_pause = TICRATE;
    i = 0;
    while i < MAXPLAYERS {
        if g.g_game.playeringame[i as usize] != 0 {
            j = 0;
            while j < MAXPLAYERS {
                if g.g_game.playeringame[j as usize] != 0 {
                    g.wi_stuff.dm_frags[i as usize][j as usize] = 0;
                }
                j += 1;
            }
            g.wi_stuff.dm_totals[i as usize] = 0;
        }
        i += 1;
    }
    WI_initAnimatedBack(g);
}
pub fn WI_updateDeathmatchStats(g: &mut GameState) {
    let mut i: i32 = 0;
    let mut j: i32 = 0;
    let mut stillticking: boolean = 0;
    WI_updateAnimatedBack(g);
    if g.wi_stuff.acceleratestage != 0 && g.wi_stuff.dm_state != 4 {
        g.wi_stuff.acceleratestage = 0;
        i = 0;
        while i < MAXPLAYERS {
            if g.g_game.playeringame[i as usize] != 0 {
                j = 0;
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
        S_StartSoundNoOrigin(g, sfx_barexp as i32,
        );
        g.wi_stuff.dm_state = 4;
    }
    if g.wi_stuff.dm_state == 2 {
        if g.wi_stuff.bcnt & 3 == 0 {
            S_StartSoundNoOrigin(g, sfx_pistol as i32,
            );
        }
        stillticking = false_0 as boolean;
        i = 0;
        while i < MAXPLAYERS {
            if g.g_game.playeringame[i as usize] != 0 {
                j = 0;
                while j < MAXPLAYERS {
                    if g.g_game.playeringame[j as usize] != 0
                        && g.wi_stuff.dm_frags[i as usize][j as usize]
                            != g.g_game.wminfo.plyr[i as usize].frags[j as usize]
                    {
                        if g.g_game.wminfo.plyr[i as usize].frags[j as usize] < 0 {
                            g.wi_stuff.dm_frags[i as usize][j as usize] -= 1;
                        } else {
                            g.wi_stuff.dm_frags[i as usize][j as usize] += 1;
                        }
                        if g.wi_stuff.dm_frags[i as usize][j as usize] > 99 {
                            g.wi_stuff.dm_frags[i as usize][j as usize] = 99;
                        }
                        if g.wi_stuff.dm_frags[i as usize][j as usize] < -99 {
                            g.wi_stuff.dm_frags[i as usize][j as usize] = -99;
                        }
                        stillticking = true_0 as boolean;
                    }
                    j += 1;
                }
                g.wi_stuff.dm_totals[i as usize] = WI_fragSum(g, i);
                if g.wi_stuff.dm_totals[i as usize] > 99 {
                    g.wi_stuff.dm_totals[i as usize] = 99;
                }
                if g.wi_stuff.dm_totals[i as usize] < -99 {
                    g.wi_stuff.dm_totals[i as usize] = -99;
                }
            }
            i += 1;
        }
        if stillticking == 0 {
            S_StartSoundNoOrigin(g, sfx_barexp as i32,
            );
            g.wi_stuff.dm_state += 1;
        }
    } else if g.wi_stuff.dm_state == 4 {
        if g.wi_stuff.acceleratestage != 0 {
            S_StartSoundNoOrigin(g, sfx_slop as i32,
            );
            if g.doomstat.gamemode
                == commercial as i32 as u32
            {
                WI_initNoState(g);
            } else {
                WI_initShowNextLoc(g);
            }
        }
    } else if g.wi_stuff.dm_state & 1 != 0 {
        g.wi_stuff.cnt_pause -= 1;
        if g.wi_stuff.cnt_pause == 0 {
            g.wi_stuff.dm_state += 1;
            g.wi_stuff.cnt_pause = TICRATE;
        }
    }
}
pub fn WI_drawDeathmatchStats(g: &mut GameState) {
    let mut i: i32 = 0;
    let mut j: i32 = 0;
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    let mut w: i32 = 0;
    WI_slamBackground(g);
    WI_drawAnimatedBack(g);
    WI_drawLF(g);
    { let __a0 = DM_TOTALSX - patch_width(g, g.wi_stuff.total) / 2; let __a2 = g.wi_stuff.total; V_DrawPatch(g, __a0, DM_MATRIXY - WI_SPACINGY + 10, __a2); };
    { let __a2 = g.wi_stuff.killers; V_DrawPatch(g, DM_KILLERSX, DM_KILLERSY, __a2); };
    { let __a2 = g.wi_stuff.victims; V_DrawPatch(g, DM_VICTIMSX, DM_VICTIMSY, __a2); };
    x = DM_MATRIXX + DM_SPACINGX;
    y = DM_MATRIXY;
    i = 0;
    while i < MAXPLAYERS {
        if g.g_game.playeringame[i as usize] != 0 {
            V_DrawPatch(g, 
                x - patch_width(g, g.wi_stuff.p[i as usize]) / 2,
                DM_MATRIXY - WI_SPACINGY,
                g.wi_stuff.p[i as usize],
            );
            V_DrawPatch(g, 
                DM_MATRIXX - patch_width(g, g.wi_stuff.p[i as usize]) / 2,
                y,
                g.wi_stuff.p[i as usize],
            );
            if i == g.wi_stuff.me {
                { let __a0 = x - patch_width(g, g.wi_stuff.p[i as usize]) / 2; let __a2 = g.wi_stuff.bstar; V_DrawPatch(g, __a0, DM_MATRIXY - WI_SPACINGY, __a2); };
                { let __a0 = DM_MATRIXX
                        - patch_width(g, g.wi_stuff.p[i as usize]) / 2; let __a2 = g.wi_stuff.star; V_DrawPatch(g, __a0, y, __a2); };
            }
        }
        x += DM_SPACINGX;
        y += WI_SPACINGY;
        i += 1;
    }
    y = DM_MATRIXY + 10;
    w = patch_width(g, g.wi_stuff.num[0 as usize]);
    i = 0;
    while i < MAXPLAYERS {
        x = DM_MATRIXX + DM_SPACINGX;
        if g.g_game.playeringame[i as usize] != 0 {
            j = 0;
            while j < MAXPLAYERS {
                if g.g_game.playeringame[j as usize] != 0 {
                    { let __a2 = g.wi_stuff.dm_frags[i as usize][j as usize]; WI_drawNum(g, x + w, y, __a2, 2); };
                }
                x += DM_SPACINGX;
                j += 1;
            }
            { let __a2 = g.wi_stuff.dm_totals[i as usize]; WI_drawNum(g, DM_TOTALSX + w, y, __a2, 2); };
        }
        y += WI_SPACINGY;
        i += 1;
    }
}
pub fn WI_initNetgameStats(g: &mut GameState) {
    let mut i: i32 = 0;
    g.wi_stuff.state = StatCount;
    g.wi_stuff.acceleratestage = 0;
    g.wi_stuff.ng_state = 1;
    g.wi_stuff.cnt_pause = TICRATE;
    i = 0;
    while i < MAXPLAYERS {
        if !(g.g_game.playeringame[i as usize] == 0) {
            g.wi_stuff.cnt_frags[i as usize] = 0;
            g.wi_stuff.cnt_secret[i as usize] = g.wi_stuff.cnt_frags[i as usize];
            g.wi_stuff.cnt_items[i as usize] = g.wi_stuff.cnt_secret[i as usize];
            g.wi_stuff.cnt_kills[i as usize] = g.wi_stuff.cnt_items[i as usize];
            g.wi_stuff.dofrags += WI_fragSum(g, i);
        }
        i += 1;
    }
    g.wi_stuff.dofrags = (g.wi_stuff.dofrags != 0) as i32;
    WI_initAnimatedBack(g);
}
pub fn WI_updateNetgameStats(g: &mut GameState) {
    let mut i: i32 = 0;
    let mut fsum: i32 = 0;
    let mut stillticking: boolean = 0;
    WI_updateAnimatedBack(g);
    if g.wi_stuff.acceleratestage != 0 && g.wi_stuff.ng_state != 10 {
        g.wi_stuff.acceleratestage = 0;
        i = 0;
        while i < MAXPLAYERS {
            if !(g.g_game.playeringame[i as usize] == 0) {
                g.wi_stuff.cnt_kills[i as usize] =
                    g.g_game.wminfo.plyr[i as usize].skills * 100 / g.g_game.wminfo.maxkills;
                g.wi_stuff.cnt_items[i as usize] =
                    g.g_game.wminfo.plyr[i as usize].sitems * 100 / g.g_game.wminfo.maxitems;
                g.wi_stuff.cnt_secret[i as usize] = g.g_game.wminfo.plyr[i as usize].ssecret
                    * 100
                    / g.g_game.wminfo.maxsecret;
                if g.wi_stuff.dofrags != 0 {
                    g.wi_stuff.cnt_frags[i as usize] = WI_fragSum(g, i);
                }
            }
            i += 1;
        }
        S_StartSoundNoOrigin(g, sfx_barexp as i32,
        );
        g.wi_stuff.ng_state = 10;
    }
    if g.wi_stuff.ng_state == 2 {
        if g.wi_stuff.bcnt & 3 == 0 {
            S_StartSoundNoOrigin(g, sfx_pistol as i32,
            );
        }
        stillticking = false_0 as boolean;
        i = 0;
        while i < MAXPLAYERS {
            if !(g.g_game.playeringame[i as usize] == 0) {
                g.wi_stuff.cnt_kills[i as usize] += 2;
                if g.wi_stuff.cnt_kills[i as usize]
                    >= g.g_game.wminfo.plyr[i as usize].skills * 100
                        / g.g_game.wminfo.maxkills
                {
                    g.wi_stuff.cnt_kills[i as usize] = g.g_game.wminfo.plyr[i as usize].skills
                        * 100
                        / g.g_game.wminfo.maxkills;
                } else {
                    stillticking = true_0 as boolean;
                }
            }
            i += 1;
        }
        if stillticking == 0 {
            S_StartSoundNoOrigin(g, sfx_barexp as i32,
            );
            g.wi_stuff.ng_state += 1;
        }
    } else if g.wi_stuff.ng_state == 4 {
        if g.wi_stuff.bcnt & 3 == 0 {
            S_StartSoundNoOrigin(g, sfx_pistol as i32,
            );
        }
        stillticking = false_0 as boolean;
        i = 0;
        while i < MAXPLAYERS {
            if !(g.g_game.playeringame[i as usize] == 0) {
                g.wi_stuff.cnt_items[i as usize] += 2;
                if g.wi_stuff.cnt_items[i as usize]
                    >= g.g_game.wminfo.plyr[i as usize].sitems * 100
                        / g.g_game.wminfo.maxitems
                {
                    g.wi_stuff.cnt_items[i as usize] = g.g_game.wminfo.plyr[i as usize].sitems
                        * 100
                        / g.g_game.wminfo.maxitems;
                } else {
                    stillticking = true_0 as boolean;
                }
            }
            i += 1;
        }
        if stillticking == 0 {
            S_StartSoundNoOrigin(g, sfx_barexp as i32,
            );
            g.wi_stuff.ng_state += 1;
        }
    } else if g.wi_stuff.ng_state == 6 {
        if g.wi_stuff.bcnt & 3 == 0 {
            S_StartSoundNoOrigin(g, sfx_pistol as i32,
            );
        }
        stillticking = false_0 as boolean;
        i = 0;
        while i < MAXPLAYERS {
            if !(g.g_game.playeringame[i as usize] == 0) {
                g.wi_stuff.cnt_secret[i as usize] += 2;
                if g.wi_stuff.cnt_secret[i as usize]
                    >= g.g_game.wminfo.plyr[i as usize].ssecret * 100
                        / g.g_game.wminfo.maxsecret
                {
                    g.wi_stuff.cnt_secret[i as usize] = g.g_game.wminfo.plyr[i as usize].ssecret
                        * 100
                        / g.g_game.wminfo.maxsecret;
                } else {
                    stillticking = true_0 as boolean;
                }
            }
            i += 1;
        }
        if stillticking == 0 {
            S_StartSoundNoOrigin(g, sfx_barexp as i32,
            );
            g.wi_stuff.ng_state += 1
                + 2 * (g.wi_stuff.dofrags == 0) as i32;
        }
    } else if g.wi_stuff.ng_state == 8 {
        if g.wi_stuff.bcnt & 3 == 0 {
            S_StartSoundNoOrigin(g, sfx_pistol as i32,
            );
        }
        stillticking = false_0 as boolean;
        i = 0;
        while i < MAXPLAYERS {
            if !(g.g_game.playeringame[i as usize] == 0) {
                g.wi_stuff.cnt_frags[i as usize] += 1;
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
            S_StartSoundNoOrigin(g, sfx_pldeth as i32,
            );
            g.wi_stuff.ng_state += 1;
        }
    } else if g.wi_stuff.ng_state == 10 {
        if g.wi_stuff.acceleratestage != 0 {
            S_StartSoundNoOrigin(g, sfx_sgcock as i32,
            );
            if g.doomstat.gamemode
                == commercial as i32 as u32
            {
                WI_initNoState(g);
            } else {
                WI_initShowNextLoc(g);
            }
        }
    } else if g.wi_stuff.ng_state & 1 != 0 {
        g.wi_stuff.cnt_pause -= 1;
        if g.wi_stuff.cnt_pause == 0 {
            g.wi_stuff.ng_state += 1;
            g.wi_stuff.cnt_pause = TICRATE;
        }
    }
}
pub fn WI_drawNetgameStats(g: &mut GameState) {
    let mut i: i32 = 0;
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    let pwidth: i32 = patch_width(g, g.wi_stuff.percent);
    WI_slamBackground(g);
    WI_drawAnimatedBack(g);
    WI_drawLF(g);
    { let __a0 = 32
            + patch_width(g, g.wi_stuff.star) / 2
            + 32 * (g.wi_stuff.dofrags == 0) as i32
            + NG_SPACINGX
            - patch_width(g, g.wi_stuff.kills); let __a2 = g.wi_stuff.kills; V_DrawPatch(g, __a0, NG_STATSY, __a2); };
    { let __a0 = 32
            + patch_width(g, g.wi_stuff.star) / 2
            + 32 * (g.wi_stuff.dofrags == 0) as i32
            + 2 * NG_SPACINGX
            - patch_width(g, g.wi_stuff.items); let __a2 = g.wi_stuff.items; V_DrawPatch(g, __a0, NG_STATSY, __a2); };
    { let __a0 = 32
            + patch_width(g, g.wi_stuff.star) / 2
            + 32 * (g.wi_stuff.dofrags == 0) as i32
            + 3 * NG_SPACINGX
            - patch_width(g, g.wi_stuff.secret); let __a2 = g.wi_stuff.secret; V_DrawPatch(g, __a0, NG_STATSY, __a2); };
    if g.wi_stuff.dofrags != 0 {
        { let __a0 = 32
                + patch_width(g, g.wi_stuff.star) / 2
                + 32 * (g.wi_stuff.dofrags == 0) as i32
                + 4 * NG_SPACINGX
                - patch_width(g, g.wi_stuff.frags); let __a2 = g.wi_stuff.frags; V_DrawPatch(g, __a0, NG_STATSY, __a2); };
    }
    y = NG_STATSY + patch_height(g, g.wi_stuff.kills);
    i = 0;
    while i < MAXPLAYERS {
        if !(g.g_game.playeringame[i as usize] == 0) {
            x = 32
                + patch_width(g, g.wi_stuff.star) / 2
                + 32 * (g.wi_stuff.dofrags == 0) as i32;
            V_DrawPatch(g, 
                x - patch_width(g, g.wi_stuff.p[i as usize]),
                y,
                g.wi_stuff.p[i as usize],
            );
            if i == g.wi_stuff.me {
                { let __a0 = x - patch_width(g, g.wi_stuff.p[i as usize]); let __a2 = g.wi_stuff.star; V_DrawPatch(g, __a0, y, __a2); };
            }
            x += NG_SPACINGX;
            { let __a2 = g.wi_stuff.cnt_kills[i as usize]; WI_drawPercent(g, x - pwidth, y + 10, __a2); };
            x += NG_SPACINGX;
            { let __a2 = g.wi_stuff.cnt_items[i as usize]; WI_drawPercent(g, x - pwidth, y + 10, __a2); };
            x += NG_SPACINGX;
            { let __a2 = g.wi_stuff.cnt_secret[i as usize]; WI_drawPercent(g, x - pwidth, y + 10, __a2); };
            x += NG_SPACINGX;
            if g.wi_stuff.dofrags != 0 {
                { let __a2 = g.wi_stuff.cnt_frags[i as usize]; WI_drawNum(g, x, y + 10, __a2, -1); };
            }
            y += WI_SPACINGY;
        }
        i += 1;
    }
}
pub fn WI_initStats(g: &mut GameState) {
    g.wi_stuff.state = StatCount;
    g.wi_stuff.acceleratestage = 0;
    g.wi_stuff.sp_state = 1;
    g.wi_stuff.cnt_secret[0 as usize] = -1;
    g.wi_stuff.cnt_items[0 as usize] = g.wi_stuff.cnt_secret[0 as usize];
    g.wi_stuff.cnt_kills[0 as usize] = g.wi_stuff.cnt_items[0 as usize];
    g.wi_stuff.cnt_par = -1;
    g.wi_stuff.cnt_time = g.wi_stuff.cnt_par;
    g.wi_stuff.cnt_pause = TICRATE;
    WI_initAnimatedBack(g);
}
pub fn WI_updateStats(g: &mut GameState) {
    WI_updateAnimatedBack(g);
    if g.wi_stuff.acceleratestage != 0 && g.wi_stuff.sp_state != 10 {
        g.wi_stuff.acceleratestage = 0;
        g.wi_stuff.cnt_kills[0 as usize] =
            g.g_game.wminfo.plyr[g.wi_stuff.me as usize].skills * 100 / g.g_game.wminfo.maxkills;
        g.wi_stuff.cnt_items[0 as usize] =
            g.g_game.wminfo.plyr[g.wi_stuff.me as usize].sitems * 100 / g.g_game.wminfo.maxitems;
        g.wi_stuff.cnt_secret[0 as usize] =
            g.g_game.wminfo.plyr[g.wi_stuff.me as usize].ssecret * 100 / g.g_game.wminfo.maxsecret;
        g.wi_stuff.cnt_time = g.g_game.wminfo.plyr[g.wi_stuff.me as usize].stime / TICRATE;
        g.wi_stuff.cnt_par = g.g_game.wminfo.partime / TICRATE;
        S_StartSoundNoOrigin(g, sfx_barexp as i32,
        );
        g.wi_stuff.sp_state = 10;
    }
    if g.wi_stuff.sp_state == 2 {
        g.wi_stuff.cnt_kills[0 as usize] += 2;
        if g.wi_stuff.bcnt & 3 == 0 {
            S_StartSoundNoOrigin(g, sfx_pistol as i32,
            );
        }
        if g.wi_stuff.cnt_kills[0 as usize]
            >= g.g_game.wminfo.plyr[g.wi_stuff.me as usize].skills * 100 / g.g_game.wminfo.maxkills
        {
            g.wi_stuff.cnt_kills[0 as usize] =
                g.g_game.wminfo.plyr[g.wi_stuff.me as usize].skills * 100 / g.g_game.wminfo.maxkills;
            S_StartSoundNoOrigin(g, sfx_barexp as i32,
            );
            g.wi_stuff.sp_state += 1;
        }
    } else if g.wi_stuff.sp_state == 4 {
        g.wi_stuff.cnt_items[0 as usize] += 2;
        if g.wi_stuff.bcnt & 3 == 0 {
            S_StartSoundNoOrigin(g, sfx_pistol as i32,
            );
        }
        if g.wi_stuff.cnt_items[0 as usize]
            >= g.g_game.wminfo.plyr[g.wi_stuff.me as usize].sitems * 100 / g.g_game.wminfo.maxitems
        {
            g.wi_stuff.cnt_items[0 as usize] =
                g.g_game.wminfo.plyr[g.wi_stuff.me as usize].sitems * 100 / g.g_game.wminfo.maxitems;
            S_StartSoundNoOrigin(g, sfx_barexp as i32,
            );
            g.wi_stuff.sp_state += 1;
        }
    } else if g.wi_stuff.sp_state == 6 {
        g.wi_stuff.cnt_secret[0 as usize] += 2;
        if g.wi_stuff.bcnt & 3 == 0 {
            S_StartSoundNoOrigin(g, sfx_pistol as i32,
            );
        }
        if g.wi_stuff.cnt_secret[0 as usize]
            >= g.g_game.wminfo.plyr[g.wi_stuff.me as usize].ssecret * 100 / g.g_game.wminfo.maxsecret
        {
            g.wi_stuff.cnt_secret[0 as usize] =
                g.g_game.wminfo.plyr[g.wi_stuff.me as usize].ssecret * 100 / g.g_game.wminfo.maxsecret;
            S_StartSoundNoOrigin(g, sfx_barexp as i32,
            );
            g.wi_stuff.sp_state += 1;
        }
    } else if g.wi_stuff.sp_state == 8 {
        if g.wi_stuff.bcnt & 3 == 0 {
            S_StartSoundNoOrigin(g, sfx_pistol as i32,
            );
        }
        g.wi_stuff.cnt_time += 3;
        if g.wi_stuff.cnt_time >= g.g_game.wminfo.plyr[g.wi_stuff.me as usize].stime / TICRATE {
            g.wi_stuff.cnt_time = g.g_game.wminfo.plyr[g.wi_stuff.me as usize].stime / TICRATE;
        }
        g.wi_stuff.cnt_par += 3;
        if g.wi_stuff.cnt_par >= g.g_game.wminfo.partime / TICRATE {
            g.wi_stuff.cnt_par = g.g_game.wminfo.partime / TICRATE;
            if g.wi_stuff.cnt_time >= g.g_game.wminfo.plyr[g.wi_stuff.me as usize].stime / TICRATE {
                S_StartSoundNoOrigin(g, sfx_barexp as i32,
                );
                g.wi_stuff.sp_state += 1;
            }
        }
    } else if g.wi_stuff.sp_state == 10 {
        if g.wi_stuff.acceleratestage != 0 {
            S_StartSoundNoOrigin(g, sfx_sgcock as i32,
            );
            if g.doomstat.gamemode
                == commercial as i32 as u32
            {
                WI_initNoState(g);
            } else {
                WI_initShowNextLoc(g);
            }
        }
    } else if g.wi_stuff.sp_state & 1 != 0 {
        g.wi_stuff.cnt_pause -= 1;
        if g.wi_stuff.cnt_pause == 0 {
            g.wi_stuff.sp_state += 1;
            g.wi_stuff.cnt_pause = TICRATE;
        }
    }
}
pub fn WI_drawStats(g: &mut GameState) {
    let mut lh: i32 = 0;
    lh = 3
        * patch_height(g, g.wi_stuff.num[0 as usize])
        / 2;
    WI_slamBackground(g);
    WI_drawAnimatedBack(g);
    WI_drawLF(g);
    { let __a2 = g.wi_stuff.kills; V_DrawPatch(g, SP_STATSX, SP_STATSY, __a2); };
    { let __a2 = g.wi_stuff.cnt_kills[0 as usize]; WI_drawPercent(g, SCREENWIDTH - SP_STATSX, SP_STATSY, __a2); };
    { let __a2 = g.wi_stuff.items; V_DrawPatch(g, SP_STATSX, SP_STATSY + lh, __a2); };
    { let __a2 = g.wi_stuff.cnt_items[0 as usize]; WI_drawPercent(g, SCREENWIDTH - SP_STATSX, SP_STATSY + lh, __a2); };
    { let __a2 = g.wi_stuff.sp_secret; V_DrawPatch(g, SP_STATSX, SP_STATSY + 2 * lh, __a2); };
    { let __a2 = g.wi_stuff.cnt_secret[0 as usize]; WI_drawPercent(g, SCREENWIDTH - SP_STATSX, SP_STATSY + 2 * lh, __a2); };
    { let __a2 = g.wi_stuff.timepatch; V_DrawPatch(g, SP_TIMEX, SP_TIMEY, __a2); };
    { let __a2 = g.wi_stuff.cnt_time; WI_drawTime(g, SCREENWIDTH / 2 - SP_TIMEX, SP_TIMEY, __a2); };
    if g.g_game.wminfo.epsd < 3 {
        { let __a2 = g.wi_stuff.par; V_DrawPatch(g, SCREENWIDTH / 2 + SP_TIMEX, SP_TIMEY, __a2); };
        { let __a2 = g.wi_stuff.cnt_par; WI_drawTime(g, SCREENWIDTH - SP_TIMEX, SP_TIMEY, __a2); };
    }
}
pub fn WI_checkForAccelerate(g: &mut GameState) {
    for i in 0..MAXPLAYERS as usize {
        if g.g_game.playeringame[i] != 0 {
            let player = &mut g.g_game.players[i];
            if player.cmd.buttons as i32 & BT_ATTACK as i32 != 0 {
                if player.attackdown == 0 {
                    g.wi_stuff.acceleratestage = 1;
                }
                player.attackdown = true_0;
            } else {
                player.attackdown = false_0;
            }
            if player.cmd.buttons as i32 & BT_USE as i32 != 0 {
                if player.usedown == 0 {
                    g.wi_stuff.acceleratestage = 1;
                }
                player.usedown = true_0;
            } else {
                player.usedown = false_0;
            }
        }
    }
}
pub fn WI_Ticker(g: &mut GameState) {
    g.wi_stuff.bcnt += 1;
    if g.wi_stuff.bcnt == 1 {
        if g.doomstat.gamemode
            == commercial as i32 as u32
        {
            S_ChangeMusic(g, mus_dm2int as i32, true_0);
        } else {
            S_ChangeMusic(g, mus_inter as i32, true_0);
        }
    }
    WI_checkForAccelerate(g);
    match g.wi_stuff.state {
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
pub fn WI_Drawer(g: &mut GameState) {
    match g.wi_stuff.state {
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
    g.wi_stuff.acceleratestage = 0;
    g.wi_stuff.bcnt = 0;
    g.wi_stuff.cnt = g.wi_stuff.bcnt;
    g.wi_stuff.firstrefresh = 1;
    g.wi_stuff.me = g.g_game.wminfo.pnum;
    if g.g_game.wminfo.maxkills == 0 {
        g.g_game.wminfo.maxkills = 1;
    }
    if g.g_game.wminfo.maxitems == 0 {
        g.g_game.wminfo.maxitems = 1;
    }
    if g.g_game.wminfo.maxsecret == 0 {
        g.g_game.wminfo.maxsecret = 1;
    }
    if g.doomstat.gamemode != retail as i32 as u32 {
        if g.g_game.wminfo.epsd > 2 {
            g.g_game.wminfo.epsd -= 3;
        }
    }
}
pub fn WI_Start(g: &mut GameState) {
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
            .wrapping_div(::core::mem::size_of::<anim_t>() as usize) as i32,
        (::core::mem::size_of::<[anim_t; 9]>() as usize)
            .wrapping_div(::core::mem::size_of::<anim_t>() as usize) as i32,
        (::core::mem::size_of::<[anim_t; 6]>() as usize)
            .wrapping_div(::core::mem::size_of::<anim_t>() as usize) as i32,
        0,
    ];
}

pub struct WiStuffState {
    pub anims: [Vec<anim_t>; 3],
    pub p: [PatchH; 4],
    pub state: stateenum_t,
    pub lnodes: [[point_t; 9]; 4],
    pub NUMANIMS: [i32; 4],
    pub acceleratestage: i32,
    pub me: i32,
    pub cnt: i32,
    pub bcnt: i32,
    pub firstrefresh: i32,
    pub cnt_kills: [i32; 4],
    pub cnt_items: [i32; 4],
    pub cnt_secret: [i32; 4],
    pub cnt_time: i32,
    pub cnt_par: i32,
    pub cnt_pause: i32,
    pub NUMCMAPS: i32,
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
    pub dm_state: i32,
    pub dm_frags: [[i32; 4]; 4],
    pub dm_totals: [i32; 4],
    pub cnt_frags: [i32; 4],
    pub dofrags: i32,
    pub ng_state: i32,
    pub sp_state: i32,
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
            x: 185,
            y: 164,
        },
        point_t {
            x: 148,
            y: 143,
        },
        point_t {
            x: 69,
            y: 122,
        },
        point_t {
            x: 209,
            y: 102,
        },
        point_t {
            x: 116,
            y: 89,
        },
        point_t {
            x: 166,
            y: 55,
        },
        point_t {
            x: 71,
            y: 56,
        },
        point_t {
            x: 135,
            y: 29,
        },
        point_t {
            x: 71,
            y: 24,
        },
    ],
    [
        point_t {
            x: 254,
            y: 25,
        },
        point_t {
            x: 97,
            y: 50,
        },
        point_t {
            x: 188,
            y: 64,
        },
        point_t {
            x: 128,
            y: 78,
        },
        point_t {
            x: 214,
            y: 92,
        },
        point_t {
            x: 133,
            y: 130,
        },
        point_t {
            x: 208,
            y: 136,
        },
        point_t {
            x: 148,
            y: 140,
        },
        point_t {
            x: 235,
            y: 158,
        },
    ],
    [
        point_t {
            x: 156,
            y: 168,
        },
        point_t {
            x: 48,
            y: 154,
        },
        point_t {
            x: 174,
            y: 95,
        },
        point_t {
            x: 265,
            y: 75,
        },
        point_t {
            x: 130,
            y: 48,
        },
        point_t {
            x: 279,
            y: 23,
        },
        point_t {
            x: 198,
            y: 48,
        },
        point_t {
            x: 140,
            y: 25,
        },
        point_t {
            x: 281,
            y: 136,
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
