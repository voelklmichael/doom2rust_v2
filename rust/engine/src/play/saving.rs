//! What a savegame keeps of the simulation: everything that changed since the level was loaded.
//!
//! What is left out follows the original game, because it shows in how a loaded game plays:
//! monsters forget their targets, heights keep whole map units only, and paused lifts and
//! flickering fire lights are not stored. Level geometry that never changes is reloaded from
//! the WAD.
use crate::error::DoomError;
use crate::play::level::Level;
use crate::play::lights::{Glow, LightFlash};
use crate::play::roster::RosterState;
use crate::play::sim::Sim;
use crate::play::spawning::remove_mobj;
use crate::play::thinkers::{Thinker, ThinkerState, Thinkers};
use crate::prelude::*;
use serde::{Deserialize, Serialize};

/// The version of the stored types. They are written without field names, so it changes with them.
pub const FORMAT: u16 = 14;

/// Everything that changed since the level was loaded.
#[derive(Serialize, Deserialize)]
pub struct SavedLevel {
    players: [Option<Player>; 4],
    sectors: Vec<SavedSector>,
    lines: Vec<SavedLine>,
    /// In thinker order, which decides the order they act in.
    mobjs: Vec<Mobj>,
    specials: Vec<SavedSpecial>,
}

#[derive(Serialize, Deserialize)]
struct SavedSector {
    floor: i16,
    ceiling: i16,
    floor_flat: usize,
    ceiling_flat: usize,
    light_level: i32,
    special: SectorSpecial,
    tag: i32,
}

#[derive(Serialize, Deserialize)]
struct SavedLine {
    flags: LineFlags,
    special: LineSpecial,
    tag: i32,
    sides: [Option<SavedSide>; 2],
}

#[derive(Serialize, Deserialize)]
struct SavedSide {
    column_offset: i16,
    row_offset: i16,
    top_texture: usize,
    bottom_texture: usize,
    middle_texture: usize,
}

#[derive(Serialize, Deserialize)]
enum SavedSpecial {
    /// The only special kept while paused.
    Ceiling {
        ceiling: Ceiling,
        running: bool,
    },
    Door(Door),
    Floor(FloorMover),
    Platform(Platform),
    LightFlash(LightFlash),
    Strobe(Strobe),
    Glow(Glow),
}

/// The whole map units of a height or offset.
fn whole(x: Fixed) -> i16 {
    (x >> FRACBITS) as i16
}

fn saved_sectors(level: &Level) -> Vec<SavedSector> {
    level.sectors[..level.sector_count]
        .iter()
        .map(|sector| SavedSector {
            floor: whole(sector.floor_height),
            ceiling: whole(sector.ceiling_height),
            floor_flat: sector.floor_flat,
            ceiling_flat: sector.ceiling_flat,
            light_level: sector.light_level,
            special: sector.special,
            tag: sector.tag,
        })
        .collect()
}

fn saved_lines(level: &Level) -> Vec<SavedLine> {
    level
        .lines
        .iter()
        .map(|line| SavedLine {
            flags: line.flags,
            special: line.special,
            tag: line.tag,
            sides: line.sides.map(|side| {
                side.map(|side| {
                    let side = &level.sides[side];
                    SavedSide {
                        column_offset: whole(side.column_offset),
                        row_offset: whole(side.row_offset),
                        top_texture: side.top_texture,
                        bottom_texture: side.bottom_texture,
                        middle_texture: side.middle_texture,
                    }
                })
            }),
        })
        .collect()
}

/// The specials that a savegame keeps: those that run, and paused ceilings.
fn saved_specials(thinkers: &Thinkers) -> Vec<SavedSpecial> {
    thinkers
        .thinkers
        .iter()
        .filter_map(|slot| {
            if slot.state == ThinkerState::Removed {
                return None;
            }
            let running = slot.state == ThinkerState::Active;
            Some(match &slot.kind {
                Thinker::Ceiling(c) => SavedSpecial::Ceiling {
                    ceiling: **c,
                    running,
                },
                Thinker::Door(d) if running => SavedSpecial::Door(**d),
                Thinker::Floor(f) if running => SavedSpecial::Floor(**f),
                Thinker::Platform(p) if running => SavedSpecial::Platform(**p),
                Thinker::LightFlash(l) if running => SavedSpecial::LightFlash(**l),
                Thinker::Strobe(l) if running => SavedSpecial::Strobe(**l),
                Thinker::Glow(l) if running => SavedSpecial::Glow(**l),
                _ => return None,
            })
        })
        .collect()
}

/// The state to be saved.
pub fn snapshot(g: &Sim) -> SavedLevel {
    let roster = &g.world.roster;
    let thinkers = &g.world.thinkers;
    SavedLevel {
        players: core::array::from_fn(|i| roster.in_game[i].then(|| roster.players[i].clone())),
        sectors: saved_sectors(&g.world.level),
        lines: saved_lines(&g.world.level),
        mobjs: thinkers.live_mobjs().map(|(_, mobj)| *mobj).collect(),
        specials: saved_specials(thinkers),
    }
}

/// Puts a saved state onto the freshly loaded level it was taken from.
pub fn restore(g: &mut Sim, save: SavedLevel) -> Result<(), DoomError> {
    if save.sectors.len() != g.world.level.sector_count
        || save.lines.len() != g.world.level.lines.len()
    {
        return Err(DoomError::SavegameOfOtherMap);
    }
    restore_players(&mut g.world.roster, save.players);
    restore_level(&mut g.world.level, save.sectors, save.lines);
    restore_mobjs(g, save.mobjs);
    restore_specials(g, save.specials);
    Ok(())
}

fn restore_players(roster: &mut RosterState, players: [Option<Player>; 4]) {
    for (i, player) in players.into_iter().enumerate() {
        if let Some(player) = player {
            // the thing, message and attacker are unset; loading the things sets `mo`
            roster.players[i] = player;
        }
    }
}

fn restore_level(world_level: &mut Level, sectors: Vec<SavedSector>, lines: Vec<SavedLine>) {
    let level = world_level;
    for (sector, saved) in level.sectors.iter_mut().zip(sectors) {
        sector.floor_height = Fixed::from_map(saved.floor);
        sector.ceiling_height = Fixed::from_map(saved.ceiling);
        sector.floor_flat = saved.floor_flat;
        sector.ceiling_flat = saved.ceiling_flat;
        sector.light_level = saved.light_level;
        sector.special = saved.special;
        sector.tag = saved.tag;
        sector.special_data = None;
        sector.sound_target = None;
    }
    for (line, saved) in level.lines.iter_mut().zip(lines) {
        line.flags = saved.flags;
        line.special = saved.special;
        line.tag = saved.tag;
        for (side, saved) in line.sides.into_iter().zip(saved.sides) {
            let (Some(side), Some(saved)) = (side, saved) else {
                continue;
            };
            let side = &mut level.sides[side];
            side.column_offset = Fixed::from_map(saved.column_offset);
            side.row_offset = Fixed::from_map(saved.row_offset);
            side.top_texture = saved.top_texture;
            side.bottom_texture = saved.bottom_texture;
            side.middle_texture = saved.middle_texture;
        }
    }
}

fn restore_mobjs(g: &mut Sim, mobjs: Vec<Mobj>) {
    // drop the things the level started with
    let old: Vec<MobjRef> = g.world.thinkers.live_mobjs().map(|(r, _)| r).collect();
    for mobj in old {
        remove_mobj(g, mobj);
    }
    g.world.thinkers.clear();

    for saved in mobjs {
        let mo = g.world.thinkers.add_mobj(saved);
        if let Some(player) = saved.player {
            g.world.roster[player].mo = Some(mo);
        }
        g.world.link_mobj(mo);
        let sector = g.world.level.sector_at(g.world[mo].subsector);
        let (floor_z, ceiling_z) = (sector.floor_height, sector.ceiling_height);
        let thing = &mut g.world[mo];
        thing.floor_z = floor_z;
        thing.ceiling_z = ceiling_z;
    }
}

fn restore_specials(g: &mut Sim, specials: Vec<SavedSpecial>) {
    for special in specials {
        let thinkers = &mut g.world.thinkers;
        match special {
            SavedSpecial::Ceiling { ceiling, running } => {
                let handle = thinkers.add_special(ceiling);
                if !running {
                    thinkers.set_paused(handle, true);
                }
                g.world.level[ceiling.sector].special_data = Some(handle);
                g.world.ceilings.add(handle);
            }
            SavedSpecial::Door(door) => {
                g.world.level[door.sector].special_data = Some(thinkers.add_special(door));
            }
            SavedSpecial::Floor(floor) => {
                g.world.level[floor.sector].special_data = Some(thinkers.add_special(floor));
            }
            SavedSpecial::Platform(platform) => {
                let handle = thinkers.add_special(platform);
                g.world.level[platform.sector].special_data = Some(handle);
                g.world.platforms.add(handle);
            }
            SavedSpecial::LightFlash(flash) => {
                thinkers.add_special(flash);
            }
            SavedSpecial::Strobe(strobe) => {
                thinkers.add_special(strobe);
            }
            SavedSpecial::Glow(glow) => {
                thinkers.add_special(glow);
            }
        }
    }
}
