//! Sound effects and music (C: s_sound.c, i_sound.c).
//!
//! The game says what is to be heard by adding a [`Cue`]; [`Audio`] plays the cues after each tic and each
//! batch of input ([`play_cues`]) on a few channels, as [`SoundCmd`]s to the host.
use crate::game::GameState;
use crate::host::{Host, SoundCmd};
use crate::prelude::*;
use crate::r_main::point_to_angle2;
use crate::sim::Sim;
use crate::sounds::{MUSIC, SFX};
use crate::types::*;
use crate::w_wad::Wad;
use crate::world::World;

/// Where a sound comes from: nowhere (full volume, centred), a mobj, or a sector's sound origin.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum SoundOrigin {
    None,
    Mobj(MobjRef),
    Sector(usize),
}
impl SoundOrigin {
    pub fn mobj(m: MobjRef) -> SoundOrigin {
        if m.is_none() {
            SoundOrigin::None
        } else {
            SoundOrigin::Mobj(m)
        }
    }
    pub fn sector(sec: SectorRef) -> SoundOrigin {
        SoundOrigin::Sector(sec.0)
    }
    fn position(self, world: &World) -> (Fixed, Fixed) {
        match self {
            SoundOrigin::Mobj(r) if world.thinkers.alive(r) => {
                let mobj = &world.thinkers[r];
                (mobj.x, mobj.y)
            }
            SoundOrigin::Sector(i) => {
                let point = &world.level.sectors[i].soundorg;
                (point.x, point.y)
            }
            _ => (Fixed(0), Fixed(0)),
        }
    }
}

/// How a sound and the one who hears it are placed.
#[derive(Copy, Clone)]
struct Placement {
    source: (Fixed, Fixed),
    listener: (Fixed, Fixed),
    facing: Angle,
}
impl Placement {
    /// None if `origin` is the listener or nowhere.
    fn new(world: &World, listener: MobjRef, origin: SoundOrigin) -> Option<Placement> {
        if origin == SoundOrigin::None || origin == SoundOrigin::mobj(listener) {
            return None;
        }
        let listener = &world.thinkers[listener];
        Some(Placement {
            source: origin.position(world),
            listener: (listener.x, listener.y),
            facing: listener.angle,
        })
    }
    /// Volume and stereo position at this place of a sound with the volume `volume`; None if it cannot
    /// be heard.
    fn mix(&self, volume: i32, gamemap: usize) -> Option<(i32, i32)> {
        let ((sx, sy), (x, y)) = (self.source, self.listener);
        let adx = (x - sx).wrapping_abs();
        let ady = (y - sy).wrapping_abs();
        let distance = adx + ady - Fixed(adx.min(ady) >> 1);
        // The last map of an episode can be heard from everywhere.
        let boss_map = gamemap == 8;
        if !boss_map && distance > S_CLIPPING_DIST {
            return None;
        }
        let angle = point_to_angle2(x, y, sx, sy);
        let angle = if angle > self.facing {
            angle.wrapping_sub(self.facing)
        } else {
            angle.wrapping_add(Angle(0xffffffff).wrapping_sub(self.facing))
        };
        let separation = (Fixed(128) - Fixed((S_STEREO_SWING * angle.sin()) >> FRACBITS)).0;
        let volume = if distance < S_CLOSE_DIST {
            volume
        } else if boss_map {
            let distance = distance.min(S_CLIPPING_DIST);
            15 + (volume - 15) * ((S_CLIPPING_DIST - distance) >> FRACBITS) / S_ATTENUATOR
        } else {
            volume * ((S_CLIPPING_DIST - distance) >> FRACBITS) / S_ATTENUATOR
        };
        (volume > 0).then_some((volume, separation))
    }
}

/// Something to be heard, or a change to what is heard.
enum Cue {
    Start {
        sfx: SfxId,
        origin: SoundOrigin,
        placement: Option<Placement>,
    },
    /// Stops the sound of `origin`.
    Stop(SoundOrigin),
    Music {
        music: usize,
        looping: bool,
    },
    /// Stops all sounds and starts the music of a level.
    Level {
        music: usize,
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
    pub fn start(&mut self, sfx: SfxId) {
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
    pub fn music(&mut self, music: usize, looping: bool) {
        self.0.push(Cue::Music { music, looping });
    }
    pub fn level_music(&mut self, music: usize) {
        self.0.push(Cue::Level { music });
    }
    pub fn pause(&mut self) {
        self.0.push(Cue::Pause);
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
pub fn s_start_sound(g: &mut Sim, origin: SoundOrigin, sfx: SfxId) {
    let listener = g.world.roster.players[g.rules.consoleplayer].mo;
    let placement = Placement::new(g.world, listener, origin);
    g.cues.0.push(Cue::Start {
        sfx,
        origin,
        placement,
    });
}

/// The music of the level `rules` are set to.
pub fn music_of_level(rules: &crate::rules::GameRules, gamemode: GameMode) -> usize {
    if gamemode == GameMode::Commercial {
        return MUS_RUNNIN + rules.gamemap - 1;
    }
    if rules.gameepisode < 4 {
        return MUS_E1M1 + (rules.gameepisode - 1) * 9 + rules.gamemap - 1;
    }
    [
        MUS_E3M4, MUS_E3M2, MUS_E3M3, MUS_E1M5, MUS_E2M7, MUS_E2M4, MUS_E2M6, MUS_E2M5, MUS_E1M9,
    ][rules.gamemap - 1]
}

/// Plays everything cued so far.
pub fn play_cues(g: &mut GameState) {
    for cue in g.cues.0.drain(..) {
        g.audio
            .play(cue, g.rules.gamemap, &g.w_wad, g.host.as_mut());
    }
}

/// Adjusts the playing sounds to where they and the listener are now, and frees finished channels.
pub fn update_sounds(g: &mut GameState) {
    let listener = g.world.roster.players[g.rules.consoleplayer].mo;
    g.audio
        .update(&g.world, listener, g.rules.gamemap, g.host.as_mut());
}

#[derive(Copy, Clone)]
struct Playing {
    sfx: SfxId,
    origin: SoundOrigin,
}

/// The sounds and the music that are playing.
pub struct Audio {
    channels: [Option<Playing>; SND_CHANNELS],
    /// 0..=127
    sfx_volume: i32,
    music: Option<usize>,
    music_paused: bool,
    /// The lump of each sound effect, looked up when it first plays.
    sfx_lumps: [Option<usize>; NUMSFX],
}
impl Audio {
    pub const fn new() -> Self {
        Self {
            channels: [None; SND_CHANNELS],
            sfx_volume: 0,
            music: None,
            music_paused: false,
            sfx_lumps: [None; NUMSFX],
        }
    }

    fn play(&mut self, cue: Cue, gamemap: usize, wad: &Wad, host: &mut dyn Host) {
        match cue {
            Cue::Start {
                sfx,
                origin,
                placement,
            } => self.start(sfx, origin, placement, gamemap, wad, host),
            Cue::Stop(origin) => self.stop(origin, host),
            Cue::Music { music, looping } => self.change_music(music, looping, wad, host),
            Cue::Level { music } => {
                for channel in 0..SND_CHANNELS {
                    self.stop_channel(channel, host);
                }
                self.music_paused = false;
                self.change_music(music, true, wad, host);
            }
            Cue::Pause => {
                if self.music.is_some() && !self.music_paused {
                    host.sound(SoundCmd::PauseSong);
                    self.music_paused = true;
                }
            }
            Cue::Resume => {
                if self.music.is_some() && self.music_paused {
                    host.sound(SoundCmd::ResumeSong);
                    self.music_paused = false;
                }
            }
            Cue::SfxVolume(volume) => self.sfx_volume = volume,
            Cue::MusicVolume(volume) => host.sound(SoundCmd::SetMusicVolume(volume)),
        }
    }

    fn start(
        &mut self,
        sfx: SfxId,
        origin: SoundOrigin,
        placement: Option<Placement>,
        gamemap: usize,
        wad: &Wad,
        host: &mut dyn Host,
    ) {
        if self.is_muted(sfx) {
            return;
        }
        let (vol, sep) = match placement {
            None => (self.sfx_volume, NORM_SEP),
            Some(place) => match place.mix(self.sfx_volume, gamemap) {
                Some((vol, _)) if place.source == place.listener => (vol, NORM_SEP),
                Some(mix) => mix,
                None => return,
            },
        };
        self.stop(origin, host);
        let Some(channel) = self.free_channel(origin, SFX[sfx].priority, host) else {
            return;
        };
        self.channels[channel] = Some(Playing { sfx, origin });
        let lump = match self.sfx_lumps[sfx] {
            Some(lump) => lump,
            None => {
                let name = SFX[SFX[sfx].link.unwrap_or(sfx)].name;
                let Some(lump) = wad.check_num_for_name(&format!("ds{name}")) else {
                    return;
                };
                self.sfx_lumps[sfx] = Some(lump);
                lump
            }
        };
        host.sound(SoundCmd::StartSfx {
            channel,
            lump,
            data: wad.lump_data(lump),
            vol,
            sep,
        });
    }

    /// A sound that plays the lump of another one is dropped at volume 0 instead of playing silently.
    fn is_muted(&self, sfx: SfxId) -> bool {
        SFX[sfx].link.is_some() && self.sfx_volume < 1
    }

    fn stop(&mut self, origin: SoundOrigin, host: &mut dyn Host) {
        let playing = |c: &Option<Playing>| c.is_some_and(|c| c.origin == origin);
        if let Some(channel) = self.channels.iter().position(playing) {
            self.stop_channel(channel, host);
        }
    }

    fn stop_channel(&mut self, channel: usize, host: &mut dyn Host) {
        if self.channels[channel].take().is_some() && host.sfx_playing(channel) {
            host.sound(SoundCmd::StopSfx { channel });
        }
    }

    /// The first channel that is free or plays a sound of `origin`, else the first one with a sound
    /// that is not more important than `priority`.
    fn free_channel(
        &mut self,
        origin: SoundOrigin,
        priority: i32,
        host: &mut dyn Host,
    ) -> Option<usize> {
        let usable = |c: &Option<Playing>| match c {
            None => true,
            Some(c) => origin != SoundOrigin::None && c.origin == origin,
        };
        let less_important =
            |c: &Option<Playing>| c.is_some_and(|c| SFX[c.sfx].priority >= priority);
        let channel = self
            .channels
            .iter()
            .position(usable)
            .or_else(|| self.channels.iter().position(less_important))?;
        self.stop_channel(channel, host);
        Some(channel)
    }

    fn update(&mut self, world: &World, listener: MobjRef, gamemap: usize, host: &mut dyn Host) {
        for channel in 0..SND_CHANNELS {
            let Some(playing) = self.channels[channel] else {
                continue;
            };
            if !host.sfx_playing(channel) || self.is_muted(playing.sfx) {
                self.stop_channel(channel, host);
                continue;
            }
            let Some(place) = Placement::new(world, listener, playing.origin) else {
                continue;
            };
            match place.mix(self.sfx_volume, gamemap) {
                Some((vol, sep)) => host.sound(SoundCmd::UpdateSfx { channel, vol, sep }),
                None => self.stop_channel(channel, host),
            }
        }
    }

    fn change_music(&mut self, music: usize, looping: bool, wad: &Wad, host: &mut dyn Host) {
        // The title music has a version for OPL cards, which is what the music player emulates.
        let music = if music == MUS_INTRO {
            MUS_INTROA
        } else {
            music
        };
        if music == MUS_NONE || music >= NUMMUSIC {
            panic!("Bad music number {}", music);
        }
        if self.music == Some(music) {
            return;
        }
        if self.music.is_some() {
            if self.music_paused {
                host.sound(SoundCmd::ResumeSong);
            }
            host.sound(SoundCmd::StopSong);
        }
        let lump = wad.get_num_for_name(&format!("d_{}", MUSIC[music]));
        host.sound(SoundCmd::PlaySong {
            data: wad.lump_data(lump),
            looping,
        });
        self.music = Some(music);
    }
}

/// Hands the host the instruments for the music, if the WAD has any.
pub fn init_music(wad: &Wad, host: &mut dyn Host) {
    if let Some(lump) = wad.check_num_for_name("GENMIDI") {
        host.sound(SoundCmd::InitMusic {
            genmidi: wad.lump_data(lump),
        });
    }
}

pub const SND_CHANNELS: usize = 8;

pub const NUMMUSIC: usize = 68;
pub const MUS_INTROA: usize = 32;
pub const MUS_E3M4: usize = 22;
pub const MUS_E3M3: usize = 21;
pub const MUS_E3M2: usize = 20;
pub const MUS_E2M7: usize = 16;
pub const MUS_E2M6: usize = 15;
pub const MUS_E2M5: usize = 14;
pub const MUS_E2M4: usize = 13;
pub const MUS_E1M9: usize = 9;
pub const MUS_E1M5: usize = 5;
pub const MUS_NONE: usize = 0;
pub const NUMSFX: SfxId = 109;
pub const S_CLIPPING_DIST: Fixed = Fixed::from_int(1200);
pub const S_CLOSE_DIST: Fixed = Fixed::from_int(200);
pub const S_ATTENUATOR: i32 = (S_CLIPPING_DIST.0 - S_CLOSE_DIST.0) >> FRACBITS;
pub const S_STEREO_SWING: Fixed = Fixed::from_int(96);
pub const NORM_SEP: i32 = 128;
