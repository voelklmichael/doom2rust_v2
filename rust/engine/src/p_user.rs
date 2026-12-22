//! Player movement, view bobbing and per-tic player thinking (C: p_user.c).
use crate::game::GameState;
use crate::p_map::P_UseLines;
use crate::p_mobj::P_SetMobjState;
use crate::p_pspr::P_MovePsprites;
use crate::p_spec::P_PlayerInSpecialSector;
use crate::r_main::R_PointToAngle2;
use crate::types::*;
pub fn P_Thrust(g: &mut GameState, player: PlayerRef, angle: Angle, move_0: Fixed) {
    g.p_tick.mobj_mut(player.get(&g.g_game).mo).momx += move_0 * Fixed(angle.cos(&g.tables));
    g.p_tick.mobj_mut(player.get(&g.g_game).mo).momy += move_0 * Fixed(angle.sin(&g.tables));
}
pub fn P_CalcHeight(g: &mut GameState, player: PlayerRef) {
    player.get_mut(&mut g.g_game).bob = (g.p_tick.mobj(player.get(&g.g_game).mo).momx
        * g.p_tick.mobj(player.get(&g.g_game).mo).momx)
        + (g.p_tick.mobj(player.get(&g.g_game).mo).momy
            * g.p_tick.mobj(player.get(&g.g_game).mo).momy);
    player.get_mut(&mut g.g_game).bob >>= 2;
    if player.get(&g.g_game).bob > Fixed(MAXBOB) {
        player.get_mut(&mut g.g_game).bob = Fixed(MAXBOB);
    }
    if player.get(&g.g_game).cheats & CF_NOMOMENTUM as i32 != 0 || !g.p_user.onground {
        player.get_mut(&mut g.g_game).viewz =
            g.p_tick.mobj(player.get(&g.g_game).mo).z + VIEWHEIGHT;
        if player.get(&g.g_game).viewz
            > g.p_tick.mobj(player.get(&g.g_game).mo).ceilingz - 4 * FRACUNIT
        {
            player.get_mut(&mut g.g_game).viewz =
                g.p_tick.mobj(player.get(&g.g_game).mo).ceilingz - 4 * FRACUNIT;
        }
        player.get_mut(&mut g.g_game).viewz =
            g.p_tick.mobj(player.get(&g.g_game).mo).z + player.get(&g.g_game).viewheight;
        return;
    }
    let angle: i32 = (FINEANGLES / 20 * g.p_tick.leveltime) & FINEMASK;
    let bob: Fixed =
        (player.get(&g.g_game).bob / Fixed(2).0) * Fixed(g.tables.finesine[angle as usize]);
    if player.get(&g.g_game).playerstate == PST_LIVE {
        let delta = player.get(&g.g_game).deltaviewheight;
        player.get_mut(&mut g.g_game).viewheight += delta;
        if player.get(&g.g_game).viewheight > VIEWHEIGHT {
            player.get_mut(&mut g.g_game).viewheight = VIEWHEIGHT;
            player.get_mut(&mut g.g_game).deltaviewheight = Fixed(0);
        }
        if player.get(&g.g_game).viewheight < Fixed((VIEWHEIGHT / 2).0) {
            player.get_mut(&mut g.g_game).viewheight = Fixed((VIEWHEIGHT / 2).0);
            if player.get(&g.g_game).deltaviewheight <= Fixed(0) {
                player.get_mut(&mut g.g_game).deltaviewheight = Fixed(1);
            }
        }
        if player.get(&g.g_game).deltaviewheight != Fixed(0) {
            player.get_mut(&mut g.g_game).deltaviewheight += FRACUNIT / 4;
            if player.get(&g.g_game).deltaviewheight == Fixed(0) {
                player.get_mut(&mut g.g_game).deltaviewheight = Fixed(1);
            }
        }
    }
    player.get_mut(&mut g.g_game).viewz =
        g.p_tick.mobj(player.get(&g.g_game).mo).z + player.get(&g.g_game).viewheight + bob;
    if player.get(&g.g_game).viewz > g.p_tick.mobj(player.get(&g.g_game).mo).ceilingz - 4 * FRACUNIT
    {
        player.get_mut(&mut g.g_game).viewz =
            g.p_tick.mobj(player.get(&g.g_game).mo).ceilingz - 4 * FRACUNIT;
    }
}
pub fn P_MovePlayer(g: &mut GameState, player: PlayerRef) {
    g.p_tick.mobj_mut(player.get(&g.g_game).mo).angle = g
        .p_tick
        .mobj(player.get(&g.g_game).mo)
        .angle
        .wrapping_add(Angle(
            ((player.get(&g.g_game).cmd.angleturn as i32) << 16) as u32,
        ));
    g.p_user.onground =
        g.p_tick.mobj(player.get(&g.g_game).mo).z <= g.p_tick.mobj(player.get(&g.g_game).mo).floorz;
    if player.get(&g.g_game).cmd.forwardmove as i32 != 0 && g.p_user.onground {
        P_Thrust(
            g,
            player,
            g.p_tick.mobj(player.get(&g.g_game).mo).angle,
            Fixed((player.get(&g.g_game).cmd.forwardmove) as i32) * 2048,
        );
    }
    if player.get(&g.g_game).cmd.sidemove as i32 != 0 && g.p_user.onground {
        P_Thrust(
            g,
            player,
            g.p_tick
                .mobj(player.get(&g.g_game).mo)
                .angle
                .wrapping_sub(ANG90),
            Fixed((player.get(&g.g_game).cmd.sidemove) as i32) * 2048,
        );
    }
    if (player.get(&g.g_game).cmd.forwardmove as i32 != 0
        || player.get(&g.g_game).cmd.sidemove as i32 != 0)
        && g.p_tick.mobj(player.get(&g.g_game).mo).state
            == StateRef::from_index((S_PLAY as i32) as i64)
    {
        P_SetMobjState(g, player.get(&g.g_game).mo, S_PLAY_RUN1);
    }
}
pub fn P_DeathThink(g: &mut GameState, player: PlayerRef) {
    let angle: Angle;
    let delta: Angle;
    P_MovePsprites(g, player);
    if player.get(&g.g_game).viewheight > 6 * FRACUNIT {
        player.get_mut(&mut g.g_game).viewheight -= FRACUNIT;
    }
    if player.get(&g.g_game).viewheight < 6 * FRACUNIT {
        player.get_mut(&mut g.g_game).viewheight = 6 * FRACUNIT;
    }
    player.get_mut(&mut g.g_game).deltaviewheight = Fixed(0);
    g.p_user.onground =
        g.p_tick.mobj(player.get(&g.g_game).mo).z <= g.p_tick.mobj(player.get(&g.g_game).mo).floorz;
    P_CalcHeight(g, player);
    if !!g.p_tick.alive(player.get(&g.g_game).attacker)
        && player.get(&g.g_game).attacker.ptr(&g.p_tick) != player.get(&g.g_game).mo.ptr(&g.p_tick)
    {
        angle = R_PointToAngle2(
            g,
            g.p_tick.mobj(player.get(&g.g_game).mo).x,
            g.p_tick.mobj(player.get(&g.g_game).mo).y,
            g.p_tick.mobj(player.get(&g.g_game).attacker).x,
            g.p_tick.mobj(player.get(&g.g_game).attacker).y,
        );
        delta = angle.wrapping_sub(g.p_tick.mobj(player.get(&g.g_game).mo).angle);
        if delta < ANG5 || delta > -ANG5 {
            g.p_tick.mobj_mut(player.get(&g.g_game).mo).angle = angle;
            if player.get(&g.g_game).damagecount != 0 {
                player.get_mut(&mut g.g_game).damagecount -= 1;
            }
        } else if delta < ANG180 {
            g.p_tick.mobj_mut(player.get(&g.g_game).mo).angle = g
                .p_tick
                .mobj(player.get(&g.g_game).mo)
                .angle
                .wrapping_add(ANG5);
        } else {
            g.p_tick.mobj_mut(player.get(&g.g_game).mo).angle = g
                .p_tick
                .mobj(player.get(&g.g_game).mo)
                .angle
                .wrapping_sub(ANG5);
        }
    } else if player.get(&g.g_game).damagecount != 0 {
        player.get_mut(&mut g.g_game).damagecount -= 1;
    }
    if player.get(&g.g_game).cmd.buttons as i32 & BT_USE as i32 != 0 {
        player.get_mut(&mut g.g_game).playerstate = PST_REBORN;
    }
}
pub fn P_PlayerThink(g: &mut GameState, player: PlayerRef) {
    let mut newweapon: weapontype_t;
    if player.get(&g.g_game).cheats & CF_NOCLIP as i32 != 0 {
        g.p_tick.mobj_mut(player.get(&g.g_game).mo).flags |= MF_NOCLIP as i32;
    } else {
        g.p_tick.mobj_mut(player.get(&g.g_game).mo).flags &= !(MF_NOCLIP as i32);
    }
    if g.p_tick.mobj(player.get(&g.g_game).mo).flags & MF_JUSTATTACKED as i32 != 0 {
        player.get_mut(&mut g.g_game).cmd.angleturn = 0_i16;
        player.get_mut(&mut g.g_game).cmd.forwardmove = (0xc800_i32 / 512) as i8;
        player.get_mut(&mut g.g_game).cmd.sidemove = 0_i8;
        g.p_tick.mobj_mut(player.get(&g.g_game).mo).flags &= !(MF_JUSTATTACKED as i32);
    }
    if player.get(&g.g_game).playerstate == PST_DEAD {
        P_DeathThink(g, player);
        return;
    }
    if g.p_tick.mobj(player.get(&g.g_game).mo).reactiontime != 0 {
        g.p_tick.mobj_mut(player.get(&g.g_game).mo).reactiontime -= 1;
    } else {
        P_MovePlayer(g, player);
    }
    P_CalcHeight(g, player);
    if g.p_tick
        .mobj(player.get(&g.g_game).mo)
        .subsector
        .get(&g.p_setup)
        .sector
        .get(&g.p_setup)
        .special
        != 0
    {
        P_PlayerInSpecialSector(g, player);
    }
    if player.get(&g.g_game).cmd.buttons as i32 & BT_SPECIAL as i32 != 0 {
        player.get_mut(&mut g.g_game).cmd.buttons = 0 as byte;
    }
    if player.get(&g.g_game).cmd.buttons as i32 & BT_CHANGE as i32 != 0 {
        newweapon = weapontype_t::from_i32(
            (player.get(&g.g_game).cmd.buttons as i32 & BT_WEAPONMASK as i32)
                >> BT_WEAPONSHIFT as i32,
        );
        if newweapon == wp_fist
            && player.get(&g.g_game).weaponowned[wp_chainsaw as i32 as usize]
            && !(player.get(&g.g_game).readyweapon == wp_chainsaw
                && player.get(&g.g_game).powers[pw_strength as i32 as usize] != 0)
        {
            newweapon = wp_chainsaw;
        }
        if g.doomstat.gamemode == commercial
            && newweapon == wp_shotgun
            && player.get(&g.g_game).weaponowned[wp_supershotgun as i32 as usize]
            && player.get(&g.g_game).readyweapon != wp_supershotgun
        {
            newweapon = wp_supershotgun;
        }
        if player.get(&g.g_game).weaponowned[newweapon as usize]
            && newweapon != player.get(&g.g_game).readyweapon
            && (newweapon != wp_plasma && newweapon != wp_bfg || g.doomstat.gamemode != shareware)
        {
            player.get_mut(&mut g.g_game).pendingweapon = newweapon;
        }
    }
    if player.get(&g.g_game).cmd.buttons as i32 & BT_USE as i32 != 0 {
        if !player.get(&g.g_game).usedown {
            P_UseLines(g, player);
            player.get_mut(&mut g.g_game).usedown = true;
        }
    } else {
        player.get_mut(&mut g.g_game).usedown = false;
    }
    P_MovePsprites(g, player);
    if player.get(&g.g_game).powers[pw_strength as i32 as usize] != 0 {
        player.get_mut(&mut g.g_game).powers[pw_strength as i32 as usize] += 1;
    }
    if player.get(&g.g_game).powers[pw_invulnerability as i32 as usize] != 0 {
        player.get_mut(&mut g.g_game).powers[pw_invulnerability as i32 as usize] -= 1;
    }
    if player.get(&g.g_game).powers[pw_invisibility as i32 as usize] != 0 {
        player.get_mut(&mut g.g_game).powers[pw_invisibility as i32 as usize] -= 1;
        if player.get(&g.g_game).powers[pw_invisibility as i32 as usize] == 0 {
            g.p_tick.mobj_mut(player.get(&g.g_game).mo).flags &= !(MF_SHADOW as i32);
        }
    }
    if player.get(&g.g_game).powers[pw_infrared as i32 as usize] != 0 {
        player.get_mut(&mut g.g_game).powers[pw_infrared as i32 as usize] -= 1;
    }
    if player.get(&g.g_game).powers[pw_ironfeet as i32 as usize] != 0 {
        player.get_mut(&mut g.g_game).powers[pw_ironfeet as i32 as usize] -= 1;
    }
    if player.get(&g.g_game).damagecount != 0 {
        player.get_mut(&mut g.g_game).damagecount -= 1;
    }
    if player.get(&g.g_game).bonuscount != 0 {
        player.get_mut(&mut g.g_game).bonuscount -= 1;
    }
    if player.get(&g.g_game).powers[pw_invulnerability as i32 as usize] != 0 {
        if player.get(&g.g_game).powers[pw_invulnerability as i32 as usize] > 4 * 32
            || player.get(&g.g_game).powers[pw_invulnerability as i32 as usize] & 8 != 0
        {
            player.get_mut(&mut g.g_game).fixedcolormap = INVERSECOLORMAP;
        } else {
            player.get_mut(&mut g.g_game).fixedcolormap = 0;
        }
    } else if player.get(&g.g_game).powers[pw_infrared as i32 as usize] != 0 {
        if player.get(&g.g_game).powers[pw_infrared as i32 as usize] > 4 * 32
            || player.get(&g.g_game).powers[pw_infrared as i32 as usize] & 8 != 0
        {
            player.get_mut(&mut g.g_game).fixedcolormap = 1;
        } else {
            player.get_mut(&mut g.g_game).fixedcolormap = 0;
        }
    } else {
        player.get_mut(&mut g.g_game).fixedcolormap = 0;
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

impl Default for PUserState {
    fn default() -> Self {
        Self::new()
    }
}
