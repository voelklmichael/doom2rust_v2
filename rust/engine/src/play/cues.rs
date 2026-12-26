//! What is to be heard: the simulation, the menus and the other screens add cues, which
//! [`Audio`](crate::sound::channels::Audio) plays after the tic.
use crate::play::rules::GameRules;
use crate::play::sim::Sim;
use crate::play::world::World;
use crate::prelude::*;

/// Where a sound comes from: nowhere (full volume, centred), a mobj, or a sector's sound origin.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum SoundOrigin {
    None,
    Mobj(MobjRef),
    Sector(usize),
}
impl SoundOrigin {
    pub fn sector(sec: SectorRef) -> SoundOrigin {
        SoundOrigin::Sector(sec.0)
    }
    fn position(self, world: &World) -> (Fixed, Fixed) {
        match self {
            SoundOrigin::Mobj(r) => {
                let mobj = world.thinkers.get(Some(r));
                mobj.map_or((Fixed(0), Fixed(0)), |mobj| (mobj.x, mobj.y))
            }
            SoundOrigin::Sector(i) => {
                let point = &world.level.sectors[i].sound_origin;
                (point.x, point.y)
            }
            SoundOrigin::None => (Fixed(0), Fixed(0)),
        }
    }
}

/// How a sound and the one who hears it are placed.
#[derive(Copy, Clone)]
pub struct Placement {
    pub source: (Fixed, Fixed),
    pub listener: (Fixed, Fixed),
    pub facing: Angle,
}
impl Placement {
    /// None if `origin` is the listener or nowhere, or if nobody listens.
    pub fn new(world: &World, listener: Option<MobjRef>, origin: SoundOrigin) -> Option<Placement> {
        let listener = listener?;
        if origin == SoundOrigin::None || origin == SoundOrigin::Mobj(listener) {
            return None;
        }
        let listener = &world.thinkers[listener];
        Some(Placement {
            source: origin.position(world),
            listener: (listener.x, listener.y),
            facing: listener.angle,
        })
    }
}

/// Something to be heard, or a change to what is heard.
pub enum Cue {
    Start {
        sfx: Sfx,
        origin: SoundOrigin,
        placement: Option<Placement>,
    },
    /// Stops the sound of `origin`.
    Stop(SoundOrigin),
    Music {
        music: Music,
        looping: bool,
    },
    /// Stops all sounds and starts the music of a level.
    Level {
        music: Music,
    },
    Pause,
    Resume,
    SfxVolume(i32),
    MusicVolume(i32),
}

/// What is to be played next.
pub struct Cues(Vec<Cue>);
impl Cues {
    pub const fn new() -> Self {
        Cues(Vec::new())
    }
    /// A sound of the menus, the intermission or the HUD: full volume, centred.
    pub fn start(&mut self, sfx: Sfx) {
        self.0.push(Cue::Start {
            sfx,
            origin: SoundOrigin::None,
            placement: None,
        });
    }
    pub fn stop(&mut self, origin: SoundOrigin) {
        self.0.push(Cue::Stop(origin));
    }
    /// Changes the music, unless it is already playing.
    pub fn music(&mut self, music: Music, looping: bool) {
        self.0.push(Cue::Music { music, looping });
    }
    pub fn level_music(&mut self, music: Music) {
        self.0.push(Cue::Level { music });
    }
    pub fn pause(&mut self) {
        self.0.push(Cue::Pause);
    }
    /// Takes all cues out, in their order.
    pub fn take(&mut self) -> impl Iterator<Item = Cue> + '_ {
        self.0.drain(..)
    }
    pub fn resume(&mut self) {
        self.0.push(Cue::Resume);
    }
    /// 0..=127
    pub fn set_sfx_volume(&mut self, volume: i32) {
        self.0.push(Cue::SfxVolume(volume));
    }
    /// 0..=127
    pub fn set_music_volume(&mut self, volume: i32) {
        self.0.push(Cue::MusicVolume(volume));
    }
}

/// Starts a sound in the level, heard by the console player from where both are now.
pub fn start_sound(g: &mut Sim, origin: SoundOrigin, sfx: Sfx) {
    let listener = g.world.roster.players[g.rules.console_player].mo;
    let placement = Placement::new(g.world, listener, origin);
    g.cues.0.push(Cue::Start {
        sfx,
        origin,
        placement,
    });
}

/// Starts a sound that `mo` makes.
pub fn mobj_sound(g: &mut Sim, mo: MobjRef, sfx: Sfx) {
    start_sound(g, SoundOrigin::Mobj(mo), sfx);
}

/// The music of the level `rules` are set to.
pub fn music_of_level(rules: &GameRules, mode: GameMode) -> Music {
    let track = |first: Music, n: usize| first.plus(n).expect("every level has music");
    if mode == GameMode::Commercial {
        return track(Music::Runnin, rules.map - 1);
    }
    if rules.episode < 4 {
        return track(Music::E1m1, (rules.episode - 1) * 9 + rules.map - 1);
    }
    [
        Music::E3m4,
        Music::E3m2,
        Music::E3m3,
        Music::E1m5,
        Music::E2m7,
        Music::E2m4,
        Music::E2m6,
        Music::E2m5,
        Music::E1m9,
    ][rules.map - 1]
}
