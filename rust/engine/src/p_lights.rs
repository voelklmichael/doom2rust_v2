//! Light effects: flicker, strobe, glow (C: p_lights.c).
use crate::m_random::p_random;
use crate::p_spec::{find_min_surrounding_light, find_sector_from_line_tag, get_next_sector};
use crate::p_tick::add_special;
use crate::sim::Sim;
use crate::types::LineRef;
use crate::types::SectorRef;
use crate::types::*;
pub fn think_fire_flicker(g: &mut Sim, flick: SpecialRef) {
    g.world.thinkers.flicker_mut(flick).count -= 1;
    if g.world.thinkers.flicker(flick).count != 0 {
        return;
    }
    let amount: i32 = (p_random(g) & 3) * 16;
    if (g.world.thinkers.flicker(flick).sector)
        .get(&g.world.level)
        .lightlevel
        - amount
        < g.world.thinkers.flicker(flick).minlight
    {
        (g.world.thinkers.flicker(flick).sector)
            .get_mut(&mut g.world.level)
            .lightlevel = g.world.thinkers.flicker(flick).minlight;
    } else {
        (g.world.thinkers.flicker(flick).sector)
            .get_mut(&mut g.world.level)
            .lightlevel = g.world.thinkers.flicker(flick).maxlight - amount;
    }
    g.world.thinkers.flicker_mut(flick).count = 4;
}
pub fn spawn_fire_flicker(g: &mut Sim, sector: SectorRef) {
    sector.get_mut(&mut g.world.level).special = SectorSpecial::NONE;
    let flick: SpecialRef = add_special::<Fireflicker>(g);
    g.world.thinkers.flicker_mut(flick).sector = sector;
    g.world.thinkers.flicker_mut(flick).maxlight = sector.get(&g.world.level).lightlevel;
    g.world.thinkers.flicker_mut(flick).minlight = find_min_surrounding_light(
        &g.world.level,
        sector,
        sector.get(&g.world.level).lightlevel,
    ) + 16;
    g.world.thinkers.flicker_mut(flick).count = 4;
}
pub fn think_light_flash(g: &mut Sim, flash: SpecialRef) {
    g.world.thinkers.flash_mut(flash).count -= 1;
    if g.world.thinkers.flash(flash).count != 0 {
        return;
    }
    if (g.world.thinkers.flash(flash).sector)
        .get(&g.world.level)
        .lightlevel
        == g.world.thinkers.flash(flash).maxlight
    {
        (g.world.thinkers.flash(flash).sector)
            .get_mut(&mut g.world.level)
            .lightlevel = g.world.thinkers.flash(flash).minlight;
        g.world.thinkers.flash_mut(flash).count =
            (p_random(g) & g.world.thinkers.flash(flash).mintime) + 1;
    } else {
        (g.world.thinkers.flash(flash).sector)
            .get_mut(&mut g.world.level)
            .lightlevel = g.world.thinkers.flash(flash).maxlight;
        g.world.thinkers.flash_mut(flash).count =
            (p_random(g) & g.world.thinkers.flash(flash).maxtime) + 1;
    };
}
pub fn spawn_light_flash(g: &mut Sim, sector: SectorRef) {
    sector.get_mut(&mut g.world.level).special = SectorSpecial::NONE;
    let flash: SpecialRef = add_special::<LightFlash>(g);
    g.world.thinkers.flash_mut(flash).sector = sector;
    g.world.thinkers.flash_mut(flash).maxlight = sector.get(&g.world.level).lightlevel;
    g.world.thinkers.flash_mut(flash).minlight = find_min_surrounding_light(
        &g.world.level,
        sector,
        sector.get(&g.world.level).lightlevel,
    );
    g.world.thinkers.flash_mut(flash).maxtime = 64;
    g.world.thinkers.flash_mut(flash).mintime = 7;
    g.world.thinkers.flash_mut(flash).count =
        (p_random(g) & g.world.thinkers.flash(flash).maxtime) + 1;
}
pub fn think_strobe_flash(g: &mut Sim, flash: SpecialRef) {
    g.world.thinkers.strobe_mut(flash).count -= 1;
    if g.world.thinkers.strobe(flash).count != 0 {
        return;
    }
    if (g.world.thinkers.strobe(flash).sector)
        .get(&g.world.level)
        .lightlevel
        == g.world.thinkers.strobe(flash).minlight
    {
        (g.world.thinkers.strobe(flash).sector)
            .get_mut(&mut g.world.level)
            .lightlevel = g.world.thinkers.strobe(flash).maxlight;
        g.world.thinkers.strobe_mut(flash).count = g.world.thinkers.strobe(flash).brighttime;
    } else {
        (g.world.thinkers.strobe(flash).sector)
            .get_mut(&mut g.world.level)
            .lightlevel = g.world.thinkers.strobe(flash).minlight;
        g.world.thinkers.strobe_mut(flash).count = g.world.thinkers.strobe(flash).darktime;
    };
}
pub fn spawn_strobe_flash(g: &mut Sim, sector: SectorRef, fast_or_slow: i32, in_sync: i32) {
    let flash: SpecialRef = add_special::<Strobe>(g);
    g.world.thinkers.strobe_mut(flash).sector = sector;
    g.world.thinkers.strobe_mut(flash).darktime = fast_or_slow;
    g.world.thinkers.strobe_mut(flash).brighttime = STROBEBRIGHT;
    g.world.thinkers.strobe_mut(flash).maxlight = sector.get(&g.world.level).lightlevel;
    g.world.thinkers.strobe_mut(flash).minlight = find_min_surrounding_light(
        &g.world.level,
        sector,
        sector.get(&g.world.level).lightlevel,
    );
    if g.world.thinkers.strobe(flash).minlight == g.world.thinkers.strobe(flash).maxlight {
        g.world.thinkers.strobe_mut(flash).minlight = 0;
    }
    sector.get_mut(&mut g.world.level).special = SectorSpecial::NONE;
    if in_sync == 0 {
        g.world.thinkers.strobe_mut(flash).count = (p_random(g) & 7) + 1;
    } else {
        g.world.thinkers.strobe_mut(flash).count = 1;
    };
}
pub fn ev_start_light_strobing(g: &mut Sim, line: LineRef) {
    let mut secnum: Option<SectorRef> = None;
    loop {
        secnum = find_sector_from_line_tag(g, line, secnum);
        let Some(found) = secnum else {
            break;
        };
        let sec: SectorRef = found;
        if !sec.get(&g.world.level).specialdata.is_none() {
            continue;
        }
        spawn_strobe_flash(g, sec, SLOWDARK, 0);
    }
}
pub fn ev_turn_tag_lights_off(g: &mut Sim, line: LineRef) {
    let mut sector: SectorRef = SectorRef(0);
    let mut j: usize = 0;
    while j < g.world.level.numsectors {
        if sector.get(&g.world.level).tag == line.get(&g.world.level).tag {
            let mut min: i32 = sector.get(&g.world.level).lightlevel;
            for i in 0..sector.get(&g.world.level).linecount {
                let templine: LineRef = sector.line(&g.world.level, i);
                let tsec: SectorRef = get_next_sector(&g.world.level, templine, sector);
                if !tsec.is_none() && tsec.get(&g.world.level).lightlevel < min {
                    min = tsec.get(&g.world.level).lightlevel;
                }
            }
            sector.get_mut(&mut g.world.level).lightlevel = min;
        }
        j += 1;
        sector = SectorRef(sector.0 + 1);
    }
}
pub fn ev_light_turn_on(g: &mut Sim, line: LineRef, mut bright: i32) {
    let mut sector: SectorRef = SectorRef(0);
    let mut i: usize = 0;
    while i < g.world.level.numsectors {
        if sector.get(&g.world.level).tag == line.get(&g.world.level).tag {
            if bright == 0 {
                for j in 0..sector.get(&g.world.level).linecount {
                    let templine: LineRef = sector.line(&g.world.level, j);
                    let temp: SectorRef = get_next_sector(&g.world.level, templine, sector);
                    if !temp.is_none() && temp.get(&g.world.level).lightlevel > bright {
                        bright = temp.get(&g.world.level).lightlevel;
                    }
                }
            }
            sector.get_mut(&mut g.world.level).lightlevel = bright;
        }
        i += 1;
        sector = SectorRef(sector.0 + 1);
    }
}
pub fn think_glow(g: &mut Sim, gl: SpecialRef) {
    match g.world.thinkers.glow(gl).direction {
        Direction::Down => {
            (g.world.thinkers.glow(gl).sector)
                .get_mut(&mut g.world.level)
                .lightlevel = (g.world.thinkers.glow(gl).sector)
                .get(&g.world.level)
                .lightlevel
                - GLOWSPEED;
            if (g.world.thinkers.glow(gl).sector)
                .get(&g.world.level)
                .lightlevel
                <= g.world.thinkers.glow(gl).minlight
            {
                (g.world.thinkers.glow(gl).sector)
                    .get_mut(&mut g.world.level)
                    .lightlevel = (g.world.thinkers.glow(gl).sector)
                    .get(&g.world.level)
                    .lightlevel
                    + GLOWSPEED;
                g.world.thinkers.glow_mut(gl).direction = Direction::Up;
            }
        }
        Direction::Up => {
            (g.world.thinkers.glow(gl).sector)
                .get_mut(&mut g.world.level)
                .lightlevel = (g.world.thinkers.glow(gl).sector)
                .get(&g.world.level)
                .lightlevel
                + GLOWSPEED;
            if (g.world.thinkers.glow(gl).sector)
                .get(&g.world.level)
                .lightlevel
                >= g.world.thinkers.glow(gl).maxlight
            {
                (g.world.thinkers.glow(gl).sector)
                    .get_mut(&mut g.world.level)
                    .lightlevel = (g.world.thinkers.glow(gl).sector)
                    .get(&g.world.level)
                    .lightlevel
                    - GLOWSPEED;
                g.world.thinkers.glow_mut(gl).direction = Direction::Down;
            }
        }
        _ => {}
    };
}
pub fn spawn_glowing_light(g: &mut Sim, sector: SectorRef) {
    let gl: SpecialRef = add_special::<Glow>(g);
    g.world.thinkers.glow_mut(gl).sector = sector;
    g.world.thinkers.glow_mut(gl).minlight = find_min_surrounding_light(
        &g.world.level,
        sector,
        sector.get(&g.world.level).lightlevel,
    );
    g.world.thinkers.glow_mut(gl).maxlight = sector.get(&g.world.level).lightlevel;
    g.world.thinkers.glow_mut(gl).direction = Direction::Down;
    sector.get_mut(&mut g.world.level).special = SectorSpecial::NONE;
}

pub const GLOWSPEED: i32 = 8;
pub const STROBEBRIGHT: i32 = 5;
