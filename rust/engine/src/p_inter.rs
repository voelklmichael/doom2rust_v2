//! Object interaction: pickups, damage, kills (C: p_inter.c).
use crate::m_random::P_Random;
use crate::p_mobj::{P_RemoveMobj, P_SetMobjState, P_SpawnMobj};
use crate::p_pspr::P_DropWeapon;
use crate::r_main::R_PointToAngle2;
use crate::s_sound::{S_StartSound, SoundOrigin};
use crate::sim::Sim;
use crate::types::MobjRef;
use crate::types::*;
pub fn P_GiveAmmo(g: &mut Sim, player: PlayerRef, ammo: ammotype_t, mut num: i32) -> bool {
    if ammo == am_noammo {
        return false;
    }
    if ammo > NUMAMMO {
        panic!("P_GiveAmmo: bad type {}", { ammo as i32 });
    }
    if player.get(&g.world.roster).ammo[ammo] == player.get(&g.world.roster).maxammo[ammo] {
        return false;
    }
    if num != 0 {
        num *= CLIPAMMO[ammo];
    } else {
        num = CLIPAMMO[ammo] / 2;
    }
    if g.g_game.gameskill == sk_baby || g.g_game.gameskill == sk_nightmare {
        num <<= 1;
    }
    let oldammo: i32 = player.get(&g.world.roster).ammo[ammo];
    player.get_mut(&mut g.world.roster).ammo[ammo] += num;
    if player.get(&g.world.roster).ammo[ammo] > player.get(&g.world.roster).maxammo[ammo] {
        player.get_mut(&mut g.world.roster).ammo[ammo] = player.get(&g.world.roster).maxammo[ammo];
    }
    if oldammo != 0 {
        return true;
    }
    match ammo {
        am_clip => {
            if player.get(&g.world.roster).readyweapon == wp_fist {
                if player.get(&g.world.roster).weaponowned[wp_chaingun] {
                    player.get_mut(&mut g.world.roster).pendingweapon = wp_chaingun;
                } else {
                    player.get_mut(&mut g.world.roster).pendingweapon = wp_pistol;
                }
            }
        }
        am_shell => {
            if (player.get(&g.world.roster).readyweapon == wp_fist
                || player.get(&g.world.roster).readyweapon == wp_pistol)
                && player.get(&g.world.roster).weaponowned[wp_shotgun]
            {
                player.get_mut(&mut g.world.roster).pendingweapon = wp_shotgun;
            }
        }
        am_cell => {
            if (player.get(&g.world.roster).readyweapon == wp_fist
                || player.get(&g.world.roster).readyweapon == wp_pistol)
                && player.get(&g.world.roster).weaponowned[wp_plasma]
            {
                player.get_mut(&mut g.world.roster).pendingweapon = wp_plasma;
            }
        }
        am_misl
            if player.get(&g.world.roster).readyweapon == wp_fist
                && player.get(&g.world.roster).weaponowned[wp_missile] =>
        {
            player.get_mut(&mut g.world.roster).pendingweapon = wp_missile;
        }
        _ => {}
    }
    true
}
pub fn P_GiveWeapon(g: &mut Sim, player: PlayerRef, weapon: weapontype_t, dropped: bool) -> bool {
    let gaveammo: bool;
    let gaveweapon: bool;
    if g.g_game.netgame && g.g_game.deathmatch != 2 && !dropped {
        if player.get(&g.world.roster).weaponowned[weapon] {
            return false;
        }
        player.get_mut(&mut g.world.roster).bonuscount += BONUSADD;
        player.get_mut(&mut g.world.roster).weaponowned[weapon] = true;
        if g.g_game.deathmatch != 0 {
            {
                let __a1 = crate::d_items::WEAPONINFO[weapon].ammo;
                P_GiveAmmo(g, player, __a1, 5);
            };
        } else {
            {
                let __a1 = crate::d_items::WEAPONINFO[weapon].ammo;
                P_GiveAmmo(g, player, __a1, 2);
            };
        }
        player.get_mut(&mut g.world.roster).pendingweapon = weapon;
        if player == PlayerRef::from_index(g.g_game.consoleplayer as i64) {
            S_StartSound(g, SoundOrigin::None, sfx_wpnup);
        }
        return false;
    }
    if crate::d_items::WEAPONINFO[weapon].ammo != am_noammo {
        if dropped {
            gaveammo = {
                let __a1 = crate::d_items::WEAPONINFO[weapon].ammo;
                P_GiveAmmo(g, player, __a1, 1)
            };
        } else {
            gaveammo = {
                let __a1 = crate::d_items::WEAPONINFO[weapon].ammo;
                P_GiveAmmo(g, player, __a1, 2)
            };
        }
    } else {
        gaveammo = false;
    }
    if player.get(&g.world.roster).weaponowned[weapon] {
        gaveweapon = false;
    } else {
        gaveweapon = true;
        player.get_mut(&mut g.world.roster).weaponowned[weapon] = true;
        player.get_mut(&mut g.world.roster).pendingweapon = weapon;
    }
    gaveweapon || gaveammo
}
pub fn P_GiveBody(g: &mut Sim, player: PlayerRef, num: i32) -> bool {
    if player.get(&g.world.roster).health >= MAXHEALTH {
        return false;
    }
    player.get_mut(&mut g.world.roster).health += num;
    if player.get(&g.world.roster).health > MAXHEALTH {
        player.get_mut(&mut g.world.roster).health = MAXHEALTH;
    }
    g.world
        .thinkers
        .mobj_mut(player.get(&g.world.roster).mo)
        .health = player.get(&g.world.roster).health;
    true
}
pub fn P_GiveArmor(g: &mut Sim, player: PlayerRef, armortype: i32) -> bool {
    let hits: i32 = armortype * 100;
    if player.get(&g.world.roster).armorpoints >= hits {
        return false;
    }
    player.get_mut(&mut g.world.roster).armortype = armortype;
    player.get_mut(&mut g.world.roster).armorpoints = hits;
    true
}
pub fn P_GiveCard(g: &mut Sim, player: PlayerRef, card: card_t) {
    if player.get(&g.world.roster).cards[card] {
        return;
    }
    player.get_mut(&mut g.world.roster).bonuscount = BONUSADD;
    player.get_mut(&mut g.world.roster).cards[card] = true;
}
pub fn P_GivePower(g: &mut Sim, player: PlayerRef, power: powertype_t) -> bool {
    if power == pw_invulnerability {
        player.get_mut(&mut g.world.roster).powers[power] = INVULNTICS;
        return true;
    }
    if power == pw_invisibility {
        player.get_mut(&mut g.world.roster).powers[power] = INVISTICS;
        g.world
            .thinkers
            .mobj_mut(player.get(&g.world.roster).mo)
            .flags |= MF_SHADOW;
        return true;
    }
    if power == pw_infrared {
        player.get_mut(&mut g.world.roster).powers[power] = INFRATICS;
        return true;
    }
    if power == pw_ironfeet {
        player.get_mut(&mut g.world.roster).powers[power] = IRONTICS;
        return true;
    }
    if power == pw_strength {
        P_GiveBody(g, player, 100);
        player.get_mut(&mut g.world.roster).powers[power] = 1;
        return true;
    }
    if player.get(&g.world.roster).powers[power] != 0 {
        return false;
    }
    player.get_mut(&mut g.world.roster).powers[power] = 1;
    true
}
pub fn P_TouchSpecialThing(g: &mut Sim, special: MobjRef, toucher: MobjRef) {
    let mut sound: sfxenum_t;
    let delta: Fixed = g.world.thinkers.mobj(special).z - g.world.thinkers.mobj(toucher).z;
    if delta > g.world.thinkers.mobj(toucher).height || delta < -8 * FRACUNIT {
        return;
    }
    sound = sfx_itemup;
    let player: PlayerRef = g.world.thinkers.mobj(toucher).player;
    if g.world.thinkers.mobj(toucher).health <= 0 {
        return;
    }
    match g.world.thinkers.mobj(special).sprite {
        55 => {
            if !P_GiveArmor(g, player, deh_green_armor_class) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Picked up the armor.");
        }
        56 => {
            if !P_GiveArmor(g, player, deh_blue_armor_class) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Picked up the MegaArmor!");
        }
        60 => {
            player.get_mut(&mut g.world.roster).health += 1;
            if player.get(&g.world.roster).health > deh_max_health {
                player.get_mut(&mut g.world.roster).health = deh_max_health;
            }
            g.world
                .thinkers
                .mobj_mut(player.get(&g.world.roster).mo)
                .health = player.get(&g.world.roster).health;
            player.get_mut(&mut g.world.roster).message = Some("Picked up a health bonus.");
        }
        61 => {
            player.get_mut(&mut g.world.roster).armorpoints += 1;
            if player.get(&g.world.roster).armorpoints > deh_max_armor {
                player.get_mut(&mut g.world.roster).armorpoints = deh_max_armor;
            }
            if player.get(&g.world.roster).armortype == 0 {
                player.get_mut(&mut g.world.roster).armortype = 1;
            }
            player.get_mut(&mut g.world.roster).message = Some("Picked up an armor bonus.");
        }
        70 => {
            player.get_mut(&mut g.world.roster).health += deh_soulsphere_health;
            if player.get(&g.world.roster).health > deh_max_soulsphere {
                player.get_mut(&mut g.world.roster).health = deh_max_soulsphere;
            }
            g.world
                .thinkers
                .mobj_mut(player.get(&g.world.roster).mo)
                .health = player.get(&g.world.roster).health;
            player.get_mut(&mut g.world.roster).message = Some("Supercharge!");
            sound = sfx_getpow;
        }
        74 => {
            if g.doomstat.gamemode != commercial {
                return;
            }
            player.get_mut(&mut g.world.roster).health = deh_megasphere_health;
            g.world
                .thinkers
                .mobj_mut(player.get(&g.world.roster).mo)
                .health = player.get(&g.world.roster).health;
            P_GiveArmor(g, player, 2);
            player.get_mut(&mut g.world.roster).message = Some("MegaSphere!");
            sound = sfx_getpow;
        }
        62 => {
            if !player.get(&g.world.roster).cards[it_bluecard] {
                player.get_mut(&mut g.world.roster).message = Some("Picked up a blue keycard.");
            }
            P_GiveCard(g, player, it_bluecard);
            if !(!g.g_game.netgame) {
                return;
            }
        }
        64 => {
            if !player.get(&g.world.roster).cards[it_yellowcard] {
                player.get_mut(&mut g.world.roster).message = Some("Picked up a yellow keycard.");
            }
            P_GiveCard(g, player, it_yellowcard);
            if !(!g.g_game.netgame) {
                return;
            }
        }
        63 => {
            if !player.get(&g.world.roster).cards[it_redcard] {
                player.get_mut(&mut g.world.roster).message = Some("Picked up a red keycard.");
            }
            P_GiveCard(g, player, it_redcard);
            if !(!g.g_game.netgame) {
                return;
            }
        }
        65 => {
            if !player.get(&g.world.roster).cards[it_blueskull] {
                player.get_mut(&mut g.world.roster).message = Some("Picked up a blue skull key.");
            }
            P_GiveCard(g, player, it_blueskull);
            if !(!g.g_game.netgame) {
                return;
            }
        }
        67 => {
            if !player.get(&g.world.roster).cards[it_yellowskull] {
                player.get_mut(&mut g.world.roster).message = Some("Picked up a yellow skull key.");
            }
            P_GiveCard(g, player, it_yellowskull);
            if !(!g.g_game.netgame) {
                return;
            }
        }
        66 => {
            if !player.get(&g.world.roster).cards[it_redskull] {
                player.get_mut(&mut g.world.roster).message = Some("Picked up a red skull key.");
            }
            P_GiveCard(g, player, it_redskull);
            if !(!g.g_game.netgame) {
                return;
            }
        }
        68 => {
            if !P_GiveBody(g, player, 10) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Picked up a stimpack.");
        }
        69 => {
            if !P_GiveBody(g, player, 25) {
                return;
            }
            if player.get(&g.world.roster).health < 25 {
                player.get_mut(&mut g.world.roster).message =
                    Some("Picked up a medikit that you REALLY need!");
            } else {
                player.get_mut(&mut g.world.roster).message = Some("Picked up a medikit.");
            }
        }
        71 => {
            if !P_GivePower(g, player, pw_invulnerability) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Invulnerability!");
            sound = sfx_getpow;
        }
        72 => {
            if !P_GivePower(g, player, pw_strength) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Berserk!");
            if player.get(&g.world.roster).readyweapon != wp_fist {
                player.get_mut(&mut g.world.roster).pendingweapon = wp_fist;
            }
            sound = sfx_getpow;
        }
        73 => {
            if !P_GivePower(g, player, pw_invisibility) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Partial Invisibility");
            sound = sfx_getpow;
        }
        75 => {
            if !P_GivePower(g, player, pw_ironfeet) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Radiation Shielding Suit");
            sound = sfx_getpow;
        }
        76 => {
            if !P_GivePower(g, player, pw_allmap) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Computer Area Map");
            sound = sfx_getpow;
        }
        77 => {
            if !P_GivePower(g, player, pw_infrared) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Light Amplification Visor");
            sound = sfx_getpow;
        }
        78 => {
            if g.world.thinkers.mobj(special).flags & MF_DROPPED != 0 {
                if !P_GiveAmmo(g, player, am_clip, 0) {
                    return;
                }
            } else if !P_GiveAmmo(g, player, am_clip, 1) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Picked up a clip.");
        }
        79 => {
            if !P_GiveAmmo(g, player, am_clip, 5) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Picked up a box of bullets.");
        }
        80 => {
            if !P_GiveAmmo(g, player, am_misl, 1) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Picked up a rocket.");
        }
        81 => {
            if !P_GiveAmmo(g, player, am_misl, 5) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Picked up a box of rockets.");
        }
        82 => {
            if !P_GiveAmmo(g, player, am_cell, 1) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Picked up an energy cell.");
        }
        83 => {
            if !P_GiveAmmo(g, player, am_cell, 5) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Picked up an energy cell pack.");
        }
        84 => {
            if !P_GiveAmmo(g, player, am_shell, 1) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Picked up 4 shotgun shells.");
        }
        85 => {
            if !P_GiveAmmo(g, player, am_shell, 5) {
                return;
            }
            player.get_mut(&mut g.world.roster).message =
                Some("Picked up a box of shotgun shells.");
        }
        86 => {
            if !player.get(&g.world.roster).backpack {
                for i in 0..AMMO_COUNT {
                    player.get_mut(&mut g.world.roster).maxammo[i] *= 2;
                }
                player.get_mut(&mut g.world.roster).backpack = true;
            }
            for ammo in [am_clip, am_shell, am_cell, am_misl] {
                P_GiveAmmo(g, player, ammo, 1);
            }
            player.get_mut(&mut g.world.roster).message =
                Some("Picked up a backpack full of ammo!");
        }
        87 => {
            if !P_GiveWeapon(g, player, wp_bfg, false) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("You got the BFG9000!  Oh, yes.");
            sound = sfx_wpnup;
        }
        88 => {
            if !P_GiveWeapon(
                g,
                player,
                wp_chaingun,
                g.world.thinkers.mobj(special).flags & MF_DROPPED != 0,
            ) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("You got the chaingun!");
            sound = sfx_wpnup;
        }
        89 => {
            if !P_GiveWeapon(g, player, wp_chainsaw, false) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("A chainsaw!  Find some meat!");
            sound = sfx_wpnup;
        }
        90 => {
            if !P_GiveWeapon(g, player, wp_missile, false) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("You got the rocket launcher!");
            sound = sfx_wpnup;
        }
        91 => {
            if !P_GiveWeapon(g, player, wp_plasma, false) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("You got the plasma gun!");
            sound = sfx_wpnup;
        }
        92 => {
            if !P_GiveWeapon(
                g,
                player,
                wp_shotgun,
                g.world.thinkers.mobj(special).flags & MF_DROPPED != 0,
            ) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("You got the shotgun!");
            sound = sfx_wpnup;
        }
        93 => {
            if !P_GiveWeapon(
                g,
                player,
                wp_supershotgun,
                g.world.thinkers.mobj(special).flags & MF_DROPPED != 0,
            ) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("You got the super shotgun!");
            sound = sfx_wpnup;
        }
        _ => {
            panic!("P_SpecialThing: Unknown gettable thing");
        }
    }
    if g.world.thinkers.mobj(special).flags & MF_COUNTITEM != 0 {
        player.get_mut(&mut g.world.roster).itemcount += 1;
    }
    P_RemoveMobj(g, special);
    player.get_mut(&mut g.world.roster).bonuscount += BONUSADD;
    if player == PlayerRef::from_index(g.g_game.consoleplayer as i64) {
        S_StartSound(g, SoundOrigin::None, sound);
    }
}
pub fn P_KillMobj(g: &mut Sim, source: MobjRef, target: MobjRef) {
    g.world.thinkers.mobj_mut(target).flags &= !(MF_SHOOTABLE | MF_FLOAT | MF_SKULLFLY);
    if g.world.thinkers.mobj(target).type_0 != MT_SKULL as i32 as u32 {
        g.world.thinkers.mobj_mut(target).flags &= !(MF_NOGRAVITY);
    }
    g.world.thinkers.mobj_mut(target).flags |= MF_CORPSE | MF_DROPOFF;
    g.world.thinkers.mobj_mut(target).height >>= 2;
    if !source.is_none() && !g.world.thinkers.mobj(source).player.is_none() {
        if g.world.thinkers.mobj(target).flags & MF_COUNTKILL != 0 {
            (g.world.thinkers.mobj(source).player)
                .get_mut(&mut g.world.roster)
                .killcount += 1;
        }
        if !g.world.thinkers.mobj(target).player.is_none() {
            (g.world.thinkers.mobj(source).player)
                .get_mut(&mut g.world.roster)
                .frags[g.world.thinkers.mobj(target).player.index() as usize] += 1;
        }
    } else if !g.g_game.netgame && g.world.thinkers.mobj(target).flags & MF_COUNTKILL != 0 {
        g.world.roster.players[0_usize].killcount += 1;
    }
    if !g.world.thinkers.mobj(target).player.is_none() {
        if source.is_none() {
            (g.world.thinkers.mobj(target).player)
                .get_mut(&mut g.world.roster)
                .frags[g.world.thinkers.mobj(target).player.index() as usize] += 1;
        }
        g.world.thinkers.mobj_mut(target).flags &= !(MF_SOLID);
        (g.world.thinkers.mobj(target).player)
            .get_mut(&mut g.world.roster)
            .playerstate = PST_DEAD;
        P_DropWeapon(g, g.world.thinkers.mobj(target).player);
        if g.world.thinkers.mobj(target).player
            == PlayerRef::from_index((g.g_game.consoleplayer) as i64)
        {
            // the game ticker closes the automap after this tic
            g.g_game.stop_automap = true;
        }
    }
    if g.world.thinkers.mobj(target).health
        < -g.world.thinkers.mobj(target).info.get(&g.info).spawnhealth
        && g.world.thinkers.mobj(target).info.get(&g.info).xdeathstate != 0
    {
        P_SetMobjState(
            g,
            target,
            g.world.thinkers.mobj(target).info.get(&g.info).xdeathstate,
        );
    } else {
        P_SetMobjState(
            g,
            target,
            g.world.thinkers.mobj(target).info.get(&g.info).deathstate,
        );
    }
    g.world.thinkers.mobj_mut(target).tics -= P_Random(g) & 3;
    if g.world.thinkers.mobj(target).tics < 1 {
        g.world.thinkers.mobj_mut(target).tics = 1;
    }
    if g.doomstat.gameversion == exe_chex {
        return;
    }
    let item: mobjtype_t = match g.world.thinkers.mobj(target).type_0 {
        23 | 1 => MT_CLIP,
        2 => MT_SHOTGUN,
        10 => MT_CHAINGUN,
        _ => return,
    };
    let mo: MobjRef = P_SpawnMobj(
        g,
        g.world.thinkers.mobj(target).x,
        g.world.thinkers.mobj(target).y,
        Fixed(ONFLOORZ),
        item,
    );
    g.world.thinkers.mobj_mut(mo).flags |= MF_DROPPED;
}
pub fn P_DamageMobj(
    g: &mut Sim,
    target: MobjRef,
    inflictor: MobjRef,
    source: MobjRef,
    mut damage: i32,
) {
    let mut ang: Angle;
    let mut saved: i32;

    let mut thrust: Fixed;
    if g.world.thinkers.mobj(target).flags & MF_SHOOTABLE == 0 {
        return;
    }
    if g.world.thinkers.mobj(target).health <= 0 {
        return;
    }
    if g.world.thinkers.mobj(target).flags & MF_SKULLFLY != 0 {
        g.world.thinkers.mobj_mut(target).momz = Fixed(0);
        g.world.thinkers.mobj_mut(target).momy = g.world.thinkers.mobj(target).momz;
        g.world.thinkers.mobj_mut(target).momx = g.world.thinkers.mobj(target).momy;
    }
    let player: PlayerRef = g.world.thinkers.mobj(target).player;
    if !player.is_none() && g.g_game.gameskill == sk_baby {
        damage >>= 1;
    }
    if !inflictor.is_none()
        && g.world.thinkers.mobj(target).flags & MF_NOCLIP == 0
        && (source.is_none()
            || g.world.thinkers.mobj(source).player.is_none()
            || (g.world.thinkers.mobj(source).player)
                .get(&g.world.roster)
                .readyweapon
                != wp_chainsaw)
    {
        ang = R_PointToAngle2(
            g.world.thinkers.mobj(inflictor).x,
            g.world.thinkers.mobj(inflictor).y,
            g.world.thinkers.mobj(target).x,
            g.world.thinkers.mobj(target).y,
        );
        thrust = Fixed(
            damage * (FRACUNIT >> 3) * 100 / g.world.thinkers.mobj(target).info.get(&g.info).mass,
        );
        if damage < 40
            && damage > g.world.thinkers.mobj(target).health
            && g.world.thinkers.mobj(target).z - g.world.thinkers.mobj(inflictor).z > 64 * FRACUNIT
            && P_Random(g) & 1 != 0
        {
            ang = ang.wrapping_add(ANG180);
            thrust *= 4;
        }
        g.world.thinkers.mobj_mut(target).momx += thrust * ang.cos();
        g.world.thinkers.mobj_mut(target).momy += thrust * ang.sin();
    }
    if !player.is_none() {
        if g.world
            .thinkers
            .mobj(target)
            .subsector
            .get(&g.world.level)
            .sector
            .get(&g.world.level)
            .special as i32
            == 11
            && damage >= g.world.thinkers.mobj(target).health
        {
            damage = g.world.thinkers.mobj(target).health - 1;
        }
        if damage < 1000
            && (player.get(&g.world.roster).cheats & CF_GODMODE != 0
                || player.get(&g.world.roster).powers[pw_invulnerability] != 0)
        {
            return;
        }
        if player.get(&g.world.roster).armortype != 0 {
            if player.get(&g.world.roster).armortype == 1 {
                saved = damage / 3;
            } else {
                saved = damage / 2;
            }
            if player.get(&g.world.roster).armorpoints <= saved {
                saved = player.get(&g.world.roster).armorpoints;
                player.get_mut(&mut g.world.roster).armortype = 0;
            }
            player.get_mut(&mut g.world.roster).armorpoints -= saved;
            damage -= saved;
        }
        player.get_mut(&mut g.world.roster).health -= damage;
        if player.get(&g.world.roster).health < 0 {
            player.get_mut(&mut g.world.roster).health = 0;
        }
        player.get_mut(&mut g.world.roster).attacker = source;
        player.get_mut(&mut g.world.roster).damagecount += damage;
        if player.get(&g.world.roster).damagecount > 100 {
            player.get_mut(&mut g.world.roster).damagecount = 100;
        }
    }
    g.world.thinkers.mobj_mut(target).health -= damage;
    if g.world.thinkers.mobj(target).health <= 0 {
        P_KillMobj(g, source, target);
        return;
    }
    if P_Random(g) < g.world.thinkers.mobj(target).info.get(&g.info).painchance
        && g.world.thinkers.mobj(target).flags & MF_SKULLFLY == 0
    {
        g.world.thinkers.mobj_mut(target).flags |= MF_JUSTHIT;
        P_SetMobjState(
            g,
            target,
            g.world.thinkers.mobj(target).info.get(&g.info).painstate,
        );
    }
    g.world.thinkers.mobj_mut(target).reactiontime = 0;
    if (g.world.thinkers.mobj(target).threshold == 0
        || g.world.thinkers.mobj(target).type_0 == MT_VILE as i32 as u32)
        && !source.is_none()
        && source != target
        && g.world.thinkers.mobj(source).type_0 != MT_VILE as i32 as u32
    {
        g.world.thinkers.mobj_mut(target).target = source;
        g.world.thinkers.mobj_mut(target).threshold = BASETHRESHOLD;
        if g.world.thinkers.mobj(target).state
            == StateRef::from_index(g.world.thinkers.mobj(target).info.get(&g.info).spawnstate)
            && g.world.thinkers.mobj(target).info.get(&g.info).seestate != S_NULL
        {
            P_SetMobjState(
                g,
                target,
                g.world.thinkers.mobj(target).info.get(&g.info).seestate,
            );
        }
    }
}

pub static CLIPAMMO: [i32; 4] = [10, 4, 20, 1];
pub static MAXAMMO: [i32; 4] = [200, 50, 300, 50];
