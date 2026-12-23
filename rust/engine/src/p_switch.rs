//! Wall switch textures and button handling (C: p_switch.c).
use crate::g_game::{G_ExitLevel, G_SecretExitLevel};
use crate::p_ceilng::EV_DoCeiling;
use crate::p_doors::{EV_DoDoor, EV_DoLockedDoor, EV_VerticalDoor};
use crate::p_floor::{EV_BuildStairs, EV_DoFloor};
use crate::p_lights::EV_LightTurnOn;
use crate::p_plats::EV_DoPlat;
use crate::p_spec::EV_DoDonut;
use crate::prelude::*;
use crate::r_data::R_TextureNumForName;
use crate::s_sound::{S_StartSound, SoundOrigin};
use crate::sim::Sim;
use crate::types::*;
pub fn P_InitSwitchList(g: &mut Sim) {
    let mut i: i32;
    let mut index: i32;
    let mut episode: i32;
    episode = 1;
    if g.doomstat.gamemode == registered || g.doomstat.gamemode == retail {
        episode = 2;
    } else if g.doomstat.gamemode == commercial {
        episode = 3;
    }
    index = 0;
    i = 0;
    while i < MAXSWITCHES {
        if ALPHSWITCHLIST[i as usize].episode == 0 {
            g.world.switches.numswitches = index / 2;
            g.world.switches.switchlist[index as usize] = -1;
            break;
        } else {
            if ALPHSWITCHLIST[i as usize].episode as i32 <= episode {
                let name = {
                    let n = ALPHSWITCHLIST[i as usize].name1;
                    String::from_utf8_lossy(&n[..n.iter().position(|&c| c == 0).unwrap_or(n.len())])
                        .into_owned()
                };
                g.world.switches.switchlist[index as usize] = R_TextureNumForName(g, &name);
                let name = {
                    let n = ALPHSWITCHLIST[i as usize].name2;
                    String::from_utf8_lossy(&n[..n.iter().position(|&c| c == 0).unwrap_or(n.len())])
                        .into_owned()
                };
                g.world.switches.switchlist[index as usize + 1] = R_TextureNumForName(g, &name);
                index += 2;
            }
            i += 1;
        }
    }
}
pub fn P_StartButton(g: &mut Sim, line: LineRef, w: bwhere_e, texture: i32, time: i32) {
    for i in 0..MAXBUTTONS {
        if g.world.switches.buttonlist[i].btimer != 0 && g.world.switches.buttonlist[i].line == line
        {
            return;
        }
    }
    for i in 0..MAXBUTTONS {
        if g.world.switches.buttonlist[i].btimer == 0 {
            g.world.switches.buttonlist[i].line = line;
            g.world.switches.buttonlist[i].where_0 = w;
            g.world.switches.buttonlist[i].btexture = texture;
            g.world.switches.buttonlist[i].btimer = time;
            g.world.switches.buttonlist[i].soundorg =
                SoundOrigin::sector(line.get(&g.world.level).frontsector);
            return;
        }
    }
    panic!("P_StartButton: no button slots left!");
}
pub fn P_ChangeSwitchTexture(g: &mut Sim, line: LineRef, useAgain: i32) {
    let mut sound: sfxenum_t;
    if useAgain == 0 {
        line.get_mut(&mut g.world.level).special = 0;
    }
    let texTop: i32 = g.world.level.sides[line.get(&g.world.level).side(0)].toptexture as i32;
    let texMid: i32 = g.world.level.sides[line.get(&g.world.level).side(0)].midtexture as i32;
    let texBot: i32 = g.world.level.sides[line.get(&g.world.level).side(0)].bottomtexture as i32;
    sound = sfx_swtchn;
    if line.get(&g.world.level).special == 11 {
        sound = sfx_swtchx;
    }
    for i in 0..g.world.switches.numswitches * 2 {
        if g.world.switches.switchlist[i as usize] == texTop {
            S_StartSound(g, g.world.switches.buttonlist[0].soundorg, sound);
            {
                let side = line.get(&g.world.level).side(0);
                let value = g.world.switches.switchlist[(i ^ 1) as usize] as i16;
                g.world.level.sides[side].toptexture = value;
            }
            if useAgain != 0 {
                P_StartButton(
                    g,
                    line,
                    top,
                    g.world.switches.switchlist[i as usize],
                    BUTTONTIME,
                );
            }
            return;
        } else if g.world.switches.switchlist[i as usize] == texMid {
            S_StartSound(g, g.world.switches.buttonlist[0].soundorg, sound);
            {
                let side = line.get(&g.world.level).side(0);
                let value = g.world.switches.switchlist[(i ^ 1) as usize] as i16;
                g.world.level.sides[side].midtexture = value;
            }
            if useAgain != 0 {
                P_StartButton(
                    g,
                    line,
                    middle,
                    g.world.switches.switchlist[i as usize],
                    BUTTONTIME,
                );
            }
            return;
        } else if g.world.switches.switchlist[i as usize] == texBot {
            S_StartSound(g, g.world.switches.buttonlist[0].soundorg, sound);
            {
                let side = line.get(&g.world.level).side(0);
                let value = g.world.switches.switchlist[(i ^ 1) as usize] as i16;
                g.world.level.sides[side].bottomtexture = value;
            }
            if useAgain != 0 {
                P_StartButton(
                    g,
                    line,
                    bottom,
                    g.world.switches.switchlist[i as usize],
                    BUTTONTIME,
                );
            }
            return;
        }
    }
}
/// Does what the special of `line` is for when `thing` presses it from `side`; false if it
/// cannot be used that way.
pub fn P_UseSpecialLine(g: &mut Sim, thing: MobjRef, line: LineRef, side: i32) -> bool {
    let special = line.get(&g.world.level).special;
    if side != 0 && special != 124 {
        return false;
    }
    // monsters only open plain and keyed doors, never secret ones
    if g.world.thinkers.mobj(thing).player.is_none()
        && (line.get(&g.world.level).flags & ML_SECRET != 0 || !matches!(special, 1 | 32 | 33 | 34))
    {
        return false;
    }
    // What a switch starts, and whether it can be pressed again (1) if that worked.
    let (worked, again) = match special {
        // doors opened by hand
        1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => {
            EV_VerticalDoor(g, line, thing);
            return true;
        }
        11 => {
            P_ChangeSwitchTexture(g, line, 0);
            G_ExitLevel(g);
            return true;
        }
        51 => {
            P_ChangeSwitchTexture(g, line, 0);
            G_SecretExitLevel(g);
            return true;
        }
        138 => {
            EV_LightTurnOn(g, line, 255);
            P_ChangeSwitchTexture(g, line, 1);
            return true;
        }
        139 => {
            EV_LightTurnOn(g, line, 35);
            P_ChangeSwitchTexture(g, line, 1);
            return true;
        }
        133 | 135 | 137 => (EV_DoLockedDoor(g, line, vld_blazeOpen, thing), 0),
        99 | 134 | 136 => (EV_DoLockedDoor(g, line, vld_blazeOpen, thing), 1),
        // used once
        7 => (EV_BuildStairs(g, line, build8), 0),
        9 => (EV_DoDonut(g, line), 0),
        14 => (EV_DoPlat(g, line, raiseAndChange, 32), 0),
        15 => (EV_DoPlat(g, line, raiseAndChange, 24), 0),
        18 => (EV_DoFloor(g, line, raiseFloorToNearest), 0),
        20 => (EV_DoPlat(g, line, raiseToNearestAndChange, 0), 0),
        21 => (EV_DoPlat(g, line, downWaitUpStay, 0), 0),
        23 => (EV_DoFloor(g, line, lowerFloorToLowest), 0),
        29 => (EV_DoDoor(g, line, vld_normal), 0),
        41 => (EV_DoCeiling(g, line, lowerToFloor), 0),
        49 => (EV_DoCeiling(g, line, crushAndRaise), 0),
        50 => (EV_DoDoor(g, line, vld_close), 0),
        55 => (EV_DoFloor(g, line, raiseFloorCrush), 0),
        71 => (EV_DoFloor(g, line, turboLower), 0),
        101 => (EV_DoFloor(g, line, raiseFloor), 0),
        102 => (EV_DoFloor(g, line, lowerFloor), 0),
        103 => (EV_DoDoor(g, line, vld_open), 0),
        111 => (EV_DoDoor(g, line, vld_blazeRaise), 0),
        112 => (EV_DoDoor(g, line, vld_blazeOpen), 0),
        113 => (EV_DoDoor(g, line, vld_blazeClose), 0),
        122 => (EV_DoPlat(g, line, blazeDWUS, 0), 0),
        127 => (EV_BuildStairs(g, line, turbo16), 0),
        131 => (EV_DoFloor(g, line, raiseFloorTurbo), 0),
        140 => (EV_DoFloor(g, line, raiseFloor512), 0),
        // buttons
        42 => (EV_DoDoor(g, line, vld_close), 1),
        43 => (EV_DoCeiling(g, line, lowerToFloor), 1),
        45 => (EV_DoFloor(g, line, lowerFloor), 1),
        60 => (EV_DoFloor(g, line, lowerFloorToLowest), 1),
        61 => (EV_DoDoor(g, line, vld_open), 1),
        62 => (EV_DoPlat(g, line, downWaitUpStay, 1), 1),
        63 => (EV_DoDoor(g, line, vld_normal), 1),
        64 => (EV_DoFloor(g, line, raiseFloor), 1),
        65 => (EV_DoFloor(g, line, raiseFloorCrush), 1),
        66 => (EV_DoPlat(g, line, raiseAndChange, 24), 1),
        67 => (EV_DoPlat(g, line, raiseAndChange, 32), 1),
        68 => (EV_DoPlat(g, line, raiseToNearestAndChange, 0), 1),
        69 => (EV_DoFloor(g, line, raiseFloorToNearest), 1),
        70 => (EV_DoFloor(g, line, turboLower), 1),
        114 => (EV_DoDoor(g, line, vld_blazeRaise), 1),
        115 => (EV_DoDoor(g, line, vld_blazeOpen), 1),
        116 => (EV_DoDoor(g, line, vld_blazeClose), 1),
        123 => (EV_DoPlat(g, line, blazeDWUS, 0), 1),
        132 => (EV_DoFloor(g, line, raiseFloorTurbo), 1),
        _ => return true,
    };
    if worked != 0 {
        P_ChangeSwitchTexture(g, line, again);
    }
    true
}

pub struct PSwitchState {
    pub switchlist: [i32; 100],
    pub numswitches: i32,
    pub buttonlist: [button_t; 16],
}
impl PSwitchState {
    pub const fn new() -> Self {
        Self {
            switchlist: [0; 100],
            numswitches: 0,
            buttonlist: [button_t {
                line: LineRef::NONE,
                where_0: top,
                btexture: 0,
                btimer: 0,
                soundorg: SoundOrigin::None,
            }; 16],
        }
    }
}

pub static ALPHSWITCHLIST: [switchlist_t; 41] = {
    [
        switchlist_t {
            name1: *b"SW1BRCOM\0",
            name2: *b"SW2BRCOM\0",
            episode: 1_i16,
        },
        switchlist_t {
            name1: *b"SW1BRN1\0\0",
            name2: *b"SW2BRN1\0\0",
            episode: 1_i16,
        },
        switchlist_t {
            name1: *b"SW1BRN2\0\0",
            name2: *b"SW2BRN2\0\0",
            episode: 1_i16,
        },
        switchlist_t {
            name1: *b"SW1BRNGN\0",
            name2: *b"SW2BRNGN\0",
            episode: 1_i16,
        },
        switchlist_t {
            name1: *b"SW1BROWN\0",
            name2: *b"SW2BROWN\0",
            episode: 1_i16,
        },
        switchlist_t {
            name1: *b"SW1COMM\0\0",
            name2: *b"SW2COMM\0\0",
            episode: 1_i16,
        },
        switchlist_t {
            name1: *b"SW1COMP\0\0",
            name2: *b"SW2COMP\0\0",
            episode: 1_i16,
        },
        switchlist_t {
            name1: *b"SW1DIRT\0\0",
            name2: *b"SW2DIRT\0\0",
            episode: 1_i16,
        },
        switchlist_t {
            name1: *b"SW1EXIT\0\0",
            name2: *b"SW2EXIT\0\0",
            episode: 1_i16,
        },
        switchlist_t {
            name1: *b"SW1GRAY\0\0",
            name2: *b"SW2GRAY\0\0",
            episode: 1_i16,
        },
        switchlist_t {
            name1: *b"SW1GRAY1\0",
            name2: *b"SW2GRAY1\0",
            episode: 1_i16,
        },
        switchlist_t {
            name1: *b"SW1METAL\0",
            name2: *b"SW2METAL\0",
            episode: 1_i16,
        },
        switchlist_t {
            name1: *b"SW1PIPE\0\0",
            name2: *b"SW2PIPE\0\0",
            episode: 1_i16,
        },
        switchlist_t {
            name1: *b"SW1SLAD\0\0",
            name2: *b"SW2SLAD\0\0",
            episode: 1_i16,
        },
        switchlist_t {
            name1: *b"SW1STARG\0",
            name2: *b"SW2STARG\0",
            episode: 1_i16,
        },
        switchlist_t {
            name1: *b"SW1STON1\0",
            name2: *b"SW2STON1\0",
            episode: 1_i16,
        },
        switchlist_t {
            name1: *b"SW1STON2\0",
            name2: *b"SW2STON2\0",
            episode: 1_i16,
        },
        switchlist_t {
            name1: *b"SW1STONE\0",
            name2: *b"SW2STONE\0",
            episode: 1_i16,
        },
        switchlist_t {
            name1: *b"SW1STRTN\0",
            name2: *b"SW2STRTN\0",
            episode: 1_i16,
        },
        switchlist_t {
            name1: *b"SW1BLUE\0\0",
            name2: *b"SW2BLUE\0\0",
            episode: 2_i16,
        },
        switchlist_t {
            name1: *b"SW1CMT\0\0\0",
            name2: *b"SW2CMT\0\0\0",
            episode: 2_i16,
        },
        switchlist_t {
            name1: *b"SW1GARG\0\0",
            name2: *b"SW2GARG\0\0",
            episode: 2_i16,
        },
        switchlist_t {
            name1: *b"SW1GSTON\0",
            name2: *b"SW2GSTON\0",
            episode: 2_i16,
        },
        switchlist_t {
            name1: *b"SW1HOT\0\0\0",
            name2: *b"SW2HOT\0\0\0",
            episode: 2_i16,
        },
        switchlist_t {
            name1: *b"SW1LION\0\0",
            name2: *b"SW2LION\0\0",
            episode: 2_i16,
        },
        switchlist_t {
            name1: *b"SW1SATYR\0",
            name2: *b"SW2SATYR\0",
            episode: 2_i16,
        },
        switchlist_t {
            name1: *b"SW1SKIN\0\0",
            name2: *b"SW2SKIN\0\0",
            episode: 2_i16,
        },
        switchlist_t {
            name1: *b"SW1VINE\0\0",
            name2: *b"SW2VINE\0\0",
            episode: 2_i16,
        },
        switchlist_t {
            name1: *b"SW1WOOD\0\0",
            name2: *b"SW2WOOD\0\0",
            episode: 2_i16,
        },
        switchlist_t {
            name1: *b"SW1PANEL\0",
            name2: *b"SW2PANEL\0",
            episode: 3_i16,
        },
        switchlist_t {
            name1: *b"SW1ROCK\0\0",
            name2: *b"SW2ROCK\0\0",
            episode: 3_i16,
        },
        switchlist_t {
            name1: *b"SW1MET2\0\0",
            name2: *b"SW2MET2\0\0",
            episode: 3_i16,
        },
        switchlist_t {
            name1: *b"SW1WDMET\0",
            name2: *b"SW2WDMET\0",
            episode: 3_i16,
        },
        switchlist_t {
            name1: *b"SW1BRIK\0\0",
            name2: *b"SW2BRIK\0\0",
            episode: 3_i16,
        },
        switchlist_t {
            name1: *b"SW1MOD1\0\0",
            name2: *b"SW2MOD1\0\0",
            episode: 3_i16,
        },
        switchlist_t {
            name1: *b"SW1ZIM\0\0\0",
            name2: *b"SW2ZIM\0\0\0",
            episode: 3_i16,
        },
        switchlist_t {
            name1: *b"SW1STON6\0",
            name2: *b"SW2STON6\0",
            episode: 3_i16,
        },
        switchlist_t {
            name1: *b"SW1TEK\0\0\0",
            name2: *b"SW2TEK\0\0\0",
            episode: 3_i16,
        },
        switchlist_t {
            name1: *b"SW1MARB\0\0",
            name2: *b"SW2MARB\0\0",
            episode: 3_i16,
        },
        switchlist_t {
            name1: *b"SW1SKULL\0",
            name2: *b"SW2SKULL\0",
            episode: 3_i16,
        },
        switchlist_t {
            name1: *b"\0\0\0\0\0\0\0\0\0",
            name2: *b"\0\0\0\0\0\0\0\0\0",
            episode: 0_i16,
        },
    ]
};
