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
use crate::src::p_tick::{P_AddThinker};
use crate::src::r_data::{R_CheckTextureNumForName, R_FlatNumForName, R_TextureNumForName};
use crate::src::s_sound::{S_StartSound};
use crate::src::w_wad::{W_CheckNumForName};
use crate::src::z_zone::{Z_Malloc};
use crate::types::{
    CF_GODMODE,
    DONUT_FLOORHEIGHT_DEFAULT,
    DONUT_FLOORPIC_DEFAULT,
    FASTDARK,
    FILE,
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
    actionf_p1,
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
extern "C" {
    static mut stderr: *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
}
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
            if R_CheckTextureNumForName(g, startname) == -(1 as ::core::ffi::c_int) {
                current_block_13 = 12237857397564741460;
            } else {
                (*g.p_spec.lastanim).picnum = R_TextureNumForName(g, endname);
                (*g.p_spec.lastanim).basepic = R_TextureNumForName(g, startname);
                current_block_13 = 11650488183268122163;
            }
        } else if W_CheckNumForName(g, startname) == -(1 as ::core::ffi::c_int) {
            current_block_13 = 12237857397564741460;
        } else {
            (*g.p_spec.lastanim).picnum = R_FlatNumForName(g, endname);
            (*g.p_spec.lastanim).basepic = R_FlatNumForName(g, startname);
            current_block_13 = 11650488183268122163;
        }
        match current_block_13 {
            11650488183268122163 => {
                (*g.p_spec.lastanim).istexture = g.p_spec.animdefs[i as usize].istexture as boolean;
                (*g.p_spec.lastanim).numpics =
                    (*g.p_spec.lastanim).picnum - (*g.p_spec.lastanim).basepic + 1 as ::core::ffi::c_int;
                if (*g.p_spec.lastanim).numpics < 2 as ::core::ffi::c_int {
                    I_Error(g, 
                        b"P_InitPicAnims: bad cycle from %s to %s\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        startname,
                        endname,
                    );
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
    return g.p_setup.sides.offset(
        *(&raw mut (**(*g.p_setup.sectors.offset(currentSector as isize))
            .lines
            .offset(line as isize))
        .sidenum as *mut ::core::ffi::c_short)
            .offset(side as isize) as isize,
    ) as *mut side_t;
}
#[no_mangle]
pub unsafe extern "C" fn getSector(g: &mut GameState, 
    mut currentSector: ::core::ffi::c_int,
    mut line: ::core::ffi::c_int,
    mut side: ::core::ffi::c_int,
) -> *mut sector_t {
    return (*g.p_setup.sides.offset(
        (**(*g.p_setup.sectors.offset(currentSector as isize))
            .lines
            .offset(line as isize))
        .sidenum[side as usize] as isize,
    ))
    .sector;
}
#[no_mangle]
pub unsafe extern "C" fn twoSided(g: &mut GameState, 
    mut sector: ::core::ffi::c_int,
    mut line: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    return (**(*g.p_setup.sectors.offset(sector as isize))
        .lines
        .offset(line as isize))
    .flags as ::core::ffi::c_int
        & ML_TWOSIDED;
}
#[no_mangle]
pub unsafe extern "C" fn getNextSector(
    mut line: *mut line_t,
    mut sec: *mut sector_t,
) -> *mut sector_t {
    if (*line).flags as ::core::ffi::c_int & ML_TWOSIDED == 0 {
        return ::core::ptr::null_mut::<sector_t>();
    }
    if (*line).frontsector == sec {
        return (*line).backsector;
    }
    return (*line).frontsector;
}
#[no_mangle]
pub unsafe extern "C" fn P_FindLowestFloorSurrounding(mut sec: *mut sector_t) -> fixed_t {
    let mut i: ::core::ffi::c_int = 0;
    let mut check: *mut line_t = ::core::ptr::null_mut::<line_t>();
    let mut other: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut floor: fixed_t = (*sec).floorheight;
    i = 0 as ::core::ffi::c_int;
    while i < (*sec).linecount {
        check = *(*sec).lines.offset(i as isize) as *mut line_t;
        other = getNextSector(check, sec);
        if !other.is_null() {
            if (*other).floorheight < floor {
                floor = (*other).floorheight;
            }
        }
        i += 1;
    }
    return floor;
}
#[no_mangle]
pub unsafe extern "C" fn P_FindHighestFloorSurrounding(mut sec: *mut sector_t) -> fixed_t {
    let mut i: ::core::ffi::c_int = 0;
    let mut check: *mut line_t = ::core::ptr::null_mut::<line_t>();
    let mut other: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut floor: fixed_t = -(500 as fixed_t) * FRACUNIT;
    i = 0 as ::core::ffi::c_int;
    while i < (*sec).linecount {
        check = *(*sec).lines.offset(i as isize) as *mut line_t;
        other = getNextSector(check, sec);
        if !other.is_null() {
            if (*other).floorheight > floor {
                floor = (*other).floorheight;
            }
        }
        i += 1;
    }
    return floor;
}
#[no_mangle]
pub unsafe extern "C" fn P_FindNextHighestFloor(g: &mut GameState, 
    mut sec: *mut sector_t,
    mut currentheight: ::core::ffi::c_int,
) -> fixed_t {
    let mut i: ::core::ffi::c_int = 0;
    let mut h: ::core::ffi::c_int = 0;
    let mut min: ::core::ffi::c_int = 0;
    let mut check: *mut line_t = ::core::ptr::null_mut::<line_t>();
    let mut other: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut height: fixed_t = currentheight as fixed_t;
    let mut heightlist: [fixed_t; 22] = [0; 22];
    i = 0 as ::core::ffi::c_int;
    h = 0 as ::core::ffi::c_int;
    while i < (*sec).linecount {
        check = *(*sec).lines.offset(i as isize) as *mut line_t;
        other = getNextSector(check, sec);
        if !other.is_null() {
            if (*other).floorheight > height {
                if h == MAX_ADJOINING_SECTORS + 1 as ::core::ffi::c_int {
                    height = (*other).floorheight;
                } else if h == MAX_ADJOINING_SECTORS + 2 as ::core::ffi::c_int {
                    I_Error(g, 
                        b"Sector with more than 22 adjoining sectors. Vanilla will crash here\0"
                            as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                    );
                }
                let fresh1 = h;
                h = h + 1;
                heightlist[fresh1 as usize] = (*other).floorheight;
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
pub unsafe extern "C" fn P_FindLowestCeilingSurrounding(mut sec: *mut sector_t) -> fixed_t {
    let mut i: ::core::ffi::c_int = 0;
    let mut check: *mut line_t = ::core::ptr::null_mut::<line_t>();
    let mut other: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut height: fixed_t = INT_MAX;
    i = 0 as ::core::ffi::c_int;
    while i < (*sec).linecount {
        check = *(*sec).lines.offset(i as isize) as *mut line_t;
        other = getNextSector(check, sec);
        if !other.is_null() {
            if (*other).ceilingheight < height {
                height = (*other).ceilingheight;
            }
        }
        i += 1;
    }
    return height;
}
#[no_mangle]
pub unsafe extern "C" fn P_FindHighestCeilingSurrounding(mut sec: *mut sector_t) -> fixed_t {
    let mut i: ::core::ffi::c_int = 0;
    let mut check: *mut line_t = ::core::ptr::null_mut::<line_t>();
    let mut other: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut height: fixed_t = 0 as fixed_t;
    i = 0 as ::core::ffi::c_int;
    while i < (*sec).linecount {
        check = *(*sec).lines.offset(i as isize) as *mut line_t;
        other = getNextSector(check, sec);
        if !other.is_null() {
            if (*other).ceilingheight > height {
                height = (*other).ceilingheight;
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
        if (*g.p_setup.sectors.offset(i as isize)).tag as ::core::ffi::c_int
            == (*line).tag as ::core::ffi::c_int
        {
            return i;
        }
        i += 1;
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn P_FindMinSurroundingLight(
    mut sector: *mut sector_t,
    mut max: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut min: ::core::ffi::c_int = 0;
    let mut line: *mut line_t = ::core::ptr::null_mut::<line_t>();
    let mut check: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    min = max;
    i = 0 as ::core::ffi::c_int;
    while i < (*sector).linecount {
        line = *(*sector).lines.offset(i as isize) as *mut line_t;
        check = getNextSector(line, sector);
        if !check.is_null() {
            if ((*check).lightlevel as ::core::ffi::c_int) < min {
                min = (*check).lightlevel as ::core::ffi::c_int;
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
    mut thing: *mut mobj_t,
) {
    let mut line: *mut line_t = ::core::ptr::null_mut::<line_t>();
    let mut ok: ::core::ffi::c_int = 0;
    line = g.p_setup.lines.offset(linenum as isize) as *mut line_t;
    if (*thing).player.is_null() {
        match (*thing).type_0 as ::core::ffi::c_uint {
            33 | 34 | 35 | 31 | 32 | 16 => return,
            _ => {}
        }
        ok = 0 as ::core::ffi::c_int;
        match (*line).special as ::core::ffi::c_int {
            39 | 97 | 125 | 126 | 4 | 10 | 88 => {
                ok = 1 as ::core::ffi::c_int;
            }
            _ => {}
        }
        if ok == 0 {
            return;
        }
    }
    match (*line).special as ::core::ffi::c_int {
        2 => {
            EV_DoDoor(g, line, vld_open);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        3 => {
            EV_DoDoor(g, line, vld_close);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        4 => {
            EV_DoDoor(g, line, vld_normal);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        5 => {
            EV_DoFloor(g, line, raiseFloor);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        6 => {
            EV_DoCeiling(g, line, fastCrushAndRaise);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        8 => {
            EV_BuildStairs(g, line, build8);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        10 => {
            EV_DoPlat(g, line, downWaitUpStay, 0 as ::core::ffi::c_int);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        12 => {
            EV_LightTurnOn(g, line, 0 as ::core::ffi::c_int);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        13 => {
            EV_LightTurnOn(g, line, 255 as ::core::ffi::c_int);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        16 => {
            EV_DoDoor(g, line, vld_close30ThenOpen);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        17 => {
            EV_StartLightStrobing(g, line);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        19 => {
            EV_DoFloor(g, line, lowerFloor);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        22 => {
            EV_DoPlat(g, line, raiseToNearestAndChange, 0 as ::core::ffi::c_int);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        25 => {
            EV_DoCeiling(g, line, crushAndRaise);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        30 => {
            EV_DoFloor(g, line, raiseToTexture);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        35 => {
            EV_LightTurnOn(g, line, 35 as ::core::ffi::c_int);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        36 => {
            EV_DoFloor(g, line, turboLower);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        37 => {
            EV_DoFloor(g, line, lowerAndChange);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        38 => {
            EV_DoFloor(g, line, lowerFloorToLowest);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        39 => {
            EV_Teleport(g, line, side, thing);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        40 => {
            EV_DoCeiling(g, line, raiseToHighest);
            EV_DoFloor(g, line, lowerFloorToLowest);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        44 => {
            EV_DoCeiling(g, line, lowerAndCrush);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        52 => {
            G_ExitLevel(g);
        }
        53 => {
            EV_DoPlat(g, line, perpetualRaise, 0 as ::core::ffi::c_int);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        54 => {
            EV_StopPlat(g, line);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        56 => {
            EV_DoFloor(g, line, raiseFloorCrush);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        57 => {
            EV_CeilingCrushStop(g, line);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        58 => {
            EV_DoFloor(g, line, raiseFloor24);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        59 => {
            EV_DoFloor(g, line, raiseFloor24AndChange);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        104 => {
            EV_TurnTagLightsOff(g, line);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        108 => {
            EV_DoDoor(g, line, vld_blazeRaise);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        109 => {
            EV_DoDoor(g, line, vld_blazeOpen);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        100 => {
            EV_BuildStairs(g, line, turbo16);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        110 => {
            EV_DoDoor(g, line, vld_blazeClose);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        119 => {
            EV_DoFloor(g, line, raiseFloorToNearest);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        121 => {
            EV_DoPlat(g, line, blazeDWUS, 0 as ::core::ffi::c_int);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        124 => {
            G_SecretExitLevel(g);
        }
        125 => {
            if (*thing).player.is_null() {
                EV_Teleport(g, line, side, thing);
                (*line).special = 0 as ::core::ffi::c_short;
            }
        }
        130 => {
            EV_DoFloor(g, line, raiseFloorTurbo);
            (*line).special = 0 as ::core::ffi::c_short;
        }
        141 => {
            EV_DoCeiling(g, line, silentCrushAndRaise);
            (*line).special = 0 as ::core::ffi::c_short;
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
            EV_LightTurnOn(g, line, 35 as ::core::ffi::c_int);
        }
        80 => {
            EV_LightTurnOn(g, line, 0 as ::core::ffi::c_int);
        }
        81 => {
            EV_LightTurnOn(g, line, 255 as ::core::ffi::c_int);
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
            EV_DoPlat(g, line, perpetualRaise, 0 as ::core::ffi::c_int);
        }
        88 => {
            EV_DoPlat(g, line, downWaitUpStay, 0 as ::core::ffi::c_int);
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
            EV_DoPlat(g, line, raiseToNearestAndChange, 0 as ::core::ffi::c_int);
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
            EV_DoPlat(g, line, blazeDWUS, 0 as ::core::ffi::c_int);
        }
        126 => {
            if (*thing).player.is_null() {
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
#[no_mangle]
pub unsafe extern "C" fn P_ShootSpecialLine(g: &mut GameState, mut thing: *mut mobj_t, mut line: *mut line_t) {
    let mut ok: ::core::ffi::c_int = 0;
    if (*thing).player.is_null() {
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
pub unsafe extern "C" fn P_PlayerInSpecialSector(g: &mut GameState, mut player: *mut player_t) {
    let mut sector: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    sector = (*(*(*player).mo).subsector).sector;
    if (*(*player).mo).z != (*sector).floorheight {
        return;
    }
    match (*sector).special as ::core::ffi::c_int {
        5 => {
            if (*player).powers[pw_ironfeet as ::core::ffi::c_int as usize] == 0 {
                if g.p_tick.leveltime & 0x1f as ::core::ffi::c_int == 0 {
                    P_DamageMobj(g, 
                        (*player).mo,
                        ::core::ptr::null_mut::<mobj_t>(),
                        ::core::ptr::null_mut::<mobj_t>(),
                        10 as ::core::ffi::c_int,
                    );
                }
            }
        }
        7 => {
            if (*player).powers[pw_ironfeet as ::core::ffi::c_int as usize] == 0 {
                if g.p_tick.leveltime & 0x1f as ::core::ffi::c_int == 0 {
                    P_DamageMobj(g, 
                        (*player).mo,
                        ::core::ptr::null_mut::<mobj_t>(),
                        ::core::ptr::null_mut::<mobj_t>(),
                        5 as ::core::ffi::c_int,
                    );
                }
            }
        }
        16 | 4 => {
            if (*player).powers[pw_ironfeet as ::core::ffi::c_int as usize] == 0
                || P_Random(g) < 5 as ::core::ffi::c_int
            {
                if g.p_tick.leveltime & 0x1f as ::core::ffi::c_int == 0 {
                    P_DamageMobj(g, 
                        (*player).mo,
                        ::core::ptr::null_mut::<mobj_t>(),
                        ::core::ptr::null_mut::<mobj_t>(),
                        20 as ::core::ffi::c_int,
                    );
                }
            }
        }
        9 => {
            (*player).secretcount += 1;
            (*sector).special = 0 as ::core::ffi::c_short;
        }
        11 => {
            (*player).cheats &= !(CF_GODMODE as ::core::ffi::c_int);
            if g.p_tick.leveltime & 0x1f as ::core::ffi::c_int == 0 {
                P_DamageMobj(g, 
                    (*player).mo,
                    ::core::ptr::null_mut::<mobj_t>(),
                    ::core::ptr::null_mut::<mobj_t>(),
                    20 as ::core::ffi::c_int,
                );
            }
            if (*player).health <= 10 as ::core::ffi::c_int {
                G_ExitLevel(g);
            }
        }
        _ => {
            I_Error(g, 
                b"P_PlayerInSpecialSector: unknown special %i\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                (*sector).special as ::core::ffi::c_int,
            );
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn P_UpdateSpecials(g: &mut GameState) {
    let mut anim: *mut anim_t = ::core::ptr::null_mut::<anim_t>();
    let mut pic: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut line: *mut line_t = ::core::ptr::null_mut::<line_t>();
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
                *g.r_data.texturetranslation.offset(i as isize) = pic;
            } else {
                *g.r_data.flattranslation.offset(i as isize) = pic;
            }
            i += 1;
        }
        anim = anim.offset(1);
    }
    i = 0 as ::core::ffi::c_int;
    while i < g.p_spec.numlinespecials as ::core::ffi::c_int {
        line = g.p_spec.linespeciallist[i as usize];
        match (*line).special as ::core::ffi::c_int {
            48 => {
                let ref mut fresh0 = (*g.p_setup.sides
                    .offset((*line).sidenum[0 as ::core::ffi::c_int as usize] as isize))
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
                        (*g.p_setup.sides.offset(
                            (*g.p_switch.buttonlist[i as usize].line).sidenum[0 as ::core::ffi::c_int as usize]
                                as isize,
                        ))
                        .toptexture = g.p_switch.buttonlist[i as usize].btexture as ::core::ffi::c_short;
                    }
                    1 => {
                        (*g.p_setup.sides.offset(
                            (*g.p_switch.buttonlist[i as usize].line).sidenum[0 as ::core::ffi::c_int as usize]
                                as isize,
                        ))
                        .midtexture = g.p_switch.buttonlist[i as usize].btexture as ::core::ffi::c_short;
                    }
                    2 => {
                        (*g.p_setup.sides.offset(
                            (*g.p_switch.buttonlist[i as usize].line).sidenum[0 as ::core::ffi::c_int as usize]
                                as isize,
                        ))
                        .bottomtexture = g.p_switch.buttonlist[i as usize].btexture as ::core::ffi::c_short;
                    }
                    _ => {}
                }
                S_StartSound(g.alias(), 
                    &raw mut (*(&raw mut g.p_switch.buttonlist as *mut button_t).offset(i as isize)).soundorg
                        as *mut ::core::ffi::c_void,
                    sfx_swtchn as ::core::ffi::c_int,
                );
                memset(
                    (&raw mut g.p_switch.buttonlist as *mut button_t).offset(i as isize) as *mut button_t
                        as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    ::core::mem::size_of::<button_t>() as size_t,
                );
            }
        }
        i += 1;
    }
}
unsafe extern "C" fn DonutOverrun(g: &mut GameState, 
    mut s3_floorheight: *mut fixed_t,
    mut s3_floorpic: *mut ::core::ffi::c_short,
    mut line: *mut line_t,
    mut pillar_sector: *mut sector_t,
) {
    static mut first: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    static mut tmp_s3_floorheight: ::core::ffi::c_int = 0;
    static mut tmp_s3_floorpic: ::core::ffi::c_int = 0;
    if first != 0 {
        let mut p: ::core::ffi::c_int = 0;
        first = 0 as ::core::ffi::c_int;
        tmp_s3_floorheight = DONUT_FLOORHEIGHT_DEFAULT;
        tmp_s3_floorpic = DONUT_FLOORPIC_DEFAULT;
        p = M_CheckParmWithArgs(g, 
            b"-donut\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            2 as ::core::ffi::c_int,
        );
        if p > 0 as ::core::ffi::c_int {
            M_StrToInt(
                *g.m_argv.myargv.offset((p + 1 as ::core::ffi::c_int) as isize),
                &raw mut tmp_s3_floorheight,
            );
            M_StrToInt(
                *g.m_argv.myargv.offset((p + 2 as ::core::ffi::c_int) as isize),
                &raw mut tmp_s3_floorpic,
            );
            if tmp_s3_floorpic >= g.r_data.numflats {
                fprintf(
                    stderr,
                    b"DonutOverrun: The second parameter for \"-donut\" switch should be greater than 0 and less than number of flats (%d). Using default value (%d) instead. \n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    g.r_data.numflats,
                    DONUT_FLOORPIC_DEFAULT,
                );
                tmp_s3_floorpic = DONUT_FLOORPIC_DEFAULT;
            }
        }
    }
    *s3_floorheight = tmp_s3_floorheight;
    *s3_floorpic = tmp_s3_floorpic as ::core::ffi::c_short;
}
#[no_mangle]
pub unsafe extern "C" fn EV_DoDonut(g: &mut GameState, mut line: *mut line_t) -> ::core::ffi::c_int {
    let mut s1: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut s2: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut s3: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut secnum: ::core::ffi::c_int = 0;
    let mut rtn: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut floor: *mut floormove_t = ::core::ptr::null_mut::<floormove_t>();
    let mut s3_floorheight: fixed_t = 0;
    let mut s3_floorpic: ::core::ffi::c_short = 0;
    secnum = -(1 as ::core::ffi::c_int);
    rtn = 0 as ::core::ffi::c_int;
    loop {
        secnum = P_FindSectorFromLineTag(g, line, secnum);
        if !(secnum >= 0 as ::core::ffi::c_int) {
            break;
        }
        s1 = g.p_setup.sectors.offset(secnum as isize) as *mut sector_t;
        if !(*s1).specialdata.is_null() {
            continue;
        }
        rtn = 1 as ::core::ffi::c_int;
        s2 = getNextSector(
            *(*s1).lines.offset(0 as ::core::ffi::c_int as isize) as *mut line_t,
            s1,
        );
        if s2.is_null() {
            fprintf(
                stderr,
                b"EV_DoDonut: linedef had no second sidedef! Unexpected behavior may occur in Vanilla Doom. \n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            break;
        } else {
            i = 0 as ::core::ffi::c_int;
            while i < (*s2).linecount {
                s3 = (**(*s2).lines.offset(i as isize)).backsector;
                if s3 == s1 {
                    i += 1;
                } else {
                    if s3.is_null() {
                        fprintf(
                            stderr,
                            b"EV_DoDonut: WARNING: emulating buffer overrun due to NULL back sector. Unexpected behavior may occur in Vanilla Doom.\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        DonutOverrun(g, &raw mut s3_floorheight, &raw mut s3_floorpic, line, s1);
                    } else {
                        s3_floorheight = (*s3).floorheight;
                        s3_floorpic = (*s3).floorpic;
                    }
                    floor = Z_Malloc(g, 
                        ::core::mem::size_of::<floormove_t>() as ::core::ffi::c_int,
                        PU_LEVSPEC as ::core::ffi::c_int,
                        ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    ) as *mut floormove_t;
                    P_AddThinker(g, &raw mut (*floor).thinker);
                    (*s2).specialdata = floor as *mut ::core::ffi::c_void;
                    (*floor).thinker.function.acp1 = ::core::mem::transmute::<
                        Option<unsafe extern "C" fn(&mut GameState, *mut floormove_t) -> ()>,
                        actionf_p1,
                    >(Some(
                        T_MoveFloor as unsafe extern "C" fn(&mut GameState, *mut floormove_t) -> (),
                    ));
                    (*floor).type_0 = donutRaise;
                    (*floor).crush = false_0 as boolean;
                    (*floor).direction = 1 as ::core::ffi::c_int;
                    (*floor).sector = s2;
                    (*floor).speed = (FLOORSPEED / 2 as ::core::ffi::c_int) as fixed_t;
                    (*floor).texture = s3_floorpic;
                    (*floor).newspecial = 0 as ::core::ffi::c_int;
                    (*floor).floordestheight = s3_floorheight;
                    floor = Z_Malloc(g, 
                        ::core::mem::size_of::<floormove_t>() as ::core::ffi::c_int,
                        PU_LEVSPEC as ::core::ffi::c_int,
                        ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    ) as *mut floormove_t;
                    P_AddThinker(g, &raw mut (*floor).thinker);
                    (*s1).specialdata = floor as *mut ::core::ffi::c_void;
                    (*floor).thinker.function.acp1 = ::core::mem::transmute::<
                        Option<unsafe extern "C" fn(&mut GameState, *mut floormove_t) -> ()>,
                        actionf_p1,
                    >(Some(
                        T_MoveFloor as unsafe extern "C" fn(&mut GameState, *mut floormove_t) -> (),
                    ));
                    (*floor).type_0 = lowerFloor;
                    (*floor).crush = false_0 as boolean;
                    (*floor).direction = -(1 as ::core::ffi::c_int);
                    (*floor).sector = s1;
                    (*floor).speed = (FLOORSPEED / 2 as ::core::ffi::c_int) as fixed_t;
                    (*floor).floordestheight = s3_floorheight;
                    break;
                }
            }
        }
    }
    return rtn;
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnSpecials(g: &mut GameState) {
    let mut sector: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut i: ::core::ffi::c_int = 0;
    if g.g_game.timelimit > 0 as ::core::ffi::c_int && g.g_game.deathmatch != 0 {
        g.p_spec.levelTimer = true_0 as boolean;
        g.p_spec.levelTimeCount = g.g_game.timelimit * 60 as ::core::ffi::c_int * TICRATE;
    } else {
        g.p_spec.levelTimer = false_0 as boolean;
    }
    sector = g.p_setup.sectors;
    i = 0 as ::core::ffi::c_int;
    while i < g.p_setup.numsectors {
        if !((*sector).special == 0) {
            match (*sector).special as ::core::ffi::c_int {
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
                    (*sector).special = 4 as ::core::ffi::c_short;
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
        sector = sector.offset(1);
    }
    g.p_spec.numlinespecials = 0 as ::core::ffi::c_short;
    i = 0 as ::core::ffi::c_int;
    while i < g.p_setup.numlines {
        match (*g.p_setup.lines.offset(i as isize)).special as ::core::ffi::c_int {
            48 => {
                if g.p_spec.numlinespecials as ::core::ffi::c_int >= MAXLINEANIMS {
                    I_Error(g, 
                        b"Too many scrolling wall linedefs! (Vanilla limit is 64)\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                    );
                }
                g.p_spec.linespeciallist[g.p_spec.numlinespecials as usize] = g.p_setup.lines.offset(i as isize) as *mut line_t;
                g.p_spec.numlinespecials += 1;
            }
            _ => {}
        }
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < MAXCEILINGS {
        g.p_ceilng.activeceilings[i as usize] = ::core::ptr::null_mut::<ceiling_t>();
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLATS {
        g.p_plats.activeplats[i as usize] = ::core::ptr::null_mut::<plat_t>();
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < MAXBUTTONS {
        memset(
            (&raw mut g.p_switch.buttonlist as *mut button_t).offset(i as isize) as *mut button_t
                as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<button_t>() as size_t,
        );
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
            endname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"NUKAGE3\0\0"),
            startname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"NUKAGE1\0\0"),
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: false_0,
            endname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"FWATER4\0\0"),
            startname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"FWATER1\0\0"),
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: false_0,
            endname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SWATER4\0\0"),
            startname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SWATER1\0\0"),
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: false_0,
            endname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"LAVA4\0\0\0\0"),
            startname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(
                *b"LAVA1\0\0\0\0",
            ),
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: false_0,
            endname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"BLOOD3\0\0\0"),
            startname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(
                *b"BLOOD1\0\0\0",
            ),
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: false_0,
            endname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"RROCK08\0\0"),
            startname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"RROCK05\0\0"),
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: false_0,
            endname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SLIME04\0\0"),
            startname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SLIME01\0\0"),
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: false_0,
            endname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SLIME08\0\0"),
            startname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SLIME05\0\0"),
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: false_0,
            endname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SLIME12\0\0"),
            startname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SLIME09\0\0"),
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: true_0,
            endname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"BLODGR4\0\0"),
            startname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"BLODGR1\0\0"),
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: true_0,
            endname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SLADRIP3\0"),
            startname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SLADRIP1\0"),
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: true_0,
            endname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"BLODRIP4\0"),
            startname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"BLODRIP1\0"),
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: true_0,
            endname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"FIREWALL\0"),
            startname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"FIREWALA\0"),
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: true_0,
            endname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"GSTFONT3\0"),
            startname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"GSTFONT1\0"),
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: true_0,
            endname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"FIRELAVA\0"),
            startname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"FIRELAV3\0"),
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: true_0,
            endname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"FIREMAG3\0"),
            startname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"FIREMAG1\0"),
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: true_0,
            endname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"FIREBLU2\0"),
            startname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"FIREBLU1\0"),
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: true_0,
            endname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"ROCKRED3\0"),
            startname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"ROCKRED1\0"),
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: true_0,
            endname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"BFALL4\0\0\0"),
            startname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(
                *b"BFALL1\0\0\0",
            ),
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: true_0,
            endname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SFALL4\0\0\0"),
            startname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(
                *b"SFALL1\0\0\0",
            ),
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: true_0,
            endname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"WFALL4\0\0\0"),
            startname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(
                *b"WFALL1\0\0\0",
            ),
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: true_0,
            endname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"DBRAIN4\0\0"),
            startname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"DBRAIN1\0\0"),
            speed: 8 as ::core::ffi::c_int,
        },
        animdef_t {
            istexture: -(1 as ::core::ffi::c_int),
            endname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(
                *b"\0\0\0\0\0\0\0\0\0",
            ),
            startname: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(
                *b"\0\0\0\0\0\0\0\0\0",
            ),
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
