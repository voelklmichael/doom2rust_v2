#![forbid(unsafe_code)]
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
pub fn P_GiveAmmo(g: &mut GameState, 
    player: PlayerRef,
    ammo: ammotype_t,
    mut num: i32,
) -> boolean {
    let mut oldammo: i32 = 0;
    if ammo == am_noammo as i32 as u32 {
        return false_0 as boolean;
    }
    if ammo > NUMAMMO as i32 as u32 {
        I_Error(g, &::std::format!("P_GiveAmmo: bad type {}", { ammo }));
    }
    if player.get(&g.g_game).ammo[ammo as usize] == player.get(&g.g_game).maxammo[ammo as usize] {
        return false_0 as boolean;
    }
    if num != 0 {
        num *= g.p_inter.clipammo[ammo as usize];
    } else {
        num = g.p_inter.clipammo[ammo as usize] / 2;
    }
    if g.g_game.gameskill == sk_baby
        || g.g_game.gameskill == sk_nightmare
    {
        num <<= 1;
    }
    oldammo = player.get(&g.g_game).ammo[ammo as usize];
    player.get_mut(&mut g.g_game).ammo[ammo as usize] += num;
    if player.get(&g.g_game).ammo[ammo as usize] > player.get(&g.g_game).maxammo[ammo as usize] {
        player.get_mut(&mut g.g_game).ammo[ammo as usize] = player.get(&g.g_game).maxammo[ammo as usize];
    }
    if oldammo != 0 {
        return true_0 as boolean;
    }
    match ammo {
        0 => {
            if player.get(&g.g_game).readyweapon
                == wp_fist as i32 as u32
            {
                if player.get(&g.g_game).weaponowned[wp_chaingun as i32 as usize] != 0 {
                    player.get_mut(&mut g.g_game).pendingweapon = wp_chaingun;
                } else {
                    player.get_mut(&mut g.g_game).pendingweapon = wp_pistol;
                }
            }
        }
        1 => {
            if player.get(&g.g_game).readyweapon
                == wp_fist as i32 as u32
                || player.get(&g.g_game).readyweapon
                    == wp_pistol as i32 as u32
            {
                if player.get(&g.g_game).weaponowned[wp_shotgun as i32 as usize] != 0 {
                    player.get_mut(&mut g.g_game).pendingweapon = wp_shotgun;
                }
            }
        }
        2 => {
            if player.get(&g.g_game).readyweapon
                == wp_fist as i32 as u32
                || player.get(&g.g_game).readyweapon
                    == wp_pistol as i32 as u32
            {
                if player.get(&g.g_game).weaponowned[wp_plasma as i32 as usize] != 0 {
                    player.get_mut(&mut g.g_game).pendingweapon = wp_plasma;
                }
            }
        }
        3 => {
            if player.get(&g.g_game).readyweapon
                == wp_fist as i32 as u32
            {
                if player.get(&g.g_game).weaponowned[wp_missile as i32 as usize] != 0 {
                    player.get_mut(&mut g.g_game).pendingweapon = wp_missile;
                }
            }
        }
        _ => {}
    }
    return true_0 as boolean;
}
pub fn P_GiveWeapon(g: &mut GameState, 
    player: PlayerRef,
    weapon: weapontype_t,
    dropped: boolean,
) -> boolean {
    let mut gaveammo: boolean = 0;
    let mut gaveweapon: boolean = 0;
    if g.g_game.netgame != 0 && g.g_game.deathmatch != 2 && dropped == 0 {
        if player.get(&g.g_game).weaponowned[weapon as usize] != 0 {
            return false_0 as boolean;
        }
        player.get_mut(&mut g.g_game).bonuscount += BONUSADD;
        player.get_mut(&mut g.g_game).weaponowned[weapon as usize] = true_0 as boolean;
        if g.g_game.deathmatch != 0 {
            { let __a1 = g.d_items.weaponinfo[weapon as usize].ammo; P_GiveAmmo(g, player, __a1, 5); };
        } else {
            { let __a1 = g.d_items.weaponinfo[weapon as usize].ammo; P_GiveAmmo(g, player, __a1, 2); };
        }
        player.get_mut(&mut g.g_game).pendingweapon = weapon;
        if player
            == PlayerRef::from_index(g.g_game.consoleplayer as i64)
        {
            S_StartSound(g, SoundOrigin::None, sfx_wpnup as i32);
        }
        return false_0 as boolean;
    }
    if g.d_items.weaponinfo[weapon as usize].ammo
        != am_noammo as i32 as u32
    {
        if dropped != 0 {
            gaveammo = { let __a1 = g.d_items.weaponinfo[weapon as usize].ammo; P_GiveAmmo(g, player, __a1, 1) };
        } else {
            gaveammo = { let __a1 = g.d_items.weaponinfo[weapon as usize].ammo; P_GiveAmmo(g, player, __a1, 2) };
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
    return (gaveweapon != 0 || gaveammo != 0) as i32 as boolean;
}
pub fn P_GiveBody(g: &mut GameState,
    player: PlayerRef,
    num: i32,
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
pub fn P_GiveArmor(g: &mut GameState,
    player: PlayerRef,
    armortype: i32,
) -> boolean {
    let mut hits: i32 = 0;
    hits = armortype * 100;
    if player.get(&g.g_game).armorpoints >= hits {
        return false_0 as boolean;
    }
    player.get_mut(&mut g.g_game).armortype = armortype;
    player.get_mut(&mut g.g_game).armorpoints = hits;
    return true_0 as boolean;
}
pub fn P_GiveCard(g: &mut GameState, player: PlayerRef, card: card_t) {
    if player.get(&g.g_game).cards[card as usize] != 0 {
        return;
    }
    player.get_mut(&mut g.g_game).bonuscount = BONUSADD;
    player.get_mut(&mut g.g_game).cards[card as usize] = 1 as boolean;
}
pub fn P_GivePower(g: &mut GameState,
    player: PlayerRef,
    power: i32,
) -> boolean {
    if power == pw_invulnerability as i32 {
        player.get_mut(&mut g.g_game).powers[power as usize] = INVULNTICS as i32;
        return true_0 as boolean;
    }
    if power == pw_invisibility as i32 {
        player.get_mut(&mut g.g_game).powers[power as usize] = INVISTICS as i32;
        g.p_tick.mobj_mut(player.get(&g.g_game).mo).flags |= MF_SHADOW as i32;
        return true_0 as boolean;
    }
    if power == pw_infrared as i32 {
        player.get_mut(&mut g.g_game).powers[power as usize] = INFRATICS as i32;
        return true_0 as boolean;
    }
    if power == pw_ironfeet as i32 {
        player.get_mut(&mut g.g_game).powers[power as usize] = IRONTICS as i32;
        return true_0 as boolean;
    }
    if power == pw_strength as i32 {
        P_GiveBody(g, player, 100);
        player.get_mut(&mut g.g_game).powers[power as usize] = 1;
        return true_0 as boolean;
    }
    if player.get(&g.g_game).powers[power as usize] != 0 {
        return false_0 as boolean;
    }
    player.get_mut(&mut g.g_game).powers[power as usize] = 1;
    return true_0 as boolean;
}
pub fn P_TouchSpecialThing(g: &mut GameState, special: MobjRef, toucher: MobjRef) {
    let mut player: PlayerRef = PlayerRef::NONE;
    let mut i: i32 = 0;
    let mut delta: fixed_t = 0;
    let mut sound: i32 = 0;
    delta = g.p_tick.mobj(special).z - g.p_tick.mobj(toucher).z;
    if delta > g.p_tick.mobj(toucher).height || delta < -8 * FRACUNIT {
        return;
    }
    sound = sfx_itemup as i32;
    player = g.p_tick.mobj(toucher).player;
    if g.p_tick.mobj(toucher).health <= 0 {
        return;
    }
    match g.p_tick.mobj(special).sprite {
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
                player.get_mut(&mut g.g_game).armortype = 1;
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
            sound = sfx_getpow as i32;
        }
        74 => {
            if g.doomstat.gamemode
                != commercial as i32 as u32
            {
                return;
            }
            player.get_mut(&mut g.g_game).health = deh_megasphere_health;
            g.p_tick.mobj_mut(player.get(&g.g_game).mo).health = player.get(&g.g_game).health;
            P_GiveArmor(g, player, 2);
            player.get_mut(&mut g.g_game).message = Some("MegaSphere!");
            sound = sfx_getpow as i32;
        }
        62 => {
            if player.get(&g.g_game).cards[it_bluecard as i32 as usize] == 0 {
                player.get_mut(&mut g.g_game).message = Some("Picked up a blue keycard.");
            }
            P_GiveCard(g, player, it_bluecard);
            if !(g.g_game.netgame == 0) {
                return;
            }
        }
        64 => {
            if player.get(&g.g_game).cards[it_yellowcard as i32 as usize] == 0 {
                player.get_mut(&mut g.g_game).message = Some("Picked up a yellow keycard.");
            }
            P_GiveCard(g, player, it_yellowcard);
            if !(g.g_game.netgame == 0) {
                return;
            }
        }
        63 => {
            if player.get(&g.g_game).cards[it_redcard as i32 as usize] == 0 {
                player.get_mut(&mut g.g_game).message = Some("Picked up a red keycard.");
            }
            P_GiveCard(g, player, it_redcard);
            if !(g.g_game.netgame == 0) {
                return;
            }
        }
        65 => {
            if player.get(&g.g_game).cards[it_blueskull as i32 as usize] == 0 {
                player.get_mut(&mut g.g_game).message = Some("Picked up a blue skull key.");
            }
            P_GiveCard(g, player, it_blueskull);
            if !(g.g_game.netgame == 0) {
                return;
            }
        }
        67 => {
            if player.get(&g.g_game).cards[it_yellowskull as i32 as usize] == 0 {
                player.get_mut(&mut g.g_game).message = Some("Picked up a yellow skull key.");
            }
            P_GiveCard(g, player, it_yellowskull);
            if !(g.g_game.netgame == 0) {
                return;
            }
        }
        66 => {
            if player.get(&g.g_game).cards[it_redskull as i32 as usize] == 0 {
                player.get_mut(&mut g.g_game).message = Some("Picked up a red skull key.");
            }
            P_GiveCard(g, player, it_redskull);
            if !(g.g_game.netgame == 0) {
                return;
            }
        }
        68 => {
            if P_GiveBody(g, player, 10) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Picked up a stimpack.");
        }
        69 => {
            if P_GiveBody(g, player, 25) == 0 {
                return;
            }
            if player.get(&g.g_game).health < 25 {
                player.get_mut(&mut g.g_game).message = Some("Picked up a medikit that you REALLY need!");
            } else {
                player.get_mut(&mut g.g_game).message = Some("Picked up a medikit.");
            }
        }
        71 => {
            if P_GivePower(g, player, pw_invulnerability as i32) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Invulnerability!");
            sound = sfx_getpow as i32;
        }
        72 => {
            if P_GivePower(g, player, pw_strength as i32) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Berserk!");
            if player.get(&g.g_game).readyweapon
                != wp_fist as i32 as u32
            {
                player.get_mut(&mut g.g_game).pendingweapon = wp_fist;
            }
            sound = sfx_getpow as i32;
        }
        73 => {
            if P_GivePower(g, player, pw_invisibility as i32) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Partial Invisibility");
            sound = sfx_getpow as i32;
        }
        75 => {
            if P_GivePower(g, player, pw_ironfeet as i32) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Radiation Shielding Suit");
            sound = sfx_getpow as i32;
        }
        76 => {
            if P_GivePower(g, player, pw_allmap as i32) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Computer Area Map");
            sound = sfx_getpow as i32;
        }
        77 => {
            if P_GivePower(g, player, pw_infrared as i32) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Light Amplification Visor");
            sound = sfx_getpow as i32;
        }
        78 => {
            if g.p_tick.mobj(special).flags & MF_DROPPED as i32 != 0 {
                if P_GiveAmmo(g, player, am_clip, 0) == 0 {
                    return;
                }
            } else if P_GiveAmmo(g, player, am_clip, 1) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Picked up a clip.");
        }
        79 => {
            if P_GiveAmmo(g, player, am_clip, 5) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Picked up a box of bullets.");
        }
        80 => {
            if P_GiveAmmo(g, player, am_misl, 1) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Picked up a rocket.");
        }
        81 => {
            if P_GiveAmmo(g, player, am_misl, 5) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Picked up a box of rockets.");
        }
        82 => {
            if P_GiveAmmo(g, player, am_cell, 1) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Picked up an energy cell.");
        }
        83 => {
            if P_GiveAmmo(g, player, am_cell, 5) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Picked up an energy cell pack.");
        }
        84 => {
            if P_GiveAmmo(g, player, am_shell, 1) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Picked up 4 shotgun shells.");
        }
        85 => {
            if P_GiveAmmo(g, player, am_shell, 5) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("Picked up a box of shotgun shells.");
        }
        86 => {
            if player.get(&g.g_game).backpack == 0 {
                i = 0;
                while i < NUMAMMO as i32 {
                    player.get_mut(&mut g.g_game).maxammo[i as usize] *= 2;
                    i += 1;
                }
                player.get_mut(&mut g.g_game).backpack = true_0 as boolean;
            }
            i = 0;
            while i < NUMAMMO as i32 {
                P_GiveAmmo(g, player, i as ammotype_t, 1);
                i += 1;
            }
            player.get_mut(&mut g.g_game).message = Some("Picked up a backpack full of ammo!");
        }
        87 => {
            if P_GiveWeapon(g, player, wp_bfg, false_0 as boolean) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("You got the BFG9000!  Oh, yes.");
            sound = sfx_wpnup as i32;
        }
        88 => {
            if P_GiveWeapon(g, 
                player,
                wp_chaingun,
                (g.p_tick.mobj(special).flags & MF_DROPPED as i32 != 0)
                    as i32 as boolean,
            ) == 0
            {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("You got the chaingun!");
            sound = sfx_wpnup as i32;
        }
        89 => {
            if P_GiveWeapon(g, player, wp_chainsaw, false_0 as boolean) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("A chainsaw!  Find some meat!");
            sound = sfx_wpnup as i32;
        }
        90 => {
            if P_GiveWeapon(g, player, wp_missile, false_0 as boolean) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("You got the rocket launcher!");
            sound = sfx_wpnup as i32;
        }
        91 => {
            if P_GiveWeapon(g, player, wp_plasma, false_0 as boolean) == 0 {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("You got the plasma gun!");
            sound = sfx_wpnup as i32;
        }
        92 => {
            if P_GiveWeapon(g, 
                player,
                wp_shotgun,
                (g.p_tick.mobj(special).flags & MF_DROPPED as i32 != 0)
                    as i32 as boolean,
            ) == 0
            {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("You got the shotgun!");
            sound = sfx_wpnup as i32;
        }
        93 => {
            if P_GiveWeapon(g, 
                player,
                wp_supershotgun,
                (g.p_tick.mobj(special).flags & MF_DROPPED as i32 != 0)
                    as i32 as boolean,
            ) == 0
            {
                return;
            }
            player.get_mut(&mut g.g_game).message = Some("You got the super shotgun!");
            sound = sfx_wpnup as i32;
        }
        _ => {
            I_Error(g, &::std::format!("P_SpecialThing: Unknown gettable thing"));
        }
    }
    if g.p_tick.mobj(special).flags & MF_COUNTITEM as i32 != 0 {
        player.get_mut(&mut g.g_game).itemcount += 1;
    }
    P_RemoveMobj(g, special);
    player.get_mut(&mut g.g_game).bonuscount += BONUSADD;
    if player == PlayerRef::from_index(g.g_game.consoleplayer as i64)
    {
        S_StartSound(g, SoundOrigin::None, sound);
    }
}
pub fn P_KillMobj(g: &mut GameState, source: MobjRef, target: MobjRef) {
    let mut item: mobjtype_t = MT_PLAYER;
    let mut mo: MobjRef = MobjRef::NONE;
    g.p_tick.mobj_mut(target).flags &= !(MF_SHOOTABLE as i32
        | MF_FLOAT as i32
        | MF_SKULLFLY as i32);
    if g.p_tick.mobj(target).type_0
        != MT_SKULL as i32 as u32
    {
        g.p_tick.mobj_mut(target).flags &= !(MF_NOGRAVITY as i32);
    }
    g.p_tick.mobj_mut(target).flags |= MF_CORPSE as i32 | MF_DROPOFF as i32;
    g.p_tick.mobj_mut(target).height >>= 2;
    if !source.is_none() && !g.p_tick.mobj(source).player.is_none() {
        if g.p_tick.mobj(target).flags & MF_COUNTKILL as i32 != 0 {
            (g.p_tick.mobj(source).player).get_mut(&mut g.g_game).killcount += 1;
        }
        if !g.p_tick.mobj(target).player.is_none() {
            (g.p_tick.mobj(source).player).get_mut(&mut g.g_game).frags[g.p_tick.mobj(target).player.index() as usize] += 1;
        }
    } else if g.g_game.netgame == 0 && g.p_tick.mobj(target).flags & MF_COUNTKILL as i32 != 0 {
        g.g_game.players[0 as usize].killcount += 1;
    }
    if !g.p_tick.mobj(target).player.is_none() {
        if source.is_none() {
            (g.p_tick.mobj(target).player).get_mut(&mut g.g_game).frags[g.p_tick.mobj(target).player.index() as usize] += 1;
        }
        g.p_tick.mobj_mut(target).flags &= !(MF_SOLID as i32);
        (g.p_tick.mobj(target).player).get_mut(&mut g.g_game).playerstate = PST_DEAD;
        P_DropWeapon(g, g.p_tick.mobj(target).player);
        if g.p_tick.mobj(target).player == PlayerRef::from_index((g.g_game.consoleplayer) as i64)
            && g.am_map.automapactive != 0
        {
            AM_Stop(g);
        }
    }
    if g.p_tick.mobj(target).health < -g.p_tick.mobj(target).info.get(&g.info).spawnhealth && g.p_tick.mobj(target).info.get(&g.info).xdeathstate != 0 {
        P_SetMobjState(g, target, g.p_tick.mobj(target).info.get(&g.info).xdeathstate as statenum_t);
    } else {
        P_SetMobjState(g, target, g.p_tick.mobj(target).info.get(&g.info).deathstate as statenum_t);
    }
    g.p_tick.mobj_mut(target).tics -= P_Random(g) & 3;
    if g.p_tick.mobj(target).tics < 1 {
        g.p_tick.mobj_mut(target).tics = 1;
    }
    if g.doomstat.gameversion == exe_chex as i32 as u32 {
        return;
    }
    match g.p_tick.mobj(target).type_0 {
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
    g.p_tick.mobj_mut(mo).flags |= MF_DROPPED as i32;
}
pub fn P_DamageMobj(g: &mut GameState, 
    target: MobjRef,
    inflictor: MobjRef,
    source: MobjRef,
    mut damage: i32,
) {
    let mut ang: u32 = 0;
    let mut saved: i32 = 0;
    let mut player: PlayerRef = PlayerRef::NONE;
    let mut thrust: fixed_t = 0;
    let mut temp: i32 = 0;
    if g.p_tick.mobj(target).flags & MF_SHOOTABLE as i32 == 0 {
        return;
    }
    if g.p_tick.mobj(target).health <= 0 {
        return;
    }
    if g.p_tick.mobj(target).flags & MF_SKULLFLY as i32 != 0 {
        g.p_tick.mobj_mut(target).momz = 0 as fixed_t;
        g.p_tick.mobj_mut(target).momy = g.p_tick.mobj(target).momz;
        g.p_tick.mobj_mut(target).momx = g.p_tick.mobj(target).momy;
    }
    player = g.p_tick.mobj(target).player;
    if !player.is_none() && g.g_game.gameskill == sk_baby {
        damage >>= 1;
    }
    if !inflictor.is_none()
        && g.p_tick.mobj(target).flags & MF_NOCLIP as i32 == 0
        && (source.is_none()
            || g.p_tick.mobj(source).player.is_none()
            || (g.p_tick.mobj(source).player).get(&g.g_game).readyweapon
                != wp_chainsaw as i32 as u32)
    {
        ang = R_PointToAngle2(g, g.p_tick.mobj(inflictor).x, g.p_tick.mobj(inflictor).y, g.p_tick.mobj(target).x, g.p_tick.mobj(target).y)
            as u32;
        thrust = (damage * (FRACUNIT >> 3) * 100
            / g.p_tick.mobj(target).info.get(&g.info).mass) as fixed_t;
        if damage < 40
            && damage > g.p_tick.mobj(target).health
            && g.p_tick.mobj(target).z - g.p_tick.mobj(inflictor).z > 64 * FRACUNIT
            && P_Random(g) & 1 != 0
        {
            ang = ang.wrapping_add(ANG180);
            thrust *= 4;
        }
        ang >>= ANGLETOFINESHIFT;
        g.p_tick.mobj_mut(target).momx += FixedMul(thrust, g.tables.finesine[2048 + (ang) as usize]);
        g.p_tick.mobj_mut(target).momy += FixedMul(thrust, g.tables.finesine[ang as usize]);
    }
    if !player.is_none() {
        if g.p_tick.mobj(target).subsector.get(&g.p_setup).sector.get(&g.p_setup).special as i32
            == 11
            && damage >= g.p_tick.mobj(target).health
        {
            damage = g.p_tick.mobj(target).health - 1;
        }
        if damage < 1000
            && (player.get(&g.g_game).cheats & CF_GODMODE as i32 != 0
                || player.get(&g.g_game).powers[pw_invulnerability as i32 as usize] != 0)
        {
            return;
        }
        if player.get(&g.g_game).armortype != 0 {
            if player.get(&g.g_game).armortype == 1 {
                saved = damage / 3;
            } else {
                saved = damage / 2;
            }
            if player.get(&g.g_game).armorpoints <= saved {
                saved = player.get(&g.g_game).armorpoints;
                player.get_mut(&mut g.g_game).armortype = 0;
            }
            player.get_mut(&mut g.g_game).armorpoints -= saved;
            damage -= saved;
        }
        player.get_mut(&mut g.g_game).health -= damage;
        if player.get(&g.g_game).health < 0 {
            player.get_mut(&mut g.g_game).health = 0;
        }
        player.get_mut(&mut g.g_game).attacker = source;
        player.get_mut(&mut g.g_game).damagecount += damage;
        if player.get(&g.g_game).damagecount > 100 {
            player.get_mut(&mut g.g_game).damagecount = 100;
        }
        temp = if damage < 100 {
            damage
        } else {
            100
        };
        if player
            == PlayerRef::from_index(g.g_game.consoleplayer as i64)
        {
            I_Tactile(
                40,
                10,
                40 + temp * 2,
            );
        }
    }
    g.p_tick.mobj_mut(target).health -= damage;
    if g.p_tick.mobj(target).health <= 0 {
        P_KillMobj(g, source, target);
        return;
    }
    if P_Random(g) < g.p_tick.mobj(target).info.get(&g.info).painchance
        && g.p_tick.mobj(target).flags & MF_SKULLFLY as i32 == 0
    {
        g.p_tick.mobj_mut(target).flags |= MF_JUSTHIT as i32;
        P_SetMobjState(g, target, g.p_tick.mobj(target).info.get(&g.info).painstate as statenum_t);
    }
    g.p_tick.mobj_mut(target).reactiontime = 0;
    if (g.p_tick.mobj(target).threshold == 0
        || g.p_tick.mobj(target).type_0
            == MT_VILE as i32 as u32)
        && !source.is_none()
        && source != target
        && g.p_tick.mobj(source).type_0
            != MT_VILE as i32 as u32
    {
        g.p_tick.mobj_mut(target).target = source;
        g.p_tick.mobj_mut(target).threshold = BASETHRESHOLD;
        if g.p_tick.mobj(target).state == StateRef::from_index((g.p_tick.mobj(target).info.get(&g.info).spawnstate) as i64)
            && g.p_tick.mobj(target).info.get(&g.info).seestate != S_NULL as i32
        {
            P_SetMobjState(g, target, g.p_tick.mobj(target).info.get(&g.info).seestate as statenum_t);
        }
    }
}

pub struct PInterState {
    pub clipammo: [i32; 4],
    pub maxammo: [i32; 4],
}
impl PInterState {
    pub const fn new() -> Self {
        Self {
            clipammo: [
    10,
    4,
    20,
    1,
],
            maxammo: [
    200,
    50,
    300,
    50,
],
        }
    }
}
