//! Sector/line specials, animated textures, scrollers (C: p_spec.c).
use crate::play::ceilings::{CeilingKind, start_ceilings, stop_crushers};
use crate::play::damage::damage_mobj;
use crate::play::doors::{
    spawn_door_closing_in_30_seconds, spawn_door_opening_in_5_minutes, start_doors,
    start_locked_doors,
};
use crate::play::floors::{FLOOR_SPEED, Stair, add_floor, build_stairs, start_floors};
use crate::play::lights::{
    FAST_DARK, SLOW_DARK, spawn_fire_flicker, spawn_glowing_light, spawn_light_flash,
    spawn_strobe_flash, start_strobes, turn_lights_off, turn_lights_on,
};
use crate::play::platforms::{PlatformKind, start_platforms, stop_platforms};
use crate::play::random::play_random;
use crate::play::sim::Sim;
use crate::play::surroundings::{TaggedSectors, get_next_sector};
use crate::play::switches::{change_switch_texture, update_buttons};
use crate::play::teleport::teleport;
use crate::prelude::*;

/// Projectiles trigger nothing and other monsters only teleports, lifts and doors.
fn may_cross(
    thinkers: &crate::play::thinkers::Thinkers,
    special: LineSpecial,
    thing: MobjRef,
) -> bool {
    let mobj = &thinkers[thing];
    if mobj.player.is_some() {
        return true;
    }
    !matches!(
        mobj.kind,
        MobjKind::Rocket
            | MobjKind::Plasma
            | MobjKind::Bfg
            | MobjKind::Troopshot
            | MobjKind::Headshot
            | MobjKind::Bruisershot
    ) && matches!(
        special,
        LineSpecial::W1_TELEPORT
            | LineSpecial::WR_TELEPORT
            | LineSpecial::W1_MONSTER_TELEPORT
            | LineSpecial::WR_MONSTER_TELEPORT
            | LineSpecial::W1_DOOR_NORMAL
            | LineSpecial::W1_PLAT_DOWN_WAIT_UP_STAY
            | LineSpecial::WR_PLAT_DOWN_WAIT_UP_STAY
    )
}

/// What the special of a line starts.
#[derive(Copy, Clone)]
pub enum LineAction {
    Door(DoorKind),
    /// A door that takes a key.
    LockedDoor(DoorKind),
    Floor(FloorKind),
    Ceiling(CeilingKind),
    RaiseCeilingLowerFloor,
    /// With the height in map units for `RaiseAndChange`.
    Platform(PlatformKind, i32),
    StopPlats,
    StopCrushers,
    Stairs(Stair),
    Donut,
    /// To a light level, or for 0 to that of the brightest neighbour.
    LightsOn(i32),
    LightsOff,
    Strobe,
    Teleport,
    /// A teleporter that players cannot use.
    MonsterTeleport,
    Exit,
    SecretExit,
}

/// Does `action` for the special of `line`, which `thing` triggered from `side`; false if nothing
/// came of it.
pub fn perform(
    g: &mut Sim,
    action: LineAction,
    line: LineRef,
    from_behind: bool,
    thing: MobjRef,
) -> bool {
    let tag = g.world.level[line].tag;
    match action {
        LineAction::Door(kind) => start_doors(g, tag, kind),
        LineAction::LockedDoor(kind) => start_locked_doors(g, line, kind, thing),
        LineAction::Floor(kind) => start_floors(g, line, kind),
        LineAction::Ceiling(kind) => start_ceilings(g, tag, kind),
        LineAction::RaiseCeilingLowerFloor => {
            let raised = start_ceilings(g, tag, CeilingKind::RaiseToHighest);
            let lowered = start_floors(g, line, FloorKind::LowerFloorToLowest);
            raised || lowered
        }
        LineAction::Platform(kind, amount) => start_platforms(g, line, kind, amount),
        LineAction::StopPlats => {
            stop_platforms(g, tag);
            true
        }
        LineAction::StopCrushers => stop_crushers(g, tag),
        LineAction::Stairs(kind) => build_stairs(g, tag, kind),
        LineAction::Donut => start_donuts(g, tag),
        LineAction::LightsOn(bright) => {
            turn_lights_on(g, tag, bright);
            true
        }
        LineAction::LightsOff => {
            turn_lights_off(g, tag);
            true
        }
        LineAction::Strobe => {
            start_strobes(g, tag);
            true
        }
        LineAction::Teleport | LineAction::MonsterTeleport => teleport(g, tag, from_behind, thing),
        LineAction::Exit => {
            g.requests.exit_level();
            true
        }
        LineAction::SecretExit => {
            g.requests.secret_exit_level();
            true
        }
    }
}

/// What walking over a line starts, and whether it does so every time.
fn walk_action(special: LineSpecial) -> Option<(LineAction, bool)> {
    use LineAction::*;
    // vanilla bug, kept: the exit lines are never used up
    Some(match special {
        LineSpecial::W1_DOOR_OPEN => (Door(DoorKind::Open), false),
        LineSpecial::W1_DOOR_CLOSE => (Door(DoorKind::Close), false),
        LineSpecial::W1_DOOR_NORMAL => (Door(DoorKind::Normal), false),
        LineSpecial::W1_FLOOR_RAISE => (Floor(FloorKind::RaiseFloor), false),
        LineSpecial::W1_CEILING_FAST_CRUSH_AND_RAISE => {
            (Ceiling(CeilingKind::FastCrushAndRaise), false)
        }
        LineSpecial::W1_STAIRS_BUILD_8 => (Stairs(Stair::Build8), false),
        LineSpecial::W1_PLAT_DOWN_WAIT_UP_STAY => {
            (Platform(PlatformKind::DownWaitUpStay, 0), false)
        }
        LineSpecial::W1_LIGHTS_ON => (LightsOn(0), false),
        LineSpecial::W1_LIGHTS_TO_255 => (LightsOn(255), false),
        LineSpecial::W1_DOOR_CLOSE_30_THEN_OPEN => (Door(DoorKind::CloseThenOpen), false),
        LineSpecial::W1_LIGHTS_STROBE => (Strobe, false),
        LineSpecial::W1_FLOOR_LOWER => (Floor(FloorKind::LowerFloor), false),
        LineSpecial::W1_PLAT_RAISE_TO_NEAREST_AND_CHANGE => {
            (Platform(PlatformKind::RaiseToNearestAndChange, 0), false)
        }
        LineSpecial::W1_CEILING_CRUSH_AND_RAISE => (Ceiling(CeilingKind::CrushAndRaise), false),
        LineSpecial::W1_FLOOR_RAISE_TO_TEXTURE => (Floor(FloorKind::RaiseToTexture), false),
        LineSpecial::W1_LIGHTS_TO_35 => (LightsOn(35), false),
        LineSpecial::W1_FLOOR_TURBO_LOWER => (Floor(FloorKind::TurboLower), false),
        LineSpecial::W1_FLOOR_LOWER_AND_CHANGE => (Floor(FloorKind::LowerAndChange), false),
        LineSpecial::W1_FLOOR_LOWER_TO_LOWEST => (Floor(FloorKind::LowerFloorToLowest), false),
        LineSpecial::W1_TELEPORT => (Teleport, false),
        LineSpecial::W1_CEILING_RAISE_FLOOR_LOWER => (RaiseCeilingLowerFloor, false),
        LineSpecial::W1_CEILING_LOWER_AND_CRUSH => (Ceiling(CeilingKind::LowerAndCrush), false),
        LineSpecial::W1_EXIT => (Exit, true),
        LineSpecial::W1_PLAT_PERPETUAL_RAISE => (Platform(PlatformKind::PerpetualRaise, 0), false),
        LineSpecial::W1_PLAT_STOP => (StopPlats, false),
        LineSpecial::W1_FLOOR_RAISE_CRUSH => (Floor(FloorKind::RaiseFloorCrush), false),
        LineSpecial::W1_CRUSHER_STOP => (StopCrushers, false),
        LineSpecial::W1_FLOOR_RAISE_24 => (Floor(FloorKind::RaiseFloor24), false),
        LineSpecial::W1_FLOOR_RAISE_24_AND_CHANGE => {
            (Floor(FloorKind::RaiseFloor24AndChange), false)
        }
        LineSpecial::W1_LIGHTS_OFF => (LightsOff, false),
        LineSpecial::W1_DOOR_BLAZE_RAISE => (Door(DoorKind::BlazeRaise), false),
        LineSpecial::W1_DOOR_BLAZE_OPEN => (Door(DoorKind::BlazeOpen), false),
        LineSpecial::W1_STAIRS_TURBO_16 => (Stairs(Stair::Turbo16), false),
        LineSpecial::W1_DOOR_BLAZE_CLOSE => (Door(DoorKind::BlazeClose), false),
        LineSpecial::W1_FLOOR_RAISE_TO_NEAREST => (Floor(FloorKind::RaiseFloorToNearest), false),
        LineSpecial::W1_PLAT_BLAZE_DWUS => (Platform(PlatformKind::BlazeDownWaitUpStay, 0), false),
        LineSpecial::W1_SECRET_EXIT => (SecretExit, true),
        LineSpecial::W1_MONSTER_TELEPORT => (MonsterTeleport, false),
        LineSpecial::W1_FLOOR_RAISE_TURBO => (Floor(FloorKind::RaiseFloorTurbo), false),
        LineSpecial::W1_CEILING_SILENT_CRUSH_AND_RAISE => {
            (Ceiling(CeilingKind::SilentCrushAndRaise), false)
        }
        LineSpecial::WR_CEILING_LOWER_AND_CRUSH => (Ceiling(CeilingKind::LowerAndCrush), true),
        LineSpecial::WR_CEILING_CRUSH_AND_RAISE => (Ceiling(CeilingKind::CrushAndRaise), true),
        LineSpecial::WR_CRUSHER_STOP => (StopCrushers, true),
        LineSpecial::WR_DOOR_CLOSE => (Door(DoorKind::Close), true),
        LineSpecial::WR_DOOR_CLOSE_30_THEN_OPEN => (Door(DoorKind::CloseThenOpen), true),
        LineSpecial::WR_CEILING_FAST_CRUSH_AND_RAISE => {
            (Ceiling(CeilingKind::FastCrushAndRaise), true)
        }
        LineSpecial::WR_LIGHTS_TO_35 => (LightsOn(35), true),
        LineSpecial::WR_LIGHTS_ON => (LightsOn(0), true),
        LineSpecial::WR_LIGHTS_TO_255 => (LightsOn(255), true),
        LineSpecial::WR_FLOOR_LOWER_TO_LOWEST => (Floor(FloorKind::LowerFloorToLowest), true),
        LineSpecial::WR_FLOOR_LOWER => (Floor(FloorKind::LowerFloor), true),
        LineSpecial::WR_FLOOR_LOWER_AND_CHANGE => (Floor(FloorKind::LowerAndChange), true),
        LineSpecial::WR_DOOR_OPEN => (Door(DoorKind::Open), true),
        LineSpecial::WR_PLAT_PERPETUAL_RAISE => (Platform(PlatformKind::PerpetualRaise, 0), true),
        LineSpecial::WR_PLAT_DOWN_WAIT_UP_STAY => (Platform(PlatformKind::DownWaitUpStay, 0), true),
        LineSpecial::WR_PLAT_STOP => (StopPlats, true),
        LineSpecial::WR_DOOR_NORMAL => (Door(DoorKind::Normal), true),
        LineSpecial::WR_FLOOR_RAISE => (Floor(FloorKind::RaiseFloor), true),
        LineSpecial::WR_FLOOR_RAISE_24 => (Floor(FloorKind::RaiseFloor24), true),
        LineSpecial::WR_FLOOR_RAISE_24_AND_CHANGE => {
            (Floor(FloorKind::RaiseFloor24AndChange), true)
        }
        LineSpecial::WR_FLOOR_RAISE_CRUSH => (Floor(FloorKind::RaiseFloorCrush), true),
        LineSpecial::WR_PLAT_RAISE_TO_NEAREST_AND_CHANGE => {
            (Platform(PlatformKind::RaiseToNearestAndChange, 0), true)
        }
        LineSpecial::WR_FLOOR_RAISE_TO_TEXTURE => (Floor(FloorKind::RaiseToTexture), true),
        LineSpecial::WR_TELEPORT => (Teleport, true),
        LineSpecial::WR_FLOOR_TURBO_LOWER => (Floor(FloorKind::TurboLower), true),
        LineSpecial::WR_DOOR_BLAZE_RAISE => (Door(DoorKind::BlazeRaise), true),
        LineSpecial::WR_DOOR_BLAZE_OPEN => (Door(DoorKind::BlazeOpen), true),
        LineSpecial::WR_DOOR_BLAZE_CLOSE => (Door(DoorKind::BlazeClose), true),
        LineSpecial::WR_PLAT_BLAZE_DWUS => (Platform(PlatformKind::BlazeDownWaitUpStay, 0), true),
        LineSpecial::WR_MONSTER_TELEPORT => (MonsterTeleport, true),
        LineSpecial::WR_FLOOR_RAISE_TO_NEAREST => (Floor(FloorKind::RaiseFloorToNearest), true),
        LineSpecial::WR_FLOOR_RAISE_TURBO => (Floor(FloorKind::RaiseFloorTurbo), true),
        _ => return None,
    })
}

/// `thing` has walked over `line`, perhaps from behind.
pub fn cross_special_line(g: &mut Sim, line: LineRef, from_behind: bool, thing: MobjRef) {
    let special = g.world.level[line].special;
    if !may_cross(&g.world.thinkers, special, thing) {
        return;
    }
    let Some((action, again)) = walk_action(special) else {
        return;
    };
    if matches!(action, LineAction::MonsterTeleport) && g.world.thinkers[thing].player.is_some() {
        return;
    }
    perform(g, action, line, from_behind, thing);
    if !again {
        g.world.level[line].special = LineSpecial::NONE;
    }
}

/// `thing` has shot `line`.
pub fn shoot_special_line(g: &mut Sim, thing: MobjRef, line: LineRef) {
    let special = g.world.level[line].special;
    // monsters can only shoot doors open
    if g.world.thinkers[thing].player.is_none() && special != LineSpecial::GR_DOOR_OPEN {
        return;
    }
    let (action, again) = match special {
        LineSpecial::G1_FLOOR_RAISE => (LineAction::Floor(FloorKind::RaiseFloor), false),
        LineSpecial::GR_DOOR_OPEN => (LineAction::Door(DoorKind::Open), true),
        LineSpecial::G1_PLAT_RAISE_TO_NEAREST_AND_CHANGE => (
            LineAction::Platform(PlatformKind::RaiseToNearestAndChange, 0),
            false,
        ),
        _ => return,
    };
    // the switch flips whether or not anything started
    perform(g, action, line, false, thing);
    change_switch_texture(g, line, again);
}

/// Hurts a player standing on a damaging floor, and counts secrets.
pub fn player_in_special_sector(g: &mut Sim, player: PlayerRef) {
    let mobj = g.world.player_mobj(player);
    let (sector, z) = (g.world.level[mobj.subsector].sector, mobj.z);
    if z != g.world.level[sector].floor_height {
        return;
    }
    let suit = g.world.roster[player].powers[PowerType::Ironfeet] != 0;
    let hurts = g.world.thinkers.level_time & 0x1f == 0;
    match g.world.level[sector].special {
        SectorSpecial::DAMAGE_10 => {
            if !suit && hurts {
                burn(g, player, 10);
            }
        }
        SectorSpecial::DAMAGE_5 => {
            if !suit && hurts {
                burn(g, player, 5);
            }
        }
        // the suit leaks now and then
        SectorSpecial::DAMAGE_20 | SectorSpecial::STROBE_FAST_DAMAGE_20 => {
            if (!suit || play_random(g) < 5) && hurts {
                burn(g, player, 20);
            }
        }
        SectorSpecial::SECRET => {
            g.world.roster[player].secret_count += 1;
            g.world.level[sector].special = SectorSpecial::NONE;
        }
        SectorSpecial::DAMAGE_20_AND_EXIT => {
            g.world.roster[player].cheats.remove(CheatFlags::GOD_MODE);
            if hurts {
                burn(g, player, 20);
            }
            if g.world.roster[player].health <= 10 {
                g.requests.exit_level();
            }
        }
        special => panic!("P_PlayerInSpecialSector: unknown special {special:?}"),
    }
}

/// Damage from the floor.
fn burn(g: &mut Sim, player: PlayerRef, damage: i32) {
    damage_mobj(g, g.world.roster[player].mobj(), None, None, damage);
}

/// What happens to the level each tic: the time limit, scrolling walls and buttons.
pub fn update_specials(g: &mut Sim) {
    if let Some(tics) = &mut g.world.specials.time_left {
        *tics -= 1;
        if *tics == 0 {
            g.requests.exit_level();
        }
    }
    for &line in &g.world.specials.scrollers {
        if g.world.level[line].special == LineSpecial::SCROLL_LEFT {
            let side = g.world.level[line].side(0);
            g.world.level.sides[side].column_offset += FRACUNIT;
        }
    }
    update_buttons(g);
}

/// Starts a donut around every sector with `tag` that has no special running: the ring around it
/// rises to the floor outside and takes its flat, and the hole in the middle lowers to the same
/// height. False if there was no such sector.
fn start_donuts(g: &mut Sim, tag: i32) -> bool {
    let mut tagged = TaggedSectors::new(tag);
    let mut started = false;
    while let Some(hole) = tagged.next_idle(&g.world.level) {
        started = true;
        let level = &g.world.level;
        let Some(ring) = get_next_sector(level, hole.line(level, 0), hole) else {
            g.requests.warnings.push("EV_DoDonut: linedef had no second sidedef! Unexpected behavior may occur in Vanilla Doom. ".to_string());
            break;
        };
        // what is behind the first line of the ring that does not lead back to the hole
        let outside = level
            .lines_of(ring)
            .iter()
            .map(|&line| level[line].back_sector)
            .find(|&back| back != Some(hole));
        let Some(outside) = outside else {
            continue;
        };
        let (target_height, texture) = match outside {
            Some(outside) => (level[outside].floor_height, level[outside].floor_flat),
            None => {
                g.requests.warnings.push("EV_DoDonut: WARNING: emulating buffer overrun due to NULL back sector. Unexpected behavior may occur in Vanilla Doom.".to_string());
                (DONUT_OVERRUN_HEIGHT, DONUT_OVERRUN_FLAT)
            }
        };
        add_floor(
            g,
            FloorMover {
                kind: FloorKind::DonutRaise,
                crush: false,
                sector: ring,
                direction: Direction::Up,
                new_special: SectorSpecial::NONE,
                texture,
                target_height,
                speed: FLOOR_SPEED / 2,
            },
        );
        add_floor(
            g,
            FloorMover {
                kind: FloorKind::LowerFloor,
                crush: false,
                sector: hole,
                direction: Direction::Down,
                new_special: SectorSpecial::NONE,
                texture: 0,
                target_height,
                speed: FLOOR_SPEED / 2,
            },
        );
    }
    started
}

/// Starts what the sectors and lines of a new level do by themselves.
pub fn spawn_specials(g: &mut Sim) {
    let timed = g.rules.time_limit > 0 && g.rules.deathmatch != 0;
    g.world.specials.time_left = timed.then(|| g.rules.time_limit * 60 * TICRATE);
    for sector in (0..g.world.level.sector_count).map(SectorRef) {
        match g.world.level[sector].special {
            SectorSpecial::LIGHT_BLINK_RANDOM => spawn_light_flash(g, sector),
            SectorSpecial::STROBE_FAST => spawn_strobe_flash(g, sector, FAST_DARK, false),
            SectorSpecial::STROBE_SLOW => spawn_strobe_flash(g, sector, SLOW_DARK, false),
            SectorSpecial::STROBE_FAST_DAMAGE_20 => {
                spawn_strobe_flash(g, sector, FAST_DARK, false);
                g.world.level[sector].special = SectorSpecial::STROBE_FAST_DAMAGE_20;
            }
            SectorSpecial::GLOW => spawn_glowing_light(g, sector),
            SectorSpecial::SECRET => g.world.roster.total_secrets += 1,
            SectorSpecial::DOOR_CLOSE_IN_30S => spawn_door_closing_in_30_seconds(g, sector),
            SectorSpecial::STROBE_SLOW_SYNC => spawn_strobe_flash(g, sector, SLOW_DARK, true),
            SectorSpecial::STROBE_FAST_SYNC => spawn_strobe_flash(g, sector, FAST_DARK, true),
            SectorSpecial::DOOR_RAISE_IN_5MIN => spawn_door_opening_in_5_minutes(g, sector),
            SectorSpecial::FIRE_FLICKER => spawn_fire_flicker(g, sector),
            _ => {}
        }
    }
    let lines = g.world.level.lines.iter().enumerate();
    g.world.specials.scrollers = lines
        .filter(|(_, line)| line.special == LineSpecial::SCROLL_LEFT)
        .map(|(i, _)| LineRef(i))
        .collect();
    if g.world.specials.scrollers.len() > MAX_LINE_ANIMS {
        panic!("Too many scrolling wall linedefs! (Vanilla limit is 64)");
    }
    g.world.ceilings.clear();
    g.world.platforms.clear();
    g.world.switches.release_buttons();
}

/// What the level does by itself.
pub struct Specials {
    /// Tics until the time limit of a deathmatch ends the level.
    time_left: Option<i32>,
    /// The lines whose wall scrolls.
    scrollers: Vec<LineRef>,
}

impl Specials {
    pub const fn new() -> Self {
        Self {
            time_left: None,
            scrollers: Vec::new(),
        }
    }
}

/// Vanilla limit of scrolling walls.
const MAX_LINE_ANIMS: usize = 64;

/// vanilla bug, kept: a donut with no sector outside takes these from past the level, as vanilla
/// finds them there by default.
const DONUT_OVERRUN_HEIGHT: Fixed = Fixed(0);

const DONUT_OVERRUN_FLAT: usize = 0x16;
