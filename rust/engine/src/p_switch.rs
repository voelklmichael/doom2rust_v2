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
            let texture = texture_num_for_name(g.assets, name);
            g.world.switches.switchlist.push(texture);
        }
    }
}
pub fn start_button(g: &mut Sim, line: LineRef, w: Bwhere, texture: usize, time: i32) {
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
pub fn change_switch_texture(g: &mut Sim, line: LineRef, use_again: bool) {
    if !use_again {
        line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
    }
    let tex_top = g.world.level.sides[line.get(&g.world.level).side(0)].toptexture;
    let tex_mid = g.world.level.sides[line.get(&g.world.level).side(0)].midtexture;
    let tex_bot = g.world.level.sides[line.get(&g.world.level).side(0)].bottomtexture;
    let mut sound: SfxId = SFX_SWTCHN;
    if line.get(&g.world.level).special == LineSpecial::S1_EXIT {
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
            if use_again {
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
            if use_again {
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
            if use_again {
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
    if side != 0 && special != LineSpecial::W1_SECRET_EXIT {
        return false;
    }
    // monsters only open plain and keyed doors, never secret ones
    if g.world.thinkers.mobj(thing).player.is_none()
        && (line.get(&g.world.level).flags.intersects(LineFlags::SECRET)
            || !matches!(
                special,
                LineSpecial::DR_DOOR
                    | LineSpecial::D1_DOOR_OPEN_BLUE_KEY
                    | LineSpecial::D1_DOOR_OPEN_RED_KEY
                    | LineSpecial::D1_DOOR_OPEN_YELLOW_KEY
            ))
    {
        return false;
    }
    // What a switch starts, and whether it can be pressed again if that worked.
    let (worked, again) = match special {
        // doors opened by hand
        LineSpecial::DR_DOOR
        | LineSpecial::DR_DOOR_BLUE_KEY
        | LineSpecial::DR_DOOR_YELLOW_KEY
        | LineSpecial::DR_DOOR_RED_KEY
        | LineSpecial::D1_DOOR_OPEN
        | LineSpecial::D1_DOOR_OPEN_BLUE_KEY
        | LineSpecial::D1_DOOR_OPEN_RED_KEY
        | LineSpecial::D1_DOOR_OPEN_YELLOW_KEY
        | LineSpecial::DR_BLAZE_DOOR
        | LineSpecial::D1_BLAZE_DOOR_OPEN => {
            ev_vertical_door(g, line, thing);
            return true;
        }
        LineSpecial::S1_EXIT => {
            change_switch_texture(g, line, false);
            exit_level(g.requests);
            return true;
        }
        LineSpecial::S1_SECRET_EXIT => {
            change_switch_texture(g, line, false);
            secret_exit_level(g.requests, g.doomstat, g.w_wad);
            return true;
        }
        LineSpecial::SR_LIGHTS_TO_255 => {
            ev_light_turn_on(g, line, 255);
            change_switch_texture(g, line, true);
            return true;
        }
        LineSpecial::SR_LIGHTS_TO_35 => {
            ev_light_turn_on(g, line, 35);
            change_switch_texture(g, line, true);
            return true;
        }
        LineSpecial::S1_BLAZE_OPEN_BLUE_KEY
        | LineSpecial::S1_BLAZE_OPEN_RED_KEY
        | LineSpecial::S1_BLAZE_OPEN_YELLOW_KEY => (
            ev_do_locked_door(g, line, DoorKind::BlazeOpen, thing),
            false,
        ),
        LineSpecial::SR_BLAZE_OPEN_BLUE_KEY
        | LineSpecial::SR_BLAZE_OPEN_RED_KEY
        | LineSpecial::SR_BLAZE_OPEN_YELLOW_KEY => {
            (ev_do_locked_door(g, line, DoorKind::BlazeOpen, thing), true)
        }
        // used once
        LineSpecial::S1_STAIRS_BUILD_8 => (ev_build_stairs(g, line, Stair::Build8), false),
        LineSpecial::S1_DONUT => (ev_do_donut(g, line), false),
        LineSpecial::S1_PLAT_RAISE_AND_CHANGE_32 => {
            (ev_do_plat(g, line, PlatAction::RaiseAndChange, 32), false)
        }
        LineSpecial::S1_PLAT_RAISE_AND_CHANGE_24 => {
            (ev_do_plat(g, line, PlatAction::RaiseAndChange, 24), false)
        }
        LineSpecial::S1_FLOOR_RAISE_TO_NEAREST => {
            (ev_do_floor(g, line, FloorKind::RaiseFloorToNearest), false)
        }
        LineSpecial::S1_PLAT_RAISE_TO_NEAREST_AND_CHANGE => (
            ev_do_plat(g, line, PlatAction::RaiseToNearestAndChange, 0),
            false,
        ),
        LineSpecial::S1_PLAT_DOWN_WAIT_UP_STAY => {
            (ev_do_plat(g, line, PlatAction::DownWaitUpStay, 0), false)
        }
        LineSpecial::S1_FLOOR_LOWER_TO_LOWEST => {
            (ev_do_floor(g, line, FloorKind::LowerFloorToLowest), false)
        }
        LineSpecial::S1_DOOR_NORMAL => (ev_do_door(g, line, DoorKind::Normal), false),
        LineSpecial::S1_CEILING_LOWER_TO_FLOOR => {
            (ev_do_ceiling(g, line, CeilingKind::LowerToFloor), false)
        }
        LineSpecial::S1_CEILING_CRUSH_AND_RAISE => {
            (ev_do_ceiling(g, line, CeilingKind::CrushAndRaise), false)
        }
        LineSpecial::S1_DOOR_CLOSE => (ev_do_door(g, line, DoorKind::Close), false),
        LineSpecial::S1_FLOOR_RAISE_CRUSH => {
            (ev_do_floor(g, line, FloorKind::RaiseFloorCrush), false)
        }
        LineSpecial::S1_FLOOR_TURBO_LOWER => (ev_do_floor(g, line, FloorKind::TurboLower), false),
        LineSpecial::S1_FLOOR_RAISE => (ev_do_floor(g, line, FloorKind::RaiseFloor), false),
        LineSpecial::S1_FLOOR_LOWER => (ev_do_floor(g, line, FloorKind::LowerFloor), false),
        LineSpecial::S1_DOOR_OPEN => (ev_do_door(g, line, DoorKind::Open), false),
        LineSpecial::S1_DOOR_BLAZE_RAISE => (ev_do_door(g, line, DoorKind::BlazeRaise), false),
        LineSpecial::S1_DOOR_BLAZE_OPEN => (ev_do_door(g, line, DoorKind::BlazeOpen), false),
        LineSpecial::S1_DOOR_BLAZE_CLOSE => (ev_do_door(g, line, DoorKind::BlazeClose), false),
        LineSpecial::S1_PLAT_BLAZE_DWUS => (ev_do_plat(g, line, PlatAction::BlazeDwus, 0), false),
        LineSpecial::S1_STAIRS_TURBO_16 => (ev_build_stairs(g, line, Stair::Turbo16), false),
        LineSpecial::S1_FLOOR_RAISE_TURBO => {
            (ev_do_floor(g, line, FloorKind::RaiseFloorTurbo), false)
        }
        LineSpecial::S1_FLOOR_RAISE_512 => (ev_do_floor(g, line, FloorKind::RaiseFloor512), false),
        // buttons
        LineSpecial::SR_DOOR_CLOSE => (ev_do_door(g, line, DoorKind::Close), true),
        LineSpecial::SR_CEILING_LOWER_TO_FLOOR => {
            (ev_do_ceiling(g, line, CeilingKind::LowerToFloor), true)
        }
        LineSpecial::SR_FLOOR_LOWER => (ev_do_floor(g, line, FloorKind::LowerFloor), true),
        LineSpecial::SR_FLOOR_LOWER_TO_LOWEST => {
            (ev_do_floor(g, line, FloorKind::LowerFloorToLowest), true)
        }
        LineSpecial::SR_DOOR_OPEN => (ev_do_door(g, line, DoorKind::Open), true),
        LineSpecial::SR_PLAT_DOWN_WAIT_UP_STAY => {
            (ev_do_plat(g, line, PlatAction::DownWaitUpStay, 1), true)
        }
        LineSpecial::SR_DOOR_NORMAL => (ev_do_door(g, line, DoorKind::Normal), true),
        LineSpecial::SR_FLOOR_RAISE => (ev_do_floor(g, line, FloorKind::RaiseFloor), true),
        LineSpecial::SR_FLOOR_RAISE_CRUSH => {
            (ev_do_floor(g, line, FloorKind::RaiseFloorCrush), true)
        }
        LineSpecial::SR_PLAT_RAISE_AND_CHANGE_24 => {
            (ev_do_plat(g, line, PlatAction::RaiseAndChange, 24), true)
        }
        LineSpecial::SR_PLAT_RAISE_AND_CHANGE_32 => {
            (ev_do_plat(g, line, PlatAction::RaiseAndChange, 32), true)
        }
        LineSpecial::SR_PLAT_RAISE_TO_NEAREST_AND_CHANGE => (
            ev_do_plat(g, line, PlatAction::RaiseToNearestAndChange, 0),
            true,
        ),
        LineSpecial::SR_FLOOR_RAISE_TO_NEAREST => {
            (ev_do_floor(g, line, FloorKind::RaiseFloorToNearest), true)
        }
        LineSpecial::SR_FLOOR_TURBO_LOWER => (ev_do_floor(g, line, FloorKind::TurboLower), true),
        LineSpecial::SR_DOOR_BLAZE_RAISE => (ev_do_door(g, line, DoorKind::BlazeRaise), true),
        LineSpecial::SR_DOOR_BLAZE_OPEN => (ev_do_door(g, line, DoorKind::BlazeOpen), true),
        LineSpecial::SR_DOOR_BLAZE_CLOSE => (ev_do_door(g, line, DoorKind::BlazeClose), true),
        LineSpecial::SR_PLAT_BLAZE_DWUS => (ev_do_plat(g, line, PlatAction::BlazeDwus, 0), true),
        LineSpecial::SR_FLOOR_RAISE_TURBO => {
            (ev_do_floor(g, line, FloorKind::RaiseFloorTurbo), true)
        }
        _ => return true,
    };
    if worked {
        change_switch_texture(g, line, again);
    }
    true
}

pub struct Switches {
    /// The textures of the switches, in pairs: off and on.
    pub switchlist: Vec<usize>,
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
