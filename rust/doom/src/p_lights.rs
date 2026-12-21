#![forbid(unsafe_code)]
//! Light effects: flicker, strobe, glow (C: p_lights.c).
use crate::src::game::GameState;
use crate::src::m_random::P_Random;
use crate::src::p_spec::{getNextSector, P_FindMinSurroundingLight, P_FindSectorFromLineTag};
use crate::src::p_tick::P_AddSpecial;
use crate::types::LineRef;
use crate::types::SectorRef;
use crate::types::*;
pub fn T_FireFlicker(g: &mut GameState, flick: SpecialRef) {
    let mut amount: i32 = 0;
    g.p_tick.flicker_mut(flick).count -= 1;
    if g.p_tick.flicker(flick).count != 0 {
        return;
    }
    amount = (P_Random(g) & 3) * 16;
    if (g.p_tick.flicker(flick).sector).get(&g.p_setup).lightlevel as i32 - amount
        < g.p_tick.flicker(flick).minlight
    {
        (g.p_tick.flicker(flick).sector)
            .get_mut(&mut g.p_setup)
            .lightlevel = g.p_tick.flicker(flick).minlight as i16;
    } else {
        (g.p_tick.flicker(flick).sector)
            .get_mut(&mut g.p_setup)
            .lightlevel = (g.p_tick.flicker(flick).maxlight - amount) as i16;
    }
    g.p_tick.flicker_mut(flick).count = 4;
}
pub fn P_SpawnFireFlicker(g: &mut GameState, sector: SectorRef) {
    let mut flick: SpecialRef = SpecialRef::NONE;
    sector.get_mut(&mut g.p_setup).special = 0_i16;
    flick = P_AddSpecial::<fireflicker_t>(g, PU_LEVSPEC as i32);
    g.p_tick.flicker_mut(flick).sector = sector;
    g.p_tick.flicker_mut(flick).maxlight = sector.get(&g.p_setup).lightlevel as i32;
    g.p_tick.flicker_mut(flick).minlight =
        P_FindMinSurroundingLight(g, sector, sector.get(&g.p_setup).lightlevel as i32) + 16;
    g.p_tick.flicker_mut(flick).count = 4;
}
pub fn T_LightFlash(g: &mut GameState, flash: SpecialRef) {
    g.p_tick.flash_mut(flash).count -= 1;
    if g.p_tick.flash(flash).count != 0 {
        return;
    }
    if (g.p_tick.flash(flash).sector).get(&g.p_setup).lightlevel as i32
        == g.p_tick.flash(flash).maxlight
    {
        (g.p_tick.flash(flash).sector)
            .get_mut(&mut g.p_setup)
            .lightlevel = g.p_tick.flash(flash).minlight as i16;
        g.p_tick.flash_mut(flash).count = (P_Random(g) & g.p_tick.flash(flash).mintime) + 1;
    } else {
        (g.p_tick.flash(flash).sector)
            .get_mut(&mut g.p_setup)
            .lightlevel = g.p_tick.flash(flash).maxlight as i16;
        g.p_tick.flash_mut(flash).count = (P_Random(g) & g.p_tick.flash(flash).maxtime) + 1;
    };
}
pub fn P_SpawnLightFlash(g: &mut GameState, sector: SectorRef) {
    let mut flash: SpecialRef = SpecialRef::NONE;
    sector.get_mut(&mut g.p_setup).special = 0_i16;
    flash = P_AddSpecial::<lightflash_t>(g, PU_LEVSPEC as i32);
    g.p_tick.flash_mut(flash).sector = sector;
    g.p_tick.flash_mut(flash).maxlight = sector.get(&g.p_setup).lightlevel as i32;
    g.p_tick.flash_mut(flash).minlight =
        P_FindMinSurroundingLight(g, sector, sector.get(&g.p_setup).lightlevel as i32);
    g.p_tick.flash_mut(flash).maxtime = 64;
    g.p_tick.flash_mut(flash).mintime = 7;
    g.p_tick.flash_mut(flash).count = (P_Random(g) & g.p_tick.flash(flash).maxtime) + 1;
}
pub fn T_StrobeFlash(g: &mut GameState, flash: SpecialRef) {
    g.p_tick.strobe_mut(flash).count -= 1;
    if g.p_tick.strobe(flash).count != 0 {
        return;
    }
    if (g.p_tick.strobe(flash).sector).get(&g.p_setup).lightlevel as i32
        == g.p_tick.strobe(flash).minlight
    {
        (g.p_tick.strobe(flash).sector)
            .get_mut(&mut g.p_setup)
            .lightlevel = g.p_tick.strobe(flash).maxlight as i16;
        g.p_tick.strobe_mut(flash).count = g.p_tick.strobe(flash).brighttime;
    } else {
        (g.p_tick.strobe(flash).sector)
            .get_mut(&mut g.p_setup)
            .lightlevel = g.p_tick.strobe(flash).minlight as i16;
        g.p_tick.strobe_mut(flash).count = g.p_tick.strobe(flash).darktime;
    };
}
pub fn P_SpawnStrobeFlash(g: &mut GameState, sector: SectorRef, fastOrSlow: i32, inSync: i32) {
    let mut flash: SpecialRef = SpecialRef::NONE;
    flash = P_AddSpecial::<strobe_t>(g, PU_LEVSPEC as i32);
    g.p_tick.strobe_mut(flash).sector = sector;
    g.p_tick.strobe_mut(flash).darktime = fastOrSlow;
    g.p_tick.strobe_mut(flash).brighttime = STROBEBRIGHT;
    g.p_tick.strobe_mut(flash).maxlight = sector.get(&g.p_setup).lightlevel as i32;
    g.p_tick.strobe_mut(flash).minlight =
        P_FindMinSurroundingLight(g, sector, sector.get(&g.p_setup).lightlevel as i32);
    if g.p_tick.strobe(flash).minlight == g.p_tick.strobe(flash).maxlight {
        g.p_tick.strobe_mut(flash).minlight = 0;
    }
    sector.get_mut(&mut g.p_setup).special = 0_i16;
    if inSync == 0 {
        g.p_tick.strobe_mut(flash).count = (P_Random(g) & 7) + 1;
    } else {
        g.p_tick.strobe_mut(flash).count = 1;
    };
}
pub fn EV_StartLightStrobing(g: &mut GameState, line: LineRef) {
    let mut secnum: i32 = 0;
    let mut sec: SectorRef = SectorRef::NONE;
    secnum = -1;
    loop {
        secnum = P_FindSectorFromLineTag(g, line, secnum);
        if secnum < 0 {
            break;
        }
        sec = SectorRef(secnum as i64);
        if !sec.get(&g.p_setup).specialdata.is_none() {
            continue;
        }
        P_SpawnStrobeFlash(g, sec, SLOWDARK, 0);
    }
}
pub fn EV_TurnTagLightsOff(g: &mut GameState, line: LineRef) {
    let mut i: i32 = 0;
    let mut j: i32 = 0;
    let mut min: i32 = 0;
    let mut sector: SectorRef = SectorRef::NONE;
    let mut tsec: SectorRef = SectorRef::NONE;
    let mut templine: LineRef = LineRef::NONE;
    sector = SectorRef(0);
    j = 0;
    while j < g.p_setup.numsectors {
        if sector.get(&g.p_setup).tag as i32 == line.get(&g.p_setup).tag as i32 {
            min = sector.get(&g.p_setup).lightlevel as i32;
            i = 0;
            while i < sector.get(&g.p_setup).linecount {
                templine = sector.line(&g.p_setup, (i) as usize);
                tsec = getNextSector(g, templine, sector);
                if !tsec.is_none() && (tsec.get(&g.p_setup).lightlevel as i32) < min {
                    min = tsec.get(&g.p_setup).lightlevel as i32;
                }
                i += 1;
            }
            sector.get_mut(&mut g.p_setup).lightlevel = min as i16;
        }
        j += 1;
        sector = SectorRef(sector.0 + 1);
    }
}
pub fn EV_LightTurnOn(g: &mut GameState, line: LineRef, mut bright: i32) {
    let mut i: i32 = 0;
    let mut j: i32 = 0;
    let mut sector: SectorRef = SectorRef::NONE;
    let mut temp: SectorRef = SectorRef::NONE;
    let mut templine: LineRef = LineRef::NONE;
    sector = SectorRef(0);
    i = 0;
    while i < g.p_setup.numsectors {
        if sector.get(&g.p_setup).tag as i32 == line.get(&g.p_setup).tag as i32 {
            if bright == 0 {
                j = 0;
                while j < sector.get(&g.p_setup).linecount {
                    templine = sector.line(&g.p_setup, (j) as usize);
                    temp = getNextSector(g, templine, sector);
                    if !temp.is_none() && temp.get(&g.p_setup).lightlevel as i32 > bright {
                        bright = temp.get(&g.p_setup).lightlevel as i32;
                    }
                    j += 1;
                }
            }
            sector.get_mut(&mut g.p_setup).lightlevel = bright as i16;
        }
        i += 1;
        sector = SectorRef(sector.0 + 1);
    }
}
pub fn T_Glow(g: &mut GameState, gl: SpecialRef) {
    match g.p_tick.glow(gl).direction {
        -1 => {
            (g.p_tick.glow(gl).sector)
                .get_mut(&mut g.p_setup)
                .lightlevel =
                ((g.p_tick.glow(gl).sector).get(&g.p_setup).lightlevel as i32 - GLOWSPEED) as i16;
            if (g.p_tick.glow(gl).sector).get(&g.p_setup).lightlevel as i32
                <= g.p_tick.glow(gl).minlight
            {
                (g.p_tick.glow(gl).sector)
                    .get_mut(&mut g.p_setup)
                    .lightlevel = ((g.p_tick.glow(gl).sector).get(&g.p_setup).lightlevel as i32
                    + GLOWSPEED) as i16;
                g.p_tick.glow_mut(gl).direction = 1;
            }
        }
        1 => {
            (g.p_tick.glow(gl).sector)
                .get_mut(&mut g.p_setup)
                .lightlevel =
                ((g.p_tick.glow(gl).sector).get(&g.p_setup).lightlevel as i32 + GLOWSPEED) as i16;
            if (g.p_tick.glow(gl).sector).get(&g.p_setup).lightlevel as i32
                >= g.p_tick.glow(gl).maxlight
            {
                (g.p_tick.glow(gl).sector)
                    .get_mut(&mut g.p_setup)
                    .lightlevel = ((g.p_tick.glow(gl).sector).get(&g.p_setup).lightlevel as i32
                    - GLOWSPEED) as i16;
                g.p_tick.glow_mut(gl).direction = -1;
            }
        }
        _ => {}
    };
}
pub fn P_SpawnGlowingLight(g: &mut GameState, sector: SectorRef) {
    let mut gl: SpecialRef = SpecialRef::NONE;
    gl = P_AddSpecial::<glow_t>(g, PU_LEVSPEC as i32);
    g.p_tick.glow_mut(gl).sector = sector;
    g.p_tick.glow_mut(gl).minlight =
        P_FindMinSurroundingLight(g, sector, sector.get(&g.p_setup).lightlevel as i32);
    g.p_tick.glow_mut(gl).maxlight = sector.get(&g.p_setup).lightlevel as i32;
    g.p_tick.glow_mut(gl).direction = -1;
    sector.get_mut(&mut g.p_setup).special = 0_i16;
}
