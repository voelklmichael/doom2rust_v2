//! Intermission/statistics screen between levels (C: wi_stuff.c).
use crate::g_game::world_done;
use crate::overlay::Overlay;
use crate::prelude::*;
use crate::types::*;
use crate::w_wad::PatchH;

use crate::game::GameState;
use crate::s_sound::{change_music, start_sound_no_origin};
use crate::types::{
    GameMode, BT_ATTACK, BT_USE, MAXPLAYERS, SCREENHEIGHT, SCREENWIDTH, SFX_BAREXP, SFX_PISTOL,
    SFX_PLDETH, SFX_SLOP, TICRATE,
};
use crate::v_video::v_draw_patch;
#[derive(Copy, Clone)]
pub struct Anim {
    pub type_0: Animenum,
    pub period: i32,
    pub nanims: i32,
    pub loc: Point,
    pub data1: i32,
    pub data2: i32,
    pub p: [PatchH; 3],
    pub nexttic: i32,
    pub ctr: i32,
}
const EPSD0ANIMINFO: [Anim; 10] = [
    Anim {
        type_0: Animenum::Always,
        period: 35 / 3,
        nanims: 3,
        loc: Point { x: 224, y: 104 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    Anim {
        type_0: Animenum::Always,
        period: 35 / 3,
        nanims: 3,
        loc: Point { x: 184, y: 160 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    Anim {
        type_0: Animenum::Always,
        period: 35 / 3,
        nanims: 3,
        loc: Point { x: 112, y: 136 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    Anim {
        type_0: Animenum::Always,
        period: 35 / 3,
        nanims: 3,
        loc: Point { x: 72, y: 112 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    Anim {
        type_0: Animenum::Always,
        period: 35 / 3,
        nanims: 3,
        loc: Point { x: 88, y: 96 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    Anim {
        type_0: Animenum::Always,
        period: 35 / 3,
        nanims: 3,
        loc: Point { x: 64, y: 48 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    Anim {
        type_0: Animenum::Always,
        period: 35 / 3,
        nanims: 3,
        loc: Point { x: 192, y: 40 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    Anim {
        type_0: Animenum::Always,
        period: 35 / 3,
        nanims: 3,
        loc: Point { x: 136, y: 16 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    Anim {
        type_0: Animenum::Always,
        period: 35 / 3,
        nanims: 3,
        loc: Point { x: 80, y: 16 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    Anim {
        type_0: Animenum::Always,
        period: 35 / 3,
        nanims: 3,
        loc: Point { x: 64, y: 24 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
];
const EPSD1ANIMINFO: [Anim; 9] = [
    Anim {
        type_0: Animenum::Level,
        period: 35 / 3,
        nanims: 1,
        loc: Point { x: 128, y: 136 },
        data1: 1,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    Anim {
        type_0: Animenum::Level,
        period: 35 / 3,
        nanims: 1,
        loc: Point { x: 128, y: 136 },
        data1: 2,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    Anim {
        type_0: Animenum::Level,
        period: 35 / 3,
        nanims: 1,
        loc: Point { x: 128, y: 136 },
        data1: 3,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    Anim {
        type_0: Animenum::Level,
        period: 35 / 3,
        nanims: 1,
        loc: Point { x: 128, y: 136 },
        data1: 4,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    Anim {
        type_0: Animenum::Level,
        period: 35 / 3,
        nanims: 1,
        loc: Point { x: 128, y: 136 },
        data1: 5,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    Anim {
        type_0: Animenum::Level,
        period: 35 / 3,
        nanims: 1,
        loc: Point { x: 128, y: 136 },
        data1: 6,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    Anim {
        type_0: Animenum::Level,
        period: 35 / 3,
        nanims: 1,
        loc: Point { x: 128, y: 136 },
        data1: 7,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    Anim {
        type_0: Animenum::Level,
        period: 35 / 3,
        nanims: 3,
        loc: Point { x: 192, y: 144 },
        data1: 8,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    Anim {
        type_0: Animenum::Level,
        period: 35 / 3,
        nanims: 1,
        loc: Point { x: 128, y: 136 },
        data1: 8,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
];
const EPSD2ANIMINFO: [Anim; 6] = [
    Anim {
        type_0: Animenum::Always,
        period: 35 / 3,
        nanims: 3,
        loc: Point { x: 104, y: 168 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    Anim {
        type_0: Animenum::Always,
        period: 35 / 3,
        nanims: 3,
        loc: Point { x: 40, y: 136 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    Anim {
        type_0: Animenum::Always,
        period: 35 / 3,
        nanims: 3,
        loc: Point { x: 160, y: 96 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    Anim {
        type_0: Animenum::Always,
        period: 35 / 3,
        nanims: 3,
        loc: Point { x: 104, y: 80 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    Anim {
        type_0: Animenum::Always,
        period: 35 / 3,
        nanims: 3,
        loc: Point { x: 120, y: 32 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
    Anim {
        type_0: Animenum::Always,
        period: 35 / 4,
        nanims: 3,
        loc: Point { x: 40, y: 0 },
        data1: 0,
        data2: 0,
        p: [PatchH::NONE, PatchH::NONE, PatchH::NONE],
        nexttic: 0,
        ctr: 0,
    },
];
pub fn slam_background(g: &mut Overlay) {
    v_draw_patch(g, 0, 0, g.ui.intermission.background);
}
pub fn draw_lf(g: &mut Overlay) {
    let mut y: i32 = WI_TITLEY;
    if g.doomstat.gamemode != GameMode::Commercial
        || g.world.roster.wminfo.last < g.ui.intermission.numcmaps
    {
        v_draw_patch(
            g,
            (SCREENWIDTH
                - g.w_wad
                    .patch_width(g.ui.intermission.lnames[g.world.roster.wminfo.last]))
                / 2,
            y,
            g.ui.intermission.lnames[g.world.roster.wminfo.last],
        );
        y += 5 * g
            .w_wad
            .patch_height(g.ui.intermission.lnames[g.world.roster.wminfo.last])
            / 4;
        v_draw_patch(
            g,
            (SCREENWIDTH - g.w_wad.patch_width(g.ui.intermission.finished)) / 2,
            y,
            g.ui.intermission.finished,
        );
    } else if (g.world.roster.wminfo.last != g.ui.intermission.numcmaps)
        && g.world.roster.wminfo.last > g.ui.intermission.numcmaps
    {
        // vanilla drew a fake patch whose column table pointed into the stack (undefined behaviour); nothing sensible is drawn (see docs/DEVIATIONS.md)
    }
}
pub fn draw_el(g: &mut Overlay) {
    let mut y: i32 = WI_TITLEY;
    v_draw_patch(
        g,
        (SCREENWIDTH - g.w_wad.patch_width(g.ui.intermission.entering)) / 2,
        y,
        g.ui.intermission.entering,
    );
    y += 5 * g
        .w_wad
        .patch_height(g.ui.intermission.lnames[g.world.roster.wminfo.next])
        / 4;
    v_draw_patch(
        g,
        (SCREENWIDTH
            - g.w_wad
                .patch_width(g.ui.intermission.lnames[g.world.roster.wminfo.next]))
            / 2,
        y,
        g.ui.intermission.lnames[g.world.roster.wminfo.next],
    );
}
pub fn draw_on_lnode(g: &mut Overlay, n: usize, c: &[PatchH]) {
    let mut fits: bool = false;
    let mut i: usize = 0;
    loop {
        let left: i32 = LNODES[g.world.roster.wminfo.epsd][n].x - g.w_wad.patch_leftoffset(c[i]);
        let top: i32 = LNODES[g.world.roster.wminfo.epsd][n].y - g.w_wad.patch_topoffset(c[i]);
        let right: i32 = left + g.w_wad.patch_width(c[i]);
        let bottom: i32 = top + g.w_wad.patch_height(c[i]);
        if left >= 0 && right < SCREENWIDTH && top >= 0 && bottom < SCREENHEIGHT {
            fits = true;
        } else {
            i += 1;
        }
        if !(!fits && i != 2 && c[i] != PatchH::NONE) {
            break;
        }
    }
    if fits && i < 2 {
        v_draw_patch(
            g,
            LNODES[g.world.roster.wminfo.epsd][n].x,
            LNODES[g.world.roster.wminfo.epsd][n].y,
            c[i],
        );
    } else {
        host_print!(g, "Could not place patch on level {}", n + 1);
    };
}
pub fn init_animated_back(g: &mut Overlay) {
    if g.doomstat.gamemode == GameMode::Commercial {
        return;
    }
    if g.world.roster.wminfo.epsd > 2 {
        return;
    }
    for i in 0..g.ui.intermission.numanims[g.world.roster.wminfo.epsd] {
        let mut a: Anim = g.ui.intermission.anims[g.world.roster.wminfo.epsd][i as usize];
        a.ctr = -1;
        if a.type_0 == Animenum::Always {
            a.nexttic = g.ui.intermission.bcnt + 1 + g.m_random.random_2() % a.period;
        } else if a.type_0 == Animenum::Random {
            a.nexttic = g.ui.intermission.bcnt + 1 + a.data2 + g.m_random.random_2() % a.data1;
        } else if a.type_0 == Animenum::Level {
            a.nexttic = g.ui.intermission.bcnt + 1;
        }
        g.ui.intermission.anims[g.world.roster.wminfo.epsd][i as usize] = a;
    }
}
pub fn update_animated_back(g: &mut Overlay) {
    if g.doomstat.gamemode == GameMode::Commercial {
        return;
    }
    if g.world.roster.wminfo.epsd > 2 {
        return;
    }
    for i in 0..g.ui.intermission.numanims[g.world.roster.wminfo.epsd] {
        let mut a: Anim = g.ui.intermission.anims[g.world.roster.wminfo.epsd][i as usize];
        if g.ui.intermission.bcnt == a.nexttic {
            match a.type_0 {
                Animenum::Always => {
                    a.ctr += 1;
                    if a.ctr >= a.nanims {
                        a.ctr = 0;
                    }
                    a.nexttic = g.ui.intermission.bcnt + a.period;
                }
                Animenum::Random => {
                    a.ctr += 1;
                    if a.ctr == a.nanims {
                        a.ctr = -1;
                        a.nexttic =
                            g.ui.intermission.bcnt + a.data2 + g.m_random.random_2() % a.data1;
                    } else {
                        a.nexttic = g.ui.intermission.bcnt + a.period;
                    }
                }
                Animenum::Level
                    if !(g.ui.intermission.state == STAT_COUNT && i == 7)
                        && g.world.roster.wminfo.next == a.data1 as usize =>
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
pub fn draw_animated_back(g: &mut Overlay) {
    if g.doomstat.gamemode == GameMode::Commercial {
        return;
    }
    if g.world.roster.wminfo.epsd > 2 {
        return;
    }
    for i in 0..g.ui.intermission.numanims[g.world.roster.wminfo.epsd] {
        let a: Anim = g.ui.intermission.anims[g.world.roster.wminfo.epsd][i as usize];
        if a.ctr >= 0 {
            v_draw_patch(g, a.loc.x, a.loc.y, a.p[a.ctr as usize]);
        }
        g.ui.intermission.anims[g.world.roster.wminfo.epsd][i as usize] = a;
    }
}
pub fn wi_draw_num(g: &mut Overlay, mut x: i32, y: i32, mut n: i32, digits: Option<i32>) -> i32 {
    let fontwidth: i32 = g.w_wad.patch_width(g.ui.intermission.num[0_usize]);

    let mut digits = digits.unwrap_or_else(|| {
        if n == 0 {
            return 1;
        }
        let mut digits = 0;
        let mut temp: i32 = n;
        while temp != 0 {
            temp /= 10;
            digits += 1;
        }
        digits
    });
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
        v_draw_patch(g, x, y, g.ui.intermission.num[(n % 10) as usize]);
        n /= 10;
    }
    if neg != 0 {
        x -= 8;
        v_draw_patch(g, x, y, g.ui.intermission.wiminus);
    }
    x
}
pub fn draw_percent(g: &mut Overlay, x: i32, y: i32, p_0: Option<i32>) {
    let Some(p_0) = p_0.filter(|&p| p >= 0) else {
        return;
    };
    v_draw_patch(g, x, y, g.ui.intermission.percent);
    wi_draw_num(g, x, y, p_0, None);
}
pub fn draw_time(g: &mut Overlay, mut x: i32, y: i32, t: Option<i32>) {
    let Some(t) = t.filter(|&t| t >= 0) else {
        return;
    };
    if t <= 61 * 59 {
        let mut div: i32 = 1;
        loop {
            let n: i32 = t / div % 60;
            x = wi_draw_num(g, x, y, n, Some(2)) - g.w_wad.patch_width(g.ui.intermission.colon);
            div *= 60;
            if div == 60 || t / div != 0 {
                v_draw_patch(g, x, y, g.ui.intermission.colon);
            }
            if t / div == 0 {
                break;
            }
        }
    } else {
        v_draw_patch(
            g,
            x - g.w_wad.patch_width(g.ui.intermission.sucks),
            y,
            g.ui.intermission.sucks,
        );
    };
}
pub fn wi_end(g: &mut Overlay) {
    load_unload_data(g, false);
}
pub fn init_no_state(intermission: &mut crate::wi_stuff::IntermissionState) {
    intermission.state = NO_STATE;
    intermission.acceleratestage = false;
    intermission.cnt = 10;
}
pub fn update_no_state(g: &mut GameState) {
    update_animated_back(&mut g.overlay());
    g.ui.intermission.cnt -= 1;
    if g.ui.intermission.cnt == 0 {
        world_done(g);
    }
}
pub fn init_show_next_loc(g: &mut Overlay) {
    g.ui.intermission.state = SHOW_NEXT_LOC;
    g.ui.intermission.acceleratestage = false;
    g.ui.intermission.cnt = SHOWNEXTLOCDELAY * TICRATE;
    init_animated_back(g);
}
pub fn update_show_next_loc(g: &mut Overlay) {
    update_animated_back(g);
    g.ui.intermission.cnt -= 1;
    if g.ui.intermission.cnt == 0 || g.ui.intermission.acceleratestage {
        init_no_state(&mut g.ui.intermission);
    } else {
        g.ui.intermission.snl_pointeron = (g.ui.intermission.cnt & 31) < 20;
    };
}
pub fn draw_show_next_loc(g: &mut Overlay) {
    slam_background(g);
    draw_animated_back(g);
    if g.doomstat.gamemode != GameMode::Commercial {
        if g.world.roster.wminfo.epsd > 2 {
            draw_el(g);
            return;
        }
        let last = if g.world.roster.wminfo.last == 8 {
            g.world.roster.wminfo.next - 1
        } else {
            g.world.roster.wminfo.last
        };
        for i in 0..=last {
            let splat = g.ui.intermission.splat;
            draw_on_lnode(g, i, &splat);
        }
        if g.world.roster.wminfo.didsecret {
            {
                let value = g.ui.intermission.splat;
                draw_on_lnode(g, 8, &value);
            }
        }
        if g.ui.intermission.snl_pointeron {
            {
                let n = g.world.roster.wminfo.next;
                let value = g.ui.intermission.yah;
                draw_on_lnode(g, n, &value);
            }
        }
    }
    if g.doomstat.gamemode != GameMode::Commercial || g.world.roster.wminfo.next != 30 {
        draw_el(g);
    }
}
pub fn draw_no_state(g: &mut Overlay) {
    g.ui.intermission.snl_pointeron = true;
    draw_show_next_loc(g);
}
pub fn frag_sum(roster: &crate::roster::RosterState, playernum: usize) -> i32 {
    let mut frags_0: i32 = 0;
    for i in 0..MAXPLAYERS {
        if roster.playeringame[i] && i != playernum {
            frags_0 += roster.wminfo.plyr[playernum].frags[i];
        }
    }
    frags_0 -= roster.wminfo.plyr[playernum].frags[playernum];
    frags_0
}
pub fn init_deathmatch_stats(g: &mut Overlay) {
    g.ui.intermission.state = STAT_COUNT;
    g.ui.intermission.acceleratestage = false;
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
    init_animated_back(g);
}
pub fn update_deathmatch_stats(g: &mut Overlay) {
    update_animated_back(g);
    if g.ui.intermission.acceleratestage && g.ui.intermission.dm_state != 4 {
        g.ui.intermission.acceleratestage = false;
        for i in 0..MAXPLAYERS {
            if g.world.roster.playeringame[i] {
                for j in 0..MAXPLAYERS {
                    if g.world.roster.playeringame[j] {
                        g.ui.intermission.dm_frags[i][j] = g.world.roster.wminfo.plyr[i].frags[j];
                    }
                }
                g.ui.intermission.dm_totals[i] = frag_sum(&g.world.roster, i);
            }
        }
        start_sound_no_origin(g, SFX_BAREXP);
        g.ui.intermission.dm_state = 4;
    }
    if g.ui.intermission.dm_state == 2 {
        if g.ui.intermission.bcnt & 3 == 0 {
            start_sound_no_origin(g, SFX_PISTOL);
        }
        let mut stillticking: bool = false;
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
                g.ui.intermission.dm_totals[i] = frag_sum(&g.world.roster, i);
                g.ui.intermission.dm_totals[i] = g.ui.intermission.dm_totals[i].clamp(-99, 99);
            }
        }
        if !stillticking {
            start_sound_no_origin(g, SFX_BAREXP);
            g.ui.intermission.dm_state += 1;
        }
    } else if g.ui.intermission.dm_state == 4 {
        if g.ui.intermission.acceleratestage {
            start_sound_no_origin(g, SFX_SLOP);
            if g.doomstat.gamemode == GameMode::Commercial {
                init_no_state(&mut g.ui.intermission);
            } else {
                init_show_next_loc(g);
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
pub fn draw_deathmatch_stats(g: &mut Overlay) {
    slam_background(g);
    draw_animated_back(g);
    draw_lf(g);
    v_draw_patch(
        g,
        DM_TOTALSX - g.w_wad.patch_width(g.ui.intermission.total) / 2,
        DM_MATRIXY - WI_SPACINGY + 10,
        g.ui.intermission.total,
    );
    v_draw_patch(g, DM_KILLERSX, DM_KILLERSY, g.ui.intermission.killers);
    v_draw_patch(g, DM_VICTIMSX, DM_VICTIMSY, g.ui.intermission.victims);
    let mut x: i32 = DM_MATRIXX + DM_SPACINGX;
    let mut y: i32 = DM_MATRIXY;
    for i in 0..MAXPLAYERS {
        if g.world.roster.playeringame[i] {
            v_draw_patch(
                g,
                x - g.w_wad.patch_width(g.ui.intermission.p[i]) / 2,
                DM_MATRIXY - WI_SPACINGY,
                g.ui.intermission.p[i],
            );
            v_draw_patch(
                g,
                DM_MATRIXX - g.w_wad.patch_width(g.ui.intermission.p[i]) / 2,
                y,
                g.ui.intermission.p[i],
            );
            if i == g.ui.intermission.me {
                v_draw_patch(
                    g,
                    x - g.w_wad.patch_width(g.ui.intermission.p[i]) / 2,
                    DM_MATRIXY - WI_SPACINGY,
                    g.ui.intermission.bstar,
                );
                v_draw_patch(
                    g,
                    DM_MATRIXX - g.w_wad.patch_width(g.ui.intermission.p[i]) / 2,
                    y,
                    g.ui.intermission.star,
                );
            }
        }
        x += DM_SPACINGX;
        y += WI_SPACINGY;
    }
    y = DM_MATRIXY + 10;
    let w: i32 = g.w_wad.patch_width(g.ui.intermission.num[0_usize]);
    for i in 0..MAXPLAYERS {
        x = DM_MATRIXX + DM_SPACINGX;
        if g.world.roster.playeringame[i] {
            for j in 0..MAXPLAYERS {
                if g.world.roster.playeringame[j] {
                    wi_draw_num(g, x + w, y, g.ui.intermission.dm_frags[i][j], Some(2));
                }
                x += DM_SPACINGX;
            }
            wi_draw_num(
                g,
                DM_TOTALSX + w,
                y,
                g.ui.intermission.dm_totals[i],
                Some(2),
            );
        }
        y += WI_SPACINGY;
    }
}
pub fn init_netgame_stats(g: &mut Overlay) {
    g.ui.intermission.state = STAT_COUNT;
    g.ui.intermission.acceleratestage = false;
    g.ui.intermission.ng_state = 1;
    g.ui.intermission.cnt_pause = TICRATE;
    let mut frags = 0;
    for i in 0..MAXPLAYERS {
        if !(!g.world.roster.playeringame[i]) {
            g.ui.intermission.cnt_frags[i] = 0;
            g.ui.intermission.cnt_secret[i] = g.ui.intermission.cnt_frags[i];
            g.ui.intermission.cnt_items[i] = g.ui.intermission.cnt_secret[i];
            g.ui.intermission.cnt_kills[i] = g.ui.intermission.cnt_items[i];
            frags += frag_sum(&g.world.roster, i);
        }
    }
    g.ui.intermission.dofrags = frags != 0;
    init_animated_back(g);
}
pub fn update_netgame_stats(g: &mut Overlay) {
    let mut stillticking: bool;
    update_animated_back(g);
    if g.ui.intermission.acceleratestage && g.ui.intermission.ng_state != 10 {
        g.ui.intermission.acceleratestage = false;
        for i in 0..MAXPLAYERS {
            if !(!g.world.roster.playeringame[i]) {
                g.ui.intermission.cnt_kills[i] =
                    g.world.roster.wminfo.plyr[i].skills * 100 / g.world.roster.wminfo.maxkills;
                g.ui.intermission.cnt_items[i] =
                    g.world.roster.wminfo.plyr[i].sitems * 100 / g.world.roster.wminfo.maxitems;
                g.ui.intermission.cnt_secret[i] =
                    g.world.roster.wminfo.plyr[i].ssecret * 100 / g.world.roster.wminfo.maxsecret;
                if g.ui.intermission.dofrags {
                    g.ui.intermission.cnt_frags[i] = frag_sum(&g.world.roster, i);
                }
            }
        }
        start_sound_no_origin(g, SFX_BAREXP);
        g.ui.intermission.ng_state = 10;
    }
    if g.ui.intermission.ng_state == 2 {
        if g.ui.intermission.bcnt & 3 == 0 {
            start_sound_no_origin(g, SFX_PISTOL);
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
            start_sound_no_origin(g, SFX_BAREXP);
            g.ui.intermission.ng_state += 1;
        }
    } else if g.ui.intermission.ng_state == 4 {
        if g.ui.intermission.bcnt & 3 == 0 {
            start_sound_no_origin(g, SFX_PISTOL);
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
            start_sound_no_origin(g, SFX_BAREXP);
            g.ui.intermission.ng_state += 1;
        }
    } else if g.ui.intermission.ng_state == 6 {
        if g.ui.intermission.bcnt & 3 == 0 {
            start_sound_no_origin(g, SFX_PISTOL);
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
            start_sound_no_origin(g, SFX_BAREXP);
            g.ui.intermission.ng_state += 1 + if g.ui.intermission.dofrags { 0 } else { 2 };
        }
    } else if g.ui.intermission.ng_state == 8 {
        if g.ui.intermission.bcnt & 3 == 0 {
            start_sound_no_origin(g, SFX_PISTOL);
        }
        stillticking = false;
        for i in 0..MAXPLAYERS {
            if !(!g.world.roster.playeringame[i]) {
                g.ui.intermission.cnt_frags[i] += 1;
                let fsum: i32 = frag_sum(&g.world.roster, i);
                if g.ui.intermission.cnt_frags[i] >= fsum {
                    g.ui.intermission.cnt_frags[i] = fsum;
                } else {
                    stillticking = true;
                }
            }
        }
        if !stillticking {
            start_sound_no_origin(g, SFX_PLDETH);
            g.ui.intermission.ng_state += 1;
        }
    } else if g.ui.intermission.ng_state == 10 {
        if g.ui.intermission.acceleratestage {
            start_sound_no_origin(g, SFX_SGCOCK);
            if g.doomstat.gamemode == GameMode::Commercial {
                init_no_state(&mut g.ui.intermission);
            } else {
                init_show_next_loc(g);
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
pub fn draw_netgame_stats(g: &mut Overlay) {
    let pwidth: i32 = g.w_wad.patch_width(g.ui.intermission.percent);
    slam_background(g);
    draw_animated_back(g);
    draw_lf(g);
    v_draw_patch(
        g,
        32 + g.w_wad.patch_width(g.ui.intermission.star) / 2
            + if g.ui.intermission.dofrags { 0 } else { 32 }
            + NG_SPACINGX
            - g.w_wad.patch_width(g.ui.intermission.kills),
        NG_STATSY,
        g.ui.intermission.kills,
    );
    v_draw_patch(
        g,
        32 + g.w_wad.patch_width(g.ui.intermission.star) / 2
            + if g.ui.intermission.dofrags { 0 } else { 32 }
            + 2 * NG_SPACINGX
            - g.w_wad.patch_width(g.ui.intermission.items),
        NG_STATSY,
        g.ui.intermission.items,
    );
    v_draw_patch(
        g,
        32 + g.w_wad.patch_width(g.ui.intermission.star) / 2
            + if g.ui.intermission.dofrags { 0 } else { 32 }
            + 3 * NG_SPACINGX
            - g.w_wad.patch_width(g.ui.intermission.secret),
        NG_STATSY,
        g.ui.intermission.secret,
    );
    if g.ui.intermission.dofrags {
        v_draw_patch(
            g,
            32 + g.w_wad.patch_width(g.ui.intermission.star) / 2
                + if g.ui.intermission.dofrags { 0 } else { 32 }
                + 4 * NG_SPACINGX
                - g.w_wad.patch_width(g.ui.intermission.frags),
            NG_STATSY,
            g.ui.intermission.frags,
        );
    }
    let mut y: i32 = NG_STATSY + g.w_wad.patch_height(g.ui.intermission.kills);
    for i in 0..MAXPLAYERS {
        if !(!g.world.roster.playeringame[i]) {
            let mut x: i32 = 32
                + g.w_wad.patch_width(g.ui.intermission.star) / 2
                + if g.ui.intermission.dofrags { 0 } else { 32 };
            v_draw_patch(
                g,
                x - g.w_wad.patch_width(g.ui.intermission.p[i]),
                y,
                g.ui.intermission.p[i],
            );
            if i == g.ui.intermission.me {
                v_draw_patch(
                    g,
                    x - g.w_wad.patch_width(g.ui.intermission.p[i]),
                    y,
                    g.ui.intermission.star,
                );
            }
            x += NG_SPACINGX;
            draw_percent(g, x - pwidth, y + 10, Some(g.ui.intermission.cnt_kills[i]));
            x += NG_SPACINGX;
            draw_percent(g, x - pwidth, y + 10, Some(g.ui.intermission.cnt_items[i]));
            x += NG_SPACINGX;
            draw_percent(g, x - pwidth, y + 10, Some(g.ui.intermission.cnt_secret[i]));
            x += NG_SPACINGX;
            if g.ui.intermission.dofrags {
                wi_draw_num(g, x, y + 10, g.ui.intermission.cnt_frags[i], None);
            }
            y += WI_SPACINGY;
        }
    }
}
/// Advances a counter of the statistics, which counts from -1 once it is shown.
fn count_up(counter: &mut Option<i32>, step: i32) {
    *counter = Some(counter.unwrap_or(-1) + step);
}
pub fn init_stats(g: &mut Overlay) {
    g.ui.intermission.state = STAT_COUNT;
    g.ui.intermission.acceleratestage = false;
    g.ui.intermission.sp_state = 1;
    g.ui.intermission.solo_kills = None;
    g.ui.intermission.solo_items = None;
    g.ui.intermission.solo_secret = None;
    g.ui.intermission.solo_time = None;
    g.ui.intermission.solo_par = None;
    g.ui.intermission.cnt_pause = TICRATE;
    init_animated_back(g);
}
pub fn update_stats(g: &mut Overlay) {
    update_animated_back(g);
    if g.ui.intermission.acceleratestage && g.ui.intermission.sp_state != 10 {
        g.ui.intermission.acceleratestage = false;
        g.ui.intermission.solo_kills = Some(
            g.world.roster.wminfo.plyr[g.ui.intermission.me].skills * 100
                / g.world.roster.wminfo.maxkills,
        );
        g.ui.intermission.solo_items = Some(
            g.world.roster.wminfo.plyr[g.ui.intermission.me].sitems * 100
                / g.world.roster.wminfo.maxitems,
        );
        g.ui.intermission.solo_secret = Some(
            g.world.roster.wminfo.plyr[g.ui.intermission.me].ssecret * 100
                / g.world.roster.wminfo.maxsecret,
        );
        g.ui.intermission.solo_time =
            Some(g.world.roster.wminfo.plyr[g.ui.intermission.me].stime / TICRATE);
        g.ui.intermission.solo_par = Some(g.world.roster.wminfo.partime / TICRATE);
        start_sound_no_origin(g, SFX_BAREXP);
        g.ui.intermission.sp_state = 10;
    }
    if g.ui.intermission.sp_state == 2 {
        count_up(&mut g.ui.intermission.solo_kills, 2);
        if g.ui.intermission.bcnt & 3 == 0 {
            start_sound_no_origin(g, SFX_PISTOL);
        }
        if g.ui.intermission.solo_kills.unwrap_or(-1)
            >= g.world.roster.wminfo.plyr[g.ui.intermission.me].skills * 100
                / g.world.roster.wminfo.maxkills
        {
            g.ui.intermission.solo_kills = Some(
                g.world.roster.wminfo.plyr[g.ui.intermission.me].skills * 100
                    / g.world.roster.wminfo.maxkills,
            );
            start_sound_no_origin(g, SFX_BAREXP);
            g.ui.intermission.sp_state += 1;
        }
    } else if g.ui.intermission.sp_state == 4 {
        count_up(&mut g.ui.intermission.solo_items, 2);
        if g.ui.intermission.bcnt & 3 == 0 {
            start_sound_no_origin(g, SFX_PISTOL);
        }
        if g.ui.intermission.solo_items.unwrap_or(-1)
            >= g.world.roster.wminfo.plyr[g.ui.intermission.me].sitems * 100
                / g.world.roster.wminfo.maxitems
        {
            g.ui.intermission.solo_items = Some(
                g.world.roster.wminfo.plyr[g.ui.intermission.me].sitems * 100
                    / g.world.roster.wminfo.maxitems,
            );
            start_sound_no_origin(g, SFX_BAREXP);
            g.ui.intermission.sp_state += 1;
        }
    } else if g.ui.intermission.sp_state == 6 {
        count_up(&mut g.ui.intermission.solo_secret, 2);
        if g.ui.intermission.bcnt & 3 == 0 {
            start_sound_no_origin(g, SFX_PISTOL);
        }
        if g.ui.intermission.solo_secret.unwrap_or(-1)
            >= g.world.roster.wminfo.plyr[g.ui.intermission.me].ssecret * 100
                / g.world.roster.wminfo.maxsecret
        {
            g.ui.intermission.solo_secret = Some(
                g.world.roster.wminfo.plyr[g.ui.intermission.me].ssecret * 100
                    / g.world.roster.wminfo.maxsecret,
            );
            start_sound_no_origin(g, SFX_BAREXP);
            g.ui.intermission.sp_state += 1;
        }
    } else if g.ui.intermission.sp_state == 8 {
        if g.ui.intermission.bcnt & 3 == 0 {
            start_sound_no_origin(g, SFX_PISTOL);
        }
        count_up(&mut g.ui.intermission.solo_time, 3);
        if g.ui.intermission.solo_time.unwrap_or(-1)
            >= g.world.roster.wminfo.plyr[g.ui.intermission.me].stime / TICRATE
        {
            g.ui.intermission.solo_time =
                Some(g.world.roster.wminfo.plyr[g.ui.intermission.me].stime / TICRATE);
        }
        count_up(&mut g.ui.intermission.solo_par, 3);
        if g.ui.intermission.solo_par.unwrap_or(-1) >= g.world.roster.wminfo.partime / TICRATE {
            g.ui.intermission.solo_par = Some(g.world.roster.wminfo.partime / TICRATE);
            if g.ui.intermission.solo_time.unwrap_or(-1)
                >= g.world.roster.wminfo.plyr[g.ui.intermission.me].stime / TICRATE
            {
                start_sound_no_origin(g, SFX_BAREXP);
                g.ui.intermission.sp_state += 1;
            }
        }
    } else if g.ui.intermission.sp_state == 10 {
        if g.ui.intermission.acceleratestage {
            start_sound_no_origin(g, SFX_SGCOCK);
            if g.doomstat.gamemode == GameMode::Commercial {
                init_no_state(&mut g.ui.intermission);
            } else {
                init_show_next_loc(g);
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
pub fn draw_stats(g: &mut Overlay) {
    let lh: i32 = 3 * g.w_wad.patch_height(g.ui.intermission.num[0_usize]) / 2;
    slam_background(g);
    draw_animated_back(g);
    draw_lf(g);
    v_draw_patch(g, SP_STATSX, SP_STATSY, g.ui.intermission.kills);
    draw_percent(
        g,
        SCREENWIDTH - SP_STATSX,
        SP_STATSY,
        g.ui.intermission.solo_kills,
    );
    v_draw_patch(g, SP_STATSX, SP_STATSY + lh, g.ui.intermission.items);
    draw_percent(
        g,
        SCREENWIDTH - SP_STATSX,
        SP_STATSY + lh,
        g.ui.intermission.solo_items,
    );
    v_draw_patch(
        g,
        SP_STATSX,
        SP_STATSY + 2 * lh,
        g.ui.intermission.sp_secret,
    );
    draw_percent(
        g,
        SCREENWIDTH - SP_STATSX,
        SP_STATSY + 2 * lh,
        g.ui.intermission.solo_secret,
    );
    v_draw_patch(g, SP_TIMEX, SP_TIMEY, g.ui.intermission.timepatch);
    draw_time(
        g,
        SCREENWIDTH / 2 - SP_TIMEX,
        SP_TIMEY,
        g.ui.intermission.solo_time,
    );
    if g.world.roster.wminfo.epsd < 3 {
        v_draw_patch(
            g,
            SCREENWIDTH / 2 + SP_TIMEX,
            SP_TIMEY,
            g.ui.intermission.par,
        );
        draw_time(
            g,
            SCREENWIDTH - SP_TIMEX,
            SP_TIMEY,
            g.ui.intermission.solo_par,
        );
    }
}
pub fn check_for_accelerate(g: &mut Overlay) {
    for i in 0..MAXPLAYERS {
        if g.world.roster.playeringame[i] {
            let player = &mut g.world.roster.players[i];
            if player.cmd.buttons & BT_ATTACK != 0 {
                if !player.attackdown {
                    g.ui.intermission.acceleratestage = true;
                }
                player.attackdown = true;
            } else {
                player.attackdown = false;
            }
            if player.cmd.buttons & BT_USE != 0 {
                if !player.usedown {
                    g.ui.intermission.acceleratestage = true;
                }
                player.usedown = true;
            } else {
                player.usedown = false;
            }
        }
    }
}
pub fn wi_ticker(g: &mut GameState) {
    g.ui.intermission.bcnt += 1;
    if g.ui.intermission.bcnt == 1 {
        if g.doomstat.gamemode == GameMode::Commercial {
            change_music(g, MUS_DM2INT, true);
        } else {
            change_music(g, MUS_INTER, true);
        }
    }
    check_for_accelerate(&mut g.overlay());
    match g.ui.intermission.state {
        0 => {
            if g.rules.deathmatch != 0 {
                update_deathmatch_stats(&mut g.overlay());
            } else if g.rules.netgame {
                update_netgame_stats(&mut g.overlay());
            } else {
                update_stats(&mut g.overlay());
            }
        }
        1 => {
            update_show_next_loc(&mut g.overlay());
        }
        -1 => {
            update_no_state(g);
        }
        _ => {}
    };
}
fn wi_patch(w_wad: &crate::w_wad::Wad, load: bool, name: &str) -> PatchH {
    if load {
        w_wad.patch(name)
    } else {
        PatchH::NONE
    }
}
/// Loads (`load`) or releases the intermission patches.
fn load_unload_data(g: &mut Overlay, load: bool) {
    if g.doomstat.gamemode == GameMode::Commercial {
        for i in 0..g.ui.intermission.numcmaps {
            let name_s: String = ::alloc::format!("CWILV{:02}", i);
            let p = wi_patch(g.w_wad, load, &name_s);
            g.ui.intermission.lnames[i] = p;
        }
    } else {
        for i in 0..NUMMAPS {
            let name_s: String = ::alloc::format!("WILV{}{}", g.world.roster.wminfo.epsd, i);
            let p = wi_patch(g.w_wad, load, &name_s);
            g.ui.intermission.lnames[i] = p;
        }
        g.ui.intermission.yah[0] = wi_patch(g.w_wad, load, "WIURH0");
        g.ui.intermission.yah[1] = wi_patch(g.w_wad, load, "WIURH1");
        g.ui.intermission.splat[0] = wi_patch(g.w_wad, load, "WISPLAT");
        if g.world.roster.wminfo.epsd < 3 {
            let e = g.world.roster.wminfo.epsd;
            for j in 0..g.ui.intermission.numanims[e] as usize {
                for i in 0..g.ui.intermission.anims[e][j].nanims as usize {
                    if e != 1 || j != 8 {
                        let name_s: String = ::alloc::format!("WIA{}{:02}{:02}", e, j, i);
                        let p = wi_patch(g.w_wad, load, &name_s);
                        g.ui.intermission.anims[e][j].p[i] = p;
                    } else {
                        g.ui.intermission.anims[e][j].p[i] = g.ui.intermission.anims[1][4].p[i];
                    }
                }
            }
        }
    }
    g.ui.intermission.wiminus = wi_patch(g.w_wad, load, "WIMINUS");
    for i in 0..10usize {
        let name_s: String = ::alloc::format!("WINUM{}", i);
        g.ui.intermission.num[i] = wi_patch(g.w_wad, load, &name_s);
    }
    g.ui.intermission.percent = wi_patch(g.w_wad, load, "WIPCNT");
    g.ui.intermission.finished = wi_patch(g.w_wad, load, "WIF");
    g.ui.intermission.entering = wi_patch(g.w_wad, load, "WIENTER");
    g.ui.intermission.kills = wi_patch(g.w_wad, load, "WIOSTK");
    g.ui.intermission.secret = wi_patch(g.w_wad, load, "WIOSTS");
    g.ui.intermission.sp_secret = wi_patch(g.w_wad, load, "WISCRT2");
    let items = if g.w_wad.check_num_for_name("WIOBJ").is_some()
        && g.rules.netgame
        && g.rules.deathmatch == 0
    {
        "WIOBJ"
    } else {
        "WIOSTI"
    };
    g.ui.intermission.items = wi_patch(g.w_wad, load, items);
    g.ui.intermission.frags = wi_patch(g.w_wad, load, "WIFRGS");
    g.ui.intermission.colon = wi_patch(g.w_wad, load, "WICOLON");
    g.ui.intermission.timepatch = wi_patch(g.w_wad, load, "WITIME");
    g.ui.intermission.sucks = wi_patch(g.w_wad, load, "WISUCKS");
    g.ui.intermission.par = wi_patch(g.w_wad, load, "WIPAR");
    g.ui.intermission.killers = wi_patch(g.w_wad, load, "WIKILRS");
    g.ui.intermission.victims = wi_patch(g.w_wad, load, "WIVCTMS");
    g.ui.intermission.total = wi_patch(g.w_wad, load, "WIMSTT");
    for i in 0..MAXPLAYERS {
        let name_s: String = ::alloc::format!("STPB{}", i);
        g.ui.intermission.p[i] = wi_patch(g.w_wad, load, &name_s);
        let name_s: String = ::alloc::format!("WIBP{}", i + 1);
        g.ui.intermission.bp[i] = wi_patch(g.w_wad, load, &name_s);
    }
    let name_s: String = if g.doomstat.gamemode == GameMode::Commercial
        || (g.doomstat.gamemode == GameMode::Retail && g.world.roster.wminfo.epsd == 3)
    {
        String::from("INTERPIC")
    } else {
        ::alloc::format!("WIMAP{}", g.world.roster.wminfo.epsd)
    };
    g.ui.intermission.background = wi_patch(g.w_wad, load, &name_s);
}
pub fn wi_load_data(g: &mut Overlay) {
    let n = if g.doomstat.gamemode == GameMode::Commercial {
        32
    } else {
        NUMMAPS
    };
    if g.doomstat.gamemode == GameMode::Commercial {
        g.ui.intermission.numcmaps = 32;
    }
    g.ui.intermission.lnames = vec![PatchH::NONE; n];
    load_unload_data(g, true);
    g.ui.intermission.star = g.w_wad.patch("STFST01");
    g.ui.intermission.bstar = g.w_wad.patch("STFDEAD0");
}
pub fn wi_drawer(g: &mut Overlay) {
    match g.ui.intermission.state {
        0 => {
            if g.rules.deathmatch != 0 {
                draw_deathmatch_stats(g);
            } else if g.rules.netgame {
                draw_netgame_stats(g);
            } else {
                draw_stats(g);
            }
        }
        1 => {
            draw_show_next_loc(g);
        }
        -1 => {
            draw_no_state(g);
        }
        _ => {}
    };
}
pub fn wi_init_variables(
    intermission: &mut crate::wi_stuff::IntermissionState,
    roster: &mut crate::roster::RosterState,
    doomstat: &mut crate::doomstat::DoomstatState,
) {
    intermission.acceleratestage = false;
    intermission.bcnt = 0;
    intermission.cnt = intermission.bcnt;
    intermission.firstrefresh = true;
    intermission.me = roster.wminfo.pnum;
    if roster.wminfo.maxkills == 0 {
        roster.wminfo.maxkills = 1;
    }
    if roster.wminfo.maxitems == 0 {
        roster.wminfo.maxitems = 1;
    }
    if roster.wminfo.maxsecret == 0 {
        roster.wminfo.maxsecret = 1;
    }
    if doomstat.gamemode != GameMode::Retail && roster.wminfo.epsd > 2 {
        roster.wminfo.epsd -= 3;
    }
}
pub fn wi_start(g: &mut Overlay) {
    wi_init_variables(&mut g.ui.intermission, &mut g.world.roster, g.doomstat);
    wi_load_data(g);
    if g.rules.deathmatch != 0 {
        init_deathmatch_stats(g);
    } else if g.rules.netgame {
        init_netgame_stats(g);
    } else {
        init_stats(g);
    };
}
pub fn wi_stuff_static_init(intermission: &mut crate::wi_stuff::IntermissionState) {
    intermission.anims = [
        EPSD0ANIMINFO.to_vec(),
        EPSD1ANIMINFO.to_vec(),
        EPSD2ANIMINFO.to_vec(),
    ];
    intermission.numanims = [
        ::core::mem::size_of::<[Anim; 10]>().wrapping_div(::core::mem::size_of::<Anim>()) as i32,
        ::core::mem::size_of::<[Anim; 9]>().wrapping_div(::core::mem::size_of::<Anim>()) as i32,
        ::core::mem::size_of::<[Anim; 6]>().wrapping_div(::core::mem::size_of::<Anim>()) as i32,
        0,
    ];
}

pub struct IntermissionState {
    anims: [Vec<Anim>; 3],
    p: [PatchH; 4],
    state: FinaleStage,

    numanims: [i32; 4],
    acceleratestage: bool,
    me: usize,
    cnt: i32,
    bcnt: i32,
    firstrefresh: bool,
    cnt_kills: [i32; 4],
    cnt_items: [i32; 4],
    cnt_secret: [i32; 4],
    /// The single player counters; `None` until they are shown.
    solo_kills: Option<i32>,
    solo_items: Option<i32>,
    solo_secret: Option<i32>,
    solo_time: Option<i32>,
    solo_par: Option<i32>,
    cnt_pause: i32,
    numcmaps: usize,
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
    dofrags: bool,
    ng_state: i32,
    sp_state: i32,
}
impl IntermissionState {
    pub const fn new() -> Self {
        Self {
            anims: [Vec::new(), Vec::new(), Vec::new()],
            p: [PatchH::NONE; 4],
            state: STAT_COUNT,

            numanims: [0; 4],
            acceleratestage: false,
            me: 0,
            cnt: 0,
            bcnt: 0,
            firstrefresh: false,
            cnt_kills: [0; 4],
            cnt_items: [0; 4],
            cnt_secret: [0; 4],
            solo_kills: None,
            solo_items: None,
            solo_secret: None,
            solo_time: None,
            solo_par: None,
            cnt_pause: 0,
            numcmaps: 0,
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
            dofrags: false,
            ng_state: 0,
            sp_state: 0,
        }
    }
}

pub static LNODES: [[Point; 9]; 4] = [
    [
        Point { x: 185, y: 164 },
        Point { x: 148, y: 143 },
        Point { x: 69, y: 122 },
        Point { x: 209, y: 102 },
        Point { x: 116, y: 89 },
        Point { x: 166, y: 55 },
        Point { x: 71, y: 56 },
        Point { x: 135, y: 29 },
        Point { x: 71, y: 24 },
    ],
    [
        Point { x: 254, y: 25 },
        Point { x: 97, y: 50 },
        Point { x: 188, y: 64 },
        Point { x: 128, y: 78 },
        Point { x: 214, y: 92 },
        Point { x: 133, y: 130 },
        Point { x: 208, y: 136 },
        Point { x: 148, y: 140 },
        Point { x: 235, y: 158 },
    ],
    [
        Point { x: 156, y: 168 },
        Point { x: 48, y: 154 },
        Point { x: 174, y: 95 },
        Point { x: 265, y: 75 },
        Point { x: 130, y: 48 },
        Point { x: 279, y: 23 },
        Point { x: 198, y: 48 },
        Point { x: 140, y: 25 },
        Point { x: 281, y: 136 },
    ],
    [Point { x: 0, y: 0 }; 9],
];

pub const MUS_DM2INT: usize = 67;
pub const MUS_INTER: usize = 28;
pub const SFX_SGCOCK: SfxId = 3;
pub type FinaleStage = i32;
pub const SHOW_NEXT_LOC: FinaleStage = 1;
pub const STAT_COUNT: FinaleStage = 0;
pub const NO_STATE: FinaleStage = -1;
#[derive(Copy, Clone)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Animenum {
    Always = 0,
    Random = 1,
    Level = 2,
}
impl Animenum {}
pub const NUMMAPS: usize = 9;
pub const WI_TITLEY: i32 = 2;
pub const WI_SPACINGY: i32 = 33;
pub const SP_STATSX: i32 = 50;
pub const SP_STATSY: i32 = 50;
pub const SP_TIMEX: i32 = 16;
pub const SP_TIMEY: i32 = SCREENHEIGHT - 32;
pub const NG_STATSY: i32 = 50;
pub const NG_SPACINGX: i32 = 64;
pub const DM_MATRIXX: i32 = 42;
pub const DM_MATRIXY: i32 = 68;
pub const DM_SPACINGX: i32 = 40;
pub const DM_TOTALSX: i32 = 269;
pub const DM_KILLERSX: i32 = 10;
pub const DM_KILLERSY: i32 = 100;
pub const DM_VICTIMSX: i32 = 5;
pub const DM_VICTIMSY: i32 = 50;
pub const SHOWNEXTLOCDELAY: i32 = 4;
