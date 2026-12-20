use crate::types::*;
use crate::src::g_game::{G_ExitLevel, G_SecretExitLevel};
use crate::src::i_system::{I_Error};
use crate::src::p_ceilng::{EV_DoCeiling};
use crate::src::p_doors::{EV_DoDoor, EV_DoLockedDoor, EV_VerticalDoor};
use crate::src::p_floor::{EV_BuildStairs, EV_DoFloor};
use crate::src::p_lights::{EV_LightTurnOn};
use crate::src::p_plats::{EV_DoPlat};
use crate::src::p_spec::{EV_DoDonut};
use crate::src::r_data::{R_TextureNumForName};
use crate::src::s_sound::{S_StartSound};
use crate::src::game::{GameState};
#[no_mangle]
pub unsafe extern "C" fn P_InitSwitchList(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    let mut index: ::core::ffi::c_int = 0;
    let mut episode: ::core::ffi::c_int = 0;
    episode = 1 as ::core::ffi::c_int;
    if g.doomstat.gamemode as ::core::ffi::c_uint == registered as ::core::ffi::c_int as ::core::ffi::c_uint
        || g.doomstat.gamemode as ::core::ffi::c_uint == retail as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        episode = 2 as ::core::ffi::c_int;
    } else if g.doomstat.gamemode as ::core::ffi::c_uint
        == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        episode = 3 as ::core::ffi::c_int;
    }
    index = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < MAXSWITCHES {
        if g.p_switch.alphSwitchList[i as usize].episode == 0 {
            g.p_switch.numswitches = index / 2 as ::core::ffi::c_int;
            g.p_switch.switchlist[index as usize] = -(1 as ::core::ffi::c_int);
            break;
        } else {
            if g.p_switch.alphSwitchList[i as usize].episode as ::core::ffi::c_int <= episode {
                let fresh0 = index;
                index = index + 1;
                g.p_switch.switchlist[fresh0 as usize] = R_TextureNumForName(g.alias(), 
                    &raw mut (*(&raw mut g.p_switch.alphSwitchList as *mut switchlist_t).offset(i as isize))
                        .name1 as *mut ::core::ffi::c_char,
                );
                let fresh1 = index;
                index = index + 1;
                g.p_switch.switchlist[fresh1 as usize] = R_TextureNumForName(g.alias(), 
                    &raw mut (*(&raw mut g.p_switch.alphSwitchList as *mut switchlist_t).offset(i as isize))
                        .name2 as *mut ::core::ffi::c_char,
                );
            }
            i += 1;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_StartButton(g: &mut GameState, 
    mut line: *mut line_t,
    mut w: bwhere_e,
    mut texture: ::core::ffi::c_int,
    mut time: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < MAXBUTTONS {
        if g.p_switch.buttonlist[i as usize].btimer != 0 && g.p_switch.buttonlist[i as usize].line == line {
            return;
        }
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < MAXBUTTONS {
        if g.p_switch.buttonlist[i as usize].btimer == 0 {
            g.p_switch.buttonlist[i as usize].line = line;
            g.p_switch.buttonlist[i as usize].where_0 = w;
            g.p_switch.buttonlist[i as usize].btexture = texture;
            g.p_switch.buttonlist[i as usize].btimer = time;
            g.p_switch.buttonlist[i as usize].soundorg = &raw mut (*(*line).frontsector).soundorg;
            return;
        }
        i += 1;
    }
    I_Error(g, 
        b"P_StartButton: no button slots left!\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn P_ChangeSwitchTexture(g: &mut GameState, 
    mut line: *mut line_t,
    mut useAgain: ::core::ffi::c_int,
) {
    let mut texTop: ::core::ffi::c_int = 0;
    let mut texMid: ::core::ffi::c_int = 0;
    let mut texBot: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut sound: ::core::ffi::c_int = 0;
    if useAgain == 0 {
        (*line).special = 0 as ::core::ffi::c_short;
    }
    texTop = (*g.p_setup.sides.offset((*line).sidenum[0 as ::core::ffi::c_int as usize] as isize)).toptexture
        as ::core::ffi::c_int;
    texMid = (*g.p_setup.sides.offset((*line).sidenum[0 as ::core::ffi::c_int as usize] as isize)).midtexture
        as ::core::ffi::c_int;
    texBot = (*g.p_setup.sides.offset((*line).sidenum[0 as ::core::ffi::c_int as usize] as isize))
        .bottomtexture as ::core::ffi::c_int;
    sound = sfx_swtchn as ::core::ffi::c_int;
    if (*line).special as ::core::ffi::c_int == 11 as ::core::ffi::c_int {
        sound = sfx_swtchx as ::core::ffi::c_int;
    }
    i = 0 as ::core::ffi::c_int;
    while i < g.p_switch.numswitches * 2 as ::core::ffi::c_int {
        if g.p_switch.switchlist[i as usize] == texTop {
            S_StartSound(g.alias(), 
                (*(&raw mut g.p_switch.buttonlist as *mut button_t)).soundorg as *mut ::core::ffi::c_void,
                sound,
            );
            (*g.p_setup.sides.offset((*line).sidenum[0 as ::core::ffi::c_int as usize] as isize))
                .toptexture =
                g.p_switch.switchlist[(i ^ 1 as ::core::ffi::c_int) as usize] as ::core::ffi::c_short;
            if useAgain != 0 {
                P_StartButton(g.alias(), line, top, g.p_switch.switchlist[i as usize], BUTTONTIME);
            }
            return;
        } else if g.p_switch.switchlist[i as usize] == texMid {
            S_StartSound(g.alias(), 
                (*(&raw mut g.p_switch.buttonlist as *mut button_t)).soundorg as *mut ::core::ffi::c_void,
                sound,
            );
            (*g.p_setup.sides.offset((*line).sidenum[0 as ::core::ffi::c_int as usize] as isize))
                .midtexture =
                g.p_switch.switchlist[(i ^ 1 as ::core::ffi::c_int) as usize] as ::core::ffi::c_short;
            if useAgain != 0 {
                P_StartButton(g.alias(), line, middle, g.p_switch.switchlist[i as usize], BUTTONTIME);
            }
            return;
        } else if g.p_switch.switchlist[i as usize] == texBot {
            S_StartSound(g.alias(), 
                (*(&raw mut g.p_switch.buttonlist as *mut button_t)).soundorg as *mut ::core::ffi::c_void,
                sound,
            );
            (*g.p_setup.sides.offset((*line).sidenum[0 as ::core::ffi::c_int as usize] as isize))
                .bottomtexture =
                g.p_switch.switchlist[(i ^ 1 as ::core::ffi::c_int) as usize] as ::core::ffi::c_short;
            if useAgain != 0 {
                P_StartButton(g.alias(), line, bottom, g.p_switch.switchlist[i as usize], BUTTONTIME);
            }
            return;
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_UseSpecialLine(g: &mut GameState, 
    mut thing: *mut mobj_t,
    mut line: *mut line_t,
    mut side: ::core::ffi::c_int,
) -> boolean {
    if side != 0 {
        match (*line).special as ::core::ffi::c_int {
            124 => {}
            _ => return false_0 as boolean,
        }
    }
    if (*thing).player.is_null() {
        if (*line).flags as ::core::ffi::c_int & ML_SECRET != 0 {
            return false_0 as boolean;
        }
        let mut current_block_6: u64;
        match (*line).special as ::core::ffi::c_int {
            1 => {
                current_block_6 = 3640593987805443782;
            }
            32 => {
                current_block_6 = 11305664347990019861;
            }
            33 => {
                current_block_6 = 11305664347990019861;
            }
            34 => {
                current_block_6 = 4277766904657099408;
            }
            _ => return false_0 as boolean,
        }
        match current_block_6 {
            11305664347990019861 => {
                current_block_6 = 4277766904657099408;
            }
            _ => {}
        }
        match current_block_6 {
            4277766904657099408 => {}
            _ => {}
        }
    }
    let mut current_block_108: u64;
    match (*line).special as ::core::ffi::c_int {
        1 => {
            current_block_108 = 17936095999271763517;
        }
        26 => {
            current_block_108 = 17936095999271763517;
        }
        27 => {
            current_block_108 = 17897994839440848612;
        }
        28 => {
            current_block_108 = 5392639490290372941;
        }
        31 => {
            current_block_108 = 5377256786615274549;
        }
        32 => {
            current_block_108 = 12979234177089312207;
        }
        33 => {
            current_block_108 = 17438867486747911763;
        }
        34 => {
            current_block_108 = 14862293128807628376;
        }
        117 => {
            current_block_108 = 16152413254227129498;
        }
        118 => {
            current_block_108 = 5685082193716829935;
        }
        7 => {
            if EV_BuildStairs(g, line, build8) != 0 {
                P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        9 => {
            if EV_DoDonut(g, line) != 0 {
                P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        11 => {
            P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            G_ExitLevel(g);
            current_block_108 = 16981061190961355901;
        }
        14 => {
            if EV_DoPlat(g, line, raiseAndChange, 32 as ::core::ffi::c_int) != 0 {
                P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        15 => {
            if EV_DoPlat(g, line, raiseAndChange, 24 as ::core::ffi::c_int) != 0 {
                P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        18 => {
            if EV_DoFloor(g, line, raiseFloorToNearest) != 0 {
                P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        20 => {
            if EV_DoPlat(g, line, raiseToNearestAndChange, 0 as ::core::ffi::c_int) != 0 {
                P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        21 => {
            if EV_DoPlat(g, line, downWaitUpStay, 0 as ::core::ffi::c_int) != 0 {
                P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        23 => {
            if EV_DoFloor(g, line, lowerFloorToLowest) != 0 {
                P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        29 => {
            if EV_DoDoor(g, line, vld_normal) != 0 {
                P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        41 => {
            if EV_DoCeiling(g, line, lowerToFloor) != 0 {
                P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        71 => {
            if EV_DoFloor(g, line, turboLower) != 0 {
                P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        49 => {
            if EV_DoCeiling(g, line, crushAndRaise) != 0 {
                P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        50 => {
            if EV_DoDoor(g, line, vld_close) != 0 {
                P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        51 => {
            P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            G_SecretExitLevel(g);
            current_block_108 = 16981061190961355901;
        }
        55 => {
            if EV_DoFloor(g, line, raiseFloorCrush) != 0 {
                P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        101 => {
            if EV_DoFloor(g, line, raiseFloor) != 0 {
                P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        102 => {
            if EV_DoFloor(g, line, lowerFloor) != 0 {
                P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        103 => {
            if EV_DoDoor(g, line, vld_open) != 0 {
                P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        111 => {
            if EV_DoDoor(g, line, vld_blazeRaise) != 0 {
                P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        112 => {
            if EV_DoDoor(g, line, vld_blazeOpen) != 0 {
                P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        113 => {
            if EV_DoDoor(g, line, vld_blazeClose) != 0 {
                P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        122 => {
            if EV_DoPlat(g, line, blazeDWUS, 0 as ::core::ffi::c_int) != 0 {
                P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        127 => {
            if EV_BuildStairs(g, line, turbo16) != 0 {
                P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        131 => {
            if EV_DoFloor(g, line, raiseFloorTurbo) != 0 {
                P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        133 => {
            current_block_108 = 6701821396040279031;
        }
        135 | 137 => {
            current_block_108 = 6701821396040279031;
        }
        140 => {
            if EV_DoFloor(g, line, raiseFloor512) != 0 {
                P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        42 => {
            if EV_DoDoor(g, line, vld_close) != 0 {
                P_ChangeSwitchTexture(g, line, 1 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        43 => {
            if EV_DoCeiling(g, line, lowerToFloor) != 0 {
                P_ChangeSwitchTexture(g, line, 1 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        45 => {
            if EV_DoFloor(g, line, lowerFloor) != 0 {
                P_ChangeSwitchTexture(g, line, 1 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        60 => {
            if EV_DoFloor(g, line, lowerFloorToLowest) != 0 {
                P_ChangeSwitchTexture(g, line, 1 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        61 => {
            if EV_DoDoor(g, line, vld_open) != 0 {
                P_ChangeSwitchTexture(g, line, 1 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        62 => {
            if EV_DoPlat(g, line, downWaitUpStay, 1 as ::core::ffi::c_int) != 0 {
                P_ChangeSwitchTexture(g, line, 1 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        63 => {
            if EV_DoDoor(g, line, vld_normal) != 0 {
                P_ChangeSwitchTexture(g, line, 1 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        64 => {
            if EV_DoFloor(g, line, raiseFloor) != 0 {
                P_ChangeSwitchTexture(g, line, 1 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        66 => {
            if EV_DoPlat(g, line, raiseAndChange, 24 as ::core::ffi::c_int) != 0 {
                P_ChangeSwitchTexture(g, line, 1 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        67 => {
            if EV_DoPlat(g, line, raiseAndChange, 32 as ::core::ffi::c_int) != 0 {
                P_ChangeSwitchTexture(g, line, 1 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        65 => {
            if EV_DoFloor(g, line, raiseFloorCrush) != 0 {
                P_ChangeSwitchTexture(g, line, 1 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        68 => {
            if EV_DoPlat(g, line, raiseToNearestAndChange, 0 as ::core::ffi::c_int) != 0 {
                P_ChangeSwitchTexture(g, line, 1 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        69 => {
            if EV_DoFloor(g, line, raiseFloorToNearest) != 0 {
                P_ChangeSwitchTexture(g, line, 1 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        70 => {
            if EV_DoFloor(g, line, turboLower) != 0 {
                P_ChangeSwitchTexture(g, line, 1 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        114 => {
            if EV_DoDoor(g, line, vld_blazeRaise) != 0 {
                P_ChangeSwitchTexture(g, line, 1 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        115 => {
            if EV_DoDoor(g, line, vld_blazeOpen) != 0 {
                P_ChangeSwitchTexture(g, line, 1 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        116 => {
            if EV_DoDoor(g, line, vld_blazeClose) != 0 {
                P_ChangeSwitchTexture(g, line, 1 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        123 => {
            if EV_DoPlat(g, line, blazeDWUS, 0 as ::core::ffi::c_int) != 0 {
                P_ChangeSwitchTexture(g, line, 1 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        132 => {
            if EV_DoFloor(g, line, raiseFloorTurbo) != 0 {
                P_ChangeSwitchTexture(g, line, 1 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        99 => {
            current_block_108 = 13435336783582280770;
        }
        134 | 136 => {
            current_block_108 = 13435336783582280770;
        }
        138 => {
            EV_LightTurnOn(g, line, 255 as ::core::ffi::c_int);
            P_ChangeSwitchTexture(g, line, 1 as ::core::ffi::c_int);
            current_block_108 = 16981061190961355901;
        }
        139 => {
            EV_LightTurnOn(g, line, 35 as ::core::ffi::c_int);
            P_ChangeSwitchTexture(g, line, 1 as ::core::ffi::c_int);
            current_block_108 = 16981061190961355901;
        }
        _ => {
            current_block_108 = 16981061190961355901;
        }
    }
    match current_block_108 {
        17936095999271763517 => {
            current_block_108 = 17897994839440848612;
        }
        6701821396040279031 => {
            if EV_DoLockedDoor(g, line, vld_blazeOpen, thing) != 0 {
                P_ChangeSwitchTexture(g, line, 0 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        13435336783582280770 => {
            if EV_DoLockedDoor(g, line, vld_blazeOpen, thing) != 0 {
                P_ChangeSwitchTexture(g, line, 1 as ::core::ffi::c_int);
            }
            current_block_108 = 16981061190961355901;
        }
        _ => {}
    }
    match current_block_108 {
        17897994839440848612 => {
            current_block_108 = 5392639490290372941;
        }
        _ => {}
    }
    match current_block_108 {
        5392639490290372941 => {
            current_block_108 = 5377256786615274549;
        }
        _ => {}
    }
    match current_block_108 {
        5377256786615274549 => {
            current_block_108 = 12979234177089312207;
        }
        _ => {}
    }
    match current_block_108 {
        12979234177089312207 => {
            current_block_108 = 17438867486747911763;
        }
        _ => {}
    }
    match current_block_108 {
        17438867486747911763 => {
            current_block_108 = 14862293128807628376;
        }
        _ => {}
    }
    match current_block_108 {
        14862293128807628376 => {
            current_block_108 = 16152413254227129498;
        }
        _ => {}
    }
    match current_block_108 {
        16152413254227129498 => {
            current_block_108 = 5685082193716829935;
        }
        _ => {}
    }
    match current_block_108 {
        5685082193716829935 => {
            EV_VerticalDoor(g, line, thing);
        }
        _ => {}
    }
    return true_0 as boolean;
}

pub struct PSwitchState {
    pub alphSwitchList: [switchlist_t; 41],
    pub switchlist: [::core::ffi::c_int; 100],
    pub numswitches: ::core::ffi::c_int,
    pub buttonlist: [button_t; 16],
}
impl PSwitchState {
    pub const fn new() -> Self {
        Self {
            alphSwitchList: unsafe {
    [
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1BRCOM\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2BRCOM\0"),
            episode: 1 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1BRN1\0\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2BRN1\0\0"),
            episode: 1 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1BRN2\0\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2BRN2\0\0"),
            episode: 1 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1BRNGN\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2BRNGN\0"),
            episode: 1 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1BROWN\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2BROWN\0"),
            episode: 1 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1COMM\0\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2COMM\0\0"),
            episode: 1 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1COMP\0\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2COMP\0\0"),
            episode: 1 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1DIRT\0\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2DIRT\0\0"),
            episode: 1 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1EXIT\0\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2EXIT\0\0"),
            episode: 1 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1GRAY\0\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2GRAY\0\0"),
            episode: 1 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1GRAY1\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2GRAY1\0"),
            episode: 1 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1METAL\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2METAL\0"),
            episode: 1 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1PIPE\0\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2PIPE\0\0"),
            episode: 1 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1SLAD\0\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2SLAD\0\0"),
            episode: 1 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1STARG\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2STARG\0"),
            episode: 1 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1STON1\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2STON1\0"),
            episode: 1 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1STON2\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2STON2\0"),
            episode: 1 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1STONE\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2STONE\0"),
            episode: 1 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1STRTN\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2STRTN\0"),
            episode: 1 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1BLUE\0\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2BLUE\0\0"),
            episode: 2 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1CMT\0\0\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2CMT\0\0\0"),
            episode: 2 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1GARG\0\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2GARG\0\0"),
            episode: 2 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1GSTON\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2GSTON\0"),
            episode: 2 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1HOT\0\0\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2HOT\0\0\0"),
            episode: 2 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1LION\0\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2LION\0\0"),
            episode: 2 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1SATYR\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2SATYR\0"),
            episode: 2 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1SKIN\0\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2SKIN\0\0"),
            episode: 2 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1VINE\0\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2VINE\0\0"),
            episode: 2 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1WOOD\0\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2WOOD\0\0"),
            episode: 2 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1PANEL\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2PANEL\0"),
            episode: 3 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1ROCK\0\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2ROCK\0\0"),
            episode: 3 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1MET2\0\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2MET2\0\0"),
            episode: 3 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1WDMET\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2WDMET\0"),
            episode: 3 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1BRIK\0\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2BRIK\0\0"),
            episode: 3 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1MOD1\0\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2MOD1\0\0"),
            episode: 3 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1ZIM\0\0\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2ZIM\0\0\0"),
            episode: 3 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1STON6\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2STON6\0"),
            episode: 3 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1TEK\0\0\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2TEK\0\0\0"),
            episode: 3 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1MARB\0\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2MARB\0\0"),
            episode: 3 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW1SKULL\0"),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(*b"SW2SKULL\0"),
            episode: 3 as ::core::ffi::c_short,
        },
        switchlist_t {
            name1: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(
                *b"\0\0\0\0\0\0\0\0\0",
            ),
            name2: ::core::mem::transmute::<[u8; 9], [::core::ffi::c_char; 9]>(
                *b"\0\0\0\0\0\0\0\0\0",
            ),
            episode: 0 as ::core::ffi::c_short,
        },
    ]
},
            switchlist: [0; 100],
            numswitches: 0,
            buttonlist: [button_t {
    line: ::core::ptr::null::<line_t>() as *mut line_t,
    where_0: top,
    btexture: 0,
    btimer: 0,
    soundorg: ::core::ptr::null::<degenmobj_t>() as *mut degenmobj_t,
}; 16],
        }
    }
}
