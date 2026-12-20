use crate::types::*;
use crate::src::m_argv::{M_CheckParm};
use crate::src::m_config::{M_BindVariable};
use crate::src::game::{GameState};
unsafe extern "C" fn SndDeviceInList(
    mut device: snddevice_t,
    mut list: *mut snddevice_t,
    mut len: ::core::ffi::c_int,
) -> boolean {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < len {
        if device as ::core::ffi::c_uint == *list.offset(i as isize) as ::core::ffi::c_uint {
            return true_0 as boolean;
        }
        i += 1;
    }
    return false_0 as boolean;
}
unsafe extern "C" fn InitSfxModule(g: &mut GameState, mut use_sfx_prefix: boolean) {
    let mut i: ::core::ffi::c_int = 0;
    g.i_sound.sound_module = ::core::ptr::null_mut::<sound_module_t>();
    i = 0 as ::core::ffi::c_int;
    while !g.i_sound.sound_modules[i as usize].is_null() {
        if SndDeviceInList(
            g.i_sound.snd_sfxdevice as snddevice_t,
            (*g.i_sound.sound_modules[i as usize]).sound_devices,
            (*g.i_sound.sound_modules[i as usize]).num_sound_devices,
        ) != 0
        {
            if (*g.i_sound.sound_modules[i as usize])
                .Init
                .expect("non-null function pointer")(g, use_sfx_prefix)
                != 0
            {
                g.i_sound.sound_module = g.i_sound.sound_modules[i as usize];
                return;
            }
        }
        i += 1;
    }
}
unsafe extern "C" fn InitMusicModule() {}
#[no_mangle]
pub unsafe extern "C" fn I_InitSound(g: &mut GameState, mut use_sfx_prefix: boolean) {
    let mut nosound: boolean = 0;
    let mut nosfx: boolean = 0;
    let mut nomusic: boolean = 0;
    nosound = (M_CheckParm(g, 
        b"-nosound\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) > 0 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean;
    nosfx = (M_CheckParm(g, 
        b"-nosfx\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) > 0 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean;
    nomusic = (M_CheckParm(g, 
        b"-nomusic\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ) > 0 as ::core::ffi::c_int) as ::core::ffi::c_int as boolean;
    if nosound == 0 && g.i_video.screensaver_mode == 0 {
        nomusic == 0
            && (g.i_sound.snd_musicdevice == SNDDEVICE_GENMIDI as ::core::ffi::c_int
                || g.i_sound.snd_musicdevice == SNDDEVICE_GUS as ::core::ffi::c_int);
        if nosfx == 0 {
            InitSfxModule(g, use_sfx_prefix);
        }
        if nomusic == 0 {
            InitMusicModule();
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn I_ShutdownSound(g: &mut GameState) {
    if !g.i_sound.sound_module.is_null() {
        (*g.i_sound.sound_module).Shutdown.expect("non-null function pointer")(g);
    }
    if !g.i_sound.music_module.is_null() {
        (*g.i_sound.music_module).Shutdown.expect("non-null function pointer")(g);
    }
}
#[no_mangle]
pub unsafe extern "C" fn I_GetSfxLumpNum(g: &mut GameState, mut sfxinfo: *mut sfxinfo_t) -> ::core::ffi::c_int {
    if !g.i_sound.sound_module.is_null() {
        return (*g.i_sound.sound_module)
            .GetSfxLumpNum
            .expect("non-null function pointer")(g, sfxinfo);
    } else {
        return 0 as ::core::ffi::c_int;
    };
}
#[no_mangle]
pub unsafe extern "C" fn I_UpdateSound(g: &mut GameState) {
    if !g.i_sound.sound_module.is_null() {
        (*g.i_sound.sound_module).Update.expect("non-null function pointer")(g);
    }
    if !g.i_sound.music_module.is_null() && (*g.i_sound.music_module).Poll.is_some() {
        (*g.i_sound.music_module).Poll.expect("non-null function pointer")(g);
    }
}
unsafe extern "C" fn CheckVolumeSeparation(
    mut vol: *mut ::core::ffi::c_int,
    mut sep: *mut ::core::ffi::c_int,
) {
    if *sep < 0 as ::core::ffi::c_int {
        *sep = 0 as ::core::ffi::c_int;
    } else if *sep > 254 as ::core::ffi::c_int {
        *sep = 254 as ::core::ffi::c_int;
    }
    if *vol < 0 as ::core::ffi::c_int {
        *vol = 0 as ::core::ffi::c_int;
    } else if *vol > 127 as ::core::ffi::c_int {
        *vol = 127 as ::core::ffi::c_int;
    }
}
#[no_mangle]
pub unsafe extern "C" fn I_UpdateSoundParams(g: &mut GameState, 
    mut channel: ::core::ffi::c_int,
    mut vol: ::core::ffi::c_int,
    mut sep: ::core::ffi::c_int,
) {
    if !g.i_sound.sound_module.is_null() {
        CheckVolumeSeparation(&raw mut vol, &raw mut sep);
        (*g.i_sound.sound_module)
            .UpdateSoundParams
            .expect("non-null function pointer")(g, channel, vol, sep);
    }
}
#[no_mangle]
pub unsafe extern "C" fn I_StartSound(g: &mut GameState, 
    mut sfxinfo: *mut sfxinfo_t,
    mut channel: ::core::ffi::c_int,
    mut vol: ::core::ffi::c_int,
    mut sep: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if !g.i_sound.sound_module.is_null() {
        CheckVolumeSeparation(&raw mut vol, &raw mut sep);
        return (*g.i_sound.sound_module)
            .StartSound
            .expect("non-null function pointer")(g, sfxinfo, channel, vol, sep);
    } else {
        return 0 as ::core::ffi::c_int;
    };
}
#[no_mangle]
pub unsafe extern "C" fn I_StopSound(g: &mut GameState, mut channel: ::core::ffi::c_int) {
    if !g.i_sound.sound_module.is_null() {
        (*g.i_sound.sound_module)
            .StopSound
            .expect("non-null function pointer")(g, channel);
    }
}
#[no_mangle]
pub unsafe extern "C" fn I_SoundIsPlaying(g: &mut GameState, mut channel: ::core::ffi::c_int) -> boolean {
    if !g.i_sound.sound_module.is_null() {
        return (*g.i_sound.sound_module)
            .SoundIsPlaying
            .expect("non-null function pointer")(g, channel);
    } else {
        return false_0 as boolean;
    };
}
#[no_mangle]
pub unsafe extern "C" fn I_PrecacheSounds(g: &mut GameState, 
    mut sounds: *mut sfxinfo_t,
    mut num_sounds: ::core::ffi::c_int,
) {
    if !g.i_sound.sound_module.is_null() && (*g.i_sound.sound_module).CacheSounds.is_some() {
        (*g.i_sound.sound_module)
            .CacheSounds
            .expect("non-null function pointer")(g, sounds, num_sounds);
    }
}
#[no_mangle]
pub unsafe extern "C" fn I_InitMusic(g: &mut GameState) {
    if !g.i_sound.music_module.is_null() {
        (*g.i_sound.music_module).Init.expect("non-null function pointer")(g);
    }
}
#[no_mangle]
pub unsafe extern "C" fn I_ShutdownMusic() {}
#[no_mangle]
pub unsafe extern "C" fn I_SetMusicVolume(g: &mut GameState, mut volume: ::core::ffi::c_int) {
    if !g.i_sound.music_module.is_null() {
        (*g.i_sound.music_module)
            .SetMusicVolume
            .expect("non-null function pointer")(g, volume);
    }
}
#[no_mangle]
pub unsafe extern "C" fn I_PauseSong(g: &mut GameState) {
    if !g.i_sound.music_module.is_null() {
        (*g.i_sound.music_module)
            .PauseMusic
            .expect("non-null function pointer")(g);
    }
}
#[no_mangle]
pub unsafe extern "C" fn I_ResumeSong(g: &mut GameState) {
    if !g.i_sound.music_module.is_null() {
        (*g.i_sound.music_module)
            .ResumeMusic
            .expect("non-null function pointer")(g);
    }
}
#[no_mangle]
pub unsafe extern "C" fn I_RegisterSong(g: &mut GameState, 
    mut data: *mut ::core::ffi::c_void,
    mut len: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_void {
    if !g.i_sound.music_module.is_null() {
        return (*g.i_sound.music_module)
            .RegisterSong
            .expect("non-null function pointer")(g, data, len);
    } else {
        return NULL;
    };
}
#[no_mangle]
pub unsafe extern "C" fn I_UnRegisterSong(g: &mut GameState, mut handle: *mut ::core::ffi::c_void) {
    if !g.i_sound.music_module.is_null() {
        (*g.i_sound.music_module)
            .UnRegisterSong
            .expect("non-null function pointer")(g, handle);
    }
}
#[no_mangle]
pub unsafe extern "C" fn I_PlaySong(g: &mut GameState, mut handle: *mut ::core::ffi::c_void, mut looping: boolean) {
    if !g.i_sound.music_module.is_null() {
        (*g.i_sound.music_module).PlaySong.expect("non-null function pointer")(g, handle, looping);
    }
}
#[no_mangle]
pub unsafe extern "C" fn I_StopSong(g: &mut GameState) {
    if !g.i_sound.music_module.is_null() {
        (*g.i_sound.music_module).StopSong.expect("non-null function pointer")(g);
    }
}
#[no_mangle]
pub unsafe extern "C" fn I_MusicIsPlaying(g: &mut GameState) -> boolean {
    if !g.i_sound.music_module.is_null() {
        return (*g.i_sound.music_module)
            .MusicIsPlaying
            .expect("non-null function pointer")(g);
    } else {
        return false_0 as boolean;
    };
}
#[no_mangle]
pub unsafe extern "C" fn I_BindSoundVariables(g: &mut GameState) {
    extern "C" {
        static mut use_libsamplerate: ::core::ffi::c_int;
    }
    extern "C" {
        static mut libsamplerate_scale: ::core::ffi::c_float;
    }
    M_BindVariable(g.alias(), 
        b"snd_musicdevice\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.i_sound.snd_musicdevice as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"snd_sfxdevice\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.i_sound.snd_sfxdevice as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"snd_sbport\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.i_sound.snd_sbport as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"snd_sbirq\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.i_sound.snd_sbirq as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"snd_sbdma\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.i_sound.snd_sbdma as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"snd_mport\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.i_sound.snd_mport as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"snd_maxslicetime_ms\0" as *const u8 as *const ::core::ffi::c_char
            as *mut ::core::ffi::c_char,
        &raw mut g.i_sound.snd_maxslicetime_ms as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"snd_musiccmd\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.i_sound.snd_musiccmd as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"snd_samplerate\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.i_sound.snd_samplerate as *mut ::core::ffi::c_void,
    );
    M_BindVariable(g.alias(), 
        b"snd_cachesize\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut g.i_sound.snd_cachesize as *mut ::core::ffi::c_void,
    );
}

pub struct ISoundState {
    pub snd_samplerate: ::core::ffi::c_int,
    pub snd_cachesize: ::core::ffi::c_int,
    pub snd_maxslicetime_ms: ::core::ffi::c_int,
    pub snd_musiccmd: *mut ::core::ffi::c_char,
    pub sound_module: *mut sound_module_t,
    pub music_module: *mut music_module_t,
    pub snd_musicdevice: ::core::ffi::c_int,
    pub snd_sfxdevice: ::core::ffi::c_int,
    pub snd_sbport: ::core::ffi::c_int,
    pub snd_sbirq: ::core::ffi::c_int,
    pub snd_sbdma: ::core::ffi::c_int,
    pub snd_mport: ::core::ffi::c_int,
    pub sound_modules: [*mut sound_module_t; 1],
}
impl ISoundState {
    pub const fn new() -> Self {
        Self {
            snd_samplerate: 44100 as ::core::ffi::c_int,
            snd_cachesize: 64 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int,
            snd_maxslicetime_ms: 28 as ::core::ffi::c_int,
            snd_musiccmd: b"\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            sound_module: ::core::ptr::null::<sound_module_t>() as *mut sound_module_t,
            music_module: ::core::ptr::null::<music_module_t>() as *mut music_module_t,
            snd_musicdevice: SNDDEVICE_SB as ::core::ffi::c_int,
            snd_sfxdevice: SNDDEVICE_SB as ::core::ffi::c_int,
            snd_sbport: 0 as ::core::ffi::c_int,
            snd_sbirq: 0 as ::core::ffi::c_int,
            snd_sbdma: 0 as ::core::ffi::c_int,
            snd_mport: 0 as ::core::ffi::c_int,
            sound_modules: [::core::ptr::null::<sound_module_t>() as *mut sound_module_t],
        }
    }
}
