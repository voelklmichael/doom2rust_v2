//! Sound channels, positional volume and music selection (C: s_sound.c).
use crate::i_sound::{
    get_sfx_lump_num, i_set_music_volume, i_start_sound, i_stop_sound, pause_song, play_song,
    register_song, resume_song, shutdown_music, sound_is_playing, stop_song, un_register_song,
    update_sound_params,
};
use crate::i_system::{at_exit, i_error};
use crate::prelude::*;
use crate::sim::Sim;
use crate::types::SectorRef;
use crate::types::*;

use crate::game::GameState;
use crate::r_main::point_to_angle2;
use crate::sim::AsSim;
use crate::w_wad::{get_num_for_name, lump_vec};
pub fn s_init(g: &mut GameState, sfx_volume_0: i32, music_volume_0: i32) {
    set_sfx_volume(g, sfx_volume_0);
    s_set_music_volume(g, music_volume_0);
    g.s_sound.channels = vec![
        SoundChannel {
            sfxinfo: None,
            origin: SoundOrigin::None,
            handle: 0
        };
        SND_CHANNELS
    ];
    g.s_sound.mus_paused = false;
    for sfx in g.sounds.s_sfx.iter_mut().take(NUMSFX).skip(1) {
        sfx.usefulness = -1;
        sfx.lumpnum = -1;
    }
    at_exit(g, s_shutdown, true);
}
pub fn s_shutdown(_g: &mut GameState) {
    shutdown_music();
}
fn stop_channel(g: &mut Sim, cnum: usize) {
    let c = g.s_sound.channels[cnum];
    if let Some(sfx) = c.sfxinfo {
        if sound_is_playing(g, c.handle) {
            i_stop_sound(g, c.handle);
        }
        g.sounds.s_sfx[sfx].usefulness -= 1;
        g.s_sound.channels[cnum].sfxinfo = None;
    }
}
pub fn s_start(g: &mut GameState) {
    let mnum: usize;
    for cnum in 0..SND_CHANNELS {
        if g.s_sound.channels[cnum].sfxinfo.is_some() {
            stop_channel(&mut g.sim(), cnum);
        }
    }
    g.s_sound.mus_paused = false;
    if g.doomstat.gamemode == GameMode::Commercial {
        mnum = MUS_RUNNIN + g.rules.gamemap - 1;
    } else {
        let spmus: [usize; 9] = [
            MUS_E3M4, MUS_E3M2, MUS_E3M3, MUS_E1M5, MUS_E2M7, MUS_E2M4, MUS_E2M6, MUS_E2M5,
            MUS_E1M9,
        ];
        if g.rules.gameepisode < 4 {
            mnum = MUS_E1M1 + (g.rules.gameepisode - 1) * 9 + g.rules.gamemap - 1;
        } else {
            mnum = spmus[g.rules.gamemap - 1];
        }
    }
    change_music(g, mnum, true);
}
pub fn s_stop_sound(g: &mut Sim, origin: SoundOrigin) {
    for cnum in 0..SND_CHANNELS {
        let c = g.s_sound.channels[cnum];
        if c.sfxinfo.is_some() && c.origin == origin {
            stop_channel(g, cnum);
            break;
        }
    }
}
fn get_channel(g: &mut Sim, origin: SoundOrigin, sfxinfo: usize) -> Option<usize> {
    let mut cnum = 0;
    while cnum < SND_CHANNELS {
        let c = g.s_sound.channels[cnum];
        if c.sfxinfo.is_none() {
            break;
        }
        if origin != SoundOrigin::None && c.origin == origin {
            stop_channel(g, cnum);
            break;
        } else {
            cnum += 1;
        }
    }
    if cnum == SND_CHANNELS {
        cnum = 0;
        while cnum < SND_CHANNELS {
            let prio = g.sounds.s_sfx[g.s_sound.channels[cnum]
                .sfxinfo
                .expect("all channels are in use")]
            .priority;
            if prio >= g.sounds.s_sfx[sfxinfo].priority {
                break;
            }
            cnum += 1;
        }
        if cnum == SND_CHANNELS {
            return None;
        } else {
            stop_channel(g, cnum);
        }
    }
    let c = &mut g.s_sound.channels[cnum];
    c.sfxinfo = Some(sfxinfo);
    c.origin = origin;
    Some(cnum)
}
fn adjust_sound_params(
    g: &mut Sim,
    listener: MobjRef,
    source: SoundOrigin,
    vol: &mut i32,
    sep: &mut i32,
) -> i32 {
    let listener = *g.world.thinkers.mobj(listener);
    let (sx, sy) = origin_xy(g, source);

    let adx: Fixed = (listener.x - sx).wrapping_abs();
    let ady: Fixed = (listener.y - sy).wrapping_abs();
    let mut approx_dist: Fixed = adx + ady - Fixed((if adx < ady { adx } else { ady }) >> 1);
    if g.rules.gamemap != 8 && approx_dist > S_CLIPPING_DIST {
        return 0;
    }
    let mut angle: Angle = point_to_angle2(listener.x, listener.y, sx, sy);
    if angle > listener.angle {
        angle = angle.wrapping_sub(listener.angle);
    } else {
        angle = angle.wrapping_add(Angle(0xffffffff).wrapping_sub(listener.angle));
    }
    *sep = (Fixed(128) - Fixed((S_STEREO_SWING * angle.sin()) >> FRACBITS)).0;
    if approx_dist < S_CLOSE_DIST {
        *vol = g.s_sound.snd_sfx_volume;
    } else if g.rules.gamemap == 8 {
        if approx_dist > S_CLIPPING_DIST {
            approx_dist = S_CLIPPING_DIST;
        }
        *vol = 15
            + (g.s_sound.snd_sfx_volume - 15) * ((S_CLIPPING_DIST - approx_dist) >> FRACBITS)
                / S_ATTENUATOR;
    } else {
        *vol =
            g.s_sound.snd_sfx_volume * ((S_CLIPPING_DIST - approx_dist) >> FRACBITS) / S_ATTENUATOR;
    }
    (*vol > 0) as i32
}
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
}
fn origin_xy(g: &Sim, o: SoundOrigin) -> (Fixed, Fixed) {
    match o {
        SoundOrigin::None => (Fixed(0), Fixed(0)),
        SoundOrigin::Mobj(r) => {
            if !g.world.thinkers.alive(r) {
                (Fixed(0), Fixed(0))
            } else {
                let m = g.world.thinkers.mobj(r);
                (m.x, m.y)
            }
        }
        SoundOrigin::Sector(i) => {
            let so = &g.world.level.sectors[i].soundorg;
            (so.x, so.y)
        }
    }
}
/// `s_start_sound` without an origin (menus, intermission, HUD): always full volume, centred.
pub fn start_sound_no_origin<T: AsSim>(game: &mut T, sfx_id: SfxId) {
    let g = &mut game.sim();
    s_start_sound(g, SoundOrigin::None, sfx_id)
}
pub fn s_start_sound(g: &mut Sim, origin: SoundOrigin, sfx_id: SfxId) {
    let mut sep: i32 = 0;
    let mut volume = g.s_sound.snd_sfx_volume;
    if !(1..=NUMSFX).contains(&sfx_id) {
        panic!("Bad sfx #: {}", sfx_id);
    }
    let sfx = sfx_id;
    if g.sounds.s_sfx[sfx].link.is_some() {
        volume += g.sounds.s_sfx[sfx].volume;
        if volume < 1 {
            return;
        }
        if volume > g.s_sound.snd_sfx_volume {
            volume = g.s_sound.snd_sfx_volume;
        }
    }
    let console_mo = g.world.roster.players[g.rules.consoleplayer].mo;
    if origin != SoundOrigin::None && origin != SoundOrigin::mobj(console_mo) {
        let rc = adjust_sound_params(g, console_mo, origin, &mut volume, &mut sep);
        let (ox, oy) = origin_xy(g, origin);
        let (cx, cy) = {
            let m = g.world.thinkers.mobj(console_mo);
            (m.x, m.y)
        };
        if ox == cx && oy == cy {
            sep = NORM_SEP;
        }
        if rc == 0 {
            return;
        }
    } else {
        sep = NORM_SEP;
    }
    s_stop_sound(g, origin);
    let Some(cnum) = get_channel(g, origin, sfx) else {
        return;
    };
    let old_usefulness = g.sounds.s_sfx[sfx].usefulness;
    g.sounds.s_sfx[sfx].usefulness += 1;
    if old_usefulness < 0 {
        g.sounds.s_sfx[sfx].usefulness = 1;
    }
    if g.sounds.s_sfx[sfx].lumpnum < 0 {
        g.sounds.s_sfx[sfx].lumpnum = get_sfx_lump_num(g, sfx);
    }
    let h = i_start_sound(g, sfx, cnum, volume, sep);
    g.s_sound.channels[cnum].handle = h;
}
pub fn pause_sound(g: &mut GameState) {
    if g.s_sound.mus_playing.is_some() && !g.s_sound.mus_paused {
        pause_song(g);
        g.s_sound.mus_paused = true;
    }
}
pub fn resume_sound(g: &mut GameState) {
    if g.s_sound.mus_playing.is_some() && g.s_sound.mus_paused {
        resume_song(&mut g.sim());
        g.s_sound.mus_paused = false;
    }
}
pub fn update_sounds(g: &mut GameState, listener_ref: MobjRef) {
    let listener = listener_ref;
    for cnum in 0..SND_CHANNELS {
        let c = g.s_sound.channels[cnum];
        let sfx = match c.sfxinfo {
            Some(s) => s,
            None => continue,
        };
        if sound_is_playing(&mut g.sim(), c.handle) {
            let mut volume = g.s_sound.snd_sfx_volume;
            let mut sep = NORM_SEP;
            if g.sounds.s_sfx[sfx].link.is_some() {
                volume += g.sounds.s_sfx[sfx].volume;
                if volume < 1 {
                    stop_channel(&mut g.sim(), cnum);
                    continue;
                }
                if volume > g.s_sound.snd_sfx_volume {
                    volume = g.s_sound.snd_sfx_volume;
                }
            }
            if c.origin != SoundOrigin::None && SoundOrigin::mobj(listener) != c.origin {
                if adjust_sound_params(&mut g.sim(), listener, c.origin, &mut volume, &mut sep) == 0
                {
                    stop_channel(&mut g.sim(), cnum);
                } else {
                    update_sound_params(g, c.handle, volume, sep);
                }
            }
        } else {
            stop_channel(&mut g.sim(), cnum);
        }
    }
}
pub fn s_set_music_volume(g: &mut GameState, volume: i32) {
    if !(0..=127).contains(&volume) {
        i_error(
            g,
            &::alloc::format!("Attempt to set music volume at {}", volume),
        );
    }
    i_set_music_volume(g, volume);
}
pub fn set_sfx_volume(g: &mut GameState, volume: i32) {
    if !(0..=127).contains(&volume) {
        i_error(
            g,
            &::alloc::format!("Attempt to set sfx volume at {}", volume),
        );
    }
    g.s_sound.snd_sfx_volume = volume;
}
pub fn start_music<T: AsSim>(game: &mut T, m_id: usize) {
    let g = &mut game.sim();
    change_music(g, m_id, false);
}
pub fn change_music<T: AsSim>(game: &mut T, mut musicnum: usize, looping: bool) {
    let g = &mut game.sim();
    if musicnum == MUS_INTRO
        && (crate::i_sound::SND_MUSICDEVICE == Snddevice::Adlib as i32
            || crate::i_sound::SND_MUSICDEVICE == Snddevice::Sb as i32)
    {
        musicnum = MUS_INTROA;
    }
    if musicnum == MUS_NONE || musicnum >= NUMMUSIC {
        panic!("Bad music number {}", musicnum);
    }
    let music = musicnum;
    if g.s_sound.mus_playing == Some(music) {
        return;
    }
    stop_music(g);
    if g.sounds.s_music[music].lumpnum == 0 {
        let namebuf_s: String = ::alloc::format!("d_{}", g.sounds.s_music[music].name);
        g.sounds.s_music[music].lumpnum = get_num_for_name(g.w_wad, &namebuf_s);
    }
    let lumpnum = g.sounds.s_music[music].lumpnum;
    let data = lump_vec(g.w_wad, lumpnum);
    let handle = register_song(g, &data);
    g.sounds.s_music[music].handle = handle;
    play_song(g, looping);
    g.s_sound.mus_playing = Some(music);
}
pub fn stop_music<T: AsSim>(game: &mut T) {
    let g = &mut game.sim();
    if g.s_sound.mus_playing.is_some() {
        if g.s_sound.mus_paused {
            resume_song(g);
        }
        stop_song(g);
        un_register_song(g);
        g.s_sound.mus_playing = None;
    }
}

pub struct ChannelState {
    pub channels: Vec<SoundChannel>,
    pub sfx_volume: i32,
    pub music_volume: i32,
    pub snd_sfx_volume: i32,
    pub mus_paused: bool,
    pub mus_playing: Option<usize>,
}
impl ChannelState {
    pub const fn new() -> Self {
        Self {
            channels: Vec::new(),
            sfx_volume: 8,
            music_volume: 8,
            snd_sfx_volume: 0,
            mus_paused: false,
            mus_playing: None,
        }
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
#[derive(Copy, Clone)]
pub struct SoundChannel {
    pub sfxinfo: Option<usize>,
    pub origin: crate::s_sound::SoundOrigin,
    pub handle: usize,
}
pub const S_CLIPPING_DIST: Fixed = Fixed::from_int(1200);
pub const S_CLOSE_DIST: Fixed = Fixed::from_int(200);
pub const S_ATTENUATOR: i32 = (S_CLIPPING_DIST.0 - S_CLOSE_DIST.0) >> FRACBITS;
pub const S_STEREO_SWING: Fixed = Fixed::from_int(96);
pub const NORM_SEP: i32 = 128;
