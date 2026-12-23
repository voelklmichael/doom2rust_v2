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
use crate::types::LineRef;
use crate::types::MobjKind;
use crate::types::MobjRef;
use crate::types::PlayerRef;
use crate::types::SectorRef;
use crate::types::SideRef;
use crate::types::SpecialRef;
use crate::types::{
    Button, CeilingKind, DoorKind, Fixed, FloorKind, FloorMover, PlatAction, PowerType, Stair,
    CF_GODMODE, FLOORSPEED, FRACUNIT, INT_MAX, MAXBUTTONS, MAXCEILINGS, MAXPLATS, ML_TWOSIDED,
    SFX_SWTCHN, SLOWDARK, TICRATE,
};
use crate::w_wad::check_num_for_name;
#[derive(Copy, Clone)]
pub struct Anim {
    pub istexture: bool,
    pub basepic: i32,
    pub numpics: i32,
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
            if check_texture_num_for_name(g, &startname) == -1 {
                i += 1;
                continue;
            }
            picnum = texture_num_for_name(g, &endname);
            basepic = texture_num_for_name(g, &startname);
        } else {
            if check_num_for_name(g.w_wad, &startname) == -1 {
                i += 1;
                continue;
            }
            picnum = flat_num_for_name(g, &endname);
            basepic = flat_num_for_name(g, &startname);
        }
        let numpics = picnum - basepic + 1;
        if numpics < 2 {
            panic!(
                "P_InitPicAnims: bad cycle from {} to {}",
                startname, endname
            );
        }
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
pub fn two_sided(g: &mut Sim, sector: SectorRef, line: usize) -> i32 {
    let line = sector.line(&g.world.level, line);
    line.get(&g.world.level).flags & ML_TWOSIDED
}
pub fn get_next_sector(g: &mut Sim, line: LineRef, sec: SectorRef) -> SectorRef {
    if line.get(&g.world.level).flags & ML_TWOSIDED == 0 {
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
            39 | 97 | 125 | 126 | 4 | 10 | 88 => {
                ok = 1;
            }
            _ => {}
        }
        if ok == 0 {
            return;
        }
    }
    match line.get(&g.world.level).special {
        2 => {
            ev_do_door(g, line, DoorKind::Open);
            line.get_mut(&mut g.world.level).special = 0;
        }
        3 => {
            ev_do_door(g, line, DoorKind::Close);
            line.get_mut(&mut g.world.level).special = 0;
        }
        4 => {
            ev_do_door(g, line, DoorKind::Normal);
            line.get_mut(&mut g.world.level).special = 0;
        }
        5 => {
            ev_do_floor(g, line, FloorKind::RaiseFloor);
            line.get_mut(&mut g.world.level).special = 0;
        }
        6 => {
            ev_do_ceiling(g, line, CeilingKind::FastCrushAndRaise);
            line.get_mut(&mut g.world.level).special = 0;
        }
        8 => {
            ev_build_stairs(g, line, Stair::Build8);
            line.get_mut(&mut g.world.level).special = 0;
        }
        10 => {
            ev_do_plat(g, line, PlatAction::DownWaitUpStay, 0);
            line.get_mut(&mut g.world.level).special = 0;
        }
        12 => {
            ev_light_turn_on(g, line, 0);
            line.get_mut(&mut g.world.level).special = 0;
        }
        13 => {
            ev_light_turn_on(g, line, 255);
            line.get_mut(&mut g.world.level).special = 0;
        }
        16 => {
            ev_do_door(g, line, DoorKind::Close30thenOpen);
            line.get_mut(&mut g.world.level).special = 0;
        }
        17 => {
            ev_start_light_strobing(g, line);
            line.get_mut(&mut g.world.level).special = 0;
        }
        19 => {
            ev_do_floor(g, line, FloorKind::LowerFloor);
            line.get_mut(&mut g.world.level).special = 0;
        }
        22 => {
            ev_do_plat(g, line, PlatAction::RaiseToNearestAndChange, 0);
            line.get_mut(&mut g.world.level).special = 0;
        }
        25 => {
            ev_do_ceiling(g, line, CeilingKind::CrushAndRaise);
            line.get_mut(&mut g.world.level).special = 0;
        }
        30 => {
            ev_do_floor(g, line, FloorKind::RaiseToTexture);
            line.get_mut(&mut g.world.level).special = 0;
        }
        35 => {
            ev_light_turn_on(g, line, 35);
            line.get_mut(&mut g.world.level).special = 0;
        }
        36 => {
            ev_do_floor(g, line, FloorKind::TurboLower);
            line.get_mut(&mut g.world.level).special = 0;
        }
        37 => {
            ev_do_floor(g, line, FloorKind::LowerAndChange);
            line.get_mut(&mut g.world.level).special = 0;
        }
        38 => {
            ev_do_floor(g, line, FloorKind::LowerFloorToLowest);
            line.get_mut(&mut g.world.level).special = 0;
        }
        39 => {
            ev_teleport(g, line, side, thing);
            line.get_mut(&mut g.world.level).special = 0;
        }
        40 => {
            ev_do_ceiling(g, line, CeilingKind::RaiseToHighest);
            ev_do_floor(g, line, FloorKind::LowerFloorToLowest);
            line.get_mut(&mut g.world.level).special = 0;
        }
        44 => {
            ev_do_ceiling(g, line, CeilingKind::LowerAndCrush);
            line.get_mut(&mut g.world.level).special = 0;
        }
        52 => {
            exit_level(g);
        }
        53 => {
            ev_do_plat(g, line, PlatAction::PerpetualRaise, 0);
            line.get_mut(&mut g.world.level).special = 0;
        }
        54 => {
            ev_stop_plat(g, line);
            line.get_mut(&mut g.world.level).special = 0;
        }
        56 => {
            ev_do_floor(g, line, FloorKind::RaiseFloorCrush);
            line.get_mut(&mut g.world.level).special = 0;
        }
        57 => {
            ev_ceiling_crush_stop(g, line);
            line.get_mut(&mut g.world.level).special = 0;
        }
        58 => {
            ev_do_floor(g, line, FloorKind::RaiseFloor24);
            line.get_mut(&mut g.world.level).special = 0;
        }
        59 => {
            ev_do_floor(g, line, FloorKind::RaiseFloor24andChange);
            line.get_mut(&mut g.world.level).special = 0;
        }
        104 => {
            ev_turn_tag_lights_off(g, line);
            line.get_mut(&mut g.world.level).special = 0;
        }
        108 => {
            ev_do_door(g, line, DoorKind::BlazeRaise);
            line.get_mut(&mut g.world.level).special = 0;
        }
        109 => {
            ev_do_door(g, line, DoorKind::BlazeOpen);
            line.get_mut(&mut g.world.level).special = 0;
        }
        100 => {
            ev_build_stairs(g, line, Stair::Turbo16);
            line.get_mut(&mut g.world.level).special = 0;
        }
        110 => {
            ev_do_door(g, line, DoorKind::BlazeClose);
            line.get_mut(&mut g.world.level).special = 0;
        }
        119 => {
            ev_do_floor(g, line, FloorKind::RaiseFloorToNearest);
            line.get_mut(&mut g.world.level).special = 0;
        }
        121 => {
            ev_do_plat(g, line, PlatAction::BlazeDwus, 0);
            line.get_mut(&mut g.world.level).special = 0;
        }
        124 => {
            secret_exit_level(g);
        }
        125 => {
            if g.world.thinkers.mobj(thing).player.is_none() {
                ev_teleport(g, line, side, thing);
                line.get_mut(&mut g.world.level).special = 0;
            }
        }
        130 => {
            ev_do_floor(g, line, FloorKind::RaiseFloorTurbo);
            line.get_mut(&mut g.world.level).special = 0;
        }
        141 => {
            ev_do_ceiling(g, line, CeilingKind::SilentCrushAndRaise);
            line.get_mut(&mut g.world.level).special = 0;
        }
        72 => {
            ev_do_ceiling(g, line, CeilingKind::LowerAndCrush);
        }
        73 => {
            ev_do_ceiling(g, line, CeilingKind::CrushAndRaise);
        }
        74 => {
            ev_ceiling_crush_stop(g, line);
        }
        75 => {
            ev_do_door(g, line, DoorKind::Close);
        }
        76 => {
            ev_do_door(g, line, DoorKind::Close30thenOpen);
        }
        77 => {
            ev_do_ceiling(g, line, CeilingKind::FastCrushAndRaise);
        }
        79 => {
            ev_light_turn_on(g, line, 35);
        }
        80 => {
            ev_light_turn_on(g, line, 0);
        }
        81 => {
            ev_light_turn_on(g, line, 255);
        }
        82 => {
            ev_do_floor(g, line, FloorKind::LowerFloorToLowest);
        }
        83 => {
            ev_do_floor(g, line, FloorKind::LowerFloor);
        }
        84 => {
            ev_do_floor(g, line, FloorKind::LowerAndChange);
        }
        86 => {
            ev_do_door(g, line, DoorKind::Open);
        }
        87 => {
            ev_do_plat(g, line, PlatAction::PerpetualRaise, 0);
        }
        88 => {
            ev_do_plat(g, line, PlatAction::DownWaitUpStay, 0);
        }
        89 => {
            ev_stop_plat(g, line);
        }
        90 => {
            ev_do_door(g, line, DoorKind::Normal);
        }
        91 => {
            ev_do_floor(g, line, FloorKind::RaiseFloor);
        }
        92 => {
            ev_do_floor(g, line, FloorKind::RaiseFloor24);
        }
        93 => {
            ev_do_floor(g, line, FloorKind::RaiseFloor24andChange);
        }
        94 => {
            ev_do_floor(g, line, FloorKind::RaiseFloorCrush);
        }
        95 => {
            ev_do_plat(g, line, PlatAction::RaiseToNearestAndChange, 0);
        }
        96 => {
            ev_do_floor(g, line, FloorKind::RaiseToTexture);
        }
        97 => {
            ev_teleport(g, line, side, thing);
        }
        98 => {
            ev_do_floor(g, line, FloorKind::TurboLower);
        }
        105 => {
            ev_do_door(g, line, DoorKind::BlazeRaise);
        }
        106 => {
            ev_do_door(g, line, DoorKind::BlazeOpen);
        }
        107 => {
            ev_do_door(g, line, DoorKind::BlazeClose);
        }
        120 => {
            ev_do_plat(g, line, PlatAction::BlazeDwus, 0);
        }
        126 => {
            if g.world.thinkers.mobj(thing).player.is_none() {
                ev_teleport(g, line, side, thing);
            }
        }
        128 => {
            ev_do_floor(g, line, FloorKind::RaiseFloorToNearest);
        }
        129 => {
            ev_do_floor(g, line, FloorKind::RaiseFloorTurbo);
        }
        _ => {}
    };
}
pub fn shoot_special_line(g: &mut Sim, thing: MobjRef, line: LineRef) {
    if g.world.thinkers.mobj(thing).player.is_none() {
        let mut ok: i32 = 0;
        if line.get(&g.world.level).special == 46 {
            ok = 1;
        }
        if ok == 0 {
            return;
        }
    }
    match line.get(&g.world.level).special {
        24 => {
            ev_do_floor(g, line, FloorKind::RaiseFloor);
            change_switch_texture(g, line, 0);
        }
        46 => {
            ev_do_door(g, line, DoorKind::Open);
            change_switch_texture(g, line, 1);
        }
        47 => {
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
        5 => {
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
        7 => {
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
        16 | 4 => {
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
        9 => {
            player.get_mut(&mut g.world.roster).secretcount += 1;
            sector.get_mut(&mut g.world.level).special = 0;
        }
        11 => {
            player.get_mut(&mut g.world.roster).cheats &= !(CF_GODMODE);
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
                "P_PlayerInSpecialSector: unknown special {}",
                sector.get(&g.world.level).special
            );
        }
    };
}
pub fn update_specials(g: &mut Sim) {
    let mut i: i32;
    if g.world.specials.level_timer {
        g.world.specials.level_time_count -= 1;
        if g.world.specials.level_time_count == 0 {
            exit_level(g);
        }
    }
    for k in 0..g.world.specials.anims.len() {
        let anim = g.world.specials.anims[k];
        i = anim.basepic;
        while i < anim.basepic + anim.numpics {
            let pic: i32 =
                anim.basepic + (g.world.thinkers.leveltime / anim.speed + i) % anim.numpics;
            if anim.istexture {
                g.assets.texturetranslation[i as usize] = pic;
            } else {
                g.assets.flattranslation[i as usize] = pic;
            }
            i += 1;
        }
    }
    for i in 0..g.world.specials.numlinespecials as i32 {
        let line: LineRef = g.world.specials.linespeciallist[i as usize];
        if line.get(&g.world.level).special == 48 {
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
                            g.world.switches.buttonlist[i].btexture as i16;
                    }
                    crate::types::Bwhere::Middle => {
                        let side = g.world.switches.buttonlist[i]
                            .line
                            .get(&g.world.level)
                            .side(0);
                        g.world.level.sides[side].midtexture =
                            g.world.switches.buttonlist[i].btexture as i16;
                    }
                    crate::types::Bwhere::Lower => {
                        let side = g.world.switches.buttonlist[i]
                            .line
                            .get(&g.world.level)
                            .side(0);
                        g.world.level.sides[side].bottomtexture =
                            g.world.switches.buttonlist[i].btexture as i16;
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
fn donut_overrun(g: &mut Sim) -> (Fixed, i32) {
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
pub fn ev_do_donut(g: &mut Sim, line: LineRef) -> i32 {
    let mut secnum: Option<SectorRef> = None;
    let mut rtn: i32 = 0;
    loop {
        secnum = find_sector_from_line_tag(g, line, secnum);
        let Some(found) = secnum else {
            break;
        };
        let s1: SectorRef = found;
        if !s1.get(&g.world.level).specialdata.is_none() {
            continue;
        }
        rtn = 1;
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
                    let s3_floorpic: i32;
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
                    g.world.thinkers.floor_mut(floor).direction = 1;
                    g.world.thinkers.floor_mut(floor).sector = s2;
                    g.world.thinkers.floor_mut(floor).speed = Fixed(FLOORSPEED / 2);
                    g.world.thinkers.floor_mut(floor).texture = s3_floorpic;
                    g.world.thinkers.floor_mut(floor).newspecial = 0;
                    g.world.thinkers.floor_mut(floor).floordestheight = s3_floorheight;
                    floor = add_special::<FloorMover>(g);
                    s1.get_mut(&mut g.world.level).specialdata = floor;
                    g.world.thinkers.floor_mut(floor).type_0 = FloorKind::LowerFloor;
                    g.world.thinkers.floor_mut(floor).crush = false;
                    g.world.thinkers.floor_mut(floor).direction = -1;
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
        if sector.get(&g.world.level).special != 0 {
            match sector.get(&g.world.level).special {
                1 => {
                    spawn_light_flash(g, sector);
                }
                2 => {
                    spawn_strobe_flash(g, sector, FASTDARK, 0);
                }
                3 => {
                    spawn_strobe_flash(g, sector, SLOWDARK, 0);
                }
                4 => {
                    spawn_strobe_flash(g, sector, FASTDARK, 0);
                    sector.get_mut(&mut g.world.level).special = 4;
                }
                8 => {
                    spawn_glowing_light(g, sector);
                }
                9 => {
                    g.world.roster.totalsecret += 1;
                }
                10 => {
                    spawn_door_close_in30(g, sector);
                }
                12 => {
                    spawn_strobe_flash(g, sector, SLOWDARK, 1);
                }
                13 => {
                    spawn_strobe_flash(g, sector, FASTDARK, 1);
                }
                14 => {
                    spawn_door_raise_in5_mins(g, sector);
                }
                17 => {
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
        if g.world.level.lines[i].special == 48 {
            if g.world.specials.numlinespecials as i32 >= MAXLINEANIMS {
                panic!("Too many scrolling wall linedefs! (Vanilla limit is 64)");
            }
            g.world.specials.linespeciallist[g.world.specials.numlinespecials as usize] =
                LineRef(i);
            g.world.specials.numlinespecials += 1;
        }
    }
    for i in 0..MAXCEILINGS {
        g.world.ceilings.activeceilings[i] = SpecialRef::NONE;
    }
    for i in 0..MAXPLATS {
        g.world.plats.activeplats[i] = SpecialRef::NONE;
    }
    for i in 0..MAXBUTTONS {
        g.world.switches.buttonlist[i] = Button {
            line: LineRef::NONE,
            where_0: crate::types::Bwhere::Upper,
            btexture: 0,
            btimer: 0,
            soundorg: SoundOrigin::None,
        };
    }
}

pub struct Specials {
    #[deprecated(note = "C compatibility: emulates the donut overrun of vanilla")]
    pub tmp_s3_floorpic: i32,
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
pub const DONUT_FLOORPIC_DEFAULT: i32 = 0x16_i32;
