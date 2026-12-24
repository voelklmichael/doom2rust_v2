//! Wall switch textures and button handling (C: p_switch.c).
use crate::error::DoomError;
use crate::g_game::{exit_level, secret_exit_level};
use crate::p_ceilng::ev_do_ceiling;
use crate::p_doors::{ev_do_door, ev_do_locked_door, ev_vertical_door};
use crate::p_floor::{ev_build_stairs, ev_do_floor};
use crate::p_lights::ev_light_turn_on;
use crate::p_plats::ev_do_plat;
use crate::p_spec::ev_do_donut;
use crate::prelude::*;
use crate::r_data::Assets;
use crate::s_sound::{SoundOrigin, s_start_sound};
use crate::sim::Sim;
use crate::types::*;
pub fn start_button(g: &mut Sim, line: LineRef, w: Bwhere, texture: usize, time: i32) {
    let soundorg = SoundOrigin::sector(g.world.level[line].frontsector);
    let buttons = &mut g.world.switches.buttonlist;
    if buttons.iter().flatten().any(|b| b.line == line) {
        return;
    }
    if let Some(slot) = buttons.iter_mut().find(|slot| slot.is_none()) {
        *slot = Some(Button {
            line,
            where_0: w,
            btexture: texture,
            btimer: time,
            soundorg,
        });
        return;
    }
    panic!("P_StartButton: no button slots left!");
}
pub fn change_switch_texture(g: &mut Sim, line: LineRef, use_again: bool) {
    if !use_again {
        g.world.level[line].special = LineSpecial::NONE;
    }
    let tex_top = g.world.level.sides[g.world.level[line].side(0)].toptexture;
    let tex_mid = g.world.level.sides[g.world.level[line].side(0)].midtexture;
    let tex_bot = g.world.level.sides[g.world.level[line].side(0)].bottomtexture;
    // vanilla bug, kept: the sound comes from the first button that is waiting to pop out
    let origin = g.world.switches.buttonlist[0].map_or(SoundOrigin::None, |b| b.soundorg);
    let mut sound: Sfx = Sfx::Swtchn;
    if g.world.level[line].special == LineSpecial::S1_EXIT {
        sound = Sfx::Swtchx;
    }
    for i in 0..g.world.switches.switchlist.len() {
        if g.world.switches.switchlist[i] == tex_top {
            s_start_sound(g, origin, sound);
            {
                let side = g.world.level[line].side(0);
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
            s_start_sound(g, origin, sound);
            {
                let side = g.world.level[line].side(0);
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
            s_start_sound(g, origin, sound);
            {
                let side = g.world.level[line].side(0);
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
    let special = g.world.level[line].special;
    if side != 0 && special != LineSpecial::W1_SECRET_EXIT {
        return false;
    }
    // monsters only open plain and keyed doors, never secret ones
    if g.world.thinkers[thing].player.is_none()
        && (g.world.level[line].flags.intersects(LineFlags::SECRET)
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
            secret_exit_level(g.requests);
            return true;
        }
        LineSpecial::SR_LIGHTS_TO_255 => {
            ev_light_turn_on(g, g.world.level[line].tag, 255);
            change_switch_texture(g, line, true);
            return true;
        }
        LineSpecial::SR_LIGHTS_TO_35 => {
            ev_light_turn_on(g, g.world.level[line].tag, 35);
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
        LineSpecial::S1_STAIRS_BUILD_8 => (
            ev_build_stairs(g, g.world.level[line].tag, Stair::Build8),
            false,
        ),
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
        LineSpecial::S1_DOOR_NORMAL => (
            ev_do_door(g, g.world.level[line].tag, DoorKind::Normal),
            false,
        ),
        LineSpecial::S1_CEILING_LOWER_TO_FLOOR => (
            ev_do_ceiling(g, g.world.level[line].tag, CeilingKind::LowerToFloor),
            false,
        ),
        LineSpecial::S1_CEILING_CRUSH_AND_RAISE => (
            ev_do_ceiling(g, g.world.level[line].tag, CeilingKind::CrushAndRaise),
            false,
        ),
        LineSpecial::S1_DOOR_CLOSE => (
            ev_do_door(g, g.world.level[line].tag, DoorKind::Close),
            false,
        ),
        LineSpecial::S1_FLOOR_RAISE_CRUSH => {
            (ev_do_floor(g, line, FloorKind::RaiseFloorCrush), false)
        }
        LineSpecial::S1_FLOOR_TURBO_LOWER => (ev_do_floor(g, line, FloorKind::TurboLower), false),
        LineSpecial::S1_FLOOR_RAISE => (ev_do_floor(g, line, FloorKind::RaiseFloor), false),
        LineSpecial::S1_FLOOR_LOWER => (ev_do_floor(g, line, FloorKind::LowerFloor), false),
        LineSpecial::S1_DOOR_OPEN => (
            ev_do_door(g, g.world.level[line].tag, DoorKind::Open),
            false,
        ),
        LineSpecial::S1_DOOR_BLAZE_RAISE => (
            ev_do_door(g, g.world.level[line].tag, DoorKind::BlazeRaise),
            false,
        ),
        LineSpecial::S1_DOOR_BLAZE_OPEN => (
            ev_do_door(g, g.world.level[line].tag, DoorKind::BlazeOpen),
            false,
        ),
        LineSpecial::S1_DOOR_BLAZE_CLOSE => (
            ev_do_door(g, g.world.level[line].tag, DoorKind::BlazeClose),
            false,
        ),
        LineSpecial::S1_PLAT_BLAZE_DWUS => (ev_do_plat(g, line, PlatAction::BlazeDwus, 0), false),
        LineSpecial::S1_STAIRS_TURBO_16 => (
            ev_build_stairs(g, g.world.level[line].tag, Stair::Turbo16),
            false,
        ),
        LineSpecial::S1_FLOOR_RAISE_TURBO => {
            (ev_do_floor(g, line, FloorKind::RaiseFloorTurbo), false)
        }
        LineSpecial::S1_FLOOR_RAISE_512 => (ev_do_floor(g, line, FloorKind::RaiseFloor512), false),
        // buttons
        LineSpecial::SR_DOOR_CLOSE => (
            ev_do_door(g, g.world.level[line].tag, DoorKind::Close),
            true,
        ),
        LineSpecial::SR_CEILING_LOWER_TO_FLOOR => (
            ev_do_ceiling(g, g.world.level[line].tag, CeilingKind::LowerToFloor),
            true,
        ),
        LineSpecial::SR_FLOOR_LOWER => (ev_do_floor(g, line, FloorKind::LowerFloor), true),
        LineSpecial::SR_FLOOR_LOWER_TO_LOWEST => {
            (ev_do_floor(g, line, FloorKind::LowerFloorToLowest), true)
        }
        LineSpecial::SR_DOOR_OPEN => (ev_do_door(g, g.world.level[line].tag, DoorKind::Open), true),
        LineSpecial::SR_PLAT_DOWN_WAIT_UP_STAY => {
            (ev_do_plat(g, line, PlatAction::DownWaitUpStay, 1), true)
        }
        LineSpecial::SR_DOOR_NORMAL => (
            ev_do_door(g, g.world.level[line].tag, DoorKind::Normal),
            true,
        ),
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
        LineSpecial::SR_DOOR_BLAZE_RAISE => (
            ev_do_door(g, g.world.level[line].tag, DoorKind::BlazeRaise),
            true,
        ),
        LineSpecial::SR_DOOR_BLAZE_OPEN => (
            ev_do_door(g, g.world.level[line].tag, DoorKind::BlazeOpen),
            true,
        ),
        LineSpecial::SR_DOOR_BLAZE_CLOSE => (
            ev_do_door(g, g.world.level[line].tag, DoorKind::BlazeClose),
            true,
        ),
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
    /// The switches that pop out again after a while.
    pub buttonlist: [Option<Button>; MAXBUTTONS],
}
impl Switches {
    pub const fn new() -> Self {
        Self {
            switchlist: Vec::new(),
            buttonlist: [None; MAXBUTTONS],
        }
    }
    /// Looks up the textures of the switches that this version of the game has.
    pub fn load(&mut self, assets: &Assets, gamemode: GameMode) -> Result<(), DoomError> {
        let used = match gamemode {
            GameMode::Commercial => SWITCHES.len(),
            GameMode::Registered | GameMode::Retail => REGISTERED_SWITCHES,
            _ => SHAREWARE_SWITCHES,
        };
        self.switchlist.clear();
        for name in SWITCHES[..used].as_flattened() {
            self.switchlist.push(assets.texture(name)?);
        }
        Ok(())
    }
}

/// The textures of the switches, off and on. The shareware game has the first of them.
static SWITCHES: [[&str; 2]; 40] = [
    ["SW1BRCOM", "SW2BRCOM"],
    ["SW1BRN1", "SW2BRN1"],
    ["SW1BRN2", "SW2BRN2"],
    ["SW1BRNGN", "SW2BRNGN"],
    ["SW1BROWN", "SW2BROWN"],
    ["SW1COMM", "SW2COMM"],
    ["SW1COMP", "SW2COMP"],
    ["SW1DIRT", "SW2DIRT"],
    ["SW1EXIT", "SW2EXIT"],
    ["SW1GRAY", "SW2GRAY"],
    ["SW1GRAY1", "SW2GRAY1"],
    ["SW1METAL", "SW2METAL"],
    ["SW1PIPE", "SW2PIPE"],
    ["SW1SLAD", "SW2SLAD"],
    ["SW1STARG", "SW2STARG"],
    ["SW1STON1", "SW2STON1"],
    ["SW1STON2", "SW2STON2"],
    ["SW1STONE", "SW2STONE"],
    ["SW1STRTN", "SW2STRTN"],
    ["SW1BLUE", "SW2BLUE"],
    ["SW1CMT", "SW2CMT"],
    ["SW1GARG", "SW2GARG"],
    ["SW1GSTON", "SW2GSTON"],
    ["SW1HOT", "SW2HOT"],
    ["SW1LION", "SW2LION"],
    ["SW1SATYR", "SW2SATYR"],
    ["SW1SKIN", "SW2SKIN"],
    ["SW1VINE", "SW2VINE"],
    ["SW1WOOD", "SW2WOOD"],
    ["SW1PANEL", "SW2PANEL"],
    ["SW1ROCK", "SW2ROCK"],
    ["SW1MET2", "SW2MET2"],
    ["SW1WDMET", "SW2WDMET"],
    ["SW1BRIK", "SW2BRIK"],
    ["SW1MOD1", "SW2MOD1"],
    ["SW1ZIM", "SW2ZIM"],
    ["SW1STON6", "SW2STON6"],
    ["SW1TEK", "SW2TEK"],
    ["SW1MARB", "SW2MARB"],
    ["SW1SKULL", "SW2SKULL"],
];
const SHAREWARE_SWITCHES: usize = 19;
const REGISTERED_SWITCHES: usize = 29;

pub const BUTTONTIME: i32 = 35;
