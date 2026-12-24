//! Thinker list and per-tic play simulation update (C: p_tick.c).
use crate::game::GameState;
use crate::play::ceilings::think_ceiling;
use crate::play::doors::think_door;
use crate::play::floors::think_floor;
use crate::play::lights::{
    FireFlicker, Glow, LightFlash, think_fire_flicker, think_glow, think_light_flash, think_strobe,
};
use crate::play::mobj::think_mobj;
use crate::play::platforms::think_platform;
use crate::play::player_think::player_think;
use crate::play::sim::{AsSim, Sim};
use crate::play::spawning::respawn_specials;
use crate::play::specials::update_specials;
use crate::prelude::*;
use core::num::NonZeroU32;

/// Handle of a mobj in `Thinkers`: 1 + (generation << 24 | index). Indices are never reused within
/// a level and a removed mobj stays readable until the level ends. A handle of an earlier level is
/// stale: it has another generation, `Thinkers::get` finds nothing for it and indexing with it
/// panics.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct MobjRef(NonZeroU32);
impl MobjRef {
    /// A number that no other mobj of the level has.
    pub fn number(self) -> i32 {
        self.0.get() as i32
    }
}
/// One entry of the thinker list. Specials own their data; mobjs are kept in the arena.
pub enum Thinker {
    /// Freed during `run_thinkers`, which takes these out at its end.
    None,
    Mobj(MobjRef),
    Door(Box<Door>),
    Floor(Box<FloorMover>),
    Ceiling(Box<Ceiling>),
    Platform(Box<Platform>),
    FireFlicker(Box<FireFlicker>),
    LightFlash(Box<LightFlash>),
    Strobe(Box<Strobe>),
    Glow(Box<Glow>),
}
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum ThinkerState {
    Active,
    /// In the list but not run (paused ceilings and platforms).
    Paused,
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
    pub state: ThinkerState,
}
/// Special types that live in the thinker list.
pub trait Special: Sized {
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
special!(Platform, Platform);
special!(FireFlicker, FireFlicker);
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
special_access!(Platform, Platform, platform_mut, platform);
special_access!(FireFlicker, FireFlicker, flicker_mut);
special_access!(LightFlash, LightFlash, flash_mut);
special_access!(Strobe, Strobe, strobe_mut);
special_access!(Glow, Glow, glow_mut);

impl Thinkers {
    /// Takes out everything; mobj handles from before become stale.
    pub fn clear(&mut self) {
        self.thinkers.clear();
        self.mobjs.clear();
        self.generation = (self.generation + 1) & 0xff;
    }
    /// Stores a mobj that does not think.
    pub fn store_mobj(&mut self, mobj: Mobj) -> MobjRef {
        let id = (self.generation << 24) | self.mobjs.len() as u32;
        self.mobjs.push(mobj);
        MobjRef(NonZeroU32::MIN.saturating_add(id))
    }
    /// Adds a mobj at the end of the thinker list.
    pub fn add_mobj(&mut self, mobj: Mobj) -> MobjRef {
        let mobj = self.store_mobj(mobj);
        self.thinkers.push(ThinkerSlot {
            serial: 0,
            kind: Thinker::Mobj(mobj),
            state: ThinkerState::Active,
        });
        mobj
    }
    /// Adds a special at the end of the thinker list.
    pub fn add_special<T: Special>(&mut self, special: T) -> SpecialRef {
        self.next_serial += 1;
        self.thinkers.push(ThinkerSlot {
            serial: self.next_serial,
            kind: T::wrap(Box::new(special)),
            state: ThinkerState::Active,
        });
        SpecialRef(self.next_serial)
    }
    /// Marks a special for removal: it is freed when `run_thinkers` reaches it, never run again.
    pub fn remove_special(&mut self, r: SpecialRef) {
        if let Some(slot) = self.special(r) {
            slot.state = ThinkerState::Removed;
        }
    }
    /// Pauses a special or lets it go on; false if there is nothing to change.
    pub fn set_paused(&mut self, r: SpecialRef, pause: bool) -> bool {
        let (from, to) = if pause {
            (ThinkerState::Active, ThinkerState::Paused)
        } else {
            (ThinkerState::Paused, ThinkerState::Active)
        };
        match self.special(r) {
            Some(slot) if slot.state == from => {
                slot.state = to;
                true
            }
            _ => false,
        }
    }
}
/// Lets everything act once, in the order it was added.
fn run_thinkers(g: &mut Sim) {
    let mut i = 0;
    // not a `for` loop: thinkers added while running must run in the same pass
    while i < g.world.thinkers.thinkers.len() {
        let slot = &mut g.world.thinkers.thinkers[i];
        i += 1;
        if let Thinker::Mobj(mobj) = slot.kind {
            if g.world[mobj].removed {
                g.world.thinkers.thinkers[i - 1].kind = Thinker::None;
            } else {
                think_mobj(g, mobj);
            }
            continue;
        }
        match slot.state {
            ThinkerState::Active => {}
            ThinkerState::Paused => continue,
            ThinkerState::Removed => {
                slot.kind = Thinker::None;
                continue;
            }
        }
        let special = SpecialRef(slot.serial);
        let think = match slot.kind {
            Thinker::None | Thinker::Mobj(_) => continue,
            Thinker::Door(_) => think_door,
            Thinker::Floor(_) => think_floor,
            Thinker::Ceiling(_) => think_ceiling,
            Thinker::Platform(_) => think_platform,
            Thinker::FireFlicker(_) => think_fire_flicker,
            Thinker::LightFlash(_) => think_light_flash,
            Thinker::Strobe(_) => think_strobe,
            Thinker::Glow(_) => think_glow,
        };
        think(g, special);
    }
    let thinkers = &mut g.world.thinkers.thinkers;
    thinkers.retain(|slot| !matches!(slot.kind, Thinker::None));
}
/// One tic of the level; nothing happens while the game is paused or, without a net game, in the menu.
pub fn tick_play(g: &mut GameState) {
    if g.flow.paused {
        return;
    }
    if !g.rules.netgame
        && g.ui.menu.is_open()
        && !g.demo.is_playing()
        && g.world.roster.players[g.rules.console_player].view_z != Fixed(1)
    {
        return;
    }
    let mut g = g.sim();
    for i in 0..MAX_PLAYERS {
        if g.world.roster.in_game[i] {
            player_think(&mut g, PlayerRef(i));
        }
    }
    run_thinkers(&mut g);
    update_specials(&mut g);
    respawn_specials(&mut g);
    g.world.thinkers.level_time += 1;
}

/// Everything that acts in a level: its things, and the specials that move or light sectors.
pub struct Thinkers {
    pub level_time: i32,
    /// In the order they act in.
    pub thinkers: Vec<ThinkerSlot>,
    mobjs: Vec<Mobj>,
    #[deprecated(note = "C compatibility: stands in for vanilla's static `dummy_mobj`")]
    pub dummy_mobj: Option<MobjRef>,
    /// Generation of the mobjs of this level (the upper 8 bits of the number in a `MobjRef`).
    generation: u32,
    next_serial: u64,
}
impl Thinkers {
    fn mobj_slot(&self, r: MobjRef) -> Option<usize> {
        let id = r.0.get() - 1;
        let index = (id & 0xff_ffff) as usize;
        (id >> 24 == self.generation && index < self.mobjs.len()).then_some(index)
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
    /// A special with its state, unless it is freed already.
    pub fn special(&mut self, r: SpecialRef) -> Option<&mut ThinkerSlot> {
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
            level_time: 0,
            thinkers: Vec::new(),
            mobjs: Vec::new(),
            dummy_mobj: None,
            generation: 0,
            next_serial: 0,
        }
    }
}

/// The mobj a reference stands for; panics for none or stale references.
impl core::ops::Index<MobjRef> for Thinkers {
    type Output = Mobj;
    fn index(&self, r: MobjRef) -> &Mobj {
        &self.mobjs[self.mobj_slot(r).expect("mobj of an earlier level")]
    }
}
impl core::ops::IndexMut<MobjRef> for Thinkers {
    fn index_mut(&mut self, r: MobjRef) -> &mut Mobj {
        let i = self.mobj_slot(r).expect("mobj of an earlier level");
        &mut self.mobjs[i]
    }
}
