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
    let mut episode: i16 = 1;
    if g.doomstat.gamemode == GameMode::Registered || g.doomstat.gamemode == GameMode::Retail {
        episode = 2;
    } else if g.doomstat.gamemode == GameMode::Commercial {
        episode = 3;
    }
    g.world.switches.switchlist.clear();
    let used = ALPHSWITCHLIST
        .iter()
        .filter(|switch| switch.episode <= episode);
    for switch in used {
        for name in [switch.name1, switch.name2] {
            let texture = texture_num_for_name(g, name);
            g.world.switches.switchlist.push(texture as i16);
        }
    }
}
pub fn start_button(g: &mut Sim, line: LineRef, w: Bwhere, texture: i16, time: i32) {
    let buttons = &g.world.switches.buttonlist;
    if buttons.iter().any(|b| b.btimer != 0 && b.line == line) {
        return;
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
pub fn change_switch_texture(g: &mut Sim, line: LineRef, use_again: i32) {
    if use_again == 0 {
        line.get_mut(&mut g.world.level).special = 0;
    }
    let tex_top = g.world.level.sides[line.get(&g.world.level).side(0)].toptexture;
    let tex_mid = g.world.level.sides[line.get(&g.world.level).side(0)].midtexture;
    let tex_bot = g.world.level.sides[line.get(&g.world.level).side(0)].bottomtexture;
    let mut sound: SfxId = SFX_SWTCHN;
    if line.get(&g.world.level).special == 11 {
        sound = SFX_SWTCHX;
    }
    for i in 0..g.world.switches.switchlist.len() {
        if g.world.switches.switchlist[i] == tex_top {
            s_start_sound(g, g.world.switches.buttonlist[0].soundorg, sound);
            {
                let side = line.get(&g.world.level).side(0);
                let value = g.world.switches.switchlist[i ^ 1];
                g.world.level.sides[side].toptexture = value;
            }
            if use_again != 0 {
                start_button(
                    g,
                    line,
                    Bwhere::Upper,
                    g.world.switches.switchlist[i],
                    BUTTONTIME,
                );
            }
            return;
        } else if g.world.switches.switchlist[i] == tex_mid {
            s_start_sound(g, g.world.switches.buttonlist[0].soundorg, sound);
            {
                let side = line.get(&g.world.level).side(0);
                let value = g.world.switches.switchlist[i ^ 1];
                g.world.level.sides[side].midtexture = value;
            }
            if use_again != 0 {
                start_button(
                    g,
                    line,
                    Bwhere::Middle,
                    g.world.switches.switchlist[i],
                    BUTTONTIME,
                );
            }
            return;
        } else if g.world.switches.switchlist[i] == tex_bot {
            s_start_sound(g, g.world.switches.buttonlist[0].soundorg, sound);
            {
                let side = line.get(&g.world.level).side(0);
                let value = g.world.switches.switchlist[i ^ 1];
                g.world.level.sides[side].bottomtexture = value;
            }
            if use_again != 0 {
                start_button(
                    g,
                    line,
                    Bwhere::Lower,
                    g.world.switches.switchlist[i],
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
        133 | 135 | 137 => (ev_do_locked_door(g, line, DoorKind::BlazeOpen, thing), 0),
        99 | 134 | 136 => (ev_do_locked_door(g, line, DoorKind::BlazeOpen, thing), 1),
        // used once
        7 => (ev_build_stairs(g, line, Stair::Build8), 0),
        9 => (ev_do_donut(g, line), 0),
        14 => (ev_do_plat(g, line, PlatAction::RaiseAndChange, 32), 0),
        15 => (ev_do_plat(g, line, PlatAction::RaiseAndChange, 24), 0),
        18 => (ev_do_floor(g, line, FloorKind::RaiseFloorToNearest), 0),
        20 => (
            ev_do_plat(g, line, PlatAction::RaiseToNearestAndChange, 0),
            0,
        ),
        21 => (ev_do_plat(g, line, PlatAction::DownWaitUpStay, 0), 0),
        23 => (ev_do_floor(g, line, FloorKind::LowerFloorToLowest), 0),
        29 => (ev_do_door(g, line, DoorKind::Normal), 0),
        41 => (ev_do_ceiling(g, line, CeilingKind::LowerToFloor), 0),
        49 => (ev_do_ceiling(g, line, CeilingKind::CrushAndRaise), 0),
        50 => (ev_do_door(g, line, DoorKind::Close), 0),
        55 => (ev_do_floor(g, line, FloorKind::RaiseFloorCrush), 0),
        71 => (ev_do_floor(g, line, FloorKind::TurboLower), 0),
        101 => (ev_do_floor(g, line, FloorKind::RaiseFloor), 0),
        102 => (ev_do_floor(g, line, FloorKind::LowerFloor), 0),
        103 => (ev_do_door(g, line, DoorKind::Open), 0),
        111 => (ev_do_door(g, line, DoorKind::BlazeRaise), 0),
        112 => (ev_do_door(g, line, DoorKind::BlazeOpen), 0),
        113 => (ev_do_door(g, line, DoorKind::BlazeClose), 0),
        122 => (ev_do_plat(g, line, PlatAction::BlazeDwus, 0), 0),
        127 => (ev_build_stairs(g, line, Stair::Turbo16), 0),
        131 => (ev_do_floor(g, line, FloorKind::RaiseFloorTurbo), 0),
        140 => (ev_do_floor(g, line, FloorKind::RaiseFloor512), 0),
        // buttons
        42 => (ev_do_door(g, line, DoorKind::Close), 1),
        43 => (ev_do_ceiling(g, line, CeilingKind::LowerToFloor), 1),
        45 => (ev_do_floor(g, line, FloorKind::LowerFloor), 1),
        60 => (ev_do_floor(g, line, FloorKind::LowerFloorToLowest), 1),
        61 => (ev_do_door(g, line, DoorKind::Open), 1),
        62 => (ev_do_plat(g, line, PlatAction::DownWaitUpStay, 1), 1),
        63 => (ev_do_door(g, line, DoorKind::Normal), 1),
        64 => (ev_do_floor(g, line, FloorKind::RaiseFloor), 1),
        65 => (ev_do_floor(g, line, FloorKind::RaiseFloorCrush), 1),
        66 => (ev_do_plat(g, line, PlatAction::RaiseAndChange, 24), 1),
        67 => (ev_do_plat(g, line, PlatAction::RaiseAndChange, 32), 1),
        68 => (
            ev_do_plat(g, line, PlatAction::RaiseToNearestAndChange, 0),
            1,
        ),
        69 => (ev_do_floor(g, line, FloorKind::RaiseFloorToNearest), 1),
        70 => (ev_do_floor(g, line, FloorKind::TurboLower), 1),
        114 => (ev_do_door(g, line, DoorKind::BlazeRaise), 1),
        115 => (ev_do_door(g, line, DoorKind::BlazeOpen), 1),
        116 => (ev_do_door(g, line, DoorKind::BlazeClose), 1),
        123 => (ev_do_plat(g, line, PlatAction::BlazeDwus, 0), 1),
        132 => (ev_do_floor(g, line, FloorKind::RaiseFloorTurbo), 1),
        _ => return true,
    };
    if worked {
        change_switch_texture(g, line, again);
    }
    true
}

pub struct Switches {
    /// The textures of the switches, in pairs: off and on.
    pub switchlist: Vec<i16>,
    pub buttonlist: [Button; 16],
}
impl Switches {
    pub const fn new() -> Self {
        Self {
            switchlist: Vec::new(),
            buttonlist: [Button {
                line: LineRef::NONE,
                where_0: Bwhere::Upper,
                btexture: 0,
                btimer: 0,
                soundorg: SoundOrigin::None,
            }; 16],
        }
    }
}

pub static ALPHSWITCHLIST: [Switchlist; 40] = {
    [
        Switchlist {
            name1: "SW1BRCOM",
            name2: "SW2BRCOM",
            episode: 1,
        },
        Switchlist {
            name1: "SW1BRN1",
            name2: "SW2BRN1",
            episode: 1,
        },
        Switchlist {
            name1: "SW1BRN2",
            name2: "SW2BRN2",
            episode: 1,
        },
        Switchlist {
            name1: "SW1BRNGN",
            name2: "SW2BRNGN",
            episode: 1,
        },
        Switchlist {
            name1: "SW1BROWN",
            name2: "SW2BROWN",
            episode: 1,
        },
        Switchlist {
            name1: "SW1COMM",
            name2: "SW2COMM",
            episode: 1,
        },
        Switchlist {
            name1: "SW1COMP",
            name2: "SW2COMP",
            episode: 1,
        },
        Switchlist {
            name1: "SW1DIRT",
            name2: "SW2DIRT",
            episode: 1,
        },
        Switchlist {
            name1: "SW1EXIT",
            name2: "SW2EXIT",
            episode: 1,
        },
        Switchlist {
            name1: "SW1GRAY",
            name2: "SW2GRAY",
            episode: 1,
        },
        Switchlist {
            name1: "SW1GRAY1",
            name2: "SW2GRAY1",
            episode: 1,
        },
        Switchlist {
            name1: "SW1METAL",
            name2: "SW2METAL",
            episode: 1,
        },
        Switchlist {
            name1: "SW1PIPE",
            name2: "SW2PIPE",
            episode: 1,
        },
        Switchlist {
            name1: "SW1SLAD",
            name2: "SW2SLAD",
            episode: 1,
        },
        Switchlist {
            name1: "SW1STARG",
            name2: "SW2STARG",
            episode: 1,
        },
        Switchlist {
            name1: "SW1STON1",
            name2: "SW2STON1",
            episode: 1,
        },
        Switchlist {
            name1: "SW1STON2",
            name2: "SW2STON2",
            episode: 1,
        },
        Switchlist {
            name1: "SW1STONE",
            name2: "SW2STONE",
            episode: 1,
        },
        Switchlist {
            name1: "SW1STRTN",
            name2: "SW2STRTN",
            episode: 1,
        },
        Switchlist {
            name1: "SW1BLUE",
            name2: "SW2BLUE",
            episode: 2,
        },
        Switchlist {
            name1: "SW1CMT",
            name2: "SW2CMT",
            episode: 2,
        },
        Switchlist {
            name1: "SW1GARG",
            name2: "SW2GARG",
            episode: 2,
        },
        Switchlist {
            name1: "SW1GSTON",
            name2: "SW2GSTON",
            episode: 2,
        },
        Switchlist {
            name1: "SW1HOT",
            name2: "SW2HOT",
            episode: 2,
        },
        Switchlist {
            name1: "SW1LION",
            name2: "SW2LION",
            episode: 2,
        },
        Switchlist {
            name1: "SW1SATYR",
            name2: "SW2SATYR",
            episode: 2,
        },
        Switchlist {
            name1: "SW1SKIN",
            name2: "SW2SKIN",
            episode: 2,
        },
        Switchlist {
            name1: "SW1VINE",
            name2: "SW2VINE",
            episode: 2,
        },
        Switchlist {
            name1: "SW1WOOD",
            name2: "SW2WOOD",
            episode: 2,
        },
        Switchlist {
            name1: "SW1PANEL",
            name2: "SW2PANEL",
            episode: 3,
        },
        Switchlist {
            name1: "SW1ROCK",
            name2: "SW2ROCK",
            episode: 3,
        },
        Switchlist {
            name1: "SW1MET2",
            name2: "SW2MET2",
            episode: 3,
        },
        Switchlist {
            name1: "SW1WDMET",
            name2: "SW2WDMET",
            episode: 3,
        },
        Switchlist {
            name1: "SW1BRIK",
            name2: "SW2BRIK",
            episode: 3,
        },
        Switchlist {
            name1: "SW1MOD1",
            name2: "SW2MOD1",
            episode: 3,
        },
        Switchlist {
            name1: "SW1ZIM",
            name2: "SW2ZIM",
            episode: 3,
        },
        Switchlist {
            name1: "SW1STON6",
            name2: "SW2STON6",
            episode: 3,
        },
        Switchlist {
            name1: "SW1TEK",
            name2: "SW2TEK",
            episode: 3,
        },
        Switchlist {
            name1: "SW1MARB",
            name2: "SW2MARB",
            episode: 3,
        },
        Switchlist {
            name1: "SW1SKULL",
            name2: "SW2SKULL",
            episode: 3,
        },
    ]
};

#[derive(Copy, Clone)]
pub struct Switchlist {
    pub name1: &'static str,
    pub name2: &'static str,
    pub episode: i16,
}
pub const BUTTONTIME: i32 = 35;
