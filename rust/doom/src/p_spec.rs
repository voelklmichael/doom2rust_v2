#![forbid(unsafe_code)]
//! Sector/line specials, animated textures, scrollers (C: p_spec.c).
use crate::src::g_game::{G_ExitLevel, G_SecretExitLevel};
use crate::src::game::GameState;
use crate::src::i_system::I_Error;
use crate::src::m_argv::M_CheckParmWithArgs;
use crate::src::m_misc::M_StrToInt;
use crate::src::m_random::P_Random;
use crate::src::p_ceilng::{EV_CeilingCrushStop, EV_DoCeiling};
use crate::src::p_doors::{EV_DoDoor, P_SpawnDoorCloseIn30, P_SpawnDoorRaiseIn5Mins};
use crate::src::p_floor::{EV_BuildStairs, EV_DoFloor};
use crate::src::p_inter::P_DamageMobj;
use crate::src::p_lights::{
    EV_LightTurnOn, EV_StartLightStrobing, EV_TurnTagLightsOff, P_SpawnFireFlicker,
    P_SpawnGlowingLight, P_SpawnLightFlash, P_SpawnStrobeFlash,
};
use crate::src::p_plats::{EV_DoPlat, EV_StopPlat};
use crate::src::p_switch::P_ChangeSwitchTexture;
use crate::src::p_telept::EV_Teleport;
use crate::src::p_tick::P_AddSpecial;
use crate::src::r_data::{R_CheckTextureNumForName, R_FlatNumForName, R_TextureNumForName};
use crate::src::s_sound::{S_StartSound, SoundOrigin};
use crate::src::w_wad::W_CheckNumForName;
use crate::types::LineRef;
use crate::types::MobjRef;
use crate::types::PlayerRef;
use crate::types::SectorRef;
use crate::types::SideRef;
use crate::types::SpecialRef;
use crate::types::{
    animdef_t, blazeDWUS, build8, button_t, crushAndRaise, donutRaise, downWaitUpStay, false_0,
    fastCrushAndRaise, fixed_t, floormove_t, lowerAndChange, lowerAndCrush, lowerFloor,
    lowerFloorToLowest, perpetualRaise, pw_ironfeet, raiseFloor, raiseFloor24,
    raiseFloor24AndChange, raiseFloorCrush, raiseFloorToNearest, raiseFloorTurbo, raiseToHighest,
    raiseToNearestAndChange, raiseToTexture, sfx_swtchn, silentCrushAndRaise, true_0, turbo16,
    turboLower, vld_blazeClose, vld_blazeOpen, vld_blazeRaise, vld_close, vld_close30ThenOpen,
    vld_normal, vld_open, CF_GODMODE, DONUT_FLOORHEIGHT_DEFAULT, DONUT_FLOORPIC_DEFAULT, FASTDARK,
    FLOORSPEED, FRACUNIT, INT_MAX, MAXBUTTONS, MAXCEILINGS, MAXLINEANIMS, MAXPLATS,
    MAX_ADJOINING_SECTORS, ML_TWOSIDED, PU_LEVSPEC, SLOWDARK, TICRATE,
};
#[derive(Copy, Clone)]
#[repr(C)]
pub struct anim_t {
    pub istexture: bool,
    pub picnum: i32,
    pub basepic: i32,
    pub numpics: i32,
    pub speed: i32,
}
/// NUL-terminated byte name -> String.
fn name_u8(n: &[u8]) -> String {
    let e = n.iter().position(|&c| c == 0).unwrap_or(n.len());
    String::from_utf8_lossy(&n[..e]).into_owned()
}
pub fn P_InitPicAnims(g: &mut GameState) {
    g.p_spec.anims.clear();
    let mut i = 0usize;
    while g.p_spec.animdefs[i].istexture != -1 {
        let d = g.p_spec.animdefs[i];
        let startname = name_u8(&d.startname);
        let endname = name_u8(&d.endname);
        let (picnum, basepic);
        if d.istexture != 0 {
            if R_CheckTextureNumForName(g, &startname) == -1 {
                i += 1;
                continue;
            }
            picnum = R_TextureNumForName(g, &endname);
            basepic = R_TextureNumForName(g, &startname);
        } else {
            if W_CheckNumForName(g, &startname) == -1 {
                i += 1;
                continue;
            }
            picnum = R_FlatNumForName(g, &endname);
            basepic = R_FlatNumForName(g, &startname);
        }
        let numpics = picnum - basepic + 1;
        if numpics < 2 {
            I_Error(
                g,
                &::std::format!(
                    "P_InitPicAnims: bad cycle from {} to {}",
                    startname,
                    endname
                ),
            );
        }
        g.p_spec.anims.push(anim_t {
            istexture: ((d.istexture) != 0),
            picnum,
            basepic,
            numpics,
            speed: d.speed,
        });
        i += 1;
    }
}
pub fn getSide(g: &mut GameState, currentSector: i32, line: i32, side: i32) -> SideRef {
    let l = g.p_setup.sector_lines[currentSector as usize][line as usize]
        .get(&g.p_setup)
        .sidenum[side as usize];
    SideRef(l as i64)
}
pub fn getSector(g: &mut GameState, currentSector: i32, line: i32, side: i32) -> SectorRef {
    let l = g.p_setup.sector_lines[currentSector as usize][line as usize]
        .get(&g.p_setup)
        .sidenum[side as usize];
    g.p_setup.sides[l as usize].sector
}
pub fn twoSided(g: &mut GameState, sector: i32, line: i32) -> i32 {
    g.p_setup.sector_lines[sector as usize][line as usize]
        .get(&g.p_setup)
        .flags as i32
        & ML_TWOSIDED
}
pub fn getNextSector(g: &mut GameState, line: LineRef, sec: SectorRef) -> SectorRef {
    if line.get(&g.p_setup).flags as i32 & ML_TWOSIDED == 0 {
        return SectorRef::NONE;
    }
    if line.get(&g.p_setup).frontsector == sec {
        return line.get(&g.p_setup).backsector;
    }
    line.get(&g.p_setup).frontsector
}
pub fn P_FindLowestFloorSurrounding(g: &mut GameState, sec: SectorRef) -> fixed_t {
    let mut i: i32 = 0;
    let mut check: LineRef = LineRef::NONE;
    let mut other: SectorRef = SectorRef::NONE;
    let mut floor: fixed_t = sec.get(&g.p_setup).floorheight;
    i = 0;
    while i < sec.get(&g.p_setup).linecount {
        check = sec.line(&g.p_setup, (i) as usize);
        other = getNextSector(g, check, sec);
        if !other.is_none() && other.get(&g.p_setup).floorheight < floor {
            floor = other.get(&g.p_setup).floorheight;
        }
        i += 1;
    }
    floor
}
pub fn P_FindHighestFloorSurrounding(g: &mut GameState, sec: SectorRef) -> fixed_t {
    let mut i: i32 = 0;
    let mut check: LineRef = LineRef::NONE;
    let mut other: SectorRef = SectorRef::NONE;
    let mut floor: fixed_t = -(500 as fixed_t) * FRACUNIT;
    i = 0;
    while i < sec.get(&g.p_setup).linecount {
        check = sec.line(&g.p_setup, (i) as usize);
        other = getNextSector(g, check, sec);
        if !other.is_none() && other.get(&g.p_setup).floorheight > floor {
            floor = other.get(&g.p_setup).floorheight;
        }
        i += 1;
    }
    floor
}
pub fn P_FindNextHighestFloor(g: &mut GameState, sec: SectorRef, currentheight: i32) -> fixed_t {
    let mut i: i32 = 0;
    let mut h: i32 = 0;
    let mut min: i32 = 0;
    let mut check: LineRef = LineRef::NONE;
    let mut other: SectorRef = SectorRef::NONE;
    let mut height: fixed_t = currentheight;
    let mut heightlist: [fixed_t; 22] = [0; 22];
    i = 0;
    h = 0;
    while i < sec.get(&g.p_setup).linecount {
        check = sec.line(&g.p_setup, (i) as usize);
        other = getNextSector(g, check, sec);
        if !other.is_none() && other.get(&g.p_setup).floorheight > height {
            if h == MAX_ADJOINING_SECTORS + 1 {
                height = other.get(&g.p_setup).floorheight;
            } else if h == MAX_ADJOINING_SECTORS + 2 {
                I_Error(
                    g,
                    "Sector with more than 22 adjoining sectors. Vanilla will crash here",
                );
            }
            let fresh1 = h;
            h += 1;
            heightlist[fresh1 as usize] = other.get(&g.p_setup).floorheight;
        }
        i += 1;
    }
    if h == 0 {
        return currentheight;
    }
    min = heightlist[0_usize];
    i = 1;
    while i < h {
        if heightlist[i as usize] < min {
            min = heightlist[i as usize];
        }
        i += 1;
    }
    min
}
pub fn P_FindLowestCeilingSurrounding(g: &mut GameState, sec: SectorRef) -> fixed_t {
    let mut i: i32 = 0;
    let mut check: LineRef = LineRef::NONE;
    let mut other: SectorRef = SectorRef::NONE;
    let mut height: fixed_t = INT_MAX;
    i = 0;
    while i < sec.get(&g.p_setup).linecount {
        check = sec.line(&g.p_setup, (i) as usize);
        other = getNextSector(g, check, sec);
        if !other.is_none() && other.get(&g.p_setup).ceilingheight < height {
            height = other.get(&g.p_setup).ceilingheight;
        }
        i += 1;
    }
    height
}
pub fn P_FindHighestCeilingSurrounding(g: &mut GameState, sec: SectorRef) -> fixed_t {
    let mut i: i32 = 0;
    let mut check: LineRef = LineRef::NONE;
    let mut other: SectorRef = SectorRef::NONE;
    let mut height: fixed_t = 0 as fixed_t;
    i = 0;
    while i < sec.get(&g.p_setup).linecount {
        check = sec.line(&g.p_setup, (i) as usize);
        other = getNextSector(g, check, sec);
        if !other.is_none() && other.get(&g.p_setup).ceilingheight > height {
            height = other.get(&g.p_setup).ceilingheight;
        }
        i += 1;
    }
    height
}
pub fn P_FindSectorFromLineTag(g: &mut GameState, line: LineRef, start: i32) -> i32 {
    let mut i: i32 = 0;
    i = start + 1;
    while i < g.p_setup.numsectors {
        if g.p_setup.sectors[(i) as usize].tag as i32 == line.get(&g.p_setup).tag as i32 {
            return i;
        }
        i += 1;
    }
    -1
}
pub fn P_FindMinSurroundingLight(g: &mut GameState, sector: SectorRef, max: i32) -> i32 {
    let mut i: i32 = 0;
    let mut min: i32 = 0;
    let mut line: LineRef = LineRef::NONE;
    let mut check: SectorRef = SectorRef::NONE;
    min = max;
    i = 0;
    while i < sector.get(&g.p_setup).linecount {
        line = sector.line(&g.p_setup, (i) as usize);
        check = getNextSector(g, line, sector);
        if !check.is_none() && (check.get(&g.p_setup).lightlevel as i32) < min {
            min = check.get(&g.p_setup).lightlevel as i32;
        }
        i += 1;
    }
    min
}
pub fn P_CrossSpecialLine(g: &mut GameState, linenum: i32, side: i32, thing: MobjRef) {
    let mut line: LineRef = LineRef::NONE;
    let mut ok: i32 = 0;
    line = LineRef(linenum as i64);
    if g.p_tick.mobj(thing).player.is_none() {
        match g.p_tick.mobj(thing).type_0 {
            33 | 34 | 35 | 31 | 32 | 16 => return,
            _ => {}
        }
        ok = 0;
        match line.get(&g.p_setup).special as i32 {
            39 | 97 | 125 | 126 | 4 | 10 | 88 => {
                ok = 1;
            }
            _ => {}
        }
        if ok == 0 {
            return;
        }
    }
    match line.get(&g.p_setup).special as i32 {
        2 => {
            EV_DoDoor(g, line, vld_open);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        3 => {
            EV_DoDoor(g, line, vld_close);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        4 => {
            EV_DoDoor(g, line, vld_normal);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        5 => {
            EV_DoFloor(g, line, raiseFloor);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        6 => {
            EV_DoCeiling(g, line, fastCrushAndRaise);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        8 => {
            EV_BuildStairs(g, line, build8);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        10 => {
            EV_DoPlat(g, line, downWaitUpStay, 0);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        12 => {
            EV_LightTurnOn(g, line, 0);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        13 => {
            EV_LightTurnOn(g, line, 255);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        16 => {
            EV_DoDoor(g, line, vld_close30ThenOpen);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        17 => {
            EV_StartLightStrobing(g, line);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        19 => {
            EV_DoFloor(g, line, lowerFloor);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        22 => {
            EV_DoPlat(g, line, raiseToNearestAndChange, 0);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        25 => {
            EV_DoCeiling(g, line, crushAndRaise);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        30 => {
            EV_DoFloor(g, line, raiseToTexture);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        35 => {
            EV_LightTurnOn(g, line, 35);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        36 => {
            EV_DoFloor(g, line, turboLower);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        37 => {
            EV_DoFloor(g, line, lowerAndChange);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        38 => {
            EV_DoFloor(g, line, lowerFloorToLowest);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        39 => {
            EV_Teleport(g, line, side, thing);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        40 => {
            EV_DoCeiling(g, line, raiseToHighest);
            EV_DoFloor(g, line, lowerFloorToLowest);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        44 => {
            EV_DoCeiling(g, line, lowerAndCrush);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        52 => {
            G_ExitLevel(g);
        }
        53 => {
            EV_DoPlat(g, line, perpetualRaise, 0);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        54 => {
            EV_StopPlat(g, line);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        56 => {
            EV_DoFloor(g, line, raiseFloorCrush);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        57 => {
            EV_CeilingCrushStop(g, line);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        58 => {
            EV_DoFloor(g, line, raiseFloor24);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        59 => {
            EV_DoFloor(g, line, raiseFloor24AndChange);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        104 => {
            EV_TurnTagLightsOff(g, line);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        108 => {
            EV_DoDoor(g, line, vld_blazeRaise);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        109 => {
            EV_DoDoor(g, line, vld_blazeOpen);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        100 => {
            EV_BuildStairs(g, line, turbo16);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        110 => {
            EV_DoDoor(g, line, vld_blazeClose);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        119 => {
            EV_DoFloor(g, line, raiseFloorToNearest);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        121 => {
            EV_DoPlat(g, line, blazeDWUS, 0);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        124 => {
            G_SecretExitLevel(g);
        }
        125 => {
            if g.p_tick.mobj(thing).player.is_none() {
                EV_Teleport(g, line, side, thing);
                line.get_mut(&mut g.p_setup).special = 0_i16;
            }
        }
        130 => {
            EV_DoFloor(g, line, raiseFloorTurbo);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        141 => {
            EV_DoCeiling(g, line, silentCrushAndRaise);
            line.get_mut(&mut g.p_setup).special = 0_i16;
        }
        72 => {
            EV_DoCeiling(g, line, lowerAndCrush);
        }
        73 => {
            EV_DoCeiling(g, line, crushAndRaise);
        }
        74 => {
            EV_CeilingCrushStop(g, line);
        }
        75 => {
            EV_DoDoor(g, line, vld_close);
        }
        76 => {
            EV_DoDoor(g, line, vld_close30ThenOpen);
        }
        77 => {
            EV_DoCeiling(g, line, fastCrushAndRaise);
        }
        79 => {
            EV_LightTurnOn(g, line, 35);
        }
        80 => {
            EV_LightTurnOn(g, line, 0);
        }
        81 => {
            EV_LightTurnOn(g, line, 255);
        }
        82 => {
            EV_DoFloor(g, line, lowerFloorToLowest);
        }
        83 => {
            EV_DoFloor(g, line, lowerFloor);
        }
        84 => {
            EV_DoFloor(g, line, lowerAndChange);
        }
        86 => {
            EV_DoDoor(g, line, vld_open);
        }
        87 => {
            EV_DoPlat(g, line, perpetualRaise, 0);
        }
        88 => {
            EV_DoPlat(g, line, downWaitUpStay, 0);
        }
        89 => {
            EV_StopPlat(g, line);
        }
        90 => {
            EV_DoDoor(g, line, vld_normal);
        }
        91 => {
            EV_DoFloor(g, line, raiseFloor);
        }
        92 => {
            EV_DoFloor(g, line, raiseFloor24);
        }
        93 => {
            EV_DoFloor(g, line, raiseFloor24AndChange);
        }
        94 => {
            EV_DoFloor(g, line, raiseFloorCrush);
        }
        95 => {
            EV_DoPlat(g, line, raiseToNearestAndChange, 0);
        }
        96 => {
            EV_DoFloor(g, line, raiseToTexture);
        }
        97 => {
            EV_Teleport(g, line, side, thing);
        }
        98 => {
            EV_DoFloor(g, line, turboLower);
        }
        105 => {
            EV_DoDoor(g, line, vld_blazeRaise);
        }
        106 => {
            EV_DoDoor(g, line, vld_blazeOpen);
        }
        107 => {
            EV_DoDoor(g, line, vld_blazeClose);
        }
        120 => {
            EV_DoPlat(g, line, blazeDWUS, 0);
        }
        126 => {
            if g.p_tick.mobj(thing).player.is_none() {
                EV_Teleport(g, line, side, thing);
            }
        }
        128 => {
            EV_DoFloor(g, line, raiseFloorToNearest);
        }
        129 => {
            EV_DoFloor(g, line, raiseFloorTurbo);
        }
        _ => {}
    };
}
pub fn P_ShootSpecialLine(g: &mut GameState, thing: MobjRef, line: LineRef) {
    let mut ok: i32 = 0;
    if g.p_tick.mobj(thing).player.is_none() {
        ok = 0;
        if line.get(&g.p_setup).special as i32 == 46 {
            ok = 1;
        }
        if ok == 0 {
            return;
        }
    }
    match line.get(&g.p_setup).special as i32 {
        24 => {
            EV_DoFloor(g, line, raiseFloor);
            P_ChangeSwitchTexture(g, line, 0);
        }
        46 => {
            EV_DoDoor(g, line, vld_open);
            P_ChangeSwitchTexture(g, line, 1);
        }
        47 => {
            EV_DoPlat(g, line, raiseToNearestAndChange, 0);
            P_ChangeSwitchTexture(g, line, 0);
        }
        _ => {}
    };
}
pub fn P_PlayerInSpecialSector(g: &mut GameState, player: PlayerRef) {
    let mut sector: SectorRef = SectorRef::NONE;
    sector = g
        .p_tick
        .mobj(player.get(&g.g_game).mo)
        .subsector
        .get(&g.p_setup)
        .sector;
    if g.p_tick.mobj(player.get(&g.g_game).mo).z != sector.get(&g.p_setup).floorheight {
        return;
    }
    match sector.get(&g.p_setup).special as i32 {
        5 => {
            if player.get(&g.g_game).powers[pw_ironfeet as i32 as usize] == 0
                && g.p_tick.leveltime & 0x1f_i32 == 0
            {
                P_DamageMobj(
                    g,
                    player.get(&g.g_game).mo,
                    MobjRef::NONE,
                    MobjRef::NONE,
                    10,
                );
            }
        }
        7 => {
            if player.get(&g.g_game).powers[pw_ironfeet as i32 as usize] == 0
                && g.p_tick.leveltime & 0x1f_i32 == 0
            {
                P_DamageMobj(g, player.get(&g.g_game).mo, MobjRef::NONE, MobjRef::NONE, 5);
            }
        }
        16 | 4 => {
            if (player.get(&g.g_game).powers[pw_ironfeet as i32 as usize] == 0 || P_Random(g) < 5)
                && g.p_tick.leveltime & 0x1f_i32 == 0
            {
                P_DamageMobj(
                    g,
                    player.get(&g.g_game).mo,
                    MobjRef::NONE,
                    MobjRef::NONE,
                    20,
                );
            }
        }
        9 => {
            player.get_mut(&mut g.g_game).secretcount += 1;
            sector.get_mut(&mut g.p_setup).special = 0_i16;
        }
        11 => {
            player.get_mut(&mut g.g_game).cheats &= !(CF_GODMODE as i32);
            if g.p_tick.leveltime & 0x1f_i32 == 0 {
                P_DamageMobj(
                    g,
                    player.get(&g.g_game).mo,
                    MobjRef::NONE,
                    MobjRef::NONE,
                    20,
                );
            }
            if player.get(&g.g_game).health <= 10 {
                G_ExitLevel(g);
            }
        }
        _ => {
            I_Error(
                g,
                &::std::format!(
                    "P_PlayerInSpecialSector: unknown special {}",
                    sector.get(&g.p_setup).special as i32
                ),
            );
        }
    };
}
pub fn P_UpdateSpecials(g: &mut GameState) {
    let mut pic: i32 = 0;
    let mut i: i32 = 0;
    let mut line: LineRef = LineRef::NONE;
    if g.p_spec.levelTimer {
        g.p_spec.levelTimeCount -= 1;
        if g.p_spec.levelTimeCount == 0 {
            G_ExitLevel(g);
        }
    }
    for k in 0..g.p_spec.anims.len() {
        let anim = g.p_spec.anims[k];
        i = anim.basepic;
        while i < anim.basepic + anim.numpics {
            pic = anim.basepic + (g.p_tick.leveltime / anim.speed + i) % anim.numpics;
            if anim.istexture {
                g.r_data.texturetranslation[i as usize] = pic;
            } else {
                g.r_data.flattranslation[i as usize] = pic;
            }
            i += 1;
        }
    }
    i = 0;
    while i < g.p_spec.numlinespecials as i32 {
        line = g.p_spec.linespeciallist[i as usize];
        if line.get(&g.p_setup).special as i32 == 48 {
            {
                let __s = line.get(&g.p_setup).sidenum[0] as usize;
                g.p_setup.sides[__s].textureoffset += FRACUNIT;
            }
        }
        i += 1;
    }
    i = 0;
    while i < MAXBUTTONS {
        if g.p_switch.buttonlist[i as usize].btimer != 0 {
            g.p_switch.buttonlist[i as usize].btimer -= 1;
            if g.p_switch.buttonlist[i as usize].btimer == 0 {
                match g.p_switch.buttonlist[i as usize].where_0 {
                    0 => {
                        let __s = g.p_switch.buttonlist[i as usize]
                            .line
                            .get(&g.p_setup)
                            .sidenum[0] as usize;
                        g.p_setup.sides[__s].toptexture =
                            g.p_switch.buttonlist[i as usize].btexture as i16;
                    }
                    1 => {
                        let __s = g.p_switch.buttonlist[i as usize]
                            .line
                            .get(&g.p_setup)
                            .sidenum[0] as usize;
                        g.p_setup.sides[__s].midtexture =
                            g.p_switch.buttonlist[i as usize].btexture as i16;
                    }
                    2 => {
                        let __s = g.p_switch.buttonlist[i as usize]
                            .line
                            .get(&g.p_setup)
                            .sidenum[0] as usize;
                        g.p_setup.sides[__s].bottomtexture =
                            g.p_switch.buttonlist[i as usize].btexture as i16;
                    }
                    _ => {}
                }
                {
                    let __a0 = g.p_switch.buttonlist[i as usize].soundorg;
                    S_StartSound(g, __a0, sfx_swtchn as i32);
                };
                g.p_switch.buttonlist[i as usize] = button_t {
                    line: LineRef::NONE,
                    where_0: 0,
                    btexture: 0,
                    btimer: 0,
                    soundorg: SoundOrigin::None,
                };
            }
        }
        i += 1;
    }
}
fn DonutOverrun(g: &mut GameState, _line: LineRef, _pillar_sector: SectorRef) -> (fixed_t, i16) {
    if g.p_spec.first != 0 {
        let mut p: i32 = 0;
        g.p_spec.first = 0;
        g.p_spec.tmp_s3_floorheight = DONUT_FLOORHEIGHT_DEFAULT;
        g.p_spec.tmp_s3_floorpic = DONUT_FLOORPIC_DEFAULT;
        p = M_CheckParmWithArgs(g, "-donut", 2);
        if p > 0 {
            M_StrToInt(
                &g.m_argv.args[(p + 1) as usize],
                &mut g.p_spec.tmp_s3_floorheight,
            );
            M_StrToInt(
                &g.m_argv.args[(p + 2) as usize],
                &mut g.p_spec.tmp_s3_floorpic,
            );
            if g.p_spec.tmp_s3_floorpic >= g.r_data.numflats {
                eprintln!("DonutOverrun: The second parameter for \"-donut\" switch should be greater than 0 and less than number of flats ({}). Using default value ({}) instead. ", g.r_data.numflats, DONUT_FLOORPIC_DEFAULT);
                g.p_spec.tmp_s3_floorpic = DONUT_FLOORPIC_DEFAULT;
            }
        }
    }
    (g.p_spec.tmp_s3_floorheight, g.p_spec.tmp_s3_floorpic as i16)
}
pub fn EV_DoDonut(g: &mut GameState, line: LineRef) -> i32 {
    let mut s1: SectorRef = SectorRef::NONE;
    let mut s2: SectorRef = SectorRef::NONE;
    let mut s3: SectorRef = SectorRef::NONE;
    let mut secnum: i32 = 0;
    let mut rtn: i32 = 0;
    let mut i: i32 = 0;
    let mut floor: SpecialRef = SpecialRef::NONE;
    let mut s3_floorheight: fixed_t = 0;
    let mut s3_floorpic: i16 = 0;
    secnum = -1;
    rtn = 0;
    loop {
        secnum = P_FindSectorFromLineTag(g, line, secnum);
        if secnum < 0 {
            break;
        }
        s1 = SectorRef(secnum as i64);
        if !s1.get(&g.p_setup).specialdata.is_none() {
            continue;
        }
        rtn = 1;
        s2 = getNextSector(g, s1.line(&g.p_setup, 0), s1);
        if s2.is_none() {
            eprintln!("EV_DoDonut: linedef had no second sidedef! Unexpected behavior may occur in Vanilla Doom. ");
            break;
        } else {
            i = 0;
            while i < s2.get(&g.p_setup).linecount {
                s3 = s2.line(&g.p_setup, (i) as usize).get(&g.p_setup).backsector;
                if s3 == s1 {
                    i += 1;
                } else {
                    if s3.is_none() {
                        eprintln!("EV_DoDonut: WARNING: emulating buffer overrun due to NULL back sector. Unexpected behavior may occur in Vanilla Doom.");
                        (s3_floorheight, s3_floorpic) = DonutOverrun(g, line, s1);
                    } else {
                        s3_floorheight = s3.get(&g.p_setup).floorheight;
                        s3_floorpic = s3.get(&g.p_setup).floorpic;
                    }
                    floor = P_AddSpecial::<floormove_t>(g, PU_LEVSPEC as i32);
                    s2.get_mut(&mut g.p_setup).specialdata = floor;
                    g.p_tick.floor_mut(floor).type_0 = donutRaise;
                    g.p_tick.floor_mut(floor).crush = false;
                    g.p_tick.floor_mut(floor).direction = 1;
                    g.p_tick.floor_mut(floor).sector = s2;
                    g.p_tick.floor_mut(floor).speed = FLOORSPEED / 2;
                    g.p_tick.floor_mut(floor).texture = s3_floorpic;
                    g.p_tick.floor_mut(floor).newspecial = 0;
                    g.p_tick.floor_mut(floor).floordestheight = s3_floorheight;
                    floor = P_AddSpecial::<floormove_t>(g, PU_LEVSPEC as i32);
                    s1.get_mut(&mut g.p_setup).specialdata = floor;
                    g.p_tick.floor_mut(floor).type_0 = lowerFloor;
                    g.p_tick.floor_mut(floor).crush = false;
                    g.p_tick.floor_mut(floor).direction = -1;
                    g.p_tick.floor_mut(floor).sector = s1;
                    g.p_tick.floor_mut(floor).speed = FLOORSPEED / 2;
                    g.p_tick.floor_mut(floor).floordestheight = s3_floorheight;
                    break;
                }
            }
        }
    }
    rtn
}
pub fn P_SpawnSpecials(g: &mut GameState) {
    let mut sector: SectorRef = SectorRef::NONE;
    let mut i: i32 = 0;
    if g.g_game.timelimit > 0 && g.g_game.deathmatch != 0 {
        g.p_spec.levelTimer = true;
        g.p_spec.levelTimeCount = g.g_game.timelimit * 60 * TICRATE;
    } else {
        g.p_spec.levelTimer = false;
    }
    sector = SectorRef(0);
    i = 0;
    while i < g.p_setup.numsectors {
        if sector.get(&g.p_setup).special != 0 {
            match sector.get(&g.p_setup).special as i32 {
                1 => {
                    P_SpawnLightFlash(g, sector);
                }
                2 => {
                    P_SpawnStrobeFlash(g, sector, FASTDARK, 0);
                }
                3 => {
                    P_SpawnStrobeFlash(g, sector, SLOWDARK, 0);
                }
                4 => {
                    P_SpawnStrobeFlash(g, sector, FASTDARK, 0);
                    sector.get_mut(&mut g.p_setup).special = 4_i16;
                }
                8 => {
                    P_SpawnGlowingLight(g, sector);
                }
                9 => {
                    g.g_game.totalsecret += 1;
                }
                10 => {
                    P_SpawnDoorCloseIn30(g, sector);
                }
                12 => {
                    P_SpawnStrobeFlash(g, sector, SLOWDARK, 1);
                }
                13 => {
                    P_SpawnStrobeFlash(g, sector, FASTDARK, 1);
                }
                14 => {
                    P_SpawnDoorRaiseIn5Mins(g, sector, i);
                }
                17 => {
                    P_SpawnFireFlicker(g, sector);
                }
                _ => {}
            }
        }
        i += 1;
        sector = SectorRef(sector.0 + 1);
    }
    g.p_spec.numlinespecials = 0_i16;
    i = 0;
    while i < g.p_setup.numlines {
        if g.p_setup.lines[(i) as usize].special as i32 == 48 {
            if g.p_spec.numlinespecials as i32 >= MAXLINEANIMS {
                I_Error(g, "Too many scrolling wall linedefs! (Vanilla limit is 64)");
            }
            g.p_spec.linespeciallist[g.p_spec.numlinespecials as usize] = LineRef(i as i64);
            g.p_spec.numlinespecials += 1;
        }
        i += 1;
    }
    i = 0;
    while i < MAXCEILINGS {
        g.p_ceilng.activeceilings[i as usize] = SpecialRef::NONE;
        i += 1;
    }
    i = 0;
    while i < MAXPLATS {
        g.p_plats.activeplats[i as usize] = SpecialRef::NONE;
        i += 1;
    }
    i = 0;
    while i < MAXBUTTONS {
        g.p_switch.buttonlist[i as usize] = button_t {
            line: LineRef::NONE,
            where_0: 0,
            btexture: 0,
            btimer: 0,
            soundorg: SoundOrigin::None,
        };
        i += 1;
    }
}

pub struct PSpecState {
    pub tmp_s3_floorpic: i32,
    pub tmp_s3_floorheight: i32,
    pub first: i32,
    pub animdefs: [animdef_t; 23],
    pub anims: Vec<anim_t>,
    pub levelTimer: bool,
    pub levelTimeCount: i32,
    pub numlinespecials: i16,
    pub linespeciallist: [LineRef; 64],
}
impl PSpecState {
    pub const fn new() -> Self {
        Self {
            tmp_s3_floorpic: 0,
            tmp_s3_floorheight: 0,
            first: 1,
            animdefs: {
                [
                    animdef_t {
                        istexture: false_0,
                        endname: *b"NUKAGE3\0\0",
                        startname: *b"NUKAGE1\0\0",
                        speed: 8,
                    },
                    animdef_t {
                        istexture: false_0,
                        endname: *b"FWATER4\0\0",
                        startname: *b"FWATER1\0\0",
                        speed: 8,
                    },
                    animdef_t {
                        istexture: false_0,
                        endname: *b"SWATER4\0\0",
                        startname: *b"SWATER1\0\0",
                        speed: 8,
                    },
                    animdef_t {
                        istexture: false_0,
                        endname: *b"LAVA4\0\0\0\0",
                        startname: *b"LAVA1\0\0\0\0",
                        speed: 8,
                    },
                    animdef_t {
                        istexture: false_0,
                        endname: *b"BLOOD3\0\0\0",
                        startname: *b"BLOOD1\0\0\0",
                        speed: 8,
                    },
                    animdef_t {
                        istexture: false_0,
                        endname: *b"RROCK08\0\0",
                        startname: *b"RROCK05\0\0",
                        speed: 8,
                    },
                    animdef_t {
                        istexture: false_0,
                        endname: *b"SLIME04\0\0",
                        startname: *b"SLIME01\0\0",
                        speed: 8,
                    },
                    animdef_t {
                        istexture: false_0,
                        endname: *b"SLIME08\0\0",
                        startname: *b"SLIME05\0\0",
                        speed: 8,
                    },
                    animdef_t {
                        istexture: false_0,
                        endname: *b"SLIME12\0\0",
                        startname: *b"SLIME09\0\0",
                        speed: 8,
                    },
                    animdef_t {
                        istexture: true_0,
                        endname: *b"BLODGR4\0\0",
                        startname: *b"BLODGR1\0\0",
                        speed: 8,
                    },
                    animdef_t {
                        istexture: true_0,
                        endname: *b"SLADRIP3\0",
                        startname: *b"SLADRIP1\0",
                        speed: 8,
                    },
                    animdef_t {
                        istexture: true_0,
                        endname: *b"BLODRIP4\0",
                        startname: *b"BLODRIP1\0",
                        speed: 8,
                    },
                    animdef_t {
                        istexture: true_0,
                        endname: *b"FIREWALL\0",
                        startname: *b"FIREWALA\0",
                        speed: 8,
                    },
                    animdef_t {
                        istexture: true_0,
                        endname: *b"GSTFONT3\0",
                        startname: *b"GSTFONT1\0",
                        speed: 8,
                    },
                    animdef_t {
                        istexture: true_0,
                        endname: *b"FIRELAVA\0",
                        startname: *b"FIRELAV3\0",
                        speed: 8,
                    },
                    animdef_t {
                        istexture: true_0,
                        endname: *b"FIREMAG3\0",
                        startname: *b"FIREMAG1\0",
                        speed: 8,
                    },
                    animdef_t {
                        istexture: true_0,
                        endname: *b"FIREBLU2\0",
                        startname: *b"FIREBLU1\0",
                        speed: 8,
                    },
                    animdef_t {
                        istexture: true_0,
                        endname: *b"ROCKRED3\0",
                        startname: *b"ROCKRED1\0",
                        speed: 8,
                    },
                    animdef_t {
                        istexture: true_0,
                        endname: *b"BFALL4\0\0\0",
                        startname: *b"BFALL1\0\0\0",
                        speed: 8,
                    },
                    animdef_t {
                        istexture: true_0,
                        endname: *b"SFALL4\0\0\0",
                        startname: *b"SFALL1\0\0\0",
                        speed: 8,
                    },
                    animdef_t {
                        istexture: true_0,
                        endname: *b"WFALL4\0\0\0",
                        startname: *b"WFALL1\0\0\0",
                        speed: 8,
                    },
                    animdef_t {
                        istexture: true_0,
                        endname: *b"DBRAIN4\0\0",
                        startname: *b"DBRAIN1\0\0",
                        speed: 8,
                    },
                    animdef_t {
                        istexture: -1,
                        endname: *b"\0\0\0\0\0\0\0\0\0",
                        startname: *b"\0\0\0\0\0\0\0\0\0",
                        speed: 0,
                    },
                ]
            },
            anims: Vec::new(),
            levelTimer: false,
            levelTimeCount: 0,
            numlinespecials: 0,
            linespeciallist: [LineRef::NONE; 64],
        }
    }
}
