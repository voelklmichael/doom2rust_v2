use crate::types::{VertexRef, SideRef, SubsectorRef};
use crate::types::SectorRef;
use crate::types::SpecialRef;
use crate::types::MobjRef;
use crate::types::*;
use crate::src::g_game::{G_VanillaVersionCode};
use crate::src::i_system::{I_Error};
use crate::src::p_ceilng::{P_AddActiveCeiling, T_MoveCeiling};
use crate::src::p_doors::{T_VerticalDoor};
use crate::src::p_floor::{T_MoveFloor};
use crate::src::p_lights::{T_Glow, T_LightFlash, T_StrobeFlash};
use crate::src::p_maputl::{P_SetThingPosition};
use crate::src::p_mobj::{P_MobjThinker, P_RemoveMobj};
use crate::src::p_plats::{P_AddActivePlat, T_PlatRaise};
use crate::src::p_tick::{P_AddThinker, P_NewMobj, P_AddSpecial, P_InitThinkers, P_SetStasis, Sched, Thinker};
use crate::src::game::{GameState};
pub fn P_TempSaveGameFile(g: &mut GameState) -> String {
    ::std::format!("{}temp.dsg", g.d_main.savegamedir)
}
pub fn P_SaveGameFile(g: &mut GameState, slot: ::core::ffi::c_int) -> String {
    ::std::format!("{}doomsav{}.dsg", g.d_main.savegamedir, slot)
}
fn saveg_read8(g: &mut GameState) -> byte {
    let mut result: byte = 0;
    match g.p_saveg.save_stream.as_mut().and_then(|s| s.read8()) {
        Some(b) => result = b,
        None => {
        if g.p_saveg.savegame_error == 0 {
            ::std::eprint!("saveg_read8: Unexpected end of file while reading save game\n");
            g.p_saveg.savegame_error = true_0 as boolean;
        }
        }
    }
    return result;
}
fn saveg_write8(g: &mut GameState, mut value: byte) {
    if !g.p_saveg.save_stream.as_mut().map_or(false, |s| s.write8(value)) {
        if g.p_saveg.savegame_error == 0 {
            ::std::eprint!("saveg_write8: Error while writing save game\n");
            g.p_saveg.savegame_error = true_0 as boolean;
        }
    }
}
fn saveg_read16(g: &mut GameState) -> ::core::ffi::c_short {
    let mut result: ::core::ffi::c_int = 0;
    result = saveg_read8(g) as ::core::ffi::c_int;
    result |= (saveg_read8(g) as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
    return result as ::core::ffi::c_short;
}
fn saveg_write16(g: &mut GameState, mut value: ::core::ffi::c_short) {
    saveg_write8(g, (value as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) as byte);
    saveg_write8(g, 
        (value as ::core::ffi::c_int >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int)
            as byte,
    );
}
fn saveg_read32(g: &mut GameState) -> ::core::ffi::c_int {
    let mut result: ::core::ffi::c_int = 0;
    result = saveg_read8(g) as ::core::ffi::c_int;
    result |= (saveg_read8(g) as ::core::ffi::c_int) << 8 as ::core::ffi::c_int;
    result |= (saveg_read8(g) as ::core::ffi::c_int) << 16 as ::core::ffi::c_int;
    result |= (saveg_read8(g) as ::core::ffi::c_int) << 24 as ::core::ffi::c_int;
    return result;
}
fn saveg_write32(g: &mut GameState, mut value: ::core::ffi::c_int) {
    saveg_write8(g, (value & 0xff as ::core::ffi::c_int) as byte);
    saveg_write8(g, (value >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) as byte);
    saveg_write8(g, (value >> 16 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) as byte);
    saveg_write8(g, (value >> 24 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) as byte);
}
fn saveg_read_pad(g: &mut GameState) {
    let mut pos: ::core::ffi::c_ulong = 0;
    let mut padding: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    pos = g.p_saveg.save_stream.as_ref().map_or(0, |s| s.tell()) as ::core::ffi::c_ulong;
    padding = ((4 as ::core::ffi::c_ulong).wrapping_sub(pos & 3 as ::core::ffi::c_ulong)
        & 3 as ::core::ffi::c_ulong) as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < padding {
        saveg_read8(g);
        i += 1;
    }
}
fn saveg_write_pad(g: &mut GameState) {
    let mut pos: ::core::ffi::c_ulong = 0;
    let mut padding: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    pos = g.p_saveg.save_stream.as_ref().map_or(0, |s| s.tell()) as ::core::ffi::c_ulong;
    padding = ((4 as ::core::ffi::c_ulong).wrapping_sub(pos & 3 as ::core::ffi::c_ulong)
        & 3 as ::core::ffi::c_ulong) as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < padding {
        saveg_write8(g, 0 as byte);
        i += 1;
    }
}
/// Pointer-sized fields of the vanilla savegame format. They are ignored on load; on save they hold
/// the (stable) handle value of the referenced object instead of a memory address (0 = none).
fn saveg_readp(g: &mut GameState) -> ::core::ffi::c_int {
    saveg_read32(g)
}
fn saveg_writep(g: &mut GameState, p: ::core::ffi::c_int) {
    saveg_write32(g, p);
}
fn saveg_read_mapthing_t(g: &mut GameState, str: &mut mapthing_t) {
    str.x = saveg_read16(g);
    str.y = saveg_read16(g);
    str.angle = saveg_read16(g);
    str.type_0 = saveg_read16(g);
    str.options = saveg_read16(g);
}
fn saveg_write_mapthing_t(g: &mut GameState, str: &mapthing_t) {
    saveg_write16(g, str.x);
    saveg_write16(g, str.y);
    saveg_write16(g, str.angle);
    saveg_write16(g, str.type_0);
    saveg_write16(g, str.options);
}
/// Header of an archived special: two (unused) link pointers and the think function word, which is
/// non-zero for a running special and zero for one in stasis. Returns whether it is running.
fn saveg_read_special_hdr(g: &mut GameState) -> bool {
    saveg_readp(g);
    saveg_readp(g);
    saveg_readp(g) != 0
}
fn saveg_write_special_hdr(g: &mut GameState, think: usize, running: bool) {
    saveg_writep(g, 0);
    saveg_writep(g, 0);
    saveg_writep(g, if running { think as ::core::ffi::c_int } else { 0 });
}
fn saveg_read_mobj_t(g: &mut GameState, str: &mut mobj_t) {
    let mut pl: ::core::ffi::c_int = 0;
    saveg_read_special_hdr(g);
    str.x = saveg_read32(g) as fixed_t;
    str.y = saveg_read32(g) as fixed_t;
    str.z = saveg_read32(g) as fixed_t;
    saveg_readp(g);
    str.snext = MobjRef::NONE;
    saveg_readp(g);
    str.sprev = MobjRef::NONE;
    str.angle = saveg_read32(g) as angle_t;
    str.sprite = saveg_read32(g) as spritenum_t;
    str.frame = saveg_read32(g);
    saveg_readp(g);
    str.bnext = MobjRef::NONE;
    saveg_readp(g);
    str.bprev = MobjRef::NONE;
    saveg_readp(g);
    str.subsector = SubsectorRef::NONE;
    str.floorz = saveg_read32(g) as fixed_t;
    str.ceilingz = saveg_read32(g) as fixed_t;
    str.radius = saveg_read32(g) as fixed_t;
    str.height = saveg_read32(g) as fixed_t;
    str.momx = saveg_read32(g) as fixed_t;
    str.momy = saveg_read32(g) as fixed_t;
    str.momz = saveg_read32(g) as fixed_t;
    str.validcount = saveg_read32(g);
    str.type_0 = saveg_read32(g) as mobjtype_t;
    saveg_readp(g);
    str.info = InfoRef::NONE;
    str.tics = saveg_read32(g);
    str.state = StateRef::from_index(saveg_read32(g) as i64);
    str.flags = saveg_read32(g);
    str.health = saveg_read32(g);
    str.movedir = saveg_read32(g);
    str.movecount = saveg_read32(g);
    saveg_readp(g);
    str.target = MobjRef::NONE;
    str.reactiontime = saveg_read32(g);
    str.threshold = saveg_read32(g);
    pl = saveg_read32(g);
    if pl > 0 as ::core::ffi::c_int {
        str.player = PlayerRef::from_index((pl - 1) as i64);
        str.player.get_mut(&mut g.g_game).mo = MobjRef(str.thinker.id as u64 + 1);
    } else {
        str.player = PlayerRef::NONE;
    }
    str.lastlook = saveg_read32(g);
    saveg_read_mapthing_t(g, &mut str.spawnpoint);
    saveg_readp(g);
    str.tracer = MobjRef::NONE;
}
fn saveg_write_mobj_t(g: &mut GameState, str: &mobj_t) {
    saveg_write_special_hdr(g, 1, true);
    saveg_write32(g, str.x as ::core::ffi::c_int);
    saveg_write32(g, str.y as ::core::ffi::c_int);
    saveg_write32(g, str.z as ::core::ffi::c_int);
    saveg_writep(g, str.snext.0 as ::core::ffi::c_int);
    saveg_writep(g, str.sprev.0 as ::core::ffi::c_int);
    saveg_write32(g, str.angle as ::core::ffi::c_int);
    saveg_write32(g, str.sprite as ::core::ffi::c_int);
    saveg_write32(g, str.frame);
    saveg_writep(g, str.bnext.0 as ::core::ffi::c_int);
    saveg_writep(g, str.bprev.0 as ::core::ffi::c_int);
    saveg_writep(g, str.subsector.0 as ::core::ffi::c_int);
    saveg_write32(g, str.floorz as ::core::ffi::c_int);
    saveg_write32(g, str.ceilingz as ::core::ffi::c_int);
    saveg_write32(g, str.radius as ::core::ffi::c_int);
    saveg_write32(g, str.height as ::core::ffi::c_int);
    saveg_write32(g, str.momx as ::core::ffi::c_int);
    saveg_write32(g, str.momy as ::core::ffi::c_int);
    saveg_write32(g, str.momz as ::core::ffi::c_int);
    saveg_write32(g, str.validcount);
    saveg_write32(g, str.type_0 as ::core::ffi::c_int);
    saveg_writep(g, str.info.0 as ::core::ffi::c_int);
    saveg_write32(g, str.tics);
    saveg_write32(g, str.state.index() as ::core::ffi::c_int);
    saveg_write32(g, str.flags);
    saveg_write32(g, str.health);
    saveg_write32(g, str.movedir);
    saveg_write32(g, str.movecount);
    saveg_writep(g, str.target.0 as ::core::ffi::c_int);
    saveg_write32(g, str.reactiontime);
    saveg_write32(g, str.threshold);
    if !str.player.is_none() {
        saveg_write32(g, str.player.index() as ::core::ffi::c_int + 1);
    } else {
        saveg_write32(g, 0 as ::core::ffi::c_int);
    }
    saveg_write32(g, str.lastlook);
    saveg_write_mapthing_t(g, &str.spawnpoint);
    saveg_writep(g, str.tracer.0 as ::core::ffi::c_int);
}
fn saveg_read_ticcmd_t(g: &mut GameState, str: &mut ticcmd_t) {
    str.forwardmove = saveg_read8(g) as ::core::ffi::c_schar;
    str.sidemove = saveg_read8(g) as ::core::ffi::c_schar;
    str.angleturn = saveg_read16(g);
    str.consistancy = saveg_read16(g) as byte;
    str.chatchar = saveg_read8(g);
    str.buttons = saveg_read8(g);
}
fn saveg_write_ticcmd_t(g: &mut GameState, str: &ticcmd_t) {
    saveg_write8(g, str.forwardmove as byte);
    saveg_write8(g, str.sidemove as byte);
    saveg_write16(g, str.angleturn);
    saveg_write16(g, str.consistancy as ::core::ffi::c_short);
    saveg_write8(g, str.chatchar);
    saveg_write8(g, str.buttons);
}
fn saveg_read_pspdef_t(g: &mut GameState, str: &mut pspdef_t) {
    let mut state: ::core::ffi::c_int = 0;
    state = saveg_read32(g);
    if state > 0 as ::core::ffi::c_int {
        str.state = StateRef::from_index(state as i64);
    } else {
        str.state = StateRef::NONE;
    }
    str.tics = saveg_read32(g);
    str.sx = saveg_read32(g) as fixed_t;
    str.sy = saveg_read32(g) as fixed_t;
}
fn saveg_write_pspdef_t(g: &mut GameState, str: &pspdef_t) {
    if !str.state.is_none() {
        saveg_write32(g, str.state.index() as ::core::ffi::c_int);
    } else {
        saveg_write32(g, 0 as ::core::ffi::c_int);
    }
    saveg_write32(g, str.tics);
    saveg_write32(g, str.sx as ::core::ffi::c_int);
    saveg_write32(g, str.sy as ::core::ffi::c_int);
}
fn saveg_read_player_t(g: &mut GameState, str: &mut player_t) {
    let mut i: ::core::ffi::c_int = 0;
    saveg_readp(g);
    str.mo = MobjRef::NONE;
    str.playerstate = saveg_read32(g) as playerstate_t;
    saveg_read_ticcmd_t(g, &mut str.cmd);
    str.viewz = saveg_read32(g) as fixed_t;
    str.viewheight = saveg_read32(g) as fixed_t;
    str.deltaviewheight = saveg_read32(g) as fixed_t;
    str.bob = saveg_read32(g) as fixed_t;
    str.health = saveg_read32(g);
    str.armorpoints = saveg_read32(g);
    str.armortype = saveg_read32(g);
    i = 0 as ::core::ffi::c_int;
    while i < NUMPOWERS as ::core::ffi::c_int {
        str.powers[i as usize] = saveg_read32(g);
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < NUMCARDS as ::core::ffi::c_int {
        str.cards[i as usize] = saveg_read32(g) as boolean;
        i += 1;
    }
    str.backpack = saveg_read32(g) as boolean;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        str.frags[i as usize] = saveg_read32(g);
        i += 1;
    }
    str.readyweapon = saveg_read32(g) as weapontype_t;
    str.pendingweapon = saveg_read32(g) as weapontype_t;
    i = 0 as ::core::ffi::c_int;
    while i < NUMWEAPONS as ::core::ffi::c_int {
        str.weaponowned[i as usize] = saveg_read32(g) as boolean;
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < NUMAMMO as ::core::ffi::c_int {
        str.ammo[i as usize] = saveg_read32(g);
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < NUMAMMO as ::core::ffi::c_int {
        str.maxammo[i as usize] = saveg_read32(g);
        i += 1;
    }
    str.attackdown = saveg_read32(g);
    str.usedown = saveg_read32(g);
    str.cheats = saveg_read32(g);
    str.refire = saveg_read32(g);
    str.killcount = saveg_read32(g);
    str.itemcount = saveg_read32(g);
    str.secretcount = saveg_read32(g);
    saveg_readp(g);
    str.message = None;
    str.damagecount = saveg_read32(g);
    str.bonuscount = saveg_read32(g);
    saveg_readp(g);
    str.attacker = MobjRef::NONE;
    str.extralight = saveg_read32(g);
    str.fixedcolormap = saveg_read32(g);
    str.colormap = saveg_read32(g);
    i = 0 as ::core::ffi::c_int;
    while i < NUMPSPRITES as ::core::ffi::c_int {
        saveg_read_pspdef_t(g, &mut str.psprites[i as usize]);
        i += 1;
    }
    str.didsecret = saveg_read32(g) as boolean;
}
fn saveg_write_player_t(g: &mut GameState, str: &player_t) {
    let mut i: ::core::ffi::c_int = 0;
    saveg_writep(g, str.mo.0 as ::core::ffi::c_int);
    saveg_write32(g, str.playerstate as ::core::ffi::c_int);
    saveg_write_ticcmd_t(g, &str.cmd);
    saveg_write32(g, str.viewz as ::core::ffi::c_int);
    saveg_write32(g, str.viewheight as ::core::ffi::c_int);
    saveg_write32(g, str.deltaviewheight as ::core::ffi::c_int);
    saveg_write32(g, str.bob as ::core::ffi::c_int);
    saveg_write32(g, str.health);
    saveg_write32(g, str.armorpoints);
    saveg_write32(g, str.armortype);
    i = 0 as ::core::ffi::c_int;
    while i < NUMPOWERS as ::core::ffi::c_int {
        saveg_write32(g, str.powers[i as usize]);
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < NUMCARDS as ::core::ffi::c_int {
        saveg_write32(g, str.cards[i as usize] as ::core::ffi::c_int);
        i += 1;
    }
    saveg_write32(g, str.backpack as ::core::ffi::c_int);
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        saveg_write32(g, str.frags[i as usize]);
        i += 1;
    }
    saveg_write32(g, str.readyweapon as ::core::ffi::c_int);
    saveg_write32(g, str.pendingweapon as ::core::ffi::c_int);
    i = 0 as ::core::ffi::c_int;
    while i < NUMWEAPONS as ::core::ffi::c_int {
        saveg_write32(g, str.weaponowned[i as usize] as ::core::ffi::c_int);
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < NUMAMMO as ::core::ffi::c_int {
        saveg_write32(g, str.ammo[i as usize]);
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < NUMAMMO as ::core::ffi::c_int {
        saveg_write32(g, str.maxammo[i as usize]);
        i += 1;
    }
    saveg_write32(g, str.attackdown);
    saveg_write32(g, str.usedown);
    saveg_write32(g, str.cheats);
    saveg_write32(g, str.refire);
    saveg_write32(g, str.killcount);
    saveg_write32(g, str.itemcount);
    saveg_write32(g, str.secretcount);
    saveg_writep(g, 0);
    saveg_write32(g, str.damagecount);
    saveg_write32(g, str.bonuscount);
    saveg_writep(g, str.attacker.0 as ::core::ffi::c_int);
    saveg_write32(g, str.extralight);
    saveg_write32(g, str.fixedcolormap);
    saveg_write32(g, str.colormap);
    i = 0 as ::core::ffi::c_int;
    while i < NUMPSPRITES as ::core::ffi::c_int {
        saveg_write_pspdef_t(g, &str.psprites[i as usize]);
        i += 1;
    }
    saveg_write32(g, str.didsecret as ::core::ffi::c_int);
}
fn saveg_read_ceiling_t(g: &mut GameState, str: &mut ceiling_t) {
    let mut sector: ::core::ffi::c_int = 0;
    str.type_0 = saveg_read32(g) as ceiling_e;
    sector = saveg_read32(g);
    str.sector = SectorRef(sector as i64);
    str.bottomheight = saveg_read32(g) as fixed_t;
    str.topheight = saveg_read32(g) as fixed_t;
    str.speed = saveg_read32(g) as fixed_t;
    str.crush = saveg_read32(g) as boolean;
    str.direction = saveg_read32(g);
    str.tag = saveg_read32(g);
    str.olddirection = saveg_read32(g);
}
fn saveg_write_ceiling_t(g: &mut GameState, str: &ceiling_t) {
    saveg_write32(g, str.type_0 as ::core::ffi::c_int);
    { let __a0 = str.sector.0 as ::core::ffi::c_long as ::core::ffi::c_int; saveg_write32(g, __a0); };
    saveg_write32(g, str.bottomheight as ::core::ffi::c_int);
    saveg_write32(g, str.topheight as ::core::ffi::c_int);
    saveg_write32(g, str.speed as ::core::ffi::c_int);
    saveg_write32(g, str.crush as ::core::ffi::c_int);
    saveg_write32(g, str.direction);
    saveg_write32(g, str.tag);
    saveg_write32(g, str.olddirection);
}
fn saveg_read_vldoor_t(g: &mut GameState, str: &mut vldoor_t) {
    let mut sector: ::core::ffi::c_int = 0;
    str.type_0 = saveg_read32(g) as vldoor_e;
    sector = saveg_read32(g);
    str.sector = SectorRef(sector as i64);
    str.topheight = saveg_read32(g) as fixed_t;
    str.speed = saveg_read32(g) as fixed_t;
    str.direction = saveg_read32(g);
    str.topwait = saveg_read32(g);
    str.topcountdown = saveg_read32(g);
}
fn saveg_write_vldoor_t(g: &mut GameState, str: &vldoor_t) {
    saveg_write32(g, str.type_0 as ::core::ffi::c_int);
    { let __a0 = str.sector.0 as ::core::ffi::c_long as ::core::ffi::c_int; saveg_write32(g, __a0); };
    saveg_write32(g, str.topheight as ::core::ffi::c_int);
    saveg_write32(g, str.speed as ::core::ffi::c_int);
    saveg_write32(g, str.direction);
    saveg_write32(g, str.topwait);
    saveg_write32(g, str.topcountdown);
}
fn saveg_read_floormove_t(g: &mut GameState, str: &mut floormove_t) {
    let mut sector: ::core::ffi::c_int = 0;
    str.type_0 = saveg_read32(g) as floor_e;
    str.crush = saveg_read32(g) as boolean;
    sector = saveg_read32(g);
    str.sector = SectorRef(sector as i64);
    str.direction = saveg_read32(g);
    str.newspecial = saveg_read32(g);
    str.texture = saveg_read16(g);
    str.floordestheight = saveg_read32(g) as fixed_t;
    str.speed = saveg_read32(g) as fixed_t;
}
fn saveg_write_floormove_t(g: &mut GameState, str: &floormove_t) {
    saveg_write32(g, str.type_0 as ::core::ffi::c_int);
    saveg_write32(g, str.crush as ::core::ffi::c_int);
    { let __a0 = str.sector.0 as ::core::ffi::c_long as ::core::ffi::c_int; saveg_write32(g, __a0); };
    saveg_write32(g, str.direction);
    saveg_write32(g, str.newspecial);
    saveg_write16(g, str.texture);
    saveg_write32(g, str.floordestheight as ::core::ffi::c_int);
    saveg_write32(g, str.speed as ::core::ffi::c_int);
}
fn saveg_read_plat_t(g: &mut GameState, str: &mut plat_t) {
    let mut sector: ::core::ffi::c_int = 0;
    sector = saveg_read32(g);
    str.sector = SectorRef(sector as i64);
    str.speed = saveg_read32(g) as fixed_t;
    str.low = saveg_read32(g) as fixed_t;
    str.high = saveg_read32(g) as fixed_t;
    str.wait = saveg_read32(g);
    str.count = saveg_read32(g);
    str.status = saveg_read32(g) as plat_e;
    str.oldstatus = saveg_read32(g) as plat_e;
    str.crush = saveg_read32(g) as boolean;
    str.tag = saveg_read32(g);
    str.type_0 = saveg_read32(g) as plattype_e;
}
fn saveg_write_plat_t(g: &mut GameState, str: &plat_t) {
    { let __a0 = str.sector.0 as ::core::ffi::c_long as ::core::ffi::c_int; saveg_write32(g, __a0); };
    saveg_write32(g, str.speed as ::core::ffi::c_int);
    saveg_write32(g, str.low as ::core::ffi::c_int);
    saveg_write32(g, str.high as ::core::ffi::c_int);
    saveg_write32(g, str.wait);
    saveg_write32(g, str.count);
    saveg_write32(g, str.status as ::core::ffi::c_int);
    saveg_write32(g, str.oldstatus as ::core::ffi::c_int);
    saveg_write32(g, str.crush as ::core::ffi::c_int);
    saveg_write32(g, str.tag);
    saveg_write32(g, str.type_0 as ::core::ffi::c_int);
}
fn saveg_read_lightflash_t(g: &mut GameState, str: &mut lightflash_t) {
    let mut sector: ::core::ffi::c_int = 0;
    sector = saveg_read32(g);
    str.sector = SectorRef(sector as i64);
    str.count = saveg_read32(g);
    str.maxlight = saveg_read32(g);
    str.minlight = saveg_read32(g);
    str.maxtime = saveg_read32(g);
    str.mintime = saveg_read32(g);
}
fn saveg_write_lightflash_t(g: &mut GameState, str: &lightflash_t) {
    { let __a0 = str.sector.0 as ::core::ffi::c_long as ::core::ffi::c_int; saveg_write32(g, __a0); };
    saveg_write32(g, str.count);
    saveg_write32(g, str.maxlight);
    saveg_write32(g, str.minlight);
    saveg_write32(g, str.maxtime);
    saveg_write32(g, str.mintime);
}
fn saveg_read_strobe_t(g: &mut GameState, str: &mut strobe_t) {
    let mut sector: ::core::ffi::c_int = 0;
    sector = saveg_read32(g);
    str.sector = SectorRef(sector as i64);
    str.count = saveg_read32(g);
    str.minlight = saveg_read32(g);
    str.maxlight = saveg_read32(g);
    str.darktime = saveg_read32(g);
    str.brighttime = saveg_read32(g);
}
fn saveg_write_strobe_t(g: &mut GameState, str: &strobe_t) {
    { let __a0 = str.sector.0 as ::core::ffi::c_long as ::core::ffi::c_int; saveg_write32(g, __a0); };
    saveg_write32(g, str.count);
    saveg_write32(g, str.minlight);
    saveg_write32(g, str.maxlight);
    saveg_write32(g, str.darktime);
    saveg_write32(g, str.brighttime);
}
fn saveg_read_glow_t(g: &mut GameState, str: &mut glow_t) {
    let mut sector: ::core::ffi::c_int = 0;
    sector = saveg_read32(g);
    str.sector = SectorRef(sector as i64);
    str.minlight = saveg_read32(g);
    str.maxlight = saveg_read32(g);
    str.direction = saveg_read32(g);
}
fn saveg_write_glow_t(g: &mut GameState, str: &glow_t) {
    { let __a0 = str.sector.0 as ::core::ffi::c_long as ::core::ffi::c_int; saveg_write32(g, __a0); };
    saveg_write32(g, str.minlight);
    saveg_write32(g, str.maxlight);
    saveg_write32(g, str.direction);
}
#[no_mangle]
/// "version NNN" zero padded to VERSIONSIZE bytes, as written to / compared with the savegame header.
fn version_check_bytes(version: ::core::ffi::c_int) -> [u8; 16] {
    let mut out = [0u8; 16];
    let s = ::std::format!("version {}", version);
    let n = s.len().min(15);
    out[..n].copy_from_slice(&s.as_bytes()[..n]);
    out
}
pub fn P_WriteSaveGameHeader(g: &mut GameState, description: &str) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    for b in description.bytes().take_while(|&b| b != 0) {
        saveg_write8(g, b as byte);
        i += 1;
    }
    while i < SAVESTRINGSIZE {
        saveg_write8(g, 0 as byte);
        i += 1;
    }
    let name = version_check_bytes(G_VanillaVersionCode(g));
    i = 0 as ::core::ffi::c_int;
    while i < VERSIONSIZE {
        saveg_write8(g, name[i as usize]);
        i += 1;
    }
    { let __a0 = g.g_game.gameskill as byte; saveg_write8(g, __a0); };
    { let __a0 = g.g_game.gameepisode as byte; saveg_write8(g, __a0); };
    { let __a0 = g.g_game.gamemap as byte; saveg_write8(g, __a0); };
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        { let __a0 = g.g_game.playeringame[i as usize] as byte; saveg_write8(g, __a0); };
        i += 1;
    }
    { let __a0 = (g.p_tick.leveltime >> 16 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) as byte; saveg_write8(g, __a0); };
    { let __a0 = (g.p_tick.leveltime >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) as byte; saveg_write8(g, __a0); };
    { let __a0 = (g.p_tick.leveltime & 0xff as ::core::ffi::c_int) as byte; saveg_write8(g, __a0); };
}
pub fn P_ReadSaveGameHeader(g: &mut GameState) -> boolean {
    let mut i: ::core::ffi::c_int = 0;
    let mut a: byte = 0;
    let mut b: byte = 0;
    let mut c: byte = 0;
    let mut read_vcheck: [u8; 16] = [0; 16];
    i = 0 as ::core::ffi::c_int;
    while i < SAVESTRINGSIZE {
        saveg_read8(g);
        i += 1;
    }
    i = 0 as ::core::ffi::c_int;
    while i < VERSIONSIZE {
        read_vcheck[i as usize] = saveg_read8(g);
        i += 1;
    }
    let vcheck = version_check_bytes(G_VanillaVersionCode(g));
    if read_vcheck != vcheck {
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
pub fn P_ReadSaveGameEOF(g: &mut GameState) -> boolean {
    let mut value: ::core::ffi::c_int = 0;
    value = saveg_read8(g) as ::core::ffi::c_int;
    return (value == SAVEGAME_EOF) as ::core::ffi::c_int as boolean;
}
pub fn P_WriteSaveGameEOF(g: &mut GameState) {
    saveg_write8(g, SAVEGAME_EOF as byte);
}
pub fn P_ArchivePlayers(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if !(g.g_game.playeringame[i as usize] == 0) {
            saveg_write_pad(g);
            { let __t = g.g_game.players[i as usize]; saveg_write_player_t(g, &__t); }
        }
        i += 1;
    }
}
pub fn P_UnArchivePlayers(g: &mut GameState) {
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while i < MAXPLAYERS {
        if !(g.g_game.playeringame[i as usize] == 0) {
            saveg_read_pad(g);
            { let mut __t = g.g_game.players[i as usize]; saveg_read_player_t(g, &mut __t); g.g_game.players[i as usize] = __t; }
            g.g_game.players[i as usize].mo = MobjRef::NONE;
            g.g_game.players[i as usize].message = None;
            g.g_game.players[i as usize].attacker = MobjRef::NONE;
        }
        i += 1;
    }
}
#[no_mangle]
pub fn P_ArchiveWorld(g: &mut GameState) {
    for i in 0..g.p_setup.numsectors as usize {
        let sec = g.p_setup.sectors[i];
        saveg_write16(g, (sec.floorheight >> FRACBITS) as ::core::ffi::c_short);
        saveg_write16(g, (sec.ceilingheight >> FRACBITS) as ::core::ffi::c_short);
        saveg_write16(g, sec.floorpic);
        saveg_write16(g, sec.ceilingpic);
        saveg_write16(g, sec.lightlevel);
        saveg_write16(g, sec.special);
        saveg_write16(g, sec.tag);
    }
    for i in 0..g.p_setup.numlines as usize {
        let li = g.p_setup.lines[i];
        saveg_write16(g, li.flags);
        saveg_write16(g, li.special);
        saveg_write16(g, li.tag);
        for j in 0..2 {
            if li.sidenum[j] != -1 {
                let si = g.p_setup.sides[li.sidenum[j] as usize];
                saveg_write16(g, (si.textureoffset >> FRACBITS) as ::core::ffi::c_short);
                saveg_write16(g, (si.rowoffset >> FRACBITS) as ::core::ffi::c_short);
                saveg_write16(g, si.toptexture);
                saveg_write16(g, si.bottomtexture);
                saveg_write16(g, si.midtexture);
            }
        }
    }
}
#[no_mangle]
pub fn P_UnArchiveWorld(g: &mut GameState) {
    for i in 0..g.p_setup.numsectors as usize {
        let floorheight = ((saveg_read16(g) as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        let ceilingheight = ((saveg_read16(g) as ::core::ffi::c_int) << FRACBITS) as fixed_t;
        let floorpic = saveg_read16(g);
        let ceilingpic = saveg_read16(g);
        let lightlevel = saveg_read16(g);
        let special = saveg_read16(g);
        let tag = saveg_read16(g);
        let sec = &mut g.p_setup.sectors[i];
        sec.floorheight = floorheight;
        sec.ceilingheight = ceilingheight;
        sec.floorpic = floorpic;
        sec.ceilingpic = ceilingpic;
        sec.lightlevel = lightlevel;
        sec.special = special;
        sec.tag = tag;
        sec.specialdata = SpecialRef::NONE;
        sec.soundtarget = MobjRef::NONE;
    }
    for i in 0..g.p_setup.numlines as usize {
        let flags = saveg_read16(g);
        let special = saveg_read16(g);
        let tag = saveg_read16(g);
        let li = &mut g.p_setup.lines[i];
        li.flags = flags;
        li.special = special;
        li.tag = tag;
        let sidenum = li.sidenum;
        for j in 0..2 {
            if sidenum[j] != -1 {
                let textureoffset = ((saveg_read16(g) as ::core::ffi::c_int) << FRACBITS) as fixed_t;
                let rowoffset = ((saveg_read16(g) as ::core::ffi::c_int) << FRACBITS) as fixed_t;
                let tex_top = saveg_read16(g);
                let tex_bottom = saveg_read16(g);
                let tex_mid = saveg_read16(g);
                let si = &mut g.p_setup.sides[sidenum[j] as usize];
                si.textureoffset = textureoffset;
                si.rowoffset = rowoffset;
                si.toptexture = tex_top;
                si.bottomtexture = tex_bottom;
                si.midtexture = tex_mid;
            }
        }
    }
}
pub fn P_ArchiveThinkers(g: &mut GameState) {
    let mut th: MobjRef = MobjRef::NONE;
    let mut ti_th: usize = 0;
    while ti_th < g.p_tick.thinkers.len() {
        th = g.p_tick.thinker_mobj(ti_th);
        ti_th += 1;
        if th.is_none() {
            continue;
        }
        {
            saveg_write8(g, tc_mobj as ::core::ffi::c_int as byte);
            saveg_write_pad(g);
            { let __t = *g.p_tick.mobj(th); saveg_write_mobj_t(g, &__t); }
        }
    }
    saveg_write8(g, tc_end as ::core::ffi::c_int as byte);
}
pub fn P_UnArchiveThinkers(g: &mut GameState) {
    let mut tclass: byte = 0;
    let mut mobj: MobjRef = MobjRef::NONE;
    for ti in 0..g.p_tick.thinkers.len() {
        if let Thinker::Mobj(id) = &g.p_tick.thinkers[ti].kind {
            let th = g.p_tick.mobjs[id.0 as usize].mobj.thinker;
            if th.removed == 0 {
                P_RemoveMobj(g, MobjRef(th.id as u64 + 1));
            }
        }
    }
    P_InitThinkers(g);
    loop {
        tclass = saveg_read8(g);
        match tclass as ::core::ffi::c_int {
            0 => return,
            1 => {
                saveg_read_pad(g);
                mobj = P_NewMobj(g, PU_LEVEL as ::core::ffi::c_int);
                { let mut __t = *g.p_tick.mobj(mobj); saveg_read_mobj_t(g, &mut __t); *g.p_tick.mobj_mut(mobj) = __t; }
                g.p_tick.mobj_mut(mobj).target = MobjRef::NONE;
                g.p_tick.mobj_mut(mobj).tracer = MobjRef::NONE;
                P_SetThingPosition(g, mobj);
                g.p_tick.mobj_mut(mobj).info = InfoRef::from_index(g.p_tick.mobj(mobj).type_0 as i64);
                let sec = g.p_tick.mobj(mobj).subsector.get(&g.p_setup).sector;
                g.p_tick.mobj_mut(mobj).floorz = sec.get(&g.p_setup).floorheight;
                g.p_tick.mobj_mut(mobj).ceilingz = sec.get(&g.p_setup).ceilingheight;
                P_AddThinker(g, mobj);
            }
            _ => {
                I_Error(g, &::std::format!("Unknown tclass {} in savegame", tclass as ::core::ffi::c_int));
            }
        }
    }
}
pub fn P_ArchiveSpecials(g: &mut GameState) {
    let mut ti: usize = 0;
    while ti < g.p_tick.thinkers.len() {
        let slot = &mut g.p_tick.thinkers[ti];
        ti += 1;
        let running = slot.sched == Sched::Active;
        // Removed specials are skipped. A paused ceiling is written (it is in `activeceilings`);
        // a paused plat is not (vanilla quirk, kept).
        if slot.sched == Sched::Removed {
            continue;
        }
        match &mut slot.kind {
            Thinker::Ceiling(c) => {
                let __t: ceiling_t = **c;
                saveg_write8(g, tc_ceiling as ::core::ffi::c_int as byte);
                saveg_write_pad(g);
                saveg_write_special_hdr(g, 2, running);
                saveg_write_ceiling_t(g, &__t);
            }
            Thinker::Door(d) if running => {
                let __t: vldoor_t = **d;
                saveg_write8(g, tc_door as ::core::ffi::c_int as byte);
                saveg_write_pad(g);
                saveg_write_special_hdr(g, 3, true);
                saveg_write_vldoor_t(g, &__t);
            }
            Thinker::Floor(f) if running => {
                let __t: floormove_t = **f;
                saveg_write8(g, tc_floor as ::core::ffi::c_int as byte);
                saveg_write_pad(g);
                saveg_write_special_hdr(g, 4, true);
                saveg_write_floormove_t(g, &__t);
            }
            Thinker::Plat(pl) if running => {
                let __t: plat_t = **pl;
                saveg_write8(g, tc_plat as ::core::ffi::c_int as byte);
                saveg_write_pad(g);
                saveg_write_special_hdr(g, 5, true);
                saveg_write_plat_t(g, &__t);
            }
            Thinker::LightFlash(l) if running => {
                let __t: lightflash_t = **l;
                saveg_write8(g, tc_flash as ::core::ffi::c_int as byte);
                saveg_write_pad(g);
                saveg_write_special_hdr(g, 6, true);
                saveg_write_lightflash_t(g, &__t);
            }
            Thinker::Strobe(l) if running => {
                let __t: strobe_t = **l;
                saveg_write8(g, tc_strobe as ::core::ffi::c_int as byte);
                saveg_write_pad(g);
                saveg_write_special_hdr(g, 7, true);
                saveg_write_strobe_t(g, &__t);
            }
            Thinker::Glow(l) if running => {
                let __t: glow_t = **l;
                saveg_write8(g, tc_glow as ::core::ffi::c_int as byte);
                saveg_write_pad(g);
                saveg_write_special_hdr(g, 8, true);
                saveg_write_glow_t(g, &__t);
            }
            // Mobjs are archived separately; fire flickers are not archived (vanilla).
            _ => {}
        }
    }
    saveg_write8(g, tc_endspecials as ::core::ffi::c_int as byte);
}
pub fn P_UnArchiveSpecials(g: &mut GameState) {
    let mut tclass: byte = 0;
    let mut ceiling: SpecialRef = SpecialRef::NONE;
    let mut door: SpecialRef = SpecialRef::NONE;
    let mut floor: SpecialRef = SpecialRef::NONE;
    let mut plat: SpecialRef = SpecialRef::NONE;
    let mut flash: SpecialRef = SpecialRef::NONE;
    let mut strobe: SpecialRef = SpecialRef::NONE;
    let mut glow: SpecialRef = SpecialRef::NONE;
    loop {
        tclass = saveg_read8(g);
        match tclass as ::core::ffi::c_int {
            7 => return,
            0 => {
                saveg_read_pad(g);
                let running = saveg_read_special_hdr(g);
                ceiling = P_AddSpecial::<ceiling_t>(g, PU_LEVEL as ::core::ffi::c_int);
                { let mut __t: ceiling_t = *g.p_tick.ceiling(ceiling); saveg_read_ceiling_t(g, &mut __t); *g.p_tick.ceiling_mut(ceiling) = __t; }
                (g.p_tick.ceiling(ceiling).sector).get_mut(&mut g.p_setup).specialdata = ceiling;
                if !running {
                    P_SetStasis(g, ceiling, true);
                }
                P_AddActiveCeiling(g, ceiling);
            }
            1 => {
                saveg_read_pad(g);
                let _running = saveg_read_special_hdr(g);
                door = P_AddSpecial::<vldoor_t>(g, PU_LEVEL as ::core::ffi::c_int);
                { let mut __t: vldoor_t = *g.p_tick.door(door); saveg_read_vldoor_t(g, &mut __t); *g.p_tick.door_mut(door) = __t; }
                (g.p_tick.door(door).sector).get_mut(&mut g.p_setup).specialdata = door;
            }
            2 => {
                saveg_read_pad(g);
                let _running = saveg_read_special_hdr(g);
                floor = P_AddSpecial::<floormove_t>(g, PU_LEVEL as ::core::ffi::c_int);
                { let mut __t: floormove_t = *g.p_tick.floor(floor); saveg_read_floormove_t(g, &mut __t); *g.p_tick.floor_mut(floor) = __t; }
                (g.p_tick.floor(floor).sector).get_mut(&mut g.p_setup).specialdata = floor;
            }
            3 => {
                saveg_read_pad(g);
                let running = saveg_read_special_hdr(g);
                plat = P_AddSpecial::<plat_t>(g, PU_LEVEL as ::core::ffi::c_int);
                { let mut __t: plat_t = *g.p_tick.plat(plat); saveg_read_plat_t(g, &mut __t); *g.p_tick.plat_mut(plat) = __t; }
                (g.p_tick.plat(plat).sector).get_mut(&mut g.p_setup).specialdata = plat;
                if !running {
                    P_SetStasis(g, plat, true);
                }
                P_AddActivePlat(g, plat);
            }
            4 => {
                saveg_read_pad(g);
                let _running = saveg_read_special_hdr(g);
                flash = P_AddSpecial::<lightflash_t>(g, PU_LEVEL as ::core::ffi::c_int);
                { let mut __t: lightflash_t = *g.p_tick.flash(flash); saveg_read_lightflash_t(g, &mut __t); *g.p_tick.flash_mut(flash) = __t; }
            }
            5 => {
                saveg_read_pad(g);
                let _running = saveg_read_special_hdr(g);
                strobe = P_AddSpecial::<strobe_t>(g, PU_LEVEL as ::core::ffi::c_int);
                { let mut __t: strobe_t = *g.p_tick.strobe(strobe); saveg_read_strobe_t(g, &mut __t); *g.p_tick.strobe_mut(strobe) = __t; }
            }
            6 => {
                saveg_read_pad(g);
                let _running = saveg_read_special_hdr(g);
                glow = P_AddSpecial::<glow_t>(g, PU_LEVEL as ::core::ffi::c_int);
                { let mut __t: glow_t = *g.p_tick.glow(glow); saveg_read_glow_t(g, &mut __t); *g.p_tick.glow_mut(glow) = __t; }
            }
            _ => {
                I_Error(g, &::std::format!("P_UnarchiveSpecials:Unknown tclass {} in savegame", tclass as ::core::ffi::c_int));
            }
        }
    }
}

/// In-memory savegame stream: loads the whole file for reading, buffers writes until `close`.
pub struct SaveStream {
    data: Vec<u8>,
    pos: usize,
    out: Option<::std::fs::File>,
}
impl SaveStream {
    pub fn open_read(path: &::std::path::Path) -> Option<Self> {
        Some(Self { data: ::std::fs::read(path).ok()?, pos: 0, out: None })
    }
    pub fn open_write(path: &::std::path::Path) -> Option<Self> {
        Some(Self { data: Vec::new(), pos: 0, out: Some(::std::fs::File::create(path).ok()?) })
    }
    pub fn read8(&mut self) -> Option<u8> {
        let b = *self.data.get(self.pos)?;
        self.pos += 1;
        Some(b)
    }
    pub fn write8(&mut self, b: u8) -> bool {
        if self.out.is_none() { return false; }
        self.data.push(b);
        self.pos += 1;
        true
    }
    pub fn tell(&self) -> usize {
        self.pos
    }
    /// Flush buffered writes (no-op for read streams).
    pub fn close(mut self) {
        use ::std::io::Write;
        if let Some(f) = self.out.as_mut() {
            let _ = f.write_all(&self.data);
        }
    }
}

pub struct PSavegState {
    pub save_stream: Option<SaveStream>,
    pub savegamelength: ::core::ffi::c_int,
    pub savegame_error: boolean,
    pub specials_e: C2RustUnnamed_tc_endspecials,
}
impl PSavegState {
    pub const fn new() -> Self {
        Self {
            save_stream: None,
            savegamelength: 0,
            savegame_error: 0,
            specials_e: tc_ceiling,
        }
    }
}
