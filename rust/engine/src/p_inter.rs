//! Object interaction: pickups, damage, kills (C: p_inter.c).
use crate::m_random::p_random;
use crate::p_mobj::{remove_mobj, set_mobj_state, spawn_mobj};
use crate::p_pspr::drop_weapon;
use crate::r_main::point_to_angle2;
use crate::s_sound::{s_start_sound, SoundOrigin};
use crate::sim::Sim;
use crate::types::MobjRef;
use crate::types::*;
pub fn give_ammo(g: &mut Sim, player: PlayerRef, ammo: AmmoType, mut num: i32) -> bool {
    if ammo == AmmoType::Noammo {
        return false;
    }
    if ammo > AmmoType::Count {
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
    if g.rules.gameskill == Skill::Baby || g.rules.gameskill == Skill::Nightmare {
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
        AmmoType::Clip => {
            if player.get(&g.world.roster).readyweapon == WeaponType::Fist {
                if player.get(&g.world.roster).weaponowned[WeaponType::Chaingun] {
                    player.get_mut(&mut g.world.roster).pendingweapon = WeaponType::Chaingun;
                } else {
                    player.get_mut(&mut g.world.roster).pendingweapon = WeaponType::Pistol;
                }
            }
        }
        AmmoType::Shell => {
            if (player.get(&g.world.roster).readyweapon == WeaponType::Fist
                || player.get(&g.world.roster).readyweapon == WeaponType::Pistol)
                && player.get(&g.world.roster).weaponowned[WeaponType::Shotgun]
            {
                player.get_mut(&mut g.world.roster).pendingweapon = WeaponType::Shotgun;
            }
        }
        AmmoType::Cell => {
            if (player.get(&g.world.roster).readyweapon == WeaponType::Fist
                || player.get(&g.world.roster).readyweapon == WeaponType::Pistol)
                && player.get(&g.world.roster).weaponowned[WeaponType::Plasma]
            {
                player.get_mut(&mut g.world.roster).pendingweapon = WeaponType::Plasma;
            }
        }
        AmmoType::Misl
            if player.get(&g.world.roster).readyweapon == WeaponType::Fist
                && player.get(&g.world.roster).weaponowned[WeaponType::Missile] =>
        {
            player.get_mut(&mut g.world.roster).pendingweapon = WeaponType::Missile;
        }
        _ => {}
    }
    true
}
pub fn give_weapon(g: &mut Sim, player: PlayerRef, weapon: WeaponType, dropped: bool) -> bool {
    let gaveammo: bool;
    let gaveweapon: bool;
    if g.rules.netgame && g.rules.deathmatch != 2 && !dropped {
        if player.get(&g.world.roster).weaponowned[weapon] {
            return false;
        }
        player.get_mut(&mut g.world.roster).bonuscount += BONUSADD;
        player.get_mut(&mut g.world.roster).weaponowned[weapon] = true;
        if g.rules.deathmatch != 0 {
            give_ammo(g, player, crate::d_items::WEAPONINFO[weapon].ammo, 5);
        } else {
            give_ammo(g, player, crate::d_items::WEAPONINFO[weapon].ammo, 2);
        }
        player.get_mut(&mut g.world.roster).pendingweapon = weapon;
        if player == PlayerRef::from_index(g.rules.consoleplayer) {
            s_start_sound(g, SoundOrigin::None, SFX_WPNUP);
        }
        return false;
    }
    if crate::d_items::WEAPONINFO[weapon].ammo != AmmoType::Noammo {
        if dropped {
            gaveammo = give_ammo(g, player, crate::d_items::WEAPONINFO[weapon].ammo, 1);
        } else {
            gaveammo = give_ammo(g, player, crate::d_items::WEAPONINFO[weapon].ammo, 2);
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
pub fn give_body(g: &mut Sim, player: PlayerRef, num: i32) -> bool {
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
pub fn give_armor(g: &mut Sim, player: PlayerRef, armortype: i32) -> bool {
    let hits: i32 = armortype * 100;
    if player.get(&g.world.roster).armorpoints >= hits {
        return false;
    }
    player.get_mut(&mut g.world.roster).armortype = armortype;
    player.get_mut(&mut g.world.roster).armorpoints = hits;
    true
}
pub fn give_card(g: &mut Sim, player: PlayerRef, card: Card) {
    if player.get(&g.world.roster).cards[card] {
        return;
    }
    player.get_mut(&mut g.world.roster).bonuscount = BONUSADD;
    player.get_mut(&mut g.world.roster).cards[card] = true;
}
pub fn give_power(g: &mut Sim, player: PlayerRef, power: PowerType) -> bool {
    if power == PowerType::Invulnerability {
        player.get_mut(&mut g.world.roster).powers[power] = INVULNTICS;
        return true;
    }
    if power == PowerType::Invisibility {
        player.get_mut(&mut g.world.roster).powers[power] = INVISTICS;
        g.world
            .thinkers
            .mobj_mut(player.get(&g.world.roster).mo)
            .flags |= MobjFlags::SHADOW;
        return true;
    }
    if power == PowerType::Infrared {
        player.get_mut(&mut g.world.roster).powers[power] = INFRATICS;
        return true;
    }
    if power == PowerType::Ironfeet {
        player.get_mut(&mut g.world.roster).powers[power] = IRONTICS;
        return true;
    }
    if power == PowerType::Strength {
        give_body(g, player, 100);
        player.get_mut(&mut g.world.roster).powers[power] = 1;
        return true;
    }
    if player.get(&g.world.roster).powers[power] != 0 {
        return false;
    }
    player.get_mut(&mut g.world.roster).powers[power] = 1;
    true
}
pub fn touch_special_thing(g: &mut Sim, special: MobjRef, toucher: MobjRef) {
    let delta: Fixed = g.world.thinkers.mobj(special).z - g.world.thinkers.mobj(toucher).z;
    if delta > g.world.thinkers.mobj(toucher).height || delta < -8 * FRACUNIT {
        return;
    }
    let mut sound: SfxId = SFX_ITEMUP;
    let player: PlayerRef = g.world.thinkers.mobj(toucher).player;
    if g.world.thinkers.mobj(toucher).health <= 0 {
        return;
    }
    match g.world.thinkers.mobj(special).sprite {
        SpriteNum::Arm1 => {
            if !give_armor(g, player, DEH_GREEN_ARMOR_CLASS) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Picked up the armor.");
        }
        SpriteNum::Arm2 => {
            if !give_armor(g, player, DEH_BLUE_ARMOR_CLASS) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Picked up the MegaArmor!");
        }
        SpriteNum::Bon1 => {
            player.get_mut(&mut g.world.roster).health += 1;
            if player.get(&g.world.roster).health > DEH_MAX_HEALTH {
                player.get_mut(&mut g.world.roster).health = DEH_MAX_HEALTH;
            }
            g.world
                .thinkers
                .mobj_mut(player.get(&g.world.roster).mo)
                .health = player.get(&g.world.roster).health;
            player.get_mut(&mut g.world.roster).message = Some("Picked up a health bonus.");
        }
        SpriteNum::Bon2 => {
            player.get_mut(&mut g.world.roster).armorpoints += 1;
            if player.get(&g.world.roster).armorpoints > DEH_MAX_ARMOR {
                player.get_mut(&mut g.world.roster).armorpoints = DEH_MAX_ARMOR;
            }
            if player.get(&g.world.roster).armortype == 0 {
                player.get_mut(&mut g.world.roster).armortype = 1;
            }
            player.get_mut(&mut g.world.roster).message = Some("Picked up an armor bonus.");
        }
        SpriteNum::Soul => {
            player.get_mut(&mut g.world.roster).health += DEH_SOULSPHERE_HEALTH;
            if player.get(&g.world.roster).health > DEH_MAX_SOULSPHERE {
                player.get_mut(&mut g.world.roster).health = DEH_MAX_SOULSPHERE;
            }
            g.world
                .thinkers
                .mobj_mut(player.get(&g.world.roster).mo)
                .health = player.get(&g.world.roster).health;
            player.get_mut(&mut g.world.roster).message = Some("Supercharge!");
            sound = SFX_GETPOW;
        }
        SpriteNum::Mega => {
            if g.doomstat.gamemode != GameMode::Commercial {
                return;
            }
            player.get_mut(&mut g.world.roster).health = DEH_MEGASPHERE_HEALTH;
            g.world
                .thinkers
                .mobj_mut(player.get(&g.world.roster).mo)
                .health = player.get(&g.world.roster).health;
            give_armor(g, player, 2);
            player.get_mut(&mut g.world.roster).message = Some("MegaSphere!");
            sound = SFX_GETPOW;
        }
        SpriteNum::Bkey => {
            if !player.get(&g.world.roster).cards[Card::Bluecard] {
                player.get_mut(&mut g.world.roster).message = Some("Picked up a blue keycard.");
            }
            give_card(g, player, Card::Bluecard);
            if !(!g.rules.netgame) {
                return;
            }
        }
        SpriteNum::Ykey => {
            if !player.get(&g.world.roster).cards[Card::Yellowcard] {
                player.get_mut(&mut g.world.roster).message = Some("Picked up a yellow keycard.");
            }
            give_card(g, player, Card::Yellowcard);
            if !(!g.rules.netgame) {
                return;
            }
        }
        SpriteNum::Rkey => {
            if !player.get(&g.world.roster).cards[Card::Redcard] {
                player.get_mut(&mut g.world.roster).message = Some("Picked up a red keycard.");
            }
            give_card(g, player, Card::Redcard);
            if !(!g.rules.netgame) {
                return;
            }
        }
        SpriteNum::Bsku => {
            if !player.get(&g.world.roster).cards[Card::Blueskull] {
                player.get_mut(&mut g.world.roster).message = Some("Picked up a blue skull key.");
            }
            give_card(g, player, Card::Blueskull);
            if !(!g.rules.netgame) {
                return;
            }
        }
        SpriteNum::Ysku => {
            if !player.get(&g.world.roster).cards[Card::Yellowskull] {
                player.get_mut(&mut g.world.roster).message = Some("Picked up a yellow skull key.");
            }
            give_card(g, player, Card::Yellowskull);
            if !(!g.rules.netgame) {
                return;
            }
        }
        SpriteNum::Rsku => {
            if !player.get(&g.world.roster).cards[Card::Redskull] {
                player.get_mut(&mut g.world.roster).message = Some("Picked up a red skull key.");
            }
            give_card(g, player, Card::Redskull);
            if !(!g.rules.netgame) {
                return;
            }
        }
        SpriteNum::Stim => {
            if !give_body(g, player, 10) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Picked up a stimpack.");
        }
        SpriteNum::Medi => {
            if !give_body(g, player, 25) {
                return;
            }
            if player.get(&g.world.roster).health < 25 {
                player.get_mut(&mut g.world.roster).message =
                    Some("Picked up a medikit that you REALLY need!");
            } else {
                player.get_mut(&mut g.world.roster).message = Some("Picked up a medikit.");
            }
        }
        SpriteNum::Pinv => {
            if !give_power(g, player, PowerType::Invulnerability) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Invulnerability!");
            sound = SFX_GETPOW;
        }
        SpriteNum::Pstr => {
            if !give_power(g, player, PowerType::Strength) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Berserk!");
            if player.get(&g.world.roster).readyweapon != WeaponType::Fist {
                player.get_mut(&mut g.world.roster).pendingweapon = WeaponType::Fist;
            }
            sound = SFX_GETPOW;
        }
        SpriteNum::Pins => {
            if !give_power(g, player, PowerType::Invisibility) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Partial Invisibility");
            sound = SFX_GETPOW;
        }
        SpriteNum::Suit => {
            if !give_power(g, player, PowerType::Ironfeet) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Radiation Shielding Suit");
            sound = SFX_GETPOW;
        }
        SpriteNum::Pmap => {
            if !give_power(g, player, PowerType::Allmap) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Computer Area Map");
            sound = SFX_GETPOW;
        }
        SpriteNum::Pvis => {
            if !give_power(g, player, PowerType::Infrared) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Light Amplification Visor");
            sound = SFX_GETPOW;
        }
        SpriteNum::Clip => {
            if g.world
                .thinkers
                .mobj(special)
                .flags
                .intersects(MobjFlags::DROPPED)
            {
                if !give_ammo(g, player, AmmoType::Clip, 0) {
                    return;
                }
            } else if !give_ammo(g, player, AmmoType::Clip, 1) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Picked up a clip.");
        }
        SpriteNum::Ammo => {
            if !give_ammo(g, player, AmmoType::Clip, 5) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Picked up a box of bullets.");
        }
        SpriteNum::Rock => {
            if !give_ammo(g, player, AmmoType::Misl, 1) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Picked up a rocket.");
        }
        SpriteNum::Brok => {
            if !give_ammo(g, player, AmmoType::Misl, 5) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Picked up a box of rockets.");
        }
        SpriteNum::Cell => {
            if !give_ammo(g, player, AmmoType::Cell, 1) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Picked up an energy cell.");
        }
        SpriteNum::Celp => {
            if !give_ammo(g, player, AmmoType::Cell, 5) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Picked up an energy cell pack.");
        }
        SpriteNum::Shel => {
            if !give_ammo(g, player, AmmoType::Shell, 1) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("Picked up 4 shotgun shells.");
        }
        SpriteNum::Sbox => {
            if !give_ammo(g, player, AmmoType::Shell, 5) {
                return;
            }
            player.get_mut(&mut g.world.roster).message =
                Some("Picked up a box of shotgun shells.");
        }
        SpriteNum::Bpak => {
            if !player.get(&g.world.roster).backpack {
                for i in 0..AMMO_COUNT {
                    player.get_mut(&mut g.world.roster).maxammo[i] *= 2;
                }
                player.get_mut(&mut g.world.roster).backpack = true;
            }
            for ammo in [
                AmmoType::Clip,
                AmmoType::Shell,
                AmmoType::Cell,
                AmmoType::Misl,
            ] {
                give_ammo(g, player, ammo, 1);
            }
            player.get_mut(&mut g.world.roster).message =
                Some("Picked up a backpack full of ammo!");
        }
        SpriteNum::Bfug => {
            if !give_weapon(g, player, WeaponType::Bfg, false) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("You got the BFG9000!  Oh, yes.");
            sound = SFX_WPNUP;
        }
        SpriteNum::Mgun => {
            if !give_weapon(
                g,
                player,
                WeaponType::Chaingun,
                g.world
                    .thinkers
                    .mobj(special)
                    .flags
                    .intersects(MobjFlags::DROPPED),
            ) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("You got the chaingun!");
            sound = SFX_WPNUP;
        }
        SpriteNum::Csaw => {
            if !give_weapon(g, player, WeaponType::Chainsaw, false) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("A chainsaw!  Find some meat!");
            sound = SFX_WPNUP;
        }
        SpriteNum::Laun => {
            if !give_weapon(g, player, WeaponType::Missile, false) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("You got the rocket launcher!");
            sound = SFX_WPNUP;
        }
        SpriteNum::Plas => {
            if !give_weapon(g, player, WeaponType::Plasma, false) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("You got the plasma gun!");
            sound = SFX_WPNUP;
        }
        SpriteNum::Shot => {
            if !give_weapon(
                g,
                player,
                WeaponType::Shotgun,
                g.world
                    .thinkers
                    .mobj(special)
                    .flags
                    .intersects(MobjFlags::DROPPED),
            ) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("You got the shotgun!");
            sound = SFX_WPNUP;
        }
        SpriteNum::Sgn2 => {
            if !give_weapon(
                g,
                player,
                WeaponType::Supershotgun,
                g.world
                    .thinkers
                    .mobj(special)
                    .flags
                    .intersects(MobjFlags::DROPPED),
            ) {
                return;
            }
            player.get_mut(&mut g.world.roster).message = Some("You got the super shotgun!");
            sound = SFX_WPNUP;
        }
        _ => {
            panic!("P_SpecialThing: Unknown gettable thing");
        }
    }
    if g.world
        .thinkers
        .mobj(special)
        .flags
        .intersects(MobjFlags::COUNTITEM)
    {
        player.get_mut(&mut g.world.roster).itemcount += 1;
    }
    remove_mobj(g, special);
    player.get_mut(&mut g.world.roster).bonuscount += BONUSADD;
    if player == PlayerRef::from_index(g.rules.consoleplayer) {
        s_start_sound(g, SoundOrigin::None, sound);
    }
}
pub fn kill_mobj(g: &mut Sim, source: MobjRef, target: MobjRef) {
    g.world
        .thinkers
        .mobj_mut(target)
        .flags
        .remove(MobjFlags::SHOOTABLE | MobjFlags::FLOAT | MobjFlags::SKULLFLY);
    if g.world.thinkers.mobj(target).type_0 != MobjKind::Skull {
        g.world
            .thinkers
            .mobj_mut(target)
            .flags
            .remove(MobjFlags::NOGRAVITY);
    }
    g.world.thinkers.mobj_mut(target).flags |= MobjFlags::CORPSE | MobjFlags::DROPOFF;
    g.world.thinkers.mobj_mut(target).height >>= 2;
    if !source.is_none() && !g.world.thinkers.mobj(source).player.is_none() {
        if g.world
            .thinkers
            .mobj(target)
            .flags
            .intersects(MobjFlags::COUNTKILL)
        {
            (g.world.thinkers.mobj(source).player)
                .get_mut(&mut g.world.roster)
                .killcount += 1;
        }
        if !g.world.thinkers.mobj(target).player.is_none() {
            (g.world.thinkers.mobj(source).player)
                .get_mut(&mut g.world.roster)
                .frags[g.world.thinkers.mobj(target).player.index()] += 1;
        }
    } else if !g.rules.netgame
        && g.world
            .thinkers
            .mobj(target)
            .flags
            .intersects(MobjFlags::COUNTKILL)
    {
        g.world.roster.players[0_usize].killcount += 1;
    }
    if !g.world.thinkers.mobj(target).player.is_none() {
        if source.is_none() {
            (g.world.thinkers.mobj(target).player)
                .get_mut(&mut g.world.roster)
                .frags[g.world.thinkers.mobj(target).player.index()] += 1;
        }
        g.world
            .thinkers
            .mobj_mut(target)
            .flags
            .remove(MobjFlags::SOLID);
        (g.world.thinkers.mobj(target).player)
            .get_mut(&mut g.world.roster)
            .playerstate = PlayerState::Dead;
        drop_weapon(g, g.world.thinkers.mobj(target).player);
        if g.world.thinkers.mobj(target).player == PlayerRef::from_index(g.rules.consoleplayer) {
            // the game ticker closes the automap after this tic
            g.requests.stop_automap = true;
        }
    }
    if g.world.thinkers.mobj(target).health
        < -g.world.thinkers.mobj(target).info.get(g.info).spawnhealth
        && g.world.thinkers.mobj(target).info.get(g.info).xdeathstate != 0
    {
        set_mobj_state(
            g,
            target,
            g.world.thinkers.mobj(target).info.get(g.info).xdeathstate,
        );
    } else {
        set_mobj_state(
            g,
            target,
            g.world.thinkers.mobj(target).info.get(g.info).deathstate,
        );
    }
    g.world.thinkers.mobj_mut(target).tics -= p_random(g) & 3;
    if g.world.thinkers.mobj(target).tics < 1 {
        g.world.thinkers.mobj_mut(target).tics = 1;
    }
    if g.doomstat.gameversion == GameVersion::Chex {
        return;
    }
    let item: MobjKind = match g.world.thinkers.mobj(target).type_0 {
        MobjKind::Wolfss | MobjKind::Possessed => MobjKind::Clip,
        MobjKind::Shotguy => MobjKind::Shotgun,
        MobjKind::Chainguy => MobjKind::Chaingun,
        _ => return,
    };
    let mo: MobjRef = spawn_mobj(
        g,
        g.world.thinkers.mobj(target).x,
        g.world.thinkers.mobj(target).y,
        Fixed(ONFLOORZ),
        item,
    );
    g.world.thinkers.mobj_mut(mo).flags |= MobjFlags::DROPPED;
}
pub fn damage_mobj(
    g: &mut Sim,
    target: MobjRef,
    inflictor: MobjRef,
    source: MobjRef,
    mut damage: i32,
) {
    if !g
        .world
        .thinkers
        .mobj(target)
        .flags
        .intersects(MobjFlags::SHOOTABLE)
    {
        return;
    }
    if g.world.thinkers.mobj(target).health <= 0 {
        return;
    }
    if g.world
        .thinkers
        .mobj(target)
        .flags
        .intersects(MobjFlags::SKULLFLY)
    {
        g.world.thinkers.mobj_mut(target).momz = Fixed(0);
        g.world.thinkers.mobj_mut(target).momy = g.world.thinkers.mobj(target).momz;
        g.world.thinkers.mobj_mut(target).momx = g.world.thinkers.mobj(target).momy;
    }
    let player: PlayerRef = g.world.thinkers.mobj(target).player;
    if !player.is_none() && g.rules.gameskill == Skill::Baby {
        damage >>= 1;
    }
    if !inflictor.is_none()
        && !g
            .world
            .thinkers
            .mobj(target)
            .flags
            .intersects(MobjFlags::NOCLIP)
        && (source.is_none()
            || g.world.thinkers.mobj(source).player.is_none()
            || (g.world.thinkers.mobj(source).player)
                .get(&g.world.roster)
                .readyweapon
                != WeaponType::Chainsaw)
    {
        let mut ang: Angle = point_to_angle2(
            g.world.thinkers.mobj(inflictor).x,
            g.world.thinkers.mobj(inflictor).y,
            g.world.thinkers.mobj(target).x,
            g.world.thinkers.mobj(target).y,
        );
        let mut thrust: Fixed = Fixed(
            damage * (FRACUNIT >> 3) * 100 / g.world.thinkers.mobj(target).info.get(g.info).mass,
        );
        if damage < 40
            && damage > g.world.thinkers.mobj(target).health
            && g.world.thinkers.mobj(target).z - g.world.thinkers.mobj(inflictor).z > 64 * FRACUNIT
            && p_random(g) & 1 != 0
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
            .special
            == SectorSpecial::DAMAGE_20_AND_EXIT
            && damage >= g.world.thinkers.mobj(target).health
        {
            damage = g.world.thinkers.mobj(target).health - 1;
        }
        if damage < 1000
            && (player
                .get(&g.world.roster)
                .cheats
                .intersects(CheatFlags::GODMODE)
                || player.get(&g.world.roster).powers[PowerType::Invulnerability] != 0)
        {
            return;
        }
        if player.get(&g.world.roster).armortype != 0 {
            let mut saved: i32;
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
        kill_mobj(g, source, target);
        return;
    }
    if p_random(g) < g.world.thinkers.mobj(target).info.get(g.info).painchance
        && !g
            .world
            .thinkers
            .mobj(target)
            .flags
            .intersects(MobjFlags::SKULLFLY)
    {
        g.world.thinkers.mobj_mut(target).flags |= MobjFlags::JUSTHIT;
        set_mobj_state(
            g,
            target,
            g.world.thinkers.mobj(target).info.get(g.info).painstate,
        );
    }
    g.world.thinkers.mobj_mut(target).reactiontime = 0;
    if (g.world.thinkers.mobj(target).threshold == 0
        || g.world.thinkers.mobj(target).type_0 == MobjKind::Vile)
        && !source.is_none()
        && source != target
        && g.world.thinkers.mobj(source).type_0 != MobjKind::Vile
    {
        g.world.thinkers.mobj_mut(target).target = source;
        g.world.thinkers.mobj_mut(target).threshold = BASETHRESHOLD;
        if g.world.thinkers.mobj(target).state
            == StateRef::from_index(g.world.thinkers.mobj(target).info.get(g.info).spawnstate)
            && g.world.thinkers.mobj(target).info.get(g.info).seestate != S_NULL
        {
            set_mobj_state(
                g,
                target,
                g.world.thinkers.mobj(target).info.get(g.info).seestate,
            );
        }
    }
}

pub static CLIPAMMO: [i32; 4] = [10, 4, 20, 1];
pub static MAXAMMO: [i32; 4] = [200, 50, 300, 50];

pub const SFX_WPNUP: SfxId = 33;
pub const SFX_ITEMUP: SfxId = 32;
pub const IRONTICS: i32 = 2100;
pub const INFRATICS: i32 = 4200;
pub const INVISTICS: i32 = 2100;
pub const INVULNTICS: i32 = 1050;
pub const DEH_DEFAULT_MAX_HEALTH: i32 = 200;
pub const DEH_DEFAULT_MAX_ARMOR: i32 = 200;
pub const DEH_DEFAULT_GREEN_ARMOR_CLASS: i32 = 1;
pub const DEH_DEFAULT_BLUE_ARMOR_CLASS: i32 = 2;
pub const DEH_DEFAULT_MAX_SOULSPHERE: i32 = 200;
pub const DEH_DEFAULT_SOULSPHERE_HEALTH: i32 = 100;
pub const DEH_DEFAULT_MEGASPHERE_HEALTH: i32 = 200;
pub const DEH_MAX_HEALTH: i32 = DEH_DEFAULT_MAX_HEALTH;
pub const DEH_MAX_ARMOR: i32 = DEH_DEFAULT_MAX_ARMOR;
pub const DEH_GREEN_ARMOR_CLASS: i32 = DEH_DEFAULT_GREEN_ARMOR_CLASS;
pub const DEH_BLUE_ARMOR_CLASS: i32 = DEH_DEFAULT_BLUE_ARMOR_CLASS;
pub const DEH_MAX_SOULSPHERE: i32 = DEH_DEFAULT_MAX_SOULSPHERE;
pub const DEH_SOULSPHERE_HEALTH: i32 = DEH_DEFAULT_SOULSPHERE_HEALTH;
pub const DEH_MEGASPHERE_HEALTH: i32 = DEH_DEFAULT_MEGASPHERE_HEALTH;
pub const MAXHEALTH: i32 = 100;
pub const BASETHRESHOLD: i32 = 100;
pub const BONUSADD: i32 = 6;
