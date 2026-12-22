//! Light effects: flicker, strobe, glow (C: p_lights.c).
use crate::game::GameState;
use crate::m_random::P_Random;
use crate::p_spec::{getNextSector, P_FindMinSurroundingLight, P_FindSectorFromLineTag};
use crate::p_tick::P_AddSpecial;
use crate::types::LineRef;
use crate::types::SectorRef;
use crate::types::*;
pub fn T_FireFlicker(g: &mut GameState, flick: SpecialRef) {
    g.world.thinkers.flicker_mut(flick).count -= 1;
    if g.world.thinkers.flicker(flick).count != 0 {
        return;
    }
    let amount: i32 = (P_Random(g) & 3) * 16;
    if (g.world.thinkers.flicker(flick).sector)
        .get(&g.world.level)
        .lightlevel as i32
        - amount
        < g.world.thinkers.flicker(flick).minlight
    {
        (g.world.thinkers.flicker(flick).sector)
            .get_mut(&mut g.world.level)
            .lightlevel = g.world.thinkers.flicker(flick).minlight as i16;
    } else {
        (g.world.thinkers.flicker(flick).sector)
            .get_mut(&mut g.world.level)
            .lightlevel = (g.world.thinkers.flicker(flick).maxlight - amount) as i16;
    }
    g.world.thinkers.flicker_mut(flick).count = 4;
}
pub fn P_SpawnFireFlicker(g: &mut GameState, sector: SectorRef) {
    sector.get_mut(&mut g.world.level).special = 0_i16;
    let flick: SpecialRef = P_AddSpecial::<fireflicker_t>(g);
    g.world.thinkers.flicker_mut(flick).sector = sector;
    g.world.thinkers.flicker_mut(flick).maxlight = sector.get(&g.world.level).lightlevel as i32;
    g.world.thinkers.flicker_mut(flick).minlight =
        P_FindMinSurroundingLight(g, sector, sector.get(&g.world.level).lightlevel as i32) + 16;
    g.world.thinkers.flicker_mut(flick).count = 4;
}
pub fn T_LightFlash(g: &mut GameState, flash: SpecialRef) {
    g.world.thinkers.flash_mut(flash).count -= 1;
    if g.world.thinkers.flash(flash).count != 0 {
        return;
    }
    if (g.world.thinkers.flash(flash).sector)
        .get(&g.world.level)
        .lightlevel as i32
        == g.world.thinkers.flash(flash).maxlight
    {
        (g.world.thinkers.flash(flash).sector)
            .get_mut(&mut g.world.level)
            .lightlevel = g.world.thinkers.flash(flash).minlight as i16;
        g.world.thinkers.flash_mut(flash).count =
            (P_Random(g) & g.world.thinkers.flash(flash).mintime) + 1;
    } else {
        (g.world.thinkers.flash(flash).sector)
            .get_mut(&mut g.world.level)
            .lightlevel = g.world.thinkers.flash(flash).maxlight as i16;
        g.world.thinkers.flash_mut(flash).count =
            (P_Random(g) & g.world.thinkers.flash(flash).maxtime) + 1;
    };
}
pub fn P_SpawnLightFlash(g: &mut GameState, sector: SectorRef) {
    sector.get_mut(&mut g.world.level).special = 0_i16;
    let flash: SpecialRef = P_AddSpecial::<lightflash_t>(g);
    g.world.thinkers.flash_mut(flash).sector = sector;
    g.world.thinkers.flash_mut(flash).maxlight = sector.get(&g.world.level).lightlevel as i32;
    g.world.thinkers.flash_mut(flash).minlight =
        P_FindMinSurroundingLight(g, sector, sector.get(&g.world.level).lightlevel as i32);
    g.world.thinkers.flash_mut(flash).maxtime = 64;
    g.world.thinkers.flash_mut(flash).mintime = 7;
    g.world.thinkers.flash_mut(flash).count =
        (P_Random(g) & g.world.thinkers.flash(flash).maxtime) + 1;
}
pub fn T_StrobeFlash(g: &mut GameState, flash: SpecialRef) {
    g.world.thinkers.strobe_mut(flash).count -= 1;
    if g.world.thinkers.strobe(flash).count != 0 {
        return;
    }
    if (g.world.thinkers.strobe(flash).sector)
        .get(&g.world.level)
        .lightlevel as i32
        == g.world.thinkers.strobe(flash).minlight
    {
        (g.world.thinkers.strobe(flash).sector)
            .get_mut(&mut g.world.level)
            .lightlevel = g.world.thinkers.strobe(flash).maxlight as i16;
        g.world.thinkers.strobe_mut(flash).count = g.world.thinkers.strobe(flash).brighttime;
    } else {
        (g.world.thinkers.strobe(flash).sector)
            .get_mut(&mut g.world.level)
            .lightlevel = g.world.thinkers.strobe(flash).minlight as i16;
        g.world.thinkers.strobe_mut(flash).count = g.world.thinkers.strobe(flash).darktime;
    };
}
pub fn P_SpawnStrobeFlash(g: &mut GameState, sector: SectorRef, fastOrSlow: i32, inSync: i32) {
    let flash: SpecialRef = P_AddSpecial::<strobe_t>(g);
    g.world.thinkers.strobe_mut(flash).sector = sector;
    g.world.thinkers.strobe_mut(flash).darktime = fastOrSlow;
    g.world.thinkers.strobe_mut(flash).brighttime = STROBEBRIGHT;
    g.world.thinkers.strobe_mut(flash).maxlight = sector.get(&g.world.level).lightlevel as i32;
    g.world.thinkers.strobe_mut(flash).minlight =
        P_FindMinSurroundingLight(g, sector, sector.get(&g.world.level).lightlevel as i32);
    if g.world.thinkers.strobe(flash).minlight == g.world.thinkers.strobe(flash).maxlight {
        g.world.thinkers.strobe_mut(flash).minlight = 0;
    }
    sector.get_mut(&mut g.world.level).special = 0_i16;
    if inSync == 0 {
        g.world.thinkers.strobe_mut(flash).count = (P_Random(g) & 7) + 1;
    } else {
        g.world.thinkers.strobe_mut(flash).count = 1;
    };
}
pub fn EV_StartLightStrobing(g: &mut GameState, line: LineRef) {
    let mut secnum: i32;
    let mut sec: SectorRef;
    secnum = -1;
    loop {
        secnum = P_FindSectorFromLineTag(g, line, secnum);
        if secnum < 0 {
            break;
        }
        sec = SectorRef(secnum as i64);
        if !sec.get(&g.world.level).specialdata.is_none() {
            continue;
        }
        P_SpawnStrobeFlash(g, sec, SLOWDARK, 0);
    }
}
pub fn EV_TurnTagLightsOff(g: &mut GameState, line: LineRef) {
    let mut j: i32;
    let mut min: i32;
    let mut sector: SectorRef;
    let mut tsec: SectorRef;
    let mut templine: LineRef;
    sector = SectorRef(0);
    j = 0;
    while j < g.world.level.numsectors {
        if sector.get(&g.world.level).tag as i32 == line.get(&g.world.level).tag as i32 {
            min = sector.get(&g.world.level).lightlevel as i32;
            for i in 0..sector.get(&g.world.level).linecount {
                templine = sector.line(&g.world.level, (i) as usize);
                tsec = getNextSector(g, templine, sector);
                if !tsec.is_none() && (tsec.get(&g.world.level).lightlevel as i32) < min {
                    min = tsec.get(&g.world.level).lightlevel as i32;
                }
            }
            sector.get_mut(&mut g.world.level).lightlevel = min as i16;
        }
        j += 1;
        sector = SectorRef(sector.0 + 1);
    }
}
pub fn EV_LightTurnOn(g: &mut GameState, line: LineRef, mut bright: i32) {
    let mut i: i32;
    let mut sector: SectorRef;
    let mut temp: SectorRef;
    let mut templine: LineRef;
    sector = SectorRef(0);
    i = 0;
    while i < g.world.level.numsectors {
        if sector.get(&g.world.level).tag as i32 == line.get(&g.world.level).tag as i32 {
            if bright == 0 {
                for j in 0..sector.get(&g.world.level).linecount {
                    templine = sector.line(&g.world.level, (j) as usize);
                    temp = getNextSector(g, templine, sector);
                    if !temp.is_none() && temp.get(&g.world.level).lightlevel as i32 > bright {
                        bright = temp.get(&g.world.level).lightlevel as i32;
                    }
                }
            }
            sector.get_mut(&mut g.world.level).lightlevel = bright as i16;
        }
        i += 1;
        sector = SectorRef(sector.0 + 1);
    }
}
pub fn T_Glow(g: &mut GameState, gl: SpecialRef) {
    match g.world.thinkers.glow(gl).direction {
        -1 => {
            (g.world.thinkers.glow(gl).sector)
                .get_mut(&mut g.world.level)
                .lightlevel = ((g.world.thinkers.glow(gl).sector)
                .get(&g.world.level)
                .lightlevel as i32
                - GLOWSPEED) as i16;
            if (g.world.thinkers.glow(gl).sector)
                .get(&g.world.level)
                .lightlevel as i32
                <= g.world.thinkers.glow(gl).minlight
            {
                (g.world.thinkers.glow(gl).sector)
                    .get_mut(&mut g.world.level)
                    .lightlevel = ((g.world.thinkers.glow(gl).sector)
                    .get(&g.world.level)
                    .lightlevel as i32
                    + GLOWSPEED) as i16;
                g.world.thinkers.glow_mut(gl).direction = 1;
            }
        }
        1 => {
            (g.world.thinkers.glow(gl).sector)
                .get_mut(&mut g.world.level)
                .lightlevel = ((g.world.thinkers.glow(gl).sector)
                .get(&g.world.level)
                .lightlevel as i32
                + GLOWSPEED) as i16;
            if (g.world.thinkers.glow(gl).sector)
                .get(&g.world.level)
                .lightlevel as i32
                >= g.world.thinkers.glow(gl).maxlight
            {
                (g.world.thinkers.glow(gl).sector)
                    .get_mut(&mut g.world.level)
                    .lightlevel = ((g.world.thinkers.glow(gl).sector)
                    .get(&g.world.level)
                    .lightlevel as i32
                    - GLOWSPEED) as i16;
                g.world.thinkers.glow_mut(gl).direction = -1;
            }
        }
        _ => {}
    };
}
pub fn P_SpawnGlowingLight(g: &mut GameState, sector: SectorRef) {
    let gl: SpecialRef = P_AddSpecial::<glow_t>(g);
    g.world.thinkers.glow_mut(gl).sector = sector;
    g.world.thinkers.glow_mut(gl).minlight =
        P_FindMinSurroundingLight(g, sector, sector.get(&g.world.level).lightlevel as i32);
    g.world.thinkers.glow_mut(gl).maxlight = sector.get(&g.world.level).lightlevel as i32;
    g.world.thinkers.glow_mut(gl).direction = -1;
    sector.get_mut(&mut g.world.level).special = 0_i16;
}
