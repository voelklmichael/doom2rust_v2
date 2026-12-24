//! Finale and cast-call screens after episodes/levels (C: f_finale.c).
use crate::game::GameState;
use crate::overlay::Overlay;
use crate::prelude::*;
use crate::r_data::rd_i32;
use crate::s_sound::{change_music, start_music, start_sound_no_origin};
use crate::types::*;
use crate::v_video::{draw_patch_flipped, v_draw_patch};
use crate::w_wad::PatchH;
pub fn start_finale(g: &mut GameState) {
    g.requests.gameaction = GameAction::Nothing;
    g.g_game.gamestate = GameStateKind::Finale;
    g.g_game.viewactive = false;
    g.ui.automap.automapactive = false;
    if (if g.doomstat.gamemission == GameMission::PackChex {
        GameMission::Doom
    } else if g.doomstat.gamemission == GameMission::PackHacx {
        GameMission::Doom2
    } else {
        g.doomstat.gamemission
    }) == GameMission::Doom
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
        if g.doomstat.gameversion == GameVersion::Chex && screen.mission == GameMission::Doom {
            screen.level = 5;
        }
        if (if g.doomstat.gamemission == GameMission::PackChex {
            GameMission::Doom
        } else if g.doomstat.gamemission == GameMission::PackHacx {
            GameMission::Doom2
        } else {
            g.doomstat.gamemission
        }) == screen.mission
            && ((if g.doomstat.gamemission == GameMission::PackChex {
                GameMission::Doom
            } else if g.doomstat.gamemission == GameMission::PackHacx {
                GameMission::Doom2
            } else {
                g.doomstat.gamemission
            }) != GameMission::Doom
                || g.rules.gameepisode == screen.episode)
            && g.rules.gamemap == screen.level
        {
            g.ui.finale.finaletext = screen.text;
            g.ui.finale.finaleflat = screen.background;
        }
    }
    g.ui.finale.finalestage = Finalestage::Text;
    g.ui.finale.finalecount = 0_u32;
}
pub fn f_responder(g: &mut Overlay, event: &Event) -> bool {
    if g.ui.finale.finalestage == Finalestage::Cast {
        return cast_responder(g, event);
    }
    false
}
pub fn f_ticker(g: &mut Overlay) {
    if g.doomstat.gamemode == GameMode::Commercial && g.ui.finale.finalecount > 50_u32 {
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
                g.requests.gameaction = GameAction::Worlddone;
            }
        }
    }
    g.ui.finale.finalecount = g.ui.finale.finalecount.wrapping_add(1);
    if g.ui.finale.finalestage == Finalestage::Cast {
        cast_ticker(g);
        return;
    }
    if g.doomstat.gamemode == GameMode::Commercial {
        return;
    }
    if g.ui.finale.finalestage == Finalestage::Text
        && g.ui.finale.finalecount as usize
            > g.ui
                .finale
                .finaletext
                .len()
                .wrapping_mul(TEXTSPEED as usize)
                .wrapping_add(TEXTWAIT as usize)
    {
        g.ui.finale.finalecount = 0_u32;
        g.ui.finale.finalestage = Finalestage::Artscreen;
        g.d_main.wipegamestate = GameStateKind::ForceWipe;
        if g.rules.gameepisode == 3 {
            start_music(g, MUS_BUNNY);
        }
    }
}
pub fn text_write(g: &mut Overlay) {
    let _x: i32 = 0;
    let _y: i32 = 0;
    let mut ch = g.ui.finale.finaletext.bytes();
    let src = g.w_wad.lump_vec_name(g.ui.finale.finaleflat);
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
                let w: i32 = g.w_wad.patch_width(g.ui.hud.hu_font[c as usize]);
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
    g.d_main.wipegamestate = GameStateKind::ForceWipe;
    g.ui.finale.castnum = 0;
    g.ui.finale.caststate = g.info.mobjinfo[CASTORDER[g.ui.finale.castnum].type_0].seestate;
    g.ui.finale.casttics = g.info.states[g.ui.finale.caststate].tics;
    g.ui.finale.castdeath = false;
    g.ui.finale.finalestage = Finalestage::Cast;
    g.ui.finale.castframes = 0;
    g.ui.finale.castonmelee = false;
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
        let sfx: SfxId = match st {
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
            if g.ui.finale.castonmelee {
                g.ui.finale.caststate =
                    g.info.mobjinfo[CASTORDER[g.ui.finale.castnum].type_0].meleestate;
            } else {
                g.ui.finale.caststate =
                    g.info.mobjinfo[CASTORDER[g.ui.finale.castnum].type_0].missilestate;
            }
            g.ui.finale.castonmelee = !g.ui.finale.castonmelee;
            if g.ui.finale.caststate == S_NULL {
                if g.ui.finale.castonmelee {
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
            width += g.w_wad.patch_width(g.ui.hud.hu_font[c as usize]);
        }
    }
    let mut cx = 160 - width / 2;
    for b in text.bytes() {
        let c = crate::cstr::toupper(b as i32) - HU_FONTSTART;
        if !(0..=HU_FONTSIZE).contains(&c) {
            cx += 4;
        } else {
            let w = g.w_wad.patch_width(g.ui.hud.hu_font[c as usize]);
            v_draw_patch(g, cx, 180, g.ui.hud.hu_font[c as usize]);
            cx += w;
        }
    }
}
pub fn cast_drawer(g: &mut GameState) {
    v_draw_patch(g, 0, 0, g.w_wad.patch("BOSSBACK"));
    {
        let text = CASTORDER[g.ui.finale.castnum].name;
        cast_print(&mut g.overlay(), text);
    }
    let sprframe = g.renderer.things.sprites[g.info.states[g.ui.finale.caststate].sprite as usize]
        .spriteframes[(g.info.states[g.ui.finale.caststate].frame & FF_FRAMEMASK) as usize];
    let lump = sprframe.lump[0];
    let flip = sprframe.flip[0];
    let patch: PatchH = g.w_wad.patch_num(lump + g.assets.firstspritelump);
    if flip {
        draw_patch_flipped(g, 160, 170, patch);
    } else {
        v_draw_patch(g, 160, 170, patch);
    };
}
pub fn draw_patch_col(
    w_wad: &mut crate::w_wad::Wad,
    i_video: &mut crate::i_video::VideoState,
    x: i32,
    patch: PatchH,
    col: i32,
) {
    let data = &w_wad.lumps[patch.0].data;
    let video = &mut i_video.video;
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
    let p1: PatchH = g.w_wad.patch("PFUB2");
    let p2: PatchH = g.w_wad.patch("PFUB1");
    let mut scrolled: i32 = 320 - (g.ui.finale.finalecount as i32 - 230) / 2;
    scrolled = scrolled.clamp(0, 320);
    for x in 0..SCREENWIDTH {
        if x + scrolled < 320 {
            draw_patch_col(g.w_wad, g.i_video, x, p1, x + scrolled);
        } else {
            draw_patch_col(g.w_wad, g.i_video, x, p2, x + scrolled - 320);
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
            g.w_wad.patch("END0"),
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
        g.w_wad.patch(&name_s),
    );
}
fn art_screen_drawer(g: &mut Overlay) {
    if g.rules.gameepisode == 3 {
        bunny_scroll(g);
    } else {
        let lumpname: &str;
        match g.rules.gameepisode {
            1 => {
                if g.doomstat.gamemode == GameMode::Retail {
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
        v_draw_patch(g, 0, 0, g.w_wad.patch(lumpname));
    };
}
pub fn f_drawer(g: &mut GameState) {
    match g.ui.finale.finalestage {
        Finalestage::Cast => {
            cast_drawer(g);
        }
        Finalestage::Text => {
            text_write(&mut g.overlay());
        }
        Finalestage::Artscreen => {
            art_screen_drawer(&mut g.overlay());
        }
    };
}

pub struct FinaleState {
    laststage: i32,
    finalestage: Finalestage,
    finalecount: u32,
    textscreens: [Textscreen; 22],
    finaletext: &'static str,
    finaleflat: &'static str,

    castnum: usize,
    casttics: i32,
    caststate: StateId,
    castdeath: bool,
    castframes: i32,
    castonmelee: bool,
    castattacking: bool,
}
impl FinaleState {
    pub const fn new() -> Self {
        Self {
            laststage: 0,
            finalestage: Finalestage::Text,
            finalecount: 0,
            textscreens: [
                Textscreen {
                    mission: GameMission::Doom,
                    episode: 1,
                    level: 8,
                    background: "FLOOR4_8",
                    text: E1TEXT,
                },
                Textscreen {
                    mission: GameMission::Doom,
                    episode: 2,
                    level: 8,
                    background: "SFLR6_1",
                    text: E2TEXT,
                },
                Textscreen {
                    mission: GameMission::Doom,
                    episode: 3,
                    level: 8,
                    background: "MFLR8_4",
                    text: E3TEXT,
                },
                Textscreen {
                    mission: GameMission::Doom,
                    episode: 4,
                    level: 8,
                    background: "MFLR8_3",
                    text: E4TEXT,
                },
                Textscreen {
                    mission: GameMission::Doom2,
                    episode: 1,
                    level: 6,
                    background: "SLIME16",
                    text: C1TEXT,
                },
                Textscreen {
                    mission: GameMission::Doom2,
                    episode: 1,
                    level: 11,
                    background: "RROCK14",
                    text: C2TEXT,
                },
                Textscreen {
                    mission: GameMission::Doom2,
                    episode: 1,
                    level: 20,
                    background: "RROCK07",
                    text: C3TEXT,
                },
                Textscreen {
                    mission: GameMission::Doom2,
                    episode: 1,
                    level: 30,
                    background: "RROCK17",
                    text: C4TEXT,
                },
                Textscreen {
                    mission: GameMission::Doom2,
                    episode: 1,
                    level: 15,
                    background: "RROCK13",
                    text: C5TEXT,
                },
                Textscreen {
                    mission: GameMission::Doom2,
                    episode: 1,
                    level: 31,
                    background: "RROCK19",
                    text: C6TEXT,
                },
                Textscreen {
                    mission: GameMission::PackTnt,
                    episode: 1,
                    level: 6,
                    background: "SLIME16",
                    text: T1TEXT,
                },
                Textscreen {
                    mission: GameMission::PackTnt,
                    episode: 1,
                    level: 11,
                    background: "RROCK14",
                    text: T2TEXT,
                },
                Textscreen {
                    mission: GameMission::PackTnt,
                    episode: 1,
                    level: 20,
                    background: "RROCK07",
                    text: T3TEXT,
                },
                Textscreen {
                    mission: GameMission::PackTnt,
                    episode: 1,
                    level: 30,
                    background: "RROCK17",
                    text: T4TEXT,
                },
                Textscreen {
                    mission: GameMission::PackTnt,
                    episode: 1,
                    level: 15,
                    background: "RROCK13",
                    text: T5TEXT,
                },
                Textscreen {
                    mission: GameMission::PackTnt,
                    episode: 1,
                    level: 31,
                    background: "RROCK19",
                    text: T6TEXT,
                },
                Textscreen {
                    mission: GameMission::PackPlut,
                    episode: 1,
                    level: 6,
                    background: "SLIME16",
                    text: P1TEXT,
                },
                Textscreen {
                    mission: GameMission::PackPlut,
                    episode: 1,
                    level: 11,
                    background: "RROCK14",
                    text: P2TEXT,
                },
                Textscreen {
                    mission: GameMission::PackPlut,
                    episode: 1,
                    level: 20,
                    background: "RROCK07",
                    text: P3TEXT,
                },
                Textscreen {
                    mission: GameMission::PackPlut,
                    episode: 1,
                    level: 30,
                    background: "RROCK17",
                    text: P4TEXT,
                },
                Textscreen {
                    mission: GameMission::PackPlut,
                    episode: 1,
                    level: 15,
                    background: "RROCK13",
                    text: P5TEXT,
                },
                Textscreen {
                    mission: GameMission::PackPlut,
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
            castonmelee: false,
            castattacking: false,
        }
    }
}

pub static CASTORDER: [Castinfo; 18] = [
    Castinfo {
        name: CC_ZOMBIE,
        type_0: MobjKind::Possessed,
    },
    Castinfo {
        name: CC_SHOTGUN,
        type_0: MobjKind::Shotguy,
    },
    Castinfo {
        name: CC_HEAVY,
        type_0: MobjKind::Chainguy,
    },
    Castinfo {
        name: CC_IMP,
        type_0: MobjKind::Troop,
    },
    Castinfo {
        name: CC_DEMON,
        type_0: MobjKind::Sergeant,
    },
    Castinfo {
        name: CC_LOST,
        type_0: MobjKind::Skull,
    },
    Castinfo {
        name: CC_CACO,
        type_0: MobjKind::Head,
    },
    Castinfo {
        name: CC_HELL,
        type_0: MobjKind::Knight,
    },
    Castinfo {
        name: CC_BARON,
        type_0: MobjKind::Bruiser,
    },
    Castinfo {
        name: CC_ARACH,
        type_0: MobjKind::Baby,
    },
    Castinfo {
        name: CC_PAIN,
        type_0: MobjKind::Pain,
    },
    Castinfo {
        name: CC_REVEN,
        type_0: MobjKind::Undead,
    },
    Castinfo {
        name: CC_MANCU,
        type_0: MobjKind::Fatso,
    },
    Castinfo {
        name: CC_ARCH,
        type_0: MobjKind::Vile,
    },
    Castinfo {
        name: CC_SPIDER,
        type_0: MobjKind::Spider,
    },
    Castinfo {
        name: CC_CYBER,
        type_0: MobjKind::Cyborg,
    },
    Castinfo {
        name: CC_HERO,
        type_0: MobjKind::Player,
    },
    Castinfo {
        name: "",
        type_0: MobjKind::Player,
    },
];

pub const MUS_READ_M: usize = 65;
pub const MUS_EVIL: usize = 63;
pub const MUS_VICTOR: usize = 31;
pub const MUS_BUNNY: usize = 30;
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Finalestage {
    Text = 0,
    Artscreen = 1,
    Cast = 2,
}
impl Finalestage {}
#[derive(Copy, Clone)]
pub struct Textscreen {
    pub mission: GameMission,
    pub episode: usize,
    pub level: usize,
    pub background: &'static str,
    pub text: &'static str,
}
#[derive(Copy, Clone)]
pub struct Castinfo {
    pub name: &'static str,
    pub type_0: MobjKind,
}
pub const E1TEXT: &str = "Once you beat the big badasses and\nclean out the moon base you're supposed\nto win, aren't you? Aren't you? Where's\nyour fat reward and ticket home? What\nthe hell is this? It's not supposed to\nend this way!\n\nIt stinks like rotten meat, but looks\nlike the lost Deimos base.  Looks like\nyou're stuck on The Shores of Hell.\nThe only way out is through.\n\nTo continue the DOOM experience, play\nThe Shores of Hell and its amazing\nsequel, Inferno!\n";
pub const E2TEXT: &str = "You've done it! The hideous cyber-\ndemon lord that ruled the lost Deimos\nmoon base has been slain and you\nare triumphant! But ... where are\nyou? You clamber to the edge of the\nmoon and look down to see the awful\ntruth.\n\nDeimos floats above Hell itself!\nYou've never heard of anyone escaping\nfrom Hell, but you'll make the bastards\nsorry they ever heard of you! Quickly,\nyou rappel down to  the surface of\nHell.\n\nNow, it's on to the final chapter of\nDOOM! -- Inferno.";
pub const E3TEXT: &str = "The loathsome spiderdemon that\nmasterminded the invasion of the moon\nbases and caused so much death has had\nits ass kicked for all time.\n\nA hidden doorway opens and you enter.\nYou've proven too tough for Hell to\ncontain, and now Hell at last plays\nfair -- for you emerge from the door\nto see the green fields of Earth!\nHome at last.\n\nYou wonder what's been happening on\nEarth while you were battling evil\nunleashed. It's good that no Hell-\nspawn could have come through that\ndoor with you ...";
pub const E4TEXT: &str = "the spider mastermind must have sent forth\nits legions of hellspawn before your\nfinal confrontation with that terrible\nbeast from hell.  but you stepped forward\nand brought forth eternal damnation and\nsuffering upon the horde as a true hero\nwould in the face of something so evil.\n\nbesides, someone was gonna pay for what\nhappened to daisy, your pet rabbit.\n\nbut now, you see spread before you more\npotential pain and gibbitude as a nation\nof demons run amok among our cities.\n\nnext stop, hell on earth!";
pub const C1TEXT: &str = "YOU HAVE ENTERED DEEPLY INTO THE INFESTED\nSTARPORT. BUT SOMETHING IS WRONG. THE\nMONSTERS HAVE BROUGHT THEIR OWN REALITY\nWITH THEM, AND THE STARPORT'S TECHNOLOGY\nIS BEING SUBVERTED BY THEIR PRESENCE.\n\nAHEAD, YOU SEE AN OUTPOST OF HELL, A\nFORTIFIED ZONE. IF YOU CAN GET PAST IT,\nYOU CAN PENETRATE INTO THE HAUNTED HEART\nOF THE STARBASE AND FIND THE CONTROLLING\nSWITCH WHICH HOLDS EARTH'S POPULATION\nHOSTAGE.";
pub const C2TEXT: &str = "YOU HAVE WON! YOUR VICTORY HAS ENABLED\nHUMANKIND TO EVACUATE EARTH AND ESCAPE\nTHE NIGHTMARE.  NOW YOU ARE THE ONLY\nHUMAN LEFT ON THE FACE OF THE PLANET.\nCANNIBAL MUTATIONS, CARNIVOROUS ALIENS,\nAND EVIL SPIRITS ARE YOUR ONLY NEIGHBORS.\nYOU SIT BACK AND WAIT FOR DEATH, CONTENT\nTHAT YOU HAVE SAVED YOUR SPECIES.\n\nBUT THEN, EARTH CONTROL BEAMS DOWN A\nMESSAGE FROM SPACE: \"SENSORS HAVE LOCATED\nTHE SOURCE OF THE ALIEN INVASION. IF YOU\nGO THERE, YOU MAY BE ABLE TO BLOCK THEIR\nENTRY.  THE ALIEN BASE IS IN THE HEART OF\nYOUR OWN HOME CITY, NOT FAR FROM THE\nSTARPORT.\" SLOWLY AND PAINFULLY YOU GET\nUP AND RETURN TO THE FRAY.";
pub const C3TEXT: &str = "YOU ARE AT THE CORRUPT HEART OF THE CITY,\nSURROUNDED BY THE CORPSES OF YOUR ENEMIES.\nYOU SEE NO WAY TO DESTROY THE CREATURES'\nENTRYWAY ON THIS SIDE, SO YOU CLENCH YOUR\nTEETH AND PLUNGE THROUGH IT.\n\nTHERE MUST BE A WAY TO CLOSE IT ON THE\nOTHER SIDE. WHAT DO YOU CARE IF YOU'VE\nGOT TO GO THROUGH HELL TO GET TO IT?";
pub const C4TEXT: &str = "THE HORRENDOUS VISAGE OF THE BIGGEST\nDEMON YOU'VE EVER SEEN CRUMBLES BEFORE\nYOU, AFTER YOU PUMP YOUR ROCKETS INTO\nHIS EXPOSED BRAIN. THE MONSTER SHRIVELS\nUP AND DIES, ITS THRASHING LIMBS\nDEVASTATING UNTOLD MILES OF HELL'S\nSURFACE.\n\nYOU'VE DONE IT. THE INVASION IS OVER.\nEARTH IS SAVED. HELL IS A WRECK. YOU\nWONDER WHERE BAD FOLKS WILL GO WHEN THEY\nDIE, NOW. WIPING THE SWEAT FROM YOUR\nFOREHEAD YOU BEGIN THE LONG TREK BACK\nHOME. REBUILDING EARTH OUGHT TO BE A\nLOT MORE FUN THAN RUINING IT WAS.\n";
pub const C5TEXT: &str = "CONGRATULATIONS, YOU'VE FOUND THE SECRET\nLEVEL! LOOKS LIKE IT'S BEEN BUILT BY\nHUMANS, RATHER THAN DEMONS. YOU WONDER\nWHO THE INMATES OF THIS CORNER OF HELL\nWILL BE.";
pub const C6TEXT: &str = "CONGRATULATIONS, YOU'VE FOUND THE\nSUPER SECRET LEVEL!  YOU'D BETTER\nBLAZE THROUGH THIS ONE!\n";
pub const P1TEXT: &str = "You gloat over the steaming carcass of the\nGuardian.  With its death, you've wrested\nthe Accelerator from the stinking claws\nof Hell.  You relax and glance around the\nroom.  Damn!  There was supposed to be at\nleast one working prototype, but you can't\nsee it. The demons must have taken it.\n\nYou must find the prototype, or all your\nstruggles will have been wasted. Keep\nmoving, keep fighting, keep killing.\nOh yes, keep living, too.";
pub const P2TEXT: &str = "Even the deadly Arch-Vile labyrinth could\nnot stop you, and you've gotten to the\nprototype Accelerator which is soon\nefficiently and permanently deactivated.\n\nYou're good at that kind of thing.";
pub const P3TEXT: &str = "You've bashed and battered your way into\nthe heart of the devil-hive.  Time for a\nSearch-and-Destroy mission, aimed at the\nGatekeeper, whose foul offspring is\ncascading to Earth.  Yeah, he's bad. But\nyou know who's worse!\n\nGrinning evilly, you check your gear, and\nget ready to give the bastard a little Hell\nof your own making!";
pub const P4TEXT: &str = "The Gatekeeper's evil face is splattered\nall over the place.  As its tattered corpse\ncollapses, an inverted Gate forms and\nsucks down the shards of the last\nprototype Accelerator, not to mention the\nfew remaining demons.  You're done. Hell\nhas gone back to pounding bad dead folks \ninstead of good live ones.  Remember to\ntell your grandkids to put a rocket\nlauncher in your coffin. If you go to Hell\nwhen you die, you'll need it for some\nfinal cleaning-up ...";
pub const P5TEXT: &str = "You've found the second-hardest level we\ngot. Hope you have a saved game a level or\ntwo previous.  If not, be prepared to die\naplenty. For master marines only.";
pub const P6TEXT: &str = "Betcha wondered just what WAS the hardest\nlevel we had ready for ya?  Now you know.\nNo one gets out alive.";
pub const T1TEXT: &str = "You've fought your way out of the infested\nexperimental labs.   It seems that UAC has\nonce again gulped it down.  With their\nhigh turnover, it must be hard for poor\nold UAC to buy corporate health insurance\nnowadays..\n\nAhead lies the military complex, now\nswarming with diseased horrors hot to get\ntheir teeth into you. With luck, the\ncomplex still has some warlike ordnance\nlaying around.";
pub const T2TEXT: &str = "You hear the grinding of heavy machinery\nahead.  You sure hope they're not stamping\nout new hellspawn, but you're ready to\nream out a whole herd if you have to.\nThey might be planning a blood feast, but\nyou feel about as mean as two thousand\nmaniacs packed into one mad killer.\n\nYou don't plan to go down easy.";
pub const T3TEXT: &str = "The vista opening ahead looks real damn\nfamiliar. Smells familiar, too -- like\nfried excrement. You didn't like this\nplace before, and you sure as hell ain't\nplanning to like it now. The more you\nbrood on it, the madder you get.\nHefting your gun, an evil grin trickles\nonto your face. Time to take some names.";
pub const T4TEXT: &str = "Suddenly, all is silent, from one horizon\nto the other. The agonizing echo of Hell\nfades away, the nightmare sky turns to\nblue, the heaps of monster corpses start \nto evaporate along with the evil stench \nthat filled the air. Jeeze, maybe you've\ndone it. Have you really won?\n\nSomething rumbles in the distance.\nA blue light begins to glow inside the\nruined skull of the demon-spitter.";
pub const T5TEXT: &str = "What now? Looks totally different. Kind\nof like King Tut's condo. Well,\nwhatever's here can't be any worse\nthan usual. Can it?  Or maybe it's best\nto let sleeping gods lie..";
pub const T6TEXT: &str = "Time for a vacation. You've burst the\nbowels of hell and by golly you're ready\nfor a break. You mutter to yourself,\nMaybe someone else can kick Hell's ass\nnext time around. Ahead lies a quiet town,\nwith peaceful flowing water, quaint\nbuildings, and presumably no Hellspawn.\n\nAs you step off the transport, you hear\nthe stomp of a cyberdemon's iron shoe.";
pub const CC_ZOMBIE: &str = "ZOMBIEMAN";
pub const CC_SHOTGUN: &str = "SHOTGUN GUY";
pub const CC_HEAVY: &str = "HEAVY WEAPON DUDE";
pub const CC_IMP: &str = "IMP";
pub const CC_DEMON: &str = "DEMON";
pub const CC_LOST: &str = "LOST SOUL";
pub const CC_CACO: &str = "CACODEMON";
pub const CC_HELL: &str = "HELL KNIGHT";
pub const CC_BARON: &str = "BARON OF HELL";
pub const CC_ARACH: &str = "ARACHNOTRON";
pub const CC_PAIN: &str = "PAIN ELEMENTAL";
pub const CC_REVEN: &str = "REVENANT";
pub const CC_MANCU: &str = "MANCUBUS";
pub const CC_ARCH: &str = "ARCH-VILE";
pub const CC_SPIDER: &str = "THE SPIDER MASTERMIND";
pub const CC_CYBER: &str = "THE CYBERDEMON";
pub const CC_HERO: &str = "OUR HERO";
pub const TEXTSPEED: i32 = 3;
pub const TEXTWAIT: i32 = 250;
