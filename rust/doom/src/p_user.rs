use crate::types::MobjRef;
use crate::types::*;
use crate::src::m_fixed::{FixedMul};
use crate::src::p_map::{P_UseLines};
use crate::src::p_mobj::{P_SetMobjState};
use crate::src::p_pspr::{P_MovePsprites};
use crate::src::p_spec::{P_PlayerInSpecialSector};
use crate::src::r_main::{R_PointToAngle2};
use crate::src::game::{GameState};
#[no_mangle]
pub unsafe extern "C" fn P_Thrust(g: &mut GameState, 
    player: PlayerRef,
    mut angle: angle_t,
    mut move_0: fixed_t,
) {
    angle >>= ANGLETOFINESHIFT;
    g.p_tick.mobj_mut(player.get(&g.g_game).mo).momx += FixedMul(move_0, *g.tables.finecosine.offset(angle as isize));
    g.p_tick.mobj_mut(player.get(&g.g_game).mo).momy += FixedMul(move_0, g.tables.finesine[angle as usize]);
}
#[no_mangle]
pub unsafe extern "C" fn P_CalcHeight(g: &mut GameState, player: PlayerRef) {
    let mut angle: ::core::ffi::c_int = 0;
    let mut bob: fixed_t = 0;
    player.get_mut(&mut g.g_game).bob = FixedMul(g.p_tick.mobj(player.get(&g.g_game).mo).momx, g.p_tick.mobj(player.get(&g.g_game).mo).momx)
        + FixedMul(g.p_tick.mobj(player.get(&g.g_game).mo).momy, g.p_tick.mobj(player.get(&g.g_game).mo).momy);
    player.get_mut(&mut g.g_game).bob >>= 2 as ::core::ffi::c_int;
    if player.get(&g.g_game).bob > MAXBOB {
        player.get_mut(&mut g.g_game).bob = MAXBOB as fixed_t;
    }
    if player.get(&g.g_game).cheats & CF_NOMOMENTUM as ::core::ffi::c_int != 0 || g.p_user.onground == 0 {
        player.get_mut(&mut g.g_game).viewz = (g.p_tick.mobj(player.get(&g.g_game).mo).z as ::core::ffi::c_int + VIEWHEIGHT) as fixed_t;
        if player.get(&g.g_game).viewz
            > g.p_tick.mobj(player.get(&g.g_game).mo).ceilingz as ::core::ffi::c_int - 4 as ::core::ffi::c_int * FRACUNIT
        {
            player.get_mut(&mut g.g_game).viewz = (g.p_tick.mobj(player.get(&g.g_game).mo).ceilingz as ::core::ffi::c_int
                - 4 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
        }
        player.get_mut(&mut g.g_game).viewz = g.p_tick.mobj(player.get(&g.g_game).mo).z + player.get(&g.g_game).viewheight;
        return;
    }
    angle = FINEANGLES / 20 as ::core::ffi::c_int * g.p_tick.leveltime & FINEMASK;
    bob = FixedMul(player.get(&g.g_game).bob / 2 as fixed_t, g.tables.finesine[angle as usize]);
    if player.get(&g.g_game).playerstate as ::core::ffi::c_uint
        == PST_LIVE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        player.get_mut(&mut g.g_game).viewheight += player.get(&g.g_game).deltaviewheight;
        if player.get(&g.g_game).viewheight > VIEWHEIGHT {
            player.get_mut(&mut g.g_game).viewheight = VIEWHEIGHT as fixed_t;
            player.get_mut(&mut g.g_game).deltaviewheight = 0 as ::core::ffi::c_int as fixed_t;
        }
        if player.get(&g.g_game).viewheight < VIEWHEIGHT / 2 as ::core::ffi::c_int {
            player.get_mut(&mut g.g_game).viewheight = (VIEWHEIGHT / 2 as ::core::ffi::c_int) as fixed_t;
            if player.get(&g.g_game).deltaviewheight <= 0 as ::core::ffi::c_int {
                player.get_mut(&mut g.g_game).deltaviewheight = 1 as ::core::ffi::c_int as fixed_t;
            }
        }
        if player.get(&g.g_game).deltaviewheight != 0 {
            player.get_mut(&mut g.g_game).deltaviewheight += FRACUNIT / 4 as ::core::ffi::c_int;
            if player.get(&g.g_game).deltaviewheight == 0 {
                player.get_mut(&mut g.g_game).deltaviewheight = 1 as ::core::ffi::c_int as fixed_t;
            }
        }
    }
    player.get_mut(&mut g.g_game).viewz = g.p_tick.mobj(player.get(&g.g_game).mo).z + player.get(&g.g_game).viewheight + bob;
    if player.get(&g.g_game).viewz
        > g.p_tick.mobj(player.get(&g.g_game).mo).ceilingz as ::core::ffi::c_int - 4 as ::core::ffi::c_int * FRACUNIT
    {
        player.get_mut(&mut g.g_game).viewz = (g.p_tick.mobj(player.get(&g.g_game).mo).ceilingz as ::core::ffi::c_int
            - 4 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_MovePlayer(g: &mut GameState, player: PlayerRef) {
    let mut cmd: *mut ticcmd_t = ::core::ptr::null_mut::<ticcmd_t>();
    cmd = &raw mut player.get_mut(&mut g.g_game).cmd;
    g.p_tick.mobj_mut(player.get(&g.g_game).mo).angle = g.p_tick.mobj(player.get(&g.g_game).mo).angle.wrapping_add(
        (((*cmd).angleturn as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as angle_t,
    );
    g.p_user.onground = (g.p_tick.mobj(player.get(&g.g_game).mo).z <= g.p_tick.mobj(player.get(&g.g_game).mo).floorz) as ::core::ffi::c_int as boolean;
    if (*cmd).forwardmove as ::core::ffi::c_int != 0 && g.p_user.onground != 0 {
        P_Thrust(g, 
            player,
            g.p_tick.mobj(player.get(&g.g_game).mo).angle,
            (*cmd).forwardmove as fixed_t * 2048 as fixed_t,
        );
    }
    if (*cmd).sidemove as ::core::ffi::c_int != 0 && g.p_user.onground != 0 {
        P_Thrust(g, 
            player,
            g.p_tick.mobj(player.get(&g.g_game).mo).angle.wrapping_sub(ANG90 as angle_t),
            (*cmd).sidemove as fixed_t * 2048 as fixed_t,
        );
    }
    if ((*cmd).forwardmove as ::core::ffi::c_int != 0 || (*cmd).sidemove as ::core::ffi::c_int != 0)
        && g.p_tick.mobj(player.get(&g.g_game).mo).state.ptr(&g.info)
            == (&raw mut g.info.states as *mut state_t).offset(S_PLAY as ::core::ffi::c_int as isize)
                as *mut state_t
    {
        P_SetMobjState(g, player.get(&g.g_game).mo, S_PLAY_RUN1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_DeathThink(g: &mut GameState, player: PlayerRef) {
    let mut angle: angle_t = 0;
    let mut delta: angle_t = 0;
    P_MovePsprites(g, player);
    if player.get(&g.g_game).viewheight > 6 as ::core::ffi::c_int * FRACUNIT {
        player.get_mut(&mut g.g_game).viewheight -= FRACUNIT;
    }
    if player.get(&g.g_game).viewheight < 6 as ::core::ffi::c_int * FRACUNIT {
        player.get_mut(&mut g.g_game).viewheight = (6 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    }
    player.get_mut(&mut g.g_game).deltaviewheight = 0 as ::core::ffi::c_int as fixed_t;
    g.p_user.onground = (g.p_tick.mobj(player.get(&g.g_game).mo).z <= g.p_tick.mobj(player.get(&g.g_game).mo).floorz) as ::core::ffi::c_int as boolean;
    P_CalcHeight(g, player);
    if !!g.p_tick.alive(player.get(&g.g_game).attacker) && player.get(&g.g_game).attacker.ptr(&g.p_tick) != player.get(&g.g_game).mo.ptr(&g.p_tick) {
        angle = R_PointToAngle2(g, 
            g.p_tick.mobj(player.get(&g.g_game).mo).x,
            g.p_tick.mobj(player.get(&g.g_game).mo).y,
            g.p_tick.mobj(player.get(&g.g_game).attacker).x,
            g.p_tick.mobj(player.get(&g.g_game).attacker).y,
        );
        delta = angle.wrapping_sub(g.p_tick.mobj(player.get(&g.g_game).mo).angle);
        if delta < ANG5 as angle_t || delta > -ANG5 as ::core::ffi::c_uint {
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
    if player.get(&g.g_game).cmd.buttons as ::core::ffi::c_int & BT_USE as ::core::ffi::c_int != 0 {
        player.get_mut(&mut g.g_game).playerstate = PST_REBORN;
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_PlayerThink(g: &mut GameState, player: PlayerRef) {
    let mut cmd: *mut ticcmd_t = ::core::ptr::null_mut::<ticcmd_t>();
    let mut newweapon: weapontype_t = wp_fist;
    if player.get(&g.g_game).cheats & CF_NOCLIP as ::core::ffi::c_int != 0 {
        g.p_tick.mobj_mut(player.get(&g.g_game).mo).flags |= MF_NOCLIP as ::core::ffi::c_int;
    } else {
        g.p_tick.mobj_mut(player.get(&g.g_game).mo).flags &= !(MF_NOCLIP as ::core::ffi::c_int);
    }
    cmd = &raw mut player.get_mut(&mut g.g_game).cmd;
    if g.p_tick.mobj(player.get(&g.g_game).mo).flags & MF_JUSTATTACKED as ::core::ffi::c_int != 0 {
        (*cmd).angleturn = 0 as ::core::ffi::c_short;
        (*cmd).forwardmove =
            (0xc800 as ::core::ffi::c_int / 512 as ::core::ffi::c_int) as ::core::ffi::c_schar;
        (*cmd).sidemove = 0 as ::core::ffi::c_schar;
        g.p_tick.mobj_mut(player.get(&g.g_game).mo).flags &= !(MF_JUSTATTACKED as ::core::ffi::c_int);
    }
    if player.get(&g.g_game).playerstate as ::core::ffi::c_uint
        == PST_DEAD as ::core::ffi::c_int as ::core::ffi::c_uint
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
    if (*(*g.p_tick.mobj(player.get(&g.g_game).mo).subsector.ptr(&g.p_setup)).sector.ptr(&g.p_setup)).special != 0 {
        P_PlayerInSpecialSector(g, player);
    }
    if (*cmd).buttons as ::core::ffi::c_int & BT_SPECIAL as ::core::ffi::c_int != 0 {
        (*cmd).buttons = 0 as byte;
    }
    if (*cmd).buttons as ::core::ffi::c_int & BT_CHANGE as ::core::ffi::c_int != 0 {
        newweapon = (((*cmd).buttons as ::core::ffi::c_int & BT_WEAPONMASK as ::core::ffi::c_int)
            >> BT_WEAPONSHIFT as ::core::ffi::c_int) as weapontype_t;
        if newweapon as ::core::ffi::c_uint == wp_fist as ::core::ffi::c_int as ::core::ffi::c_uint
            && player.get(&g.g_game).weaponowned[wp_chainsaw as ::core::ffi::c_int as usize] != 0
            && !(player.get(&g.g_game).readyweapon as ::core::ffi::c_uint
                == wp_chainsaw as ::core::ffi::c_int as ::core::ffi::c_uint
                && player.get(&g.g_game).powers[pw_strength as ::core::ffi::c_int as usize] != 0)
        {
            newweapon = wp_chainsaw;
        }
        if g.doomstat.gamemode as ::core::ffi::c_uint
            == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
            && newweapon as ::core::ffi::c_uint
                == wp_shotgun as ::core::ffi::c_int as ::core::ffi::c_uint
            && player.get(&g.g_game).weaponowned[wp_supershotgun as ::core::ffi::c_int as usize] != 0
            && player.get(&g.g_game).readyweapon as ::core::ffi::c_uint
                != wp_supershotgun as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            newweapon = wp_supershotgun;
        }
        if player.get(&g.g_game).weaponowned[newweapon as usize] != 0
            && newweapon as ::core::ffi::c_uint != player.get(&g.g_game).readyweapon as ::core::ffi::c_uint
        {
            if newweapon as ::core::ffi::c_uint
                != wp_plasma as ::core::ffi::c_int as ::core::ffi::c_uint
                && newweapon as ::core::ffi::c_uint
                    != wp_bfg as ::core::ffi::c_int as ::core::ffi::c_uint
                || g.doomstat.gamemode as ::core::ffi::c_uint
                    != shareware as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                player.get_mut(&mut g.g_game).pendingweapon = newweapon;
            }
        }
    }
    if (*cmd).buttons as ::core::ffi::c_int & BT_USE as ::core::ffi::c_int != 0 {
        if player.get(&g.g_game).usedown == 0 {
            P_UseLines(g, player);
            player.get_mut(&mut g.g_game).usedown = true_0;
        }
    } else {
        player.get_mut(&mut g.g_game).usedown = false_0;
    }
    P_MovePsprites(g, player);
    if player.get(&g.g_game).powers[pw_strength as ::core::ffi::c_int as usize] != 0 {
        player.get_mut(&mut g.g_game).powers[pw_strength as ::core::ffi::c_int as usize] += 1;
    }
    if player.get(&g.g_game).powers[pw_invulnerability as ::core::ffi::c_int as usize] != 0 {
        player.get_mut(&mut g.g_game).powers[pw_invulnerability as ::core::ffi::c_int as usize] -= 1;
    }
    if player.get(&g.g_game).powers[pw_invisibility as ::core::ffi::c_int as usize] != 0 {
        player.get_mut(&mut g.g_game).powers[pw_invisibility as ::core::ffi::c_int as usize] -= 1;
        if player.get(&g.g_game).powers[pw_invisibility as ::core::ffi::c_int as usize] == 0 {
            g.p_tick.mobj_mut(player.get(&g.g_game).mo).flags &= !(MF_SHADOW as ::core::ffi::c_int);
        }
    }
    if player.get(&g.g_game).powers[pw_infrared as ::core::ffi::c_int as usize] != 0 {
        player.get_mut(&mut g.g_game).powers[pw_infrared as ::core::ffi::c_int as usize] -= 1;
    }
    if player.get(&g.g_game).powers[pw_ironfeet as ::core::ffi::c_int as usize] != 0 {
        player.get_mut(&mut g.g_game).powers[pw_ironfeet as ::core::ffi::c_int as usize] -= 1;
    }
    if player.get(&g.g_game).damagecount != 0 {
        player.get_mut(&mut g.g_game).damagecount -= 1;
    }
    if player.get(&g.g_game).bonuscount != 0 {
        player.get_mut(&mut g.g_game).bonuscount -= 1;
    }
    if player.get(&g.g_game).powers[pw_invulnerability as ::core::ffi::c_int as usize] != 0 {
        if player.get(&g.g_game).powers[pw_invulnerability as ::core::ffi::c_int as usize]
            > 4 as ::core::ffi::c_int * 32 as ::core::ffi::c_int
            || player.get(&g.g_game).powers[pw_invulnerability as ::core::ffi::c_int as usize]
                & 8 as ::core::ffi::c_int
                != 0
        {
            player.get_mut(&mut g.g_game).fixedcolormap = INVERSECOLORMAP;
        } else {
            player.get_mut(&mut g.g_game).fixedcolormap = 0 as ::core::ffi::c_int;
        }
    } else if player.get(&g.g_game).powers[pw_infrared as ::core::ffi::c_int as usize] != 0 {
        if player.get(&g.g_game).powers[pw_infrared as ::core::ffi::c_int as usize]
            > 4 as ::core::ffi::c_int * 32 as ::core::ffi::c_int
            || player.get(&g.g_game).powers[pw_infrared as ::core::ffi::c_int as usize]
                & 8 as ::core::ffi::c_int
                != 0
        {
            player.get_mut(&mut g.g_game).fixedcolormap = 1 as ::core::ffi::c_int;
        } else {
            player.get_mut(&mut g.g_game).fixedcolormap = 0 as ::core::ffi::c_int;
        }
    } else {
        player.get_mut(&mut g.g_game).fixedcolormap = 0 as ::core::ffi::c_int;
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
