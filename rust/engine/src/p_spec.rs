//! Sector/line specials, animated textures, scrollers (C: p_spec.c).
use crate::g_game::{exit_level, secret_exit_level};
use crate::m_random::p_random;
use crate::p_ceilng::{ev_ceiling_crush_stop, ev_do_ceiling};
use crate::p_doors::{ev_do_door, spawn_door_close_in30, spawn_door_raise_in5_mins};
use crate::p_floor::{ev_build_stairs, ev_do_floor};
use crate::p_inter::damage_mobj;
use crate::p_lights::{
    ev_light_turn_on, ev_start_light_strobing, ev_turn_tag_lights_off, spawn_fire_flicker,
    spawn_glowing_light, spawn_light_flash, spawn_strobe_flash,
};
use crate::p_plats::{ev_do_plat, ev_stop_plat};
use crate::p_switch::change_switch_texture;
use crate::p_telept::ev_teleport;
use crate::p_tick::add_special;
use crate::prelude::*;
use crate::r_data::{check_texture_num_for_name, flat_num_for_name, texture_num_for_name};
use crate::s_sound::{s_start_sound, SoundOrigin};
use crate::sim::Sim;
use crate::types::CheatFlags;
use crate::types::Direction;
use crate::types::LineFlags;
use crate::types::LineRef;
use crate::types::LineSpecial;
use crate::types::MobjKind;
use crate::types::MobjRef;
use crate::types::PlayerRef;
use crate::types::SectorRef;
use crate::types::SectorSpecial;
use crate::types::SideRef;
use crate::types::SpecialRef;
use crate::types::{
    Button, CeilingKind, DoorKind, Fixed, FloorKind, FloorMover, PlatAction, PowerType, Stair,
    FLOORSPEED, FRACUNIT, INT_MAX, MAXBUTTONS, SFX_SWTCHN, SLOWDARK, TICRATE,
};
#[derive(Copy, Clone)]
pub struct Anim {
    pub istexture: bool,
    pub basepic: usize,
    pub numpics: usize,
    pub speed: i32,
}
/// NUL-terminated byte name -> String.
fn name_u8(n: &[u8]) -> String {
    let e = n.iter().position(|&c| c == 0).unwrap_or(n.len());
    String::from_utf8_lossy(&n[..e]).into_owned()
}
pub fn init_pic_anims(g: &mut Sim) {
    g.world.specials.anims.clear();
    let mut i = 0usize;
    while ANIMDEFS[i].istexture.is_some() {
        let d = ANIMDEFS[i];
        let startname = name_u8(&d.startname);
        let endname = name_u8(&d.endname);
        let (picnum, basepic);
        if d.istexture == Some(true) {
            if check_texture_num_for_name(g, &startname).is_none() {
                i += 1;
                continue;
            }
            picnum = texture_num_for_name(g, &endname);
            basepic = texture_num_for_name(g, &startname);
        } else {
            if g.w_wad.check_num_for_name(&startname).is_none() {
                i += 1;
                continue;
            }
            picnum = flat_num_for_name(g, &endname);
            basepic = flat_num_for_name(g, &startname);
        }
        if picnum <= basepic {
            panic!(
                "P_InitPicAnims: bad cycle from {} to {}",
                startname, endname
            );
        }
        let numpics = picnum - basepic + 1;
        g.world.specials.anims.push(Anim {
            istexture: d.istexture == Some(true),
            basepic,
            numpics,
            speed: d.speed,
        });
        i += 1;
    }
}
pub fn get_side(g: &mut Sim, sector: SectorRef, line: usize, side: usize) -> SideRef {
    let line = sector.line(&g.world.level, line);
    SideRef(line.get(&g.world.level).side(side))
}
pub fn get_sector(g: &mut Sim, sector: SectorRef, line: usize, side: usize) -> SectorRef {
    let side = get_side(g, sector, line, side);
    side.get(&g.world.level).sector
}
pub fn two_sided(g: &mut Sim, sector: SectorRef, line: usize) -> bool {
    let line = sector.line(&g.world.level, line);
    line.get(&g.world.level)
        .flags
        .intersects(LineFlags::TWOSIDED)
}
pub fn get_next_sector(g: &mut Sim, line: LineRef, sec: SectorRef) -> SectorRef {
    if !line
        .get(&g.world.level)
        .flags
        .intersects(LineFlags::TWOSIDED)
    {
        return SectorRef::NONE;
    }
    if line.get(&g.world.level).frontsector == sec {
        return line.get(&g.world.level).backsector;
    }
    line.get(&g.world.level).frontsector
}
pub fn find_lowest_floor_surrounding(g: &mut Sim, sec: SectorRef) -> Fixed {
    let mut floor: Fixed = sec.get(&g.world.level).floorheight;
    for i in 0..sec.get(&g.world.level).linecount {
        let check: LineRef = sec.line(&g.world.level, i);
        let other: SectorRef = get_next_sector(g, check, sec);
        if !other.is_none() && other.get(&g.world.level).floorheight < floor {
            floor = other.get(&g.world.level).floorheight;
        }
    }
    floor
}
pub fn find_highest_floor_surrounding(g: &mut Sim, sec: SectorRef) -> Fixed {
    let mut floor: Fixed = -Fixed(500) * FRACUNIT.0;
    for i in 0..sec.get(&g.world.level).linecount {
        let check: LineRef = sec.line(&g.world.level, i);
        let other: SectorRef = get_next_sector(g, check, sec);
        if !other.is_none() && other.get(&g.world.level).floorheight > floor {
            floor = other.get(&g.world.level).floorheight;
        }
    }
    floor
}
pub fn find_next_highest_floor(g: &mut Sim, sec: SectorRef, currentheight: i32) -> Fixed {
    let mut height: Fixed = Fixed(currentheight);
    let mut heightlist: [Fixed; 22] = [Fixed(0); 22];
    let mut i: usize = 0;
    let mut h: i32 = 0;
    while i < sec.get(&g.world.level).linecount {
        let check: LineRef = sec.line(&g.world.level, i);
        let other: SectorRef = get_next_sector(g, check, sec);
        if !other.is_none() && other.get(&g.world.level).floorheight > height {
            if h == MAX_ADJOINING_SECTORS + 1 {
                height = other.get(&g.world.level).floorheight;
            } else if h == MAX_ADJOINING_SECTORS + 2 {
                panic!("Sector with more than 22 adjoining sectors. Vanilla will crash here");
            }
            heightlist[h as usize] = other.get(&g.world.level).floorheight;
            h += 1;
        }
        i += 1;
    }
    if h == 0 {
        return Fixed(currentheight);
    }
    let mut min: i32 = heightlist[0_usize].0;
    for i in 1..h {
        if heightlist[i as usize] < Fixed(min) {
            min = heightlist[i as usize].0;
        }
    }
    Fixed(min)
}
pub fn find_lowest_ceiling_surrounding(g: &mut Sim, sec: SectorRef) -> Fixed {
    let mut height: Fixed = Fixed(INT_MAX);
    for i in 0..sec.get(&g.world.level).linecount {
        let check: LineRef = sec.line(&g.world.level, i);
        let other: SectorRef = get_next_sector(g, check, sec);
        if !other.is_none() && other.get(&g.world.level).ceilingheight < height {
            height = other.get(&g.world.level).ceilingheight;
        }
    }
    height
}
pub fn find_highest_ceiling_surrounding(g: &mut Sim, sec: SectorRef) -> Fixed {
    let mut height: Fixed = Fixed(0);
    for i in 0..sec.get(&g.world.level).linecount {
        let check: LineRef = sec.line(&g.world.level, i);
        let other: SectorRef = get_next_sector(g, check, sec);
        if !other.is_none() && other.get(&g.world.level).ceilingheight > height {
            height = other.get(&g.world.level).ceilingheight;
        }
    }
    height
}
/// The first sector after `after` with the tag of `line`.
pub fn find_sector_from_line_tag(
    g: &mut Sim,
    line: LineRef,
    after: Option<SectorRef>,
) -> Option<SectorRef> {
    let tag = line.get(&g.world.level).tag;
    let start = after.map_or(0, |sector| sector.0 + 1);
    (start..g.world.level.numsectors)
        .find(|&i| g.world.level.sectors[i].tag == tag)
        .map(SectorRef)
}
pub fn find_min_surrounding_light(g: &mut Sim, sector: SectorRef, max: i32) -> i32 {
    let mut min: i32 = max;
    for i in 0..sector.get(&g.world.level).linecount {
        let line: LineRef = sector.line(&g.world.level, i);
        let check: SectorRef = get_next_sector(g, line, sector);
        if !check.is_none() && check.get(&g.world.level).lightlevel < min {
            min = check.get(&g.world.level).lightlevel;
        }
    }
    min
}
pub fn cross_special_line(g: &mut Sim, linenum: i32, side: i32, thing: MobjRef) {
    let line: LineRef = LineRef(linenum as usize);
    if g.world.thinkers.mobj(thing).player.is_none() {
        match g.world.thinkers.mobj(thing).type_0 {
            MobjKind::Rocket
            | MobjKind::Plasma
            | MobjKind::Bfg
            | MobjKind::Troopshot
            | MobjKind::Headshot
            | MobjKind::Bruisershot => return,
            _ => {}
        }
        let mut ok: i32 = 0;
        match line.get(&g.world.level).special {
            LineSpecial::W1_TELEPORT
            | LineSpecial::WR_TELEPORT
            | LineSpecial::W1_MONSTER_TELEPORT
            | LineSpecial::WR_MONSTER_TELEPORT
            | LineSpecial::W1_DOOR_NORMAL
            | LineSpecial::W1_PLAT_DOWN_WAIT_UP_STAY
            | LineSpecial::WR_PLAT_DOWN_WAIT_UP_STAY => {
                ok = 1;
            }
            _ => {}
        }
        if ok == 0 {
            return;
        }
    }
    match line.get(&g.world.level).special {
        LineSpecial::W1_DOOR_OPEN => {
            ev_do_door(g, line, DoorKind::Open);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_DOOR_CLOSE => {
            ev_do_door(g, line, DoorKind::Close);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_DOOR_NORMAL => {
            ev_do_door(g, line, DoorKind::Normal);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_FLOOR_RAISE => {
            ev_do_floor(g, line, FloorKind::RaiseFloor);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_CEILING_FAST_CRUSH_AND_RAISE => {
            ev_do_ceiling(g, line, CeilingKind::FastCrushAndRaise);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_STAIRS_BUILD_8 => {
            ev_build_stairs(g, line, Stair::Build8);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_PLAT_DOWN_WAIT_UP_STAY => {
            ev_do_plat(g, line, PlatAction::DownWaitUpStay, 0);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_LIGHTS_ON => {
            ev_light_turn_on(g, line, 0);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_LIGHTS_TO_255 => {
            ev_light_turn_on(g, line, 255);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_DOOR_CLOSE_30_THEN_OPEN => {
            ev_do_door(g, line, DoorKind::Close30thenOpen);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_LIGHTS_STROBE => {
            ev_start_light_strobing(g, line);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_FLOOR_LOWER => {
            ev_do_floor(g, line, FloorKind::LowerFloor);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_PLAT_RAISE_TO_NEAREST_AND_CHANGE => {
            ev_do_plat(g, line, PlatAction::RaiseToNearestAndChange, 0);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_CEILING_CRUSH_AND_RAISE => {
            ev_do_ceiling(g, line, CeilingKind::CrushAndRaise);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_FLOOR_RAISE_TO_TEXTURE => {
            ev_do_floor(g, line, FloorKind::RaiseToTexture);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_LIGHTS_TO_35 => {
            ev_light_turn_on(g, line, 35);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_FLOOR_TURBO_LOWER => {
            ev_do_floor(g, line, FloorKind::TurboLower);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_FLOOR_LOWER_AND_CHANGE => {
            ev_do_floor(g, line, FloorKind::LowerAndChange);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_FLOOR_LOWER_TO_LOWEST => {
            ev_do_floor(g, line, FloorKind::LowerFloorToLowest);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_TELEPORT => {
            ev_teleport(g, line, side, thing);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_CEILING_RAISE_FLOOR_LOWER => {
            ev_do_ceiling(g, line, CeilingKind::RaiseToHighest);
            ev_do_floor(g, line, FloorKind::LowerFloorToLowest);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_CEILING_LOWER_AND_CRUSH => {
            ev_do_ceiling(g, line, CeilingKind::LowerAndCrush);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_EXIT => {
            exit_level(g);
        }
        LineSpecial::W1_PLAT_PERPETUAL_RAISE => {
            ev_do_plat(g, line, PlatAction::PerpetualRaise, 0);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_PLAT_STOP => {
            ev_stop_plat(g, line);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_FLOOR_RAISE_CRUSH => {
            ev_do_floor(g, line, FloorKind::RaiseFloorCrush);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_CRUSHER_STOP => {
            ev_ceiling_crush_stop(g, line);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_FLOOR_RAISE_24 => {
            ev_do_floor(g, line, FloorKind::RaiseFloor24);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_FLOOR_RAISE_24_AND_CHANGE => {
            ev_do_floor(g, line, FloorKind::RaiseFloor24andChange);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_LIGHTS_OFF => {
            ev_turn_tag_lights_off(g, line);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_DOOR_BLAZE_RAISE => {
            ev_do_door(g, line, DoorKind::BlazeRaise);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_DOOR_BLAZE_OPEN => {
            ev_do_door(g, line, DoorKind::BlazeOpen);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_STAIRS_TURBO_16 => {
            ev_build_stairs(g, line, Stair::Turbo16);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_DOOR_BLAZE_CLOSE => {
            ev_do_door(g, line, DoorKind::BlazeClose);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_FLOOR_RAISE_TO_NEAREST => {
            ev_do_floor(g, line, FloorKind::RaiseFloorToNearest);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_PLAT_BLAZE_DWUS => {
            ev_do_plat(g, line, PlatAction::BlazeDwus, 0);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_SECRET_EXIT => {
            secret_exit_level(g);
        }
        LineSpecial::W1_MONSTER_TELEPORT => {
            if g.world.thinkers.mobj(thing).player.is_none() {
                ev_teleport(g, line, side, thing);
                line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
            }
        }
        LineSpecial::W1_FLOOR_RAISE_TURBO => {
            ev_do_floor(g, line, FloorKind::RaiseFloorTurbo);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::W1_CEILING_SILENT_CRUSH_AND_RAISE => {
            ev_do_ceiling(g, line, CeilingKind::SilentCrushAndRaise);
            line.get_mut(&mut g.world.level).special = LineSpecial::NONE;
        }
        LineSpecial::WR_CEILING_LOWER_AND_CRUSH => {
            ev_do_ceiling(g, line, CeilingKind::LowerAndCrush);
        }
        LineSpecial::WR_CEILING_CRUSH_AND_RAISE => {
            ev_do_ceiling(g, line, CeilingKind::CrushAndRaise);
        }
        LineSpecial::WR_CRUSHER_STOP => {
            ev_ceiling_crush_stop(g, line);
        }
        LineSpecial::WR_DOOR_CLOSE => {
            ev_do_door(g, line, DoorKind::Close);
        }
        LineSpecial::WR_DOOR_CLOSE_30_THEN_OPEN => {
            ev_do_door(g, line, DoorKind::Close30thenOpen);
        }
        LineSpecial::WR_CEILING_FAST_CRUSH_AND_RAISE => {
            ev_do_ceiling(g, line, CeilingKind::FastCrushAndRaise);
        }
        LineSpecial::WR_LIGHTS_TO_35 => {
            ev_light_turn_on(g, line, 35);
        }
        LineSpecial::WR_LIGHTS_ON => {
            ev_light_turn_on(g, line, 0);
        }
        LineSpecial::WR_LIGHTS_TO_255 => {
            ev_light_turn_on(g, line, 255);
        }
        LineSpecial::WR_FLOOR_LOWER_TO_LOWEST => {
            ev_do_floor(g, line, FloorKind::LowerFloorToLowest);
        }
        LineSpecial::WR_FLOOR_LOWER => {
            ev_do_floor(g, line, FloorKind::LowerFloor);
        }
        LineSpecial::WR_FLOOR_LOWER_AND_CHANGE => {
            ev_do_floor(g, line, FloorKind::LowerAndChange);
        }
        LineSpecial::WR_DOOR_OPEN => {
            ev_do_door(g, line, DoorKind::Open);
        }
        LineSpecial::WR_PLAT_PERPETUAL_RAISE => {
            ev_do_plat(g, line, PlatAction::PerpetualRaise, 0);
        }
        LineSpecial::WR_PLAT_DOWN_WAIT_UP_STAY => {
            ev_do_plat(g, line, PlatAction::DownWaitUpStay, 0);
        }
        LineSpecial::WR_PLAT_STOP => {
            ev_stop_plat(g, line);
        }
        LineSpecial::WR_DOOR_NORMAL => {
            ev_do_door(g, line, DoorKind::Normal);
        }
        LineSpecial::WR_FLOOR_RAISE => {
            ev_do_floor(g, line, FloorKind::RaiseFloor);
        }
        LineSpecial::WR_FLOOR_RAISE_24 => {
            ev_do_floor(g, line, FloorKind::RaiseFloor24);
        }
        LineSpecial::WR_FLOOR_RAISE_24_AND_CHANGE => {
            ev_do_floor(g, line, FloorKind::RaiseFloor24andChange);
        }
        LineSpecial::WR_FLOOR_RAISE_CRUSH => {
            ev_do_floor(g, line, FloorKind::RaiseFloorCrush);
        }
        LineSpecial::WR_PLAT_RAISE_TO_NEAREST_AND_CHANGE => {
            ev_do_plat(g, line, PlatAction::RaiseToNearestAndChange, 0);
        }
        LineSpecial::WR_FLOOR_RAISE_TO_TEXTURE => {
            ev_do_floor(g, line, FloorKind::RaiseToTexture);
        }
        LineSpecial::WR_TELEPORT => {
            ev_teleport(g, line, side, thing);
        }
        LineSpecial::WR_FLOOR_TURBO_LOWER => {
            ev_do_floor(g, line, FloorKind::TurboLower);
        }
        LineSpecial::WR_DOOR_BLAZE_RAISE => {
            ev_do_door(g, line, DoorKind::BlazeRaise);
        }
        LineSpecial::WR_DOOR_BLAZE_OPEN => {
            ev_do_door(g, line, DoorKind::BlazeOpen);
        }
        LineSpecial::WR_DOOR_BLAZE_CLOSE => {
            ev_do_door(g, line, DoorKind::BlazeClose);
        }
        LineSpecial::WR_PLAT_BLAZE_DWUS => {
            ev_do_plat(g, line, PlatAction::BlazeDwus, 0);
        }
        LineSpecial::WR_MONSTER_TELEPORT => {
            if g.world.thinkers.mobj(thing).player.is_none() {
                ev_teleport(g, line, side, thing);
            }
        }
        LineSpecial::WR_FLOOR_RAISE_TO_NEAREST => {
            ev_do_floor(g, line, FloorKind::RaiseFloorToNearest);
        }
        LineSpecial::WR_FLOOR_RAISE_TURBO => {
            ev_do_floor(g, line, FloorKind::RaiseFloorTurbo);
        }
        _ => {}
    };
}
pub fn shoot_special_line(g: &mut Sim, thing: MobjRef, line: LineRef) {
    if g.world.thinkers.mobj(thing).player.is_none() {
        let mut ok: i32 = 0;
        if line.get(&g.world.level).special == LineSpecial::GR_DOOR_OPEN {
            ok = 1;
        }
        if ok == 0 {
            return;
        }
    }
    match line.get(&g.world.level).special {
        LineSpecial::G1_FLOOR_RAISE => {
            ev_do_floor(g, line, FloorKind::RaiseFloor);
            change_switch_texture(g, line, 0);
        }
        LineSpecial::GR_DOOR_OPEN => {
            ev_do_door(g, line, DoorKind::Open);
            change_switch_texture(g, line, 1);
        }
        LineSpecial::G1_PLAT_RAISE_TO_NEAREST_AND_CHANGE => {
            ev_do_plat(g, line, PlatAction::RaiseToNearestAndChange, 0);
            change_switch_texture(g, line, 0);
        }
        _ => {}
    };
}
pub fn player_in_special_sector(g: &mut Sim, player: PlayerRef) {
    let sector: SectorRef = g
        .world
        .thinkers
        .mobj(player.get(&g.world.roster).mo)
        .subsector
        .get(&g.world.level)
        .sector;
    if g.world.thinkers.mobj(player.get(&g.world.roster).mo).z
        != sector.get(&g.world.level).floorheight
    {
        return;
    }
    match sector.get(&g.world.level).special {
        SectorSpecial::DAMAGE_10 => {
            if player.get(&g.world.roster).powers[PowerType::Ironfeet] == 0
                && g.world.thinkers.leveltime & 0x1f_i32 == 0
            {
                damage_mobj(
                    g,
                    player.get(&g.world.roster).mo,
                    MobjRef::NONE,
                    MobjRef::NONE,
                    10,
                );
            }
        }
        SectorSpecial::DAMAGE_5 => {
            if player.get(&g.world.roster).powers[PowerType::Ironfeet] == 0
                && g.world.thinkers.leveltime & 0x1f_i32 == 0
            {
                damage_mobj(
                    g,
                    player.get(&g.world.roster).mo,
                    MobjRef::NONE,
                    MobjRef::NONE,
                    5,
                );
            }
        }
        SectorSpecial::DAMAGE_20 | SectorSpecial::STROBE_FAST_DAMAGE_20 => {
            if (player.get(&g.world.roster).powers[PowerType::Ironfeet] == 0 || p_random(g) < 5)
                && g.world.thinkers.leveltime & 0x1f_i32 == 0
            {
                damage_mobj(
                    g,
                    player.get(&g.world.roster).mo,
                    MobjRef::NONE,
                    MobjRef::NONE,
                    20,
                );
            }
        }
        SectorSpecial::SECRET => {
            player.get_mut(&mut g.world.roster).secretcount += 1;
            sector.get_mut(&mut g.world.level).special = SectorSpecial::NONE;
        }
        SectorSpecial::DAMAGE_20_AND_EXIT => {
            player
                .get_mut(&mut g.world.roster)
                .cheats
                .remove(CheatFlags::GODMODE);
            if g.world.thinkers.leveltime & 0x1f_i32 == 0 {
                damage_mobj(
                    g,
                    player.get(&g.world.roster).mo,
                    MobjRef::NONE,
                    MobjRef::NONE,
                    20,
                );
            }
            if player.get(&g.world.roster).health <= 10 {
                exit_level(g);
            }
        }
        _ => {
            panic!(
                "P_PlayerInSpecialSector: unknown special {:?}",
                sector.get(&g.world.level).special
            );
        }
    };
}
pub fn update_specials(g: &mut Sim) {
    if g.world.specials.level_timer {
        g.world.specials.level_time_count -= 1;
        if g.world.specials.level_time_count == 0 {
            exit_level(g);
        }
    }
    for k in 0..g.world.specials.anims.len() {
        let anim = g.world.specials.anims[k];
        for i in anim.basepic..anim.basepic + anim.numpics {
            let frame = (g.world.thinkers.leveltime / anim.speed) as usize;
            let pic = anim.basepic + (frame + i) % anim.numpics;
            if anim.istexture {
                g.assets.texturetranslation[i] = pic;
            } else {
                g.assets.flattranslation[i] = pic;
            }
        }
    }
    for i in 0..g.world.specials.numlinespecials as i32 {
        let line: LineRef = g.world.specials.linespeciallist[i as usize];
        if line.get(&g.world.level).special == LineSpecial::SCROLL_LEFT {
            {
                let side = line.get(&g.world.level).side(0);
                g.world.level.sides[side].textureoffset += FRACUNIT;
            }
        }
    }
    for i in 0..MAXBUTTONS {
        if g.world.switches.buttonlist[i].btimer != 0 {
            g.world.switches.buttonlist[i].btimer -= 1;
            if g.world.switches.buttonlist[i].btimer == 0 {
                match g.world.switches.buttonlist[i].where_0 {
                    crate::types::Bwhere::Upper => {
                        let side = g.world.switches.buttonlist[i]
                            .line
                            .get(&g.world.level)
                            .side(0);
                        g.world.level.sides[side].toptexture =
                            g.world.switches.buttonlist[i].btexture;
                    }
                    crate::types::Bwhere::Middle => {
                        let side = g.world.switches.buttonlist[i]
                            .line
                            .get(&g.world.level)
                            .side(0);
                        g.world.level.sides[side].midtexture =
                            g.world.switches.buttonlist[i].btexture;
                    }
                    crate::types::Bwhere::Lower => {
                        let side = g.world.switches.buttonlist[i]
                            .line
                            .get(&g.world.level)
                            .side(0);
                        g.world.level.sides[side].bottomtexture =
                            g.world.switches.buttonlist[i].btexture;
                    }
                }
                s_start_sound(g, g.world.switches.buttonlist[i].soundorg, SFX_SWTCHN);
                g.world.switches.buttonlist[i] = Button {
                    line: LineRef::NONE,
                    where_0: crate::types::Bwhere::Upper,
                    btexture: 0,
                    btimer: 0,
                    soundorg: SoundOrigin::None,
                };
            }
        }
    }
}
#[allow(deprecated)]
fn donut_overrun(g: &mut Sim) -> (Fixed, usize) {
    if g.world.specials.first != 0 {
        g.world.specials.first = 0;
        g.world.specials.tmp_s3_floorheight = DONUT_FLOORHEIGHT_DEFAULT;
        g.world.specials.tmp_s3_floorpic = DONUT_FLOORPIC_DEFAULT;
    }
    (
        Fixed(g.world.specials.tmp_s3_floorheight),
        g.world.specials.tmp_s3_floorpic,
    )
}
pub fn ev_do_donut(g: &mut Sim, line: LineRef) -> bool {
    let mut secnum: Option<SectorRef> = None;
    let mut rtn = false;
    loop {
        secnum = find_sector_from_line_tag(g, line, secnum);
        let Some(found) = secnum else {
            break;
        };
        let s1: SectorRef = found;
        if !s1.get(&g.world.level).specialdata.is_none() {
            continue;
        }
        rtn = true;
        let s2: SectorRef = get_next_sector(g, s1.line(&g.world.level, 0), s1);
        if s2.is_none() {
            host_eprintln!(g, "EV_DoDonut: linedef had no second sidedef! Unexpected behavior may occur in Vanilla Doom. ");
            break;
        } else {
            let mut i: usize = 0;
            while i < s2.get(&g.world.level).linecount {
                let s3: SectorRef = s2.line(&g.world.level, i).get(&g.world.level).backsector;
                if s3 == s1 {
                    i += 1;
                } else {
                    let s3_floorpic: usize;
                    let s3_floorheight: Fixed;
                    if s3.is_none() {
                        host_eprintln!(g, "EV_DoDonut: WARNING: emulating buffer overrun due to NULL back sector. Unexpected behavior may occur in Vanilla Doom.");
                        (s3_floorheight, s3_floorpic) = donut_overrun(g);
                    } else {
                        s3_floorheight = s3.get(&g.world.level).floorheight;
                        s3_floorpic = s3.get(&g.world.level).floorpic;
                    }
                    let mut floor: SpecialRef = add_special::<FloorMover>(g);
                    s2.get_mut(&mut g.world.level).specialdata = floor;
                    g.world.thinkers.floor_mut(floor).type_0 = FloorKind::DonutRaise;
                    g.world.thinkers.floor_mut(floor).crush = false;
                    g.world.thinkers.floor_mut(floor).direction = Direction::Up;
                    g.world.thinkers.floor_mut(floor).sector = s2;
                    g.world.thinkers.floor_mut(floor).speed = Fixed(FLOORSPEED / 2);
                    g.world.thinkers.floor_mut(floor).texture = s3_floorpic;
                    g.world.thinkers.floor_mut(floor).newspecial = SectorSpecial::NONE;
                    g.world.thinkers.floor_mut(floor).floordestheight = s3_floorheight;
                    floor = add_special::<FloorMover>(g);
                    s1.get_mut(&mut g.world.level).specialdata = floor;
                    g.world.thinkers.floor_mut(floor).type_0 = FloorKind::LowerFloor;
                    g.world.thinkers.floor_mut(floor).crush = false;
                    g.world.thinkers.floor_mut(floor).direction = Direction::Down;
                    g.world.thinkers.floor_mut(floor).sector = s1;
                    g.world.thinkers.floor_mut(floor).speed = Fixed(FLOORSPEED / 2);
                    g.world.thinkers.floor_mut(floor).floordestheight = s3_floorheight;
                    break;
                }
            }
        }
    }
    rtn
}
pub fn spawn_specials(g: &mut Sim) {
    if g.rules.timelimit > 0 && g.rules.deathmatch != 0 {
        g.world.specials.level_timer = true;
        g.world.specials.level_time_count = g.rules.timelimit * 60 * TICRATE;
    } else {
        g.world.specials.level_timer = false;
    }
    let mut sector: SectorRef = SectorRef(0);
    let mut i: usize = 0;
    while i < g.world.level.numsectors {
        if sector.get(&g.world.level).special != SectorSpecial::NONE {
            match sector.get(&g.world.level).special {
                SectorSpecial::LIGHT_BLINK_RANDOM => {
                    spawn_light_flash(g, sector);
                }
                SectorSpecial::STROBE_FAST => {
                    spawn_strobe_flash(g, sector, FASTDARK, 0);
                }
                SectorSpecial::STROBE_SLOW => {
                    spawn_strobe_flash(g, sector, SLOWDARK, 0);
                }
                SectorSpecial::STROBE_FAST_DAMAGE_20 => {
                    spawn_strobe_flash(g, sector, FASTDARK, 0);
                    sector.get_mut(&mut g.world.level).special =
                        SectorSpecial::STROBE_FAST_DAMAGE_20;
                }
                SectorSpecial::GLOW => {
                    spawn_glowing_light(g, sector);
                }
                SectorSpecial::SECRET => {
                    g.world.roster.totalsecret += 1;
                }
                SectorSpecial::DOOR_CLOSE_IN_30S => {
                    spawn_door_close_in30(g, sector);
                }
                SectorSpecial::STROBE_SLOW_SYNC => {
                    spawn_strobe_flash(g, sector, SLOWDARK, 1);
                }
                SectorSpecial::STROBE_FAST_SYNC => {
                    spawn_strobe_flash(g, sector, FASTDARK, 1);
                }
                SectorSpecial::DOOR_RAISE_IN_5MIN => {
                    spawn_door_raise_in5_mins(g, sector);
                }
                SectorSpecial::FIRE_FLICKER => {
                    spawn_fire_flicker(g, sector);
                }
                _ => {}
            }
        }
        i += 1;
        sector = SectorRef(sector.0 + 1);
    }
    g.world.specials.numlinespecials = 0_i16;
    for i in 0..g.world.level.numlines {
        if g.world.level.lines[i].special == LineSpecial::SCROLL_LEFT {
            if g.world.specials.numlinespecials as i32 >= MAXLINEANIMS {
                panic!("Too many scrolling wall linedefs! (Vanilla limit is 64)");
            }
            g.world.specials.linespeciallist[g.world.specials.numlinespecials as usize] =
                LineRef(i);
            g.world.specials.numlinespecials += 1;
        }
    }
    g.world.ceilings.activeceilings.fill(SpecialRef::NONE);
    g.world.plats.activeplats.fill(SpecialRef::NONE);
    g.world.switches.buttonlist.fill(Button {
        line: LineRef::NONE,
        where_0: crate::types::Bwhere::Upper,
        btexture: 0,
        btimer: 0,
        soundorg: SoundOrigin::None,
    });
}

pub struct Specials {
    #[deprecated(note = "C compatibility: emulates the donut overrun of vanilla")]
    pub tmp_s3_floorpic: usize,
    #[deprecated(note = "C compatibility: emulates the donut overrun of vanilla")]
    pub tmp_s3_floorheight: i32,
    pub first: i32,

    pub anims: Vec<Anim>,
    pub level_timer: bool,
    pub level_time_count: i32,
    pub numlinespecials: i16,
    pub linespeciallist: [LineRef; 64],
}
impl Specials {
    #[allow(deprecated)]
    pub const fn new() -> Self {
        Self {
            tmp_s3_floorpic: 0,
            tmp_s3_floorheight: 0,
            first: 1,

            anims: Vec::new(),
            level_timer: false,
            level_time_count: 0,
            numlinespecials: 0,
            linespeciallist: [LineRef::NONE; 64],
        }
    }
}

pub static ANIMDEFS: [Animdef; 23] = {
    [
        Animdef {
            istexture: Some(false),
            endname: *b"NUKAGE3\0\0",
            startname: *b"NUKAGE1\0\0",
            speed: 8,
        },
        Animdef {
            istexture: Some(false),
            endname: *b"FWATER4\0\0",
            startname: *b"FWATER1\0\0",
            speed: 8,
        },
        Animdef {
            istexture: Some(false),
            endname: *b"SWATER4\0\0",
            startname: *b"SWATER1\0\0",
            speed: 8,
        },
        Animdef {
            istexture: Some(false),
            endname: *b"LAVA4\0\0\0\0",
            startname: *b"LAVA1\0\0\0\0",
            speed: 8,
        },
        Animdef {
            istexture: Some(false),
            endname: *b"BLOOD3\0\0\0",
            startname: *b"BLOOD1\0\0\0",
            speed: 8,
        },
        Animdef {
            istexture: Some(false),
            endname: *b"RROCK08\0\0",
            startname: *b"RROCK05\0\0",
            speed: 8,
        },
        Animdef {
            istexture: Some(false),
            endname: *b"SLIME04\0\0",
            startname: *b"SLIME01\0\0",
            speed: 8,
        },
        Animdef {
            istexture: Some(false),
            endname: *b"SLIME08\0\0",
            startname: *b"SLIME05\0\0",
            speed: 8,
        },
        Animdef {
            istexture: Some(false),
            endname: *b"SLIME12\0\0",
            startname: *b"SLIME09\0\0",
            speed: 8,
        },
        Animdef {
            istexture: Some(true),
            endname: *b"BLODGR4\0\0",
            startname: *b"BLODGR1\0\0",
            speed: 8,
        },
        Animdef {
            istexture: Some(true),
            endname: *b"SLADRIP3\0",
            startname: *b"SLADRIP1\0",
            speed: 8,
        },
        Animdef {
            istexture: Some(true),
            endname: *b"BLODRIP4\0",
            startname: *b"BLODRIP1\0",
            speed: 8,
        },
        Animdef {
            istexture: Some(true),
            endname: *b"FIREWALL\0",
            startname: *b"FIREWALA\0",
            speed: 8,
        },
        Animdef {
            istexture: Some(true),
            endname: *b"GSTFONT3\0",
            startname: *b"GSTFONT1\0",
            speed: 8,
        },
        Animdef {
            istexture: Some(true),
            endname: *b"FIRELAVA\0",
            startname: *b"FIRELAV3\0",
            speed: 8,
        },
        Animdef {
            istexture: Some(true),
            endname: *b"FIREMAG3\0",
            startname: *b"FIREMAG1\0",
            speed: 8,
        },
        Animdef {
            istexture: Some(true),
            endname: *b"FIREBLU2\0",
            startname: *b"FIREBLU1\0",
            speed: 8,
        },
        Animdef {
            istexture: Some(true),
            endname: *b"ROCKRED3\0",
            startname: *b"ROCKRED1\0",
            speed: 8,
        },
        Animdef {
            istexture: Some(true),
            endname: *b"BFALL4\0\0\0",
            startname: *b"BFALL1\0\0\0",
            speed: 8,
        },
        Animdef {
            istexture: Some(true),
            endname: *b"SFALL4\0\0\0",
            startname: *b"SFALL1\0\0\0",
            speed: 8,
        },
        Animdef {
            istexture: Some(true),
            endname: *b"WFALL4\0\0\0",
            startname: *b"WFALL1\0\0\0",
            speed: 8,
        },
        Animdef {
            istexture: Some(true),
            endname: *b"DBRAIN4\0\0",
            startname: *b"DBRAIN1\0\0",
            speed: 8,
        },
        Animdef {
            istexture: None,
            endname: *b"\0\0\0\0\0\0\0\0\0",
            startname: *b"\0\0\0\0\0\0\0\0\0",
            speed: 0,
        },
    ]
};

#[derive(Copy, Clone)]
pub struct Animdef {
    pub istexture: Option<bool>,
    pub endname: [u8; 9],
    pub startname: [u8; 9],
    pub speed: i32,
}
pub const FASTDARK: i32 = 15;
pub const MAXLINEANIMS: i32 = 64;
pub const MAX_ADJOINING_SECTORS: i32 = 20;
pub const DONUT_FLOORHEIGHT_DEFAULT: i32 = 0;
pub const DONUT_FLOORPIC_DEFAULT: usize = 0x16;
