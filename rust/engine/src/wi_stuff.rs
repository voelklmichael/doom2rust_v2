//! Intermission/statistics screen between levels (C: wi_stuff.c).
use crate::g_game::G_WorldDone;
use crate::overlay::Overlay;
use crate::prelude::*;
use crate::w_wad::{patch_height, patch_leftoffset, patch_topoffset, patch_width, PatchH, W_Patch};

use crate::game::GameState;
use crate::m_random::M_Random;
use crate::s_sound::{S_ChangeMusic, S_StartSoundNoOrigin};
use crate::types::{
    animenum_t, commercial, mus_dm2int, mus_inter, point_t, retail, sfx_barexp, sfx_pistol,
    sfx_pldeth, sfx_sgcock, sfx_slop, stateenum_t, NoState, ShowNextLoc, StatCount, ANIM_ALWAYS,
    ANIM_LEVEL, ANIM_RANDOM, BT_ATTACK, BT_USE, DM_KILLERSX, DM_KILLERSY, DM_MATRIXX, DM_MATRIXY,
    DM_SPACINGX, DM_TOTALSX, DM_VICTIMSX, DM_VICTIMSY, MAXPLAYERS, NG_SPACINGX, NG_STATSY, NUMMAPS,
    SCREENHEIGHT, SCREENWIDTH, SHOWNEXTLOCDELAY, SP_STATSX, SP_STATSY, SP_TIMEX, SP_TIMEY, TICRATE,
    WI_SPACINGY, WI_TITLEY,
};
use crate::v_video::V_DrawPatch;
use crate::w_wad::W_CheckNumForName;
#[derive(Copy, Clone)]
pub struct anim_t {
    pub type_0: animenum_t,
    pub period: i32,
    pub nanims: i32,
    pub loc: point_t,
    pub data1: i32,
    pub data2: i32,
    pub p: [PatchH; 3],
    pub nexttic: i32,
    pub ctr: i32,
}
const EPSD0ANIMINFO: [anim_t; 10] = [
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t { x: 224, y: 104 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t { x: 184, y: 160 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t { x: 112, y: 136 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t { x: 72, y: 112 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t { x: 88, y: 96 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t { x: 64, y: 48 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t { x: 192, y: 40 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t { x: 136, y: 16 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t { x: 80, y: 16 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t { x: 64, y: 24 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
];
const EPSD1ANIMINFO: [anim_t; 9] = [
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 / 3,
        nanims: 1,
        loc: point_t { x: 128, y: 136 },
        data1: 1,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 / 3,
        nanims: 1,
        loc: point_t { x: 128, y: 136 },
        data1: 2,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 / 3,
        nanims: 1,
        loc: point_t { x: 128, y: 136 },
        data1: 3,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 / 3,
        nanims: 1,
        loc: point_t { x: 128, y: 136 },
        data1: 4,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 / 3,
        nanims: 1,
        loc: point_t { x: 128, y: 136 },
        data1: 5,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 / 3,
        nanims: 1,
        loc: point_t { x: 128, y: 136 },
        data1: 6,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 / 3,
        nanims: 1,
        loc: point_t { x: 128, y: 136 },
        data1: 7,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 / 3,
        nanims: 3,
        loc: point_t { x: 192, y: 144 },
        data1: 8,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    anim_t {
        type_0: ANIM_LEVEL,
        period: 35 / 3,
        nanims: 1,
        loc: point_t { x: 128, y: 136 },
        data1: 8,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
];
const EPSD2ANIMINFO: [anim_t; 6] = [
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t { x: 104, y: 168 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t { x: 40, y: 136 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t { x: 160, y: 96 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t { x: 104, y: 80 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 3,
        nanims: 3,
        loc: point_t { x: 120, y: 32 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    anim_t {
        type_0: ANIM_ALWAYS,
        period: 35 / 4,
        nanims: 3,
        loc: point_t { x: 40, y: 0 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
];
pub fn WI_slamBackground(g: &mut Overlay) {
    {
        let __a2 = g.ui.intermission.background;
        V_DrawPatch(g, 0, 0, __a2);
    };
}
pub fn WI_drawLF(g: &mut Overlay) {
    let mut y: i32 = WI_TITLEY;
    if g.doomstat.gamemode != commercial || g.world.roster.wminfo.last < g.ui.intermission.NUMCMAPS
    {
        {
            let __a0 = (SCREENWIDTH
                - patch_width(
                    &g.w_wad,
                    g.ui.intermission.lnames[g.world.roster.wminfo.last as usize],
                ))
                / 2;
            let __a2 = g.ui.intermission.lnames[g.world.roster.wminfo.last as usize];
            V_DrawPatch(g, __a0, y, __a2);
        };
        y += 5 * patch_height(
            &g.w_wad,
            g.ui.intermission.lnames[g.world.roster.wminfo.last as usize],
        ) / 4;
        {
            let __a0 = (SCREENWIDTH - patch_width(&g.w_wad, g.ui.intermission.finished)) / 2;
            let __a2 = g.ui.intermission.finished;
            V_DrawPatch(g, __a0, y, __a2);
        };
    } else if (g.world.roster.wminfo.last != g.ui.intermission.NUMCMAPS)
        && g.world.roster.wminfo.last > g.ui.intermission.NUMCMAPS
    {
        // vanilla drew a fake patch whose column table pointed into the stack (undefined behaviour); nothing sensible is drawn (see docs/DEVIATIONS.md)
    }
}
pub fn WI_drawEL(g: &mut Overlay) {
    let mut y: i32 = WI_TITLEY;
    {
        let __a0 = (SCREENWIDTH - patch_width(&g.w_wad, g.ui.intermission.entering)) / 2;
        let __a2 = g.ui.intermission.entering;
        V_DrawPatch(g, __a0, y, __a2);
    };
    y += 5 * patch_height(
        &g.w_wad,
        g.ui.intermission.lnames[g.world.roster.wminfo.next as usize],
    ) / 4;
    {
        let __a0 = (SCREENWIDTH
            - patch_width(
                &g.w_wad,
                g.ui.intermission.lnames[g.world.roster.wminfo.next as usize],
            ))
            / 2;
        let __a2 = g.ui.intermission.lnames[g.world.roster.wminfo.next as usize];
        V_DrawPatch(g, __a0, y, __a2);
    };
}
pub fn WI_drawOnLnode(g: &mut Overlay, n: i32, c: &[PatchH]) {
    let mut i: i32;
    let mut left: i32;
    let mut top: i32;
    let mut right: i32;
    let mut bottom: i32;
    let mut fits: bool = false;
    i = 0;
    loop {
        left = LNODES[g.world.roster.wminfo.epsd][n as usize].x
            - patch_leftoffset(&g.w_wad, c[i as usize]);
        top = LNODES[g.world.roster.wminfo.epsd][n as usize].y
            - patch_topoffset(&g.w_wad, c[i as usize]);
        right = left + patch_width(&g.w_wad, c[i as usize]);
        bottom = top + patch_height(&g.w_wad, c[i as usize]);
        if left >= 0 && right < SCREENWIDTH && top >= 0 && bottom < SCREENHEIGHT {
            fits = true;
        } else {
            i += 1;
        }
        if !(!fits && i != 2 && c[i as usize] != PatchH::NONE) {
            break;
        }
    }
    if fits && i < 2 {
        {
            let __a0 = LNODES[g.world.roster.wminfo.epsd][n as usize].x;
            let __a1 = LNODES[g.world.roster.wminfo.epsd][n as usize].y;
            V_DrawPatch(g, __a0, __a1, c[i as usize]);
        };
    } else {
        host_print!(g, "Could not place patch on level {}", n + 1);
    };
}
pub fn WI_initAnimatedBack(g: &mut Overlay) {
    let mut a: anim_t;
    if g.doomstat.gamemode == commercial {
        return;
    }
    if g.world.roster.wminfo.epsd > 2 {
        return;
    }
    for i in 0..g.ui.intermission.NUMANIMS[g.world.roster.wminfo.epsd] {
        a = g.ui.intermission.anims[g.world.roster.wminfo.epsd][i as usize];
        a.ctr = -1;
        if a.type_0 == ANIM_ALWAYS {
            a.nexttic = g.ui.intermission.bcnt + 1 + M_Random(&mut g.m_random) % a.period;
        } else if a.type_0 == ANIM_RANDOM {
            a.nexttic = g.ui.intermission.bcnt + 1 + a.data2 + M_Random(&mut g.m_random) % a.data1;
        } else if a.type_0 == ANIM_LEVEL {
            a.nexttic = g.ui.intermission.bcnt + 1;
        }
        g.ui.intermission.anims[g.world.roster.wminfo.epsd][i as usize] = a;
    }
}
pub fn WI_updateAnimatedBack(g: &mut Overlay) {
    let mut a: anim_t;
    if g.doomstat.gamemode == commercial {
        return;
    }
    if g.world.roster.wminfo.epsd > 2 {
        return;
    }
    for i in 0..g.ui.intermission.NUMANIMS[g.world.roster.wminfo.epsd] {
        a = g.ui.intermission.anims[g.world.roster.wminfo.epsd][i as usize];
        if g.ui.intermission.bcnt == a.nexttic {
            match a.type_0 {
                ANIM_ALWAYS => {
                    a.ctr += 1;
                    if a.ctr >= a.nanims {
                        a.ctr = 0;
                    }
                    a.nexttic = g.ui.intermission.bcnt + a.period;
                }
                ANIM_RANDOM => {
                    a.ctr += 1;
                    if a.ctr == a.nanims {
                        a.ctr = -1;
                        a.nexttic =
                            g.ui.intermission.bcnt + a.data2 + M_Random(&mut g.m_random) % a.data1;
                    } else {
                        a.nexttic = g.ui.intermission.bcnt + a.period;
                    }
                }
                ANIM_LEVEL
                    if !(g.ui.intermission.state == StatCount && i == 7)
                        && g.world.roster.wminfo.next == a.data1 =>
                {
                    a.ctr += 1;
                    if a.ctr == a.nanims {
                        a.ctr -= 1;
                    }
                    a.nexttic = g.ui.intermission.bcnt + a.period;
                }
                _ => {}
            }
        }
        g.ui.intermission.anims[g.world.roster.wminfo.epsd][i as usize] = a;
    }
}
pub fn WI_drawAnimatedBack(g: &mut Overlay) {
    let mut a: anim_t;
    if g.doomstat.gamemode == commercial {
        return;
    }
    if g.world.roster.wminfo.epsd > 2 {
        return;
    }
    for i in 0..g.ui.intermission.NUMANIMS[g.world.roster.wminfo.epsd] {
        a = g.ui.intermission.anims[g.world.roster.wminfo.epsd][i as usize];
        if a.ctr >= 0 {
            V_DrawPatch(g, a.loc.x, a.loc.y, a.p[a.ctr as usize]);
        }
        g.ui.intermission.anims[g.world.roster.wminfo.epsd][i as usize] = a;
    }
}
pub fn WI_drawNum(g: &mut Overlay, mut x: i32, y: i32, mut n: i32, mut digits: i32) -> i32 {
    let fontwidth: i32 = patch_width(&g.w_wad, g.ui.intermission.num[0_usize]);

    let mut temp: i32;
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
    let neg: i32 = (n < 0) as i32;
    if neg != 0 {
        n = -n;
    }
    if n == 1994 {
        return 0;
    }
    while digits != 0 {
        digits -= 1;
        x -= fontwidth;
        {
            let __a2 = g.ui.intermission.num[(n % 10) as usize];
            V_DrawPatch(g, x, y, __a2);
        };
        n /= 10;
    }
    if neg != 0 {
        x -= 8;
        {
            let __a2 = g.ui.intermission.wiminus;
            V_DrawPatch(g, x, y, __a2);
        };
    }
    x
}
pub fn WI_drawPercent(g: &mut Overlay, x: i32, y: i32, p_0: i32) {
    if p_0 < 0 {
        return;
    }
    {
        let __a2 = g.ui.intermission.percent;
        V_DrawPatch(g, x, y, __a2);
    };
    WI_drawNum(g, x, y, p_0, -1);
}
pub fn WI_drawTime(g: &mut Overlay, mut x: i32, y: i32, t: i32) {
    let mut div: i32;
    let mut n: i32;
    if t < 0 {
        return;
    }
    if t <= 61 * 59 {
        div = 1;
        loop {
            n = t / div % 60;
            x = WI_drawNum(g, x, y, n, 2) - patch_width(&g.w_wad, g.ui.intermission.colon);
            div *= 60;
            if div == 60 || t / div != 0 {
                {
                    let __a2 = g.ui.intermission.colon;
                    V_DrawPatch(g, x, y, __a2);
                };
            }
            if t / div == 0 {
                break;
            }
        }
    } else {
        {
            let __a0 = x - patch_width(&g.w_wad, g.ui.intermission.sucks);
            let __a2 = g.ui.intermission.sucks;
            V_DrawPatch(g, __a0, y, __a2);
        };
    };
}
pub fn WI_End(g: &mut Overlay) {
    WI_loadUnloadData(g, false);
}
pub fn WI_initNoState(g: &mut Overlay) {
    g.ui.intermission.state = NoState;
    g.ui.intermission.acceleratestage = 0;
    g.ui.intermission.cnt = 10;
}
pub fn WI_updateNoState(g: &mut GameState) {
    WI_updateAnimatedBack(&mut g.overlay());
    g.ui.intermission.cnt -= 1;
    if g.ui.intermission.cnt == 0 {
        G_WorldDone(g);
    }
}
pub fn WI_initShowNextLoc(g: &mut Overlay) {
    g.ui.intermission.state = ShowNextLoc;
    g.ui.intermission.acceleratestage = 0;
    g.ui.intermission.cnt = SHOWNEXTLOCDELAY * TICRATE;
    WI_initAnimatedBack(g);
}
pub fn WI_updateShowNextLoc(g: &mut Overlay) {
    WI_updateAnimatedBack(g);
    g.ui.intermission.cnt -= 1;
    if g.ui.intermission.cnt == 0 || g.ui.intermission.acceleratestage != 0 {
        WI_initNoState(g);
    } else {
        g.ui.intermission.snl_pointeron = (g.ui.intermission.cnt & 31) < 20;
    };
}
pub fn WI_drawShowNextLoc(g: &mut Overlay) {
    let mut i: i32;
    let last: i32;
    WI_slamBackground(g);
    WI_drawAnimatedBack(g);
    if g.doomstat.gamemode != commercial {
        if g.world.roster.wminfo.epsd > 2 {
            WI_drawEL(g);
            return;
        }
        last = if g.world.roster.wminfo.last == 8 {
            g.world.roster.wminfo.next - 1
        } else {
            g.world.roster.wminfo.last
        };
        i = 0;
        while i <= last {
            {
                let __a1 = g.ui.intermission.splat;
                WI_drawOnLnode(g, i, &__a1);
            };
            i += 1;
        }
        if g.world.roster.wminfo.didsecret {
            {
                let __a1 = g.ui.intermission.splat;
                WI_drawOnLnode(g, 8, &__a1);
            };
        }
        if g.ui.intermission.snl_pointeron {
            {
                let __a0 = g.world.roster.wminfo.next;
                let __a1 = g.ui.intermission.yah;
                WI_drawOnLnode(g, __a0, &__a1);
            };
        }
    }
    if g.doomstat.gamemode != commercial || g.world.roster.wminfo.next != 30 {
        WI_drawEL(g);
    }
}
pub fn WI_drawNoState(g: &mut Overlay) {
    g.ui.intermission.snl_pointeron = true;
    WI_drawShowNextLoc(g);
}
pub fn WI_fragSum(g: &mut Overlay, playernum: usize) -> i32 {
    let mut frags_0: i32 = 0;
    for i in 0..MAXPLAYERS {
        if g.world.roster.playeringame[i] && i != playernum {
            frags_0 += g.world.roster.wminfo.plyr[playernum].frags[i];
        }
    }
    frags_0 -= g.world.roster.wminfo.plyr[playernum].frags[playernum];
    frags_0
}
pub fn WI_initDeathmatchStats(g: &mut Overlay) {
    g.ui.intermission.state = StatCount;
    g.ui.intermission.acceleratestage = 0;
    g.ui.intermission.dm_state = 1;
    g.ui.intermission.cnt_pause = TICRATE;
    for i in 0..MAXPLAYERS {
        if g.world.roster.playeringame[i] {
            for j in 0..MAXPLAYERS {
                if g.world.roster.playeringame[j] {
                    g.ui.intermission.dm_frags[i][j] = 0;
                }
            }
            g.ui.intermission.dm_totals[i] = 0;
        }
    }
    WI_initAnimatedBack(g);
}
pub fn WI_updateDeathmatchStats(g: &mut Overlay) {
    let mut stillticking: bool;
    WI_updateAnimatedBack(g);
    if g.ui.intermission.acceleratestage != 0 && g.ui.intermission.dm_state != 4 {
        g.ui.intermission.acceleratestage = 0;
        for i in 0..MAXPLAYERS {
            if g.world.roster.playeringame[i] {
                for j in 0..MAXPLAYERS {
                    if g.world.roster.playeringame[j] {
                        g.ui.intermission.dm_frags[i][j] = g.world.roster.wminfo.plyr[i].frags[j];
                    }
                }
                g.ui.intermission.dm_totals[i] = WI_fragSum(g, i);
            }
        }
        S_StartSoundNoOrigin(g, sfx_barexp);
        g.ui.intermission.dm_state = 4;
    }
    if g.ui.intermission.dm_state == 2 {
        if g.ui.intermission.bcnt & 3 == 0 {
            S_StartSoundNoOrigin(g, sfx_pistol);
        }
        stillticking = false;
        for i in 0..MAXPLAYERS {
            if g.world.roster.playeringame[i] {
                for j in 0..MAXPLAYERS {
                    if g.world.roster.playeringame[j]
                        && g.ui.intermission.dm_frags[i][j]
                            != g.world.roster.wminfo.plyr[i].frags[j]
                    {
                        if g.world.roster.wminfo.plyr[i].frags[j] < 0 {
                            g.ui.intermission.dm_frags[i][j] -= 1;
                        } else {
                            g.ui.intermission.dm_frags[i][j] += 1;
                        }
                        g.ui.intermission.dm_frags[i][j] =
                            g.ui.intermission.dm_frags[i][j].clamp(-99, 99);
                        stillticking = true;
                    }
                }
                g.ui.intermission.dm_totals[i] = WI_fragSum(g, i);
                g.ui.intermission.dm_totals[i] = g.ui.intermission.dm_totals[i].clamp(-99, 99);
            }
        }
        if !stillticking {
            S_StartSoundNoOrigin(g, sfx_barexp);
            g.ui.intermission.dm_state += 1;
        }
    } else if g.ui.intermission.dm_state == 4 {
        if g.ui.intermission.acceleratestage != 0 {
            S_StartSoundNoOrigin(g, sfx_slop);
            if g.doomstat.gamemode == commercial {
                WI_initNoState(g);
            } else {
                WI_initShowNextLoc(g);
            }
        }
    } else if g.ui.intermission.dm_state & 1 != 0 {
        g.ui.intermission.cnt_pause -= 1;
        if g.ui.intermission.cnt_pause == 0 {
            g.ui.intermission.dm_state += 1;
            g.ui.intermission.cnt_pause = TICRATE;
        }
    }
}
pub fn WI_drawDeathmatchStats(g: &mut Overlay) {
    let mut x: i32;
    let mut y: i32;

    WI_slamBackground(g);
    WI_drawAnimatedBack(g);
    WI_drawLF(g);
    {
        let __a0 = DM_TOTALSX - patch_width(&g.w_wad, g.ui.intermission.total) / 2;
        let __a2 = g.ui.intermission.total;
        V_DrawPatch(g, __a0, DM_MATRIXY - WI_SPACINGY + 10, __a2);
    };
    {
        let __a2 = g.ui.intermission.killers;
        V_DrawPatch(g, DM_KILLERSX, DM_KILLERSY, __a2);
    };
    {
        let __a2 = g.ui.intermission.victims;
        V_DrawPatch(g, DM_VICTIMSX, DM_VICTIMSY, __a2);
    };
    x = DM_MATRIXX + DM_SPACINGX;
    y = DM_MATRIXY;
    for i in 0..MAXPLAYERS {
        if g.world.roster.playeringame[i] {
            V_DrawPatch(
                g,
                x - patch_width(&g.w_wad, g.ui.intermission.p[i]) / 2,
                DM_MATRIXY - WI_SPACINGY,
                g.ui.intermission.p[i],
            );
            V_DrawPatch(
                g,
                DM_MATRIXX - patch_width(&g.w_wad, g.ui.intermission.p[i]) / 2,
                y,
                g.ui.intermission.p[i],
            );
            if i == g.ui.intermission.me {
                {
                    let __a0 = x - patch_width(&g.w_wad, g.ui.intermission.p[i]) / 2;
                    let __a2 = g.ui.intermission.bstar;
                    V_DrawPatch(g, __a0, DM_MATRIXY - WI_SPACINGY, __a2);
                };
                {
                    let __a0 = DM_MATRIXX - patch_width(&g.w_wad, g.ui.intermission.p[i]) / 2;
                    let __a2 = g.ui.intermission.star;
                    V_DrawPatch(g, __a0, y, __a2);
                };
            }
        }
        x += DM_SPACINGX;
        y += WI_SPACINGY;
    }
    y = DM_MATRIXY + 10;
    let w: i32 = patch_width(&g.w_wad, g.ui.intermission.num[0_usize]);
    for i in 0..MAXPLAYERS {
        x = DM_MATRIXX + DM_SPACINGX;
        if g.world.roster.playeringame[i] {
            for j in 0..MAXPLAYERS {
                if g.world.roster.playeringame[j] {
                    {
                        let __a2 = g.ui.intermission.dm_frags[i][j];
                        WI_drawNum(g, x + w, y, __a2, 2);
                    };
                }
                x += DM_SPACINGX;
            }
            {
                let __a2 = g.ui.intermission.dm_totals[i];
                WI_drawNum(g, DM_TOTALSX + w, y, __a2, 2);
            };
        }
        y += WI_SPACINGY;
    }
}
pub fn WI_initNetgameStats(g: &mut Overlay) {
    g.ui.intermission.state = StatCount;
    g.ui.intermission.acceleratestage = 0;
    g.ui.intermission.ng_state = 1;
    g.ui.intermission.cnt_pause = TICRATE;
    for i in 0..MAXPLAYERS {
        if !(!g.world.roster.playeringame[i]) {
            g.ui.intermission.cnt_frags[i] = 0;
            g.ui.intermission.cnt_secret[i] = g.ui.intermission.cnt_frags[i];
            g.ui.intermission.cnt_items[i] = g.ui.intermission.cnt_secret[i];
            g.ui.intermission.cnt_kills[i] = g.ui.intermission.cnt_items[i];
            g.ui.intermission.dofrags += WI_fragSum(g, i);
        }
    }
    g.ui.intermission.dofrags = (g.ui.intermission.dofrags != 0) as i32;
    WI_initAnimatedBack(g);
}
pub fn WI_updateNetgameStats(g: &mut Overlay) {
    let mut fsum: i32;
    let mut stillticking: bool;
    WI_updateAnimatedBack(g);
    if g.ui.intermission.acceleratestage != 0 && g.ui.intermission.ng_state != 10 {
        g.ui.intermission.acceleratestage = 0;
        for i in 0..MAXPLAYERS {
            if !(!g.world.roster.playeringame[i]) {
                g.ui.intermission.cnt_kills[i] =
                    g.world.roster.wminfo.plyr[i].skills * 100 / g.world.roster.wminfo.maxkills;
                g.ui.intermission.cnt_items[i] =
                    g.world.roster.wminfo.plyr[i].sitems * 100 / g.world.roster.wminfo.maxitems;
                g.ui.intermission.cnt_secret[i] =
                    g.world.roster.wminfo.plyr[i].ssecret * 100 / g.world.roster.wminfo.maxsecret;
                if g.ui.intermission.dofrags != 0 {
                    g.ui.intermission.cnt_frags[i] = WI_fragSum(g, i);
                }
            }
        }
        S_StartSoundNoOrigin(g, sfx_barexp);
        g.ui.intermission.ng_state = 10;
    }
    if g.ui.intermission.ng_state == 2 {
        if g.ui.intermission.bcnt & 3 == 0 {
            S_StartSoundNoOrigin(g, sfx_pistol);
        }
        stillticking = false;
        for i in 0..MAXPLAYERS {
            if !(!g.world.roster.playeringame[i]) {
                g.ui.intermission.cnt_kills[i] += 2;
                if g.ui.intermission.cnt_kills[i]
                    >= g.world.roster.wminfo.plyr[i].skills * 100 / g.world.roster.wminfo.maxkills
                {
                    g.ui.intermission.cnt_kills[i] =
                        g.world.roster.wminfo.plyr[i].skills * 100 / g.world.roster.wminfo.maxkills;
                } else {
                    stillticking = true;
                }
            }
        }
        if !stillticking {
            S_StartSoundNoOrigin(g, sfx_barexp);
            g.ui.intermission.ng_state += 1;
        }
    } else if g.ui.intermission.ng_state == 4 {
        if g.ui.intermission.bcnt & 3 == 0 {
            S_StartSoundNoOrigin(g, sfx_pistol);
        }
        stillticking = false;
        for i in 0..MAXPLAYERS {
            if !(!g.world.roster.playeringame[i]) {
                g.ui.intermission.cnt_items[i] += 2;
                if g.ui.intermission.cnt_items[i]
                    >= g.world.roster.wminfo.plyr[i].sitems * 100 / g.world.roster.wminfo.maxitems
                {
                    g.ui.intermission.cnt_items[i] =
                        g.world.roster.wminfo.plyr[i].sitems * 100 / g.world.roster.wminfo.maxitems;
                } else {
                    stillticking = true;
                }
            }
        }
        if !stillticking {
            S_StartSoundNoOrigin(g, sfx_barexp);
            g.ui.intermission.ng_state += 1;
        }
    } else if g.ui.intermission.ng_state == 6 {
        if g.ui.intermission.bcnt & 3 == 0 {
            S_StartSoundNoOrigin(g, sfx_pistol);
        }
        stillticking = false;
        for i in 0..MAXPLAYERS {
            if !(!g.world.roster.playeringame[i]) {
                g.ui.intermission.cnt_secret[i] += 2;
                if g.ui.intermission.cnt_secret[i]
                    >= g.world.roster.wminfo.plyr[i].ssecret * 100 / g.world.roster.wminfo.maxsecret
                {
                    g.ui.intermission.cnt_secret[i] = g.world.roster.wminfo.plyr[i].ssecret * 100
                        / g.world.roster.wminfo.maxsecret;
                } else {
                    stillticking = true;
                }
            }
        }
        if !stillticking {
            S_StartSoundNoOrigin(g, sfx_barexp);
            g.ui.intermission.ng_state += 1 + 2 * (g.ui.intermission.dofrags == 0) as i32;
        }
    } else if g.ui.intermission.ng_state == 8 {
        if g.ui.intermission.bcnt & 3 == 0 {
            S_StartSoundNoOrigin(g, sfx_pistol);
        }
        stillticking = false;
        for i in 0..MAXPLAYERS {
            if !(!g.world.roster.playeringame[i]) {
                g.ui.intermission.cnt_frags[i] += 1;
                fsum = WI_fragSum(g, i);
                if g.ui.intermission.cnt_frags[i] >= fsum {
                    g.ui.intermission.cnt_frags[i] = fsum;
                } else {
                    stillticking = true;
                }
            }
        }
        if !stillticking {
            S_StartSoundNoOrigin(g, sfx_pldeth);
            g.ui.intermission.ng_state += 1;
        }
    } else if g.ui.intermission.ng_state == 10 {
        if g.ui.intermission.acceleratestage != 0 {
            S_StartSoundNoOrigin(g, sfx_sgcock);
            if g.doomstat.gamemode == commercial {
                WI_initNoState(g);
            } else {
                WI_initShowNextLoc(g);
            }
        }
    } else if g.ui.intermission.ng_state & 1 != 0 {
        g.ui.intermission.cnt_pause -= 1;
        if g.ui.intermission.cnt_pause == 0 {
            g.ui.intermission.ng_state += 1;
            g.ui.intermission.cnt_pause = TICRATE;
        }
    }
}
pub fn WI_drawNetgameStats(g: &mut Overlay) {
    let mut x: i32;
    let mut y: i32;
    let pwidth: i32 = patch_width(&g.w_wad, g.ui.intermission.percent);
    WI_slamBackground(g);
    WI_drawAnimatedBack(g);
    WI_drawLF(g);
    {
        let __a0 = 32
            + patch_width(&g.w_wad, g.ui.intermission.star) / 2
            + 32 * (g.ui.intermission.dofrags == 0) as i32
            + NG_SPACINGX
            - patch_width(&g.w_wad, g.ui.intermission.kills);
        let __a2 = g.ui.intermission.kills;
        V_DrawPatch(g, __a0, NG_STATSY, __a2);
    };
    {
        let __a0 = 32
            + patch_width(&g.w_wad, g.ui.intermission.star) / 2
            + 32 * (g.ui.intermission.dofrags == 0) as i32
            + 2 * NG_SPACINGX
            - patch_width(&g.w_wad, g.ui.intermission.items);
        let __a2 = g.ui.intermission.items;
        V_DrawPatch(g, __a0, NG_STATSY, __a2);
    };
    {
        let __a0 = 32
            + patch_width(&g.w_wad, g.ui.intermission.star) / 2
            + 32 * (g.ui.intermission.dofrags == 0) as i32
            + 3 * NG_SPACINGX
            - patch_width(&g.w_wad, g.ui.intermission.secret);
        let __a2 = g.ui.intermission.secret;
        V_DrawPatch(g, __a0, NG_STATSY, __a2);
    };
    if g.ui.intermission.dofrags != 0 {
        {
            let __a0 = 32
                + patch_width(&g.w_wad, g.ui.intermission.star) / 2
                + 32 * (g.ui.intermission.dofrags == 0) as i32
                + 4 * NG_SPACINGX
                - patch_width(&g.w_wad, g.ui.intermission.frags);
            let __a2 = g.ui.intermission.frags;
            V_DrawPatch(g, __a0, NG_STATSY, __a2);
        };
    }
    y = NG_STATSY + patch_height(&g.w_wad, g.ui.intermission.kills);
    for i in 0..MAXPLAYERS {
        if !(!g.world.roster.playeringame[i]) {
            x = 32
                + patch_width(&g.w_wad, g.ui.intermission.star) / 2
                + 32 * (g.ui.intermission.dofrags == 0) as i32;
            V_DrawPatch(
                g,
                x - patch_width(&g.w_wad, g.ui.intermission.p[i]),
                y,
                g.ui.intermission.p[i],
            );
            if i == g.ui.intermission.me {
                {
                    let __a0 = x - patch_width(&g.w_wad, g.ui.intermission.p[i]);
                    let __a2 = g.ui.intermission.star;
                    V_DrawPatch(g, __a0, y, __a2);
                };
            }
            x += NG_SPACINGX;
            {
                let __a2 = g.ui.intermission.cnt_kills[i];
                WI_drawPercent(g, x - pwidth, y + 10, __a2);
            };
            x += NG_SPACINGX;
            {
                let __a2 = g.ui.intermission.cnt_items[i];
                WI_drawPercent(g, x - pwidth, y + 10, __a2);
            };
            x += NG_SPACINGX;
            {
                let __a2 = g.ui.intermission.cnt_secret[i];
                WI_drawPercent(g, x - pwidth, y + 10, __a2);
            };
            x += NG_SPACINGX;
            if g.ui.intermission.dofrags != 0 {
                {
                    let __a2 = g.ui.intermission.cnt_frags[i];
                    WI_drawNum(g, x, y + 10, __a2, -1);
                };
            }
            y += WI_SPACINGY;
        }
    }
}
pub fn WI_initStats(g: &mut Overlay) {
    g.ui.intermission.state = StatCount;
    g.ui.intermission.acceleratestage = 0;
    g.ui.intermission.sp_state = 1;
    g.ui.intermission.cnt_secret[0_usize] = -1;
    g.ui.intermission.cnt_items[0_usize] = g.ui.intermission.cnt_secret[0_usize];
    g.ui.intermission.cnt_kills[0_usize] = g.ui.intermission.cnt_items[0_usize];
    g.ui.intermission.cnt_par = -1;
    g.ui.intermission.cnt_time = g.ui.intermission.cnt_par;
    g.ui.intermission.cnt_pause = TICRATE;
    WI_initAnimatedBack(g);
}
pub fn WI_updateStats(g: &mut Overlay) {
    WI_updateAnimatedBack(g);
    if g.ui.intermission.acceleratestage != 0 && g.ui.intermission.sp_state != 10 {
        g.ui.intermission.acceleratestage = 0;
        g.ui.intermission.cnt_kills[0_usize] =
            g.world.roster.wminfo.plyr[g.ui.intermission.me].skills * 100
                / g.world.roster.wminfo.maxkills;
        g.ui.intermission.cnt_items[0_usize] =
            g.world.roster.wminfo.plyr[g.ui.intermission.me].sitems * 100
                / g.world.roster.wminfo.maxitems;
        g.ui.intermission.cnt_secret[0_usize] =
            g.world.roster.wminfo.plyr[g.ui.intermission.me].ssecret * 100
                / g.world.roster.wminfo.maxsecret;
        g.ui.intermission.cnt_time =
            g.world.roster.wminfo.plyr[g.ui.intermission.me].stime / TICRATE;
        g.ui.intermission.cnt_par = g.world.roster.wminfo.partime / TICRATE;
        S_StartSoundNoOrigin(g, sfx_barexp);
        g.ui.intermission.sp_state = 10;
    }
    if g.ui.intermission.sp_state == 2 {
        g.ui.intermission.cnt_kills[0_usize] += 2;
        if g.ui.intermission.bcnt & 3 == 0 {
            S_StartSoundNoOrigin(g, sfx_pistol);
        }
        if g.ui.intermission.cnt_kills[0_usize]
            >= g.world.roster.wminfo.plyr[g.ui.intermission.me].skills * 100
                / g.world.roster.wminfo.maxkills
        {
            g.ui.intermission.cnt_kills[0_usize] =
                g.world.roster.wminfo.plyr[g.ui.intermission.me].skills * 100
                    / g.world.roster.wminfo.maxkills;
            S_StartSoundNoOrigin(g, sfx_barexp);
            g.ui.intermission.sp_state += 1;
        }
    } else if g.ui.intermission.sp_state == 4 {
        g.ui.intermission.cnt_items[0_usize] += 2;
        if g.ui.intermission.bcnt & 3 == 0 {
            S_StartSoundNoOrigin(g, sfx_pistol);
        }
        if g.ui.intermission.cnt_items[0_usize]
            >= g.world.roster.wminfo.plyr[g.ui.intermission.me].sitems * 100
                / g.world.roster.wminfo.maxitems
        {
            g.ui.intermission.cnt_items[0_usize] =
                g.world.roster.wminfo.plyr[g.ui.intermission.me].sitems * 100
                    / g.world.roster.wminfo.maxitems;
            S_StartSoundNoOrigin(g, sfx_barexp);
            g.ui.intermission.sp_state += 1;
        }
    } else if g.ui.intermission.sp_state == 6 {
        g.ui.intermission.cnt_secret[0_usize] += 2;
        if g.ui.intermission.bcnt & 3 == 0 {
            S_StartSoundNoOrigin(g, sfx_pistol);
        }
        if g.ui.intermission.cnt_secret[0_usize]
            >= g.world.roster.wminfo.plyr[g.ui.intermission.me].ssecret * 100
                / g.world.roster.wminfo.maxsecret
        {
            g.ui.intermission.cnt_secret[0_usize] =
                g.world.roster.wminfo.plyr[g.ui.intermission.me].ssecret * 100
                    / g.world.roster.wminfo.maxsecret;
            S_StartSoundNoOrigin(g, sfx_barexp);
            g.ui.intermission.sp_state += 1;
        }
    } else if g.ui.intermission.sp_state == 8 {
        if g.ui.intermission.bcnt & 3 == 0 {
            S_StartSoundNoOrigin(g, sfx_pistol);
        }
        g.ui.intermission.cnt_time += 3;
        if g.ui.intermission.cnt_time
            >= g.world.roster.wminfo.plyr[g.ui.intermission.me].stime / TICRATE
        {
            g.ui.intermission.cnt_time =
                g.world.roster.wminfo.plyr[g.ui.intermission.me].stime / TICRATE;
        }
        g.ui.intermission.cnt_par += 3;
        if g.ui.intermission.cnt_par >= g.world.roster.wminfo.partime / TICRATE {
            g.ui.intermission.cnt_par = g.world.roster.wminfo.partime / TICRATE;
            if g.ui.intermission.cnt_time
                >= g.world.roster.wminfo.plyr[g.ui.intermission.me].stime / TICRATE
            {
                S_StartSoundNoOrigin(g, sfx_barexp);
                g.ui.intermission.sp_state += 1;
            }
        }
    } else if g.ui.intermission.sp_state == 10 {
        if g.ui.intermission.acceleratestage != 0 {
            S_StartSoundNoOrigin(g, sfx_sgcock);
            if g.doomstat.gamemode == commercial {
                WI_initNoState(g);
            } else {
                WI_initShowNextLoc(g);
            }
        }
    } else if g.ui.intermission.sp_state & 1 != 0 {
        g.ui.intermission.cnt_pause -= 1;
        if g.ui.intermission.cnt_pause == 0 {
            g.ui.intermission.sp_state += 1;
            g.ui.intermission.cnt_pause = TICRATE;
        }
    }
}
pub fn WI_drawStats(g: &mut Overlay) {
    let lh: i32 = 3 * patch_height(&g.w_wad, g.ui.intermission.num[0_usize]) / 2;
    WI_slamBackground(g);
    WI_drawAnimatedBack(g);
    WI_drawLF(g);
    {
        let __a2 = g.ui.intermission.kills;
        V_DrawPatch(g, SP_STATSX, SP_STATSY, __a2);
    };
    {
        let __a2 = g.ui.intermission.cnt_kills[0_usize];
        WI_drawPercent(g, SCREENWIDTH - SP_STATSX, SP_STATSY, __a2);
    };
    {
        let __a2 = g.ui.intermission.items;
        V_DrawPatch(g, SP_STATSX, SP_STATSY + lh, __a2);
    };
    {
        let __a2 = g.ui.intermission.cnt_items[0_usize];
        WI_drawPercent(g, SCREENWIDTH - SP_STATSX, SP_STATSY + lh, __a2);
    };
    {
        let __a2 = g.ui.intermission.sp_secret;
        V_DrawPatch(g, SP_STATSX, SP_STATSY + 2 * lh, __a2);
    };
    {
        let __a2 = g.ui.intermission.cnt_secret[0_usize];
        WI_drawPercent(g, SCREENWIDTH - SP_STATSX, SP_STATSY + 2 * lh, __a2);
    };
    {
        let __a2 = g.ui.intermission.timepatch;
        V_DrawPatch(g, SP_TIMEX, SP_TIMEY, __a2);
    };
    {
        let __a2 = g.ui.intermission.cnt_time;
        WI_drawTime(g, SCREENWIDTH / 2 - SP_TIMEX, SP_TIMEY, __a2);
    };
    if g.world.roster.wminfo.epsd < 3 {
        {
            let __a2 = g.ui.intermission.par;
            V_DrawPatch(g, SCREENWIDTH / 2 + SP_TIMEX, SP_TIMEY, __a2);
        };
        {
            let __a2 = g.ui.intermission.cnt_par;
            WI_drawTime(g, SCREENWIDTH - SP_TIMEX, SP_TIMEY, __a2);
        };
    }
}
pub fn WI_checkForAccelerate(g: &mut Overlay) {
    for i in 0..MAXPLAYERS {
        if g.world.roster.playeringame[i] {
            let player = &mut g.world.roster.players[i];
            if player.cmd.buttons as i32 & BT_ATTACK != 0 {
                if !player.attackdown {
                    g.ui.intermission.acceleratestage = 1;
                }
                player.attackdown = true;
            } else {
                player.attackdown = false;
            }
            if player.cmd.buttons as i32 & BT_USE != 0 {
                if !player.usedown {
                    g.ui.intermission.acceleratestage = 1;
                }
                player.usedown = true;
            } else {
                player.usedown = false;
            }
        }
    }
}
pub fn WI_Ticker(g: &mut GameState) {
    g.ui.intermission.bcnt += 1;
    if g.ui.intermission.bcnt == 1 {
        if g.doomstat.gamemode == commercial {
            S_ChangeMusic(g, mus_dm2int, true);
        } else {
            S_ChangeMusic(g, mus_inter, true);
        }
    }
    WI_checkForAccelerate(&mut g.overlay());
    match g.ui.intermission.state {
        0 => {
            if g.rules.deathmatch != 0 {
                WI_updateDeathmatchStats(&mut g.overlay());
            } else if g.rules.netgame {
                WI_updateNetgameStats(&mut g.overlay());
            } else {
                WI_updateStats(&mut g.overlay());
            }
        }
        1 => {
            WI_updateShowNextLoc(&mut g.overlay());
        }
        -1 => {
            WI_updateNoState(g);
        }
        _ => {}
    };
}
fn wi_patch(g: &mut Overlay, load: bool, name: &str) -> PatchH {
    if load {
        W_Patch(&g.w_wad, name)
    } else {
        PatchH::NONE
    }
}
/// Loads (`load`) or releases the intermission patches.
fn WI_loadUnloadData(g: &mut Overlay, load: bool) {
    if g.doomstat.gamemode == commercial {
        for i in 0..g.ui.intermission.NUMCMAPS {
            let name_s: String = ::alloc::format!("CWILV{:02}", i);
            let p = wi_patch(g, load, &name_s);
            g.ui.intermission.lnames[i as usize] = p;
        }
    } else {
        for i in 0..NUMMAPS {
            let name_s: String = ::alloc::format!("WILV{}{}", g.world.roster.wminfo.epsd, i);
            let p = wi_patch(g, load, &name_s);
            g.ui.intermission.lnames[i] = p;
        }
        g.ui.intermission.yah[0] = wi_patch(g, load, "WIURH0");
        g.ui.intermission.yah[1] = wi_patch(g, load, "WIURH1");
        g.ui.intermission.splat[0] = wi_patch(g, load, "WISPLAT");
        if g.world.roster.wminfo.epsd < 3 {
            let e = g.world.roster.wminfo.epsd;
            for j in 0..g.ui.intermission.NUMANIMS[e] as usize {
                for i in 0..g.ui.intermission.anims[e][j].nanims as usize {
                    if e != 1 || j != 8 {
                        let name_s: String = ::alloc::format!("WIA{}{:02}{:02}", e, j, i);
                        let p = wi_patch(g, load, &name_s);
                        g.ui.intermission.anims[e][j].p[i] = p;
                    } else {
                        g.ui.intermission.anims[e][j].p[i] = g.ui.intermission.anims[1][4].p[i];
                    }
                }
            }
        }
    }
    g.ui.intermission.wiminus = wi_patch(g, load, "WIMINUS");
    for i in 0..10usize {
        let name_s: String = ::alloc::format!("WINUM{}", i);
        g.ui.intermission.num[i] = wi_patch(g, load, &name_s);
    }
    g.ui.intermission.percent = wi_patch(g, load, "WIPCNT");
    g.ui.intermission.finished = wi_patch(g, load, "WIF");
    g.ui.intermission.entering = wi_patch(g, load, "WIENTER");
    g.ui.intermission.kills = wi_patch(g, load, "WIOSTK");
    g.ui.intermission.secret = wi_patch(g, load, "WIOSTS");
    g.ui.intermission.sp_secret = wi_patch(g, load, "WISCRT2");
    let items = if W_CheckNumForName(&g.w_wad, "WIOBJ") >= 0
        && g.rules.netgame
        && g.rules.deathmatch == 0
    {
        "WIOBJ"
    } else {
        "WIOSTI"
    };
    g.ui.intermission.items = wi_patch(g, load, items);
    g.ui.intermission.frags = wi_patch(g, load, "WIFRGS");
    g.ui.intermission.colon = wi_patch(g, load, "WICOLON");
    g.ui.intermission.timepatch = wi_patch(g, load, "WITIME");
    g.ui.intermission.sucks = wi_patch(g, load, "WISUCKS");
    g.ui.intermission.par = wi_patch(g, load, "WIPAR");
    g.ui.intermission.killers = wi_patch(g, load, "WIKILRS");
    g.ui.intermission.victims = wi_patch(g, load, "WIVCTMS");
    g.ui.intermission.total = wi_patch(g, load, "WIMSTT");
    for i in 0..MAXPLAYERS {
        let name_s: String = ::alloc::format!("STPB{}", i);
        g.ui.intermission.p[i] = wi_patch(g, load, &name_s);
        let name_s: String = ::alloc::format!("WIBP{}", i + 1);
        g.ui.intermission.bp[i] = wi_patch(g, load, &name_s);
    }
    let name_s: String = if g.doomstat.gamemode == commercial
        || (g.doomstat.gamemode == retail && g.world.roster.wminfo.epsd == 3)
    {
        String::from("INTERPIC")
    } else {
        ::alloc::format!("WIMAP{}", g.world.roster.wminfo.epsd)
    };
    g.ui.intermission.background = wi_patch(g, load, &name_s);
}
pub fn WI_loadData(g: &mut Overlay) {
    let n = if g.doomstat.gamemode == commercial {
        32
    } else {
        NUMMAPS
    };
    if g.doomstat.gamemode == commercial {
        g.ui.intermission.NUMCMAPS = 32;
    }
    g.ui.intermission.lnames = vec![PatchH::NONE; n];
    WI_loadUnloadData(g, true);
    g.ui.intermission.star = W_Patch(&g.w_wad, "STFST01");
    g.ui.intermission.bstar = W_Patch(&g.w_wad, "STFDEAD0");
}
pub fn WI_Drawer(g: &mut Overlay) {
    match g.ui.intermission.state {
        0 => {
            if g.rules.deathmatch != 0 {
                WI_drawDeathmatchStats(g);
            } else if g.rules.netgame {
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
pub fn WI_initVariables(g: &mut Overlay) {
    g.ui.intermission.acceleratestage = 0;
    g.ui.intermission.bcnt = 0;
    g.ui.intermission.cnt = g.ui.intermission.bcnt;
    g.ui.intermission.firstrefresh = 1;
    g.ui.intermission.me = g.world.roster.wminfo.pnum;
    if g.world.roster.wminfo.maxkills == 0 {
        g.world.roster.wminfo.maxkills = 1;
    }
    if g.world.roster.wminfo.maxitems == 0 {
        g.world.roster.wminfo.maxitems = 1;
    }
    if g.world.roster.wminfo.maxsecret == 0 {
        g.world.roster.wminfo.maxsecret = 1;
    }
    if g.doomstat.gamemode != retail && g.world.roster.wminfo.epsd > 2 {
        g.world.roster.wminfo.epsd -= 3;
    }
}
pub fn WI_Start(g: &mut Overlay) {
    WI_initVariables(g);
    WI_loadData(g);
    if g.rules.deathmatch != 0 {
        WI_initDeathmatchStats(g);
    } else if g.rules.netgame {
        WI_initNetgameStats(g);
    } else {
        WI_initStats(g);
    };
}
pub fn wi_stuff_static_init(g: &mut Overlay) {
    g.ui.intermission.anims = [
        EPSD0ANIMINFO.to_vec(),
        EPSD1ANIMINFO.to_vec(),
        EPSD2ANIMINFO.to_vec(),
    ];
    g.ui.intermission.NUMANIMS = [
        ::core::mem::size_of::<[anim_t; 10]>().wrapping_div(::core::mem::size_of::<anim_t>())
            as i32,
        ::core::mem::size_of::<[anim_t; 9]>().wrapping_div(::core::mem::size_of::<anim_t>()) as i32,
        ::core::mem::size_of::<[anim_t; 6]>().wrapping_div(::core::mem::size_of::<anim_t>()) as i32,
        0,
    ];
}

pub struct WiStuffState {
    anims: [Vec<anim_t>; 3],
    p: [PatchH; 4],
    state: stateenum_t,

    NUMANIMS: [i32; 4],
    acceleratestage: i32,
    me: usize,
    cnt: i32,
    bcnt: i32,
    firstrefresh: i32,
    cnt_kills: [i32; 4],
    cnt_items: [i32; 4],
    cnt_secret: [i32; 4],
    cnt_time: i32,
    cnt_par: i32,
    cnt_pause: i32,
    NUMCMAPS: i32,
    yah: [PatchH; 3],
    splat: [PatchH; 2],
    percent: PatchH,
    colon: PatchH,
    num: [PatchH; 10],
    wiminus: PatchH,
    finished: PatchH,
    entering: PatchH,
    sp_secret: PatchH,
    kills: PatchH,
    secret: PatchH,
    items: PatchH,
    frags: PatchH,
    timepatch: PatchH,
    par: PatchH,
    sucks: PatchH,
    killers: PatchH,
    victims: PatchH,
    total: PatchH,
    star: PatchH,
    bstar: PatchH,
    bp: [PatchH; 4],
    lnames: Vec<PatchH>,
    background: PatchH,
    snl_pointeron: bool,
    dm_state: i32,
    dm_frags: [[i32; 4]; 4],
    dm_totals: [i32; 4],
    cnt_frags: [i32; 4],
    dofrags: i32,
    ng_state: i32,
    sp_state: i32,
}
impl WiStuffState {
    pub const fn new() -> Self {
        Self {
            anims: [Vec::new(), Vec::new(), Vec::new()],
            p: [PatchH::NONE; 4],
            state: StatCount,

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
            yah: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
            splat: [PatchH::NONE, PatchH::NONE],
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
            snl_pointeron: false,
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

pub static LNODES: [[point_t; 9]; 4] = [
    [
        point_t { x: 185, y: 164 },
        point_t { x: 148, y: 143 },
        point_t { x: 69, y: 122 },
        point_t { x: 209, y: 102 },
        point_t { x: 116, y: 89 },
        point_t { x: 166, y: 55 },
        point_t { x: 71, y: 56 },
        point_t { x: 135, y: 29 },
        point_t { x: 71, y: 24 },
    ],
    [
        point_t { x: 254, y: 25 },
        point_t { x: 97, y: 50 },
        point_t { x: 188, y: 64 },
        point_t { x: 128, y: 78 },
        point_t { x: 214, y: 92 },
        point_t { x: 133, y: 130 },
        point_t { x: 208, y: 136 },
        point_t { x: 148, y: 140 },
        point_t { x: 235, y: 158 },
    ],
    [
        point_t { x: 156, y: 168 },
        point_t { x: 48, y: 154 },
        point_t { x: 174, y: 95 },
        point_t { x: 265, y: 75 },
        point_t { x: 130, y: 48 },
        point_t { x: 279, y: 23 },
        point_t { x: 198, y: 48 },
        point_t { x: 140, y: 25 },
        point_t { x: 281, y: 136 },
    ],
    [point_t { x: 0, y: 0 }; 9],
];
