//! Player movement, view bobbing and per-tic player thinking (C: p_user.c).
use crate::p_map::use_lines;
use crate::p_mobj::set_mobj_state;
use crate::p_pspr::move_psprites;
use crate::p_spec::player_in_special_sector;
use crate::r_main::point_to_angle2;
use crate::sim::Sim;
use crate::types::*;
pub fn p_thrust(g: &mut Sim, player: PlayerRef, angle: Angle, move_0: Fixed) {
    g.world.thinkers[g.world.roster[player].mo].momx += move_0 * angle.cos();
    g.world.thinkers[g.world.roster[player].mo].momy += move_0 * angle.sin();
}
pub fn calc_height(g: &mut Sim, player: PlayerRef) {
    g.world.roster[player].bob = (g.world.thinkers[g.world.roster[player].mo].momx
        * g.world.thinkers[g.world.roster[player].mo].momx)
        + (g.world.thinkers[g.world.roster[player].mo].momy
            * g.world.thinkers[g.world.roster[player].mo].momy);
    g.world.roster[player].bob >>= 2;
    if g.world.roster[player].bob > Fixed(MAXBOB) {
        g.world.roster[player].bob = Fixed(MAXBOB);
    }
    if g.world.roster[player]
        .cheats
        .intersects(CheatFlags::NOMOMENTUM)
        || !g.world.user.onground
    {
        g.world.roster[player].viewz = g.world.thinkers[g.world.roster[player].mo].z + VIEWHEIGHT;
        if g.world.roster[player].viewz
            > g.world.thinkers[g.world.roster[player].mo].ceilingz - 4 * FRACUNIT
        {
            g.world.roster[player].viewz =
                g.world.thinkers[g.world.roster[player].mo].ceilingz - 4 * FRACUNIT;
        }
        g.world.roster[player].viewz =
            g.world.thinkers[g.world.roster[player].mo].z + g.world.roster[player].viewheight;
        return;
    }
    let angle: i32 = (FINEANGLES / 20 * g.world.thinkers.leveltime) & FINEMASK;
    let bob: Fixed =
        (g.world.roster[player].bob / Fixed(2).0) * crate::tables::FINESINE[angle as usize];
    if g.world.roster[player].playerstate == PlayerState::Live {
        let delta = g.world.roster[player].deltaviewheight;
        g.world.roster[player].viewheight += delta;
        if g.world.roster[player].viewheight > VIEWHEIGHT {
            g.world.roster[player].viewheight = VIEWHEIGHT;
            g.world.roster[player].deltaviewheight = Fixed(0);
        }
        if g.world.roster[player].viewheight < Fixed((VIEWHEIGHT / 2).0) {
            g.world.roster[player].viewheight = Fixed((VIEWHEIGHT / 2).0);
            if g.world.roster[player].deltaviewheight <= Fixed(0) {
                g.world.roster[player].deltaviewheight = Fixed(1);
            }
        }
        if g.world.roster[player].deltaviewheight != Fixed(0) {
            g.world.roster[player].deltaviewheight += FRACUNIT / 4;
            if g.world.roster[player].deltaviewheight == Fixed(0) {
                g.world.roster[player].deltaviewheight = Fixed(1);
            }
        }
    }
    g.world.roster[player].viewz =
        g.world.thinkers[g.world.roster[player].mo].z + g.world.roster[player].viewheight + bob;
    if g.world.roster[player].viewz
        > g.world.thinkers[g.world.roster[player].mo].ceilingz - 4 * FRACUNIT
    {
        g.world.roster[player].viewz =
            g.world.thinkers[g.world.roster[player].mo].ceilingz - 4 * FRACUNIT;
    }
}
pub fn move_player(g: &mut Sim, player: PlayerRef) {
    g.world.thinkers[g.world.roster[player].mo].angle = g.world.thinkers[g.world.roster[player].mo]
        .angle
        .wrapping_add(Angle(
            ((g.world.roster[player].cmd.angleturn as i32) << 16) as u32,
        ));
    g.world.user.onground = g.world.thinkers[g.world.roster[player].mo].z
        <= g.world.thinkers[g.world.roster[player].mo].floorz;
    if g.world.roster[player].cmd.forwardmove as i32 != 0 && g.world.user.onground {
        p_thrust(
            g,
            player,
            g.world.thinkers[g.world.roster[player].mo].angle,
            Fixed((g.world.roster[player].cmd.forwardmove) as i32) * 2048,
        );
    }
    if g.world.roster[player].cmd.sidemove as i32 != 0 && g.world.user.onground {
        p_thrust(
            g,
            player,
            g.world.thinkers[g.world.roster[player].mo]
                .angle
                .wrapping_sub(ANG90),
            Fixed((g.world.roster[player].cmd.sidemove) as i32) * 2048,
        );
    }
    if (g.world.roster[player].cmd.forwardmove as i32 != 0
        || g.world.roster[player].cmd.sidemove as i32 != 0)
        && g.world.thinkers[g.world.roster[player].mo].state == StateRef::from_index(S_PLAY)
    {
        set_mobj_state(g, g.world.roster[player].mo, S_PLAY_RUN1);
    }
}
pub fn death_think(g: &mut Sim, player: PlayerRef) {
    move_psprites(g, player);
    if g.world.roster[player].viewheight > 6 * FRACUNIT {
        g.world.roster[player].viewheight -= FRACUNIT;
    }
    if g.world.roster[player].viewheight < 6 * FRACUNIT {
        g.world.roster[player].viewheight = 6 * FRACUNIT;
    }
    g.world.roster[player].deltaviewheight = Fixed(0);
    g.world.user.onground = g.world.thinkers[g.world.roster[player].mo].z
        <= g.world.thinkers[g.world.roster[player].mo].floorz;
    calc_height(g, player);
    if !!g.world.thinkers.alive(g.world.roster[player].attacker)
        && g.world.roster[player].attacker.ptr(&g.world.thinkers)
            != g.world.roster[player].mo.ptr(&g.world.thinkers)
    {
        let angle: Angle = point_to_angle2(
            g.world.thinkers[g.world.roster[player].mo].x,
            g.world.thinkers[g.world.roster[player].mo].y,
            g.world.thinkers[g.world.roster[player].attacker].x,
            g.world.thinkers[g.world.roster[player].attacker].y,
        );
        let delta: Angle = angle.wrapping_sub(g.world.thinkers[g.world.roster[player].mo].angle);
        if delta < ANG5 || delta > -ANG5 {
            g.world.thinkers[g.world.roster[player].mo].angle = angle;
            if g.world.roster[player].damagecount != 0 {
                g.world.roster[player].damagecount -= 1;
            }
        } else if delta < ANG180 {
            g.world.thinkers[g.world.roster[player].mo].angle = g.world.thinkers
                [g.world.roster[player].mo]
                .angle
                .wrapping_add(ANG5);
        } else {
            g.world.thinkers[g.world.roster[player].mo].angle = g.world.thinkers
                [g.world.roster[player].mo]
                .angle
                .wrapping_sub(ANG5);
        }
    } else if g.world.roster[player].damagecount != 0 {
        g.world.roster[player].damagecount -= 1;
    }
    if g.world.roster[player].cmd.buttons & BT_USE != 0 {
        g.world.roster[player].playerstate = PlayerState::Reborn;
    }
}
pub fn player_think(g: &mut Sim, player: PlayerRef) {
    if g.world.roster[player].cheats.intersects(CheatFlags::NOCLIP) {
        g.world.thinkers[g.world.roster[player].mo].flags |= MobjFlags::NOCLIP;
    } else {
        g.world.thinkers[g.world.roster[player].mo]
            .flags
            .remove(MobjFlags::NOCLIP);
    }
    if g.world.thinkers[g.world.roster[player].mo]
        .flags
        .intersects(MobjFlags::JUSTATTACKED)
    {
        g.world.roster[player].cmd.angleturn = 0_i16;
        g.world.roster[player].cmd.forwardmove = (0xc800_i32 / 512) as i8;
        g.world.roster[player].cmd.sidemove = 0_i8;
        g.world.thinkers[g.world.roster[player].mo]
            .flags
            .remove(MobjFlags::JUSTATTACKED);
    }
    if g.world.roster[player].playerstate == PlayerState::Dead {
        death_think(g, player);
        return;
    }
    if g.world.thinkers[g.world.roster[player].mo].reactiontime != 0 {
        g.world.thinkers[g.world.roster[player].mo].reactiontime -= 1;
    } else {
        move_player(g, player);
    }
    calc_height(g, player);
    if g.world.level[g.world.level[g.world.thinkers[g.world.roster[player].mo].subsector].sector]
        .special
        != SectorSpecial::NONE
    {
        player_in_special_sector(g, player);
    }
    if g.world.roster[player].cmd.buttons & BT_SPECIAL != 0 {
        g.world.roster[player].cmd.buttons = 0;
    }
    if g.world.roster[player].cmd.buttons & BT_CHANGE != 0 {
        let mut newweapon: WeaponType = weapon_for_number(
            (g.world.roster[player].cmd.buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT,
        );
        if newweapon == WeaponType::Fist
            && g.world.roster[player].weaponowned[WeaponType::Chainsaw]
            && !(g.world.roster[player].readyweapon == WeaponType::Chainsaw
                && g.world.roster[player].powers[PowerType::Strength] != 0)
        {
            newweapon = WeaponType::Chainsaw;
        }
        if g.doomstat.gamemode == GameMode::Commercial
            && newweapon == WeaponType::Shotgun
            && g.world.roster[player].weaponowned[WeaponType::Supershotgun]
            && g.world.roster[player].readyweapon != WeaponType::Supershotgun
        {
            newweapon = WeaponType::Supershotgun;
        }
        if g.world.roster[player].weaponowned[newweapon as usize]
            && newweapon != g.world.roster[player].readyweapon
            && (newweapon != WeaponType::Plasma && newweapon != WeaponType::Bfg
                || g.doomstat.gamemode != GameMode::Shareware)
        {
            g.world.roster[player].pendingweapon = newweapon;
        }
    }
    if g.world.roster[player].cmd.buttons & BT_USE != 0 {
        if !g.world.roster[player].usedown {
            use_lines(g, player);
            g.world.roster[player].usedown = true;
        }
    } else {
        g.world.roster[player].usedown = false;
    }
    move_psprites(g, player);
    if g.world.roster[player].powers[PowerType::Strength] != 0 {
        g.world.roster[player].powers[PowerType::Strength] += 1;
    }
    if g.world.roster[player].powers[PowerType::Invulnerability] != 0 {
        g.world.roster[player].powers[PowerType::Invulnerability] -= 1;
    }
    if g.world.roster[player].powers[PowerType::Invisibility] != 0 {
        g.world.roster[player].powers[PowerType::Invisibility] -= 1;
        if g.world.roster[player].powers[PowerType::Invisibility] == 0 {
            g.world.thinkers[g.world.roster[player].mo]
                .flags
                .remove(MobjFlags::SHADOW);
        }
    }
    if g.world.roster[player].powers[PowerType::Infrared] != 0 {
        g.world.roster[player].powers[PowerType::Infrared] -= 1;
    }
    if g.world.roster[player].powers[PowerType::Ironfeet] != 0 {
        g.world.roster[player].powers[PowerType::Ironfeet] -= 1;
    }
    if g.world.roster[player].damagecount != 0 {
        g.world.roster[player].damagecount -= 1;
    }
    if g.world.roster[player].bonuscount != 0 {
        g.world.roster[player].bonuscount -= 1;
    }
    if g.world.roster[player].powers[PowerType::Invulnerability] != 0 {
        if g.world.roster[player].powers[PowerType::Invulnerability] > 4 * 32
            || g.world.roster[player].powers[PowerType::Invulnerability] & 8 != 0
        {
            g.world.roster[player].fixedcolormap = INVERSECOLORMAP;
        } else {
            g.world.roster[player].fixedcolormap = 0;
        }
    } else if g.world.roster[player].powers[PowerType::Infrared] != 0 {
        if g.world.roster[player].powers[PowerType::Infrared] > 4 * 32
            || g.world.roster[player].powers[PowerType::Infrared] & 8 != 0
        {
            g.world.roster[player].fixedcolormap = 1;
        } else {
            g.world.roster[player].fixedcolormap = 0;
        }
    } else {
        g.world.roster[player].fixedcolormap = 0;
    };
}

pub struct UserMovement {
    pub onground: bool,
}
impl UserMovement {
    pub const fn new() -> Self {
        Self { onground: false }
    }
}

/// The weapon of a 3 bit weapon number in the buttons.
fn weapon_for_number(number: u8) -> WeaponType {
    match number {
        0 => WeaponType::Fist,
        1 => WeaponType::Pistol,
        2 => WeaponType::Shotgun,
        3 => WeaponType::Chaingun,
        4 => WeaponType::Missile,
        5 => WeaponType::Plasma,
        6 => WeaponType::Bfg,
        _ => WeaponType::Chainsaw,
    }
}

pub const BT_WEAPONMASK: u8 = 56;
pub const INVERSECOLORMAP: i32 = 32;
pub const MAXBOB: i32 = 0x100000_i32;
pub const ANG5: Angle = Angle(ANG90.0 / 18);
