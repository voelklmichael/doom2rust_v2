use crate::types::MobjRef;
use crate::types::*;
use crate::src::am_map::{AM_Stop};
use crate::src::i_system::{I_Error, I_Tactile};
use crate::src::m_fixed::{FixedMul};
use crate::src::m_random::{P_Random};
use crate::src::p_mobj::{P_RemoveMobj, P_SetMobjState, P_SpawnMobj};
use crate::src::p_pspr::{P_DropWeapon};
use crate::src::r_main::{R_PointToAngle2};
use crate::src::s_sound::{SoundOrigin, S_StartSound};
use crate::src::game::{GameState};
#[no_mangle]
pub unsafe extern "C" fn P_GiveAmmo(g: &mut GameState, 
    player: PlayerRef,
    mut ammo: ammotype_t,
    mut num: ::core::ffi::c_int,
) -> boolean {
    let mut oldammo: ::core::ffi::c_int = 0;
    if ammo as ::core::ffi::c_uint == am_noammo as ::core::ffi::c_int as ::core::ffi::c_uint {
        return false_0 as boolean;
    }
    if ammo as ::core::ffi::c_uint > NUMAMMO as ::core::ffi::c_int as ::core::ffi::c_uint {
        I_Error(g, &::std::format!("P_GiveAmmo: bad type {}", ammo as ::core::ffi::c_uint));
    }
    if player.get(&g.g_game).ammo[ammo as usize] == player.get(&g.g_game).maxammo[ammo as usize] {
        return false_0 as boolean;
    }
    if num != 0 {
        num *= g.p_inter.clipammo[ammo as usize];
    } else {
        num = g.p_inter.clipammo[ammo as usize] / 2 as ::core::ffi::c_int;
    }
    if g.g_game.gameskill as ::core::ffi::c_int == sk_baby as ::core::ffi::c_int
        || g.g_game.gameskill as ::core::ffi::c_int == sk_nightmare as ::core::ffi::c_int
    {
        num <<= 1 as ::core::ffi::c_int;
    }
    oldammo = player.get(&g.g_game).ammo[ammo as usize];
    player.get_mut(&mut g.g_game).ammo[ammo as usize] += num;
    if player.get(&g.g_game).ammo[ammo as usize] > player.get(&g.g_game).maxammo[ammo as usize] {
        player.get_mut(&mut g.g_game).ammo[ammo as usize] = player.get(&g.g_game).maxammo[ammo as usize];
    }
    if oldammo != 0 {
        return true_0 as boolean;
    }
    match ammo as ::core::ffi::c_uint {
        0 => {
            if player.get(&g.g_game).readyweapon as ::core::ffi::c_uint
                == wp_fist as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if player.get(&g.g_game).weaponowned[wp_chaingun as ::core::ffi::c_int as usize] != 0 {
                    player.get_mut(&mut g.g_game).pendingweapon = wp_chaingun;
                } else {
                    player.get_mut(&mut g.g_game).pendingweapon = wp_pistol;
                }
            }
        }
        1 => {
            if player.get(&g.g_game).readyweapon as ::core::ffi::c_uint
                == wp_fist as ::core::ffi::c_int as ::core::ffi::c_uint
                || player.get(&g.g_game).readyweapon as ::core::ffi::c_uint
                    == wp_pistol as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if player.get(&g.g_game).weaponowned[wp_shotgun as ::core::ffi::c_int as usize] != 0 {
                    player.get_mut(&mut g.g_game).pendingweapon = wp_shotgun;
                }
            }
        }
        2 => {
            if player.get(&g.g_game).readyweapon as ::core::ffi::c_uint
                == wp_fist as ::core::ffi::c_int as ::core::ffi::c_uint
                || player.get(&g.g_game).readyweapon as ::core::ffi::c_uint
                    == wp_pistol as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if player.get(&g.g_game).weaponowned[wp_plasma as ::core::ffi::c_int as usize] != 0 {
                    player.get_mut(&mut g.g_game).pendingweapon = wp_plasma;
                }
            }
        }
        3 => {
            if player.get(&g.g_game).readyweapon as ::core::ffi::c_uint
                == wp_fist as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if player.get(&g.g_game).weaponowned[wp_missile as ::core::ffi::c_int as usize] != 0 {
                    player.get_mut(&mut g.g_game).pendingweapon = wp_missile;
                }
            }
        }
        _ => {}
    }
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_GiveWeapon(g: &mut GameState, 
    player: PlayerRef,
    mut weapon: weapontype_t,
    mut dropped: boolean,
) -> boolean {
    let mut gaveammo: boolean = 0;
    let mut gaveweapon: boolean = 0;
    if g.g_game.netgame != 0 && g.g_game.deathmatch != 2 as ::core::ffi::c_int && dropped == 0 {
        if player.get(&g.g_game).weaponowned[weapon as usize] != 0 {
            return false_0 as boolean;
        }
        player.get_mut(&mut g.g_game).bonuscount += BONUSADD;
        player.get_mut(&mut g.g_game).weaponowned[weapon as usize] = true_0 as boolean;
        if g.g_game.deathmatch != 0 {
            { let __a1 = g.d_items.weaponinfo[weapon as usize].ammo; P_GiveAmmo(g, player, __a1, 5 as ::core::ffi::c_int); };
        } else {
            { let __a1 = g.d_items.weaponinfo[weapon as usize].ammo; P_GiveAmmo(g, player, __a1, 2 as ::core::ffi::c_int); };
        }
        player.get_mut(&mut g.g_game).pendingweapon = weapon;
        if player
            == PlayerRef::from_index(g.g_game.consoleplayer as i64)
        {
            S_StartSound(g, SoundOrigin::None, sfx_wpnup as ::core::ffi::c_int);
        }
        return false_0 as boolean;
    }
    if g.d_items.weaponinfo[weapon as usize].ammo as ::core::ffi::c_uint
        != am_noammo as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if dropped != 0 {
            gaveammo = { let __a1 = g.d_items.weaponinfo[weapon as usize].ammo; P_GiveAmmo(g, player, __a1, 1 as ::core::ffi::c_int) };
        } else {
            gaveammo = { let __a1 = g.d_items.weaponinfo[weapon as usize].ammo; P_GiveAmmo(g, player, __a1, 2 as ::core::ffi::c_int) };
        }
    } else {
        gaveammo = false_0 as boolean;
    }
    if player.get(&g.g_game).weaponowned[weapon as usize] != 0 {
        gaveweapon = false_0 as boolean;
    } else {
        gaveweapon = true_0 as boolean;
        player.get_mut(&mut g.g_game).weaponowned[weapon as usize] = true_0 as boolean;
        player.get_mut(&mut g.g_game).pendingweapon = weapon;
    }
    return (gaveweapon != 0 || gaveammo != 0) as ::core::ffi::c_int as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_GiveBody(g: &mut GameState,
    player: PlayerRef,
    mut num: ::core::ffi::c_int,
) -> boolean {
    if player.get(&g.g_game).health >= MAXHEALTH {
        return false_0 as boolean;
    }
    player.get_mut(&mut g.g_game).health += num;
    if player.get(&g.g_game).health > MAXHEALTH {
        player.get_mut(&mut g.g_game).health = MAXHEALTH;
    }
    g.p_tick.mobj_mut(player.get(&g.g_game).mo).health = player.get(&g.g_game).health;
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_GiveArmor(g: &mut GameState,
    player: PlayerRef,
    mut armortype: ::core::ffi::c_int,
) -> boolean {
    let mut hits: ::core::ffi::c_int = 0;
    hits = armortype * 100 as ::core::ffi::c_int;
    if player.get(&g.g_game).armorpoints >= hits {
        return false_0 as boolean;
    }
    player.get_mut(&mut g.g_game).armortype = armortype;
    player.get_mut(&mut g.g_game).armorpoints = hits;
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_GiveCard(g: &mut GameState, player: PlayerRef, mut card: card_t) {
    if player.get(&g.g_game).cards[card as usize] != 0 {
        return;
    }
    player.get_mut(&mut g.g_game).bonuscount = BONUSADD;
    player.get_mut(&mut g.g_game).cards[card as usize] = 1 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_GivePower(g: &mut GameState,
    player: PlayerRef,
    mut power: ::core::ffi::c_int,
) -> boolean {
    if power == pw_invulnerability as ::core::ffi::c_int {
        player.get_mut(&mut g.g_game).powers[power as usize] = INVULNTICS as ::core::ffi::c_int;
        return true_0 as boolean;
    }
    if power == pw_invisibility as ::core::ffi::c_int {
        player.get_mut(&mut g.g_game).powers[power as usize] = INVISTICS as ::core::ffi::c_int;
        g.p_tick.mobj_mut(player.get(&g.g_game).mo).flags |= MF_SHADOW as ::core::ffi::c_int;
        return true_0 as boolean;
    }
    if power == pw_infrared as ::core::ffi::c_int {
        player.get_mut(&mut g.g_game).powers[power as usize] = INFRATICS as ::core::ffi::c_int;
        return true_0 as boolean;
    }
    if power == pw_ironfeet as ::core::ffi::c_int {
        player.get_mut(&mut g.g_game).powers[power as usize] = IRONTICS as ::core::ffi::c_int;
        return true_0 as boolean;
    }
    if power == pw_strength as ::core::ffi::c_int {
        P_GiveBody(g, player, 100 as ::core::ffi::c_int);
        player.get_mut(&mut g.g_game).powers[power as usize] = 1 as ::core::ffi::c_int;
        return true_0 as boolean;
    }
    if player.get(&g.g_game).powers[power as usize] != 0 {
        return false_0 as boolean;
    }
    player.get_mut(&mut g.g_game).powers[power as usize] = 1 as ::core::ffi::c_int;
    return true_0 as boolean;
}
#[no_mangle]
pub unsafe extern "C" fn P_TouchSpecialThing(g: &mut GameState, special: MobjRef, toucher: MobjRef) {
    let mut player: PlayerRef = PlayerRef::NONE;
    let mut i: ::core::ffi::c_int = 0;
    let mut delta: fixed_t = 0;
    let mut sound: ::core::ffi::c_int = 0;
    delta = g.p_tick.mobj(special).z - g.p_tick.mobj(toucher).z;
    if delta > g.p_tick.mobj(toucher).height || delta < -(8 as ::core::ffi::c_int) * FRACUNIT {
        return;
    }
    sound = sfx_itemup as ::core::ffi::c_int;
    player = g.p_tick.mobj(toucher).player;
    if g.p_tick.mobj(toucher).health <= 0 as ::core::ffi::c_int {
        return;
    }
    match g.p_tick.mobj(special).sprite as ::core::ffi::c_uint {
        55 => {
            if P_GiveArmor(g, player, deh_green_armor_class) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Picked up the armor.");
        }
        56 => {
            if P_GiveArmor(g, player, deh_blue_armor_class) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Picked up the MegaArmor!");
        }
        60 => {
            player.get_mut(&mut g.g_game).health += 1;
            if player.get(&g.g_game).health > deh_max_health {
                player.get_mut(&mut g.g_game).health = deh_max_health;
            }
            g.p_tick.mobj_mut(player.get(&g.g_game).mo).health = player.get(&g.g_game).health;
            player.get_mut(&mut g.g_game).message = Some("Picked up a health bonus.");
        }
        61 => {
            player.get_mut(&mut g.g_game).armorpoints += 1;
            if player.get(&g.g_game).armorpoints > deh_max_armor {
                player.get_mut(&mut g.g_game).armorpoints = deh_max_armor;
            }
            if player.get(&g.g_game).armortype == 0 {
                player.get_mut(&mut g.g_game).armortype = 1 as ::core::ffi::c_int;
            }
            player.get_mut(&mut g.g_game).message = Some("Picked up an armor bonus.");
        }
        70 => {
            player.get_mut(&mut g.g_game).health += deh_soulsphere_health;
            if player.get(&g.g_game).health > deh_max_soulsphere {
                player.get_mut(&mut g.g_game).health = deh_max_soulsphere;
            }
            g.p_tick.mobj_mut(player.get(&g.g_game).mo).health = player.get(&g.g_game).health;
            player.get_mut(&mut g.g_game).message = Some("Supercharge!");
            sound = sfx_getpow as ::core::ffi::c_int;
        }
        74 => {
            if g.doomstat.gamemode as ::core::ffi::c_uint
                != commercial as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                return;
            }
            player.get_mut(&mut g.g_game).health = deh_megasphere_health;
            g.p_tick.mobj_mut(player.get(&g.g_game).mo).health = player.get(&g.g_game).health;
            P_GiveArmor(g, player, 2 as ::core::ffi::c_int);
            player.get_mut(&mut g.g_game).message = Some("MegaSphere!");
            sound = sfx_getpow as ::core::ffi::c_int;
        }
        62 => {
            if player.get(&g.g_game).cards[it_bluecard as ::core::ffi::c_int as usize] == 0 {
                player.get_mut(&mut g.g_game).message = Some("Picked up a blue keycard.");
            }
            P_GiveCard(g, player, it_bluecard);
            if !(g.g_game.netgame == 0) {
                return;
            }
        }
        64 => {
            if player.get(&g.g_game).cards[it_yellowcard as ::core::ffi::c_int as usize] == 0 {
                player.get_mut(&mut g.g_game).message = Some("Picked up a yellow keycard.");
            }
            P_GiveCard(g, player, it_yellowcard);
            if !(g.g_game.netgame == 0) {
                return;
            }
        }
        63 => {
            if player.get(&g.g_game).cards[it_redcard as ::core::ffi::c_int as usize] == 0 {
                player.get_mut(&mut g.g_game).message = Some("Picked up a red keycard.");
            }
            P_GiveCard(g, player, it_redcard);
            if !(g.g_game.netgame == 0) {
                return;
            }
        }
        65 => {
            if player.get(&g.g_game).cards[it_blueskull as ::core::ffi::c_int as usize] == 0 {
                player.get_mut(&mut g.g_game).message = Some("Picked up a blue skull key.");
            }
            P_GiveCard(g, player, it_blueskull);
            if !(g.g_game.netgame == 0) {
                return;
            }
        }
        67 => {
            if player.get(&g.g_game).cards[it_yellowskull as ::core::ffi::c_int as usize] == 0 {
                player.get_mut(&mut g.g_game).message = Some("Picked up a yellow skull key.");
            }
            P_GiveCard(g, player, it_yellowskull);
            if !(g.g_game.netgame == 0) {
                return;
            }
        }
        66 => {
            if player.get(&g.g_game).cards[it_redskull as ::core::ffi::c_int as usize] == 0 {
                player.get_mut(&mut g.g_game).message = Some("Picked up a red skull key.");
            }
            P_GiveCard(g, player, it_redskull);
            if !(g.g_game.netgame == 0) {
                return;
            }
        }
        68 => {
            if P_GiveBody(g, player, 10 as ::core::ffi::c_int) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Picked up a stimpack.");
        }
        69 => {
            if P_GiveBody(g, player, 25 as ::core::ffi::c_int) == 0 {
                return;
            }
            if player.get(&g.g_game).health < 25 as ::core::ffi::c_int {
                player.get_mut(&mut g.g_game).message = Some("Picked up a medikit that you REALLY need!");
            } else {
                player.get_mut(&mut g.g_game).message = Some("Picked up a medikit.");
            }
        }
        71 => {
            if P_GivePower(g, player, pw_invulnerability as ::core::ffi::c_int) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Invulnerability!");
            sound = sfx_getpow as ::core::ffi::c_int;
        }
        72 => {
            if P_GivePower(g, player, pw_strength as ::core::ffi::c_int) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Berserk!");
            if player.get(&g.g_game).readyweapon as ::core::ffi::c_uint
                != wp_fist as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                player.get_mut(&mut g.g_game).pendingweapon = wp_fist;
            }
            sound = sfx_getpow as ::core::ffi::c_int;
        }
        73 => {
            if P_GivePower(g, player, pw_invisibility as ::core::ffi::c_int) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Partial Invisibility");
            sound = sfx_getpow as ::core::ffi::c_int;
        }
        75 => {
            if P_GivePower(g, player, pw_ironfeet as ::core::ffi::c_int) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Radiation Shielding Suit");
            sound = sfx_getpow as ::core::ffi::c_int;
        }
        76 => {
            if P_GivePower(g, player, pw_allmap as ::core::ffi::c_int) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Computer Area Map");
            sound = sfx_getpow as ::core::ffi::c_int;
        }
        77 => {
            if P_GivePower(g, player, pw_infrared as ::core::ffi::c_int) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Light Amplification Visor");
            sound = sfx_getpow as ::core::ffi::c_int;
        }
        78 => {
            if g.p_tick.mobj(special).flags & MF_DROPPED as ::core::ffi::c_int != 0 {
                if P_GiveAmmo(g, player, am_clip, 0 as ::core::ffi::c_int) == 0 {
                    return;
                }
            } else if P_GiveAmmo(g, player, am_clip, 1 as ::core::ffi::c_int) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Picked up a clip.");
        }
        79 => {
            if P_GiveAmmo(g, player, am_clip, 5 as ::core::ffi::c_int) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Picked up a box of bullets.");
        }
        80 => {
            if P_GiveAmmo(g, player, am_misl, 1 as ::core::ffi::c_int) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Picked up a rocket.");
        }
        81 => {
            if P_GiveAmmo(g, player, am_misl, 5 as ::core::ffi::c_int) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Picked up a box of rockets.");
        }
        82 => {
            if P_GiveAmmo(g, player, am_cell, 1 as ::core::ffi::c_int) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Picked up an energy cell.");
        }
        83 => {
            if P_GiveAmmo(g, player, am_cell, 5 as ::core::ffi::c_int) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Picked up an energy cell pack.");
        }
        84 => {
            if P_GiveAmmo(g, player, am_shell, 1 as ::core::ffi::c_int) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Picked up 4 shotgun shells.");
        }
        85 => {
            if P_GiveAmmo(g, player, am_shell, 5 as ::core::ffi::c_int) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Picked up a box of shotgun shells.");
        }
        86 => {
            if player.get(&g.g_game).backpack == 0 {
                i = 0 as ::core::ffi::c_int;
                while i < NUMAMMO as ::core::ffi::c_int {
                    player.get_mut(&mut g.g_game).maxammo[i as usize] *= 2 as ::core::ffi::c_int;
                    i += 1;
                }
                player.get_mut(&mut g.g_game).backpack = true_0 as boolean;
            }
            i = 0 as ::core::ffi::c_int;
            while i < NUMAMMO as ::core::ffi::c_int {
                P_GiveAmmo(g, player, i as ammotype_t, 1 as ::core::ffi::c_int);
                i += 1;
            }
            player.get_mut(&mut g.g_game).message = Some("Picked up a backpack full of ammo!");
        }
        87 => {
            if P_GiveWeapon(g, player, wp_bfg, false_0 as boolean) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("You got the BFG9000!  Oh, yes.");
            sound = sfx_wpnup as ::core::ffi::c_int;
        }
        88 => {
            if P_GiveWeapon(g, 
                player,
                wp_chaingun,
                (g.p_tick.mobj(special).flags & MF_DROPPED as ::core::ffi::c_int != 0 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as boolean,
            ) == 0
            {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("You got the chaingun!");
            sound = sfx_wpnup as ::core::ffi::c_int;
        }
        89 => {
            if P_GiveWeapon(g, player, wp_chainsaw, false_0 as boolean) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("A chainsaw!  Find some meat!");
            sound = sfx_wpnup as ::core::ffi::c_int;
        }
        90 => {
            if P_GiveWeapon(g, player, wp_missile, false_0 as boolean) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("You got the rocket launcher!");
            sound = sfx_wpnup as ::core::ffi::c_int;
        }
        91 => {
            if P_GiveWeapon(g, player, wp_plasma, false_0 as boolean) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("You got the plasma gun!");
            sound = sfx_wpnup as ::core::ffi::c_int;
        }
        92 => {
            if P_GiveWeapon(g, 
                player,
                wp_shotgun,
                (g.p_tick.mobj(special).flags & MF_DROPPED as ::core::ffi::c_int != 0 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as boolean,
            ) == 0
            {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("You got the shotgun!");
            sound = sfx_wpnup as ::core::ffi::c_int;
        }
        93 => {
            if P_GiveWeapon(g, 
                player,
                wp_supershotgun,
                (g.p_tick.mobj(special).flags & MF_DROPPED as ::core::ffi::c_int != 0 as ::core::ffi::c_int)
                    as ::core::ffi::c_int as boolean,
            ) == 0
            {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("You got the super shotgun!");
            sound = sfx_wpnup as ::core::ffi::c_int;
        }
        _ => {
            I_Error(g, &::std::format!("P_SpecialThing: Unknown gettable thing"));
        }
    }
    if g.p_tick.mobj(special).flags & MF_COUNTITEM as ::core::ffi::c_int != 0 {
        player.get_mut(&mut g.g_game).itemcount += 1;
    }
    P_RemoveMobj(g, special);
    player.get_mut(&mut g.g_game).bonuscount += BONUSADD;
    if player == PlayerRef::from_index(g.g_game.consoleplayer as i64)
    {
        S_StartSound(g, SoundOrigin::None, sound);
    }
}
#[no_mangle]
pub unsafe extern "C" fn P_KillMobj(g: &mut GameState, source: MobjRef, target: MobjRef) {
    let mut item: mobjtype_t = MT_PLAYER;
    let mut mo: MobjRef = MobjRef::NONE;
    g.p_tick.mobj_mut(target).flags &= !(MF_SHOOTABLE as ::core::ffi::c_int
        | MF_FLOAT as ::core::ffi::c_int
        | MF_SKULLFLY as ::core::ffi::c_int);
    if g.p_tick.mobj(target).type_0 as ::core::ffi::c_uint
        != MT_SKULL as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        g.p_tick.mobj_mut(target).flags &= !(MF_NOGRAVITY as ::core::ffi::c_int);
    }
    g.p_tick.mobj_mut(target).flags |= MF_CORPSE as ::core::ffi::c_int | MF_DROPOFF as ::core::ffi::c_int;
    g.p_tick.mobj_mut(target).height >>= 2 as ::core::ffi::c_int;
    if !source.is_none() && !g.p_tick.mobj(source).player.is_none() {
        if g.p_tick.mobj(target).flags & MF_COUNTKILL as ::core::ffi::c_int != 0 {
            (g.p_tick.mobj(source).player).get_mut(&mut g.g_game).killcount += 1;
        }
        if !g.p_tick.mobj(target).player.is_none() {
            (g.p_tick.mobj(source).player).get_mut(&mut g.g_game).frags[g.p_tick.mobj(target).player.index() as usize] += 1;
        }
    } else if g.g_game.netgame == 0 && g.p_tick.mobj(target).flags & MF_COUNTKILL as ::core::ffi::c_int != 0 {
        g.g_game.players[0 as ::core::ffi::c_int as usize].killcount += 1;
    }
    if !g.p_tick.mobj(target).player.is_none() {
        if source.is_none() {
            (g.p_tick.mobj(target).player).get_mut(&mut g.g_game).frags[g.p_tick.mobj(target).player.index() as usize] += 1;
        }
        g.p_tick.mobj_mut(target).flags &= !(MF_SOLID as ::core::ffi::c_int);
        (g.p_tick.mobj(target).player).get_mut(&mut g.g_game).playerstate = PST_DEAD;
        P_DropWeapon(g, PlayerRef::of(&g.g_game, g.p_tick.mobj(target).player.ptr(&g.g_game) as *mut player_t));
        if g.p_tick.mobj(target).player.ptr(&g.g_game)
            == (&raw mut g.g_game.players as *mut player_t).offset(g.g_game.consoleplayer as isize) as *mut player_t
            && g.am_map.automapactive != 0
        {
            AM_Stop(g);
        }
    }
    if g.p_tick.mobj(target).health < -(*g.p_tick.mobj(target).info.ptr(&g.info)).spawnhealth && (*g.p_tick.mobj(target).info.ptr(&g.info)).xdeathstate != 0 {
        P_SetMobjState(g, target, (*g.p_tick.mobj(target).info.ptr(&g.info)).xdeathstate as statenum_t);
    } else {
        P_SetMobjState(g, target, (*g.p_tick.mobj(target).info.ptr(&g.info)).deathstate as statenum_t);
    }
    g.p_tick.mobj_mut(target).tics -= P_Random(g) & 3 as ::core::ffi::c_int;
    if g.p_tick.mobj(target).tics < 1 as ::core::ffi::c_int {
        g.p_tick.mobj_mut(target).tics = 1 as ::core::ffi::c_int;
    }
    if g.doomstat.gameversion as ::core::ffi::c_uint == exe_chex as ::core::ffi::c_int as ::core::ffi::c_uint {
        return;
    }
    match g.p_tick.mobj(target).type_0 as ::core::ffi::c_uint {
        23 | 1 => {
            item = MT_CLIP;
        }
        2 => {
            item = MT_SHOTGUN;
        }
        10 => {
            item = MT_CHAINGUN;
        }
        _ => return,
    }
    mo = P_SpawnMobj(g, g.p_tick.mobj(target).x, g.p_tick.mobj(target).y, ONFLOORZ, item);
    g.p_tick.mobj_mut(mo).flags |= MF_DROPPED as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn P_DamageMobj(g: &mut GameState, 
    target: MobjRef,
    inflictor: MobjRef,
    source: MobjRef,
    mut damage: ::core::ffi::c_int,
) {
    let mut ang: ::core::ffi::c_uint = 0;
    let mut saved: ::core::ffi::c_int = 0;
    let mut player: PlayerRef = PlayerRef::NONE;
    let mut thrust: fixed_t = 0;
    let mut temp: ::core::ffi::c_int = 0;
    if g.p_tick.mobj(target).flags & MF_SHOOTABLE as ::core::ffi::c_int == 0 {
        return;
    }
    if g.p_tick.mobj(target).health <= 0 as ::core::ffi::c_int {
        return;
    }
    if g.p_tick.mobj(target).flags & MF_SKULLFLY as ::core::ffi::c_int != 0 {
        g.p_tick.mobj_mut(target).momz = 0 as ::core::ffi::c_int as fixed_t;
        g.p_tick.mobj_mut(target).momy = g.p_tick.mobj(target).momz;
        g.p_tick.mobj_mut(target).momx = g.p_tick.mobj(target).momy;
    }
    player = g.p_tick.mobj(target).player;
    if !player.is_none() && g.g_game.gameskill as ::core::ffi::c_int == sk_baby as ::core::ffi::c_int {
        damage >>= 1 as ::core::ffi::c_int;
    }
    if !inflictor.is_none()
        && g.p_tick.mobj(target).flags & MF_NOCLIP as ::core::ffi::c_int == 0
        && (source.is_none()
            || g.p_tick.mobj(source).player.is_none()
            || (g.p_tick.mobj(source).player).get(&g.g_game).readyweapon as ::core::ffi::c_uint
                != wp_chainsaw as ::core::ffi::c_int as ::core::ffi::c_uint)
    {
        ang = R_PointToAngle2(g, g.p_tick.mobj(inflictor).x, g.p_tick.mobj(inflictor).y, g.p_tick.mobj(target).x, g.p_tick.mobj(target).y)
            as ::core::ffi::c_uint;
        thrust = (damage * (FRACUNIT >> 3 as ::core::ffi::c_int) * 100 as ::core::ffi::c_int
            / (*g.p_tick.mobj(target).info.ptr(&g.info)).mass) as fixed_t;
        if damage < 40 as ::core::ffi::c_int
            && damage > g.p_tick.mobj(target).health
            && g.p_tick.mobj(target).z - g.p_tick.mobj(inflictor).z > 64 as ::core::ffi::c_int * FRACUNIT
            && P_Random(g) & 1 as ::core::ffi::c_int != 0
        {
            ang = ang.wrapping_add(ANG180);
            thrust *= 4 as ::core::ffi::c_int;
        }
        ang >>= ANGLETOFINESHIFT;
        g.p_tick.mobj_mut(target).momx += FixedMul(thrust, *g.tables.finecosine.offset(ang as isize));
        g.p_tick.mobj_mut(target).momy += FixedMul(thrust, g.tables.finesine[ang as usize]);
    }
    if !player.is_none() {
        if (*(*g.p_tick.mobj(target).subsector.ptr(&g.p_setup)).sector.ptr(&g.p_setup)).special as ::core::ffi::c_int
            == 11 as ::core::ffi::c_int
            && damage >= g.p_tick.mobj(target).health
        {
            damage = g.p_tick.mobj(target).health - 1 as ::core::ffi::c_int;
        }
        if damage < 1000 as ::core::ffi::c_int
            && (player.get(&g.g_game).cheats & CF_GODMODE as ::core::ffi::c_int != 0
                || player.get(&g.g_game).powers[pw_invulnerability as ::core::ffi::c_int as usize] != 0)
        {
            return;
        }
        if player.get(&g.g_game).armortype != 0 {
            if player.get(&g.g_game).armortype == 1 as ::core::ffi::c_int {
                saved = damage / 3 as ::core::ffi::c_int;
            } else {
                saved = damage / 2 as ::core::ffi::c_int;
            }
            if player.get(&g.g_game).armorpoints <= saved {
                saved = player.get(&g.g_game).armorpoints;
                player.get_mut(&mut g.g_game).armortype = 0 as ::core::ffi::c_int;
            }
            player.get_mut(&mut g.g_game).armorpoints -= saved;
            damage -= saved;
        }
        player.get_mut(&mut g.g_game).health -= damage;
        if player.get(&g.g_game).health < 0 as ::core::ffi::c_int {
            player.get_mut(&mut g.g_game).health = 0 as ::core::ffi::c_int;
        }
        player.get_mut(&mut g.g_game).attacker = source;
        player.get_mut(&mut g.g_game).damagecount += damage;
        if player.get(&g.g_game).damagecount > 100 as ::core::ffi::c_int {
            player.get_mut(&mut g.g_game).damagecount = 100 as ::core::ffi::c_int;
        }
        temp = if damage < 100 as ::core::ffi::c_int {
            damage
        } else {
            100 as ::core::ffi::c_int
        };
        if player
            == PlayerRef::from_index(g.g_game.consoleplayer as i64)
        {
            I_Tactile(
                40 as ::core::ffi::c_int,
                10 as ::core::ffi::c_int,
                40 as ::core::ffi::c_int + temp * 2 as ::core::ffi::c_int,
            );
        }
    }
    g.p_tick.mobj_mut(target).health -= damage;
    if g.p_tick.mobj(target).health <= 0 as ::core::ffi::c_int {
        P_KillMobj(g, source, target);
        return;
    }
    if P_Random(g) < (*g.p_tick.mobj(target).info.ptr(&g.info)).painchance
        && g.p_tick.mobj(target).flags & MF_SKULLFLY as ::core::ffi::c_int == 0
    {
        g.p_tick.mobj_mut(target).flags |= MF_JUSTHIT as ::core::ffi::c_int;
        P_SetMobjState(g, target, (*g.p_tick.mobj(target).info.ptr(&g.info)).painstate as statenum_t);
    }
    g.p_tick.mobj_mut(target).reactiontime = 0 as ::core::ffi::c_int;
    if (g.p_tick.mobj(target).threshold == 0
        || g.p_tick.mobj(target).type_0 as ::core::ffi::c_uint
            == MT_VILE as ::core::ffi::c_int as ::core::ffi::c_uint)
        && !source.is_none()
        && source != target
        && g.p_tick.mobj(source).type_0 as ::core::ffi::c_uint
            != MT_VILE as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        g.p_tick.mobj_mut(target).target = source;
        g.p_tick.mobj_mut(target).threshold = BASETHRESHOLD;
        if g.p_tick.mobj(target).state.ptr(&g.info)
            == (&raw mut g.info.states as *mut state_t).offset((*g.p_tick.mobj(target).info.ptr(&g.info)).spawnstate as isize)
                as *mut state_t
            && (*g.p_tick.mobj(target).info.ptr(&g.info)).seestate != S_NULL as ::core::ffi::c_int
        {
            P_SetMobjState(g, target, (*g.p_tick.mobj(target).info.ptr(&g.info)).seestate as statenum_t);
        }
    }
}

pub struct PInterState {
    pub clipammo: [::core::ffi::c_int; 4],
    pub maxammo: [::core::ffi::c_int; 4],
}
impl PInterState {
    pub const fn new() -> Self {
        Self {
            clipammo: [
    10 as ::core::ffi::c_int,
    4 as ::core::ffi::c_int,
    20 as ::core::ffi::c_int,
    1 as ::core::ffi::c_int,
],
            maxammo: [
    200 as ::core::ffi::c_int,
    50 as ::core::ffi::c_int,
    300 as ::core::ffi::c_int,
    50 as ::core::ffi::c_int,
],
        }
    }
}
