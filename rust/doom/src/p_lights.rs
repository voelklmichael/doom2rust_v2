use crate::types::*;
extern "C" {
    fn Z_Malloc(
        size: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
        ptr: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn P_Random() -> ::core::ffi::c_int;
    static mut numsectors: ::core::ffi::c_int;
    static mut sectors: *mut sector_t;
    fn P_AddThinker(thinker: *mut thinker_t);
    fn P_FindSectorFromLineTag(line: *mut line_t, start: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn P_FindMinSurroundingLight(
        sector: *mut sector_t,
        max: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn getNextSector(line: *mut line_t, sec: *mut sector_t) -> *mut sector_t;
}
#[no_mangle]
pub unsafe extern "C" fn T_FireFlicker(mut flick: *mut fireflicker_t) {
    let mut amount: ::core::ffi::c_int = 0;
    (*flick).count -= 1;
    if (*flick).count != 0 {
        return;
    }
    amount = (P_Random() & 3 as ::core::ffi::c_int) * 16 as ::core::ffi::c_int;
    if (*(*flick).sector).lightlevel as ::core::ffi::c_int - amount < (*flick).minlight {
        (*(*flick).sector).lightlevel = (*flick).minlight as ::core::ffi::c_short;
    } else {
        (*(*flick).sector).lightlevel = ((*flick).maxlight - amount) as ::core::ffi::c_short;
    }
    (*flick).count = 4 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnFireFlicker(mut sector: *mut sector_t) {
    let mut flick: *mut fireflicker_t = ::core::ptr::null_mut::<fireflicker_t>();
    (*sector).special = 0 as ::core::ffi::c_short;
    flick = Z_Malloc(
        ::core::mem::size_of::<fireflicker_t>() as ::core::ffi::c_int,
        PU_LEVSPEC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut fireflicker_t;
    P_AddThinker(&raw mut (*flick).thinker);
    (*flick).thinker.function.acp1 = ::core::mem::transmute::<
        Option<unsafe extern "C" fn(*mut fireflicker_t) -> ()>,
        actionf_p1,
    >(Some(
        T_FireFlicker as unsafe extern "C" fn(*mut fireflicker_t) -> (),
    ));
    (*flick).sector = sector;
    (*flick).maxlight = (*sector).lightlevel as ::core::ffi::c_int;
    (*flick).minlight =
        P_FindMinSurroundingLight(sector, (*sector).lightlevel as ::core::ffi::c_int)
            + 16 as ::core::ffi::c_int;
    (*flick).count = 4 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn T_LightFlash(mut flash: *mut lightflash_t) {
    (*flash).count -= 1;
    if (*flash).count != 0 {
        return;
    }
    if (*(*flash).sector).lightlevel as ::core::ffi::c_int == (*flash).maxlight {
        (*(*flash).sector).lightlevel = (*flash).minlight as ::core::ffi::c_short;
        (*flash).count = (P_Random() & (*flash).mintime) + 1 as ::core::ffi::c_int;
    } else {
        (*(*flash).sector).lightlevel = (*flash).maxlight as ::core::ffi::c_short;
        (*flash).count = (P_Random() & (*flash).maxtime) + 1 as ::core::ffi::c_int;
    };
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnLightFlash(mut sector: *mut sector_t) {
    let mut flash: *mut lightflash_t = ::core::ptr::null_mut::<lightflash_t>();
    (*sector).special = 0 as ::core::ffi::c_short;
    flash = Z_Malloc(
        ::core::mem::size_of::<lightflash_t>() as ::core::ffi::c_int,
        PU_LEVSPEC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut lightflash_t;
    P_AddThinker(&raw mut (*flash).thinker);
    (*flash).thinker.function.acp1 = ::core::mem::transmute::<
        Option<unsafe extern "C" fn(*mut lightflash_t) -> ()>,
        actionf_p1,
    >(Some(
        T_LightFlash as unsafe extern "C" fn(*mut lightflash_t) -> (),
    ));
    (*flash).sector = sector;
    (*flash).maxlight = (*sector).lightlevel as ::core::ffi::c_int;
    (*flash).minlight =
        P_FindMinSurroundingLight(sector, (*sector).lightlevel as ::core::ffi::c_int);
    (*flash).maxtime = 64 as ::core::ffi::c_int;
    (*flash).mintime = 7 as ::core::ffi::c_int;
    (*flash).count = (P_Random() & (*flash).maxtime) + 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn T_StrobeFlash(mut flash: *mut strobe_t) {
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
pub unsafe extern "C" fn P_SpawnStrobeFlash(
    mut sector: *mut sector_t,
    mut fastOrSlow: ::core::ffi::c_int,
    mut inSync: ::core::ffi::c_int,
) {
    let mut flash: *mut strobe_t = ::core::ptr::null_mut::<strobe_t>();
    flash = Z_Malloc(
        ::core::mem::size_of::<strobe_t>() as ::core::ffi::c_int,
        PU_LEVSPEC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut strobe_t;
    P_AddThinker(&raw mut (*flash).thinker);
    (*flash).sector = sector;
    (*flash).darktime = fastOrSlow;
    (*flash).brighttime = STROBEBRIGHT;
    (*flash).thinker.function.acp1 =
        ::core::mem::transmute::<Option<unsafe extern "C" fn(*mut strobe_t) -> ()>, actionf_p1>(
            Some(T_StrobeFlash as unsafe extern "C" fn(*mut strobe_t) -> ()),
        );
    (*flash).maxlight = (*sector).lightlevel as ::core::ffi::c_int;
    (*flash).minlight =
        P_FindMinSurroundingLight(sector, (*sector).lightlevel as ::core::ffi::c_int);
    if (*flash).minlight == (*flash).maxlight {
        (*flash).minlight = 0 as ::core::ffi::c_int;
    }
    (*sector).special = 0 as ::core::ffi::c_short;
    if inSync == 0 {
        (*flash).count = (P_Random() & 7 as ::core::ffi::c_int) + 1 as ::core::ffi::c_int;
    } else {
        (*flash).count = 1 as ::core::ffi::c_int;
    };
}
#[no_mangle]
pub unsafe extern "C" fn EV_StartLightStrobing(mut line: *mut line_t) {
    let mut secnum: ::core::ffi::c_int = 0;
    let mut sec: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    secnum = -(1 as ::core::ffi::c_int);
    loop {
        secnum = P_FindSectorFromLineTag(line, secnum);
        if !(secnum >= 0 as ::core::ffi::c_int) {
            break;
        }
        sec = sectors.offset(secnum as isize) as *mut sector_t;
        if !(*sec).specialdata.is_null() {
            continue;
        }
        P_SpawnStrobeFlash(sec, SLOWDARK, 0 as ::core::ffi::c_int);
    }
}
#[no_mangle]
pub unsafe extern "C" fn EV_TurnTagLightsOff(mut line: *mut line_t) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut min: ::core::ffi::c_int = 0;
    let mut sector: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut tsec: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut templine: *mut line_t = ::core::ptr::null_mut::<line_t>();
    sector = sectors;
    j = 0 as ::core::ffi::c_int;
    while j < numsectors {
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
pub unsafe extern "C" fn EV_LightTurnOn(mut line: *mut line_t, mut bright: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut sector: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut temp: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut templine: *mut line_t = ::core::ptr::null_mut::<line_t>();
    sector = sectors;
    i = 0 as ::core::ffi::c_int;
    while i < numsectors {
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
pub unsafe extern "C" fn T_Glow(mut g: *mut glow_t) {
    match (*g).direction {
        -1 => {
            (*(*g).sector).lightlevel = ((*(*g).sector).lightlevel as ::core::ffi::c_int
                - GLOWSPEED) as ::core::ffi::c_short;
            if (*(*g).sector).lightlevel as ::core::ffi::c_int <= (*g).minlight {
                (*(*g).sector).lightlevel = ((*(*g).sector).lightlevel as ::core::ffi::c_int
                    + GLOWSPEED)
                    as ::core::ffi::c_short;
                (*g).direction = 1 as ::core::ffi::c_int;
            }
        }
        1 => {
            (*(*g).sector).lightlevel = ((*(*g).sector).lightlevel as ::core::ffi::c_int
                + GLOWSPEED) as ::core::ffi::c_short;
            if (*(*g).sector).lightlevel as ::core::ffi::c_int >= (*g).maxlight {
                (*(*g).sector).lightlevel = ((*(*g).sector).lightlevel as ::core::ffi::c_int
                    - GLOWSPEED)
                    as ::core::ffi::c_short;
                (*g).direction = -(1 as ::core::ffi::c_int);
            }
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnGlowingLight(mut sector: *mut sector_t) {
    let mut g: *mut glow_t = ::core::ptr::null_mut::<glow_t>();
    g = Z_Malloc(
        ::core::mem::size_of::<glow_t>() as ::core::ffi::c_int,
        PU_LEVSPEC as ::core::ffi::c_int,
        ::core::ptr::null_mut::<::core::ffi::c_void>(),
    ) as *mut glow_t;
    P_AddThinker(&raw mut (*g).thinker);
    (*g).sector = sector;
    (*g).minlight = P_FindMinSurroundingLight(sector, (*sector).lightlevel as ::core::ffi::c_int);
    (*g).maxlight = (*sector).lightlevel as ::core::ffi::c_int;
    (*g).thinker.function.acp1 = ::core::mem::transmute::<
        Option<unsafe extern "C" fn(*mut glow_t) -> ()>,
        actionf_p1,
    >(Some(T_Glow as unsafe extern "C" fn(*mut glow_t) -> ()));
    (*g).direction = -(1 as ::core::ffi::c_int);
    (*sector).special = 0 as ::core::ffi::c_short;
}
