use crate::types::*;
use crate::src::m_random::{P_Random};
use crate::src::p_spec::{P_FindMinSurroundingLight, P_FindSectorFromLineTag, getNextSector};
use crate::src::p_tick::{P_AddThinker};
use crate::src::z_zone::{Z_Malloc};
use crate::src::game::{GameState};
#[no_mangle]
pub unsafe extern "C" fn T_FireFlicker(g: &mut GameState, mut flick: *mut fireflicker_t) {
    let mut amount: ::core::ffi::c_int = 0;
    (*flick).count -= 1;
    if (*flick).count != 0 {
        return;
    }
    amount = (P_Random(g) & 3 as ::core::ffi::c_int) * 16 as ::core::ffi::c_int;
    if (*(*flick).sector).lightlevel as ::core::ffi::c_int - amount < (*flick).minlight {
        (*(*flick).sector).lightlevel = (*flick).minlight as ::core::ffi::c_short;
    } else {
        (*(*flick).sector).lightlevel = ((*flick).maxlight - amount) as ::core::ffi::c_short;
    }
    (*flick).count = 4 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnFireFlicker(g: &mut GameState, mut sector: *mut sector_t) {
    let mut flick: *mut fireflicker_t = ::core::ptr::null_mut::<fireflicker_t>();
    (*sector).special = 0 as ::core::ffi::c_short;
    flick = Z_Malloc(g, 
        ::core::mem::size_of::<fireflicker_t>() as ::core::ffi::c_int,
        PU_LEVSPEC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut fireflicker_t;
    P_AddThinker(g, &raw mut (*flick).thinker);
    (*flick).thinker.function.acp1 = ::core::mem::transmute::<
        Option<unsafe extern "C" fn(&mut GameState, *mut fireflicker_t) -> ()>,
        actionf_p1,
    >(Some(
        T_FireFlicker as unsafe extern "C" fn(&mut GameState, *mut fireflicker_t) -> (),
    ));
    (*flick).sector = sector;
    (*flick).maxlight = (*sector).lightlevel as ::core::ffi::c_int;
    (*flick).minlight =
        P_FindMinSurroundingLight(sector, (*sector).lightlevel as ::core::ffi::c_int)
            + 16 as ::core::ffi::c_int;
    (*flick).count = 4 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn T_LightFlash(g: &mut GameState, mut flash: *mut lightflash_t) {
    (*flash).count -= 1;
    if (*flash).count != 0 {
        return;
    }
    if (*(*flash).sector).lightlevel as ::core::ffi::c_int == (*flash).maxlight {
        (*(*flash).sector).lightlevel = (*flash).minlight as ::core::ffi::c_short;
        (*flash).count = (P_Random(g) & (*flash).mintime) + 1 as ::core::ffi::c_int;
    } else {
        (*(*flash).sector).lightlevel = (*flash).maxlight as ::core::ffi::c_short;
        (*flash).count = (P_Random(g) & (*flash).maxtime) + 1 as ::core::ffi::c_int;
    };
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnLightFlash(g: &mut GameState, mut sector: *mut sector_t) {
    let mut flash: *mut lightflash_t = ::core::ptr::null_mut::<lightflash_t>();
    (*sector).special = 0 as ::core::ffi::c_short;
    flash = Z_Malloc(g, 
        ::core::mem::size_of::<lightflash_t>() as ::core::ffi::c_int,
        PU_LEVSPEC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut lightflash_t;
    P_AddThinker(g, &raw mut (*flash).thinker);
    (*flash).thinker.function.acp1 = ::core::mem::transmute::<
        Option<unsafe extern "C" fn(&mut GameState, *mut lightflash_t) -> ()>,
        actionf_p1,
    >(Some(
        T_LightFlash as unsafe extern "C" fn(&mut GameState, *mut lightflash_t) -> (),
    ));
    (*flash).sector = sector;
    (*flash).maxlight = (*sector).lightlevel as ::core::ffi::c_int;
    (*flash).minlight =
        P_FindMinSurroundingLight(sector, (*sector).lightlevel as ::core::ffi::c_int);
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
    if (*(*flash).sector).lightlevel as ::core::ffi::c_int == (*flash).minlight {
        (*(*flash).sector).lightlevel = (*flash).maxlight as ::core::ffi::c_short;
        (*flash).count = (*flash).brighttime;
    } else {
        (*(*flash).sector).lightlevel = (*flash).minlight as ::core::ffi::c_short;
        (*flash).count = (*flash).darktime;
    };
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnStrobeFlash(g: &mut GameState, 
    mut sector: *mut sector_t,
    mut fastOrSlow: ::core::ffi::c_int,
    mut inSync: ::core::ffi::c_int,
) {
    let mut flash: *mut strobe_t = ::core::ptr::null_mut::<strobe_t>();
    flash = Z_Malloc(g, 
        ::core::mem::size_of::<strobe_t>() as ::core::ffi::c_int,
        PU_LEVSPEC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut strobe_t;
    P_AddThinker(g, &raw mut (*flash).thinker);
    (*flash).sector = sector;
    (*flash).darktime = fastOrSlow;
    (*flash).brighttime = STROBEBRIGHT;
    (*flash).thinker.function.acp1 =
        ::core::mem::transmute::<Option<unsafe extern "C" fn(&mut GameState, *mut strobe_t) -> ()>, actionf_p1>(
            Some(T_StrobeFlash as unsafe extern "C" fn(&mut GameState, *mut strobe_t) -> ()),
        );
    (*flash).maxlight = (*sector).lightlevel as ::core::ffi::c_int;
    (*flash).minlight =
        P_FindMinSurroundingLight(sector, (*sector).lightlevel as ::core::ffi::c_int);
    if (*flash).minlight == (*flash).maxlight {
        (*flash).minlight = 0 as ::core::ffi::c_int;
    }
    (*sector).special = 0 as ::core::ffi::c_short;
    if inSync == 0 {
        (*flash).count = (P_Random(g) & 7 as ::core::ffi::c_int) + 1 as ::core::ffi::c_int;
    } else {
        (*flash).count = 1 as ::core::ffi::c_int;
    };
}
#[no_mangle]
pub unsafe extern "C" fn EV_StartLightStrobing(g: &mut GameState, mut line: *mut line_t) {
    let mut secnum: ::core::ffi::c_int = 0;
    let mut sec: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    secnum = -(1 as ::core::ffi::c_int);
    loop {
        secnum = P_FindSectorFromLineTag(g, line, secnum);
        if !(secnum >= 0 as ::core::ffi::c_int) {
            break;
        }
        sec = g.p_setup.sectors.offset(secnum as isize) as *mut sector_t;
        if !(*sec).specialdata.is_null() {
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
    let mut sector: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut tsec: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut templine: *mut line_t = ::core::ptr::null_mut::<line_t>();
    sector = g.p_setup.sectors;
    j = 0 as ::core::ffi::c_int;
    while j < g.p_setup.numsectors {
        if (*sector).tag as ::core::ffi::c_int == (*line).tag as ::core::ffi::c_int {
            min = (*sector).lightlevel as ::core::ffi::c_int;
            i = 0 as ::core::ffi::c_int;
            while i < (*sector).linecount {
                templine = *(*sector).lines.offset(i as isize) as *mut line_t;
                tsec = getNextSector(templine, sector);
                if !tsec.is_null() {
                    if ((*tsec).lightlevel as ::core::ffi::c_int) < min {
                        min = (*tsec).lightlevel as ::core::ffi::c_int;
                    }
                }
                i += 1;
            }
            (*sector).lightlevel = min as ::core::ffi::c_short;
        }
        j += 1;
        sector = sector.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn EV_LightTurnOn(g: &mut GameState, mut line: *mut line_t, mut bright: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut sector: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut temp: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut templine: *mut line_t = ::core::ptr::null_mut::<line_t>();
    sector = g.p_setup.sectors;
    i = 0 as ::core::ffi::c_int;
    while i < g.p_setup.numsectors {
        if (*sector).tag as ::core::ffi::c_int == (*line).tag as ::core::ffi::c_int {
            if bright == 0 {
                j = 0 as ::core::ffi::c_int;
                while j < (*sector).linecount {
                    templine = *(*sector).lines.offset(j as isize) as *mut line_t;
                    temp = getNextSector(templine, sector);
                    if !temp.is_null() {
                        if (*temp).lightlevel as ::core::ffi::c_int > bright {
                            bright = (*temp).lightlevel as ::core::ffi::c_int;
                        }
                    }
                    j += 1;
                }
            }
            (*sector).lightlevel = bright as ::core::ffi::c_short;
        }
        i += 1;
        sector = sector.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn T_Glow(g: &mut GameState, mut gl: *mut glow_t) {
    match (*gl).direction {
        -1 => {
            (*(*gl).sector).lightlevel = ((*(*gl).sector).lightlevel as ::core::ffi::c_int
                - GLOWSPEED) as ::core::ffi::c_short;
            if (*(*gl).sector).lightlevel as ::core::ffi::c_int <= (*gl).minlight {
                (*(*gl).sector).lightlevel = ((*(*gl).sector).lightlevel as ::core::ffi::c_int
                    + GLOWSPEED)
                    as ::core::ffi::c_short;
                (*gl).direction = 1 as ::core::ffi::c_int;
            }
        }
        1 => {
            (*(*gl).sector).lightlevel = ((*(*gl).sector).lightlevel as ::core::ffi::c_int
                + GLOWSPEED) as ::core::ffi::c_short;
            if (*(*gl).sector).lightlevel as ::core::ffi::c_int >= (*gl).maxlight {
                (*(*gl).sector).lightlevel = ((*(*gl).sector).lightlevel as ::core::ffi::c_int
                    - GLOWSPEED)
                    as ::core::ffi::c_short;
                (*gl).direction = -(1 as ::core::ffi::c_int);
            }
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnGlowingLight(g: &mut GameState, mut sector: *mut sector_t) {
    let mut gl: *mut glow_t = ::core::ptr::null_mut::<glow_t>();
    gl = Z_Malloc(g, 
        ::core::mem::size_of::<glow_t>() as ::core::ffi::c_int,
        PU_LEVSPEC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut glow_t;
    P_AddThinker(g.alias(), &raw mut (*gl).thinker);
    (*gl).sector = sector;
    (*gl).minlight = P_FindMinSurroundingLight(sector, (*sector).lightlevel as ::core::ffi::c_int);
    (*gl).maxlight = (*sector).lightlevel as ::core::ffi::c_int;
    (*gl).thinker.function.acp1 = ::core::mem::transmute::<
        Option<unsafe extern "C" fn(&mut GameState, *mut glow_t) -> ()>,
        actionf_p1,
    >(Some(T_Glow as unsafe extern "C" fn(&mut GameState, *mut glow_t) -> ()));
    (*gl).direction = -(1 as ::core::ffi::c_int);
    (*sector).special = 0 as ::core::ffi::c_short;
}
