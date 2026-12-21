use crate::types::LineRef;
use crate::types::PlayerRef;
use crate::types::SectorRef;
use crate::types::SpecialRef;
use crate::types::MobjRef;
use crate::src::g_game::{G_ExitLevel, G_SecretExitLevel};
use crate::src::i_system::{I_Error};
use crate::src::m_argv::{M_CheckParmWithArgs};
use crate::src::m_misc::{M_StrToInt};
use crate::src::m_random::{P_Random};
use crate::src::p_ceilng::{EV_CeilingCrushStop, EV_DoCeiling};
use crate::src::p_doors::{EV_DoDoor, P_SpawnDoorCloseIn30, P_SpawnDoorRaiseIn5Mins};
use crate::src::p_floor::{EV_BuildStairs, EV_DoFloor, T_MoveFloor};
use crate::src::p_inter::{P_DamageMobj};
use crate::src::p_lights::{EV_LightTurnOn, EV_StartLightStrobing, EV_TurnTagLightsOff, P_SpawnFireFlicker, P_SpawnGlowingLight, P_SpawnLightFlash, P_SpawnStrobeFlash};
use crate::src::p_plats::{EV_DoPlat, EV_StopPlat};
use crate::src::p_switch::{P_ChangeSwitchTexture};
use crate::src::p_telept::{EV_Teleport};
use crate::src::p_tick::{P_AddSpecial};
use crate::src::r_data::{R_CheckTextureNumForName, R_FlatNumForName, R_TextureNumForName};
use crate::src::s_sound::{SoundOrigin, S_StartSound};
use crate::src::w_wad::{W_CheckNumForName};
use crate::types::{
    CF_GODMODE,
    DONUT_FLOORHEIGHT_DEFAULT,
    DONUT_FLOORPIC_DEFAULT,
    FASTDARK,
    FLOORSPEED,
    FRACUNIT,
    INT_MAX,
    MAXBUTTONS,
    MAXCEILINGS,
    MAXLINEANIMS,
    MAXPLATS,
    MAX_ADJOINING_SECTORS,
    ML_TWOSIDED,
    NULL,
    PU_LEVSPEC,
    SLOWDARK,
    TICRATE,
    animdef_t,
    blazeDWUS,
    boolean,
    build8,
    button_t,
    ceiling_e,
    ceiling_t,
    crushAndRaise,
    donutRaise,
    downWaitUpStay,
    false_0,
    fastCrushAndRaise,
    fixed_t,
    floor_e,
    floormove_t,
    line_t,
    lowerAndChange,
    lowerAndCrush,
    lowerFloor,
    lowerFloorToLowest,
    mobj_t,
    perpetualRaise,
    plat_t,
    plattype_e,
    player_t,
    pw_ironfeet,
    raiseFloor,
    raiseFloor24,
    raiseFloor24AndChange,
    raiseFloorCrush,
    raiseFloorToNearest,
    raiseFloorTurbo,
    raiseToHighest,
    raiseToNearestAndChange,
    raiseToTexture,
    sector_t,
    sfx_swtchn,
    side_t,
    silentCrushAndRaise,
    size_t,
    stair_e,
    thinker_t,
    true_0,
    turbo16,
    turboLower,
    vld_blazeClose,
    vld_blazeOpen,
    vld_blazeRaise,
    vld_close,
    vld_close30ThenOpen,
    vld_normal,
    vld_open,
    vldoor_e,
};
use crate::src::game::{GameState};
#[derive(Copy, Clone)]
#[repr(C)]
pub struct anim_t {
    pub istexture: boolean,
    pub picnum: ::core::ffi::c_int,
    pub basepic: ::core::ffi::c_int,
    pub numpics: ::core::ffi::c_int,
    pub speed: ::core::ffi::c_int,
}
#[no_mangle]
pub unsafe extern "C" fn P_InitPicAnims(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    g.p_spec.lastanim = &raw mut g.p_spec.anims as *mut anim_t;
    let mut current_block_13: u64;
    i = 0 as ::core::ffi::c_int;
    while g.p_spec.animdefs[i as usize].istexture != -(1 as ::core::ffi::c_int) {
        let mut startname: *mut ::core::ffi::c_char =
            ::core::ptr::null_mut::<::core::ffi::c_char>();
        let mut endname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        startname = &raw mut (*(&raw mut g.p_spec.animdefs as *mut animdef_t).offset(i as isize)).startname
            as *mut ::core::ffi::c_char;
        endname = &raw mut (*(&raw mut g.p_spec.animdefs as *mut animdef_t).offset(i as isize)).endname
            as *mut ::core::ffi::c_char;
        if g.p_spec.animdefs[i as usize].istexture != 0 {
            if R_CheckTextureNumForName(g, crate::src::cstr::as_str(startname)) == -(1 as ::core::ffi::c_int) {
                current_block_13 = 12237857397564741460;
            } else {
                (*g.p_spec.lastanim).picnum = R_TextureNumForName(g, crate::src::cstr::as_str(endname));
                (*g.p_spec.lastanim).basepic = R_TextureNumForName(g, crate::src::cstr::as_str(startname));
                current_block_13 = 11650488183268122163;
            }
        } else if W_CheckNumForName(g, crate::src::cstr::as_str(startname)) == -(1 as ::core::ffi::c_int) {
            current_block_13 = 12237857397564741460;
        } else {
            (*g.p_spec.lastanim).picnum = R_FlatNumForName(g, crate::src::cstr::as_str(endname));
            (*g.p_spec.lastanim).basepic = R_FlatNumForName(g, crate::src::cstr::as_str(startname));
            current_block_13 = 11650488183268122163;
        }
        match current_block_13 {
            11650488183268122163 => {
                (*g.p_spec.lastanim).istexture = g.p_spec.animdefs[i as usize].istexture as boolean;
                (*g.p_spec.lastanim).numpics =
                    (*g.p_spec.lastanim).picnum - (*g.p_spec.lastanim).basepic + 1 as ::core::ffi::c_int;
                if (*g.p_spec.lastanim).numpics < 2 as ::core::ffi::c_int {
                    I_Error(g, &::std::format!("P_InitPicAnims: bad cycle from {} to {}", ::std::ffi::CStr::from_ptr(startname).to_string_lossy(), ::std::ffi::CStr::from_ptr(endname).to_string_lossy()));
                }
                (*g.p_spec.lastanim).speed = g.p_spec.animdefs[i as usize].speed;
                g.p_spec.lastanim = g.p_spec.lastanim.offset(1);
            }
            _ => {}
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn getSide(g: &mut GameState,
    mut currentSector: ::core::ffi::c_int,
    mut line: ::core::ffi::c_int,
    mut side: ::core::ffi::c_int,
) -> *mut side_t {
    let l = g.p_setup.sector_lines[currentSector as usize][line as usize].get(&g.p_setup).sidenum[side as usize];
    (g.p_setup.sides.as_ptr() as *mut side_t).offset(l as isize)
}
#[no_mangle]
pub unsafe extern "C" fn getSector(g: &mut GameState,
    mut currentSector: ::core::ffi::c_int,
    mut line: ::core::ffi::c_int,
    mut side: ::core::ffi::c_int,
) -> SectorRef {
    let l = g.p_setup.sector_lines[currentSector as usize][line as usize].get(&g.p_setup).sidenum[side as usize];
    g.p_setup.sides[l as usize].sector
}
#[no_mangle]
pub unsafe extern "C" fn twoSided(g: &mut GameState,
    mut sector: ::core::ffi::c_int,
    mut line: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    g.p_setup.sector_lines[sector as usize][line as usize].get(&g.p_setup).flags as ::core::ffi::c_int & ML_TWOSIDED
}
#[no_mangle]
pub unsafe extern "C" fn getNextSector(g: &mut GameState,
    mut line: *mut line_t,
    sec: SectorRef,
) -> SectorRef {
    if (*line).flags as ::core::ffi::c_int & ML_TWOSIDED == 0 {
        return SectorRef::NONE;
    }
    if (*line).frontsector == sec {
        return (*line).backsector;
    }
    return (*line).frontsector;
}
#[no_mangle]
pub unsafe extern "C" fn P_FindLowestFloorSurrounding(g: &mut GameState, sec: SectorRef) -> fixed_t {
    let mut i: ::core::ffi::c_int = 0;
    let mut check: LineRef = LineRef::NONE;
    let mut other: SectorRef = SectorRef::NONE;
    let mut floor: fixed_t = sec.get(&g.p_setup).floorheight;
    i = 0 as ::core::ffi::c_int;
    while i < sec.get(&g.p_setup).linecount {
        check = sec.line(&g.p_setup, (i) as usize);
        other = getNextSector(g, check.ptr(&g.p_setup), sec);
        if !other.is_none() {
            if other.get(&g.p_setup).floorheight < floor {
                floor = other.get(&g.p_setup).floorheight;
            }
        }
        i += 1;
    }
    return floor;
}
#[no_mangle]
pub unsafe extern "C" fn P_FindHighestFloorSurrounding(g: &mut GameState, sec: SectorRef) -> fixed_t {
    let mut i: ::core::ffi::c_int = 0;
    let mut check: LineRef = LineRef::NONE;
    let mut other: SectorRef = SectorRef::NONE;
    let mut floor: fixed_t = -(500 as fixed_t) * FRACUNIT;
    i = 0 as ::core::ffi::c_int;
    while i < sec.get(&g.p_setup).linecount {
        check = sec.line(&g.p_setup, (i) as usize);
        other = getNextSector(g, check.ptr(&g.p_setup), sec);
        if !other.is_none() {
            if other.get(&g.p_setup).floorheight > floor {
                floor = other.get(&g.p_setup).floorheight;
            }
        }
        i += 1;
    }
    return floor;
}
#[no_mangle]
pub unsafe extern "C" fn P_FindNextHighestFloor(g: &mut GameState, 
    sec: SectorRef,
    mut currentheight: ::core::ffi::c_int,
) -> fixed_t {
    let mut i: ::core::ffi::c_int = 0;
    let mut h: ::core::ffi::c_int = 0;
    let mut min: ::core::ffi::c_int = 0;
    let mut check: LineRef = LineRef::NONE;
    let mut other: SectorRef = SectorRef::NONE;
    let mut height: fixed_t = currentheight as fixed_t;
    let mut heightlist: [fixed_t; 22] = [0; 22];
    i = 0 as ::core::ffi::c_int;
    h = 0 as ::core::ffi::c_int;
    while i < sec.get(&g.p_setup).linecount {
        check = sec.line(&g.p_setup, (i) as usize);
        other = getNextSector(g, check.ptr(&g.p_setup), sec);
        if !other.is_none() {
            if other.get(&g.p_setup).floorheight > height {
                if h == MAX_ADJOINING_SECTORS + 1 as ::core::ffi::c_int {
                    height = other.get(&g.p_setup).floorheight;
                } else if h == MAX_ADJOINING_SECTORS + 2 as ::core::ffi::c_int {
                    I_Error(g, &::std::format!("Sector with more than 22 adjoining sectors. Vanilla will crash here"));
                }
                let fresh1 = h;
                h = h + 1;
                heightlist[fresh1 as usize] = other.get(&g.p_setup).floorheight;
            }
        }
        i += 1;
    }
    if h == 0 {
        return currentheight as fixed_t;
    }
    min = heightlist[0 as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
    i = 1 as ::core::ffi::c_int;
    while i < h {
        if heightlist[i as usize] < min {
            min = heightlist[i as usize] as ::core::ffi::c_int;
        }
        i += 1;
    }
    return min as fixed_t;
}
#[no_mangle]
pub unsafe extern "C" fn P_FindLowestCeilingSurrounding(g: &mut GameState, sec: SectorRef) -> fixed_t {
    let mut i: ::core::ffi::c_int = 0;
    let mut check: LineRef = LineRef::NONE;
    let mut other: SectorRef = SectorRef::NONE;
    let mut height: fixed_t = INT_MAX;
    i = 0 as ::core::ffi::c_int;
    while i < sec.get(&g.p_setup).linecount {
        check = sec.line(&g.p_setup, (i) as usize);
        other = getNextSector(g, check.ptr(&g.p_setup), sec);
        if !other.is_none() {
            if other.get(&g.p_setup).ceilingheight < height {
                height = other.get(&g.p_setup).ceilingheight;
            }
        }
        i += 1;
    }
    return height;
}
#[no_mangle]
pub unsafe extern "C" fn P_FindHighestCeilingSurrounding(g: &mut GameState, sec: SectorRef) -> fixed_t {
    let mut i: ::core::ffi::c_int = 0;
    let mut check: LineRef = LineRef::NONE;
    let mut other: SectorRef = SectorRef::NONE;
    let mut height: fixed_t = 0 as fixed_t;
    i = 0 as ::core::ffi::c_int;
    while i < sec.get(&g.p_setup).linecount {
        check = sec.line(&g.p_setup, (i) as usize);
        other = getNextSector(g, check.ptr(&g.p_setup), sec);
        if !other.is_none() {
            if other.get(&g.p_setup).ceilingheight > height {
                height = other.get(&g.p_setup).ceilingheight;
            }
        }
        i += 1;
    }
    return height;
}
#[no_mangle]
pub unsafe extern "C" fn P_FindSectorFromLineTag(g: &mut GameState, 
    mut line: *mut line_t,
    mut start: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    i = start + 1 as ::core::ffi::c_int;
    while i < g.p_setup.numsectors {
        if (*(g.p_setup.sectors.as_ptr() as *mut sector_t).offset(i as isize)).tag as ::core::ffi::c_int
            == (*line).tag as ::core::ffi::c_int
        {
            return i;
        }
        i += 1;
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn P_FindMinSurroundingLight(g: &mut GameState,
    sector: SectorRef,
    mut max: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut min: ::core::ffi::c_int = 0;
    let mut line: LineRef = LineRef::NONE;
    let mut check: SectorRef = SectorRef::NONE;
    min = max;
    i = 0 as ::core::ffi::c_int;
    while i < sector.get(&g.p_setup).linecount {
        line = sector.line(&g.p_setup, (i) as usize);
        check = getNextSector(g, line.ptr(&g.p_setup), sector);
        if !check.is_none() {
            if (check.get(&g.p_setup).lightlevel as ::core::ffi::c_int) < min {
                min = check.get(&g.p_setup).lightlevel as ::core::ffi::c_int;
            }
        }
        i += 1;
    }
    return min;
}
#[no_mangle]
pub unsafe extern "C" fn P_CrossSpecialLine(g: &mut GameState, 
    mut linenum: ::core::ffi::c_int,
    mut side: ::core::ffi::c_int,
    thing: MobjRef,
) {
    let mut line: LineRef = LineRef::NONE;
    let mut ok: ::core::ffi::c_int = 0;
    line = LineRef(linenum as i64);
    if g.p_tick.mobj(thing).player.is_none() {
        match g.p_tick.mobj(thing).type_0 as ::core::ffi::c_uint {
            33 | 34 | 35 | 31 | 32 | 16 => return,
            _ => {}
        }
        ok = 0 as ::core::ffi::c_int;
        match line.get(&g.p_setup).special as ::core::ffi::c_int {
            39 | 97 | 125 | 126 | 4 | 10 | 88 => {
                ok = 1 as ::core::ffi::c_int;
            }
            _ => {}
        }
        if ok == 0 {
            return;
        }
    }
    match line.get(&g.p_setup).special as ::core::ffi::c_int {
        2 => {
            EV_DoDoor(g, line.ptr(&g.p_setup), vld_open);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        3 => {
            EV_DoDoor(g, line.ptr(&g.p_setup), vld_close);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        4 => {
            EV_DoDoor(g, line.ptr(&g.p_setup), vld_normal);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        5 => {
            EV_DoFloor(g, line.ptr(&g.p_setup), raiseFloor);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        6 => {
            EV_DoCeiling(g, line.ptr(&g.p_setup), fastCrushAndRaise);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        8 => {
            EV_BuildStairs(g, line.ptr(&g.p_setup), build8);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        10 => {
            EV_DoPlat(g, line.ptr(&g.p_setup), downWaitUpStay, 0 as ::core::ffi::c_int);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        12 => {
            EV_LightTurnOn(g, line.ptr(&g.p_setup), 0 as ::core::ffi::c_int);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        13 => {
            EV_LightTurnOn(g, line.ptr(&g.p_setup), 255 as ::core::ffi::c_int);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        16 => {
            EV_DoDoor(g, line.ptr(&g.p_setup), vld_close30ThenOpen);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        17 => {
            EV_StartLightStrobing(g, line.ptr(&g.p_setup));
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        19 => {
            EV_DoFloor(g, line.ptr(&g.p_setup), lowerFloor);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        22 => {
            EV_DoPlat(g, line.ptr(&g.p_setup), raiseToNearestAndChange, 0 as ::core::ffi::c_int);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        25 => {
            EV_DoCeiling(g, line.ptr(&g.p_setup), crushAndRaise);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        30 => {
            EV_DoFloor(g, line.ptr(&g.p_setup), raiseToTexture);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        35 => {
            EV_LightTurnOn(g, line.ptr(&g.p_setup), 35 as ::core::ffi::c_int);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        36 => {
            EV_DoFloor(g, line.ptr(&g.p_setup), turboLower);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        37 => {
            EV_DoFloor(g, line.ptr(&g.p_setup), lowerAndChange);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        38 => {
            EV_DoFloor(g, line.ptr(&g.p_setup), lowerFloorToLowest);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        39 => {
            EV_Teleport(g, line.ptr(&g.p_setup), side, thing);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        40 => {
            EV_DoCeiling(g, line.ptr(&g.p_setup), raiseToHighest);
            EV_DoFloor(g, line.ptr(&g.p_setup), lowerFloorToLowest);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        44 => {
            EV_DoCeiling(g, line.ptr(&g.p_setup), lowerAndCrush);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        52 => {
            G_ExitLevel(g);
        }
        53 => {
            EV_DoPlat(g, line.ptr(&g.p_setup), perpetualRaise, 0 as ::core::ffi::c_int);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        54 => {
            EV_StopPlat(g, line.ptr(&g.p_setup));
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        56 => {
            EV_DoFloor(g, line.ptr(&g.p_setup), raiseFloorCrush);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        57 => {
            EV_CeilingCrushStop(g, line.ptr(&g.p_setup));
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        58 => {
            EV_DoFloor(g, line.ptr(&g.p_setup), raiseFloor24);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        59 => {
            EV_DoFloor(g, line.ptr(&g.p_setup), raiseFloor24AndChange);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        104 => {
            EV_TurnTagLightsOff(g, line.ptr(&g.p_setup));
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        108 => {
            EV_DoDoor(g, line.ptr(&g.p_setup), vld_blazeRaise);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        109 => {
            EV_DoDoor(g, line.ptr(&g.p_setup), vld_blazeOpen);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        100 => {
            EV_BuildStairs(g, line.ptr(&g.p_setup), turbo16);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        110 => {
            EV_DoDoor(g, line.ptr(&g.p_setup), vld_blazeClose);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        119 => {
            EV_DoFloor(g, line.ptr(&g.p_setup), raiseFloorToNearest);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        121 => {
            EV_DoPlat(g, line.ptr(&g.p_setup), blazeDWUS, 0 as ::core::ffi::c_int);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        124 => {
            G_SecretExitLevel(g);
        }
        125 => {
            if g.p_tick.mobj(thing).player.is_none() {
                EV_Teleport(g, line.ptr(&g.p_setup), side, thing);
                line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
            }
        }
        130 => {
            EV_DoFloor(g, line.ptr(&g.p_setup), raiseFloorTurbo);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        141 => {
            EV_DoCeiling(g, line.ptr(&g.p_setup), silentCrushAndRaise);
            line.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        72 => {
            EV_DoCeiling(g, line.ptr(&g.p_setup), lowerAndCrush);
        }
        73 => {
            EV_DoCeiling(g, line.ptr(&g.p_setup), crushAndRaise);
        }
        74 => {
            EV_CeilingCrushStop(g, line.ptr(&g.p_setup));
        }
        75 => {
            EV_DoDoor(g, line.ptr(&g.p_setup), vld_close);
        }
        76 => {
            EV_DoDoor(g, line.ptr(&g.p_setup), vld_close30ThenOpen);
        }
        77 => {
            EV_DoCeiling(g, line.ptr(&g.p_setup), fastCrushAndRaise);
        }
        79 => {
            EV_LightTurnOn(g, line.ptr(&g.p_setup), 35 as ::core::ffi::c_int);
        }
        80 => {
            EV_LightTurnOn(g, line.ptr(&g.p_setup), 0 as ::core::ffi::c_int);
        }
        81 => {
            EV_LightTurnOn(g, line.ptr(&g.p_setup), 255 as ::core::ffi::c_int);
        }
        82 => {
            EV_DoFloor(g, line.ptr(&g.p_setup), lowerFloorToLowest);
        }
        83 => {
            EV_DoFloor(g, line.ptr(&g.p_setup), lowerFloor);
        }
        84 => {
            EV_DoFloor(g, line.ptr(&g.p_setup), lowerAndChange);
        }
        86 => {
            EV_DoDoor(g, line.ptr(&g.p_setup), vld_open);
        }
        87 => {
            EV_DoPlat(g, line.ptr(&g.p_setup), perpetualRaise, 0 as ::core::ffi::c_int);
        }
        88 => {
            EV_DoPlat(g, line.ptr(&g.p_setup), downWaitUpStay, 0 as ::core::ffi::c_int);
        }
        89 => {
            EV_StopPlat(g, line.ptr(&g.p_setup));
        }
        90 => {
            EV_DoDoor(g, line.ptr(&g.p_setup), vld_normal);
        }
        91 => {
            EV_DoFloor(g, line.ptr(&g.p_setup), raiseFloor);
        }
        92 => {
            EV_DoFloor(g, line.ptr(&g.p_setup), raiseFloor24);
        }
        93 => {
            EV_DoFloor(g, line.ptr(&g.p_setup), raiseFloor24AndChange);
        }
        94 => {
            EV_DoFloor(g, line.ptr(&g.p_setup), raiseFloorCrush);
        }
        95 => {
            EV_DoPlat(g, line.ptr(&g.p_setup), raiseToNearestAndChange, 0 as ::core::ffi::c_int);
        }
        96 => {
            EV_DoFloor(g, line.ptr(&g.p_setup), raiseToTexture);
        }
        97 => {
            EV_Teleport(g, line.ptr(&g.p_setup), side, thing);
        }
        98 => {
            EV_DoFloor(g, line.ptr(&g.p_setup), turboLower);
        }
        105 => {
            EV_DoDoor(g, line.ptr(&g.p_setup), vld_blazeRaise);
        }
        106 => {
            EV_DoDoor(g, line.ptr(&g.p_setup), vld_blazeOpen);
        }
        107 => {
            EV_DoDoor(g, line.ptr(&g.p_setup), vld_blazeClose);
        }
        120 => {
            EV_DoPlat(g, line.ptr(&g.p_setup), blazeDWUS, 0 as ::core::ffi::c_int);
        }
        126 => {
            if g.p_tick.mobj(thing).player.is_none() {
                EV_Teleport(g, line.ptr(&g.p_setup), side, thing);
            }
        }
        128 => {
            EV_DoFloor(g, line.ptr(&g.p_setup), raiseFloorToNearest);
        }
        129 => {
            EV_DoFloor(g, line.ptr(&g.p_setup), raiseFloorTurbo);
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn P_ShootSpecialLine(g: &mut GameState, thing: MobjRef, mut line: *mut line_t) {
    let mut ok: ::core::ffi::c_int = 0;
    if g.p_tick.mobj(thing).player.is_none() {
        ok = 0 as ::core::ffi::c_int;
        match (*line).special as ::core::ffi::c_int {
            46 => {
                ok = 1 as ::core::ffi::c_int;
            }
            _ => {}
        }
        if ok == 0 {
            return;
        }
    }
    match (*line).special as ::core::ffi::c_int {
        24 => {
            EV_DoFloor(g, line, raiseFloor);
            P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
        }
        46 => {
            EV_DoDoor(g, line, vld_open);
            P_ChangeSwitchTexture(g, line, 1 as ::core::ffi::c_int);
        }
        47 => {
            EV_DoPlat(g, line, raiseToNearestAndChange, 0 as ::core::ffi::c_int);
            P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn P_PlayerInSpecialSector(g: &mut GameState, player: PlayerRef) {
    let mut sector: SectorRef = SectorRef::NONE;
    sector = (*g.p_tick.mobj(player.get(&g.g_game).mo).subsector.ptr(&g.p_setup)).sector;
    if g.p_tick.mobj(player.get(&g.g_game).mo).z != sector.get(&g.p_setup).floorheight {
        return;
    }
    match sector.get(&g.p_setup).special as ::core::ffi::c_int {
        5 => {
            if player.get(&g.g_game).powers[pw_ironfeet as ::core::ffi::c_int as usize] == 0 {
                if g.p_tick.leveltime & 0x1f as ::core::ffi::c_int == 0 {
                    P_DamageMobj(g, 
                        player.get(&g.g_game).mo,
                        MobjRef::of(::core::ptr::null_mut::<mobj_t>()),
                        MobjRef::of(::core::ptr::null_mut::<mobj_t>()),
                        10 as ::core::ffi::c_int,
                    );
                }
            }
        }
        7 => {
            if player.get(&g.g_game).powers[pw_ironfeet as ::core::ffi::c_int as usize] == 0 {
                if g.p_tick.leveltime & 0x1f as ::core::ffi::c_int == 0 {
                    P_DamageMobj(g, 
                        player.get(&g.g_game).mo,
                        MobjRef::of(::core::ptr::null_mut::<mobj_t>()),
                        MobjRef::of(::core::ptr::null_mut::<mobj_t>()),
                        5 as ::core::ffi::c_int,
                    );
                }
            }
        }
        16 | 4 => {
            if player.get(&g.g_game).powers[pw_ironfeet as ::core::ffi::c_int as usize] == 0
                || P_Random(g) < 5 as ::core::ffi::c_int
            {
                if g.p_tick.leveltime & 0x1f as ::core::ffi::c_int == 0 {
                    P_DamageMobj(g, 
                        player.get(&g.g_game).mo,
                        MobjRef::of(::core::ptr::null_mut::<mobj_t>()),
                        MobjRef::of(::core::ptr::null_mut::<mobj_t>()),
                        20 as ::core::ffi::c_int,
                    );
                }
            }
        }
        9 => {
            player.get_mut(&mut g.g_game).secretcount += 1;
            sector.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
        }
        11 => {
            player.get_mut(&mut g.g_game).cheats &= !(CF_GODMODE as ::core::ffi::c_int);
            if g.p_tick.leveltime & 0x1f as ::core::ffi::c_int == 0 {
                P_DamageMobj(g, 
                    player.get(&g.g_game).mo,
                    MobjRef::of(::core::ptr::null_mut::<mobj_t>()),
                    MobjRef::of(::core::ptr::null_mut::<mobj_t>()),
                    20 as ::core::ffi::c_int,
                );
            }
            if player.get(&g.g_game).health <= 10 as ::core::ffi::c_int {
                G_ExitLevel(g);
            }
        }
        _ => {
            I_Error(g, &::std::format!("P_PlayerInSpecialSector: unknown special {}", sector.get(&g.p_setup).special as ::core::ffi::c_int));
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn P_UpdateSpecials(g: &mut GameState) {
    let mut anim: *mut anim_t = ::core::ptr::null_mut::<anim_t>();
    let mut pic: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut line: LineRef = LineRef::NONE;
    if g.p_spec.levelTimer == true_0 as boolean {
        g.p_spec.levelTimeCount -= 1;
        if g.p_spec.levelTimeCount == 0 {
            G_ExitLevel(g);
        }
    }
    anim = &raw mut g.p_spec.anims as *mut anim_t;
    while anim < g.p_spec.lastanim {
        i = (*anim).basepic;
        while i < (*anim).basepic + (*anim).numpics {
            pic = (*anim).basepic + (g.p_tick.leveltime / (*anim).speed + i) % (*anim).numpics;
            if (*anim).istexture != 0 {
                g.r_data.texturetranslation[i as usize] = pic;
            } else {
                g.r_data.flattranslation[i as usize] = pic;
            }
            i += 1;
        }
        anim = anim.offset(1);
    }
    i = 0 as ::core::ffi::c_int;
    while i < g.p_spec.numlinespecials as ::core::ffi::c_int {
        line = LineRef::of(&g.p_setup, g.p_spec.linespeciallist[i as usize]);
        match line.get(&g.p_setup).special as ::core::ffi::c_int {
            48 => {
                let ref mut fresh0 = (*(g.p_setup.sides.as_ptr() as *mut side_t)
                    .offset(line.get(&g.p_setup).sidenum[0 as ::core::ffi::c_int as usize] as isize))
                .textureoffset;
                *fresh0 += FRACUNIT;
            }
            _ => {}
        }
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < MAXBUTTONS {
        if g.p_switch.buttonlist[i as usize].btimer != 0 {
            g.p_switch.buttonlist[i as usize].btimer -= 1;
            if g.p_switch.buttonlist[i as usize].btimer == 0 {
                match g.p_switch.buttonlist[i as usize].where_0 as ::core::ffi::c_uint {
                    0 => {
                        (*(g.p_setup.sides.as_ptr() as *mut side_t).offset(
                            (*g.p_switch.buttonlist[i as usize].line).sidenum[0 as ::core::ffi::c_int as usize]
                                as isize,
                        ))
                        .toptexture = g.p_switch.buttonlist[i as usize].btexture as ::core::ffi::c_short;
                    }
                    1 => {
                        (*(g.p_setup.sides.as_ptr() as *mut side_t).offset(
                            (*g.p_switch.buttonlist[i as usize].line).sidenum[0 as ::core::ffi::c_int as usize]
                                as isize,
                        ))
                        .midtexture = g.p_switch.buttonlist[i as usize].btexture as ::core::ffi::c_short;
                    }
                    2 => {
                        (*(g.p_setup.sides.as_ptr() as *mut side_t).offset(
                            (*g.p_switch.buttonlist[i as usize].line).sidenum[0 as ::core::ffi::c_int as usize]
                                as isize,
                        ))
                        .bottomtexture = g.p_switch.buttonlist[i as usize].btexture as ::core::ffi::c_short;
                    }
                    _ => {}
                }
                { let __a0 = g.p_switch.buttonlist[i as usize].soundorg; S_StartSound(g, __a0, sfx_swtchn as ::core::ffi::c_int); };
                ::core::ptr::write_bytes(((&raw mut g.p_switch.buttonlist as *mut button_t).offset(i as isize) as *mut button_t
                        as *mut ::core::ffi::c_void) as *mut u8, (0 as ::core::ffi::c_int) as u8, (::core::mem::size_of::<button_t>() as size_t) as usize);
            }
        }
        i += 1;
    }
}
unsafe extern "C" fn DonutOverrun(g: &mut GameState, 
    mut s3_floorheight: *mut fixed_t,
    mut s3_floorpic: *mut ::core::ffi::c_short,
    mut line: *mut line_t,
    pillar_sector: SectorRef,
) {
    static mut first: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    static mut tmp_s3_floorheight: ::core::ffi::c_int = 0;
    static mut tmp_s3_floorpic: ::core::ffi::c_int = 0;
    if first != 0 {
        let mut p: ::core::ffi::c_int = 0;
        first = 0 as ::core::ffi::c_int;
        tmp_s3_floorheight = DONUT_FLOORHEIGHT_DEFAULT;
        tmp_s3_floorpic = DONUT_FLOORPIC_DEFAULT;
        p = M_CheckParmWithArgs(g, "-donut", 2 as ::core::ffi::c_int);
        if p > 0 as ::core::ffi::c_int {
            M_StrToInt(&g.m_argv.args[(p + 1 as ::core::ffi::c_int) as usize], &mut tmp_s3_floorheight);
            M_StrToInt(&g.m_argv.args[(p + 2 as ::core::ffi::c_int) as usize], &mut tmp_s3_floorpic);
            if tmp_s3_floorpic >= g.r_data.numflats {
                ::std::eprint!("DonutOverrun: The second parameter for \"-donut\" switch should be greater than 0 and less than number of flats ({}). Using default value ({}) instead. \n", g.r_data.numflats, DONUT_FLOORPIC_DEFAULT);
                tmp_s3_floorpic = DONUT_FLOORPIC_DEFAULT;
            }
        }
    }
    *s3_floorheight = tmp_s3_floorheight;
    *s3_floorpic = tmp_s3_floorpic as ::core::ffi::c_short;
}
#[no_mangle]
pub unsafe extern "C" fn EV_DoDonut(g: &mut GameState, mut line: *mut line_t) -> ::core::ffi::c_int {
    let mut s1: SectorRef = SectorRef::NONE;
    let mut s2: SectorRef = SectorRef::NONE;
    let mut s3: SectorRef = SectorRef::NONE;
    let mut secnum: ::core::ffi::c_int = 0;
    let mut rtn: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut floor: SpecialRef = SpecialRef::NONE;
    let mut s3_floorheight: fixed_t = 0;
    let mut s3_floorpic: ::core::ffi::c_short = 0;
    secnum = -(1 as ::core::ffi::c_int);
    rtn = 0 as ::core::ffi::c_int;
    loop {
        secnum = P_FindSectorFromLineTag(g, line, secnum);
        if !(secnum >= 0 as ::core::ffi::c_int) {
            break;
        }
        s1 = SectorRef(secnum as i64);
        if !s1.get(&g.p_setup).specialdata.is_none() {
            continue;
        }
        rtn = 1 as ::core::ffi::c_int;
        s2 = { let __l = s1.line(&g.p_setup, (0 as ::core::ffi::c_int) as usize).ptr(&g.p_setup); getNextSector(g, __l, s1) };
        if s2.is_none() {
            ::std::eprint!("EV_DoDonut: linedef had no second sidedef! Unexpected behavior may occur in Vanilla Doom. \n");
            break;
        } else {
            i = 0 as ::core::ffi::c_int;
            while i < s2.get(&g.p_setup).linecount {
                s3 = (*s2.line(&g.p_setup, (i) as usize).ptr(&g.p_setup)).backsector;
                if s3 == s1 {
                    i += 1;
                } else {
                    if s3.is_none() {
                        ::std::eprint!("EV_DoDonut: WARNING: emulating buffer overrun due to NULL back sector. Unexpected behavior may occur in Vanilla Doom.\n");
                        DonutOverrun(g, &raw mut s3_floorheight, &raw mut s3_floorpic, line, s1);
                    } else {
                        s3_floorheight = s3.get(&g.p_setup).floorheight;
                        s3_floorpic = s3.get(&g.p_setup).floorpic;
                    }
                    floor = P_AddSpecial::<floormove_t>(g, PU_LEVSPEC as ::core::ffi::c_int);
                    s2.get_mut(&mut g.p_setup).specialdata = floor;
                    g.p_tick.floor_mut(floor).type_0 = donutRaise;
                    g.p_tick.floor_mut(floor).crush = false_0 as boolean;
                    g.p_tick.floor_mut(floor).direction = 1 as ::core::ffi::c_int;
                    g.p_tick.floor_mut(floor).sector = s2;
                    g.p_tick.floor_mut(floor).speed = (FLOORSPEED / 2 as ::core::ffi::c_int) as fixed_t;
                    g.p_tick.floor_mut(floor).texture = s3_floorpic;
                    g.p_tick.floor_mut(floor).newspecial = 0 as ::core::ffi::c_int;
                    g.p_tick.floor_mut(floor).floordestheight = s3_floorheight;
                    floor = P_AddSpecial::<floormove_t>(g, PU_LEVSPEC as ::core::ffi::c_int);
                    s1.get_mut(&mut g.p_setup).specialdata = floor;
                    g.p_tick.floor_mut(floor).type_0 = lowerFloor;
                    g.p_tick.floor_mut(floor).crush = false_0 as boolean;
                    g.p_tick.floor_mut(floor).direction = -(1 as ::core::ffi::c_int);
                    g.p_tick.floor_mut(floor).sector = s1;
                    g.p_tick.floor_mut(floor).speed = (FLOORSPEED / 2 as ::core::ffi::c_int) as fixed_t;
                    g.p_tick.floor_mut(floor).floordestheight = s3_floorheight;
                    break;
                }
            }
        }
    }
    return rtn;
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnSpecials(g: &mut GameState) {
    let mut sector: SectorRef = SectorRef::NONE;
    let mut i: ::core::ffi::c_int = 0;
    if g.g_game.timelimit > 0 as ::core::ffi::c_int && g.g_game.deathmatch != 0 {
        g.p_spec.levelTimer = true_0 as boolean;
        g.p_spec.levelTimeCount = g.g_game.timelimit * 60 as ::core::ffi::c_int * TICRATE;
    } else {
        g.p_spec.levelTimer = false_0 as boolean;
    }
    sector = SectorRef(0);
    i = 0 as ::core::ffi::c_int;
    while i < g.p_setup.numsectors {
        if !(sector.get(&g.p_setup).special == 0) {
            match sector.get(&g.p_setup).special as ::core::ffi::c_int {
                1 => {
                    P_SpawnLightFlash(g, sector);
                }
                2 => {
                    P_SpawnStrobeFlash(g, sector, FASTDARK, 0 as ::core::ffi::c_int);
                }
                3 => {
                    P_SpawnStrobeFlash(g, sector, SLOWDARK, 0 as ::core::ffi::c_int);
                }
                4 => {
                    P_SpawnStrobeFlash(g, sector, FASTDARK, 0 as ::core::ffi::c_int);
                    sector.get_mut(&mut g.p_setup).special = 4 as ::core::ffi::c_short;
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
                    P_SpawnStrobeFlash(g, sector, SLOWDARK, 1 as ::core::ffi::c_int);
                }
                13 => {
                    P_SpawnStrobeFlash(g, sector, FASTDARK, 1 as ::core::ffi::c_int);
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
    g.p_spec.numlinespecials = 0 as ::core::ffi::c_short;
    i = 0 as ::core::ffi::c_int;
    while i < g.p_setup.numlines {
        match (*(g.p_setup.lines.as_ptr() as *mut line_t).offset(i as isize)).special as ::core::ffi::c_int {
            48 => {
                if g.p_spec.numlinespecials as ::core::ffi::c_int >= MAXLINEANIMS {
                    I_Error(g, &::std::format!("Too many scrolling wall linedefs! (Vanilla limit is 64)"));
                }
                g.p_spec.linespeciallist[g.p_spec.numlinespecials as usize] = (g.p_setup.lines.as_ptr() as *mut line_t).offset(i as isize) as *mut line_t;
                g.p_spec.numlinespecials += 1;
            }
            _ => {}
        }
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < MAXCEILINGS {
        g.p_ceilng.activeceilings[i as usize] = SpecialRef::NONE;
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLATS {
        g.p_plats.activeplats[i as usize] = SpecialRef::NONE;
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < MAXBUTTONS {
        ::core::ptr::write_bytes(((&raw mut g.p_switch.buttonlist as *mut button_t).offset(i as isize) as *mut button_t
                as *mut ::core::ffi::c_void) as *mut u8, (0 as ::core::ffi::c_int) as u8, (::core::mem::size_of::<button_t>() as size_t) as usize);
        i += 1;
    }
}

pub struct PSpecState {
    pub animdefs: [animdef_t; 23],
    pub anims: [anim_t; 32],
    pub lastanim: *mut anim_t,
    pub levelTimer: boolean,
    pub levelTimeCount: ::core::ffi::c_int,
    pub numlinespecials: ::core::ffi::c_short,
    pub linespeciallist: [*mut line_t; 64],
}
impl PSpecState {
    pub const fn new() -> Self {
        Self {
            animdefs: unsafe {
    [
        animdef_t {
            istexture: false_0,
            endname: *b"NUKAGE3\0\0",
            startname: *b"NUKAGE1\0\0",
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: false_0,
            endname: *b"FWATER4\0\0",
            startname: *b"FWATER1\0\0",
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: false_0,
            endname: *b"SWATER4\0\0",
            startname: *b"SWATER1\0\0",
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: false_0,
            endname: *b"LAVA4\0\0\0\0",
            startname: *b"LAVA1\0\0\0\0",
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: false_0,
            endname: *b"BLOOD3\0\0\0",
            startname: *b"BLOOD1\0\0\0",
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: false_0,
            endname: *b"RROCK08\0\0",
            startname: *b"RROCK05\0\0",
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: false_0,
            endname: *b"SLIME04\0\0",
            startname: *b"SLIME01\0\0",
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: false_0,
            endname: *b"SLIME08\0\0",
            startname: *b"SLIME05\0\0",
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: false_0,
            endname: *b"SLIME12\0\0",
            startname: *b"SLIME09\0\0",
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: true_0,
            endname: *b"BLODGR4\0\0",
            startname: *b"BLODGR1\0\0",
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: true_0,
            endname: *b"SLADRIP3\0",
            startname: *b"SLADRIP1\0",
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: true_0,
            endname: *b"BLODRIP4\0",
            startname: *b"BLODRIP1\0",
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: true_0,
            endname: *b"FIREWALL\0",
            startname: *b"FIREWALA\0",
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: true_0,
            endname: *b"GSTFONT3\0",
            startname: *b"GSTFONT1\0",
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: true_0,
            endname: *b"FIRELAVA\0",
            startname: *b"FIRELAV3\0",
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: true_0,
            endname: *b"FIREMAG3\0",
            startname: *b"FIREMAG1\0",
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: true_0,
            endname: *b"FIREBLU2\0",
            startname: *b"FIREBLU1\0",
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: true_0,
            endname: *b"ROCKRED3\0",
            startname: *b"ROCKRED1\0",
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: true_0,
            endname: *b"BFALL4\0\0\0",
            startname: *b"BFALL1\0\0\0",
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: true_0,
            endname: *b"SFALL4\0\0\0",
            startname: *b"SFALL1\0\0\0",
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: true_0,
            endname: *b"WFALL4\0\0\0",
            startname: *b"WFALL1\0\0\0",
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: true_0,
            endname: *b"DBRAIN4\0\0",
            startname: *b"DBRAIN1\0\0",
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: -(1 as ::core::ffi::c_int),
            endname: *b"\0\0\0\0\0\0\0\0\0",
            startname: *b"\0\0\0\0\0\0\0\0\0",
            speed: 0 as ::core::ffi::c_int,
        },
    ]
},
            anims: [anim_t {
    istexture: 0,
    picnum: 0,
    basepic: 0,
    numpics: 0,
    speed: 0,
}; 32],
            lastanim: ::core::ptr::null::<anim_t>() as *mut anim_t,
            levelTimer: 0,
            levelTimeCount: 0,
            numlinespecials: 0,
            linespeciallist: [::core::ptr::null::<line_t>() as *mut line_t; 64],
        }
    }
}
