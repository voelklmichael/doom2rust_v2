use crate::types::*;
use crate::src::g_game::{G_VanillaVersionCode};
use crate::src::i_system::{I_Error};
use crate::src::m_misc::{M_StringJoin, M_snprintf};
use crate::src::p_ceilng::{P_AddActiveCeiling, T_MoveCeiling};
use crate::src::p_doors::{T_VerticalDoor};
use crate::src::p_floor::{T_MoveFloor};
use crate::src::p_lights::{T_Glow, T_LightFlash, T_StrobeFlash};
use crate::src::p_maputl::{P_SetThingPosition};
use crate::src::p_mobj::{P_MobjThinker, P_RemoveMobj};
use crate::src::p_plats::{P_AddActivePlat, T_PlatRaise};
use crate::src::p_tick::{P_AddThinker, P_InitThinkers};
use crate::src::z_zone::{Z_Free, Z_Malloc};
use crate::src::game::{GameState};
extern "C" {
    static mut stderr: *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn fread(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __stream: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn fwrite(
        __ptr: *const ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __s: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn ftell(__stream: *mut FILE) -> ::core::ffi::c_long;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
}
#[no_mangle]
pub unsafe extern "C" fn P_TempSaveGameFile(g: &mut GameState) -> *mut ::core::ffi::c_char {
    static mut filename: *mut ::core::ffi::c_char =
        ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
    if filename.is_null() {
        filename = M_StringJoin(g.alias(), 
            g.d_main.savegamedir,
            b"temp.dsg\0" as *const u8 as *const ::core::ffi::c_char,
            NULL,
        );
    }
    return filename;
}
#[no_mangle]
pub unsafe extern "C" fn P_SaveGameFile(g: &mut GameState, mut slot: ::core::ffi::c_int) -> *mut ::core::ffi::c_char {
    static mut filename: *mut ::core::ffi::c_char =
        ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
    static mut filename_size: size_t = 0 as size_t;
    let mut basename: [::core::ffi::c_char; 32] = [0; 32];
    if filename.is_null() {
        filename_size = strlen(g.d_main.savegamedir).wrapping_add(32 as size_t);
        filename = malloc(filename_size) as *mut ::core::ffi::c_char;
    }
    snprintf(
        &raw mut basename as *mut ::core::ffi::c_char,
        32 as size_t,
        b"doomsav%d.dsg\0" as *const u8 as *const ::core::ffi::c_char,
        slot,
    );
    M_snprintf(
        filename,
        filename_size,
        b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
        g.d_main.savegamedir,
        &raw mut basename as *mut ::core::ffi::c_char,
    );
    return filename;
}
unsafe extern "C" fn saveg_read8(g: &mut GameState) -> byte {
    let mut result: byte = 0;
    if fread(
        &raw mut result as *mut ::core::ffi::c_void,
        1 as size_t,
        1 as size_t,
        g.p_saveg.save_stream,
    ) < 1 as ::core::ffi::c_ulong
    {
        if g.p_saveg.savegame_error == 0 {
            fprintf(
                stderr,
                b"saveg_read8: Unexpected end of file while reading save game\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            g.p_saveg.savegame_error = true_0 as boolean;
        }
    }
    return result;
}
unsafe extern "C" fn saveg_write8(g: &mut GameState, mut value: byte) {
    if fwrite(
        &raw mut value as *const ::core::ffi::c_void,
        1 as size_t,
        1 as size_t,
        g.p_saveg.save_stream,
    ) < 1 as ::core::ffi::c_ulong
    {
        if g.p_saveg.savegame_error == 0 {
            fprintf(
                stderr,
                b"saveg_write8: Error while writing save game\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            g.p_saveg.savegame_error = true_0 as boolean;
        }
    }
}
unsafe extern "C" fn saveg_read16(g: &mut GameState) -> ::core::ffi::c_short {
    let mut result: ::core::ffi::c_int = 0;
    result = saveg_read8(g) as ::core::ffi::c_int;
    result |= (saveg_read8(g) as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
    return result as ::core::ffi::c_short;
}
unsafe extern "C" fn saveg_write16(g: &mut GameState, mut value: ::core::ffi::c_short) {
    saveg_write8(g, (value as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) as byte);
    saveg_write8(g, 
        (value as ::core::ffi::c_int >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as byte,
    );
}
unsafe extern "C" fn saveg_read32(g: &mut GameState) -> ::core::ffi::c_int {
    let mut result: ::core::ffi::c_int = 0;
    result = saveg_read8(g) as ::core::ffi::c_int;
    result |= (saveg_read8(g) as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
    result |= (saveg_read8(g) as ::core::ffi::c_int) << 16 as ::core::ffi::c_int;
    result |= (saveg_read8(g) as ::core::ffi::c_int) << 24 as ::core::ffi::c_int;
    return result;
}
unsafe extern "C" fn saveg_write32(g: &mut GameState, mut value: ::core::ffi::c_int) {
    saveg_write8(g, (value & 0xff as ::core::ffi::c_int) as byte);
    saveg_write8(g, (value >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) as byte);
    saveg_write8(g, (value >> 16 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) as byte);
    saveg_write8(g, (value >> 24 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) as byte);
}
unsafe extern "C" fn saveg_read_pad(g: &mut GameState) {
    let mut pos: ::core::ffi::c_ulong = 0;
    let mut padding: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    pos = ftell(g.p_saveg.save_stream) as ::core::ffi::c_ulong;
    padding = ((4 as ::core::ffi::c_ulong).wrapping_sub(pos & 3 as ::core::ffi::c_ulong)
        & 3 as ::core::ffi::c_ulong) as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < padding {
        saveg_read8(g);
        i += 1;
    }
}
unsafe extern "C" fn saveg_write_pad(g: &mut GameState) {
    let mut pos: ::core::ffi::c_ulong = 0;
    let mut padding: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    pos = ftell(g.p_saveg.save_stream) as ::core::ffi::c_ulong;
    padding = ((4 as ::core::ffi::c_ulong).wrapping_sub(pos & 3 as ::core::ffi::c_ulong)
        & 3 as ::core::ffi::c_ulong) as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < padding {
        saveg_write8(g, 0 as byte);
        i += 1;
    }
}
unsafe extern "C" fn saveg_readp(g: &mut GameState) -> *mut ::core::ffi::c_void {
    return saveg_read32(g) as intptr_t as *mut ::core::ffi::c_void;
}
unsafe extern "C" fn saveg_writep(g: &mut GameState, mut p: *mut ::core::ffi::c_void) {
    saveg_write32(g, p as intptr_t as ::core::ffi::c_int);
}
unsafe extern "C" fn saveg_read_mapthing_t(g: &mut GameState, mut str: *mut mapthing_t) {
    (*str).x = saveg_read16(g);
    (*str).y = saveg_read16(g);
    (*str).angle = saveg_read16(g);
    (*str).type_0 = saveg_read16(g);
    (*str).options = saveg_read16(g);
}
unsafe extern "C" fn saveg_write_mapthing_t(g: &mut GameState, mut str: *mut mapthing_t) {
    saveg_write16(g, (*str).x);
    saveg_write16(g, (*str).y);
    saveg_write16(g, (*str).angle);
    saveg_write16(g, (*str).type_0);
    saveg_write16(g, (*str).options);
}
unsafe extern "C" fn saveg_read_actionf_t(g: &mut GameState, mut str: *mut actionf_t) {
    (*str).acp1 = ::core::mem::transmute::<*mut ::core::ffi::c_void, actionf_p1>(saveg_readp(g));
}
unsafe extern "C" fn saveg_write_actionf_t(g: &mut GameState, mut str: *mut actionf_t) {
    saveg_writep(g, ::core::mem::transmute::<actionf_p1, *mut ::core::ffi::c_void>((*str).acp1));
}
unsafe extern "C" fn saveg_read_thinker_t(g: &mut GameState, mut str: *mut thinker_t) {
    saveg_readp(g);
    saveg_readp(g);
    saveg_read_actionf_t(g, &raw mut (*str).function);
}
unsafe extern "C" fn saveg_write_thinker_t(g: &mut GameState, mut str: *mut thinker_t) {
    // The list links no longer exist; the savegame format keeps two (garbage) pointer slots.
    saveg_writep(g, ::core::ptr::null_mut());
    saveg_writep(g, ::core::ptr::null_mut());
    saveg_write_actionf_t(g, &raw mut (*str).function);
}
unsafe extern "C" fn saveg_read_mobj_t(g: &mut GameState, mut str: *mut mobj_t) {
    let mut pl: ::core::ffi::c_int = 0;
    saveg_read_thinker_t(g, &raw mut (*str).thinker);
    (*str).x = saveg_read32(g) as fixed_t;
    (*str).y = saveg_read32(g) as fixed_t;
    (*str).z = saveg_read32(g) as fixed_t;
    (*str).snext = saveg_readp(g) as *mut mobj_s;
    (*str).sprev = saveg_readp(g) as *mut mobj_s;
    (*str).angle = saveg_read32(g) as angle_t;
    (*str).sprite = saveg_read32(g) as spritenum_t;
    (*str).frame = saveg_read32(g);
    (*str).bnext = saveg_readp(g) as *mut mobj_s;
    (*str).bprev = saveg_readp(g) as *mut mobj_s;
    (*str).subsector = saveg_readp(g) as *mut subsector_s;
    (*str).floorz = saveg_read32(g) as fixed_t;
    (*str).ceilingz = saveg_read32(g) as fixed_t;
    (*str).radius = saveg_read32(g) as fixed_t;
    (*str).height = saveg_read32(g) as fixed_t;
    (*str).momx = saveg_read32(g) as fixed_t;
    (*str).momy = saveg_read32(g) as fixed_t;
    (*str).momz = saveg_read32(g) as fixed_t;
    (*str).validcount = saveg_read32(g);
    (*str).type_0 = saveg_read32(g) as mobjtype_t;
    (*str).info = saveg_readp(g) as *mut mobjinfo_t;
    (*str).tics = saveg_read32(g);
    (*str).state = (&raw mut g.info.states as *mut state_t)
        .offset(saveg_read32(g) as isize)
        as *mut state_t;
    (*str).flags = saveg_read32(g);
    (*str).health = saveg_read32(g);
    (*str).movedir = saveg_read32(g);
    (*str).movecount = saveg_read32(g);
    (*str).target = saveg_readp(g) as *mut mobj_s;
    (*str).reactiontime = saveg_read32(g);
    (*str).threshold = saveg_read32(g);
    pl = saveg_read32(g);
    if pl > 0 as ::core::ffi::c_int {
        (*str).player = (&raw mut g.g_game.players as *mut player_t)
            .offset((pl - 1 as ::core::ffi::c_int) as isize)
            as *mut player_t as *mut player_s;
        (*(*str).player).mo = str;
    } else {
        (*str).player = ::core::ptr::null_mut::<player_s>();
    }
    (*str).lastlook = saveg_read32(g);
    saveg_read_mapthing_t(g, &raw mut (*str).spawnpoint);
    (*str).tracer = saveg_readp(g) as *mut mobj_s;
}
unsafe extern "C" fn saveg_write_mobj_t(g: &mut GameState, mut str: *mut mobj_t) {
    saveg_write_thinker_t(g, &raw mut (*str).thinker);
    saveg_write32(g, (*str).x as ::core::ffi::c_int);
    saveg_write32(g, (*str).y as ::core::ffi::c_int);
    saveg_write32(g, (*str).z as ::core::ffi::c_int);
    saveg_writep(g, (*str).snext as *mut ::core::ffi::c_void);
    saveg_writep(g, (*str).sprev as *mut ::core::ffi::c_void);
    saveg_write32(g, (*str).angle as ::core::ffi::c_int);
    saveg_write32(g, (*str).sprite as ::core::ffi::c_int);
    saveg_write32(g, (*str).frame);
    saveg_writep(g, (*str).bnext as *mut ::core::ffi::c_void);
    saveg_writep(g, (*str).bprev as *mut ::core::ffi::c_void);
    saveg_writep(g, (*str).subsector as *mut ::core::ffi::c_void);
    saveg_write32(g, (*str).floorz as ::core::ffi::c_int);
    saveg_write32(g, (*str).ceilingz as ::core::ffi::c_int);
    saveg_write32(g, (*str).radius as ::core::ffi::c_int);
    saveg_write32(g, (*str).height as ::core::ffi::c_int);
    saveg_write32(g, (*str).momx as ::core::ffi::c_int);
    saveg_write32(g, (*str).momy as ::core::ffi::c_int);
    saveg_write32(g, (*str).momz as ::core::ffi::c_int);
    saveg_write32(g, (*str).validcount);
    saveg_write32(g, (*str).type_0 as ::core::ffi::c_int);
    saveg_writep(g, (*str).info as *mut ::core::ffi::c_void);
    saveg_write32(g, (*str).tics);
    saveg_write32(g.alias(), 
        (*str).state.offset_from(&raw mut g.info.states as *mut state_t) as ::core::ffi::c_long
            as ::core::ffi::c_int,
    );
    saveg_write32(g, (*str).flags);
    saveg_write32(g, (*str).health);
    saveg_write32(g, (*str).movedir);
    saveg_write32(g, (*str).movecount);
    saveg_writep(g, (*str).target as *mut ::core::ffi::c_void);
    saveg_write32(g, (*str).reactiontime);
    saveg_write32(g, (*str).threshold);
    if !(*str).player.is_null() {
        saveg_write32(g.alias(), 
            ((*str).player.offset_from(&raw mut g.g_game.players as *mut player_t) as ::core::ffi::c_long
                + 1 as ::core::ffi::c_long) as ::core::ffi::c_int,
        );
    } else {
        saveg_write32(g, 0 as ::core::ffi::c_int);
    }
    saveg_write32(g, (*str).lastlook);
    saveg_write_mapthing_t(g, &raw mut (*str).spawnpoint);
    saveg_writep(g, (*str).tracer as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn saveg_read_ticcmd_t(g: &mut GameState, mut str: *mut ticcmd_t) {
    (*str).forwardmove = saveg_read8(g) as ::core::ffi::c_schar;
    (*str).sidemove = saveg_read8(g) as ::core::ffi::c_schar;
    (*str).angleturn = saveg_read16(g);
    (*str).consistancy = saveg_read16(g) as byte;
    (*str).chatchar = saveg_read8(g);
    (*str).buttons = saveg_read8(g);
}
unsafe extern "C" fn saveg_write_ticcmd_t(g: &mut GameState, mut str: *mut ticcmd_t) {
    saveg_write8(g, (*str).forwardmove as byte);
    saveg_write8(g, (*str).sidemove as byte);
    saveg_write16(g, (*str).angleturn);
    saveg_write16(g, (*str).consistancy as ::core::ffi::c_short);
    saveg_write8(g, (*str).chatchar);
    saveg_write8(g, (*str).buttons);
}
unsafe extern "C" fn saveg_read_pspdef_t(g: &mut GameState, mut str: *mut pspdef_t) {
    let mut state: ::core::ffi::c_int = 0;
    state = saveg_read32(g);
    if state > 0 as ::core::ffi::c_int {
        (*str).state = (&raw mut g.info.states as *mut state_t).offset(state as isize) as *mut state_t;
    } else {
        (*str).state = ::core::ptr::null_mut::<state_t>();
    }
    (*str).tics = saveg_read32(g);
    (*str).sx = saveg_read32(g) as fixed_t;
    (*str).sy = saveg_read32(g) as fixed_t;
}
unsafe extern "C" fn saveg_write_pspdef_t(g: &mut GameState, mut str: *mut pspdef_t) {
    if !(*str).state.is_null() {
        saveg_write32(g.alias(), (*str).state.offset_from(&raw mut g.info.states as *mut state_t)
            as ::core::ffi::c_long as ::core::ffi::c_int);
    } else {
        saveg_write32(g, 0 as ::core::ffi::c_int);
    }
    saveg_write32(g, (*str).tics);
    saveg_write32(g, (*str).sx as ::core::ffi::c_int);
    saveg_write32(g, (*str).sy as ::core::ffi::c_int);
}
unsafe extern "C" fn saveg_read_player_t(g: &mut GameState, mut str: *mut player_t) {
    let mut i: ::core::ffi::c_int = 0;
    (*str).mo = saveg_readp(g) as *mut mobj_t;
    (*str).playerstate = saveg_read32(g) as playerstate_t;
    saveg_read_ticcmd_t(g, &raw mut (*str).cmd);
    (*str).viewz = saveg_read32(g) as fixed_t;
    (*str).viewheight = saveg_read32(g) as fixed_t;
    (*str).deltaviewheight = saveg_read32(g) as fixed_t;
    (*str).bob = saveg_read32(g) as fixed_t;
    (*str).health = saveg_read32(g);
    (*str).armorpoints = saveg_read32(g);
    (*str).armortype = saveg_read32(g);
    i = 0 as ::core::ffi::c_int;
    while i < NUMPOWERS as ::core::ffi::c_int {
        (*str).powers[i as usize] = saveg_read32(g);
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < NUMCARDS as ::core::ffi::c_int {
        (*str).cards[i as usize] = saveg_read32(g) as boolean;
        i += 1;
    }
    (*str).backpack = saveg_read32(g) as boolean;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        (*str).frags[i as usize] = saveg_read32(g);
        i += 1;
    }
    (*str).readyweapon = saveg_read32(g) as weapontype_t;
    (*str).pendingweapon = saveg_read32(g) as weapontype_t;
    i = 0 as ::core::ffi::c_int;
    while i < NUMWEAPONS as ::core::ffi::c_int {
        (*str).weaponowned[i as usize] = saveg_read32(g) as boolean;
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < NUMAMMO as ::core::ffi::c_int {
        (*str).ammo[i as usize] = saveg_read32(g);
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < NUMAMMO as ::core::ffi::c_int {
        (*str).maxammo[i as usize] = saveg_read32(g);
        i += 1;
    }
    (*str).attackdown = saveg_read32(g);
    (*str).usedown = saveg_read32(g);
    (*str).cheats = saveg_read32(g);
    (*str).refire = saveg_read32(g);
    (*str).killcount = saveg_read32(g);
    (*str).itemcount = saveg_read32(g);
    (*str).secretcount = saveg_read32(g);
    (*str).message = saveg_readp(g) as *mut ::core::ffi::c_char;
    (*str).damagecount = saveg_read32(g);
    (*str).bonuscount = saveg_read32(g);
    (*str).attacker = saveg_readp(g) as *mut mobj_t;
    (*str).extralight = saveg_read32(g);
    (*str).fixedcolormap = saveg_read32(g);
    (*str).colormap = saveg_read32(g);
    i = 0 as ::core::ffi::c_int;
    while i < NUMPSPRITES as ::core::ffi::c_int {
        saveg_read_pspdef_t(g, 
            (&raw mut (*str).psprites as *mut pspdef_t).offset(i as isize) as *mut pspdef_t,
        );
        i += 1;
    }
    (*str).didsecret = saveg_read32(g) as boolean;
}
unsafe extern "C" fn saveg_write_player_t(g: &mut GameState, mut str: *mut player_t) {
    let mut i: ::core::ffi::c_int = 0;
    saveg_writep(g, (*str).mo as *mut ::core::ffi::c_void);
    saveg_write32(g, (*str).playerstate as ::core::ffi::c_int);
    saveg_write_ticcmd_t(g, &raw mut (*str).cmd);
    saveg_write32(g, (*str).viewz as ::core::ffi::c_int);
    saveg_write32(g, (*str).viewheight as ::core::ffi::c_int);
    saveg_write32(g, (*str).deltaviewheight as ::core::ffi::c_int);
    saveg_write32(g, (*str).bob as ::core::ffi::c_int);
    saveg_write32(g, (*str).health);
    saveg_write32(g, (*str).armorpoints);
    saveg_write32(g, (*str).armortype);
    i = 0 as ::core::ffi::c_int;
    while i < NUMPOWERS as ::core::ffi::c_int {
        saveg_write32(g, (*str).powers[i as usize]);
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < NUMCARDS as ::core::ffi::c_int {
        saveg_write32(g, (*str).cards[i as usize] as ::core::ffi::c_int);
        i += 1;
    }
    saveg_write32(g, (*str).backpack as ::core::ffi::c_int);
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        saveg_write32(g, (*str).frags[i as usize]);
        i += 1;
    }
    saveg_write32(g, (*str).readyweapon as ::core::ffi::c_int);
    saveg_write32(g, (*str).pendingweapon as ::core::ffi::c_int);
    i = 0 as ::core::ffi::c_int;
    while i < NUMWEAPONS as ::core::ffi::c_int {
        saveg_write32(g, (*str).weaponowned[i as usize] as ::core::ffi::c_int);
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < NUMAMMO as ::core::ffi::c_int {
        saveg_write32(g, (*str).ammo[i as usize]);
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < NUMAMMO as ::core::ffi::c_int {
        saveg_write32(g, (*str).maxammo[i as usize]);
        i += 1;
    }
    saveg_write32(g, (*str).attackdown);
    saveg_write32(g, (*str).usedown);
    saveg_write32(g, (*str).cheats);
    saveg_write32(g, (*str).refire);
    saveg_write32(g, (*str).killcount);
    saveg_write32(g, (*str).itemcount);
    saveg_write32(g, (*str).secretcount);
    saveg_writep(g, (*str).message as *mut ::core::ffi::c_void);
    saveg_write32(g, (*str).damagecount);
    saveg_write32(g, (*str).bonuscount);
    saveg_writep(g, (*str).attacker as *mut ::core::ffi::c_void);
    saveg_write32(g, (*str).extralight);
    saveg_write32(g, (*str).fixedcolormap);
    saveg_write32(g, (*str).colormap);
    i = 0 as ::core::ffi::c_int;
    while i < NUMPSPRITES as ::core::ffi::c_int {
        saveg_write_pspdef_t(g, 
            (&raw mut (*str).psprites as *mut pspdef_t).offset(i as isize) as *mut pspdef_t,
        );
        i += 1;
    }
    saveg_write32(g, (*str).didsecret as ::core::ffi::c_int);
}
unsafe extern "C" fn saveg_read_ceiling_t(g: &mut GameState, mut str: *mut ceiling_t) {
    let mut sector: ::core::ffi::c_int = 0;
    saveg_read_thinker_t(g, &raw mut (*str).thinker);
    (*str).type_0 = saveg_read32(g) as ceiling_e;
    sector = saveg_read32(g);
    (*str).sector = g.p_setup.sectors.offset(sector as isize) as *mut sector_t;
    (*str).bottomheight = saveg_read32(g) as fixed_t;
    (*str).topheight = saveg_read32(g) as fixed_t;
    (*str).speed = saveg_read32(g) as fixed_t;
    (*str).crush = saveg_read32(g) as boolean;
    (*str).direction = saveg_read32(g);
    (*str).tag = saveg_read32(g);
    (*str).olddirection = saveg_read32(g);
}
unsafe extern "C" fn saveg_write_ceiling_t(g: &mut GameState, mut str: *mut ceiling_t) {
    saveg_write_thinker_t(g, &raw mut (*str).thinker);
    saveg_write32(g, (*str).type_0 as ::core::ffi::c_int);
    saveg_write32(g.alias(), (*str).sector.offset_from(g.p_setup.sectors) as ::core::ffi::c_long as ::core::ffi::c_int);
    saveg_write32(g, (*str).bottomheight as ::core::ffi::c_int);
    saveg_write32(g, (*str).topheight as ::core::ffi::c_int);
    saveg_write32(g, (*str).speed as ::core::ffi::c_int);
    saveg_write32(g, (*str).crush as ::core::ffi::c_int);
    saveg_write32(g, (*str).direction);
    saveg_write32(g, (*str).tag);
    saveg_write32(g, (*str).olddirection);
}
unsafe extern "C" fn saveg_read_vldoor_t(g: &mut GameState, mut str: *mut vldoor_t) {
    let mut sector: ::core::ffi::c_int = 0;
    saveg_read_thinker_t(g, &raw mut (*str).thinker);
    (*str).type_0 = saveg_read32(g) as vldoor_e;
    sector = saveg_read32(g);
    (*str).sector = g.p_setup.sectors.offset(sector as isize) as *mut sector_t;
    (*str).topheight = saveg_read32(g) as fixed_t;
    (*str).speed = saveg_read32(g) as fixed_t;
    (*str).direction = saveg_read32(g);
    (*str).topwait = saveg_read32(g);
    (*str).topcountdown = saveg_read32(g);
}
unsafe extern "C" fn saveg_write_vldoor_t(g: &mut GameState, mut str: *mut vldoor_t) {
    saveg_write_thinker_t(g, &raw mut (*str).thinker);
    saveg_write32(g, (*str).type_0 as ::core::ffi::c_int);
    saveg_write32(g.alias(), (*str).sector.offset_from(g.p_setup.sectors) as ::core::ffi::c_long as ::core::ffi::c_int);
    saveg_write32(g, (*str).topheight as ::core::ffi::c_int);
    saveg_write32(g, (*str).speed as ::core::ffi::c_int);
    saveg_write32(g, (*str).direction);
    saveg_write32(g, (*str).topwait);
    saveg_write32(g, (*str).topcountdown);
}
unsafe extern "C" fn saveg_read_floormove_t(g: &mut GameState, mut str: *mut floormove_t) {
    let mut sector: ::core::ffi::c_int = 0;
    saveg_read_thinker_t(g, &raw mut (*str).thinker);
    (*str).type_0 = saveg_read32(g) as floor_e;
    (*str).crush = saveg_read32(g) as boolean;
    sector = saveg_read32(g);
    (*str).sector = g.p_setup.sectors.offset(sector as isize) as *mut sector_t;
    (*str).direction = saveg_read32(g);
    (*str).newspecial = saveg_read32(g);
    (*str).texture = saveg_read16(g);
    (*str).floordestheight = saveg_read32(g) as fixed_t;
    (*str).speed = saveg_read32(g) as fixed_t;
}
unsafe extern "C" fn saveg_write_floormove_t(g: &mut GameState, mut str: *mut floormove_t) {
    saveg_write_thinker_t(g, &raw mut (*str).thinker);
    saveg_write32(g, (*str).type_0 as ::core::ffi::c_int);
    saveg_write32(g, (*str).crush as ::core::ffi::c_int);
    saveg_write32(g.alias(), (*str).sector.offset_from(g.p_setup.sectors) as ::core::ffi::c_long as ::core::ffi::c_int);
    saveg_write32(g, (*str).direction);
    saveg_write32(g, (*str).newspecial);
    saveg_write16(g, (*str).texture);
    saveg_write32(g, (*str).floordestheight as ::core::ffi::c_int);
    saveg_write32(g, (*str).speed as ::core::ffi::c_int);
}
unsafe extern "C" fn saveg_read_plat_t(g: &mut GameState, mut str: *mut plat_t) {
    let mut sector: ::core::ffi::c_int = 0;
    saveg_read_thinker_t(g, &raw mut (*str).thinker);
    sector = saveg_read32(g);
    (*str).sector = g.p_setup.sectors.offset(sector as isize) as *mut sector_t;
    (*str).speed = saveg_read32(g) as fixed_t;
    (*str).low = saveg_read32(g) as fixed_t;
    (*str).high = saveg_read32(g) as fixed_t;
    (*str).wait = saveg_read32(g);
    (*str).count = saveg_read32(g);
    (*str).status = saveg_read32(g) as plat_e;
    (*str).oldstatus = saveg_read32(g) as plat_e;
    (*str).crush = saveg_read32(g) as boolean;
    (*str).tag = saveg_read32(g);
    (*str).type_0 = saveg_read32(g) as plattype_e;
}
unsafe extern "C" fn saveg_write_plat_t(g: &mut GameState, mut str: *mut plat_t) {
    saveg_write_thinker_t(g, &raw mut (*str).thinker);
    saveg_write32(g.alias(), (*str).sector.offset_from(g.p_setup.sectors) as ::core::ffi::c_long as ::core::ffi::c_int);
    saveg_write32(g, (*str).speed as ::core::ffi::c_int);
    saveg_write32(g, (*str).low as ::core::ffi::c_int);
    saveg_write32(g, (*str).high as ::core::ffi::c_int);
    saveg_write32(g, (*str).wait);
    saveg_write32(g, (*str).count);
    saveg_write32(g, (*str).status as ::core::ffi::c_int);
    saveg_write32(g, (*str).oldstatus as ::core::ffi::c_int);
    saveg_write32(g, (*str).crush as ::core::ffi::c_int);
    saveg_write32(g, (*str).tag);
    saveg_write32(g, (*str).type_0 as ::core::ffi::c_int);
}
unsafe extern "C" fn saveg_read_lightflash_t(g: &mut GameState, mut str: *mut lightflash_t) {
    let mut sector: ::core::ffi::c_int = 0;
    saveg_read_thinker_t(g, &raw mut (*str).thinker);
    sector = saveg_read32(g);
    (*str).sector = g.p_setup.sectors.offset(sector as isize) as *mut sector_t;
    (*str).count = saveg_read32(g);
    (*str).maxlight = saveg_read32(g);
    (*str).minlight = saveg_read32(g);
    (*str).maxtime = saveg_read32(g);
    (*str).mintime = saveg_read32(g);
}
unsafe extern "C" fn saveg_write_lightflash_t(g: &mut GameState, mut str: *mut lightflash_t) {
    saveg_write_thinker_t(g, &raw mut (*str).thinker);
    saveg_write32(g.alias(), (*str).sector.offset_from(g.p_setup.sectors) as ::core::ffi::c_long as ::core::ffi::c_int);
    saveg_write32(g, (*str).count);
    saveg_write32(g, (*str).maxlight);
    saveg_write32(g, (*str).minlight);
    saveg_write32(g, (*str).maxtime);
    saveg_write32(g, (*str).mintime);
}
unsafe extern "C" fn saveg_read_strobe_t(g: &mut GameState, mut str: *mut strobe_t) {
    let mut sector: ::core::ffi::c_int = 0;
    saveg_read_thinker_t(g, &raw mut (*str).thinker);
    sector = saveg_read32(g);
    (*str).sector = g.p_setup.sectors.offset(sector as isize) as *mut sector_t;
    (*str).count = saveg_read32(g);
    (*str).minlight = saveg_read32(g);
    (*str).maxlight = saveg_read32(g);
    (*str).darktime = saveg_read32(g);
    (*str).brighttime = saveg_read32(g);
}
unsafe extern "C" fn saveg_write_strobe_t(g: &mut GameState, mut str: *mut strobe_t) {
    saveg_write_thinker_t(g, &raw mut (*str).thinker);
    saveg_write32(g.alias(), (*str).sector.offset_from(g.p_setup.sectors) as ::core::ffi::c_long as ::core::ffi::c_int);
    saveg_write32(g, (*str).count);
    saveg_write32(g, (*str).minlight);
    saveg_write32(g, (*str).maxlight);
    saveg_write32(g, (*str).darktime);
    saveg_write32(g, (*str).brighttime);
}
unsafe extern "C" fn saveg_read_glow_t(g: &mut GameState, mut str: *mut glow_t) {
    let mut sector: ::core::ffi::c_int = 0;
    saveg_read_thinker_t(g, &raw mut (*str).thinker);
    sector = saveg_read32(g);
    (*str).sector = g.p_setup.sectors.offset(sector as isize) as *mut sector_t;
    (*str).minlight = saveg_read32(g);
    (*str).maxlight = saveg_read32(g);
    (*str).direction = saveg_read32(g);
}
unsafe extern "C" fn saveg_write_glow_t(g: &mut GameState, mut str: *mut glow_t) {
    saveg_write_thinker_t(g, &raw mut (*str).thinker);
    saveg_write32(g.alias(), (*str).sector.offset_from(g.p_setup.sectors) as ::core::ffi::c_long as ::core::ffi::c_int);
    saveg_write32(g, (*str).minlight);
    saveg_write32(g, (*str).maxlight);
    saveg_write32(g, (*str).direction);
}
#[no_mangle]
pub unsafe extern "C" fn P_WriteSaveGameHeader(g: &mut GameState, mut description: *mut ::core::ffi::c_char) {
    let mut name: [::core::ffi::c_char; 16] = [0; 16];
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while *description.offset(i as isize) as ::core::ffi::c_int != '\0' as i32 {
        saveg_write8(g, *description.offset(i as isize) as byte);
        i += 1;
    }
    while i < SAVESTRINGSIZE {
        saveg_write8(g, 0 as byte);
        i += 1;
    }
    memset(
        &raw mut name as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t,
    );
    M_snprintf(
        &raw mut name as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t,
        b"version %i\0" as *const u8 as *const ::core::ffi::c_char,
        G_VanillaVersionCode(g),
    );
    i = 0 as ::core::ffi::c_int;
    while i < VERSIONSIZE {
        saveg_write8(g, name[i as usize] as byte);
        i += 1;
    }
    saveg_write8(g.alias(), g.g_game.gameskill as byte);
    saveg_write8(g.alias(), g.g_game.gameepisode as byte);
    saveg_write8(g.alias(), g.g_game.gamemap as byte);
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        saveg_write8(g.alias(), g.g_game.playeringame[i as usize] as byte);
        i += 1;
    }
    saveg_write8(g.alias(), (g.p_tick.leveltime >> 16 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) as byte);
    saveg_write8(g.alias(), (g.p_tick.leveltime >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) as byte);
    saveg_write8(g.alias(), (g.p_tick.leveltime & 0xff as ::core::ffi::c_int) as byte);
}
#[no_mangle]
pub unsafe extern "C" fn P_ReadSaveGameHeader(g: &mut GameState) -> boolean {
    let mut i: ::core::ffi::c_int = 0;
    let mut a: byte = 0;
    let mut b: byte = 0;
    let mut c: byte = 0;
    let mut vcheck: [::core::ffi::c_char; 16] = [0; 16];
    let mut read_vcheck: [::core::ffi::c_char; 16] = [0; 16];
    i = 0 as ::core::ffi::c_int;
    while i < SAVESTRINGSIZE {
        saveg_read8(g);
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < VERSIONSIZE {
        read_vcheck[i as usize] = saveg_read8(g) as ::core::ffi::c_char;
        i += 1;
    }
    memset(
        &raw mut vcheck as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t,
    );
    M_snprintf(
        &raw mut vcheck as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as size_t,
        b"version %i\0" as *const u8 as *const ::core::ffi::c_char,
        G_VanillaVersionCode(g),
    );
    if strcmp(
        &raw mut read_vcheck as *mut ::core::ffi::c_char,
        &raw mut vcheck as *mut ::core::ffi::c_char,
    ) != 0 as ::core::ffi::c_int
    {
        return false_0 as boolean;
    }
    g.g_game.gameskill = saveg_read8(g) as skill_t;
    g.g_game.gameepisode = saveg_read8(g) as ::core::ffi::c_int;
    g.g_game.gamemap = saveg_read8(g) as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        g.g_game.playeringame[i as usize] = saveg_read8(g) as boolean;
        i += 1;
    }
    a = saveg_read8(g);
    b = saveg_read8(g);
    c = saveg_read8(g);
    g.p_tick.leveltime = ((a as ::core::ffi::c_int) << 16 as ::core::ffi::c_int)
        + ((b as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
        + c as ::core::ffi::c_int;
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_ReadSaveGameEOF(g: &mut GameState) -> boolean {
    let mut value: ::core::ffi::c_int = 0;
    value = saveg_read8(g) as ::core::ffi::c_int;
    return (value == SAVEGAME_EOF) as ::core::ffi::c_int as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_WriteSaveGameEOF(g: &mut GameState) {
    saveg_write8(g, SAVEGAME_EOF as byte);
}
#[no_mangle]
pub unsafe extern "C" fn P_ArchivePlayers(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if !(g.g_game.playeringame[i as usize] == 0) {
            saveg_write_pad(g);
            saveg_write_player_t(g.alias(), 
                (&raw mut g.g_game.players as *mut player_t).offset(i as isize) as *mut player_t
            );
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_UnArchivePlayers(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if !(g.g_game.playeringame[i as usize] == 0) {
            saveg_read_pad(g);
            saveg_read_player_t(g.alias(), 
                (&raw mut g.g_game.players as *mut player_t).offset(i as isize) as *mut player_t
            );
            g.g_game.players[i as usize].mo = ::core::ptr::null_mut::<mobj_t>();
            g.g_game.players[i as usize].message = ::core::ptr::null_mut::<::core::ffi::c_char>();
            g.g_game.players[i as usize].attacker = ::core::ptr::null_mut::<mobj_t>();
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_ArchiveWorld(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut sec: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut li: *mut line_t = ::core::ptr::null_mut::<line_t>();
    let mut si: *mut side_t = ::core::ptr::null_mut::<side_t>();
    i = 0 as ::core::ffi::c_int;
    sec = g.p_setup.sectors;
    while i < g.p_setup.numsectors {
        saveg_write16(g, ((*sec).floorheight >> FRACBITS) as ::core::ffi::c_short);
        saveg_write16(g, ((*sec).ceilingheight >> FRACBITS) as ::core::ffi::c_short);
        saveg_write16(g, (*sec).floorpic);
        saveg_write16(g, (*sec).ceilingpic);
        saveg_write16(g, (*sec).lightlevel);
        saveg_write16(g, (*sec).special);
        saveg_write16(g, (*sec).tag);
        i += 1;
        sec = sec.offset(1);
    }
    i = 0 as ::core::ffi::c_int;
    li = g.p_setup.lines;
    while i < g.p_setup.numlines {
        saveg_write16(g, (*li).flags);
        saveg_write16(g, (*li).special);
        saveg_write16(g, (*li).tag);
        j = 0 as ::core::ffi::c_int;
        while j < 2 as ::core::ffi::c_int {
            if !((*li).sidenum[j as usize] as ::core::ffi::c_int == -(1 as ::core::ffi::c_int)) {
                si = g.p_setup.sides.offset(
                    *(&raw mut (*li).sidenum as *mut ::core::ffi::c_short).offset(j as isize)
                        as isize,
                ) as *mut side_t;
                saveg_write16(g, ((*si).textureoffset >> FRACBITS) as ::core::ffi::c_short);
                saveg_write16(g, ((*si).rowoffset >> FRACBITS) as ::core::ffi::c_short);
                saveg_write16(g, (*si).toptexture);
                saveg_write16(g, (*si).bottomtexture);
                saveg_write16(g, (*si).midtexture);
            }
            j += 1;
        }
        i += 1;
        li = li.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_UnArchiveWorld(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut sec: *mut sector_t = ::core::ptr::null_mut::<sector_t>();
    let mut li: *mut line_t = ::core::ptr::null_mut::<line_t>();
    let mut si: *mut side_t = ::core::ptr::null_mut::<side_t>();
    i = 0 as ::core::ffi::c_int;
    sec = g.p_setup.sectors;
    while i < g.p_setup.numsectors {
        (*sec).floorheight = ((saveg_read16(g) as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        (*sec).ceilingheight = ((saveg_read16(g) as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        (*sec).floorpic = saveg_read16(g);
        (*sec).ceilingpic = saveg_read16(g);
        (*sec).lightlevel = saveg_read16(g);
        (*sec).special = saveg_read16(g);
        (*sec).tag = saveg_read16(g);
        (*sec).specialdata = ::core::ptr::null_mut::<::core::ffi::c_void>();
        (*sec).soundtarget = ::core::ptr::null_mut::<mobj_t>();
        i += 1;
        sec = sec.offset(1);
    }
    i = 0 as ::core::ffi::c_int;
    li = g.p_setup.lines;
    while i < g.p_setup.numlines {
        (*li).flags = saveg_read16(g);
        (*li).special = saveg_read16(g);
        (*li).tag = saveg_read16(g);
        j = 0 as ::core::ffi::c_int;
        while j < 2 as ::core::ffi::c_int {
            if !((*li).sidenum[j as usize] as ::core::ffi::c_int == -(1 as ::core::ffi::c_int)) {
                si = g.p_setup.sides.offset(
                    *(&raw mut (*li).sidenum as *mut ::core::ffi::c_short).offset(j as isize)
                        as isize,
                ) as *mut side_t;
                (*si).textureoffset =
                    ((saveg_read16(g) as ::core::ffi::c_int) << FRACBITS) as fixed_t;
                (*si).rowoffset = ((saveg_read16(g) as ::core::ffi::c_int) << FRACBITS) as fixed_t;
                (*si).toptexture = saveg_read16(g);
                (*si).bottomtexture = saveg_read16(g);
                (*si).midtexture = saveg_read16(g);
            }
            j += 1;
        }
        i += 1;
        li = li.offset(1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_ArchiveThinkers(g: &mut GameState) {
    let mut th: *mut thinker_t = ::core::ptr::null_mut::<thinker_t>();
    let mut ti_th: usize = 0;
    while ti_th < g.p_tick.thinkers.len() {
        th = g.p_tick.thinkers[ti_th];
        ti_th += 1;
        if th.is_null() {
            continue;
        }
        if (*th).function.acp1
            == ::core::mem::transmute::<Option<unsafe extern "C" fn(&mut GameState, *mut mobj_t) -> ()>, actionf_p1>(
                Some(P_MobjThinker as unsafe extern "C" fn(&mut GameState, *mut mobj_t) -> ()),
            )
        {
            saveg_write8(g, tc_mobj as ::core::ffi::c_int as byte);
            saveg_write_pad(g);
            saveg_write_mobj_t(g, th as *mut mobj_t);
        }
    }
    saveg_write8(g, tc_end as ::core::ffi::c_int as byte);
}
#[no_mangle]
pub unsafe extern "C" fn P_UnArchiveThinkers(g: &mut GameState) {
    let mut tclass: byte = 0;
    let mut currentthinker: *mut thinker_t = ::core::ptr::null_mut::<thinker_t>();
    let mut mobj: *mut mobj_t = ::core::ptr::null_mut::<mobj_t>();
    let mut ti: usize = 0;
    while ti < g.p_tick.thinkers.len() {
        currentthinker = g.p_tick.thinkers[ti];
        ti += 1;
        if currentthinker.is_null() {
            continue;
        }
        if (*currentthinker).function.acp1
            == ::core::mem::transmute::<Option<unsafe extern "C" fn(&mut GameState, *mut mobj_t) -> ()>, actionf_p1>(
                Some(P_MobjThinker as unsafe extern "C" fn(&mut GameState, *mut mobj_t) -> ()),
            )
        {
            P_RemoveMobj(g, currentthinker as *mut mobj_t);
        } else {
            Z_Free(g, currentthinker as *mut ::core::ffi::c_void);
        }
    }
    P_InitThinkers(g);
    loop {
        tclass = saveg_read8(g);
        match tclass as ::core::ffi::c_int {
            0 => return,
            1 => {
                saveg_read_pad(g);
                mobj = Z_Malloc(g, 
                    ::core::mem::size_of::<mobj_t>() as ::core::ffi::c_int,
                    PU_LEVEL as ::core::ffi::c_int,
                    NULL,
                ) as *mut mobj_t;
                saveg_read_mobj_t(g, mobj);
                (*mobj).target = ::core::ptr::null_mut::<mobj_s>();
                (*mobj).tracer = ::core::ptr::null_mut::<mobj_s>();
                P_SetThingPosition(g, mobj);
                (*mobj).info = (&raw mut g.info.mobjinfo as *mut mobjinfo_t)
                    .offset((*mobj).type_0 as isize)
                    as *mut mobjinfo_t;
                (*mobj).floorz = (*(*(*mobj).subsector).sector).floorheight;
                (*mobj).ceilingz = (*(*(*mobj).subsector).sector).ceilingheight;
                (*mobj).thinker.function.acp1 = ::core::mem::transmute::<
                    Option<unsafe extern "C" fn(&mut GameState, *mut mobj_t) -> ()>,
                    actionf_p1,
                >(Some(
                    P_MobjThinker as unsafe extern "C" fn(&mut GameState, *mut mobj_t) -> (),
                ));
                P_AddThinker(g, &raw mut (*mobj).thinker);
            }
            _ => {
                I_Error(g, 
                    b"Unknown tclass %i in savegame\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    tclass as ::core::ffi::c_int,
                );
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_ArchiveSpecials(g: &mut GameState) {
    let mut th: *mut thinker_t = ::core::ptr::null_mut::<thinker_t>();
    let mut i: ::core::ffi::c_int = 0;
    let mut ti_th: usize = 0;
    while ti_th < g.p_tick.thinkers.len() {
        th = g.p_tick.thinkers[ti_th];
        ti_th += 1;
        if th.is_null() {
            continue;
        }
        if (*th).function.acv.is_none() {
            i = 0 as ::core::ffi::c_int;
            while i < MAXCEILINGS {
                if g.p_ceilng.activeceilings[i as usize] == th as *mut ceiling_t {
                    break;
                }
                i += 1;
            }
            if i < MAXCEILINGS {
                saveg_write8(g, tc_ceiling as ::core::ffi::c_int as byte);
                saveg_write_pad(g);
                saveg_write_ceiling_t(g, th as *mut ceiling_t);
            }
        } else if (*th).function.acp1
            == ::core::mem::transmute::<
                Option<unsafe extern "C" fn(&mut GameState, *mut ceiling_t) -> ()>,
                actionf_p1,
            >(Some(
                T_MoveCeiling as unsafe extern "C" fn(&mut GameState, *mut ceiling_t) -> (),
            ))
        {
            saveg_write8(g, tc_ceiling as ::core::ffi::c_int as byte);
            saveg_write_pad(g);
            saveg_write_ceiling_t(g, th as *mut ceiling_t);
        } else if (*th).function.acp1
            == ::core::mem::transmute::<Option<unsafe extern "C" fn(&mut GameState, *mut vldoor_t) -> ()>, actionf_p1>(
                Some(T_VerticalDoor as unsafe extern "C" fn(&mut GameState, *mut vldoor_t) -> ()),
            )
        {
            saveg_write8(g, tc_door as ::core::ffi::c_int as byte);
            saveg_write_pad(g);
            saveg_write_vldoor_t(g, th as *mut vldoor_t);
        } else if (*th).function.acp1
            == ::core::mem::transmute::<
                Option<unsafe extern "C" fn(&mut GameState, *mut floormove_t) -> ()>,
                actionf_p1,
            >(Some(
                T_MoveFloor as unsafe extern "C" fn(&mut GameState, *mut floormove_t) -> (),
            ))
        {
            saveg_write8(g, tc_floor as ::core::ffi::c_int as byte);
            saveg_write_pad(g);
            saveg_write_floormove_t(g, th as *mut floormove_t);
        } else if (*th).function.acp1
            == ::core::mem::transmute::<Option<unsafe extern "C" fn(&mut GameState, *mut plat_t) -> ()>, actionf_p1>(
                Some(T_PlatRaise as unsafe extern "C" fn(&mut GameState, *mut plat_t) -> ()),
            )
        {
            saveg_write8(g, tc_plat as ::core::ffi::c_int as byte);
            saveg_write_pad(g);
            saveg_write_plat_t(g, th as *mut plat_t);
        } else if (*th).function.acp1
            == ::core::mem::transmute::<
                Option<unsafe extern "C" fn(&mut GameState, *mut lightflash_t) -> ()>,
                actionf_p1,
            >(Some(
                T_LightFlash as unsafe extern "C" fn(&mut GameState, *mut lightflash_t) -> (),
            ))
        {
            saveg_write8(g, tc_flash as ::core::ffi::c_int as byte);
            saveg_write_pad(g);
            saveg_write_lightflash_t(g, th as *mut lightflash_t);
        } else if (*th).function.acp1
            == ::core::mem::transmute::<Option<unsafe extern "C" fn(&mut GameState, *mut strobe_t) -> ()>, actionf_p1>(
                Some(T_StrobeFlash as unsafe extern "C" fn(&mut GameState, *mut strobe_t) -> ()),
            )
        {
            saveg_write8(g, tc_strobe as ::core::ffi::c_int as byte);
            saveg_write_pad(g);
            saveg_write_strobe_t(g, th as *mut strobe_t);
        } else if (*th).function.acp1
            == ::core::mem::transmute::<Option<unsafe extern "C" fn(&mut GameState, *mut glow_t) -> ()>, actionf_p1>(
                Some(T_Glow as unsafe extern "C" fn(&mut GameState, *mut glow_t) -> ()),
            )
        {
            saveg_write8(g, tc_glow as ::core::ffi::c_int as byte);
            saveg_write_pad(g);
            saveg_write_glow_t(g, th as *mut glow_t);
        }
    }
    saveg_write8(g, tc_endspecials as ::core::ffi::c_int as byte);
}
#[no_mangle]
pub unsafe extern "C" fn P_UnArchiveSpecials(g: &mut GameState) {
    let mut tclass: byte = 0;
    let mut ceiling: *mut ceiling_t = ::core::ptr::null_mut::<ceiling_t>();
    let mut door: *mut vldoor_t = ::core::ptr::null_mut::<vldoor_t>();
    let mut floor: *mut floormove_t = ::core::ptr::null_mut::<floormove_t>();
    let mut plat: *mut plat_t = ::core::ptr::null_mut::<plat_t>();
    let mut flash: *mut lightflash_t = ::core::ptr::null_mut::<lightflash_t>();
    let mut strobe: *mut strobe_t = ::core::ptr::null_mut::<strobe_t>();
    let mut glow: *mut glow_t = ::core::ptr::null_mut::<glow_t>();
    loop {
        tclass = saveg_read8(g);
        match tclass as ::core::ffi::c_int {
            7 => return,
            0 => {
                saveg_read_pad(g);
                ceiling = Z_Malloc(g, 
                    ::core::mem::size_of::<ceiling_t>() as ::core::ffi::c_int,
                    PU_LEVEL as ::core::ffi::c_int,
                    NULL,
                ) as *mut ceiling_t;
                saveg_read_ceiling_t(g, ceiling);
                (*(*ceiling).sector).specialdata = ceiling as *mut ::core::ffi::c_void;
                if (*ceiling).thinker.function.acp1.is_some() {
                    (*ceiling).thinker.function.acp1 = ::core::mem::transmute::<
                        Option<unsafe extern "C" fn(&mut GameState, *mut ceiling_t) -> ()>,
                        actionf_p1,
                    >(Some(
                        T_MoveCeiling as unsafe extern "C" fn(&mut GameState, *mut ceiling_t) -> (),
                    ));
                }
                P_AddThinker(g, &raw mut (*ceiling).thinker);
                P_AddActiveCeiling(g, ceiling);
            }
            1 => {
                saveg_read_pad(g);
                door = Z_Malloc(g, 
                    ::core::mem::size_of::<vldoor_t>() as ::core::ffi::c_int,
                    PU_LEVEL as ::core::ffi::c_int,
                    NULL,
                ) as *mut vldoor_t;
                saveg_read_vldoor_t(g, door);
                (*(*door).sector).specialdata = door as *mut ::core::ffi::c_void;
                (*door).thinker.function.acp1 = ::core::mem::transmute::<
                    Option<unsafe extern "C" fn(&mut GameState, *mut vldoor_t) -> ()>,
                    actionf_p1,
                >(Some(
                    T_VerticalDoor as unsafe extern "C" fn(&mut GameState, *mut vldoor_t) -> (),
                ));
                P_AddThinker(g, &raw mut (*door).thinker);
            }
            2 => {
                saveg_read_pad(g);
                floor = Z_Malloc(g, 
                    ::core::mem::size_of::<floormove_t>() as ::core::ffi::c_int,
                    PU_LEVEL as ::core::ffi::c_int,
                    NULL,
                ) as *mut floormove_t;
                saveg_read_floormove_t(g, floor);
                (*(*floor).sector).specialdata = floor as *mut ::core::ffi::c_void;
                (*floor).thinker.function.acp1 = ::core::mem::transmute::<
                    Option<unsafe extern "C" fn(&mut GameState, *mut floormove_t) -> ()>,
                    actionf_p1,
                >(Some(
                    T_MoveFloor as unsafe extern "C" fn(&mut GameState, *mut floormove_t) -> (),
                ));
                P_AddThinker(g, &raw mut (*floor).thinker);
            }
            3 => {
                saveg_read_pad(g);
                plat = Z_Malloc(g, 
                    ::core::mem::size_of::<plat_t>() as ::core::ffi::c_int,
                    PU_LEVEL as ::core::ffi::c_int,
                    NULL,
                ) as *mut plat_t;
                saveg_read_plat_t(g, plat);
                (*(*plat).sector).specialdata = plat as *mut ::core::ffi::c_void;
                if (*plat).thinker.function.acp1.is_some() {
                    (*plat).thinker.function.acp1 = ::core::mem::transmute::<
                        Option<unsafe extern "C" fn(&mut GameState, *mut plat_t) -> ()>,
                        actionf_p1,
                    >(Some(
                        T_PlatRaise as unsafe extern "C" fn(&mut GameState, *mut plat_t) -> (),
                    ));
                }
                P_AddThinker(g, &raw mut (*plat).thinker);
                P_AddActivePlat(g, plat);
            }
            4 => {
                saveg_read_pad(g);
                flash = Z_Malloc(g, 
                    ::core::mem::size_of::<lightflash_t>() as ::core::ffi::c_int,
                    PU_LEVEL as ::core::ffi::c_int,
                    NULL,
                ) as *mut lightflash_t;
                saveg_read_lightflash_t(g, flash);
                (*flash).thinker.function.acp1 = ::core::mem::transmute::<
                    Option<unsafe extern "C" fn(&mut GameState, *mut lightflash_t) -> ()>,
                    actionf_p1,
                >(Some(
                    T_LightFlash as unsafe extern "C" fn(&mut GameState, *mut lightflash_t) -> (),
                ));
                P_AddThinker(g, &raw mut (*flash).thinker);
            }
            5 => {
                saveg_read_pad(g);
                strobe = Z_Malloc(g, 
                    ::core::mem::size_of::<strobe_t>() as ::core::ffi::c_int,
                    PU_LEVEL as ::core::ffi::c_int,
                    NULL,
                ) as *mut strobe_t;
                saveg_read_strobe_t(g, strobe);
                (*strobe).thinker.function.acp1 = ::core::mem::transmute::<
                    Option<unsafe extern "C" fn(&mut GameState, *mut strobe_t) -> ()>,
                    actionf_p1,
                >(Some(
                    T_StrobeFlash as unsafe extern "C" fn(&mut GameState, *mut strobe_t) -> (),
                ));
                P_AddThinker(g, &raw mut (*strobe).thinker);
            }
            6 => {
                saveg_read_pad(g);
                glow = Z_Malloc(g, 
                    ::core::mem::size_of::<glow_t>() as ::core::ffi::c_int,
                    PU_LEVEL as ::core::ffi::c_int,
                    NULL,
                ) as *mut glow_t;
                saveg_read_glow_t(g, glow);
                (*glow).thinker.function.acp1 =
                    ::core::mem::transmute::<
                        Option<unsafe extern "C" fn(&mut GameState, *mut glow_t) -> ()>,
                        actionf_p1,
                    >(Some(T_Glow as unsafe extern "C" fn(&mut GameState, *mut glow_t) -> ()));
                P_AddThinker(g, &raw mut (*glow).thinker);
            }
            _ => {
                I_Error(g, 
                    b"P_UnarchiveSpecials:Unknown tclass %i in savegame\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    tclass as ::core::ffi::c_int,
                );
            }
        }
    }
}

pub struct PSavegState {
    pub save_stream: *mut FILE,
    pub savegamelength: ::core::ffi::c_int,
    pub savegame_error: boolean,
    pub specials_e: C2RustUnnamed_tc_endspecials,
}
impl PSavegState {
    pub const fn new() -> Self {
        Self {
            save_stream: ::core::ptr::null::<FILE>() as *mut FILE,
            savegamelength: 0,
            savegame_error: 0,
            specials_e: tc_ceiling,
        }
    }
}
