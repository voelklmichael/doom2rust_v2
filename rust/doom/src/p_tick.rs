//! Thinker list and per-tic play simulation update (C: p_tick.c).
use crate::src::game::GameState;
use crate::src::p_ceilng::T_MoveCeiling;
use crate::src::p_doors::T_VerticalDoor;
use crate::src::p_floor::T_MoveFloor;
use crate::src::p_lights::{T_FireFlicker, T_Glow, T_LightFlash, T_StrobeFlash};
use crate::src::p_mobj::P_MobjThinker;
use crate::src::p_mobj::P_RespawnSpecials;
use crate::src::p_plats::T_PlatRaise;
use crate::src::p_spec::P_UpdateSpecials;
use crate::src::p_user::P_PlayerThink;
use crate::types::*;

/// Reference to a mobj stored in a field (`target`, `tracer`, `player.mo`, ...): its arena id (generation << 24 | index) + 1, 0 = none.
/// 8 bytes like the C pointer it replaces, so `mobj_t`/`sector_t` keep their C sizes (zone layout).
/// Resolve with `PTickState::mobj_ptr`.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
#[repr(transparent)]
pub struct MobjRef(pub u64);
impl MobjRef {
    pub const NONE: MobjRef = MobjRef(0);
    pub fn is_none(self) -> bool {
        self.0 == 0
    }
    /// The referenced mobj, or null.
    pub fn ptr(self, t: &PTickState) -> *mut mobj_t {
        t.mobj_ptr(self)
    }
}
/// Stable handle of a mobj in `g.p_tick.mobjs`. Ids are never reused within a level; a removed
/// mobj stays in the arena (its data keeps being readable through stale references) until the level
/// after the next one is set up.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct MobjId(pub u32);
pub struct MobjEntry {
    pub mobj: Box<mobj_t>,
}
/// One entry of the thinker list. Specials own their data; mobjs are still zone memory.
pub enum Thinker {
    /// Slot freed during `P_RunThinkers` (compacted away at the end of the run).
    None,
    Mobj(MobjId),
    Door(Box<vldoor_t>),
    Floor(Box<floormove_t>),
    Ceiling(Box<ceiling_t>),
    Plat(Box<plat_t>),
    FireFlicker(Box<fireflicker_t>),
    LightFlash(Box<lightflash_t>),
    Strobe(Box<strobe_t>),
    Glow(Box<glow_t>),
}
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Sched {
    Active,
    /// In the list but not run (paused ceilings/plats; C: `function == NULL`).
    Stasis,
    /// Marked by `P_RemoveSpecial`; freed when `P_RunThinkers` reaches it (C: `function == -1`).
    Removed,
}
/// Handle of a special (door, floor, ...) in the thinker list (its serial number, 0 = none); a
/// handle of a freed special resolves to null. Used for `sector.specialdata`.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
#[repr(transparent)]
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
impl Thinker {
    fn special_addr(&self) -> *const ::core::ffi::c_void {
        match self {
            Thinker::None | Thinker::Mobj(_) => ::core::ptr::null(),
            Thinker::Door(b) => &**b as *const vldoor_t as *const ::core::ffi::c_void,
            Thinker::Floor(b) => &**b as *const floormove_t as *const ::core::ffi::c_void,
            Thinker::Ceiling(b) => &**b as *const ceiling_t as *const ::core::ffi::c_void,
            Thinker::Plat(b) => &**b as *const plat_t as *const ::core::ffi::c_void,
            Thinker::FireFlicker(b) => &**b as *const fireflicker_t as *const ::core::ffi::c_void,
            Thinker::LightFlash(b) => &**b as *const lightflash_t as *const ::core::ffi::c_void,
            Thinker::Strobe(b) => &**b as *const strobe_t as *const ::core::ffi::c_void,
            Thinker::Glow(b) => &**b as *const glow_t as *const ::core::ffi::c_void,
        }
    }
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
special!(vldoor_t, Door);
special!(floormove_t, Floor);
special!(ceiling_t, Ceiling);
special!(plat_t, Plat);
special!(fireflicker_t, FireFlicker);
special!(lightflash_t, LightFlash);
special!(strobe_t, Strobe);
special!(glow_t, Glow);

macro_rules! special_access {
    ($get:ident, $get_mut:ident, $t:ty, $v:ident) => {
        impl PTickState {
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
special_access!(door, door_mut, vldoor_t, Door);
special_access!(floor, floor_mut, floormove_t, Floor);
special_access!(ceiling, ceiling_mut, ceiling_t, Ceiling);
special_access!(plat, plat_mut, plat_t, Plat);
special_access!(flicker, flicker_mut, fireflicker_t, FireFlicker);
special_access!(flash, flash_mut, lightflash_t, LightFlash);
special_access!(strobe, strobe_mut, strobe_t, Strobe);
special_access!(glow, glow_mut, glow_t, Glow);

pub fn P_InitThinkers(g: &mut GameState) {
    g.p_tick.thinkers.clear();
    // Old mobjs may still be referenced for a moment (players[].mo.ptr(&g.p_tick) of the previous level, ...):
    // keep the previous arena alive for one more level.
    g.p_tick.prev_mobjs = ::core::mem::take(&mut g.p_tick.mobjs);
    g.p_tick.mobj_gen = (g.p_tick.mobj_gen + 1) & 0xff;
}
/// Allocates a zeroed mobj in the arena (not yet in the thinker list; see `P_AddThinker`).
pub fn P_NewMobj(g: &mut GameState, _tag: i32) -> MobjRef {
    let mut b: Box<mobj_t> = Box::new(crate::src::p_mobj::mobj_zero());
    b.thinker.id = (g.p_tick.mobj_gen << 24) | g.p_tick.mobjs.len() as u32;
    let r = MobjRef(b.thinker.id as u64 + 1);
    g.p_tick.mobjs.push(MobjEntry { mobj: b });
    r
}
/// Adds a mobj created by `P_NewMobj` (its embedded `thinker_t` is the first field).
pub fn P_AddThinker(g: &mut GameState, mobj: MobjRef) {
    let id = (mobj.0 - 1) & 0xff_ffff;
    g.p_tick.thinkers.push(ThinkerSlot {
        serial: 0,
        kind: Thinker::Mobj(MobjId(id as u32)),
        sched: Sched::Active,
    });
}
/// Adds a zero-initialised special (the caller fills in the fields) at the end of the thinker list and
/// returns a pointer to its heap data, which stays valid until `P_RunThinkers` frees it after
/// `P_RemoveSpecial`.
pub fn P_AddSpecial<T: Special>(g: &mut GameState, _tag: i32) -> SpecialRef {
    let b: Box<T> = Box::default();
    g.p_tick.next_serial += 1;
    let serial = g.p_tick.next_serial;
    g.p_tick.thinkers.push(ThinkerSlot {
        serial,
        kind: T::wrap(b),
        sched: Sched::Active,
    });
    SpecialRef(serial)
}
/// Marks a special for removal (it is freed when `P_RunThinkers` reaches it, never run again).
pub fn P_RemoveSpecial(g: &mut GameState, p: SpecialRef) {
    if let Some(slot) = g.p_tick.special_slot(p) {
        slot.sched = Sched::Removed;
    }
}
/// Pauses (`true`) or resumes (`false`) a special without removing it.
pub fn P_SetStasis(g: &mut GameState, p: SpecialRef, stasis: bool) {
    if let Some(slot) = g.p_tick.special_slot(p) {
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
pub fn P_SpecialKind(g: &mut GameState, p: SpecialRef) -> (SpecialKind, Sched) {
    match g.p_tick.special_slot(p) {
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
pub fn P_IsStasis(g: &mut GameState, p: SpecialRef) -> bool {
    g.p_tick
        .special_slot(p)
        .is_some_and(|s| s.sched == Sched::Stasis)
}
pub fn P_RunThinkers(g: &mut GameState) {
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
    let mut i: usize = 0;
    while i < g.p_tick.thinkers.len() {
        let slot = &mut g.p_tick.thinkers[i];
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
                let th = g.p_tick.mobjs[id.0 as usize].mobj.thinker;
                if th.removed != 0 {
                    g.p_tick.thinkers[i].kind = Thinker::None;
                } else {
                    P_MobjThinker(g, MobjRef(th.id as u64 + 1));
                }
            }
            Run::Door(p) => T_VerticalDoor(g, p),
            Run::Floor(p) => T_MoveFloor(g, p),
            Run::Ceiling(p) => T_MoveCeiling(g, p),
            Run::Plat(p) => T_PlatRaise(g, p),
            Run::FireFlicker(p) => T_FireFlicker(g, p),
            Run::LightFlash(p) => T_LightFlash(g, p),
            Run::Strobe(p) => T_StrobeFlash(g, p),
            Run::Glow(p) => T_Glow(g, p),
        }
        i += 1;
    }
    g.p_tick
        .thinkers
        .retain(|t| !matches!(t.kind, Thinker::None));
}
pub fn P_Ticker(g: &mut GameState) {
    let mut i: i32;
    if g.g_game.paused {
        return;
    }
    if !g.g_game.netgame
        && g.m_menu.menuactive
        && !g.g_game.demoplayback
        && g.g_game.players[g.g_game.consoleplayer as usize].viewz != 1
    {
        return;
    }
    i = 0;
    while i < MAXPLAYERS {
        if g.g_game.playeringame[i as usize] {
            P_PlayerThink(g, PlayerRef::from_index(i as i64));
        }
        i += 1;
    }
    P_RunThinkers(g);
    P_UpdateSpecials(g);
    P_RespawnSpecials(g);
    g.p_tick.leveltime += 1;
}

pub struct PTickState {
    pub leveltime: i32,
    pub thinkers: Vec<ThinkerSlot>,
    pub mobjs: Vec<MobjEntry>,
    pub prev_mobjs: Vec<MobjEntry>,
    /// Generation of the current arena (bits 24..32 of a mobj id): references from earlier levels resolve to none.
    pub dummy_mobj: MobjRef,
    pub mobj_gen: u32,
    pub next_serial: u64,
}
impl PTickState {
    /// The live (not removed) mobj at list index `i` as its `thinker_t`, or null for freed slots,
    /// removed mobjs and specials.
    pub fn thinker_ptr(&self, i: usize) -> *mut thinker_t {
        match self.thinkers[i].kind {
            Thinker::Mobj(id) => {
                let m = &*self.mobjs[id.0 as usize].mobj;
                if m.thinker.removed != 0 {
                    ::core::ptr::null_mut()
                } else {
                    m as *const mobj_t as *mut thinker_t
                }
            }
            _ => ::core::ptr::null_mut(),
        }
    }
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
    pub fn mobj(&self, r: MobjRef) -> &mobj_t {
        &self.mobjs[self.mobj_slot(r).expect("null mobj reference")].mobj
    }
    pub fn mobj_mut(&mut self, r: MobjRef) -> &mut mobj_t {
        let i = self.mobj_slot(r).expect("null mobj reference");
        &mut self.mobjs[i].mobj
    }
    /// The live (not removed) mobj at list index `i`, or none for freed slots, removed mobjs and specials.
    pub fn thinker_mobj(&self, i: usize) -> MobjRef {
        match self.thinkers[i].kind {
            Thinker::Mobj(id) => {
                let m = &*self.mobjs[id.0 as usize].mobj;
                if m.thinker.removed != 0 {
                    MobjRef::NONE
                } else {
                    MobjRef(m.thinker.id as u64 + 1)
                }
            }
            _ => MobjRef::NONE,
        }
    }
    /// The mobj `r` refers to, or null (also for references into an earlier level's arena).
    pub fn mobj_ptr(&self, r: MobjRef) -> *mut mobj_t {
        let v = match r.0.checked_sub(1) {
            Some(v) if (v >> 24) as u32 == self.mobj_gen => v,
            _ => return ::core::ptr::null_mut(),
        };
        match self.mobjs.get((v & 0xff_ffff) as usize) {
            Some(e) => &*e.mobj as *const mobj_t as *mut mobj_t,
            None => ::core::ptr::null_mut(),
        }
    }
    /// Handle of the special `p` points to (none if it is not in the list).
    pub fn special_ref(&self, p: *const ::core::ffi::c_void) -> SpecialRef {
        if p.is_null() {
            return SpecialRef::NONE;
        }
        self.thinkers
            .iter()
            .rev()
            .find(|s| s.kind.special_addr() == p)
            .map_or(SpecialRef::NONE, |s| SpecialRef(s.serial))
    }
    /// The special `r` refers to (as its data address), or null.
    pub fn special_ptr(&self, r: SpecialRef) -> *mut ::core::ffi::c_void {
        if r.is_none() {
            return ::core::ptr::null_mut();
        }
        self.thinkers
            .iter()
            .rev()
            .find(|s| s.serial == r.0)
            .map_or(::core::ptr::null_mut(), |s| {
                s.kind.special_addr() as *mut ::core::ffi::c_void
            })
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
    pub fn special_alive(&self, r: SpecialRef) -> bool {
        r.0 != 0
            && self
                .thinkers
                .iter()
                .any(|s| s.serial == r.0 && !matches!(s.kind, Thinker::None))
    }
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

impl Default for PTickState {
    fn default() -> Self {
        Self::new()
    }
}
const _: () = assert!(::core::mem::size_of::<MobjRef>() == ::core::mem::size_of::<*mut mobj_t>());
