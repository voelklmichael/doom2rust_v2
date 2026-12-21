#![forbid(unsafe_code)]
//! Finale and cast-call screens after episodes/levels (C: f_finale.c).
use crate::src::game::GameState;
use crate::src::r_data::rd_i32;
use crate::src::s_sound::{S_ChangeMusic, S_StartMusic, S_StartSoundNoOrigin};
use crate::src::v_video::{V_DrawPatch, V_DrawPatchFlipped, V_MarkRect};
use crate::src::w_wad::W_LumpVecName;
#[allow(unused_imports)]
use crate::src::w_wad::{
    patch_height, patch_leftoffset, patch_topoffset, patch_width, PatchH, W_Patch, W_PatchNum,
};
use crate::types::*;
pub fn F_StartFinale(g: &mut GameState) {
    let mut i: usize = 0;
    g.g_game.gameaction = ga_nothing;
    g.g_game.gamestate = GS_FINALE;
    g.g_game.viewactive = false;
    g.am_map.automapactive = false;
    if (if g.doomstat.gamemission == pack_chex as i32 as u32 {
        doom as i32 as u32
    } else if g.doomstat.gamemission == pack_hacx as i32 as u32 {
        doom2 as i32 as u32
    } else {
        g.doomstat.gamemission
    }) == doom as i32 as u32
    {
        S_ChangeMusic(g, mus_victor as i32, true_0);
    } else {
        S_ChangeMusic(g, mus_read_m as i32, true_0);
    }
    i = 0_usize;
    while i
        < (::core::mem::size_of::<[textscreen_t; 22]>() as usize)
            .wrapping_div(::core::mem::size_of::<textscreen_t>())
    {
        let screen = &mut g.f_finale.textscreens[i];
        if g.doomstat.gameversion == exe_chex as i32 as u32 && screen.mission == doom as i32 as u32
        {
            screen.level = 5;
        }
        if (if g.doomstat.gamemission == pack_chex as i32 as u32 {
            doom as i32 as u32
        } else if g.doomstat.gamemission == pack_hacx as i32 as u32 {
            doom2 as i32 as u32
        } else {
            g.doomstat.gamemission
        }) == screen.mission
            && ((if g.doomstat.gamemission == pack_chex as i32 as u32 {
                doom as i32 as u32
            } else if g.doomstat.gamemission == pack_hacx as i32 as u32 {
                doom2 as i32 as u32
            } else {
                g.doomstat.gamemission
            }) != doom as i32 as u32
                || g.g_game.gameepisode == screen.episode)
            && g.g_game.gamemap == screen.level
        {
            g.f_finale.finaletext = screen.text;
            g.f_finale.finaleflat = screen.background;
        }
        i = i.wrapping_add(1);
    }
    g.f_finale.finalestage = F_STAGE_TEXT;
    g.f_finale.finalecount = 0_u32;
}
pub fn F_Responder(g: &mut GameState, event: &event_t) -> bool {
    if g.f_finale.finalestage == F_STAGE_CAST as i32 as u32 {
        return F_CastResponder(g, event);
    }
    false
}
pub fn F_Ticker(g: &mut GameState) {
    let mut i: usize = 0;
    if g.doomstat.gamemode == commercial as i32 as u32 && g.f_finale.finalecount > 50_u32 {
        i = 0_usize;
        while i < MAXPLAYERS as usize {
            if g.g_game.players[i].cmd.buttons != 0 {
                break;
            }
            i = i.wrapping_add(1);
        }
        if i < MAXPLAYERS as usize {
            if g.g_game.gamemap == 30 {
                F_StartCast(g);
            } else {
                g.g_game.gameaction = ga_worlddone;
            }
        }
    }
    g.f_finale.finalecount = g.f_finale.finalecount.wrapping_add(1);
    if g.f_finale.finalestage == F_STAGE_CAST as i32 as u32 {
        F_CastTicker(g);
        return;
    }
    if g.doomstat.gamemode == commercial as i32 as u32 {
        return;
    }
    if g.f_finale.finalestage == F_STAGE_TEXT as i32 as u32
        && g.f_finale.finalecount as usize
            > g.f_finale
                .finaletext
                .len()
                .wrapping_mul(TEXTSPEED as usize)
                .wrapping_add(TEXTWAIT as usize)
    {
        g.f_finale.finalecount = 0_u32;
        g.f_finale.finalestage = F_STAGE_ARTSCREEN;
        g.d_main.wipegamestate = 4294967295 as gamestate_t;
        if g.g_game.gameepisode == 3 {
            S_StartMusic(g, mus_bunny as i32);
        }
    }
}
pub fn F_TextWrite(g: &mut GameState) {
    let _x: i32 = 0;
    let _y: i32 = 0;
    let mut w: i32 = 0;
    let mut count: i32 = 0;
    let mut ch = g.f_finale.finaletext.bytes();
    let mut c: i32 = 0;
    let mut cx: i32 = 0;
    let mut cy: i32 = 0;
    let src = W_LumpVecName(g, g.f_finale.finaleflat);
    for y in 0..SCREENHEIGHT as usize {
        for x in 0..SCREENWIDTH as usize {
            g.i_video.video[y * SCREENWIDTH as usize + x] = src[((y & 63) << 6) + (x & 63)];
        }
    }
    V_MarkRect(g, 0, 0, SCREENWIDTH, SCREENHEIGHT);
    cx = 10;
    cy = 10;
    count = (g.f_finale.finalecount as i32 - 10) / TEXTSPEED;
    if count < 0 {
        count = 0;
    }
    while count != 0 {
        c = match ch.next() {
            Some(b) => b as i32,
            None => break,
        };
        if c == '\n' as i32 {
            cx = 10;
            cy += 11;
        } else {
            c = crate::src::cstr::toupper(c) - HU_FONTSTART;
            if !(0..=HU_FONTSIZE).contains(&c) {
                cx += 4;
            } else {
                w = patch_width(g, g.hu_stuff.hu_font[c as usize]);
                if cx + w > SCREENWIDTH {
                    break;
                }
                {
                    let __a2 = g.hu_stuff.hu_font[c as usize];
                    V_DrawPatch(g, cx, cy, __a2);
                };
                cx += w;
            }
        }
        count -= 1;
    }
}
pub fn F_StartCast(g: &mut GameState) {
    g.d_main.wipegamestate = 4294967295 as gamestate_t;
    g.f_finale.castnum = 0;
    g.f_finale.caststate = (g.info.mobjinfo
        [(g.f_finale.castorder[(g.f_finale.castnum) as usize].type_0) as usize]
        .seestate) as usize;
    g.f_finale.casttics = g.info.states[g.f_finale.caststate].tics;
    g.f_finale.castdeath = false;
    g.f_finale.finalestage = F_STAGE_CAST;
    g.f_finale.castframes = 0;
    g.f_finale.castonmelee = 0;
    g.f_finale.castattacking = false;
    S_ChangeMusic(g, mus_evil as i32, true_0);
}
pub fn F_CastTicker(g: &mut GameState) {
    let mut current_block: u64;
    let mut st: i32 = 0;
    let mut sfx: i32 = 0;
    g.f_finale.casttics -= 1;
    if g.f_finale.casttics > 0 {
        return;
    }
    if g.info.states[g.f_finale.caststate].tics == -1
        || g.info.states[g.f_finale.caststate].nextstate == S_NULL as i32 as u32
    {
        g.f_finale.castnum += 1;
        g.f_finale.castdeath = false;
        if g.f_finale.castorder[g.f_finale.castnum as usize]
            .name
            .is_empty()
        {
            g.f_finale.castnum = 0;
        }
        if g.info.mobjinfo[g.f_finale.castorder[g.f_finale.castnum as usize].type_0 as usize]
            .seesound
            != 0
        {
            {
                let __a1 = g.info.mobjinfo
                    [g.f_finale.castorder[g.f_finale.castnum as usize].type_0 as usize]
                    .seesound;
                S_StartSoundNoOrigin(g, __a1);
            };
        }
        g.f_finale.caststate = (g.info.mobjinfo
            [(g.f_finale.castorder[(g.f_finale.castnum) as usize].type_0) as usize]
            .seestate) as usize;
        g.f_finale.castframes = 0;
        current_block = 1356832168064818221;
    } else if g.f_finale.caststate == ((S_PLAY_ATK1 as i32) as usize) {
        current_block = 9192626021345379930;
    } else {
        st = g.info.states[g.f_finale.caststate].nextstate as i32;
        g.f_finale.caststate = (st) as usize;
        g.f_finale.castframes += 1;
        match st {
            154 => {
                sfx = sfx_dshtgn as i32;
            }
            185 => {
                sfx = sfx_pistol as i32;
            }
            218 => {
                sfx = sfx_shotgn as i32;
            }
            256 => {
                sfx = sfx_vilatk as i32;
            }
            336 => {
                sfx = sfx_skeswg as i32;
            }
            338 => {
                sfx = sfx_skepch as i32;
            }
            340 => {
                sfx = sfx_skeatk as i32;
            }
            383 | 380 | 377 => {
                sfx = sfx_firsht as i32;
            }
            417..=419 => {
                sfx = sfx_shotgn as i32;
            }
            454 => {
                sfx = sfx_claw as i32;
            }
            486 => {
                sfx = sfx_sgtatk as i32;
            }
            538 | 567 | 505 => {
                sfx = sfx_firsht as i32;
            }
            590 => {
                sfx = sfx_sklatk as i32;
            }
            616 | 617 => {
                sfx = sfx_shotgn as i32;
            }
            648 => {
                sfx = sfx_plasma as i32;
            }
            685 | 687 | 689 => {
                sfx = sfx_rlaunc as i32;
            }
            710 => {
                sfx = sfx_sklatk as i32;
            }
            _ => {
                sfx = 0;
            }
        }
        if sfx != 0 {
            S_StartSoundNoOrigin(g, sfx);
        }
        current_block = 1356832168064818221;
    }
    if current_block == 1356832168064818221 {
        if g.f_finale.castframes == 12 {
            g.f_finale.castattacking = true;
            if g.f_finale.castonmelee != 0 {
                g.f_finale.caststate = (g.info.mobjinfo
                    [(g.f_finale.castorder[(g.f_finale.castnum) as usize].type_0) as usize]
                    .meleestate) as usize;
            } else {
                g.f_finale.caststate = (g.info.mobjinfo
                    [(g.f_finale.castorder[(g.f_finale.castnum) as usize].type_0) as usize]
                    .missilestate) as usize;
            }
            g.f_finale.castonmelee ^= 1;
            if g.f_finale.caststate == ((S_NULL as i32) as usize) {
                if g.f_finale.castonmelee != 0 {
                    g.f_finale.caststate = (g.info.mobjinfo
                        [(g.f_finale.castorder[(g.f_finale.castnum) as usize].type_0) as usize]
                        .meleestate) as usize;
                } else {
                    g.f_finale.caststate = (g.info.mobjinfo
                        [(g.f_finale.castorder[(g.f_finale.castnum) as usize].type_0) as usize]
                        .missilestate) as usize;
                }
            }
        }
        if g.f_finale.castattacking {
            if g.f_finale.castframes == 24
                || g.f_finale.caststate
                    == ((g.info.mobjinfo
                        [(g.f_finale.castorder[(g.f_finale.castnum) as usize].type_0) as usize]
                        .seestate) as usize)
            {
                current_block = 9192626021345379930;
            } else {
                current_block = 168769493162332264;
            }
        } else {
            current_block = 168769493162332264;
        }
    }
    if current_block == 9192626021345379930 {
        g.f_finale.castattacking = false;
        g.f_finale.castframes = 0;
        g.f_finale.caststate = (g.info.mobjinfo
            [(g.f_finale.castorder[(g.f_finale.castnum) as usize].type_0) as usize]
            .seestate) as usize;
    }
    g.f_finale.casttics = g.info.states[g.f_finale.caststate].tics;
    if g.f_finale.casttics == -1 {
        g.f_finale.casttics = 15;
    }
}
pub fn F_CastResponder(g: &mut GameState, ev: &event_t) -> bool {
    if ev.type_0 != ev_keydown as i32 as u32 {
        return false;
    }
    if g.f_finale.castdeath {
        return true;
    }
    g.f_finale.castdeath = true;
    g.f_finale.caststate = (g.info.mobjinfo
        [(g.f_finale.castorder[(g.f_finale.castnum) as usize].type_0) as usize]
        .deathstate) as usize;
    g.f_finale.casttics = g.info.states[g.f_finale.caststate].tics;
    g.f_finale.castframes = 0;
    g.f_finale.castattacking = false;
    if g.info.mobjinfo[g.f_finale.castorder[g.f_finale.castnum as usize].type_0 as usize].deathsound
        != 0
    {
        {
            let __a1 = g.info.mobjinfo
                [g.f_finale.castorder[g.f_finale.castnum as usize].type_0 as usize]
                .deathsound;
            S_StartSoundNoOrigin(g, __a1);
        };
    }
    true
}
pub fn F_CastPrint(g: &mut GameState, text: &str) {
    let mut width: i32 = 0;
    for b in text.bytes() {
        let c = crate::src::cstr::toupper(b as i32) - HU_FONTSTART;
        if !(0..=HU_FONTSIZE).contains(&c) {
            width += 4;
        } else {
            width += patch_width(g, g.hu_stuff.hu_font[c as usize]);
        }
    }
    let mut cx = 160 - width / 2;
    for b in text.bytes() {
        let c = crate::src::cstr::toupper(b as i32) - HU_FONTSTART;
        if !(0..=HU_FONTSIZE).contains(&c) {
            cx += 4;
        } else {
            let w = patch_width(g, g.hu_stuff.hu_font[c as usize]);
            {
                let __a2 = g.hu_stuff.hu_font[c as usize];
                V_DrawPatch(g, cx, 180, __a2);
            };
            cx += w;
        }
    }
}
pub fn F_CastDrawer(g: &mut GameState) {
    let mut lump: i32 = 0;
    let mut flip: bool = false;
    let mut patch: PatchH = PatchH::NONE;
    {
        let __a2 = W_Patch(g, "BOSSBACK");
        V_DrawPatch(g, 0, 0, __a2);
    };
    {
        let __a0 = g.f_finale.castorder[g.f_finale.castnum as usize].name;
        F_CastPrint(g, __a0);
    };
    let sprframe = g.r_things.sprites[g.info.states[g.f_finale.caststate].sprite as usize]
        .spriteframes[(g.info.states[g.f_finale.caststate].frame & FF_FRAMEMASK) as usize];
    lump = sprframe.lump[0] as i32;
    flip = (sprframe.flip[0]) != 0;
    patch = {
        let __a0 = lump + g.r_data.firstspritelump;
        W_PatchNum(g, __a0)
    };
    if flip {
        V_DrawPatchFlipped(g, 160, 170, patch);
    } else {
        V_DrawPatch(g, 160, 170, patch);
    };
}
pub fn F_DrawPatchCol(g: &mut GameState, x: i32, patch: PatchH, col: i32) {
    let data = &g.w_wad.lumps[patch.0 as usize].data;
    let video = &mut g.i_video.video;
    let mut p = rd_i32(data, 8 + 4 * col as usize) as usize;
    while data[p] != 0xff {
        let topdelta = data[p] as usize;
        let length = data[p + 1] as usize;
        for k in 0..length {
            video[(topdelta + k) * SCREENWIDTH as usize + x as usize] = data[p + 3 + k];
        }
        p += length + 4;
    }
}
pub fn F_BunnyScroll(g: &mut GameState) {
    let mut scrolled: i32 = 0;
    let mut x: i32 = 0;
    let mut p1: PatchH = PatchH::NONE;
    let mut p2: PatchH = PatchH::NONE;
    let mut stage: i32 = 0;
    p1 = W_Patch(g, "PFUB2");
    p2 = W_Patch(g, "PFUB1");
    V_MarkRect(g, 0, 0, SCREENWIDTH, SCREENHEIGHT);
    scrolled = 320 - (g.f_finale.finalecount as i32 - 230) / 2;
    if scrolled > 320 {
        scrolled = 320;
    }
    if scrolled < 0 {
        scrolled = 0;
    }
    x = 0;
    while x < SCREENWIDTH {
        if x + scrolled < 320 {
            F_DrawPatchCol(g, x, p1, x + scrolled);
        } else {
            F_DrawPatchCol(g, x, p2, x + scrolled - 320);
        }
        x += 1;
    }
    if g.f_finale.finalecount < 1130_u32 {
        return;
    }
    if g.f_finale.finalecount < 1180_u32 {
        {
            let __a2 = W_Patch(g, "END0");
            V_DrawPatch(
                g,
                (SCREENWIDTH - 13 * 8) / 2,
                (SCREENHEIGHT - 8 * 8) / 2,
                __a2,
            );
        };
        g.f_finale.laststage = 0;
        return;
    }
    stage = g
        .f_finale
        .finalecount
        .wrapping_sub(1180_u32)
        .wrapping_div(5_u32) as i32;
    if stage > 6 {
        stage = 6;
    }
    if stage > g.f_finale.laststage {
        S_StartSoundNoOrigin(g, sfx_pistol as i32);
        g.f_finale.laststage = stage;
    }
    let name_s: String = ::std::format!("END{}", stage);
    {
        let __a2 = W_Patch(g, &name_s);
        V_DrawPatch(
            g,
            (SCREENWIDTH - 13 * 8) / 2,
            (SCREENHEIGHT - 8 * 8) / 2,
            __a2,
        );
    };
}
fn F_ArtScreenDrawer(g: &mut GameState) {
    let lumpname: &str;
    if g.g_game.gameepisode == 3 {
        F_BunnyScroll(g);
    } else {
        match g.g_game.gameepisode {
            1 => {
                if g.doomstat.gamemode == retail as i32 as u32 {
                    lumpname = "CREDIT";
                } else {
                    lumpname = "HELP2";
                }
            }
            2 => {
                lumpname = "VICTORY2";
            }
            4 => {
                lumpname = "ENDPIC";
            }
            _ => return,
        }
        {
            let __a2 = W_Patch(g, lumpname);
            V_DrawPatch(g, 0, 0, __a2);
        };
    };
}
pub fn F_Drawer(g: &mut GameState) {
    match g.f_finale.finalestage {
        2 => {
            F_CastDrawer(g);
        }
        0 => {
            F_TextWrite(g);
        }
        1 => {
            F_ArtScreenDrawer(g);
        }
        _ => {}
    };
}

pub struct FFinaleState {
    pub laststage: i32,
    pub finalestage: finalestage_t,
    pub finalecount: u32,
    pub textscreens: [textscreen_t; 22],
    pub finaletext: &'static str,
    pub finaleflat: &'static str,
    pub castorder: [castinfo_t; 18],
    pub castnum: i32,
    pub casttics: i32,
    pub caststate: usize,
    pub castdeath: bool,
    pub castframes: i32,
    pub castonmelee: i32,
    pub castattacking: bool,
}
impl FFinaleState {
    pub const fn new() -> Self {
        Self {
            laststage: 0,
            finalestage: F_STAGE_TEXT,
            finalecount: 0,
            textscreens: [
                textscreen_t {
                    mission: doom,
                    episode: 1,
                    level: 8,
                    background: "FLOOR4_8",
                    text: E1TEXT,
                },
                textscreen_t {
                    mission: doom,
                    episode: 2,
                    level: 8,
                    background: "SFLR6_1",
                    text: E2TEXT,
                },
                textscreen_t {
                    mission: doom,
                    episode: 3,
                    level: 8,
                    background: "MFLR8_4",
                    text: E3TEXT,
                },
                textscreen_t {
                    mission: doom,
                    episode: 4,
                    level: 8,
                    background: "MFLR8_3",
                    text: E4TEXT,
                },
                textscreen_t {
                    mission: doom2,
                    episode: 1,
                    level: 6,
                    background: "SLIME16",
                    text: C1TEXT,
                },
                textscreen_t {
                    mission: doom2,
                    episode: 1,
                    level: 11,
                    background: "RROCK14",
                    text: C2TEXT,
                },
                textscreen_t {
                    mission: doom2,
                    episode: 1,
                    level: 20,
                    background: "RROCK07",
                    text: C3TEXT,
                },
                textscreen_t {
                    mission: doom2,
                    episode: 1,
                    level: 30,
                    background: "RROCK17",
                    text: C4TEXT,
                },
                textscreen_t {
                    mission: doom2,
                    episode: 1,
                    level: 15,
                    background: "RROCK13",
                    text: C5TEXT,
                },
                textscreen_t {
                    mission: doom2,
                    episode: 1,
                    level: 31,
                    background: "RROCK19",
                    text: C6TEXT,
                },
                textscreen_t {
                    mission: pack_tnt,
                    episode: 1,
                    level: 6,
                    background: "SLIME16",
                    text: T1TEXT,
                },
                textscreen_t {
                    mission: pack_tnt,
                    episode: 1,
                    level: 11,
                    background: "RROCK14",
                    text: T2TEXT,
                },
                textscreen_t {
                    mission: pack_tnt,
                    episode: 1,
                    level: 20,
                    background: "RROCK07",
                    text: T3TEXT,
                },
                textscreen_t {
                    mission: pack_tnt,
                    episode: 1,
                    level: 30,
                    background: "RROCK17",
                    text: T4TEXT,
                },
                textscreen_t {
                    mission: pack_tnt,
                    episode: 1,
                    level: 15,
                    background: "RROCK13",
                    text: T5TEXT,
                },
                textscreen_t {
                    mission: pack_tnt,
                    episode: 1,
                    level: 31,
                    background: "RROCK19",
                    text: T6TEXT,
                },
                textscreen_t {
                    mission: pack_plut,
                    episode: 1,
                    level: 6,
                    background: "SLIME16",
                    text: P1TEXT,
                },
                textscreen_t {
                    mission: pack_plut,
                    episode: 1,
                    level: 11,
                    background: "RROCK14",
                    text: P2TEXT,
                },
                textscreen_t {
                    mission: pack_plut,
                    episode: 1,
                    level: 20,
                    background: "RROCK07",
                    text: P3TEXT,
                },
                textscreen_t {
                    mission: pack_plut,
                    episode: 1,
                    level: 30,
                    background: "RROCK17",
                    text: P4TEXT,
                },
                textscreen_t {
                    mission: pack_plut,
                    episode: 1,
                    level: 15,
                    background: "RROCK13",
                    text: P5TEXT,
                },
                textscreen_t {
                    mission: pack_plut,
                    episode: 1,
                    level: 31,
                    background: "RROCK19",
                    text: P6TEXT,
                },
            ],
            finaletext: "",
            finaleflat: "",
            castorder: [
                castinfo_t {
                    name: CC_ZOMBIE,
                    type_0: MT_POSSESSED,
                },
                castinfo_t {
                    name: CC_SHOTGUN,
                    type_0: MT_SHOTGUY,
                },
                castinfo_t {
                    name: CC_HEAVY,
                    type_0: MT_CHAINGUY,
                },
                castinfo_t {
                    name: CC_IMP,
                    type_0: MT_TROOP,
                },
                castinfo_t {
                    name: CC_DEMON,
                    type_0: MT_SERGEANT,
                },
                castinfo_t {
                    name: CC_LOST,
                    type_0: MT_SKULL,
                },
                castinfo_t {
                    name: CC_CACO,
                    type_0: MT_HEAD,
                },
                castinfo_t {
                    name: CC_HELL,
                    type_0: MT_KNIGHT,
                },
                castinfo_t {
                    name: CC_BARON,
                    type_0: MT_BRUISER,
                },
                castinfo_t {
                    name: CC_ARACH,
                    type_0: MT_BABY,
                },
                castinfo_t {
                    name: CC_PAIN,
                    type_0: MT_PAIN,
                },
                castinfo_t {
                    name: CC_REVEN,
                    type_0: MT_UNDEAD,
                },
                castinfo_t {
                    name: CC_MANCU,
                    type_0: MT_FATSO,
                },
                castinfo_t {
                    name: CC_ARCH,
                    type_0: MT_VILE,
                },
                castinfo_t {
                    name: CC_SPIDER,
                    type_0: MT_SPIDER,
                },
                castinfo_t {
                    name: CC_CYBER,
                    type_0: MT_CYBORG,
                },
                castinfo_t {
                    name: CC_HERO,
                    type_0: MT_PLAYER,
                },
                castinfo_t {
                    name: "",
                    type_0: MT_PLAYER,
                },
            ],
            castnum: 0,
            casttics: 0,
            caststate: 0,
            castdeath: false,
            castframes: 0,
            castonmelee: 0,
            castattacking: false,
        }
    }
}
