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
use serde::{Deserialize, Serialize};

/// Reference to a mobj stored in a field (`target`, `tracer`, `player.mo`, ...): its arena id (generation << 24 | index) + 1, 0 = none.
/// 8 bytes like the C pointer it replaces, so `mobj_t`/`sector_t` keep their C sizes (zone layout).
/// Resolve with `PTickState::mobj_ptr`.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct MobjRef(pub u64);
impl MobjRef {
    pub const NONE: MobjRef = MobjRef(0);
    pub fn is_none(self) -> bool {
        self.0 == 0
    }
    /// The referenced mobj, or null.
    pub fn ptr(self, t: &Thinkers) -> *mut Mobj {
        t.mobj_ptr(self)
    }
}
/// Stable handle of a mobj in `g.world.thinkers.mobjs`. Ids are never reused within a level; a removed
/// mobj stays in the arena (its data keeps being readable through stale references) until the level
/// after the next one is set up.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct MobjId(pub u32);
pub struct MobjEntry {
    pub mobj: Box<Mobj>,
}
/// One entry of the thinker list. Specials own their data; mobjs are still zone memory.
pub enum Thinker {
    /// Slot freed during `run_thinkers` (compacted away at the end of the run).
    None,
    Mobj(MobjId),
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
    /// In the list but not run (paused ceilings/plats; C: `function == NULL`).
    Stasis,
    /// Marked by `remove_special`; freed when `run_thinkers` reaches it (C: `function == -1`).
    Removed,
}
/// Handle of a special (door, floor, ...) in the thinker list (its serial number, 0 = none); a
/// handle of a freed special resolves to null. Used for `sector.specialdata`.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct SpecialRef(pub u64);
impl SpecialRef {
    pub const NONE: SpecialRef = SpecialRef(0);
    pub fn is_none(self) -> bool {
        self.0 == 0
    }
}
pub struct ThinkerSlot {
    pub serial: u64,
    pub kind: Thinker,
    pub sched: Sched,
}
impl Thinker {}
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

macro_rules! special_access {
    ($get:ident, $get_mut:ident, $t:ty, $v:ident) => {
        impl Thinkers {
            pub fn $get(&self, r: SpecialRef) -> &$t {
                match &self.thinkers[self.special_idx(r)].kind {
                    Thinker::$v(b) => b,
                    _ => panic!("special of the wrong kind"),
                }
            }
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
special_access!(door, door_mut, Door, Door);
special_access!(floor, floor_mut, FloorMover, Floor);
special_access!(ceiling, ceiling_mut, Ceiling, Ceiling);
special_access!(plat, plat_mut, Plat, Plat);
special_access!(flicker, flicker_mut, Fireflicker, FireFlicker);
special_access!(flash, flash_mut, LightFlash, LightFlash);
special_access!(strobe, strobe_mut, Strobe, Strobe);
special_access!(glow, glow_mut, Glow, Glow);

#[allow(deprecated)]
pub fn init_thinkers(thinkers: &mut crate::p_tick::Thinkers) {
    thinkers.thinkers.clear();
    // Old mobjs may still be referenced for a moment (players[].mo.ptr(thinkers) of the previous level, ...):
    // keep the previous arena alive for one more level.
    thinkers.prev_mobjs = ::core::mem::take(&mut thinkers.mobjs);
    thinkers.mobj_gen = (thinkers.mobj_gen + 1) & 0xff;
}
/// Allocates a zeroed mobj in the arena (not yet in the thinker list; see `add_thinker`).
pub fn new_mobj(g: &mut Sim) -> MobjRef {
    let mut b: Box<Mobj> = Box::new(crate::p_mobj::mobj_zero());
    b.thinker.id = (g.world.thinkers.mobj_gen << 24) | g.world.thinkers.mobjs.len() as u32;
    let r = MobjRef(b.thinker.id as u64 + 1);
    g.world.thinkers.mobjs.push(MobjEntry { mobj: b });
    r
}
/// Adds a mobj created by `new_mobj` (its embedded `thinker_t` is the first field).
pub fn add_thinker(g: &mut Sim, mobj: MobjRef) {
    let id = (mobj.0 - 1) & 0xff_ffff;
    g.world.thinkers.thinkers.push(ThinkerSlot {
        serial: 0,
        kind: Thinker::Mobj(MobjId(id as u32)),
        sched: Sched::Active,
    });
}
/// Adds a zero-initialised special (the caller fills in the fields) at the end of the thinker list and
/// returns a pointer to its heap data, which stays valid until `run_thinkers` frees it after
/// `remove_special`.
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
pub fn set_stasis(thinkers: &mut crate::p_tick::Thinkers, p: SpecialRef, stasis: bool) {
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
/// Kind and schedule state of the special `p` points to (C: the thinker's function pointer).
pub fn special_kind(thinkers: &mut crate::p_tick::Thinkers, p: SpecialRef) -> (SpecialKind, Sched) {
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
        Mobj(MobjId),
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
            Thinker::Mobj(id) => Run::Mobj(*id),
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
            Run::Mobj(id) => {
                let th = g.world.thinkers.mobjs[id.0 as usize].mobj.thinker;
                if th.removed {
                    g.world.thinkers.thinkers[i].kind = Thinker::None;
                } else {
                    mobj_thinker(g, MobjRef(th.id as u64 + 1));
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
            player_think(&mut g.sim(), PlayerRef::from_index(i));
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
    /// Generation of the current arena (bits 24..32 of a mobj id): references from earlier levels resolve to none.
    #[deprecated(note = "C compatibility: stands in for vanilla's static `dummy_mobj`")]
    pub dummy_mobj: MobjRef,
    pub mobj_gen: u32,
    pub next_serial: u64,
}
impl Thinkers {
    fn mobj_slot(&self, r: MobjRef) -> Option<usize> {
        match r.0.checked_sub(1) {
            Some(v)
                if (v >> 24) as u32 == self.mobj_gen
                    && ((v & 0xff_ffff) as usize) < self.mobjs.len() =>
            {
                Some((v & 0xff_ffff) as usize)
            }
            _ => None,
        }
    }
    /// True if `r` refers to a mobj of the current arena (removed mobjs included).
    pub fn alive(&self, r: MobjRef) -> bool {
        self.mobj_slot(r).is_some()
    }
    /// Safe access to the mobj `r` refers to; panics for none/stale references (C: null dereference).
    /// The live (not removed) mobj at list index `i`, or none for freed slots, removed mobjs and specials.
    pub fn thinker_mobj(&self, i: usize) -> MobjRef {
        match self.thinkers[i].kind {
            Thinker::Mobj(id) => {
                let m = &*self.mobjs[id.0 as usize].mobj;
                if m.thinker.removed {
                    MobjRef::NONE
                } else {
                    MobjRef(m.thinker.id as u64 + 1)
                }
            }
            _ => MobjRef::NONE,
        }
    }
    /// The mobj `r` refers to, or null (also for references into an earlier level's arena).
    pub fn mobj_ptr(&self, r: MobjRef) -> *mut Mobj {
        let v = match r.0.checked_sub(1) {
            Some(v) if (v >> 24) as u32 == self.mobj_gen => v,
            _ => return ::core::ptr::null_mut(),
        };
        match self.mobjs.get((v & 0xff_ffff) as usize) {
            Some(e) => &*e.mobj as *const Mobj as *mut Mobj,
            None => ::core::ptr::null_mut(),
        }
    }
    fn special_slot(&mut self, r: SpecialRef) -> Option<&mut ThinkerSlot> {
        if r.is_none() {
            return None;
        }
        self.thinkers.iter_mut().rev().find(|s| s.serial == r.0)
    }
    fn special_idx(&self, r: SpecialRef) -> usize {
        self.thinkers
            .iter()
            .rposition(|s| s.serial == r.0 && r.0 != 0)
            .expect("null or freed special reference")
    }
    #[allow(deprecated)]
    pub const fn new() -> Self {
        Self {
            leveltime: 0,
            thinkers: Vec::new(),
            mobjs: Vec::new(),
            prev_mobjs: Vec::new(),
            dummy_mobj: MobjRef::NONE,
            mobj_gen: 0,
            next_serial: 0,
        }
    }
}

impl core::ops::Index<MobjRef> for Thinkers {
    type Output = Mobj;
    fn index(&self, r: MobjRef) -> &Mobj {
        &self.mobjs[self.mobj_slot(r).expect("null mobj reference")].mobj
    }
}
impl core::ops::IndexMut<MobjRef> for Thinkers {
    fn index_mut(&mut self, r: MobjRef) -> &mut Mobj {
        let i = self.mobj_slot(r).expect("null mobj reference");
        &mut self.mobjs[i].mobj
    }
}
