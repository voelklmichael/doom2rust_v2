//! Finale and cast-call screens after episodes/levels (C: f_finale.c).
use crate::game::GameState;
use crate::overlay::Overlay;
use crate::prelude::*;
use crate::r_data::rd_i32;
use crate::s_sound::{change_music, start_music, start_sound_no_origin};
use crate::types::*;
use crate::v_video::{draw_patch_flipped, v_draw_patch};
use crate::w_wad::lump_vec_name;
use crate::w_wad::{patch_num, patch_width, w_patch, PatchH};
pub fn start_finale(g: &mut GameState) {
    g.requests.gameaction = GaNothing;
    g.g_game.gamestate = GsFinale;
    g.g_game.viewactive = false;
    g.ui.automap.automapactive = false;
    if (if g.doomstat.gamemission == PackChex {
        Doom
    } else if g.doomstat.gamemission == PackHacx {
        Doom2
    } else {
        g.doomstat.gamemission
    }) == Doom
    {
        change_music(g, MUS_VICTOR, true);
    } else {
        change_music(g, MUS_READ_M, true);
    }
    for i in 0_usize
        ..::core::mem::size_of::<[Textscreen; 22]>()
            .wrapping_div(::core::mem::size_of::<Textscreen>())
    {
        let screen = &mut g.ui.finale.textscreens[i];
        if g.doomstat.gameversion == ExeChex && screen.mission == Doom {
            screen.level = 5;
        }
        if (if g.doomstat.gamemission == PackChex {
            Doom
        } else if g.doomstat.gamemission == PackHacx {
            Doom2
        } else {
            g.doomstat.gamemission
        }) == screen.mission
            && ((if g.doomstat.gamemission == PackChex {
                Doom
            } else if g.doomstat.gamemission == PackHacx {
                Doom2
            } else {
                g.doomstat.gamemission
            }) != Doom
                || g.rules.gameepisode == screen.episode)
            && g.rules.gamemap == screen.level
        {
            g.ui.finale.finaletext = screen.text;
            g.ui.finale.finaleflat = screen.background;
        }
    }
    g.ui.finale.finalestage = FStageText;
    g.ui.finale.finalecount = 0_u32;
}
pub fn f_responder(g: &mut Overlay, event: &Event) -> bool {
    if g.ui.finale.finalestage == FStageCast {
        return cast_responder(g, event);
    }
    false
}
pub fn f_ticker(g: &mut Overlay) {
    if g.doomstat.gamemode == Commercial && g.ui.finale.finalecount > 50_u32 {
        let mut i: usize = 0_usize;
        while i < MAXPLAYERS {
            if g.world.roster.players[i].cmd.buttons != 0 {
                break;
            }
            i = i.wrapping_add(1);
        }
        if i < MAXPLAYERS {
            if g.rules.gamemap == 30 {
                start_cast(g);
            } else {
                g.requests.gameaction = GaWorlddone;
            }
        }
    }
    g.ui.finale.finalecount = g.ui.finale.finalecount.wrapping_add(1);
    if g.ui.finale.finalestage == FStageCast {
        cast_ticker(g);
        return;
    }
    if g.doomstat.gamemode == Commercial {
        return;
    }
    if g.ui.finale.finalestage == FStageText
        && g.ui.finale.finalecount as usize
            > g.ui
                .finale
                .finaletext
                .len()
                .wrapping_mul(TEXTSPEED as usize)
                .wrapping_add(TEXTWAIT as usize)
    {
        g.ui.finale.finalecount = 0_u32;
        g.ui.finale.finalestage = FStageArtscreen;
        g.d_main.wipegamestate = GsForceWipe;
        if g.rules.gameepisode == 3 {
            start_music(g, MUS_BUNNY);
        }
    }
}
pub fn text_write(g: &mut Overlay) {
    let _x: i32 = 0;
    let _y: i32 = 0;
    let mut ch = g.ui.finale.finaletext.bytes();
    let src = lump_vec_name(&g.w_wad, g.ui.finale.finaleflat);
    for y in 0..SCREENHEIGHT as usize {
        for x in 0..SCREENWIDTH as usize {
            g.i_video.video[y * SCREENWIDTH as usize + x] = src[((y & 63) << 6) + (x & 63)];
        }
    }
    let mut cx: i32 = 10;
    let mut cy: i32 = 10;
    let mut count: i32 = (g.ui.finale.finalecount as i32 - 10) / TEXTSPEED;
    if count < 0 {
        count = 0;
    }
    while count != 0 {
        let mut c: i32 = match ch.next() {
            Some(b) => b as i32,
            None => break,
        };
        if c == '\n' as i32 {
            cx = 10;
            cy += 11;
        } else {
            c = crate::cstr::toupper(c) - HU_FONTSTART;
            if !(0..=HU_FONTSIZE).contains(&c) {
                cx += 4;
            } else {
                let w: i32 = patch_width(&g.w_wad, g.ui.hud.hu_font[c as usize]);
                if cx + w > SCREENWIDTH {
                    break;
                }
                v_draw_patch(g, cx, cy, g.ui.hud.hu_font[c as usize]);
                cx += w;
            }
        }
        count -= 1;
    }
}
pub fn start_cast(g: &mut Overlay) {
    g.d_main.wipegamestate = GsForceWipe;
    g.ui.finale.castnum = 0;
    g.ui.finale.caststate = g.info.mobjinfo[CASTORDER[g.ui.finale.castnum].type_0].seestate;
    g.ui.finale.casttics = g.info.states[g.ui.finale.caststate].tics;
    g.ui.finale.castdeath = false;
    g.ui.finale.finalestage = FStageCast;
    g.ui.finale.castframes = 0;
    g.ui.finale.castonmelee = 0;
    g.ui.finale.castattacking = false;
    change_music(g, MUS_EVIL, true);
}
pub fn cast_ticker(g: &mut Overlay) {
    g.ui.finale.casttics -= 1;
    if g.ui.finale.casttics > 0 {
        return;
    }
    // whether the cast member goes back to walking
    let mut stop_attack = false;
    if g.info.states[g.ui.finale.caststate].tics == -1
        || g.info.states[g.ui.finale.caststate].nextstate == S_NULL
    {
        g.ui.finale.castnum += 1;
        g.ui.finale.castdeath = false;
        if CASTORDER[g.ui.finale.castnum].name.is_empty() {
            g.ui.finale.castnum = 0;
        }
        if g.info.mobjinfo[CASTORDER[g.ui.finale.castnum].type_0].seesound != 0 {
            start_sound_no_origin(
                g,
                g.info.mobjinfo[CASTORDER[g.ui.finale.castnum].type_0].seesound,
            );
        }
        g.ui.finale.caststate = g.info.mobjinfo[CASTORDER[g.ui.finale.castnum].type_0].seestate;
        g.ui.finale.castframes = 0;
    } else if g.ui.finale.caststate == S_PLAY_ATK1 {
        stop_attack = true;
    } else {
        let st = g.info.states[g.ui.finale.caststate].nextstate;
        g.ui.finale.caststate = st;
        g.ui.finale.castframes += 1;
        let sfx: Sfxenum = match st {
            154 => SFX_DSHTGN,
            185 => SFX_PISTOL,
            218 => SFX_SHOTGN,
            256 => SFX_VILATK,
            336 => SFX_SKESWG,
            338 => SFX_SKEPCH,
            340 => SFX_SKEATK,
            383 | 380 | 377 => SFX_FIRSHT,
            417..=419 => SFX_SHOTGN,
            454 => SFX_CLAW,
            486 => SFX_SGTATK,
            538 | 567 | 505 => SFX_FIRSHT,
            590 => SFX_SKLATK,
            616 | 617 => SFX_SHOTGN,
            648 => SFX_PLASMA,
            685 | 687 | 689 => SFX_RLAUNC,
            710 => SFX_SKLATK,
            _ => 0,
        };
        if sfx != 0 {
            start_sound_no_origin(g, sfx);
        }
    }
    if !stop_attack {
        if g.ui.finale.castframes == 12 {
            g.ui.finale.castattacking = true;
            if g.ui.finale.castonmelee != 0 {
                g.ui.finale.caststate =
                    g.info.mobjinfo[CASTORDER[g.ui.finale.castnum].type_0].meleestate;
            } else {
                g.ui.finale.caststate =
                    g.info.mobjinfo[CASTORDER[g.ui.finale.castnum].type_0].missilestate;
            }
            g.ui.finale.castonmelee ^= 1;
            if g.ui.finale.caststate == S_NULL {
                if g.ui.finale.castonmelee != 0 {
                    g.ui.finale.caststate =
                        g.info.mobjinfo[CASTORDER[g.ui.finale.castnum].type_0].meleestate;
                } else {
                    g.ui.finale.caststate =
                        g.info.mobjinfo[CASTORDER[g.ui.finale.castnum].type_0].missilestate;
                }
            }
        }
        stop_attack = g.ui.finale.castattacking
            && (g.ui.finale.castframes == 24
                || g.ui.finale.caststate
                    == g.info.mobjinfo[CASTORDER[g.ui.finale.castnum].type_0].seestate);
    }
    if stop_attack {
        g.ui.finale.castattacking = false;
        g.ui.finale.castframes = 0;
        g.ui.finale.caststate = g.info.mobjinfo[CASTORDER[g.ui.finale.castnum].type_0].seestate;
    }
    g.ui.finale.casttics = g.info.states[g.ui.finale.caststate].tics;
    if g.ui.finale.casttics == -1 {
        g.ui.finale.casttics = 15;
    }
}
pub fn cast_responder(g: &mut Overlay, ev: &Event) -> bool {
    if !matches!(*ev, Event::KeyDown { .. }) {
        return false;
    }
    if g.ui.finale.castdeath {
        return true;
    }
    g.ui.finale.castdeath = true;
    g.ui.finale.caststate = g.info.mobjinfo[CASTORDER[g.ui.finale.castnum].type_0].deathstate;
    g.ui.finale.casttics = g.info.states[g.ui.finale.caststate].tics;
    g.ui.finale.castframes = 0;
    g.ui.finale.castattacking = false;
    if g.info.mobjinfo[CASTORDER[g.ui.finale.castnum].type_0].deathsound != 0 {
        start_sound_no_origin(
            g,
            g.info.mobjinfo[CASTORDER[g.ui.finale.castnum].type_0].deathsound,
        );
    }
    true
}
pub fn cast_print(g: &mut Overlay, text: &str) {
    let mut width: i32 = 0;
    for b in text.bytes() {
        let c = crate::cstr::toupper(b as i32) - HU_FONTSTART;
        if !(0..=HU_FONTSIZE).contains(&c) {
            width += 4;
        } else {
            width += patch_width(&g.w_wad, g.ui.hud.hu_font[c as usize]);
        }
    }
    let mut cx = 160 - width / 2;
    for b in text.bytes() {
        let c = crate::cstr::toupper(b as i32) - HU_FONTSTART;
        if !(0..=HU_FONTSIZE).contains(&c) {
            cx += 4;
        } else {
            let w = patch_width(&g.w_wad, g.ui.hud.hu_font[c as usize]);
            v_draw_patch(g, cx, 180, g.ui.hud.hu_font[c as usize]);
            cx += w;
        }
    }
}
pub fn cast_drawer(g: &mut GameState) {
    v_draw_patch(g, 0, 0, w_patch(&g.w_wad, "BOSSBACK"));
    {
        let text = CASTORDER[g.ui.finale.castnum].name;
        cast_print(&mut g.overlay(), text);
    }
    let sprframe = g.renderer.things.sprites[g.info.states[g.ui.finale.caststate].sprite]
        .spriteframes[(g.info.states[g.ui.finale.caststate].frame & FF_FRAMEMASK) as usize];
    let lump: i32 = sprframe.lump[0] as i32;
    let flip = sprframe.flip[0];
    let patch: PatchH = patch_num(&g.w_wad, lump + g.assets.firstspritelump);
    if flip {
        draw_patch_flipped(g, 160, 170, patch);
    } else {
        v_draw_patch(g, 160, 170, patch);
    };
}
pub fn draw_patch_col(g: &mut Overlay, x: i32, patch: PatchH, col: i32) {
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
pub fn bunny_scroll(g: &mut Overlay) {
    let mut stage: i32;
    let p1: PatchH = w_patch(&g.w_wad, "PFUB2");
    let p2: PatchH = w_patch(&g.w_wad, "PFUB1");
    let mut scrolled: i32 = 320 - (g.ui.finale.finalecount as i32 - 230) / 2;
    scrolled = scrolled.clamp(0, 320);
    for x in 0..SCREENWIDTH {
        if x + scrolled < 320 {
            draw_patch_col(g, x, p1, x + scrolled);
        } else {
            draw_patch_col(g, x, p2, x + scrolled - 320);
        }
    }
    if g.ui.finale.finalecount < 1130_u32 {
        return;
    }
    if g.ui.finale.finalecount < 1180_u32 {
        v_draw_patch(
            g,
            (SCREENWIDTH - 13 * 8) / 2,
            (SCREENHEIGHT - 8 * 8) / 2,
            w_patch(&g.w_wad, "END0"),
        );
        g.ui.finale.laststage = 0;
        return;
    }
    stage =
        g.ui.finale
            .finalecount
            .wrapping_sub(1180_u32)
            .wrapping_div(5_u32) as i32;
    if stage > 6 {
        stage = 6;
    }
    if stage > g.ui.finale.laststage {
        start_sound_no_origin(g, SFX_PISTOL);
        g.ui.finale.laststage = stage;
    }
    let name_s: String = ::alloc::format!("END{}", stage);
    v_draw_patch(
        g,
        (SCREENWIDTH - 13 * 8) / 2,
        (SCREENHEIGHT - 8 * 8) / 2,
        w_patch(&g.w_wad, &name_s),
    );
}
fn art_screen_drawer(g: &mut Overlay) {
    if g.rules.gameepisode == 3 {
        bunny_scroll(g);
    } else {
        let lumpname: &str;
        match g.rules.gameepisode {
            1 => {
                if g.doomstat.gamemode == Retail {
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
        v_draw_patch(g, 0, 0, w_patch(&g.w_wad, lumpname));
    };
}
pub fn f_drawer(g: &mut GameState) {
    match g.ui.finale.finalestage {
        FStageCast => {
            cast_drawer(g);
        }
        FStageText => {
            text_write(&mut g.overlay());
        }
        FStageArtscreen => {
            art_screen_drawer(&mut g.overlay());
        }
    };
}

pub struct FFinaleState {
    laststage: i32,
    finalestage: Finalestage,
    finalecount: u32,
    textscreens: [Textscreen; 22],
    finaletext: &'static str,
    finaleflat: &'static str,

    castnum: usize,
    casttics: i32,
    caststate: Statenum,
    castdeath: bool,
    castframes: i32,
    castonmelee: i32,
    castattacking: bool,
}
impl FFinaleState {
    pub const fn new() -> Self {
        Self {
            laststage: 0,
            finalestage: FStageText,
            finalecount: 0,
            textscreens: [
                Textscreen {
                    mission: Doom,
                    episode: 1,
                    level: 8,
                    background: "FLOOR4_8",
                    text: E1TEXT,
                },
                Textscreen {
                    mission: Doom,
                    episode: 2,
                    level: 8,
                    background: "SFLR6_1",
                    text: E2TEXT,
                },
                Textscreen {
                    mission: Doom,
                    episode: 3,
                    level: 8,
                    background: "MFLR8_4",
                    text: E3TEXT,
                },
                Textscreen {
                    mission: Doom,
                    episode: 4,
                    level: 8,
                    background: "MFLR8_3",
                    text: E4TEXT,
                },
                Textscreen {
                    mission: Doom2,
                    episode: 1,
                    level: 6,
                    background: "SLIME16",
                    text: C1TEXT,
                },
                Textscreen {
                    mission: Doom2,
                    episode: 1,
                    level: 11,
                    background: "RROCK14",
                    text: C2TEXT,
                },
                Textscreen {
                    mission: Doom2,
                    episode: 1,
                    level: 20,
                    background: "RROCK07",
                    text: C3TEXT,
                },
                Textscreen {
                    mission: Doom2,
                    episode: 1,
                    level: 30,
                    background: "RROCK17",
                    text: C4TEXT,
                },
                Textscreen {
                    mission: Doom2,
                    episode: 1,
                    level: 15,
                    background: "RROCK13",
                    text: C5TEXT,
                },
                Textscreen {
                    mission: Doom2,
                    episode: 1,
                    level: 31,
                    background: "RROCK19",
                    text: C6TEXT,
                },
                Textscreen {
                    mission: PackTnt,
                    episode: 1,
                    level: 6,
                    background: "SLIME16",
                    text: T1TEXT,
                },
                Textscreen {
                    mission: PackTnt,
                    episode: 1,
                    level: 11,
                    background: "RROCK14",
                    text: T2TEXT,
                },
                Textscreen {
                    mission: PackTnt,
                    episode: 1,
                    level: 20,
                    background: "RROCK07",
                    text: T3TEXT,
                },
                Textscreen {
                    mission: PackTnt,
                    episode: 1,
                    level: 30,
                    background: "RROCK17",
                    text: T4TEXT,
                },
                Textscreen {
                    mission: PackTnt,
                    episode: 1,
                    level: 15,
                    background: "RROCK13",
                    text: T5TEXT,
                },
                Textscreen {
                    mission: PackTnt,
                    episode: 1,
                    level: 31,
                    background: "RROCK19",
                    text: T6TEXT,
                },
                Textscreen {
                    mission: PackPlut,
                    episode: 1,
                    level: 6,
                    background: "SLIME16",
                    text: P1TEXT,
                },
                Textscreen {
                    mission: PackPlut,
                    episode: 1,
                    level: 11,
                    background: "RROCK14",
                    text: P2TEXT,
                },
                Textscreen {
                    mission: PackPlut,
                    episode: 1,
                    level: 20,
                    background: "RROCK07",
                    text: P3TEXT,
                },
                Textscreen {
                    mission: PackPlut,
                    episode: 1,
                    level: 30,
                    background: "RROCK17",
                    text: P4TEXT,
                },
                Textscreen {
                    mission: PackPlut,
                    episode: 1,
                    level: 15,
                    background: "RROCK13",
                    text: P5TEXT,
                },
                Textscreen {
                    mission: PackPlut,
                    episode: 1,
                    level: 31,
                    background: "RROCK19",
                    text: P6TEXT,
                },
            ],
            finaletext: "",
            finaleflat: "",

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

pub static CASTORDER: [Castinfo; 18] = [
    Castinfo {
        name: CC_ZOMBIE,
        type_0: MtPossessed,
    },
    Castinfo {
        name: CC_SHOTGUN,
        type_0: MtShotguy,
    },
    Castinfo {
        name: CC_HEAVY,
        type_0: MtChainguy,
    },
    Castinfo {
        name: CC_IMP,
        type_0: MtTroop,
    },
    Castinfo {
        name: CC_DEMON,
        type_0: MtSergeant,
    },
    Castinfo {
        name: CC_LOST,
        type_0: MtSkull,
    },
    Castinfo {
        name: CC_CACO,
        type_0: MtHead,
    },
    Castinfo {
        name: CC_HELL,
        type_0: MtKnight,
    },
    Castinfo {
        name: CC_BARON,
        type_0: MtBruiser,
    },
    Castinfo {
        name: CC_ARACH,
        type_0: MtBaby,
    },
    Castinfo {
        name: CC_PAIN,
        type_0: MtPain,
    },
    Castinfo {
        name: CC_REVEN,
        type_0: MtUndead,
    },
    Castinfo {
        name: CC_MANCU,
        type_0: MtFatso,
    },
    Castinfo {
        name: CC_ARCH,
        type_0: MtVile,
    },
    Castinfo {
        name: CC_SPIDER,
        type_0: MtSpider,
    },
    Castinfo {
        name: CC_CYBER,
        type_0: MtCyborg,
    },
    Castinfo {
        name: CC_HERO,
        type_0: MtPlayer,
    },
    Castinfo {
        name: "",
        type_0: MtPlayer,
    },
];
