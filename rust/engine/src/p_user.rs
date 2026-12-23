//! Player movement, view bobbing and per-tic player thinking (C: p_user.c).
use crate::p_map::P_UseLines;
use crate::p_mobj::P_SetMobjState;
use crate::p_pspr::P_MovePsprites;
use crate::p_spec::P_PlayerInSpecialSector;
use crate::r_main::R_PointToAngle2;
use crate::sim::Sim;
use crate::types::*;
pub fn P_Thrust(g: &mut Sim, player: PlayerRef, angle: Angle, move_0: Fixed) {
    g.world
        .thinkers
        .mobj_mut(player.get(&g.world.roster).mo)
        .momx += move_0 * angle.cos();
    g.world
        .thinkers
        .mobj_mut(player.get(&g.world.roster).mo)
        .momy += move_0 * angle.sin();
}
pub fn P_CalcHeight(g: &mut Sim, player: PlayerRef) {
    player.get_mut(&mut g.world.roster).bob =
        (g.world.thinkers.mobj(player.get(&g.world.roster).mo).momx
            * g.world.thinkers.mobj(player.get(&g.world.roster).mo).momx)
            + (g.world.thinkers.mobj(player.get(&g.world.roster).mo).momy
                * g.world.thinkers.mobj(player.get(&g.world.roster).mo).momy);
    player.get_mut(&mut g.world.roster).bob >>= 2;
    if player.get(&g.world.roster).bob > Fixed(MAXBOB) {
        player.get_mut(&mut g.world.roster).bob = Fixed(MAXBOB);
    }
    if player.get(&g.world.roster).cheats & CF_NOMOMENTUM != 0 || !g.world.user.onground {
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
    if player.get(&g.world.roster).playerstate == PST_LIVE {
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
pub fn P_MovePlayer(g: &mut Sim, player: PlayerRef) {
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
        P_Thrust(
            g,
            player,
            g.world.thinkers.mobj(player.get(&g.world.roster).mo).angle,
            Fixed((player.get(&g.world.roster).cmd.forwardmove) as i32) * 2048,
        );
    }
    if player.get(&g.world.roster).cmd.sidemove as i32 != 0 && g.world.user.onground {
        P_Thrust(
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
        P_SetMobjState(g, player.get(&g.world.roster).mo, S_PLAY_RUN1);
    }
}
pub fn P_DeathThink(g: &mut Sim, player: PlayerRef) {
    let angle: Angle;
    let delta: Angle;
    P_MovePsprites(g, player);
    if player.get(&g.world.roster).viewheight > 6 * FRACUNIT {
        player.get_mut(&mut g.world.roster).viewheight -= FRACUNIT;
    }
    if player.get(&g.world.roster).viewheight < 6 * FRACUNIT {
        player.get_mut(&mut g.world.roster).viewheight = 6 * FRACUNIT;
    }
    player.get_mut(&mut g.world.roster).deltaviewheight = Fixed(0);
    g.world.user.onground = g.world.thinkers.mobj(player.get(&g.world.roster).mo).z
        <= g.world.thinkers.mobj(player.get(&g.world.roster).mo).floorz;
    P_CalcHeight(g, player);
    if !!g.world.thinkers.alive(player.get(&g.world.roster).attacker)
        && player.get(&g.world.roster).attacker.ptr(&g.world.thinkers)
            != player.get(&g.world.roster).mo.ptr(&g.world.thinkers)
    {
        angle = R_PointToAngle2(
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
        delta = angle.wrapping_sub(g.world.thinkers.mobj(player.get(&g.world.roster).mo).angle);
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
        player.get_mut(&mut g.world.roster).playerstate = PST_REBORN;
    }
}
pub fn P_PlayerThink(g: &mut Sim, player: PlayerRef) {
    let mut newweapon: weapontype_t;
    if player.get(&g.world.roster).cheats & CF_NOCLIP != 0 {
        g.world
            .thinkers
            .mobj_mut(player.get(&g.world.roster).mo)
            .flags |= MF_NOCLIP;
    } else {
        g.world
            .thinkers
            .mobj_mut(player.get(&g.world.roster).mo)
            .flags &= !(MF_NOCLIP);
    }
    if g.world.thinkers.mobj(player.get(&g.world.roster).mo).flags & MF_JUSTATTACKED != 0 {
        player.get_mut(&mut g.world.roster).cmd.angleturn = 0_i16;
        player.get_mut(&mut g.world.roster).cmd.forwardmove = (0xc800_i32 / 512) as i8;
        player.get_mut(&mut g.world.roster).cmd.sidemove = 0_i8;
        g.world
            .thinkers
            .mobj_mut(player.get(&g.world.roster).mo)
            .flags &= !(MF_JUSTATTACKED);
    }
    if player.get(&g.world.roster).playerstate == PST_DEAD {
        P_DeathThink(g, player);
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
        P_MovePlayer(g, player);
    }
    P_CalcHeight(g, player);
    if g.world
        .thinkers
        .mobj(player.get(&g.world.roster).mo)
        .subsector
        .get(&g.world.level)
        .sector
        .get(&g.world.level)
        .special
        != 0
    {
        P_PlayerInSpecialSector(g, player);
    }
    if player.get(&g.world.roster).cmd.buttons & BT_SPECIAL != 0 {
        player.get_mut(&mut g.world.roster).cmd.buttons = 0;
    }
    if player.get(&g.world.roster).cmd.buttons & BT_CHANGE != 0 {
        newweapon = weapon_for_number(
            (player.get(&g.world.roster).cmd.buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT,
        );
        if newweapon == wp_fist
            && player.get(&g.world.roster).weaponowned[wp_chainsaw]
            && !(player.get(&g.world.roster).readyweapon == wp_chainsaw
                && player.get(&g.world.roster).powers[pw_strength] != 0)
        {
            newweapon = wp_chainsaw;
        }
        if g.doomstat.gamemode == commercial
            && newweapon == wp_shotgun
            && player.get(&g.world.roster).weaponowned[wp_supershotgun]
            && player.get(&g.world.roster).readyweapon != wp_supershotgun
        {
            newweapon = wp_supershotgun;
        }
        if player.get(&g.world.roster).weaponowned[newweapon as usize]
            && newweapon != player.get(&g.world.roster).readyweapon
            && (newweapon != wp_plasma && newweapon != wp_bfg || g.doomstat.gamemode != shareware)
        {
            player.get_mut(&mut g.world.roster).pendingweapon = newweapon;
        }
    }
    if player.get(&g.world.roster).cmd.buttons & BT_USE != 0 {
        if !player.get(&g.world.roster).usedown {
            P_UseLines(g, player);
            player.get_mut(&mut g.world.roster).usedown = true;
        }
    } else {
        player.get_mut(&mut g.world.roster).usedown = false;
    }
    P_MovePsprites(g, player);
    if player.get(&g.world.roster).powers[pw_strength] != 0 {
        player.get_mut(&mut g.world.roster).powers[pw_strength] += 1;
    }
    if player.get(&g.world.roster).powers[pw_invulnerability] != 0 {
        player.get_mut(&mut g.world.roster).powers[pw_invulnerability] -= 1;
    }
    if player.get(&g.world.roster).powers[pw_invisibility] != 0 {
        player.get_mut(&mut g.world.roster).powers[pw_invisibility] -= 1;
        if player.get(&g.world.roster).powers[pw_invisibility] == 0 {
            g.world
                .thinkers
                .mobj_mut(player.get(&g.world.roster).mo)
                .flags &= !(MF_SHADOW);
        }
    }
    if player.get(&g.world.roster).powers[pw_infrared] != 0 {
        player.get_mut(&mut g.world.roster).powers[pw_infrared] -= 1;
    }
    if player.get(&g.world.roster).powers[pw_ironfeet] != 0 {
        player.get_mut(&mut g.world.roster).powers[pw_ironfeet] -= 1;
    }
    if player.get(&g.world.roster).damagecount != 0 {
        player.get_mut(&mut g.world.roster).damagecount -= 1;
    }
    if player.get(&g.world.roster).bonuscount != 0 {
        player.get_mut(&mut g.world.roster).bonuscount -= 1;
    }
    if player.get(&g.world.roster).powers[pw_invulnerability] != 0 {
        if player.get(&g.world.roster).powers[pw_invulnerability] > 4 * 32
            || player.get(&g.world.roster).powers[pw_invulnerability] & 8 != 0
        {
            player.get_mut(&mut g.world.roster).fixedcolormap = INVERSECOLORMAP;
        } else {
            player.get_mut(&mut g.world.roster).fixedcolormap = 0;
        }
    } else if player.get(&g.world.roster).powers[pw_infrared] != 0 {
        if player.get(&g.world.roster).powers[pw_infrared] > 4 * 32
            || player.get(&g.world.roster).powers[pw_infrared] & 8 != 0
        {
            player.get_mut(&mut g.world.roster).fixedcolormap = 1;
        } else {
            player.get_mut(&mut g.world.roster).fixedcolormap = 0;
        }
    } else {
        player.get_mut(&mut g.world.roster).fixedcolormap = 0;
    };
}

pub struct PUserState {
    pub onground: bool,
}
impl PUserState {
    pub const fn new() -> Self {
        Self { onground: false }
    }
}

/// The weapon of a 3 bit weapon number in the buttons.
fn weapon_for_number(number: u8) -> weapontype_t {
    match number {
        0 => wp_fist,
        1 => wp_pistol,
        2 => wp_shotgun,
        3 => wp_chaingun,
        4 => wp_missile,
        5 => wp_plasma,
        6 => wp_bfg,
        _ => wp_chainsaw,
    }
}
