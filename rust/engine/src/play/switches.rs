//! Wall switch textures and button handling (C: p_switch.c).
use crate::error::DoomError;
use crate::play::ceilings::CeilingKind;
use crate::play::cues::{SoundOrigin, start_sound};
use crate::play::doors::use_door;
use crate::play::floors::Stair;
use crate::play::level::Side;
use crate::play::platforms::PlatformKind;
use crate::play::sim::Sim;
use crate::play::specials::{LineAction, perform};
use crate::play::surfaces::Surfaces;
use crate::prelude::*;

/// Tics until a button pops out again.
const BUTTON_TIME: i32 = 35;
/// Vanilla limit of buttons that are pressed in at once.
const MAX_BUTTONS: usize = 16;

/// The texture of a side that a switch is drawn with.
#[derive(Copy, Clone)]
enum SidePart {
    Upper,
    Middle,
    Lower,
}

impl SidePart {
    fn texture_mut(self, side: &mut Side) -> &mut usize {
        match self {
            SidePart::Upper => &mut side.top_texture,
            SidePart::Middle => &mut side.middle_texture,
            SidePart::Lower => &mut side.bottom_texture,
        }
    }
}

/// A pressed switch that pops out again.
#[derive(Copy, Clone)]
struct Button {
    line: LineRef,
    part: SidePart,
    /// The texture it pops out to.
    texture: usize,
    timer: i32,
    sound_origin: SoundOrigin,
}

/// Remembers to pop the switch on `line` out again, unless it is pressed in already.
fn start_button(g: &mut Sim, line: LineRef, part: SidePart, texture: usize) {
    let sound_origin = SoundOrigin::sector(g.world.level[line].front_sector);
    let buttons = &mut g.world.switches.buttons;
    if buttons.iter().flatten().any(|button| button.line == line) {
        return;
    }
    let slot = buttons.iter_mut().find(|slot| slot.is_none());
    *slot.expect("P_StartButton: no button slots left!") = Some(Button {
        line,
        part,
        texture,
        timer: BUTTON_TIME,
        sound_origin,
    });
}

/// Flips the switch on the front of `line`, if it has one. A line that cannot be used again loses
/// its special.
pub fn change_switch_texture(g: &mut Sim, line: LineRef, use_again: bool) {
    if !use_again {
        g.world.level[line].special = LineSpecial::NONE;
    }
    let side = g.world.level[line].side(0);
    let Some((index, part)) = g.world.switches.find(&g.world.level.sides[side]) else {
        return;
    };
    // vanilla bugs, kept: the sound comes from the first button that is waiting to pop out; and
    // exit switches sound like the others, as their special is cleared before it is looked at
    let origin = g.world.switches.buttons[0].map_or(SoundOrigin::None, |b| b.sound_origin);
    let textures = &g.world.switches.textures;
    let (old, new) = (textures[index], textures[index ^ 1]);
    start_sound(g, origin, Sfx::Swtchn);
    *part.texture_mut(&mut g.world.level.sides[side]) = new;
    if use_again {
        start_button(g, line, part, old);
    }
}

/// Counts the pressed buttons down and pops out those whose time is up.
pub fn update_buttons(g: &mut Sim) {
    for i in 0..MAX_BUTTONS {
        let Some(button) = &mut g.world.switches.buttons[i] else {
            continue;
        };
        button.timer -= 1;
        if button.timer != 0 {
            continue;
        }
        let button = *button;
        let side = g.world.level[button.line].side(0);
        *button.part.texture_mut(&mut g.world.level.sides[side]) = button.texture;
        start_sound(g, button.sound_origin, Sfx::Swtchn);
        g.world.switches.buttons[i] = None;
    }
}

/// Doors that are opened by using them, without a switch.
fn is_hand_door(special: LineSpecial) -> bool {
    matches!(
        special,
        LineSpecial::DR_DOOR
            | LineSpecial::DR_DOOR_BLUE_KEY
            | LineSpecial::DR_DOOR_YELLOW_KEY
            | LineSpecial::DR_DOOR_RED_KEY
            | LineSpecial::D1_DOOR_OPEN
            | LineSpecial::D1_DOOR_OPEN_BLUE_KEY
            | LineSpecial::D1_DOOR_OPEN_RED_KEY
            | LineSpecial::D1_DOOR_OPEN_YELLOW_KEY
            | LineSpecial::DR_BLAZE_DOOR
            | LineSpecial::D1_BLAZE_DOOR_OPEN
    )
}

/// What the switch of a line starts, and whether it can be pressed again.
fn switch_action(special: LineSpecial) -> Option<(LineAction, bool)> {
    use LineAction::*;
    Some(match special {
        LineSpecial::S1_EXIT => (Exit, false),
        LineSpecial::S1_SECRET_EXIT => (SecretExit, false),
        LineSpecial::SR_LIGHTS_TO_255 => (LightsOn(255), true),
        LineSpecial::SR_LIGHTS_TO_35 => (LightsOn(35), true),
        LineSpecial::S1_BLAZE_OPEN_BLUE_KEY
        | LineSpecial::S1_BLAZE_OPEN_RED_KEY
        | LineSpecial::S1_BLAZE_OPEN_YELLOW_KEY => (LockedDoor(DoorKind::BlazeOpen), false),
        LineSpecial::SR_BLAZE_OPEN_BLUE_KEY
        | LineSpecial::SR_BLAZE_OPEN_RED_KEY
        | LineSpecial::SR_BLAZE_OPEN_YELLOW_KEY => (LockedDoor(DoorKind::BlazeOpen), true),
        LineSpecial::S1_STAIRS_BUILD_8 => (Stairs(Stair::Build8), false),
        LineSpecial::S1_DONUT => (Donut, false),
        LineSpecial::S1_PLAT_RAISE_AND_CHANGE_32 => {
            (Platform(PlatformKind::RaiseAndChange, 32), false)
        }
        LineSpecial::S1_PLAT_RAISE_AND_CHANGE_24 => {
            (Platform(PlatformKind::RaiseAndChange, 24), false)
        }
        LineSpecial::S1_FLOOR_RAISE_TO_NEAREST => (Floor(FloorKind::RaiseFloorToNearest), false),
        LineSpecial::S1_PLAT_RAISE_TO_NEAREST_AND_CHANGE => {
            (Platform(PlatformKind::RaiseToNearestAndChange, 0), false)
        }
        LineSpecial::S1_PLAT_DOWN_WAIT_UP_STAY => {
            (Platform(PlatformKind::DownWaitUpStay, 0), false)
        }
        LineSpecial::S1_FLOOR_LOWER_TO_LOWEST => (Floor(FloorKind::LowerFloorToLowest), false),
        LineSpecial::S1_DOOR_NORMAL => (Door(DoorKind::Normal), false),
        LineSpecial::S1_CEILING_LOWER_TO_FLOOR => (Ceiling(CeilingKind::LowerToFloor), false),
        LineSpecial::S1_CEILING_CRUSH_AND_RAISE => (Ceiling(CeilingKind::CrushAndRaise), false),
        LineSpecial::S1_DOOR_CLOSE => (Door(DoorKind::Close), false),
        LineSpecial::S1_FLOOR_RAISE_CRUSH => (Floor(FloorKind::RaiseFloorCrush), false),
        LineSpecial::S1_FLOOR_TURBO_LOWER => (Floor(FloorKind::TurboLower), false),
        LineSpecial::S1_FLOOR_RAISE => (Floor(FloorKind::RaiseFloor), false),
        LineSpecial::S1_FLOOR_LOWER => (Floor(FloorKind::LowerFloor), false),
        LineSpecial::S1_DOOR_OPEN => (Door(DoorKind::Open), false),
        LineSpecial::S1_DOOR_BLAZE_RAISE => (Door(DoorKind::BlazeRaise), false),
        LineSpecial::S1_DOOR_BLAZE_OPEN => (Door(DoorKind::BlazeOpen), false),
        LineSpecial::S1_DOOR_BLAZE_CLOSE => (Door(DoorKind::BlazeClose), false),
        LineSpecial::S1_PLAT_BLAZE_DWUS => (Platform(PlatformKind::BlazeDownWaitUpStay, 0), false),
        LineSpecial::S1_STAIRS_TURBO_16 => (Stairs(Stair::Turbo16), false),
        LineSpecial::S1_FLOOR_RAISE_TURBO => (Floor(FloorKind::RaiseFloorTurbo), false),
        LineSpecial::S1_FLOOR_RAISE_512 => (Floor(FloorKind::RaiseFloor512), false),
        LineSpecial::SR_DOOR_CLOSE => (Door(DoorKind::Close), true),
        LineSpecial::SR_CEILING_LOWER_TO_FLOOR => (Ceiling(CeilingKind::LowerToFloor), true),
        LineSpecial::SR_FLOOR_LOWER => (Floor(FloorKind::LowerFloor), true),
        LineSpecial::SR_FLOOR_LOWER_TO_LOWEST => (Floor(FloorKind::LowerFloorToLowest), true),
        LineSpecial::SR_DOOR_OPEN => (Door(DoorKind::Open), true),
        LineSpecial::SR_PLAT_DOWN_WAIT_UP_STAY => (Platform(PlatformKind::DownWaitUpStay, 0), true),
        LineSpecial::SR_DOOR_NORMAL => (Door(DoorKind::Normal), true),
        LineSpecial::SR_FLOOR_RAISE => (Floor(FloorKind::RaiseFloor), true),
        LineSpecial::SR_FLOOR_RAISE_CRUSH => (Floor(FloorKind::RaiseFloorCrush), true),
        LineSpecial::SR_PLAT_RAISE_AND_CHANGE_24 => {
            (Platform(PlatformKind::RaiseAndChange, 24), true)
        }
        LineSpecial::SR_PLAT_RAISE_AND_CHANGE_32 => {
            (Platform(PlatformKind::RaiseAndChange, 32), true)
        }
        LineSpecial::SR_PLAT_RAISE_TO_NEAREST_AND_CHANGE => {
            (Platform(PlatformKind::RaiseToNearestAndChange, 0), true)
        }
        LineSpecial::SR_FLOOR_RAISE_TO_NEAREST => (Floor(FloorKind::RaiseFloorToNearest), true),
        LineSpecial::SR_FLOOR_TURBO_LOWER => (Floor(FloorKind::TurboLower), true),
        LineSpecial::SR_DOOR_BLAZE_RAISE => (Door(DoorKind::BlazeRaise), true),
        LineSpecial::SR_DOOR_BLAZE_OPEN => (Door(DoorKind::BlazeOpen), true),
        LineSpecial::SR_DOOR_BLAZE_CLOSE => (Door(DoorKind::BlazeClose), true),
        LineSpecial::SR_PLAT_BLAZE_DWUS => (Platform(PlatformKind::BlazeDownWaitUpStay, 0), true),
        LineSpecial::SR_FLOOR_RAISE_TURBO => (Floor(FloorKind::RaiseFloorTurbo), true),
        _ => return None,
    })
}

/// Does what the special of `line` is for when `thing` presses it from `side`; false if it
/// cannot be used that way.
pub fn use_special_line(g: &mut Sim, thing: MobjRef, line: LineRef, is_behind: bool) -> bool {
    let special = g.world.level[line].special;
    // vanilla bug, kept: the secret exit that is walked over passes for usable from behind
    if is_behind && special != LineSpecial::W1_SECRET_EXIT {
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
    if is_hand_door(special) {
        use_door(g, line, thing);
    } else if let Some((action, again)) = switch_action(special)
        && perform(g, action, line, false, thing)
    {
        change_switch_texture(g, line, again);
    }
    true
}

pub struct Switches {
    /// The textures of the switches, in pairs: off and on.
    textures: Vec<usize>,
    /// The switches that pop out again after a while.
    buttons: [Option<Button>; MAX_BUTTONS],
}
impl Switches {
    pub const fn new() -> Self {
        Self {
            textures: Vec::new(),
            buttons: [None; MAX_BUTTONS],
        }
    }
    /// Forgets the pressed buttons.
    pub fn release_buttons(&mut self) {
        self.buttons.fill(None);
    }
    /// The switch texture on `side`, as its place in the list and on the side.
    fn find(&self, side: &Side) -> Option<(usize, SidePart)> {
        let shown = [
            (SidePart::Upper, side.top_texture),
            (SidePart::Middle, side.middle_texture),
            (SidePart::Lower, side.bottom_texture),
        ];
        self.textures.iter().enumerate().find_map(|(i, &texture)| {
            let (part, _) = shown.into_iter().find(|&(_, shown)| shown == texture)?;
            Some((i, part))
        })
    }
    /// Looks up the textures of the switches that this version of the game has.
    pub fn load(&mut self, surfaces: &Surfaces, mode: GameMode) -> Result<(), DoomError> {
        let used = match mode {
            GameMode::Commercial => SWITCHES.len(),
            GameMode::Registered | GameMode::Retail => REGISTERED_SWITCHES,
            _ => SHAREWARE_SWITCHES,
        };
        self.textures.clear();
        for name in SWITCHES[..used].as_flattened() {
            self.textures.push(surfaces.texture(name)?);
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
