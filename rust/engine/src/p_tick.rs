//! Thinker list and per-tic play simulation update (C: p_tick.c).
use crate::game::GameState;
use crate::p_ceilng::think_move_ceiling;
use crate::p_doors::think_vertical_door;
use crate::p_floor::think_move_floor;
use crate::p_lights::{think_fire_flicker, think_glow, think_light_flash, think_strobe_flash};
use crate::p_mobj::mobj_thinker;
use crate::p_mobj::respawn_specials;
use crate::p_plats::think_plat_raise;
use crate::p_spec::update_specials;
use crate::p_user::player_think;
use crate::prelude::*;
use crate::sim::AsSim;
use crate::sim::Sim;
use crate::types::*;
use crate::world::World;
use core::num::NonZeroU32;

/// Handle of a mobj in `g.world.thinkers.mobjs`: 1 + (generation << 24 | index). Indices are never reused within a
/// level and a removed mobj stays readable until the level ends. A handle of an earlier level is stale: it has
/// another generation, `Thinkers::get` finds nothing for it and indexing with it panics.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct MobjRef(pub NonZeroU32);
pub struct MobjEntry {
    pub mobj: Box<Mobj>,
}
/// One entry of the thinker list. Specials own their data; mobjs are kept in the arena.
pub enum Thinker {
    /// Slot freed during `run_thinkers` (compacted away at the end of the run).
    None,
    Mobj(MobjRef),
    Door(Box<Door>),
    Floor(Box<FloorMover>),
    Ceiling(Box<Ceiling>),
    Plat(Box<Plat>),
    FireFlicker(Box<Fireflicker>),
    LightFlash(Box<LightFlash>),
    Strobe(Box<Strobe>),
    Glow(Box<Glow>),
}
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Sched {
    Active,
    /// In the list but not run (paused ceilings and plats).
    Stasis,
    /// Marked by `remove_special`; freed when `run_thinkers` reaches it.
    Removed,
}
/// Handle of a special (door, floor, ...) in the thinker list: its serial number, counted from 1. The special
/// it refers to may be freed already.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct SpecialRef(u64);
pub struct ThinkerSlot {
    /// The number in the `SpecialRef` of a special, 0 for a mobj.
    serial: u64,
    pub kind: Thinker,
    pub sched: Sched,
}
/// Special types that live in the thinker list.
pub trait Special: Sized + Default {
    fn wrap(b: Box<Self>) -> Thinker;
}
macro_rules! special {
    ($t:ty, $v:ident) => {
        impl Special for $t {
            fn wrap(b: Box<Self>) -> Thinker {
                Thinker::$v(b)
            }
        }
    };
}
special!(Door, Door);
special!(FloorMover, Floor);
special!(Ceiling, Ceiling);
special!(Plat, Plat);
special!(Fireflicker, FireFlicker);
special!(LightFlash, LightFlash);
special!(Strobe, Strobe);
special!(Glow, Glow);

/// The accessors of one kind of special; `$get` only where something just reads it.
macro_rules! special_access {
    ($t:ty, $v:ident, $get_mut:ident $(, $get:ident)?) => {
        impl Thinkers {
            $(
                pub fn $get(&self, r: SpecialRef) -> &$t {
                    match &self.thinkers[self.special_idx(r)].kind {
                        Thinker::$v(b) => b,
                        _ => panic!("special of the wrong kind"),
                    }
                }
            )?
            pub fn $get_mut(&mut self, r: SpecialRef) -> &mut $t {
                let i = self.special_idx(r);
                match &mut self.thinkers[i].kind {
                    Thinker::$v(b) => b,
                    _ => panic!("special of the wrong kind"),
                }
            }
        }
    };
}
special_access!(Door, Door, door_mut, door);
special_access!(FloorMover, Floor, floor_mut, floor);
special_access!(Ceiling, Ceiling, ceiling_mut, ceiling);
special_access!(Plat, Plat, plat_mut, plat);
special_access!(Fireflicker, FireFlicker, flicker_mut);
special_access!(LightFlash, LightFlash, flash_mut);
special_access!(Strobe, Strobe, strobe_mut);
special_access!(Glow, Glow, glow_mut);

#[allow(deprecated)]
pub fn init_thinkers(thinkers: &mut Thinkers) {
    thinkers.thinkers.clear();
    thinkers.prev_mobjs = ::core::mem::take(&mut thinkers.mobjs);
    thinkers.mobj_gen = (thinkers.mobj_gen + 1) & 0xff;
}
/// Stores a new mobj, which is not yet in the thinker list (see `add_thinker`).
pub fn new_mobj(world: &mut World, mobj: Mobj) -> MobjRef {
    let thinkers = &mut world.thinkers;
    let id = (thinkers.mobj_gen << 24) | thinkers.mobjs.len() as u32;
    thinkers.mobjs.push(MobjEntry {
        mobj: Box::new(mobj),
    });
    MobjRef(NonZeroU32::MIN.saturating_add(id))
}
/// Puts a mobj created by `new_mobj` at the end of the thinker list.
pub fn add_thinker(g: &mut Sim, mobj: MobjRef) {
    g.world.thinkers.thinkers.push(ThinkerSlot {
        serial: 0,
        kind: Thinker::Mobj(mobj),
        sched: Sched::Active,
    });
}
/// Adds a zero-initialised special (the caller fills in the fields) at the end of the thinker list and
/// returns its handle, which resolves until `run_thinkers` frees it after `remove_special`.
pub fn add_special<T: Special>(g: &mut Sim) -> SpecialRef {
    g.world.thinkers.add_special(T::default())
}
impl Thinkers {
    /// Adds a special at the end of the thinker list.
    pub fn add_special<T: Special>(&mut self, special: T) -> SpecialRef {
        self.next_serial += 1;
        self.thinkers.push(ThinkerSlot {
            serial: self.next_serial,
            kind: T::wrap(Box::new(special)),
            sched: Sched::Active,
        });
        SpecialRef(self.next_serial)
    }
}
/// Marks a special for removal (it is freed when `run_thinkers` reaches it, never run again).
pub fn remove_special(g: &mut Sim, p: SpecialRef) {
    if let Some(slot) = g.world.thinkers.special_slot(p) {
        slot.sched = Sched::Removed;
    }
}
/// Pauses (`true`) or resumes (`false`) a special without removing it.
pub fn set_stasis(thinkers: &mut Thinkers, p: SpecialRef, stasis: bool) {
    if let Some(slot) = thinkers.special_slot(p) {
        slot.sched = if stasis { Sched::Stasis } else { Sched::Active };
    }
}
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum SpecialKind {
    Door,
    Floor,
    Ceiling,
    Plat,
    Other,
}
/// Kind and schedule state of the special `p`; a freed one is `Other` and `Removed`.
pub fn special_kind(thinkers: &mut Thinkers, p: SpecialRef) -> (SpecialKind, Sched) {
    match thinkers.special_slot(p) {
        Some(s) => (
            match s.kind {
                Thinker::Door(_) => SpecialKind::Door,
                Thinker::Floor(_) => SpecialKind::Floor,
                Thinker::Ceiling(_) => SpecialKind::Ceiling,
                Thinker::Plat(_) => SpecialKind::Plat,
                _ => SpecialKind::Other,
            },
            s.sched,
        ),
        None => (SpecialKind::Other, Sched::Removed),
    }
}
pub fn run_thinkers(g: &mut Sim) {
    // Thinkers added while running are appended and run in the same pass (as in the linked list).
    enum Run {
        Skip,
        Free,
        Mobj(MobjRef),
        Door(SpecialRef),
        Floor(SpecialRef),
        Ceiling(SpecialRef),
        Plat(SpecialRef),
        FireFlicker(SpecialRef),
        LightFlash(SpecialRef),
        Strobe(SpecialRef),
        Glow(SpecialRef),
    }
    // not a `for` loop: thinkers added while running must run in the same pass
    let mut i = 0;
    while i < g.world.thinkers.thinkers.len() {
        let slot = &mut g.world.thinkers.thinkers[i];
        let run = match &mut slot.kind {
            Thinker::None => Run::Skip,
            Thinker::Mobj(mobj) => Run::Mobj(*mobj),
            _ if slot.sched == Sched::Removed => Run::Free,
            _ if slot.sched == Sched::Stasis => Run::Skip,
            Thinker::Door(_) => Run::Door(SpecialRef(slot.serial)),
            Thinker::Floor(_) => Run::Floor(SpecialRef(slot.serial)),
            Thinker::Ceiling(_) => Run::Ceiling(SpecialRef(slot.serial)),
            Thinker::Plat(_) => Run::Plat(SpecialRef(slot.serial)),
            Thinker::FireFlicker(_) => Run::FireFlicker(SpecialRef(slot.serial)),
            Thinker::LightFlash(_) => Run::LightFlash(SpecialRef(slot.serial)),
            Thinker::Strobe(_) => Run::Strobe(SpecialRef(slot.serial)),
            Thinker::Glow(_) => Run::Glow(SpecialRef(slot.serial)),
        };
        match run {
            Run::Skip => {}
            Run::Free => {
                slot.kind = Thinker::None;
            }
            Run::Mobj(mobj) => {
                if g.world.thinkers[mobj].removed {
                    g.world.thinkers.thinkers[i].kind = Thinker::None;
                } else {
                    mobj_thinker(g, mobj);
                }
            }
            Run::Door(p) => think_vertical_door(g, p),
            Run::Floor(p) => think_move_floor(g, p),
            Run::Ceiling(p) => think_move_ceiling(g, p),
            Run::Plat(p) => think_plat_raise(g, p),
            Run::FireFlicker(p) => think_fire_flicker(g, p),
            Run::LightFlash(p) => think_light_flash(g, p),
            Run::Strobe(p) => think_strobe_flash(&mut g.world.thinkers, &mut g.world.level, p),
            Run::Glow(p) => think_glow(&mut g.world.thinkers, &mut g.world.level, p),
        }
        i += 1;
    }
    g.world
        .thinkers
        .thinkers
        .retain(|t| !matches!(t.kind, Thinker::None));
}
pub fn p_ticker(g: &mut GameState) {
    if g.g_game.paused {
        return;
    }
    if !g.rules.netgame
        && g.ui.menu.menuactive
        && !g.demo.demoplayback
        && g.world.roster.players[g.rules.consoleplayer].viewz != Fixed(1)
    {
        return;
    }
    for i in 0..MAXPLAYERS {
        if g.world.roster.playeringame[i] {
            player_think(&mut g.sim(), PlayerRef(i));
        }
    }
    run_thinkers(&mut g.sim());
    update_specials(&mut g.sim());
    respawn_specials(&mut g.sim());
    g.world.thinkers.leveltime += 1;
}

pub struct Thinkers {
    pub leveltime: i32,
    pub thinkers: Vec<ThinkerSlot>,
    pub mobjs: Vec<MobjEntry>,
    #[deprecated(
        note = "C compatibility: keeps the last level's mobjs readable, as C's stale pointers were"
    )]
    pub prev_mobjs: Vec<MobjEntry>,
    #[deprecated(note = "C compatibility: stands in for vanilla's static `dummy_mobj`")]
    pub dummy_mobj: Option<MobjRef>,
    /// Generation of the mobjs of this level (the upper 8 bits of the number in a `MobjRef`).
    pub mobj_gen: u32,
    pub next_serial: u64,
}
impl Thinkers {
    fn mobj_slot(&self, r: MobjRef) -> Option<usize> {
        let id = r.0.get() - 1;
        let index = (id & 0xff_ffff) as usize;
        (id >> 24 == self.mobj_gen && index < self.mobjs.len()).then_some(index)
    }
    /// `r`, unless it is of an earlier level.
    pub fn current(&self, r: Option<MobjRef>) -> Option<MobjRef> {
        r.filter(|&r| self.mobj_slot(r).is_some())
    }
    /// The mobj `r` refers to, if there is one in this level (which may be removed already).
    pub fn get(&self, r: Option<MobjRef>) -> Option<&Mobj> {
        self.current(r).map(|r| &self[r])
    }
    pub fn get_mut(&mut self, r: Option<MobjRef>) -> Option<&mut Mobj> {
        self.current(r).map(|r| &mut self[r])
    }
    /// Who `mobj` is after, or who fired it.
    pub fn target_of(&self, mobj: MobjRef) -> Option<MobjRef> {
        self.current(self[mobj].target)
    }
    /// The mobjs that are not removed, in thinker order.
    pub fn live_mobjs(&self) -> impl Iterator<Item = (MobjRef, &Mobj)> {
        self.thinkers
            .iter()
            .filter_map(|slot| match slot.kind {
                Thinker::Mobj(r) => Some((r, &self[r])),
                _ => None,
            })
            .filter(|(_, mobj)| !mobj.removed)
    }
    fn special_slot(&mut self, r: SpecialRef) -> Option<&mut ThinkerSlot> {
        self.thinkers.iter_mut().rev().find(|s| s.serial == r.0)
    }
    fn special_idx(&self, r: SpecialRef) -> usize {
        self.thinkers
            .iter()
            .rposition(|s| s.serial == r.0)
            .expect("freed special reference")
    }
    #[allow(deprecated)]
    pub const fn new() -> Self {
        Self {
            leveltime: 0,
            thinkers: Vec::new(),
            mobjs: Vec::new(),
            prev_mobjs: Vec::new(),
            dummy_mobj: None,
            mobj_gen: 0,
            next_serial: 0,
        }
    }
}

/// The mobj a reference stands for; panics for none or stale references.
impl core::ops::Index<MobjRef> for Thinkers {
    type Output = Mobj;
    fn index(&self, r: MobjRef) -> &Mobj {
        &self.mobjs[self.mobj_slot(r).expect("mobj of an earlier level")].mobj
    }
}
impl core::ops::IndexMut<MobjRef> for Thinkers {
    fn index_mut(&mut self, r: MobjRef) -> &mut Mobj {
        let i = self.mobj_slot(r).expect("mobj of an earlier level");
        &mut self.mobjs[i].mobj
    }
}
