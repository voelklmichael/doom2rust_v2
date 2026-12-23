//! Savegame serialisation of the play simulation (C: p_saveg.c).
use crate::g_game::G_VanillaVersionCode;
use crate::game::GameState;
use crate::i_system::I_Error;
use crate::p_ceilng::P_AddActiveCeiling;
use crate::p_maputl::P_SetThingPosition;
use crate::p_mobj::P_RemoveMobj;
use crate::p_plats::P_AddActivePlat;
use crate::p_tick::{
    P_AddSpecial, P_AddThinker, P_InitThinkers, P_NewMobj, P_SetStasis, Sched, Thinker,
};
use crate::prelude::*;
use crate::sim::AsSim;
use crate::sim::Sim;
use crate::types::MobjRef;
use crate::types::SectorRef;
use crate::types::SpecialRef;
use crate::types::SubsectorRef;
use crate::types::*;
pub fn P_TempSaveGameFile(g: &mut Sim) -> String {
    ::alloc::format!("{}temp.dsg", g.d_main.savegamedir)
}
pub fn P_SaveGameFile(g: &mut Sim, slot: i32) -> String {
    ::alloc::format!("{}doomsav{}.dsg", g.d_main.savegamedir, slot)
}
fn saveg_read8(g: &mut GameState) -> byte {
    let mut result: byte = 0;
    match g.p_saveg.save_stream.as_mut().and_then(|s| s.read8()) {
        Some(b) => result = b,
        None => {
            if !g.p_saveg.savegame_error {
                host_eprintln!(
                    g,
                    "saveg_read8: Unexpected end of file while reading save game"
                );
                g.p_saveg.savegame_error = true;
            }
        }
    }
    result
}
fn saveg_write8(g: &mut GameState, value: byte) {
    if !g
        .p_saveg
        .save_stream
        .as_mut()
        .is_some_and(|s| s.write8(value))
        && !g.p_saveg.savegame_error
    {
        host_eprintln!(g, "saveg_write8: Error while writing save game");
        g.p_saveg.savegame_error = true;
    }
}
fn saveg_read16(g: &mut GameState) -> i16 {
    let mut result: i32;
    result = saveg_read8(g) as i32;
    result |= (saveg_read8(g) as i32) << 8;
    result as i16
}
fn saveg_write16(g: &mut GameState, value: i16) {
    saveg_write8(g, (value as i32 & 0xff_i32) as byte);
    saveg_write8(g, (value as i32 >> 8 & 0xff_i32) as byte);
}
/// A 16 bit field of the savegame, widened.
fn saveg_read16i(g: &mut GameState) -> i32 {
    i32::from(saveg_read16(g))
}
fn saveg_write16i(g: &mut GameState, value: i32) {
    saveg_write16(g, value as i16);
}
fn saveg_read32(g: &mut GameState) -> i32 {
    let mut result: i32;
    result = saveg_read8(g) as i32;
    result |= (saveg_read8(g) as i32) << 8;
    result |= (saveg_read8(g) as i32) << 16;
    result |= (saveg_read8(g) as i32) << 24;
    result
}
fn saveg_write32(g: &mut GameState, value: i32) {
    saveg_write8(g, (value & 0xff_i32) as byte);
    saveg_write8(g, (value >> 8 & 0xff_i32) as byte);
    saveg_write8(g, (value >> 16 & 0xff_i32) as byte);
    saveg_write8(g, (value >> 24 & 0xff_i32) as byte);
}
fn saveg_read_pad(g: &mut GameState) {
    let pos: u64 = g.p_saveg.save_stream.as_ref().map_or(0, |s| s.tell()) as u64;
    let padding: i32 = (4_u64.wrapping_sub(pos & 3_u64) & 3_u64) as i32;
    for _ in 0..padding {
        saveg_read8(g);
    }
}
fn saveg_write_pad(g: &mut GameState) {
    let pos: u64 = g.p_saveg.save_stream.as_ref().map_or(0, |s| s.tell()) as u64;
    let padding: i32 = (4_u64.wrapping_sub(pos & 3_u64) & 3_u64) as i32;
    for _ in 0..padding {
        saveg_write8(g, 0);
    }
}
/// Pointer-sized fields of the vanilla savegame format. They are ignored on load; on save they hold
/// the (stable) handle value of the referenced object instead of a memory address (0 = none).
fn saveg_readp(g: &mut GameState) -> i32 {
    saveg_read32(g)
}
fn saveg_writep(g: &mut GameState, p: i32) {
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
    saveg_writep(g, if running { think as i32 } else { 0 });
}
fn saveg_read_mobj_t(g: &mut GameState, str: &mut mobj_t) {
    saveg_read_special_hdr(g);
    str.x = Fixed(saveg_read32(g));
    str.y = Fixed(saveg_read32(g));
    str.z = Fixed(saveg_read32(g));
    saveg_readp(g);
    str.snext = MobjRef::NONE;
    saveg_readp(g);
    str.sprev = MobjRef::NONE;
    str.angle = Angle(saveg_read32(g) as u32);
    str.sprite = saveg_read32(g) as spritenum_t;
    str.frame = saveg_read32(g);
    saveg_readp(g);
    str.bnext = MobjRef::NONE;
    saveg_readp(g);
    str.bprev = MobjRef::NONE;
    saveg_readp(g);
    str.subsector = SubsectorRef::NONE;
    str.floorz = Fixed(saveg_read32(g));
    str.ceilingz = Fixed(saveg_read32(g));
    str.radius = Fixed(saveg_read32(g));
    str.height = Fixed(saveg_read32(g));
    str.momx = Fixed(saveg_read32(g));
    str.momy = Fixed(saveg_read32(g));
    str.momz = Fixed(saveg_read32(g));
    str.validcount = saveg_read32(g);
    str.type_0 = mobjtype_t::ALL[saveg_read32(g) as usize];
    saveg_readp(g);
    str.info = InfoRef::NONE;
    str.tics = saveg_read32(g);
    str.state = StateRef::from_index(saveg_read32(g) as statenum_t);
    str.flags = saveg_read32(g);
    str.health = saveg_read32(g);
    str.movedir = saveg_read32(g);
    str.movecount = saveg_read32(g);
    saveg_readp(g);
    str.target = MobjRef::NONE;
    str.reactiontime = saveg_read32(g);
    str.threshold = saveg_read32(g);
    let pl: i32 = saveg_read32(g);
    if pl > 0 {
        str.player = PlayerRef::from_index((pl - 1) as i64);
        str.player.get_mut(&mut g.world.roster).mo = MobjRef(str.thinker.id as u64 + 1);
    } else {
        str.player = PlayerRef::NONE;
    }
    str.lastlook = saveg_read32(g) as usize;
    saveg_read_mapthing_t(g, &mut str.spawnpoint);
    saveg_readp(g);
    str.tracer = MobjRef::NONE;
}
fn saveg_write_mobj_t(g: &mut GameState, str: &mobj_t) {
    saveg_write_special_hdr(g, 1, true);
    saveg_write32(g, str.x.0);
    saveg_write32(g, str.y.0);
    saveg_write32(g, str.z.0);
    saveg_writep(g, str.snext.0 as i32);
    saveg_writep(g, str.sprev.0 as i32);
    saveg_write32(g, str.angle.signed());
    saveg_write32(g, str.sprite as i32);
    saveg_write32(g, str.frame);
    saveg_writep(g, str.bnext.0 as i32);
    saveg_writep(g, str.bprev.0 as i32);
    saveg_writep(g, str.subsector.0 as i32);
    saveg_write32(g, str.floorz.0);
    saveg_write32(g, str.ceilingz.0);
    saveg_write32(g, str.radius.0);
    saveg_write32(g, str.height.0);
    saveg_write32(g, str.momx.0);
    saveg_write32(g, str.momy.0);
    saveg_write32(g, str.momz.0);
    saveg_write32(g, str.validcount);
    saveg_write32(g, str.type_0 as i32);
    saveg_writep(g, str.info.0 as i32);
    saveg_write32(g, str.tics);
    saveg_write32(g, str.state.index() as i32);
    saveg_write32(g, str.flags);
    saveg_write32(g, str.health);
    saveg_write32(g, str.movedir);
    saveg_write32(g, str.movecount);
    saveg_writep(g, str.target.0 as i32);
    saveg_write32(g, str.reactiontime);
    saveg_write32(g, str.threshold);
    if !str.player.is_none() {
        saveg_write32(g, str.player.index() as i32 + 1);
    } else {
        saveg_write32(g, 0);
    }
    saveg_write32(g, str.lastlook as i32);
    saveg_write_mapthing_t(g, &str.spawnpoint);
    saveg_writep(g, str.tracer.0 as i32);
}
fn saveg_read_ticcmd_t(g: &mut GameState, str: &mut ticcmd_t) {
    str.forwardmove = saveg_read8(g) as i8;
    str.sidemove = saveg_read8(g) as i8;
    str.angleturn = saveg_read16(g);
    str.consistancy = saveg_read16(g) as byte;
    str.chatchar = saveg_read8(g);
    str.buttons = saveg_read8(g);
}
fn saveg_write_ticcmd_t(g: &mut GameState, str: &ticcmd_t) {
    saveg_write8(g, str.forwardmove as byte);
    saveg_write8(g, str.sidemove as byte);
    saveg_write16(g, str.angleturn);
    saveg_write16(g, str.consistancy as i16);
    saveg_write8(g, str.chatchar);
    saveg_write8(g, str.buttons);
}
fn saveg_read_pspdef_t(g: &mut GameState, str: &mut pspdef_t) {
    let state: i32 = saveg_read32(g);
    if state > 0 {
        str.state = StateRef::from_index(state as statenum_t);
    } else {
        str.state = StateRef::NONE;
    }
    str.tics = saveg_read32(g);
    str.sx = Fixed(saveg_read32(g));
    str.sy = Fixed(saveg_read32(g));
}
fn saveg_write_pspdef_t(g: &mut GameState, str: &pspdef_t) {
    if !str.state.is_none() {
        saveg_write32(g, str.state.index() as i32);
    } else {
        saveg_write32(g, 0);
    }
    saveg_write32(g, str.tics);
    saveg_write32(g, str.sx.0);
    saveg_write32(g, str.sy.0);
}
fn saveg_read_player_t(g: &mut GameState, str: &mut player_t) {
    saveg_readp(g);
    str.mo = MobjRef::NONE;
    str.playerstate = playerstate_t::from_i32(saveg_read32(g));
    saveg_read_ticcmd_t(g, &mut str.cmd);
    str.viewz = Fixed(saveg_read32(g));
    str.viewheight = Fixed(saveg_read32(g));
    str.deltaviewheight = Fixed(saveg_read32(g));
    str.bob = Fixed(saveg_read32(g));
    str.health = saveg_read32(g);
    str.armorpoints = saveg_read32(g);
    str.armortype = saveg_read32(g);
    for i in 0..POWER_COUNT {
        str.powers[i] = saveg_read32(g);
    }
    for i in 0..CARD_COUNT {
        str.cards[i] = (saveg_read32(g)) != 0;
    }
    str.backpack = (saveg_read32(g)) != 0;
    for i in 0..MAXPLAYERS {
        str.frags[i] = saveg_read32(g);
    }
    str.readyweapon = weapontype_t::from_i32(saveg_read32(g));
    str.pendingweapon = weapontype_t::from_i32(saveg_read32(g));
    for i in 0..WEAPON_COUNT {
        str.weaponowned[i] = (saveg_read32(g)) != 0;
    }
    for i in 0..AMMO_COUNT {
        str.ammo[i] = saveg_read32(g);
    }
    for i in 0..AMMO_COUNT {
        str.maxammo[i] = saveg_read32(g);
    }
    str.attackdown = saveg_read32(g) != 0;
    str.usedown = saveg_read32(g) != 0;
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
    for i in 0..NUMPSPRITES {
        saveg_read_pspdef_t(g, &mut str.psprites[i]);
    }
    str.didsecret = (saveg_read32(g)) != 0;
}
fn saveg_write_player_t(g: &mut GameState, str: &player_t) {
    saveg_writep(g, str.mo.0 as i32);
    saveg_write32(g, str.playerstate as i32);
    saveg_write_ticcmd_t(g, &str.cmd);
    saveg_write32(g, str.viewz.0);
    saveg_write32(g, str.viewheight.0);
    saveg_write32(g, str.deltaviewheight.0);
    saveg_write32(g, str.bob.0);
    saveg_write32(g, str.health);
    saveg_write32(g, str.armorpoints);
    saveg_write32(g, str.armortype);
    for i in 0..POWER_COUNT {
        saveg_write32(g, str.powers[i]);
    }
    for i in 0..CARD_COUNT {
        saveg_write32(g, str.cards[i] as i32);
    }
    saveg_write32(g, str.backpack as i32);
    for i in 0..MAXPLAYERS {
        saveg_write32(g, str.frags[i]);
    }
    saveg_write32(g, str.readyweapon as i32);
    saveg_write32(g, str.pendingweapon as i32);
    for i in 0..WEAPON_COUNT {
        saveg_write32(g, str.weaponowned[i] as i32);
    }
    for i in 0..AMMO_COUNT {
        saveg_write32(g, str.ammo[i]);
    }
    for i in 0..AMMO_COUNT {
        saveg_write32(g, str.maxammo[i]);
    }
    saveg_write32(g, str.attackdown as i32);
    saveg_write32(g, str.usedown as i32);
    saveg_write32(g, str.cheats);
    saveg_write32(g, str.refire);
    saveg_write32(g, str.killcount);
    saveg_write32(g, str.itemcount);
    saveg_write32(g, str.secretcount);
    saveg_writep(g, 0);
    saveg_write32(g, str.damagecount);
    saveg_write32(g, str.bonuscount);
    saveg_writep(g, str.attacker.0 as i32);
    saveg_write32(g, str.extralight);
    saveg_write32(g, str.fixedcolormap);
    saveg_write32(g, str.colormap);
    for i in 0..NUMPSPRITES {
        saveg_write_pspdef_t(g, &str.psprites[i]);
    }
    saveg_write32(g, str.didsecret as i32);
}
fn saveg_read_ceiling_t(g: &mut GameState, str: &mut ceiling_t) {
    str.type_0 = ceiling_e::from_i32(saveg_read32(g));
    let sector: i32 = saveg_read32(g);
    str.sector = SectorRef(sector as i64);
    str.bottomheight = Fixed(saveg_read32(g));
    str.topheight = Fixed(saveg_read32(g));
    str.speed = Fixed(saveg_read32(g));
    str.crush = (saveg_read32(g)) != 0;
    str.direction = saveg_read32(g);
    str.tag = saveg_read32(g);
    str.olddirection = saveg_read32(g);
}
fn saveg_write_ceiling_t(g: &mut GameState, str: &ceiling_t) {
    saveg_write32(g, str.type_0 as i32);
    {
        let __a0 = str.sector.0 as i32;
        saveg_write32(g, __a0);
    };
    saveg_write32(g, str.bottomheight.0);
    saveg_write32(g, str.topheight.0);
    saveg_write32(g, str.speed.0);
    saveg_write32(g, str.crush as i32);
    saveg_write32(g, str.direction);
    saveg_write32(g, str.tag);
    saveg_write32(g, str.olddirection);
}
fn saveg_read_vldoor_t(g: &mut GameState, str: &mut vldoor_t) {
    str.type_0 = vldoor_e::from_i32(saveg_read32(g));
    let sector: i32 = saveg_read32(g);
    str.sector = SectorRef(sector as i64);
    str.topheight = Fixed(saveg_read32(g));
    str.speed = Fixed(saveg_read32(g));
    str.direction = saveg_read32(g);
    str.topwait = saveg_read32(g);
    str.topcountdown = saveg_read32(g);
}
fn saveg_write_vldoor_t(g: &mut GameState, str: &vldoor_t) {
    saveg_write32(g, str.type_0 as i32);
    {
        let __a0 = str.sector.0 as i32;
        saveg_write32(g, __a0);
    };
    saveg_write32(g, str.topheight.0);
    saveg_write32(g, str.speed.0);
    saveg_write32(g, str.direction);
    saveg_write32(g, str.topwait);
    saveg_write32(g, str.topcountdown);
}
fn saveg_read_floormove_t(g: &mut GameState, str: &mut floormove_t) {
    str.type_0 = floor_e::from_i32(saveg_read32(g));
    str.crush = (saveg_read32(g)) != 0;
    let sector: i32 = saveg_read32(g);
    str.sector = SectorRef(sector as i64);
    str.direction = saveg_read32(g);
    str.newspecial = saveg_read32(g);
    str.texture = saveg_read16i(g);
    str.floordestheight = Fixed(saveg_read32(g));
    str.speed = Fixed(saveg_read32(g));
}
fn saveg_write_floormove_t(g: &mut GameState, str: &floormove_t) {
    saveg_write32(g, str.type_0 as i32);
    saveg_write32(g, str.crush as i32);
    {
        let __a0 = str.sector.0 as i32;
        saveg_write32(g, __a0);
    };
    saveg_write32(g, str.direction);
    saveg_write32(g, str.newspecial);
    saveg_write16i(g, str.texture);
    saveg_write32(g, str.floordestheight.0);
    saveg_write32(g, str.speed.0);
}
fn saveg_read_plat_t(g: &mut GameState, str: &mut plat_t) {
    let sector: i32 = saveg_read32(g);
    str.sector = SectorRef(sector as i64);
    str.speed = Fixed(saveg_read32(g));
    str.low = Fixed(saveg_read32(g));
    str.high = Fixed(saveg_read32(g));
    str.wait = saveg_read32(g);
    str.count = saveg_read32(g);
    str.status = plat_e::from_i32(saveg_read32(g));
    str.oldstatus = plat_e::from_i32(saveg_read32(g));
    str.crush = (saveg_read32(g)) != 0;
    str.tag = saveg_read32(g);
    str.type_0 = plattype_e::from_i32(saveg_read32(g));
}
fn saveg_write_plat_t(g: &mut GameState, str: &plat_t) {
    {
        let __a0 = str.sector.0 as i32;
        saveg_write32(g, __a0);
    };
    saveg_write32(g, str.speed.0);
    saveg_write32(g, str.low.0);
    saveg_write32(g, str.high.0);
    saveg_write32(g, str.wait);
    saveg_write32(g, str.count);
    saveg_write32(g, str.status as i32);
    saveg_write32(g, str.oldstatus as i32);
    saveg_write32(g, str.crush as i32);
    saveg_write32(g, str.tag);
    saveg_write32(g, str.type_0 as i32);
}
fn saveg_read_lightflash_t(g: &mut GameState, str: &mut lightflash_t) {
    let sector: i32 = saveg_read32(g);
    str.sector = SectorRef(sector as i64);
    str.count = saveg_read32(g);
    str.maxlight = saveg_read32(g);
    str.minlight = saveg_read32(g);
    str.maxtime = saveg_read32(g);
    str.mintime = saveg_read32(g);
}
fn saveg_write_lightflash_t(g: &mut GameState, str: &lightflash_t) {
    {
        let __a0 = str.sector.0 as i32;
        saveg_write32(g, __a0);
    };
    saveg_write32(g, str.count);
    saveg_write32(g, str.maxlight);
    saveg_write32(g, str.minlight);
    saveg_write32(g, str.maxtime);
    saveg_write32(g, str.mintime);
}
fn saveg_read_strobe_t(g: &mut GameState, str: &mut strobe_t) {
    let sector: i32 = saveg_read32(g);
    str.sector = SectorRef(sector as i64);
    str.count = saveg_read32(g);
    str.minlight = saveg_read32(g);
    str.maxlight = saveg_read32(g);
    str.darktime = saveg_read32(g);
    str.brighttime = saveg_read32(g);
}
fn saveg_write_strobe_t(g: &mut GameState, str: &strobe_t) {
    {
        let __a0 = str.sector.0 as i32;
        saveg_write32(g, __a0);
    };
    saveg_write32(g, str.count);
    saveg_write32(g, str.minlight);
    saveg_write32(g, str.maxlight);
    saveg_write32(g, str.darktime);
    saveg_write32(g, str.brighttime);
}
fn saveg_read_glow_t(g: &mut GameState, str: &mut glow_t) {
    let sector: i32 = saveg_read32(g);
    str.sector = SectorRef(sector as i64);
    str.minlight = saveg_read32(g);
    str.maxlight = saveg_read32(g);
    str.direction = saveg_read32(g);
}
fn saveg_write_glow_t(g: &mut GameState, str: &glow_t) {
    {
        let __a0 = str.sector.0 as i32;
        saveg_write32(g, __a0);
    };
    saveg_write32(g, str.minlight);
    saveg_write32(g, str.maxlight);
    saveg_write32(g, str.direction);
}
/// "version NNN" zero padded to VERSIONSIZE bytes, as written to / compared with the savegame header.
fn version_check_bytes(version: i32) -> [u8; 16] {
    let mut out = [0u8; 16];
    let s = ::alloc::format!("version {}", version);
    let n = s.len().min(15);
    out[..n].copy_from_slice(&s.as_bytes()[..n]);
    out
}
pub fn P_WriteSaveGameHeader(g: &mut GameState, description: &str) {
    let mut i: i32;
    i = 0;
    for b in description.bytes().take_while(|&b| b != 0) {
        saveg_write8(g, b);
        i += 1;
    }
    while i < SAVESTRINGSIZE {
        saveg_write8(g, 0);
        i += 1;
    }
    let name = version_check_bytes(G_VanillaVersionCode(g));
    for i in 0..VERSIONSIZE {
        saveg_write8(g, name[i]);
    }
    {
        let __a0 = g.rules.gameskill as byte;
        saveg_write8(g, __a0);
    };
    {
        let __a0 = g.rules.gameepisode as byte;
        saveg_write8(g, __a0);
    };
    {
        let __a0 = g.rules.gamemap as byte;
        saveg_write8(g, __a0);
    };
    for i in 0..MAXPLAYERS {
        {
            let __a0 = g.world.roster.playeringame[i] as byte;
            saveg_write8(g, __a0);
        };
    }
    {
        let __a0 = (g.world.thinkers.leveltime >> 16 & 0xff_i32) as byte;
        saveg_write8(g, __a0);
    };
    {
        let __a0 = (g.world.thinkers.leveltime >> 8 & 0xff_i32) as byte;
        saveg_write8(g, __a0);
    };
    {
        let __a0 = (g.world.thinkers.leveltime & 0xff_i32) as byte;
        saveg_write8(g, __a0);
    };
}
pub fn P_ReadSaveGameHeader(g: &mut GameState) -> bool {
    let mut read_vcheck: [u8; 16] = [0; 16];
    for _ in 0..SAVESTRINGSIZE {
        saveg_read8(g);
    }
    for i in 0..VERSIONSIZE {
        read_vcheck[i] = saveg_read8(g);
    }
    let vcheck = version_check_bytes(G_VanillaVersionCode(g));
    if read_vcheck != vcheck {
        return false;
    }
    g.rules.gameskill = skill_t::from_i32(saveg_read8(g) as i32);
    g.rules.gameepisode = saveg_read8(g) as i32;
    g.rules.gamemap = saveg_read8(g) as i32;
    for i in 0..MAXPLAYERS {
        g.world.roster.playeringame[i] = (saveg_read8(g)) != 0;
    }
    let a: byte = saveg_read8(g);
    let b: byte = saveg_read8(g);
    let c: byte = saveg_read8(g);
    g.world.thinkers.leveltime = ((a as i32) << 16) + ((b as i32) << 8) + c as i32;
    true
}
pub fn P_ReadSaveGameEOF(g: &mut GameState) -> bool {
    let value: i32 = saveg_read8(g) as i32;
    value == SAVEGAME_EOF
}
pub fn P_WriteSaveGameEOF(g: &mut GameState) {
    saveg_write8(g, SAVEGAME_EOF as byte);
}
pub fn P_ArchivePlayers(g: &mut GameState) {
    for i in 0..MAXPLAYERS {
        if !(!g.world.roster.playeringame[i]) {
            saveg_write_pad(g);
            {
                let __t = g.world.roster.players[i];
                saveg_write_player_t(g, &__t);
            }
        }
    }
}
pub fn P_UnArchivePlayers(g: &mut GameState) {
    for i in 0..MAXPLAYERS {
        if !(!g.world.roster.playeringame[i]) {
            saveg_read_pad(g);
            {
                let mut __t = g.world.roster.players[i];
                saveg_read_player_t(g, &mut __t);
                g.world.roster.players[i] = __t;
            }
            g.world.roster.players[i].mo = MobjRef::NONE;
            g.world.roster.players[i].message = None;
            g.world.roster.players[i].attacker = MobjRef::NONE;
        }
    }
}
pub fn P_ArchiveWorld(g: &mut GameState) {
    for i in 0..g.world.level.numsectors as usize {
        let sec = g.world.level.sectors[i];
        saveg_write16(g, (sec.floorheight >> FRACBITS) as i16);
        saveg_write16(g, (sec.ceilingheight >> FRACBITS) as i16);
        saveg_write16i(g, sec.floorpic);
        saveg_write16i(g, sec.ceilingpic);
        saveg_write16i(g, sec.lightlevel);
        saveg_write16i(g, sec.special);
        saveg_write16i(g, sec.tag);
    }
    for i in 0..g.world.level.numlines as usize {
        let li = g.world.level.lines[i];
        saveg_write16i(g, li.flags);
        saveg_write16i(g, li.special);
        saveg_write16i(g, li.tag);
        for j in 0..2 {
            if let Some(side) = li.sidenum[j] {
                let si = g.world.level.sides[side];
                saveg_write16(g, (si.textureoffset >> FRACBITS) as i16);
                saveg_write16(g, (si.rowoffset >> FRACBITS) as i16);
                saveg_write16(g, si.toptexture);
                saveg_write16(g, si.bottomtexture);
                saveg_write16(g, si.midtexture);
            }
        }
    }
}
pub fn P_UnArchiveWorld(g: &mut GameState) {
    for i in 0..g.world.level.numsectors as usize {
        let floorheight = (saveg_read16(g) as i32) << FRACBITS;
        let ceilingheight = (saveg_read16(g) as i32) << FRACBITS;
        let floorpic = saveg_read16i(g);
        let ceilingpic = saveg_read16i(g);
        let lightlevel = saveg_read16i(g);
        let special = saveg_read16i(g);
        let tag = saveg_read16i(g);
        let sec = &mut g.world.level.sectors[i];
        sec.floorheight = Fixed(floorheight);
        sec.ceilingheight = Fixed(ceilingheight);
        sec.floorpic = floorpic;
        sec.ceilingpic = ceilingpic;
        sec.lightlevel = lightlevel;
        sec.special = special;
        sec.tag = tag;
        sec.specialdata = SpecialRef::NONE;
        sec.soundtarget = MobjRef::NONE;
    }
    for i in 0..g.world.level.numlines as usize {
        let flags = saveg_read16i(g);
        let special = saveg_read16i(g);
        let tag = saveg_read16i(g);
        let li = &mut g.world.level.lines[i];
        li.flags = flags;
        li.special = special;
        li.tag = tag;
        let sidenum = li.sidenum;
        for j in 0..2 {
            if let Some(side) = sidenum[j] {
                let textureoffset = (saveg_read16(g) as i32) << FRACBITS;
                let rowoffset = (saveg_read16(g) as i32) << FRACBITS;
                let tex_top = saveg_read16(g);
                let tex_bottom = saveg_read16(g);
                let tex_mid = saveg_read16(g);
                let si = &mut g.world.level.sides[side];
                si.textureoffset = Fixed(textureoffset);
                si.rowoffset = Fixed(rowoffset);
                si.toptexture = tex_top;
                si.bottomtexture = tex_bottom;
                si.midtexture = tex_mid;
            }
        }
    }
}
pub fn P_ArchiveThinkers(g: &mut GameState) {
    let mut th: MobjRef;
    let mut ti_th: usize = 0;
    while ti_th < g.world.thinkers.thinkers.len() {
        th = g.world.thinkers.thinker_mobj(ti_th);
        ti_th += 1;
        if th.is_none() {
            continue;
        }
        {
            saveg_write8(g, tc_mobj as byte);
            saveg_write_pad(g);
            {
                let __t = *g.world.thinkers.mobj(th);
                saveg_write_mobj_t(g, &__t);
            }
        }
    }
    saveg_write8(g, tc_end as byte);
}
pub fn P_UnArchiveThinkers(g: &mut GameState) {
    let mut tclass: byte;
    let mut mobj: MobjRef;
    for ti in 0..g.world.thinkers.thinkers.len() {
        if let Thinker::Mobj(id) = &g.world.thinkers.thinkers[ti].kind {
            let th = g.world.thinkers.mobjs[id.0 as usize].mobj.thinker;
            if th.removed == 0 {
                P_RemoveMobj(&mut g.sim(), MobjRef(th.id as u64 + 1));
            }
        }
    }
    P_InitThinkers(&mut g.sim());
    loop {
        tclass = saveg_read8(g);
        match tclass as i32 {
            0 => return,
            1 => {
                saveg_read_pad(g);
                mobj = P_NewMobj(&mut g.sim());
                {
                    let mut __t = *g.world.thinkers.mobj(mobj);
                    saveg_read_mobj_t(g, &mut __t);
                    *g.world.thinkers.mobj_mut(mobj) = __t;
                }
                g.world.thinkers.mobj_mut(mobj).target = MobjRef::NONE;
                g.world.thinkers.mobj_mut(mobj).tracer = MobjRef::NONE;
                P_SetThingPosition(&mut g.sim(), mobj);
                g.world.thinkers.mobj_mut(mobj).info =
                    InfoRef::from_index(g.world.thinkers.mobj(mobj).type_0 as i64);
                let sec = g
                    .world
                    .thinkers
                    .mobj(mobj)
                    .subsector
                    .get(&g.world.level)
                    .sector;
                g.world.thinkers.mobj_mut(mobj).floorz = sec.get(&g.world.level).floorheight;
                g.world.thinkers.mobj_mut(mobj).ceilingz = sec.get(&g.world.level).ceilingheight;
                P_AddThinker(&mut g.sim(), mobj);
            }
            _ => {
                I_Error(
                    g,
                    &::alloc::format!("Unknown tclass {} in savegame", tclass as i32),
                );
            }
        }
    }
}
pub fn P_ArchiveSpecials(g: &mut GameState) {
    let mut ti: usize = 0;
    while ti < g.world.thinkers.thinkers.len() {
        let slot = &mut g.world.thinkers.thinkers[ti];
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
                saveg_write8(g, tc_ceiling as byte);
                saveg_write_pad(g);
                saveg_write_special_hdr(g, 2, running);
                saveg_write_ceiling_t(g, &__t);
            }
            Thinker::Door(d) if running => {
                let __t: vldoor_t = **d;
                saveg_write8(g, tc_door as byte);
                saveg_write_pad(g);
                saveg_write_special_hdr(g, 3, true);
                saveg_write_vldoor_t(g, &__t);
            }
            Thinker::Floor(f) if running => {
                let __t: floormove_t = **f;
                saveg_write8(g, tc_floor as byte);
                saveg_write_pad(g);
                saveg_write_special_hdr(g, 4, true);
                saveg_write_floormove_t(g, &__t);
            }
            Thinker::Plat(pl) if running => {
                let __t: plat_t = **pl;
                saveg_write8(g, tc_plat as byte);
                saveg_write_pad(g);
                saveg_write_special_hdr(g, 5, true);
                saveg_write_plat_t(g, &__t);
            }
            Thinker::LightFlash(l) if running => {
                let __t: lightflash_t = **l;
                saveg_write8(g, tc_flash as byte);
                saveg_write_pad(g);
                saveg_write_special_hdr(g, 6, true);
                saveg_write_lightflash_t(g, &__t);
            }
            Thinker::Strobe(l) if running => {
                let __t: strobe_t = **l;
                saveg_write8(g, tc_strobe as byte);
                saveg_write_pad(g);
                saveg_write_special_hdr(g, 7, true);
                saveg_write_strobe_t(g, &__t);
            }
            Thinker::Glow(l) if running => {
                let __t: glow_t = **l;
                saveg_write8(g, tc_glow as byte);
                saveg_write_pad(g);
                saveg_write_special_hdr(g, 8, true);
                saveg_write_glow_t(g, &__t);
            }
            // Mobjs are archived separately; fire flickers are not archived (vanilla).
            _ => {}
        }
    }
    saveg_write8(g, tc_endspecials as byte);
}
pub fn P_UnArchiveSpecials(g: &mut GameState) {
    let mut tclass: byte;
    let mut ceiling: SpecialRef;
    let mut door: SpecialRef;
    let mut floor: SpecialRef;
    let mut plat: SpecialRef;
    let mut flash: SpecialRef;
    let mut strobe: SpecialRef;
    let mut glow: SpecialRef;
    loop {
        tclass = saveg_read8(g);
        match tclass as i32 {
            7 => return,
            0 => {
                saveg_read_pad(g);
                let running = saveg_read_special_hdr(g);
                ceiling = P_AddSpecial::<ceiling_t>(&mut g.sim());
                {
                    let mut __t: ceiling_t = *g.world.thinkers.ceiling(ceiling);
                    saveg_read_ceiling_t(g, &mut __t);
                    *g.world.thinkers.ceiling_mut(ceiling) = __t;
                }
                (g.world.thinkers.ceiling(ceiling).sector)
                    .get_mut(&mut g.world.level)
                    .specialdata = ceiling;
                if !running {
                    P_SetStasis(&mut g.sim(), ceiling, true);
                }
                P_AddActiveCeiling(&mut g.sim(), ceiling);
            }
            1 => {
                saveg_read_pad(g);
                let _running = saveg_read_special_hdr(g);
                door = P_AddSpecial::<vldoor_t>(&mut g.sim());
                {
                    let mut __t: vldoor_t = *g.world.thinkers.door(door);
                    saveg_read_vldoor_t(g, &mut __t);
                    *g.world.thinkers.door_mut(door) = __t;
                }
                (g.world.thinkers.door(door).sector)
                    .get_mut(&mut g.world.level)
                    .specialdata = door;
            }
            2 => {
                saveg_read_pad(g);
                let _running = saveg_read_special_hdr(g);
                floor = P_AddSpecial::<floormove_t>(&mut g.sim());
                {
                    let mut __t: floormove_t = *g.world.thinkers.floor(floor);
                    saveg_read_floormove_t(g, &mut __t);
                    *g.world.thinkers.floor_mut(floor) = __t;
                }
                (g.world.thinkers.floor(floor).sector)
                    .get_mut(&mut g.world.level)
                    .specialdata = floor;
            }
            3 => {
                saveg_read_pad(g);
                let running = saveg_read_special_hdr(g);
                plat = P_AddSpecial::<plat_t>(&mut g.sim());
                {
                    let mut __t: plat_t = *g.world.thinkers.plat(plat);
                    saveg_read_plat_t(g, &mut __t);
                    *g.world.thinkers.plat_mut(plat) = __t;
                }
                (g.world.thinkers.plat(plat).sector)
                    .get_mut(&mut g.world.level)
                    .specialdata = plat;
                if !running {
                    P_SetStasis(&mut g.sim(), plat, true);
                }
                P_AddActivePlat(&mut g.sim(), plat);
            }
            4 => {
                saveg_read_pad(g);
                let _running = saveg_read_special_hdr(g);
                flash = P_AddSpecial::<lightflash_t>(&mut g.sim());
                {
                    let mut __t: lightflash_t = *g.world.thinkers.flash(flash);
                    saveg_read_lightflash_t(g, &mut __t);
                    *g.world.thinkers.flash_mut(flash) = __t;
                }
            }
            5 => {
                saveg_read_pad(g);
                let _running = saveg_read_special_hdr(g);
                strobe = P_AddSpecial::<strobe_t>(&mut g.sim());
                {
                    let mut __t: strobe_t = *g.world.thinkers.strobe(strobe);
                    saveg_read_strobe_t(g, &mut __t);
                    *g.world.thinkers.strobe_mut(strobe) = __t;
                }
            }
            6 => {
                saveg_read_pad(g);
                let _running = saveg_read_special_hdr(g);
                glow = P_AddSpecial::<glow_t>(&mut g.sim());
                {
                    let mut __t: glow_t = *g.world.thinkers.glow(glow);
                    saveg_read_glow_t(g, &mut __t);
                    *g.world.thinkers.glow_mut(glow) = __t;
                }
            }
            _ => {
                I_Error(
                    g,
                    &::alloc::format!(
                        "P_UnarchiveSpecials:Unknown tclass {} in savegame",
                        tclass as i32
                    ),
                );
            }
        }
    }
}

/// In-memory savegame stream: loads the whole file for reading, buffers writes until `close`.
pub struct SaveStream {
    data: Vec<u8>,
    pos: usize,
    out: Option<String>,
}
impl SaveStream {
    pub fn open_read(g: &mut GameState, path: &str) -> Option<Self> {
        Some(Self {
            data: g.host.read_file(path)?,
            pos: 0,
            out: None,
        })
    }
    pub fn open_write(g: &mut GameState, path: &str) -> Option<Self> {
        // like fopen("wb"): creates/truncates the file now
        if !g.host.write_file(path, &[]) {
            return None;
        }
        Some(Self {
            data: Vec::new(),
            pos: 0,
            out: Some(path.to_string()),
        })
    }
    pub fn read8(&mut self) -> Option<u8> {
        let b = *self.data.get(self.pos)?;
        self.pos += 1;
        Some(b)
    }
    pub fn write8(&mut self, b: u8) -> bool {
        if self.out.is_none() {
            return false;
        }
        self.data.push(b);
        self.pos += 1;
        true
    }
    pub fn tell(&self) -> usize {
        self.pos
    }
    /// Flush buffered writes (no-op for read streams).
    pub fn close(self, g: &mut GameState) {
        if let Some(path) = &self.out {
            g.host.write_file(path, &self.data);
        }
    }
}

pub struct PSavegState {
    pub save_stream: Option<SaveStream>,
    pub savegame_error: bool,
}
impl PSavegState {
    pub const fn new() -> Self {
        Self {
            save_stream: None,
            savegame_error: false,
        }
    }
}
