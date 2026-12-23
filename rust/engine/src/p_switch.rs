//! Wall switch textures and button handling (C: p_switch.c).
use crate::g_game::{exit_level, secret_exit_level};
use crate::p_ceilng::ev_do_ceiling;
use crate::p_doors::{ev_do_door, ev_do_locked_door, ev_vertical_door};
use crate::p_floor::{ev_build_stairs, ev_do_floor};
use crate::p_lights::ev_light_turn_on;
use crate::p_plats::ev_do_plat;
use crate::p_spec::ev_do_donut;
use crate::prelude::*;
use crate::r_data::texture_num_for_name;
use crate::s_sound::{s_start_sound, SoundOrigin};
use crate::sim::Sim;
use crate::types::*;
pub fn init_switch_list(g: &mut Sim) {
    let mut episode: i32 = 1;
    if g.doomstat.gamemode == registered || g.doomstat.gamemode == retail {
        episode = 2;
    } else if g.doomstat.gamemode == commercial {
        episode = 3;
    }
    let mut index: i32 = 0;
    let mut i: i32 = 0;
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
                g.world.switches.switchlist[index as usize] = texture_num_for_name(g, &name);
                let name = {
                    let n = ALPHSWITCHLIST[i as usize].name2;
                    String::from_utf8_lossy(&n[..n.iter().position(|&c| c == 0).unwrap_or(n.len())])
                        .into_owned()
                };
                g.world.switches.switchlist[index as usize + 1] = texture_num_for_name(g, &name);
                index += 2;
            }
            i += 1;
        }
    }
}
pub fn start_button(g: &mut Sim, line: LineRef, w: bwhere_e, texture: i32, time: i32) {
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
pub fn change_switch_texture(g: &mut Sim, line: LineRef, useAgain: i32) {
    if useAgain == 0 {
        line.get_mut(&mut g.world.level).special = 0;
    }
    let texTop: i32 = g.world.level.sides[line.get(&g.world.level).side(0)].toptexture as i32;
    let texMid: i32 = g.world.level.sides[line.get(&g.world.level).side(0)].midtexture as i32;
    let texBot: i32 = g.world.level.sides[line.get(&g.world.level).side(0)].bottomtexture as i32;
    let mut sound: sfxenum_t = sfx_swtchn;
    if line.get(&g.world.level).special == 11 {
        sound = sfx_swtchx;
    }
    for i in 0..g.world.switches.numswitches * 2 {
        if g.world.switches.switchlist[i as usize] == texTop {
            s_start_sound(g, g.world.switches.buttonlist[0].soundorg, sound);
            {
                let side = line.get(&g.world.level).side(0);
                let value = g.world.switches.switchlist[(i ^ 1) as usize] as i16;
                g.world.level.sides[side].toptexture = value;
            }
            if useAgain != 0 {
                start_button(
                    g,
                    line,
                    top,
                    g.world.switches.switchlist[i as usize],
                    BUTTONTIME,
                );
            }
            return;
        } else if g.world.switches.switchlist[i as usize] == texMid {
            s_start_sound(g, g.world.switches.buttonlist[0].soundorg, sound);
            {
                let side = line.get(&g.world.level).side(0);
                let value = g.world.switches.switchlist[(i ^ 1) as usize] as i16;
                g.world.level.sides[side].midtexture = value;
            }
            if useAgain != 0 {
                start_button(
                    g,
                    line,
                    middle,
                    g.world.switches.switchlist[i as usize],
                    BUTTONTIME,
                );
            }
            return;
        } else if g.world.switches.switchlist[i as usize] == texBot {
            s_start_sound(g, g.world.switches.buttonlist[0].soundorg, sound);
            {
                let side = line.get(&g.world.level).side(0);
                let value = g.world.switches.switchlist[(i ^ 1) as usize] as i16;
                g.world.level.sides[side].bottomtexture = value;
            }
            if useAgain != 0 {
                start_button(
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
pub fn use_special_line(g: &mut Sim, thing: MobjRef, line: LineRef, side: i32) -> bool {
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
            ev_vertical_door(g, line, thing);
            return true;
        }
        11 => {
            change_switch_texture(g, line, 0);
            exit_level(g);
            return true;
        }
        51 => {
            change_switch_texture(g, line, 0);
            secret_exit_level(g);
            return true;
        }
        138 => {
            ev_light_turn_on(g, line, 255);
            change_switch_texture(g, line, 1);
            return true;
        }
        139 => {
            ev_light_turn_on(g, line, 35);
            change_switch_texture(g, line, 1);
            return true;
        }
        133 | 135 | 137 => (ev_do_locked_door(g, line, vld_blazeOpen, thing), 0),
        99 | 134 | 136 => (ev_do_locked_door(g, line, vld_blazeOpen, thing), 1),
        // used once
        7 => (ev_build_stairs(g, line, build8), 0),
        9 => (ev_do_donut(g, line), 0),
        14 => (ev_do_plat(g, line, raiseAndChange, 32), 0),
        15 => (ev_do_plat(g, line, raiseAndChange, 24), 0),
        18 => (ev_do_floor(g, line, raiseFloorToNearest), 0),
        20 => (ev_do_plat(g, line, raiseToNearestAndChange, 0), 0),
        21 => (ev_do_plat(g, line, downWaitUpStay, 0), 0),
        23 => (ev_do_floor(g, line, lowerFloorToLowest), 0),
        29 => (ev_do_door(g, line, vld_normal), 0),
        41 => (ev_do_ceiling(g, line, lowerToFloor), 0),
        49 => (ev_do_ceiling(g, line, crushAndRaise), 0),
        50 => (ev_do_door(g, line, vld_close), 0),
        55 => (ev_do_floor(g, line, raiseFloorCrush), 0),
        71 => (ev_do_floor(g, line, turboLower), 0),
        101 => (ev_do_floor(g, line, raiseFloor), 0),
        102 => (ev_do_floor(g, line, lowerFloor), 0),
        103 => (ev_do_door(g, line, vld_open), 0),
        111 => (ev_do_door(g, line, vld_blazeRaise), 0),
        112 => (ev_do_door(g, line, vld_blazeOpen), 0),
        113 => (ev_do_door(g, line, vld_blazeClose), 0),
        122 => (ev_do_plat(g, line, blazeDWUS, 0), 0),
        127 => (ev_build_stairs(g, line, turbo16), 0),
        131 => (ev_do_floor(g, line, raiseFloorTurbo), 0),
        140 => (ev_do_floor(g, line, raiseFloor512), 0),
        // buttons
        42 => (ev_do_door(g, line, vld_close), 1),
        43 => (ev_do_ceiling(g, line, lowerToFloor), 1),
        45 => (ev_do_floor(g, line, lowerFloor), 1),
        60 => (ev_do_floor(g, line, lowerFloorToLowest), 1),
        61 => (ev_do_door(g, line, vld_open), 1),
        62 => (ev_do_plat(g, line, downWaitUpStay, 1), 1),
        63 => (ev_do_door(g, line, vld_normal), 1),
        64 => (ev_do_floor(g, line, raiseFloor), 1),
        65 => (ev_do_floor(g, line, raiseFloorCrush), 1),
        66 => (ev_do_plat(g, line, raiseAndChange, 24), 1),
        67 => (ev_do_plat(g, line, raiseAndChange, 32), 1),
        68 => (ev_do_plat(g, line, raiseToNearestAndChange, 0), 1),
        69 => (ev_do_floor(g, line, raiseFloorToNearest), 1),
        70 => (ev_do_floor(g, line, turboLower), 1),
        114 => (ev_do_door(g, line, vld_blazeRaise), 1),
        115 => (ev_do_door(g, line, vld_blazeOpen), 1),
        116 => (ev_do_door(g, line, vld_blazeClose), 1),
        123 => (ev_do_plat(g, line, blazeDWUS, 0), 1),
        132 => (ev_do_floor(g, line, raiseFloorTurbo), 1),
        _ => return true,
    };
    if worked != 0 {
        change_switch_texture(g, line, again);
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
