use crate::types::LineRef;
use crate::types::SectorRef;
use crate::types::*;
use crate::src::m_random::{P_Random};
use crate::src::p_spec::{P_FindMinSurroundingLight, P_FindSectorFromLineTag, getNextSector};
use crate::src::p_tick::{P_AddSpecial};
use crate::src::game::{GameState};
#[no_mangle]
pub unsafe extern "C" fn T_FireFlicker(g: &mut GameState, flick: SpecialRef) {
    let mut amount: ::core::ffi::c_int = 0;
    g.p_tick.flicker_mut(flick).count -= 1;
    if g.p_tick.flicker(flick).count != 0 {
        return;
    }
    amount = (P_Random(g) & 3 as ::core::ffi::c_int) * 16 as ::core::ffi::c_int;
    if (g.p_tick.flicker(flick).sector).get(&g.p_setup).lightlevel as ::core::ffi::c_int - amount < g.p_tick.flicker(flick).minlight {
        (g.p_tick.flicker(flick).sector).get_mut(&mut g.p_setup).lightlevel = g.p_tick.flicker(flick).minlight as ::core::ffi::c_short;
    } else {
        (g.p_tick.flicker(flick).sector).get_mut(&mut g.p_setup).lightlevel = (g.p_tick.flicker(flick).maxlight - amount) as ::core::ffi::c_short;
    }
    g.p_tick.flicker_mut(flick).count = 4 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnFireFlicker(g: &mut GameState, sector: SectorRef) {
    let mut flick: SpecialRef = SpecialRef::NONE;
    sector.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
    flick = P_AddSpecial::<fireflicker_t>(g, PU_LEVSPEC as ::core::ffi::c_int);
    g.p_tick.flicker_mut(flick).sector = sector;
    g.p_tick.flicker_mut(flick).maxlight = sector.get(&g.p_setup).lightlevel as ::core::ffi::c_int;
    g.p_tick.flicker_mut(flick).minlight =
        P_FindMinSurroundingLight(g, sector, sector.get(&g.p_setup).lightlevel as ::core::ffi::c_int)
            + 16 as ::core::ffi::c_int;
    g.p_tick.flicker_mut(flick).count = 4 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn T_LightFlash(g: &mut GameState, flash: SpecialRef) {
    g.p_tick.flash_mut(flash).count -= 1;
    if g.p_tick.flash(flash).count != 0 {
        return;
    }
    if (g.p_tick.flash(flash).sector).get(&g.p_setup).lightlevel as ::core::ffi::c_int == g.p_tick.flash(flash).maxlight {
        (g.p_tick.flash(flash).sector).get_mut(&mut g.p_setup).lightlevel = g.p_tick.flash(flash).minlight as ::core::ffi::c_short;
        g.p_tick.flash_mut(flash).count = (P_Random(g) & g.p_tick.flash(flash).mintime) + 1 as ::core::ffi::c_int;
    } else {
        (g.p_tick.flash(flash).sector).get_mut(&mut g.p_setup).lightlevel = g.p_tick.flash(flash).maxlight as ::core::ffi::c_short;
        g.p_tick.flash_mut(flash).count = (P_Random(g) & g.p_tick.flash(flash).maxtime) + 1 as ::core::ffi::c_int;
    };
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnLightFlash(g: &mut GameState, sector: SectorRef) {
    let mut flash: SpecialRef = SpecialRef::NONE;
    sector.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
    flash = P_AddSpecial::<lightflash_t>(g, PU_LEVSPEC as ::core::ffi::c_int);
    g.p_tick.flash_mut(flash).sector = sector;
    g.p_tick.flash_mut(flash).maxlight = sector.get(&g.p_setup).lightlevel as ::core::ffi::c_int;
    g.p_tick.flash_mut(flash).minlight =
        P_FindMinSurroundingLight(g, sector, sector.get(&g.p_setup).lightlevel as ::core::ffi::c_int);
    g.p_tick.flash_mut(flash).maxtime = 64 as ::core::ffi::c_int;
    g.p_tick.flash_mut(flash).mintime = 7 as ::core::ffi::c_int;
    g.p_tick.flash_mut(flash).count = (P_Random(g) & g.p_tick.flash(flash).maxtime) + 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn T_StrobeFlash(g: &mut GameState, flash: SpecialRef) {
    g.p_tick.strobe_mut(flash).count -= 1;
    if g.p_tick.strobe(flash).count != 0 {
        return;
    }
    if (g.p_tick.strobe(flash).sector).get(&g.p_setup).lightlevel as ::core::ffi::c_int == g.p_tick.strobe(flash).minlight {
        (g.p_tick.strobe(flash).sector).get_mut(&mut g.p_setup).lightlevel = g.p_tick.strobe(flash).maxlight as ::core::ffi::c_short;
        g.p_tick.strobe_mut(flash).count = g.p_tick.strobe(flash).brighttime;
    } else {
        (g.p_tick.strobe(flash).sector).get_mut(&mut g.p_setup).lightlevel = g.p_tick.strobe(flash).minlight as ::core::ffi::c_short;
        g.p_tick.strobe_mut(flash).count = g.p_tick.strobe(flash).darktime;
    };
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnStrobeFlash(g: &mut GameState, 
    sector: SectorRef,
    mut fastOrSlow: ::core::ffi::c_int,
    mut inSync: ::core::ffi::c_int,
) {
    let mut flash: SpecialRef = SpecialRef::NONE;
    flash = P_AddSpecial::<strobe_t>(g, PU_LEVSPEC as ::core::ffi::c_int);
    g.p_tick.strobe_mut(flash).sector = sector;
    g.p_tick.strobe_mut(flash).darktime = fastOrSlow;
    g.p_tick.strobe_mut(flash).brighttime = STROBEBRIGHT;
    g.p_tick.strobe_mut(flash).maxlight = sector.get(&g.p_setup).lightlevel as ::core::ffi::c_int;
    g.p_tick.strobe_mut(flash).minlight =
        P_FindMinSurroundingLight(g, sector, sector.get(&g.p_setup).lightlevel as ::core::ffi::c_int);
    if g.p_tick.strobe(flash).minlight == g.p_tick.strobe(flash).maxlight {
        g.p_tick.strobe_mut(flash).minlight = 0 as ::core::ffi::c_int;
    }
    sector.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
    if inSync == 0 {
        g.p_tick.strobe_mut(flash).count = (P_Random(g) & 7 as ::core::ffi::c_int) + 1 as ::core::ffi::c_int;
    } else {
        g.p_tick.strobe_mut(flash).count = 1 as ::core::ffi::c_int;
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
    let mut templine: LineRef = LineRef::NONE;
    sector = SectorRef(0);
    j = 0 as ::core::ffi::c_int;
    while j < g.p_setup.numsectors {
        if sector.get(&g.p_setup).tag as ::core::ffi::c_int == (*line).tag as ::core::ffi::c_int {
            min = sector.get(&g.p_setup).lightlevel as ::core::ffi::c_int;
            i = 0 as ::core::ffi::c_int;
            while i < sector.get(&g.p_setup).linecount {
                templine = sector.line(&g.p_setup, (i) as usize);
                tsec = getNextSector(g, templine.ptr(&g.p_setup), sector);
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
    let mut templine: LineRef = LineRef::NONE;
    sector = SectorRef(0);
    i = 0 as ::core::ffi::c_int;
    while i < g.p_setup.numsectors {
        if sector.get(&g.p_setup).tag as ::core::ffi::c_int == (*line).tag as ::core::ffi::c_int {
            if bright == 0 {
                j = 0 as ::core::ffi::c_int;
                while j < sector.get(&g.p_setup).linecount {
                    templine = sector.line(&g.p_setup, (j) as usize);
                    temp = getNextSector(g, templine.ptr(&g.p_setup), sector);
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
pub unsafe extern "C" fn T_Glow(g: &mut GameState, gl: SpecialRef) {
    match g.p_tick.glow(gl).direction {
        -1 => {
            (g.p_tick.glow(gl).sector).get_mut(&mut g.p_setup).lightlevel = ((g.p_tick.glow(gl).sector).get(&g.p_setup).lightlevel as ::core::ffi::c_int
                - GLOWSPEED) as ::core::ffi::c_short;
            if (g.p_tick.glow(gl).sector).get(&g.p_setup).lightlevel as ::core::ffi::c_int <= g.p_tick.glow(gl).minlight {
                (g.p_tick.glow(gl).sector).get_mut(&mut g.p_setup).lightlevel = ((g.p_tick.glow(gl).sector).get(&g.p_setup).lightlevel as ::core::ffi::c_int
                    + GLOWSPEED)
                    as ::core::ffi::c_short;
                g.p_tick.glow_mut(gl).direction = 1 as ::core::ffi::c_int;
            }
        }
        1 => {
            (g.p_tick.glow(gl).sector).get_mut(&mut g.p_setup).lightlevel = ((g.p_tick.glow(gl).sector).get(&g.p_setup).lightlevel as ::core::ffi::c_int
                + GLOWSPEED) as ::core::ffi::c_short;
            if (g.p_tick.glow(gl).sector).get(&g.p_setup).lightlevel as ::core::ffi::c_int >= g.p_tick.glow(gl).maxlight {
                (g.p_tick.glow(gl).sector).get_mut(&mut g.p_setup).lightlevel = ((g.p_tick.glow(gl).sector).get(&g.p_setup).lightlevel as ::core::ffi::c_int
                    - GLOWSPEED)
                    as ::core::ffi::c_short;
                g.p_tick.glow_mut(gl).direction = -(1 as ::core::ffi::c_int);
            }
        }
        _ => {}
    };
}
#[no_mangle]
pub unsafe extern "C" fn P_SpawnGlowingLight(g: &mut GameState, sector: SectorRef) {
    let mut gl: SpecialRef = SpecialRef::NONE;
    gl = P_AddSpecial::<glow_t>(g, PU_LEVSPEC as ::core::ffi::c_int);
    g.p_tick.glow_mut(gl).sector = sector;
    g.p_tick.glow_mut(gl).minlight = P_FindMinSurroundingLight(g, sector, sector.get(&g.p_setup).lightlevel as ::core::ffi::c_int);
    g.p_tick.glow_mut(gl).maxlight = sector.get(&g.p_setup).lightlevel as ::core::ffi::c_int;
    g.p_tick.glow_mut(gl).direction = -(1 as ::core::ffi::c_int);
    sector.get_mut(&mut g.p_setup).special = 0 as ::core::ffi::c_short;
}
