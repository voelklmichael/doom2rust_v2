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
    mut player: *mut player_t,
    mut angle: angle_t,
    mut move_0: fixed_t,
) {
    angle >>= ANGLETOFINESHIFT;
    (*(*player).mo.ptr(&g.p_tick)).momx += FixedMul(move_0, *g.tables.finecosine.offset(angle as isize));
    (*(*player).mo.ptr(&g.p_tick)).momy += FixedMul(move_0, g.tables.finesine[angle as usize]);
}
#[no_mangle]
pub unsafe extern "C" fn P_CalcHeight(g: &mut GameState, mut player: *mut player_t) {
    let mut angle: ::core::ffi::c_int = 0;
    let mut bob: fixed_t = 0;
    (*player).bob = FixedMul((*(*player).mo.ptr(&g.p_tick)).momx, (*(*player).mo.ptr(&g.p_tick)).momx)
        + FixedMul((*(*player).mo.ptr(&g.p_tick)).momy, (*(*player).mo.ptr(&g.p_tick)).momy);
    (*player).bob >>= 2 as ::core::ffi::c_int;
    if (*player).bob > MAXBOB {
        (*player).bob = MAXBOB as fixed_t;
    }
    if (*player).cheats & CF_NOMOMENTUM as ::core::ffi::c_int != 0 || g.p_user.onground == 0 {
        (*player).viewz = ((*(*player).mo.ptr(&g.p_tick)).z as ::core::ffi::c_int + VIEWHEIGHT) as fixed_t;
        if (*player).viewz
            > (*(*player).mo.ptr(&g.p_tick)).ceilingz as ::core::ffi::c_int - 4 as ::core::ffi::c_int * FRACUNIT
        {
            (*player).viewz = ((*(*player).mo.ptr(&g.p_tick)).ceilingz as ::core::ffi::c_int
                - 4 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
        }
        (*player).viewz = (*(*player).mo.ptr(&g.p_tick)).z + (*player).viewheight;
        return;
    }
    angle = FINEANGLES / 20 as ::core::ffi::c_int * g.p_tick.leveltime & FINEMASK;
    bob = FixedMul((*player).bob / 2 as fixed_t, g.tables.finesine[angle as usize]);
    if (*player).playerstate as ::core::ffi::c_uint
        == PST_LIVE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*player).viewheight += (*player).deltaviewheight;
        if (*player).viewheight > VIEWHEIGHT {
            (*player).viewheight = VIEWHEIGHT as fixed_t;
            (*player).deltaviewheight = 0 as ::core::ffi::c_int as fixed_t;
        }
        if (*player).viewheight < VIEWHEIGHT / 2 as ::core::ffi::c_int {
            (*player).viewheight = (VIEWHEIGHT / 2 as ::core::ffi::c_int) as fixed_t;
            if (*player).deltaviewheight <= 0 as ::core::ffi::c_int {
                (*player).deltaviewheight = 1 as ::core::ffi::c_int as fixed_t;
            }
        }
        if (*player).deltaviewheight != 0 {
            (*player).deltaviewheight += FRACUNIT / 4 as ::core::ffi::c_int;
            if (*player).deltaviewheight == 0 {
                (*player).deltaviewheight = 1 as ::core::ffi::c_int as fixed_t;
            }
        }
    }
    (*player).viewz = (*(*player).mo.ptr(&g.p_tick)).z + (*player).viewheight + bob;
    if (*player).viewz
        > (*(*player).mo.ptr(&g.p_tick)).ceilingz as ::core::ffi::c_int - 4 as ::core::ffi::c_int * FRACUNIT
    {
        (*player).viewz = ((*(*player).mo.ptr(&g.p_tick)).ceilingz as ::core::ffi::c_int
            - 4 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_MovePlayer(g: &mut GameState, mut player: *mut player_t) {
    let mut cmd: *mut ticcmd_t = ::core::ptr::null_mut::<ticcmd_t>();
    cmd = &raw mut (*player).cmd;
    (*(*player).mo.ptr(&g.p_tick)).angle = (*(*player).mo.ptr(&g.p_tick)).angle.wrapping_add(
        (((*cmd).angleturn as ::core::ffi::c_int) << 16 as ::core::ffi::c_int) as angle_t,
    );
    g.p_user.onground = ((*(*player).mo.ptr(&g.p_tick)).z <= (*(*player).mo.ptr(&g.p_tick)).floorz) as ::core::ffi::c_int as boolean;
    if (*cmd).forwardmove as ::core::ffi::c_int != 0 && g.p_user.onground != 0 {
        P_Thrust(g, 
            player,
            (*(*player).mo.ptr(&g.p_tick)).angle,
            (*cmd).forwardmove as fixed_t * 2048 as fixed_t,
        );
    }
    if (*cmd).sidemove as ::core::ffi::c_int != 0 && g.p_user.onground != 0 {
        P_Thrust(g, 
            player,
            (*(*player).mo.ptr(&g.p_tick)).angle.wrapping_sub(ANG90 as angle_t),
            (*cmd).sidemove as fixed_t * 2048 as fixed_t,
        );
    }
    if ((*cmd).forwardmove as ::core::ffi::c_int != 0 || (*cmd).sidemove as ::core::ffi::c_int != 0)
        && (*(*player).mo.ptr(&g.p_tick)).state.ptr(&g.info)
            == (&raw mut g.info.states as *mut state_t).offset(S_PLAY as ::core::ffi::c_int as isize)
                as *mut state_t
    {
        P_SetMobjState(g, MobjRef::of((*player).mo.ptr(&g.p_tick)), S_PLAY_RUN1);
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_DeathThink(g: &mut GameState, mut player: *mut player_t) {
    let mut angle: angle_t = 0;
    let mut delta: angle_t = 0;
    P_MovePsprites(g, player);
    if (*player).viewheight > 6 as ::core::ffi::c_int * FRACUNIT {
        (*player).viewheight -= FRACUNIT;
    }
    if (*player).viewheight < 6 as ::core::ffi::c_int * FRACUNIT {
        (*player).viewheight = (6 as ::core::ffi::c_int * FRACUNIT) as fixed_t;
    }
    (*player).deltaviewheight = 0 as ::core::ffi::c_int as fixed_t;
    g.p_user.onground = ((*(*player).mo.ptr(&g.p_tick)).z <= (*(*player).mo.ptr(&g.p_tick)).floorz) as ::core::ffi::c_int as boolean;
    P_CalcHeight(g, player);
    if !(*player).attacker.ptr(&g.p_tick).is_null() && (*player).attacker.ptr(&g.p_tick) != (*player).mo.ptr(&g.p_tick) {
        angle = R_PointToAngle2(g, 
            (*(*player).mo.ptr(&g.p_tick)).x,
            (*(*player).mo.ptr(&g.p_tick)).y,
            (*(*player).attacker.ptr(&g.p_tick)).x,
            (*(*player).attacker.ptr(&g.p_tick)).y,
        );
        delta = angle.wrapping_sub((*(*player).mo.ptr(&g.p_tick)).angle);
        if delta < ANG5 as angle_t || delta > -ANG5 as ::core::ffi::c_uint {
            (*(*player).mo.ptr(&g.p_tick)).angle = angle;
            if (*player).damagecount != 0 {
                (*player).damagecount -= 1;
            }
        } else if delta < ANG180 {
            (*(*player).mo.ptr(&g.p_tick)).angle = (*(*player).mo.ptr(&g.p_tick)).angle.wrapping_add(ANG5 as angle_t);
        } else {
            (*(*player).mo.ptr(&g.p_tick)).angle = (*(*player).mo.ptr(&g.p_tick)).angle.wrapping_sub(ANG5 as angle_t);
        }
    } else if (*player).damagecount != 0 {
        (*player).damagecount -= 1;
    }
    if (*player).cmd.buttons as ::core::ffi::c_int & BT_USE as ::core::ffi::c_int != 0 {
        (*player).playerstate = PST_REBORN;
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_PlayerThink(g: &mut GameState, mut player: *mut player_t) {
    let mut cmd: *mut ticcmd_t = ::core::ptr::null_mut::<ticcmd_t>();
    let mut newweapon: weapontype_t = wp_fist;
    if (*player).cheats & CF_NOCLIP as ::core::ffi::c_int != 0 {
        (*(*player).mo.ptr(&g.p_tick)).flags |= MF_NOCLIP as ::core::ffi::c_int;
    } else {
        (*(*player).mo.ptr(&g.p_tick)).flags &= !(MF_NOCLIP as ::core::ffi::c_int);
    }
    cmd = &raw mut (*player).cmd;
    if (*(*player).mo.ptr(&g.p_tick)).flags & MF_JUSTATTACKED as ::core::ffi::c_int != 0 {
        (*cmd).angleturn = 0 as ::core::ffi::c_short;
        (*cmd).forwardmove =
            (0xc800 as ::core::ffi::c_int / 512 as ::core::ffi::c_int) as ::core::ffi::c_schar;
        (*cmd).sidemove = 0 as ::core::ffi::c_schar;
        (*(*player).mo.ptr(&g.p_tick)).flags &= !(MF_JUSTATTACKED as ::core::ffi::c_int);
    }
    if (*player).playerstate as ::core::ffi::c_uint
        == PST_DEAD as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        P_DeathThink(g, player);
        return;
    }
    if (*(*player).mo.ptr(&g.p_tick)).reactiontime != 0 {
        (*(*player).mo.ptr(&g.p_tick)).reactiontime -= 1;
    } else {
        P_MovePlayer(g, player);
    }
    P_CalcHeight(g, player);
    if (*(*(*(*player).mo.ptr(&g.p_tick)).subsector.ptr(&g.p_setup)).sector.ptr(&g.p_setup)).special != 0 {
        P_PlayerInSpecialSector(g, player);
    }
    if (*cmd).buttons as ::core::ffi::c_int & BT_SPECIAL as ::core::ffi::c_int != 0 {
        (*cmd).buttons = 0 as byte;
    }
    if (*cmd).buttons as ::core::ffi::c_int & BT_CHANGE as ::core::ffi::c_int != 0 {
        newweapon = (((*cmd).buttons as ::core::ffi::c_int & BT_WEAPONMASK as ::core::ffi::c_int)
            >> BT_WEAPONSHIFT as ::core::ffi::c_int) as weapontype_t;
        if newweapon as ::core::ffi::c_uint == wp_fist as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*player).weaponowned[wp_chainsaw as ::core::ffi::c_int as usize] != 0
            && !((*player).readyweapon as ::core::ffi::c_uint
                == wp_chainsaw as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*player).powers[pw_strength as ::core::ffi::c_int as usize] != 0)
        {
            newweapon = wp_chainsaw;
        }
        if g.doomstat.gamemode as ::core::ffi::c_uint
            == commercial as ::core::ffi::c_int as ::core::ffi::c_uint
            && newweapon as ::core::ffi::c_uint
                == wp_shotgun as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*player).weaponowned[wp_supershotgun as ::core::ffi::c_int as usize] != 0
            && (*player).readyweapon as ::core::ffi::c_uint
                != wp_supershotgun as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            newweapon = wp_supershotgun;
        }
        if (*player).weaponowned[newweapon as usize] != 0
            && newweapon as ::core::ffi::c_uint != (*player).readyweapon as ::core::ffi::c_uint
        {
            if newweapon as ::core::ffi::c_uint
                != wp_plasma as ::core::ffi::c_int as ::core::ffi::c_uint
                && newweapon as ::core::ffi::c_uint
                    != wp_bfg as ::core::ffi::c_int as ::core::ffi::c_uint
                || g.doomstat.gamemode as ::core::ffi::c_uint
                    != shareware as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                (*player).pendingweapon = newweapon;
            }
        }
    }
    if (*cmd).buttons as ::core::ffi::c_int & BT_USE as ::core::ffi::c_int != 0 {
        if (*player).usedown == 0 {
            P_UseLines(g, player);
            (*player).usedown = true_0;
        }
    } else {
        (*player).usedown = false_0;
    }
    P_MovePsprites(g, player);
    if (*player).powers[pw_strength as ::core::ffi::c_int as usize] != 0 {
        (*player).powers[pw_strength as ::core::ffi::c_int as usize] += 1;
    }
    if (*player).powers[pw_invulnerability as ::core::ffi::c_int as usize] != 0 {
        (*player).powers[pw_invulnerability as ::core::ffi::c_int as usize] -= 1;
    }
    if (*player).powers[pw_invisibility as ::core::ffi::c_int as usize] != 0 {
        (*player).powers[pw_invisibility as ::core::ffi::c_int as usize] -= 1;
        if (*player).powers[pw_invisibility as ::core::ffi::c_int as usize] == 0 {
            (*(*player).mo.ptr(&g.p_tick)).flags &= !(MF_SHADOW as ::core::ffi::c_int);
        }
    }
    if (*player).powers[pw_infrared as ::core::ffi::c_int as usize] != 0 {
        (*player).powers[pw_infrared as ::core::ffi::c_int as usize] -= 1;
    }
    if (*player).powers[pw_ironfeet as ::core::ffi::c_int as usize] != 0 {
        (*player).powers[pw_ironfeet as ::core::ffi::c_int as usize] -= 1;
    }
    if (*player).damagecount != 0 {
        (*player).damagecount -= 1;
    }
    if (*player).bonuscount != 0 {
        (*player).bonuscount -= 1;
    }
    if (*player).powers[pw_invulnerability as ::core::ffi::c_int as usize] != 0 {
        if (*player).powers[pw_invulnerability as ::core::ffi::c_int as usize]
            > 4 as ::core::ffi::c_int * 32 as ::core::ffi::c_int
            || (*player).powers[pw_invulnerability as ::core::ffi::c_int as usize]
                & 8 as ::core::ffi::c_int
                != 0
        {
            (*player).fixedcolormap = INVERSECOLORMAP;
        } else {
            (*player).fixedcolormap = 0 as ::core::ffi::c_int;
        }
    } else if (*player).powers[pw_infrared as ::core::ffi::c_int as usize] != 0 {
        if (*player).powers[pw_infrared as ::core::ffi::c_int as usize]
            > 4 as ::core::ffi::c_int * 32 as ::core::ffi::c_int
            || (*player).powers[pw_infrared as ::core::ffi::c_int as usize]
                & 8 as ::core::ffi::c_int
                != 0
        {
            (*player).fixedcolormap = 1 as ::core::ffi::c_int;
        } else {
            (*player).fixedcolormap = 0 as ::core::ffi::c_int;
        }
    } else {
        (*player).fixedcolormap = 0 as ::core::ffi::c_int;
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
