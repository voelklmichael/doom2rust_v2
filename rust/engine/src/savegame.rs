//! Savegames: a header and the simulation state, both encoded with `postcard`.
//!
//! What is left out follows the original game, because it shows in how a loaded game plays:
//! monsters forget their targets, heights keep whole map units only, and paused lifts and
//! flickering fire lights are not stored. Level geometry that never changes is reloaded from
//! the WAD.
//!
//! The encoding has no field names, so bump `FORMAT` whenever a stored type changes.
use crate::game::GameState;
use crate::i_system::I_Error;
use crate::p_ceilng::P_AddActiveCeiling;
use crate::p_maputl::P_SetThingPosition;
use crate::p_mobj::P_RemoveMobj;
use crate::p_plats::P_AddActivePlat;
use crate::p_tick::{
    P_AddSpecial, P_AddThinker, P_InitThinkers, P_NewMobj, P_SetStasis, Sched, Thinker,
};
use crate::prelude::*;
use crate::sim::{AsSim, Sim};
use crate::types::*;
use serde::{Deserialize, Serialize};

const MAGIC: [u8; 4] = *b"D2RS";
const FORMAT: u16 = 1;

pub fn P_TempSaveGameFile(g: &mut Sim) -> String {
    ::alloc::format!("{}temp.dsg", g.d_main.savegamedir)
}
pub fn P_SaveGameFile(g: &mut Sim, slot: usize) -> String {
    ::alloc::format!("{}doomsav{}.dsg", g.d_main.savegamedir, slot)
}

/// What is needed to list a savegame and to start its level.
#[derive(Serialize, Deserialize)]
pub struct SaveHeader {
    magic: [u8; 4],
    format: u16,
    pub description: String,
    pub skill: skill_t,
    pub episode: usize,
    pub map: usize,
    pub playeringame: [bool; 4],
    pub leveltime: i32,
}

/// Everything that changed since the level was loaded.
#[derive(Serialize, Deserialize)]
pub struct SaveBody {
    players: [Option<player_t>; 4],
    sectors: Vec<SavedSector>,
    lines: Vec<SavedLine>,
    /// In thinker order, which decides the order they act in.
    mobjs: Vec<mobj_t>,
    specials: Vec<SavedSpecial>,
}

#[derive(Serialize, Deserialize)]
struct SavedSector {
    floor: i16,
    ceiling: i16,
    floorpic: i32,
    ceilingpic: i32,
    lightlevel: i32,
    special: i32,
    tag: i32,
}

#[derive(Serialize, Deserialize)]
struct SavedLine {
    flags: i32,
    special: i32,
    tag: i32,
    sides: [Option<SavedSide>; 2],
}

#[derive(Serialize, Deserialize)]
struct SavedSide {
    textureoffset: i16,
    rowoffset: i16,
    toptexture: i16,
    bottomtexture: i16,
    midtexture: i16,
}

#[derive(Serialize, Deserialize)]
enum SavedSpecial {
    /// The only special kept while paused.
    Ceiling {
        ceiling: ceiling_t,
        running: bool,
    },
    Door(vldoor_t),
    Floor(floormove_t),
    Plat(plat_t),
    LightFlash(lightflash_t),
    Strobe(strobe_t),
    Glow(glow_t),
}

/// The whole map units of a height or offset.
fn whole(x: Fixed) -> i16 {
    (x >> FRACBITS) as i16
}
fn from_whole(x: i16) -> Fixed {
    Fixed(i32::from(x) << FRACBITS)
}

/// Splits a savegame into its header and the rest; `None` if it is not one of ours.
fn read_header(data: &[u8]) -> Option<(SaveHeader, &[u8])> {
    let (header, rest) = postcard::take_from_bytes::<SaveHeader>(data).ok()?;
    (header.magic == MAGIC && header.format == FORMAT).then_some((header, rest))
}

/// The description the player gave a savegame, for the load and save menus.
pub fn read_description(data: &[u8]) -> Option<String> {
    Some(read_header(data)?.0.description)
}

/// Parses a savegame file. `Ok(None)` if it is not one this version can load.
pub fn parse(data: &[u8]) -> Result<Option<(SaveHeader, SaveBody)>, postcard::Error> {
    let Some((header, rest)) = read_header(data) else {
        return Ok(None);
    };
    Ok(Some((header, postcard::from_bytes(rest)?)))
}

/// The current game as a savegame file.
pub fn write(g: &mut GameState, description: &str) -> Vec<u8> {
    let header = SaveHeader {
        magic: MAGIC,
        format: FORMAT,
        description: description.to_string(),
        skill: g.rules.gameskill,
        episode: g.rules.gameepisode,
        map: g.rules.gamemap,
        playeringame: g.world.roster.playeringame,
        leveltime: g.world.thinkers.leveltime,
    };
    let body = snapshot(g);
    let data = postcard::to_allocvec(&header).and_then(|mut data| {
        data.extend(postcard::to_allocvec(&body)?);
        Ok(data)
    });
    data.unwrap_or_else(|e| I_Error(g, &::alloc::format!("Failed to encode savegame: {e}")))
}

fn snapshot(g: &GameState) -> SaveBody {
    let level = &g.world.level;
    let roster = &g.world.roster;
    let sectors = level.sectors[..level.numsectors]
        .iter()
        .map(|sector| SavedSector {
            floor: whole(sector.floorheight),
            ceiling: whole(sector.ceilingheight),
            floorpic: sector.floorpic,
            ceilingpic: sector.ceilingpic,
            lightlevel: sector.lightlevel,
            special: sector.special,
            tag: sector.tag,
        })
        .collect();
    let lines = level.lines[..level.numlines]
        .iter()
        .map(|line| SavedLine {
            flags: line.flags,
            special: line.special,
            tag: line.tag,
            sides: line.sidenum.map(|side| {
                side.map(|side| {
                    let side = &level.sides[side];
                    SavedSide {
                        textureoffset: whole(side.textureoffset),
                        rowoffset: whole(side.rowoffset),
                        toptexture: side.toptexture,
                        bottomtexture: side.bottomtexture,
                        midtexture: side.midtexture,
                    }
                })
            }),
        })
        .collect();

    let thinkers = &g.world.thinkers;
    let mobjs = (0..thinkers.thinkers.len())
        .map(|i| thinkers.thinker_mobj(i))
        .filter(|mobj| !mobj.is_none())
        .map(|mobj| *thinkers.mobj(mobj))
        .collect();
    let specials = thinkers
        .thinkers
        .iter()
        .filter_map(|slot| {
            if slot.sched == Sched::Removed {
                return None;
            }
            let running = slot.sched == Sched::Active;
            Some(match &slot.kind {
                Thinker::Ceiling(c) => SavedSpecial::Ceiling {
                    ceiling: **c,
                    running,
                },
                Thinker::Door(d) if running => SavedSpecial::Door(**d),
                Thinker::Floor(f) if running => SavedSpecial::Floor(**f),
                Thinker::Plat(p) if running => SavedSpecial::Plat(**p),
                Thinker::LightFlash(l) if running => SavedSpecial::LightFlash(**l),
                Thinker::Strobe(l) if running => SavedSpecial::Strobe(**l),
                Thinker::Glow(l) if running => SavedSpecial::Glow(**l),
                _ => return None,
            })
        })
        .collect();

    SaveBody {
        players: core::array::from_fn(|i| roster.playeringame[i].then(|| roster.players[i])),
        sectors,
        lines,
        mobjs,
        specials,
    }
}

/// Puts a saved state onto the freshly loaded level it was taken from.
pub fn restore(g: &mut GameState, save: SaveBody) {
    if save.sectors.len() != g.world.level.numsectors || save.lines.len() != g.world.level.numlines
    {
        I_Error(g, "Bad savegame: it was made on a different map");
    }
    restore_players(g, save.players);
    restore_level(g, save.sectors, save.lines);
    restore_mobjs(g, save.mobjs);
    restore_specials(&mut g.sim(), save.specials);
}

fn restore_players(g: &mut GameState, players: [Option<player_t>; 4]) {
    for (i, player) in players.into_iter().enumerate() {
        if let Some(player) = player {
            // the thing, message and attacker are unset; loading the things sets `mo`
            g.world.roster.players[i] = player;
        }
    }
}

fn restore_level(g: &mut GameState, sectors: Vec<SavedSector>, lines: Vec<SavedLine>) {
    let level = &mut g.world.level;
    for (sector, saved) in level.sectors.iter_mut().zip(sectors) {
        sector.floorheight = from_whole(saved.floor);
        sector.ceilingheight = from_whole(saved.ceiling);
        sector.floorpic = saved.floorpic;
        sector.ceilingpic = saved.ceilingpic;
        sector.lightlevel = saved.lightlevel;
        sector.special = saved.special;
        sector.tag = saved.tag;
        sector.specialdata = SpecialRef::NONE;
        sector.soundtarget = MobjRef::NONE;
    }
    for (line, saved) in level.lines.iter_mut().zip(lines) {
        line.flags = saved.flags;
        line.special = saved.special;
        line.tag = saved.tag;
        for (side, saved) in line.sidenum.into_iter().zip(saved.sides) {
            let (Some(side), Some(saved)) = (side, saved) else {
                continue;
            };
            let side = &mut level.sides[side];
            side.textureoffset = from_whole(saved.textureoffset);
            side.rowoffset = from_whole(saved.rowoffset);
            side.toptexture = saved.toptexture;
            side.bottomtexture = saved.bottomtexture;
            side.midtexture = saved.midtexture;
        }
    }
}

fn restore_mobjs(g: &mut GameState, mobjs: Vec<mobj_t>) {
    // drop the things the level started with
    for i in 0..g.world.thinkers.thinkers.len() {
        let mobj = g.world.thinkers.thinker_mobj(i);
        if !mobj.is_none() {
            P_RemoveMobj(&mut g.sim(), mobj);
        }
    }
    P_InitThinkers(&mut g.sim());

    for saved in mobjs {
        let mobj = P_NewMobj(&mut g.sim());
        let slot = g.world.thinkers.mobj_mut(mobj);
        let thinker = slot.thinker;
        *slot = saved;
        slot.thinker = thinker;
        slot.info = InfoRef::from_index(slot.type_0 as usize);
        let player = slot.player;
        if !player.is_none() {
            player.get_mut(&mut g.world.roster).mo = mobj;
        }
        P_SetThingPosition(&mut g.sim(), mobj);
        let sector = g
            .world
            .thinkers
            .mobj(mobj)
            .subsector
            .get(&g.world.level)
            .sector
            .get(&g.world.level);
        let (floorz, ceilingz) = (sector.floorheight, sector.ceilingheight);
        let slot = g.world.thinkers.mobj_mut(mobj);
        slot.floorz = floorz;
        slot.ceilingz = ceilingz;
        P_AddThinker(&mut g.sim(), mobj);
    }
}

fn restore_specials(g: &mut Sim, specials: Vec<SavedSpecial>) {
    for special in specials {
        match special {
            SavedSpecial::Ceiling { ceiling, running } => {
                let handle = P_AddSpecial::<ceiling_t>(g);
                *g.world.thinkers.ceiling_mut(handle) = ceiling;
                ceiling.sector.get_mut(&mut g.world.level).specialdata = handle;
                if !running {
                    P_SetStasis(g, handle, true);
                }
                P_AddActiveCeiling(g, handle);
            }
            SavedSpecial::Door(door) => {
                let handle = P_AddSpecial::<vldoor_t>(g);
                *g.world.thinkers.door_mut(handle) = door;
                door.sector.get_mut(&mut g.world.level).specialdata = handle;
            }
            SavedSpecial::Floor(floor) => {
                let handle = P_AddSpecial::<floormove_t>(g);
                *g.world.thinkers.floor_mut(handle) = floor;
                floor.sector.get_mut(&mut g.world.level).specialdata = handle;
            }
            SavedSpecial::Plat(plat) => {
                let handle = P_AddSpecial::<plat_t>(g);
                *g.world.thinkers.plat_mut(handle) = plat;
                plat.sector.get_mut(&mut g.world.level).specialdata = handle;
                P_AddActivePlat(g, handle);
            }
            SavedSpecial::LightFlash(flash) => {
                let handle = P_AddSpecial::<lightflash_t>(g);
                *g.world.thinkers.flash_mut(handle) = flash;
            }
            SavedSpecial::Strobe(strobe) => {
                let handle = P_AddSpecial::<strobe_t>(g);
                *g.world.thinkers.strobe_mut(handle) = strobe;
            }
            SavedSpecial::Glow(glow) => {
                let handle = P_AddSpecial::<glow_t>(g);
                *g.world.thinkers.glow_mut(handle) = glow;
            }
        }
    }
}
