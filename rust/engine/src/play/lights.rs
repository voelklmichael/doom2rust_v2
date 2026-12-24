//! Light effects: flicker, strobe, glow (C: p_lights.c).
use crate::game::random::play_random;
use crate::play::sim::Sim;
use crate::play::surroundings::{TaggedSectors, find_min_surrounding_light, surrounding};
use crate::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Copy, Clone)]
pub struct Fireflicker {
    pub sector: SectorRef,
    pub count: i32,
    pub max_light: i32,
    pub min_light: i32,
}

#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct LightFlash {
    pub sector: SectorRef,
    pub count: i32,
    pub max_light: i32,
    pub min_light: i32,
    pub max_time: i32,
    pub min_time: i32,
}

#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct Strobe {
    pub sector: SectorRef,
    pub count: i32,
    pub min_light: i32,
    pub max_light: i32,
    pub dark_time: i32,
    pub bright_time: i32,
}

#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct Glow {
    pub sector: SectorRef,
    pub min_light: i32,
    pub max_light: i32,
    pub direction: Direction,
}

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
    let amount = (play_random(g) & 3) * 16;
    let sector = &mut g.world.level[flicker.sector];
    sector.light_level = if sector.light_level - amount < flicker.min_light {
        flicker.min_light
    } else {
        flicker.max_light - amount
    };
}

/// Gives `sector` a flickering light.
pub fn spawn_fire_flicker(g: &mut Sim, sector: SectorRef) {
    g.world.level[sector].special = SectorSpecial::NONE;
    let light = g.world.level[sector].light_level;
    g.world.thinkers.add_special(Fireflicker {
        sector,
        count: 4,
        max_light: light,
        min_light: find_min_surrounding_light(&g.world.level, sector, light) + 16,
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
    let (light, time) = if sector.light_level == flash.max_light {
        (flash.min_light, flash.min_time)
    } else {
        (flash.max_light, flash.max_time)
    };
    sector.light_level = light;
    let count = (play_random(g) & time) + 1;
    g.world.thinkers.flash_mut(r).count = count;
}

/// Gives `sector` a randomly blinking light.
pub fn spawn_light_flash(g: &mut Sim, sector: SectorRef) {
    g.world.level[sector].special = SectorSpecial::NONE;
    let light = g.world.level[sector].light_level;
    let min_light = find_min_surrounding_light(&g.world.level, sector, light);
    let max_time = 64;
    let count = (play_random(g) & max_time) + 1;
    g.world.thinkers.add_special(LightFlash {
        sector,
        count,
        max_light: light,
        min_light,
        max_time,
        min_time: 7,
    });
}

/// Runs a strobe light for one tic.
pub fn think_strobe_flash(g: &mut Sim, r: SpecialRef) {
    let strobe = g.world.thinkers.strobe_mut(r);
    strobe.count -= 1;
    if strobe.count != 0 {
        return;
    }
    let sector = &mut g.world.level[strobe.sector];
    (sector.light_level, strobe.count) = if sector.light_level == strobe.min_light {
        (strobe.max_light, strobe.bright_time)
    } else {
        (strobe.min_light, strobe.dark_time)
    };
}

/// Gives `sector` a strobe light that is dark for `dark_time` tics. Those `in_sync` start in the
/// same tic, the others at a random time.
pub fn spawn_strobe_flash(g: &mut Sim, sector: SectorRef, dark_time: i32, in_sync: bool) {
    let max_light = g.world.level[sector].light_level;
    let mut min_light = find_min_surrounding_light(&g.world.level, sector, max_light);
    if min_light == max_light {
        min_light = 0;
    }
    g.world.level[sector].special = SectorSpecial::NONE;
    let count = if in_sync { 1 } else { (play_random(g) & 7) + 1 };
    g.world.thinkers.add_special(Strobe {
        sector,
        count,
        min_light,
        max_light,
        dark_time,
        bright_time: STROBEBRIGHT,
    });
}

/// Starts slow strobes in the sectors with `tag` that have no special running.
pub fn start_strobes(g: &mut Sim, tag: i32) {
    let mut tagged = TaggedSectors::new(tag);
    while let Some(sector) = tagged.next_idle(&g.world.level) {
        spawn_strobe_flash(g, sector, SLOWDARK, false);
    }
}

/// Sets the sectors with `tag` to the lowest light level around them.
pub fn turn_lights_off(g: &mut Sim, tag: i32) {
    let mut tagged = TaggedSectors::new(tag);
    while let Some(sector) = tagged.next(&g.world.level) {
        let light = g.world.level[sector].light_level;
        g.world.level[sector].light_level =
            find_min_surrounding_light(&g.world.level, sector, light);
    }
}

/// Sets the sectors with `tag` to `bright`, or for 0 to the highest light level around them.
pub fn turn_lights_on(g: &mut Sim, tag: i32, mut bright: i32) {
    let mut tagged = TaggedSectors::new(tag);
    while let Some(sector) = tagged.next(&g.world.level) {
        // vanilla bug, kept: the level found for one sector is used for the following ones
        if bright == 0 {
            bright = surrounding(&g.world.level, sector)
                .map(|other| other.light_level)
                .fold(0, i32::max);
        }
        g.world.level[sector].light_level = bright;
    }
}

/// Runs a glowing light for one tic.
pub fn think_glow(g: &mut Sim, r: SpecialRef) {
    let glow = g.world.thinkers.glow_mut(r);
    let light = &mut g.world.level[glow.sector].light_level;
    match glow.direction {
        Direction::Down => {
            *light -= GLOWSPEED;
            if *light <= glow.min_light {
                *light += GLOWSPEED;
                glow.direction = Direction::Up;
            }
        }
        Direction::Up => {
            *light += GLOWSPEED;
            if *light >= glow.max_light {
                *light -= GLOWSPEED;
                glow.direction = Direction::Down;
            }
        }
        Direction::Still | Direction::InitialWait => {}
    }
}

/// Gives `sector` a glowing light.
pub fn spawn_glowing_light(g: &mut Sim, sector: SectorRef) {
    let max_light = g.world.level[sector].light_level;
    let min_light = find_min_surrounding_light(&g.world.level, sector, max_light);
    g.world.thinkers.add_special(Glow {
        sector,
        min_light,
        max_light,
        direction: Direction::Down,
    });
    g.world.level[sector].special = SectorSpecial::NONE;
}
