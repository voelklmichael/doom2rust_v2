use crate::types::SectorRef;
use crate::types::*;
use crate::src::m_random::{P_Random};
use crate::src::p_spec::{P_FindMinSurroundingLight, P_FindSectorFromLineTag, getNextSector};
use crate::src::p_tick::{P_AddSpecial};
use crate::src::game::{GameState};
#[no_mangle]
pub unsafe extern "C" fn T_FireFlicker(g: &mut GameState, mut flick: *mut fireflicker_t) {
    let mut amount: ::core::ffi::c_int = 0;
    (*flick).count -= 1;
    if (*flick).count != 0 {
        return;
    }
    amount = (P_Random(g) & 3 as ::core::ffi::c_int) * 16 as ::core::ffi::c_int;
    if ((*flick).sector).get(&g.p_setup).lightlevel as ::core::ffi::c_int - amount < (*flick).minlight {
        ((*flick).sector).get_mut(&mut g.p_setup).lightlevel = (*flick).minlight as ::core::ffi::c_short;
    } else {
        ((*flick).sector).get_mut(&mut g.p_setup).lightlevel = ((*flick).maxlight - amount) as ::core::ffi::c_short;
    }
    (*flick).count = 4 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnFireFlicker(g: &mut GameState, sector: SectorRef) {
    let mut flick: *mut fireflicker_t = ::core::ptr::null_mut::<fireflicker_t>();
    sector.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
    flick = P_AddSpecial::<fireflicker_t>(g, PU_LEVSPEC as ::core::ffi::c_int);
    (*flick).sector = sector;
    (*flick).maxlight = sector.get(&g.p_setup).lightlevel as ::core::ffi::c_int;
    (*flick).minlight =
        P_FindMinSurroundingLight(g, sector, sector.get(&g.p_setup).lightlevel as ::core::ffi::c_int)
            + 16 as ::core::ffi::c_int;
    (*flick).count = 4 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn T_LightFlash(g: &mut GameState, mut flash: *mut lightflash_t) {
    (*flash).count -= 1;
    if (*flash).count != 0 {
        return;
    }
    if ((*flash).sector).get(&g.p_setup).lightlevel as ::core::ffi::c_int == (*flash).maxlight {
        ((*flash).sector).get_mut(&mut g.p_setup).lightlevel = (*flash).minlight as ::core::ffi::c_short;
        (*flash).count = (P_Random(g) & (*flash).mintime) + 1 as ::core::ffi::c_int;
    } else {
        ((*flash).sector).get_mut(&mut g.p_setup).lightlevel = (*flash).maxlight as ::core::ffi::c_short;
        (*flash).count = (P_Random(g) & (*flash).maxtime) + 1 as ::core::ffi::c_int;
    };
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnLightFlash(g: &mut GameState, sector: SectorRef) {
    let mut flash: *mut lightflash_t = ::core::ptr::null_mut::<lightflash_t>();
    sector.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
    flash = P_AddSpecial::<lightflash_t>(g, PU_LEVSPEC as ::core::ffi::c_int);
    (*flash).sector = sector;
    (*flash).maxlight = sector.get(&g.p_setup).lightlevel as ::core::ffi::c_int;
    (*flash).minlight =
        P_FindMinSurroundingLight(g, sector, sector.get(&g.p_setup).lightlevel as ::core::ffi::c_int);
    (*flash).maxtime = 64 as ::core::ffi::c_int;
    (*flash).mintime = 7 as ::core::ffi::c_int;
    (*flash).count = (P_Random(g) & (*flash).maxtime) + 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn T_StrobeFlash(g: &mut GameState, mut flash: *mut strobe_t) {
    (*flash).count -= 1;
    if (*flash).count != 0 {
        return;
    }
    if ((*flash).sector).get(&g.p_setup).lightlevel as ::core::ffi::c_int == (*flash).minlight {
        ((*flash).sector).get_mut(&mut g.p_setup).lightlevel = (*flash).maxlight as ::core::ffi::c_short;
        (*flash).count = (*flash).brighttime;
    } else {
        ((*flash).sector).get_mut(&mut g.p_setup).lightlevel = (*flash).minlight as ::core::ffi::c_short;
        (*flash).count = (*flash).darktime;
    };
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnStrobeFlash(g: &mut GameState, 
    sector: SectorRef,
    mut fastOrSlow: ::core::ffi::c_int,
    mut inSync: ::core::ffi::c_int,
) {
    let mut flash: *mut strobe_t = ::core::ptr::null_mut::<strobe_t>();
    flash = P_AddSpecial::<strobe_t>(g, PU_LEVSPEC as ::core::ffi::c_int);
    (*flash).sector = sector;
    (*flash).darktime = fastOrSlow;
    (*flash).brighttime = STROBEBRIGHT;
    (*flash).maxlight = sector.get(&g.p_setup).lightlevel as ::core::ffi::c_int;
    (*flash).minlight =
        P_FindMinSurroundingLight(g, sector, sector.get(&g.p_setup).lightlevel as ::core::ffi::c_int);
    if (*flash).minlight == (*flash).maxlight {
        (*flash).minlight = 0 as ::core::ffi::c_int;
    }
    sector.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
    if inSync == 0 {
        (*flash).count = (P_Random(g) & 7 as ::core::ffi::c_int) + 1 as ::core::ffi::c_int;
    } else {
        (*flash).count = 1 as ::core::ffi::c_int;
    };
}
#[no_mangle]
pub unsafe extern "C" fn EV_StartLightStrobing(g: &mut GameState, mut line: *mut line_t) {
    let mut secnum: ::core::ffi::c_int = 0;
    let mut sec: SectorRef = SectorRef::NONE;
    secnum = -(1 as ::core::ffi::c_int);
    loop {
        secnum = P_FindSectorFromLineTag(g, line, secnum);
        if !(secnum >= 0 as ::core::ffi::c_int) {
            break;
        }
        sec = SectorRef(secnum as i64);
        if !sec.get(&g.p_setup).specialdata.is_none() {
            continue;
        }
        P_SpawnStrobeFlash(g, sec, SLOWDARK, 0 as ::core::ffi::c_int);
    }
}
#[no_mangle]
pub unsafe extern "C" fn EV_TurnTagLightsOff(g: &mut GameState, mut line: *mut line_t) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut min: ::core::ffi::c_int = 0;
    let mut sector: SectorRef = SectorRef::NONE;
    let mut tsec: SectorRef = SectorRef::NONE;
    let mut templine: *mut line_t = ::core::ptr::null_mut::<line_t>();
    sector = SectorRef(0);
    j = 0 as ::core::ffi::c_int;
    while j < g.p_setup.numsectors {
        if sector.get(&g.p_setup).tag as ::core::ffi::c_int == (*line).tag as ::core::ffi::c_int {
            min = sector.get(&g.p_setup).lightlevel as ::core::ffi::c_int;
            i = 0 as ::core::ffi::c_int;
            while i < sector.get(&g.p_setup).linecount {
                templine = *sector.get(&g.p_setup).lines.offset(i as isize) as *mut line_t;
                tsec = getNextSector(g, templine, sector);
                if !tsec.is_none() {
                    if (tsec.get(&g.p_setup).lightlevel as ::core::ffi::c_int) < min {
                        min = tsec.get(&g.p_setup).lightlevel as ::core::ffi::c_int;
                    }
                }
                i += 1;
            }
            sector.get_mut(&mut g.p_setup).lightlevel = min as ::core::ffi::c_short;
        }
        j += 1;
        sector = SectorRef(sector.0 + 1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn EV_LightTurnOn(g: &mut GameState, mut line: *mut line_t, mut bright: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut sector: SectorRef = SectorRef::NONE;
    let mut temp: SectorRef = SectorRef::NONE;
    let mut templine: *mut line_t = ::core::ptr::null_mut::<line_t>();
    sector = SectorRef(0);
    i = 0 as ::core::ffi::c_int;
    while i < g.p_setup.numsectors {
        if sector.get(&g.p_setup).tag as ::core::ffi::c_int == (*line).tag as ::core::ffi::c_int {
            if bright == 0 {
                j = 0 as ::core::ffi::c_int;
                while j < sector.get(&g.p_setup).linecount {
                    templine = *sector.get(&g.p_setup).lines.offset(j as isize) as *mut line_t;
                    temp = getNextSector(g, templine, sector);
                    if !temp.is_none() {
                        if temp.get(&g.p_setup).lightlevel as ::core::ffi::c_int > bright {
                            bright = temp.get(&g.p_setup).lightlevel as ::core::ffi::c_int;
                        }
                    }
                    j += 1;
                }
            }
            sector.get_mut(&mut g.p_setup).lightlevel = bright as ::core::ffi::c_short;
        }
        i += 1;
        sector = SectorRef(sector.0 + 1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn T_Glow(g: &mut GameState, mut gl: *mut glow_t) {
    match (*gl).direction {
        -1 => {
            ((*gl).sector).get_mut(&mut g.p_setup).lightlevel = (((*gl).sector).get(&g.p_setup).lightlevel as ::core::ffi::c_int
                - GLOWSPEED) as ::core::ffi::c_short;
            if ((*gl).sector).get(&g.p_setup).lightlevel as ::core::ffi::c_int <= (*gl).minlight {
                ((*gl).sector).get_mut(&mut g.p_setup).lightlevel = (((*gl).sector).get(&g.p_setup).lightlevel as ::core::ffi::c_int
                    + GLOWSPEED)
                    as ::core::ffi::c_short;
                (*gl).direction = 1 as ::core::ffi::c_int;
            }
        }
        1 => {
            ((*gl).sector).get_mut(&mut g.p_setup).lightlevel = (((*gl).sector).get(&g.p_setup).lightlevel as ::core::ffi::c_int
                + GLOWSPEED) as ::core::ffi::c_short;
            if ((*gl).sector).get(&g.p_setup).lightlevel as ::core::ffi::c_int >= (*gl).maxlight {
                ((*gl).sector).get_mut(&mut g.p_setup).lightlevel = (((*gl).sector).get(&g.p_setup).lightlevel as ::core::ffi::c_int
                    - GLOWSPEED)
                    as ::core::ffi::c_short;
                (*gl).direction = -(1 as ::core::ffi::c_int);
            }
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnGlowingLight(g: &mut GameState, sector: SectorRef) {
    let mut gl: *mut glow_t = ::core::ptr::null_mut::<glow_t>();
    gl = P_AddSpecial::<glow_t>(g, PU_LEVSPEC as ::core::ffi::c_int);
    (*gl).sector = sector;
    (*gl).minlight = P_FindMinSurroundingLight(g, sector, sector.get(&g.p_setup).lightlevel as ::core::ffi::c_int);
    (*gl).maxlight = sector.get(&g.p_setup).lightlevel as ::core::ffi::c_int;
    (*gl).direction = -(1 as ::core::ffi::c_int);
    sector.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
}
