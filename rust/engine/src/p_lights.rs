//! Light effects: flicker, strobe, glow (C: p_lights.c).
use crate::m_random::p_random;
use crate::p_setup::Level;
use crate::p_spec::{TaggedSectors, find_min_surrounding_light, surrounding};
use crate::p_tick::Thinkers;
use crate::sim::Sim;
use crate::types::*;

/// Light levels a glowing light changes by each tic.
const GLOWSPEED: i32 = 8;
/// Tics a strobe stays bright.
const STROBEBRIGHT: i32 = 5;
/// Tics a fast and a slow strobe stay dark.
pub const FASTDARK: i32 = 15;
pub const SLOWDARK: i32 = 35;

/// Runs a flickering light for one tic.
pub fn think_fire_flicker(g: &mut Sim, r: SpecialRef) {
    let flicker = g.world.thinkers.flicker_mut(r);
    flicker.count -= 1;
    if flicker.count != 0 {
        return;
    }
    flicker.count = 4;
    let flicker = *flicker;
    let amount = (p_random(g) & 3) * 16;
    let sector = &mut g.world.level[flicker.sector];
    sector.lightlevel = if sector.lightlevel - amount < flicker.minlight {
        flicker.minlight
    } else {
        flicker.maxlight - amount
    };
}

/// Gives `sector` a flickering light.
pub fn spawn_fire_flicker(g: &mut Sim, sector: SectorRef) {
    g.world.level[sector].special = SectorSpecial::NONE;
    let light = g.world.level[sector].lightlevel;
    g.world.thinkers.add_special(Fireflicker {
        sector,
        count: 4,
        maxlight: light,
        minlight: find_min_surrounding_light(&g.world.level, sector, light) + 16,
    });
}

/// Runs a randomly blinking light for one tic.
pub fn think_light_flash(g: &mut Sim, r: SpecialRef) {
    let flash = g.world.thinkers.flash_mut(r);
    flash.count -= 1;
    if flash.count != 0 {
        return;
    }
    let flash = *flash;
    let sector = &mut g.world.level[flash.sector];
    let (light, time) = if sector.lightlevel == flash.maxlight {
        (flash.minlight, flash.mintime)
    } else {
        (flash.maxlight, flash.maxtime)
    };
    sector.lightlevel = light;
    let count = (p_random(g) & time) + 1;
    g.world.thinkers.flash_mut(r).count = count;
}

/// Gives `sector` a randomly blinking light.
pub fn spawn_light_flash(g: &mut Sim, sector: SectorRef) {
    g.world.level[sector].special = SectorSpecial::NONE;
    let light = g.world.level[sector].lightlevel;
    let minlight = find_min_surrounding_light(&g.world.level, sector, light);
    let maxtime = 64;
    let count = (p_random(g) & maxtime) + 1;
    g.world.thinkers.add_special(LightFlash {
        sector,
        count,
        maxlight: light,
        minlight,
        maxtime,
        mintime: 7,
    });
}

/// Runs a strobe light for one tic.
pub fn think_strobe_flash(thinkers: &mut Thinkers, level: &mut Level, r: SpecialRef) {
    let strobe = thinkers.strobe_mut(r);
    strobe.count -= 1;
    if strobe.count != 0 {
        return;
    }
    let sector = &mut level[strobe.sector];
    (sector.lightlevel, strobe.count) = if sector.lightlevel == strobe.minlight {
        (strobe.maxlight, strobe.brighttime)
    } else {
        (strobe.minlight, strobe.darktime)
    };
}

/// Gives `sector` a strobe light that is dark for `darktime` tics. Those `in_sync` start in the
/// same tic, the others at a random time.
pub fn spawn_strobe_flash(g: &mut Sim, sector: SectorRef, darktime: i32, in_sync: bool) {
    let maxlight = g.world.level[sector].lightlevel;
    let mut minlight = find_min_surrounding_light(&g.world.level, sector, maxlight);
    if minlight == maxlight {
        minlight = 0;
    }
    g.world.level[sector].special = SectorSpecial::NONE;
    let count = if in_sync { 1 } else { (p_random(g) & 7) + 1 };
    g.world.thinkers.add_special(Strobe {
        sector,
        count,
        minlight,
        maxlight,
        darktime,
        brighttime: STROBEBRIGHT,
    });
}

/// Starts slow strobes in the sectors with `tag` that have no special running.
pub fn ev_start_light_strobing(g: &mut Sim, tag: i32) {
    let mut tagged = TaggedSectors::new(tag);
    while let Some(sector) = tagged.next_idle(&g.world.level) {
        spawn_strobe_flash(g, sector, SLOWDARK, false);
    }
}

/// Sets the sectors with `tag` to the lowest light level around them.
pub fn ev_turn_tag_lights_off(g: &mut Sim, tag: i32) {
    let mut tagged = TaggedSectors::new(tag);
    while let Some(sector) = tagged.next(&g.world.level) {
        let light = g.world.level[sector].lightlevel;
        g.world.level[sector].lightlevel =
            find_min_surrounding_light(&g.world.level, sector, light);
    }
}

/// Sets the sectors with `tag` to `bright`, or for 0 to the highest light level around them.
pub fn ev_light_turn_on(g: &mut Sim, tag: i32, mut bright: i32) {
    let mut tagged = TaggedSectors::new(tag);
    while let Some(sector) = tagged.next(&g.world.level) {
        // vanilla bug, kept: the level found for one sector is used for the following ones
        if bright == 0 {
            bright = surrounding(&g.world.level, sector)
                .map(|other| other.lightlevel)
                .fold(0, i32::max);
        }
        g.world.level[sector].lightlevel = bright;
    }
}

/// Runs a glowing light for one tic.
pub fn think_glow(thinkers: &mut Thinkers, level: &mut Level, r: SpecialRef) {
    let glow = thinkers.glow_mut(r);
    let light = &mut level[glow.sector].lightlevel;
    match glow.direction {
        Direction::Down => {
            *light -= GLOWSPEED;
            if *light <= glow.minlight {
                *light += GLOWSPEED;
                glow.direction = Direction::Up;
            }
        }
        Direction::Up => {
            *light += GLOWSPEED;
            if *light >= glow.maxlight {
                *light -= GLOWSPEED;
                glow.direction = Direction::Down;
            }
        }
        Direction::Still | Direction::InitialWait => {}
    }
}

/// Gives `sector` a glowing light.
pub fn spawn_glowing_light(g: &mut Sim, sector: SectorRef) {
    let maxlight = g.world.level[sector].lightlevel;
    let minlight = find_min_surrounding_light(&g.world.level, sector, maxlight);
    g.world.thinkers.add_special(Glow {
        sector,
        minlight,
        maxlight,
        direction: Direction::Down,
    });
    g.world.level[sector].special = SectorSpecial::NONE;
}
