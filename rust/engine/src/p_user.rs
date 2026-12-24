//! Player movement, view bobbing and per-tic player thinking (C: p_user.c).
use crate::p_map::use_lines;
use crate::p_mobj::set_mobj_state;
use crate::p_pspr::move_psprites;
use crate::p_spec::player_in_special_sector;
use crate::r_main::point_to_angle2;
use crate::sim::Sim;
use crate::types::*;
pub fn p_thrust(g: &mut Sim, player: PlayerRef, angle: Angle, move_0: Fixed) {
    g.world
        .thinkers
        .mobj_mut(player.get(&g.world.roster).mo)
        .momx += move_0 * angle.cos();
    g.world
        .thinkers
        .mobj_mut(player.get(&g.world.roster).mo)
        .momy += move_0 * angle.sin();
}
pub fn calc_height(g: &mut Sim, player: PlayerRef) {
    player.get_mut(&mut g.world.roster).bob =
        (g.world.thinkers.mobj(player.get(&g.world.roster).mo).momx
            * g.world.thinkers.mobj(player.get(&g.world.roster).mo).momx)
            + (g.world.thinkers.mobj(player.get(&g.world.roster).mo).momy
                * g.world.thinkers.mobj(player.get(&g.world.roster).mo).momy);
    player.get_mut(&mut g.world.roster).bob >>= 2;
    if player.get(&g.world.roster).bob > Fixed(MAXBOB) {
        player.get_mut(&mut g.world.roster).bob = Fixed(MAXBOB);
    }
    if player
        .get(&g.world.roster)
        .cheats
        .intersects(CheatFlags::NOMOMENTUM)
        || !g.world.user.onground
    {
        player.get_mut(&mut g.world.roster).viewz =
            g.world.thinkers.mobj(player.get(&g.world.roster).mo).z + VIEWHEIGHT;
        if player.get(&g.world.roster).viewz
            > g.world
                .thinkers
                .mobj(player.get(&g.world.roster).mo)
                .ceilingz
                - 4 * FRACUNIT
        {
            player.get_mut(&mut g.world.roster).viewz = g
                .world
                .thinkers
                .mobj(player.get(&g.world.roster).mo)
                .ceilingz
                - 4 * FRACUNIT;
        }
        player.get_mut(&mut g.world.roster).viewz =
            g.world.thinkers.mobj(player.get(&g.world.roster).mo).z
                + player.get(&g.world.roster).viewheight;
        return;
    }
    let angle: i32 = (FINEANGLES / 20 * g.world.thinkers.leveltime) & FINEMASK;
    let bob: Fixed =
        (player.get(&g.world.roster).bob / Fixed(2).0) * crate::tables::FINESINE[angle as usize];
    if player.get(&g.world.roster).playerstate == PlayerState::Live {
        let delta = player.get(&g.world.roster).deltaviewheight;
        player.get_mut(&mut g.world.roster).viewheight += delta;
        if player.get(&g.world.roster).viewheight > VIEWHEIGHT {
            player.get_mut(&mut g.world.roster).viewheight = VIEWHEIGHT;
            player.get_mut(&mut g.world.roster).deltaviewheight = Fixed(0);
        }
        if player.get(&g.world.roster).viewheight < Fixed((VIEWHEIGHT / 2).0) {
            player.get_mut(&mut g.world.roster).viewheight = Fixed((VIEWHEIGHT / 2).0);
            if player.get(&g.world.roster).deltaviewheight <= Fixed(0) {
                player.get_mut(&mut g.world.roster).deltaviewheight = Fixed(1);
            }
        }
        if player.get(&g.world.roster).deltaviewheight != Fixed(0) {
            player.get_mut(&mut g.world.roster).deltaviewheight += FRACUNIT / 4;
            if player.get(&g.world.roster).deltaviewheight == Fixed(0) {
                player.get_mut(&mut g.world.roster).deltaviewheight = Fixed(1);
            }
        }
    }
    player.get_mut(&mut g.world.roster).viewz =
        g.world.thinkers.mobj(player.get(&g.world.roster).mo).z
            + player.get(&g.world.roster).viewheight
            + bob;
    if player.get(&g.world.roster).viewz
        > g.world
            .thinkers
            .mobj(player.get(&g.world.roster).mo)
            .ceilingz
            - 4 * FRACUNIT
    {
        player.get_mut(&mut g.world.roster).viewz = g
            .world
            .thinkers
            .mobj(player.get(&g.world.roster).mo)
            .ceilingz
            - 4 * FRACUNIT;
    }
}
pub fn move_player(g: &mut Sim, player: PlayerRef) {
    g.world
        .thinkers
        .mobj_mut(player.get(&g.world.roster).mo)
        .angle = g
        .world
        .thinkers
        .mobj(player.get(&g.world.roster).mo)
        .angle
        .wrapping_add(Angle(
            ((player.get(&g.world.roster).cmd.angleturn as i32) << 16) as u32,
        ));
    g.world.user.onground = g.world.thinkers.mobj(player.get(&g.world.roster).mo).z
        <= g.world.thinkers.mobj(player.get(&g.world.roster).mo).floorz;
    if player.get(&g.world.roster).cmd.forwardmove as i32 != 0 && g.world.user.onground {
        p_thrust(
            g,
            player,
            g.world.thinkers.mobj(player.get(&g.world.roster).mo).angle,
            Fixed((player.get(&g.world.roster).cmd.forwardmove) as i32) * 2048,
        );
    }
    if player.get(&g.world.roster).cmd.sidemove as i32 != 0 && g.world.user.onground {
        p_thrust(
            g,
            player,
            g.world
                .thinkers
                .mobj(player.get(&g.world.roster).mo)
                .angle
                .wrapping_sub(ANG90),
            Fixed((player.get(&g.world.roster).cmd.sidemove) as i32) * 2048,
        );
    }
    if (player.get(&g.world.roster).cmd.forwardmove as i32 != 0
        || player.get(&g.world.roster).cmd.sidemove as i32 != 0)
        && g.world.thinkers.mobj(player.get(&g.world.roster).mo).state
            == StateRef::from_index(S_PLAY)
    {
        set_mobj_state(g, player.get(&g.world.roster).mo, S_PLAY_RUN1);
    }
}
pub fn death_think(g: &mut Sim, player: PlayerRef) {
    move_psprites(g, player);
    if player.get(&g.world.roster).viewheight > 6 * FRACUNIT {
        player.get_mut(&mut g.world.roster).viewheight -= FRACUNIT;
    }
    if player.get(&g.world.roster).viewheight < 6 * FRACUNIT {
        player.get_mut(&mut g.world.roster).viewheight = 6 * FRACUNIT;
    }
    player.get_mut(&mut g.world.roster).deltaviewheight = Fixed(0);
    g.world.user.onground = g.world.thinkers.mobj(player.get(&g.world.roster).mo).z
        <= g.world.thinkers.mobj(player.get(&g.world.roster).mo).floorz;
    calc_height(g, player);
    if !!g.world.thinkers.alive(player.get(&g.world.roster).attacker)
        && player.get(&g.world.roster).attacker.ptr(&g.world.thinkers)
            != player.get(&g.world.roster).mo.ptr(&g.world.thinkers)
    {
        let angle: Angle = point_to_angle2(
            g.world.thinkers.mobj(player.get(&g.world.roster).mo).x,
            g.world.thinkers.mobj(player.get(&g.world.roster).mo).y,
            g.world
                .thinkers
                .mobj(player.get(&g.world.roster).attacker)
                .x,
            g.world
                .thinkers
                .mobj(player.get(&g.world.roster).attacker)
                .y,
        );
        let delta: Angle =
            angle.wrapping_sub(g.world.thinkers.mobj(player.get(&g.world.roster).mo).angle);
        if delta < ANG5 || delta > -ANG5 {
            g.world
                .thinkers
                .mobj_mut(player.get(&g.world.roster).mo)
                .angle = angle;
            if player.get(&g.world.roster).damagecount != 0 {
                player.get_mut(&mut g.world.roster).damagecount -= 1;
            }
        } else if delta < ANG180 {
            g.world
                .thinkers
                .mobj_mut(player.get(&g.world.roster).mo)
                .angle = g
                .world
                .thinkers
                .mobj(player.get(&g.world.roster).mo)
                .angle
                .wrapping_add(ANG5);
        } else {
            g.world
                .thinkers
                .mobj_mut(player.get(&g.world.roster).mo)
                .angle = g
                .world
                .thinkers
                .mobj(player.get(&g.world.roster).mo)
                .angle
                .wrapping_sub(ANG5);
        }
    } else if player.get(&g.world.roster).damagecount != 0 {
        player.get_mut(&mut g.world.roster).damagecount -= 1;
    }
    if player.get(&g.world.roster).cmd.buttons & BT_USE != 0 {
        player.get_mut(&mut g.world.roster).playerstate = PlayerState::Reborn;
    }
}
pub fn player_think(g: &mut Sim, player: PlayerRef) {
    if player
        .get(&g.world.roster)
        .cheats
        .intersects(CheatFlags::NOCLIP)
    {
        g.world
            .thinkers
            .mobj_mut(player.get(&g.world.roster).mo)
            .flags |= MobjFlags::NOCLIP;
    } else {
        g.world
            .thinkers
            .mobj_mut(player.get(&g.world.roster).mo)
            .flags
            .remove(MobjFlags::NOCLIP);
    }
    if g.world
        .thinkers
        .mobj(player.get(&g.world.roster).mo)
        .flags
        .intersects(MobjFlags::JUSTATTACKED)
    {
        player.get_mut(&mut g.world.roster).cmd.angleturn = 0_i16;
        player.get_mut(&mut g.world.roster).cmd.forwardmove = (0xc800_i32 / 512) as i8;
        player.get_mut(&mut g.world.roster).cmd.sidemove = 0_i8;
        g.world
            .thinkers
            .mobj_mut(player.get(&g.world.roster).mo)
            .flags
            .remove(MobjFlags::JUSTATTACKED);
    }
    if player.get(&g.world.roster).playerstate == PlayerState::Dead {
        death_think(g, player);
        return;
    }
    if g.world
        .thinkers
        .mobj(player.get(&g.world.roster).mo)
        .reactiontime
        != 0
    {
        g.world
            .thinkers
            .mobj_mut(player.get(&g.world.roster).mo)
            .reactiontime -= 1;
    } else {
        move_player(g, player);
    }
    calc_height(g, player);
    if g.world
        .thinkers
        .mobj(player.get(&g.world.roster).mo)
        .subsector
        .get(&g.world.level)
        .sector
        .get(&g.world.level)
        .special
        != SectorSpecial::NONE
    {
        player_in_special_sector(g, player);
    }
    if player.get(&g.world.roster).cmd.buttons & BT_SPECIAL != 0 {
        player.get_mut(&mut g.world.roster).cmd.buttons = 0;
    }
    if player.get(&g.world.roster).cmd.buttons & BT_CHANGE != 0 {
        let mut newweapon: WeaponType = weapon_for_number(
            (player.get(&g.world.roster).cmd.buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT,
        );
        if newweapon == WeaponType::Fist
            && player.get(&g.world.roster).weaponowned[WeaponType::Chainsaw]
            && !(player.get(&g.world.roster).readyweapon == WeaponType::Chainsaw
                && player.get(&g.world.roster).powers[PowerType::Strength] != 0)
        {
            newweapon = WeaponType::Chainsaw;
        }
        if g.doomstat.gamemode == GameMode::Commercial
            && newweapon == WeaponType::Shotgun
            && player.get(&g.world.roster).weaponowned[WeaponType::Supershotgun]
            && player.get(&g.world.roster).readyweapon != WeaponType::Supershotgun
        {
            newweapon = WeaponType::Supershotgun;
        }
        if player.get(&g.world.roster).weaponowned[newweapon as usize]
            && newweapon != player.get(&g.world.roster).readyweapon
            && (newweapon != WeaponType::Plasma && newweapon != WeaponType::Bfg
                || g.doomstat.gamemode != GameMode::Shareware)
        {
            player.get_mut(&mut g.world.roster).pendingweapon = newweapon;
        }
    }
    if player.get(&g.world.roster).cmd.buttons & BT_USE != 0 {
        if !player.get(&g.world.roster).usedown {
            use_lines(g, player);
            player.get_mut(&mut g.world.roster).usedown = true;
        }
    } else {
        player.get_mut(&mut g.world.roster).usedown = false;
    }
    move_psprites(g, player);
    if player.get(&g.world.roster).powers[PowerType::Strength] != 0 {
        player.get_mut(&mut g.world.roster).powers[PowerType::Strength] += 1;
    }
    if player.get(&g.world.roster).powers[PowerType::Invulnerability] != 0 {
        player.get_mut(&mut g.world.roster).powers[PowerType::Invulnerability] -= 1;
    }
    if player.get(&g.world.roster).powers[PowerType::Invisibility] != 0 {
        player.get_mut(&mut g.world.roster).powers[PowerType::Invisibility] -= 1;
        if player.get(&g.world.roster).powers[PowerType::Invisibility] == 0 {
            g.world
                .thinkers
                .mobj_mut(player.get(&g.world.roster).mo)
                .flags
                .remove(MobjFlags::SHADOW);
        }
    }
    if player.get(&g.world.roster).powers[PowerType::Infrared] != 0 {
        player.get_mut(&mut g.world.roster).powers[PowerType::Infrared] -= 1;
    }
    if player.get(&g.world.roster).powers[PowerType::Ironfeet] != 0 {
        player.get_mut(&mut g.world.roster).powers[PowerType::Ironfeet] -= 1;
    }
    if player.get(&g.world.roster).damagecount != 0 {
        player.get_mut(&mut g.world.roster).damagecount -= 1;
    }
    if player.get(&g.world.roster).bonuscount != 0 {
        player.get_mut(&mut g.world.roster).bonuscount -= 1;
    }
    if player.get(&g.world.roster).powers[PowerType::Invulnerability] != 0 {
        if player.get(&g.world.roster).powers[PowerType::Invulnerability] > 4 * 32
            || player.get(&g.world.roster).powers[PowerType::Invulnerability] & 8 != 0
        {
            player.get_mut(&mut g.world.roster).fixedcolormap = INVERSECOLORMAP;
        } else {
            player.get_mut(&mut g.world.roster).fixedcolormap = 0;
        }
    } else if player.get(&g.world.roster).powers[PowerType::Infrared] != 0 {
        if player.get(&g.world.roster).powers[PowerType::Infrared] > 4 * 32
            || player.get(&g.world.roster).powers[PowerType::Infrared] & 8 != 0
        {
            player.get_mut(&mut g.world.roster).fixedcolormap = 1;
        } else {
            player.get_mut(&mut g.world.roster).fixedcolormap = 0;
        }
    } else {
        player.get_mut(&mut g.world.roster).fixedcolormap = 0;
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
