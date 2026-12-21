#![forbid(unsafe_code)]
use crate::types::*;
use crate::src::m_fixed::{FixedMul};
use crate::src::p_map::{P_UseLines};
use crate::src::p_mobj::{P_SetMobjState};
use crate::src::p_pspr::{P_MovePsprites};
use crate::src::p_spec::{P_PlayerInSpecialSector};
use crate::src::r_main::{R_PointToAngle2};
use crate::src::game::{GameState};
pub fn P_Thrust(g: &mut GameState, 
    player: PlayerRef,
    mut angle: angle_t,
    move_0: fixed_t,
) {
    angle >>= ANGLETOFINESHIFT;
    g.p_tick.mobj_mut(player.get(&g.g_game).mo).momx += FixedMul(move_0, g.tables.finesine[2048 + (angle) as usize]);
    g.p_tick.mobj_mut(player.get(&g.g_game).mo).momy += FixedMul(move_0, g.tables.finesine[angle as usize]);
}
pub fn P_CalcHeight(g: &mut GameState, player: PlayerRef) {
    let mut angle: i32 = 0;
    let mut bob: fixed_t = 0;
    player.get_mut(&mut g.g_game).bob = FixedMul(g.p_tick.mobj(player.get(&g.g_game).mo).momx, g.p_tick.mobj(player.get(&g.g_game).mo).momx)
        + FixedMul(g.p_tick.mobj(player.get(&g.g_game).mo).momy, g.p_tick.mobj(player.get(&g.g_game).mo).momy);
    player.get_mut(&mut g.g_game).bob >>= 2;
    if player.get(&g.g_game).bob > MAXBOB {
        player.get_mut(&mut g.g_game).bob = MAXBOB as fixed_t;
    }
    if player.get(&g.g_game).cheats & CF_NOMOMENTUM as i32 != 0 || g.p_user.onground == 0 {
        player.get_mut(&mut g.g_game).viewz = (g.p_tick.mobj(player.get(&g.g_game).mo).z + VIEWHEIGHT) as fixed_t;
        if player.get(&g.g_game).viewz
            > g.p_tick.mobj(player.get(&g.g_game).mo).ceilingz - 4 * FRACUNIT
        {
            player.get_mut(&mut g.g_game).viewz = (g.p_tick.mobj(player.get(&g.g_game).mo).ceilingz
                - 4 * FRACUNIT) as fixed_t;
        }
        player.get_mut(&mut g.g_game).viewz = g.p_tick.mobj(player.get(&g.g_game).mo).z + player.get(&g.g_game).viewheight;
        return;
    }
    angle = FINEANGLES / 20 * g.p_tick.leveltime & FINEMASK;
    bob = FixedMul(player.get(&g.g_game).bob / 2 as fixed_t, g.tables.finesine[angle as usize]);
    if player.get(&g.g_game).playerstate
        == PST_LIVE as i32 as u32
    {
        player.get_mut(&mut g.g_game).viewheight += player.get(&g.g_game).deltaviewheight;
        if player.get(&g.g_game).viewheight > VIEWHEIGHT {
            player.get_mut(&mut g.g_game).viewheight = VIEWHEIGHT as fixed_t;
            player.get_mut(&mut g.g_game).deltaviewheight = 0 as fixed_t;
        }
        if player.get(&g.g_game).viewheight < VIEWHEIGHT / 2 {
            player.get_mut(&mut g.g_game).viewheight = (VIEWHEIGHT / 2) as fixed_t;
            if player.get(&g.g_game).deltaviewheight <= 0 {
                player.get_mut(&mut g.g_game).deltaviewheight = 1 as fixed_t;
            }
        }
        if player.get(&g.g_game).deltaviewheight != 0 {
            player.get_mut(&mut g.g_game).deltaviewheight += FRACUNIT / 4;
            if player.get(&g.g_game).deltaviewheight == 0 {
                player.get_mut(&mut g.g_game).deltaviewheight = 1 as fixed_t;
            }
        }
    }
    player.get_mut(&mut g.g_game).viewz = g.p_tick.mobj(player.get(&g.g_game).mo).z + player.get(&g.g_game).viewheight + bob;
    if player.get(&g.g_game).viewz
        > g.p_tick.mobj(player.get(&g.g_game).mo).ceilingz - 4 * FRACUNIT
    {
        player.get_mut(&mut g.g_game).viewz = (g.p_tick.mobj(player.get(&g.g_game).mo).ceilingz
            - 4 * FRACUNIT) as fixed_t;
    }
}
pub fn P_MovePlayer(g: &mut GameState, player: PlayerRef) {
    g.p_tick.mobj_mut(player.get(&g.g_game).mo).angle = g.p_tick.mobj(player.get(&g.g_game).mo).angle.wrapping_add(
        ((player.get(&g.g_game).cmd.angleturn as i32) << 16) as angle_t,
    );
    g.p_user.onground = (g.p_tick.mobj(player.get(&g.g_game).mo).z <= g.p_tick.mobj(player.get(&g.g_game).mo).floorz) as i32 as boolean;
    if player.get(&g.g_game).cmd.forwardmove as i32 != 0 && g.p_user.onground != 0 {
        P_Thrust(g, 
            player,
            g.p_tick.mobj(player.get(&g.g_game).mo).angle,
            player.get(&g.g_game).cmd.forwardmove as fixed_t * 2048 as fixed_t,
        );
    }
    if player.get(&g.g_game).cmd.sidemove as i32 != 0 && g.p_user.onground != 0 {
        P_Thrust(g, 
            player,
            g.p_tick.mobj(player.get(&g.g_game).mo).angle.wrapping_sub(ANG90 as angle_t),
            player.get(&g.g_game).cmd.sidemove as fixed_t * 2048 as fixed_t,
        );
    }
    if (player.get(&g.g_game).cmd.forwardmove as i32 != 0 || player.get(&g.g_game).cmd.sidemove as i32 != 0)
        && g.p_tick.mobj(player.get(&g.g_game).mo).state == StateRef::from_index((S_PLAY as i32) as i64)
    {
        P_SetMobjState(g, player.get(&g.g_game).mo, S_PLAY_RUN1);
    }
}
pub fn P_DeathThink(g: &mut GameState, player: PlayerRef) {
    let mut angle: angle_t = 0;
    let mut delta: angle_t = 0;
    P_MovePsprites(g, player);
    if player.get(&g.g_game).viewheight > 6 * FRACUNIT {
        player.get_mut(&mut g.g_game).viewheight -= FRACUNIT;
    }
    if player.get(&g.g_game).viewheight < 6 * FRACUNIT {
        player.get_mut(&mut g.g_game).viewheight = (6 * FRACUNIT) as fixed_t;
    }
    player.get_mut(&mut g.g_game).deltaviewheight = 0 as fixed_t;
    g.p_user.onground = (g.p_tick.mobj(player.get(&g.g_game).mo).z <= g.p_tick.mobj(player.get(&g.g_game).mo).floorz) as i32 as boolean;
    P_CalcHeight(g, player);
    if !!g.p_tick.alive(player.get(&g.g_game).attacker) && player.get(&g.g_game).attacker.ptr(&g.p_tick) != player.get(&g.g_game).mo.ptr(&g.p_tick) {
        angle = R_PointToAngle2(g, 
            g.p_tick.mobj(player.get(&g.g_game).mo).x,
            g.p_tick.mobj(player.get(&g.g_game).mo).y,
            g.p_tick.mobj(player.get(&g.g_game).attacker).x,
            g.p_tick.mobj(player.get(&g.g_game).attacker).y,
        );
        delta = angle.wrapping_sub(g.p_tick.mobj(player.get(&g.g_game).mo).angle);
        if delta < ANG5 as angle_t || delta > -ANG5 as u32 {
            g.p_tick.mobj_mut(player.get(&g.g_game).mo).angle = angle;
            if player.get(&g.g_game).damagecount != 0 {
                player.get_mut(&mut g.g_game).damagecount -= 1;
            }
        } else if delta < ANG180 {
            g.p_tick.mobj_mut(player.get(&g.g_game).mo).angle = g.p_tick.mobj(player.get(&g.g_game).mo).angle.wrapping_add(ANG5 as angle_t);
        } else {
            g.p_tick.mobj_mut(player.get(&g.g_game).mo).angle = g.p_tick.mobj(player.get(&g.g_game).mo).angle.wrapping_sub(ANG5 as angle_t);
        }
    } else if player.get(&g.g_game).damagecount != 0 {
        player.get_mut(&mut g.g_game).damagecount -= 1;
    }
    if player.get(&g.g_game).cmd.buttons as i32 & BT_USE as i32 != 0 {
        player.get_mut(&mut g.g_game).playerstate = PST_REBORN;
    }
}
pub fn P_PlayerThink(g: &mut GameState, player: PlayerRef) {
    let mut newweapon: weapontype_t = wp_fist;
    if player.get(&g.g_game).cheats & CF_NOCLIP as i32 != 0 {
        g.p_tick.mobj_mut(player.get(&g.g_game).mo).flags |= MF_NOCLIP as i32;
    } else {
        g.p_tick.mobj_mut(player.get(&g.g_game).mo).flags &= !(MF_NOCLIP as i32);
    }
    if g.p_tick.mobj(player.get(&g.g_game).mo).flags & MF_JUSTATTACKED as i32 != 0 {
        player.get_mut(&mut g.g_game).cmd.angleturn = 0_i16;
        player.get_mut(&mut g.g_game).cmd.forwardmove =
            (0xc800_i32 / 512) as i8;
        player.get_mut(&mut g.g_game).cmd.sidemove = 0_i8;
        g.p_tick.mobj_mut(player.get(&g.g_game).mo).flags &= !(MF_JUSTATTACKED as i32);
    }
    if player.get(&g.g_game).playerstate
        == PST_DEAD as i32 as u32
    {
        P_DeathThink(g, player);
        return;
    }
    if g.p_tick.mobj(player.get(&g.g_game).mo).reactiontime != 0 {
        g.p_tick.mobj_mut(player.get(&g.g_game).mo).reactiontime -= 1;
    } else {
        P_MovePlayer(g, player);
    }
    P_CalcHeight(g, player);
    if g.p_tick.mobj(player.get(&g.g_game).mo).subsector.get(&g.p_setup).sector.get(&g.p_setup).special != 0 {
        P_PlayerInSpecialSector(g, player);
    }
    if player.get(&g.g_game).cmd.buttons as i32 & BT_SPECIAL as i32 != 0 {
        player.get_mut(&mut g.g_game).cmd.buttons = 0 as byte;
    }
    if player.get(&g.g_game).cmd.buttons as i32 & BT_CHANGE as i32 != 0 {
        newweapon = ((player.get(&g.g_game).cmd.buttons as i32 & BT_WEAPONMASK as i32)
            >> BT_WEAPONSHIFT as i32) as weapontype_t;
        if newweapon as u32 == wp_fist as i32 as u32
            && player.get(&g.g_game).weaponowned[wp_chainsaw as i32 as usize] != 0
            && !(player.get(&g.g_game).readyweapon
                == wp_chainsaw as i32 as u32
                && player.get(&g.g_game).powers[pw_strength as i32 as usize] != 0)
        {
            newweapon = wp_chainsaw;
        }
        if g.doomstat.gamemode
            == commercial as i32 as u32
            && newweapon as u32
                == wp_shotgun as i32 as u32
            && player.get(&g.g_game).weaponowned[wp_supershotgun as i32 as usize] != 0
            && player.get(&g.g_game).readyweapon
                != wp_supershotgun as i32 as u32
        {
            newweapon = wp_supershotgun;
        }
        if player.get(&g.g_game).weaponowned[newweapon as usize] != 0
            && newweapon as u32 != player.get(&g.g_game).readyweapon
        {
            if newweapon as u32
                != wp_plasma as i32 as u32
                && newweapon as u32
                    != wp_bfg as i32 as u32
                || g.doomstat.gamemode
                    != shareware as i32 as u32
            {
                player.get_mut(&mut g.g_game).pendingweapon = newweapon;
            }
        }
    }
    if player.get(&g.g_game).cmd.buttons as i32 & BT_USE as i32 != 0 {
        if player.get(&g.g_game).usedown == 0 {
            P_UseLines(g, player);
            player.get_mut(&mut g.g_game).usedown = true_0;
        }
    } else {
        player.get_mut(&mut g.g_game).usedown = false_0;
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
        if player.get(&g.g_game).powers[pw_invulnerability as i32 as usize]
            > 4 * 32
            || player.get(&g.g_game).powers[pw_invulnerability as i32 as usize]
                & 8
                != 0
        {
            player.get_mut(&mut g.g_game).fixedcolormap = INVERSECOLORMAP;
        } else {
            player.get_mut(&mut g.g_game).fixedcolormap = 0;
        }
    } else if player.get(&g.g_game).powers[pw_infrared as i32 as usize] != 0 {
        if player.get(&g.g_game).powers[pw_infrared as i32 as usize]
            > 4 * 32
            || player.get(&g.g_game).powers[pw_infrared as i32 as usize]
                & 8
                != 0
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
    pub onground: boolean,
}
impl PUserState {
    pub const fn new() -> Self {
        Self {
            onground: 0,
        }
    }
}
