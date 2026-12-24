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
    if g.world.roster[player].ammo[ammo] == g.world.roster[player].maxammo[ammo] {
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
    let oldammo: i32 = g.world.roster[player].ammo[ammo];
    g.world.roster[player].ammo[ammo] += num;
    if g.world.roster[player].ammo[ammo] > g.world.roster[player].maxammo[ammo] {
        g.world.roster[player].ammo[ammo] = g.world.roster[player].maxammo[ammo];
    }
    if oldammo != 0 {
        return true;
    }
    match ammo {
        AmmoType::Clip => {
            if g.world.roster[player].readyweapon == WeaponType::Fist {
                if g.world.roster[player].weaponowned[WeaponType::Chaingun] {
                    g.world.roster[player].pendingweapon = WeaponType::Chaingun;
                } else {
                    g.world.roster[player].pendingweapon = WeaponType::Pistol;
                }
            }
        }
        AmmoType::Shell => {
            if (g.world.roster[player].readyweapon == WeaponType::Fist
                || g.world.roster[player].readyweapon == WeaponType::Pistol)
                && g.world.roster[player].weaponowned[WeaponType::Shotgun]
            {
                g.world.roster[player].pendingweapon = WeaponType::Shotgun;
            }
        }
        AmmoType::Cell => {
            if (g.world.roster[player].readyweapon == WeaponType::Fist
                || g.world.roster[player].readyweapon == WeaponType::Pistol)
                && g.world.roster[player].weaponowned[WeaponType::Plasma]
            {
                g.world.roster[player].pendingweapon = WeaponType::Plasma;
            }
        }
        AmmoType::Misl
            if g.world.roster[player].readyweapon == WeaponType::Fist
                && g.world.roster[player].weaponowned[WeaponType::Missile] =>
        {
            g.world.roster[player].pendingweapon = WeaponType::Missile;
        }
        _ => {}
    }
    true
}
pub fn give_weapon(g: &mut Sim, player: PlayerRef, weapon: WeaponType, dropped: bool) -> bool {
    let gaveammo: bool;
    let gaveweapon: bool;
    if g.rules.netgame && g.rules.deathmatch != 2 && !dropped {
        if g.world.roster[player].weaponowned[weapon] {
            return false;
        }
        g.world.roster[player].bonuscount += BONUSADD;
        g.world.roster[player].weaponowned[weapon] = true;
        if g.rules.deathmatch != 0 {
            give_ammo(g, player, crate::d_items::WEAPONINFO[weapon].ammo, 5);
        } else {
            give_ammo(g, player, crate::d_items::WEAPONINFO[weapon].ammo, 2);
        }
        g.world.roster[player].pendingweapon = weapon;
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
    if g.world.roster[player].weaponowned[weapon] {
        gaveweapon = false;
    } else {
        gaveweapon = true;
        g.world.roster[player].weaponowned[weapon] = true;
        g.world.roster[player].pendingweapon = weapon;
    }
    gaveweapon || gaveammo
}
pub fn give_body(world: &mut crate::world::World, player: PlayerRef, num: i32) -> bool {
    if world.roster[player].health >= MAXHEALTH {
        return false;
    }
    world.roster[player].health += num;
    if world.roster[player].health > MAXHEALTH {
        world.roster[player].health = MAXHEALTH;
    }
    world.player_mobj_mut(player).health = world.roster[player].health;
    true
}
pub fn give_armor(
    roster: &mut crate::roster::RosterState,
    player: PlayerRef,
    armortype: i32,
) -> bool {
    let hits: i32 = armortype * 100;
    if roster[player].armorpoints >= hits {
        return false;
    }
    roster[player].armortype = armortype;
    roster[player].armorpoints = hits;
    true
}
pub fn give_card(roster: &mut crate::roster::RosterState, player: PlayerRef, card: Card) {
    if roster[player].cards[card] {
        return;
    }
    roster[player].bonuscount = BONUSADD;
    roster[player].cards[card] = true;
}
pub fn give_power(g: &mut Sim, player: PlayerRef, power: PowerType) -> bool {
    if power == PowerType::Invulnerability {
        g.world.roster[player].powers[power] = INVULNTICS;
        return true;
    }
    if power == PowerType::Invisibility {
        g.world.roster[player].powers[power] = INVISTICS;
        g.world.player_mobj_mut(player).flags |= MobjFlags::SHADOW;
        return true;
    }
    if power == PowerType::Infrared {
        g.world.roster[player].powers[power] = INFRATICS;
        return true;
    }
    if power == PowerType::Ironfeet {
        g.world.roster[player].powers[power] = IRONTICS;
        return true;
    }
    if power == PowerType::Strength {
        give_body(g.world, player, 100);
        g.world.roster[player].powers[power] = 1;
        return true;
    }
    if g.world.roster[player].powers[power] != 0 {
        return false;
    }
    g.world.roster[player].powers[power] = 1;
    true
}
fn set_message(roster: &mut crate::roster::RosterState, player: PlayerRef, message: &'static str) {
    roster[player].message = Some(message);
}

fn health_of_thing_follows_player(
    roster: &mut crate::roster::RosterState,
    thinkers: &mut crate::p_tick::Thinkers,
    player: PlayerRef,
) {
    let player = &roster[player];
    thinkers[player.mo].health = player.health;
}

/// The `pick_up_*` functions return the sound to play, or `None` if the thing stays.
fn pick_up_health_or_armor(g: &mut Sim, player: PlayerRef, sprite: SpriteNum) -> Option<SfxId> {
    let (message, sound) = match sprite {
        SpriteNum::Arm1 => {
            if !give_armor(&mut g.world.roster, player, DEH_GREEN_ARMOR_CLASS) {
                return None;
            }
            ("Picked up the armor.", SFX_ITEMUP)
        }
        SpriteNum::Arm2 => {
            if !give_armor(&mut g.world.roster, player, DEH_BLUE_ARMOR_CLASS) {
                return None;
            }
            ("Picked up the MegaArmor!", SFX_ITEMUP)
        }
        SpriteNum::Bon1 => {
            let p = &mut g.world.roster[player];
            p.health = (p.health + 1).min(DEH_MAX_HEALTH);
            health_of_thing_follows_player(&mut g.world.roster, &mut g.world.thinkers, player);
            ("Picked up a health bonus.", SFX_ITEMUP)
        }
        SpriteNum::Bon2 => {
            let p = &mut g.world.roster[player];
            p.armorpoints = (p.armorpoints + 1).min(DEH_MAX_ARMOR);
            if p.armortype == 0 {
                p.armortype = 1;
            }
            ("Picked up an armor bonus.", SFX_ITEMUP)
        }
        SpriteNum::Soul => {
            let p = &mut g.world.roster[player];
            p.health = (p.health + DEH_SOULSPHERE_HEALTH).min(DEH_MAX_SOULSPHERE);
            health_of_thing_follows_player(&mut g.world.roster, &mut g.world.thinkers, player);
            ("Supercharge!", SFX_GETPOW)
        }
        SpriteNum::Mega => {
            if g.doomstat.gamemode != GameMode::Commercial {
                return None;
            }
            g.world.roster[player].health = DEH_MEGASPHERE_HEALTH;
            health_of_thing_follows_player(&mut g.world.roster, &mut g.world.thinkers, player);
            give_armor(&mut g.world.roster, player, 2);
            ("MegaSphere!", SFX_GETPOW)
        }
        SpriteNum::Stim => {
            if !give_body(g.world, player, 10) {
                return None;
            }
            ("Picked up a stimpack.", SFX_ITEMUP)
        }
        SpriteNum::Medi => {
            if !give_body(g.world, player, 25) {
                return None;
            }
            // Tests the health after the medikit, as vanilla does.
            if g.world.roster[player].health < 25 {
                ("Picked up a medikit that you REALLY need!", SFX_ITEMUP)
            } else {
                ("Picked up a medikit.", SFX_ITEMUP)
            }
        }
        _ => unreachable!("not health or armor: {sprite:?}"),
    };
    set_message(&mut g.world.roster, player, message);
    Some(sound)
}

/// Keys show their message only the first time and stay for the others in a net game.
fn pick_up_key(g: &mut Sim, player: PlayerRef, sprite: SpriteNum) -> Option<SfxId> {
    let (card, message) = match sprite {
        SpriteNum::Bkey => (Card::Bluecard, "Picked up a blue keycard."),
        SpriteNum::Ykey => (Card::Yellowcard, "Picked up a yellow keycard."),
        SpriteNum::Rkey => (Card::Redcard, "Picked up a red keycard."),
        SpriteNum::Bsku => (Card::Blueskull, "Picked up a blue skull key."),
        SpriteNum::Ysku => (Card::Yellowskull, "Picked up a yellow skull key."),
        SpriteNum::Rsku => (Card::Redskull, "Picked up a red skull key."),
        _ => unreachable!("not a key: {sprite:?}"),
    };
    if !g.world.roster[player].cards[card] {
        set_message(&mut g.world.roster, player, message);
    }
    give_card(&mut g.world.roster, player, card);
    (!g.rules.netgame).then_some(SFX_ITEMUP)
}

fn pick_up_power(g: &mut Sim, player: PlayerRef, sprite: SpriteNum) -> Option<SfxId> {
    let (power, message) = match sprite {
        SpriteNum::Pinv => (PowerType::Invulnerability, "Invulnerability!"),
        SpriteNum::Pstr => (PowerType::Strength, "Berserk!"),
        SpriteNum::Pins => (PowerType::Invisibility, "Partial Invisibility"),
        SpriteNum::Suit => (PowerType::Ironfeet, "Radiation Shielding Suit"),
        SpriteNum::Pmap => (PowerType::Allmap, "Computer Area Map"),
        SpriteNum::Pvis => (PowerType::Infrared, "Light Amplification Visor"),
        _ => unreachable!("not a power: {sprite:?}"),
    };
    if !give_power(g, player, power) {
        return None;
    }
    if power == PowerType::Strength {
        let p = &mut g.world.roster[player];
        if p.readyweapon != WeaponType::Fist {
            p.pendingweapon = WeaponType::Fist;
        }
    }
    set_message(&mut g.world.roster, player, message);
    Some(SFX_GETPOW)
}

fn pick_up_ammo(g: &mut Sim, player: PlayerRef, sprite: SpriteNum, dropped: bool) -> Option<SfxId> {
    // The number of clips; 0 is half of one.
    let (ammo, clips, message) = match sprite {
        SpriteNum::Clip => (AmmoType::Clip, i32::from(!dropped), "Picked up a clip."),
        SpriteNum::Ammo => (AmmoType::Clip, 5, "Picked up a box of bullets."),
        SpriteNum::Rock => (AmmoType::Misl, 1, "Picked up a rocket."),
        SpriteNum::Brok => (AmmoType::Misl, 5, "Picked up a box of rockets."),
        SpriteNum::Cell => (AmmoType::Cell, 1, "Picked up an energy cell."),
        SpriteNum::Celp => (AmmoType::Cell, 5, "Picked up an energy cell pack."),
        SpriteNum::Shel => (AmmoType::Shell, 1, "Picked up 4 shotgun shells."),
        SpriteNum::Sbox => (AmmoType::Shell, 5, "Picked up a box of shotgun shells."),
        _ => unreachable!("not ammo: {sprite:?}"),
    };
    if !give_ammo(g, player, ammo, clips) {
        return None;
    }
    set_message(&mut g.world.roster, player, message);
    Some(SFX_ITEMUP)
}

/// A backpack doubles what can be carried, once, and holds a clip of each ammo.
fn pick_up_backpack(g: &mut Sim, player: PlayerRef) -> Option<SfxId> {
    let p = &mut g.world.roster[player];
    if !p.backpack {
        for max in &mut p.maxammo {
            *max *= 2;
        }
        p.backpack = true;
    }
    for ammo in [
        AmmoType::Clip,
        AmmoType::Shell,
        AmmoType::Cell,
        AmmoType::Misl,
    ] {
        give_ammo(g, player, ammo, 1);
    }
    set_message(
        &mut g.world.roster,
        player,
        "Picked up a backpack full of ammo!",
    );
    Some(SFX_ITEMUP)
}

fn pick_up_weapon(
    g: &mut Sim,
    player: PlayerRef,
    sprite: SpriteNum,
    dropped: bool,
) -> Option<SfxId> {
    // Only the guns monsters drop give less ammo when dropped.
    let (weapon, dropped, message) = match sprite {
        SpriteNum::Bfug => (WeaponType::Bfg, false, "You got the BFG9000!  Oh, yes."),
        SpriteNum::Mgun => (WeaponType::Chaingun, dropped, "You got the chaingun!"),
        SpriteNum::Csaw => (WeaponType::Chainsaw, false, "A chainsaw!  Find some meat!"),
        SpriteNum::Laun => (WeaponType::Missile, false, "You got the rocket launcher!"),
        SpriteNum::Plas => (WeaponType::Plasma, false, "You got the plasma gun!"),
        SpriteNum::Shot => (WeaponType::Shotgun, dropped, "You got the shotgun!"),
        SpriteNum::Sgn2 => (
            WeaponType::Supershotgun,
            dropped,
            "You got the super shotgun!",
        ),
        _ => unreachable!("not a weapon: {sprite:?}"),
    };
    if !give_weapon(g, player, weapon, dropped) {
        return None;
    }
    set_message(&mut g.world.roster, player, message);
    Some(SFX_WPNUP)
}

pub fn touch_special_thing(g: &mut Sim, special: MobjRef, toucher: MobjRef) {
    let delta: Fixed = g.world.thinkers[special].z - g.world.thinkers[toucher].z;
    if delta > g.world.thinkers[toucher].height || delta < -8 * FRACUNIT {
        return;
    }
    let player: PlayerRef = g.world.thinkers[toucher].player;
    if g.world.thinkers[toucher].health <= 0 {
        return;
    }
    let sprite = g.world.thinkers[special].sprite;
    let flags = g.world.thinkers[special].flags;
    let dropped = flags.intersects(MobjFlags::DROPPED);
    use SpriteNum::*;
    let picked = match sprite {
        Arm1 | Arm2 | Bon1 | Bon2 | Soul | Mega | Stim | Medi => {
            pick_up_health_or_armor(g, player, sprite)
        }
        Bkey | Ykey | Rkey | Bsku | Ysku | Rsku => pick_up_key(g, player, sprite),
        Pinv | Pstr | Pins | Suit | Pmap | Pvis => pick_up_power(g, player, sprite),
        Clip | Ammo | Rock | Brok | Cell | Celp | Shel | Sbox => {
            pick_up_ammo(g, player, sprite, dropped)
        }
        Bpak => pick_up_backpack(g, player),
        Bfug | Mgun | Csaw | Laun | Plas | Shot | Sgn2 => {
            pick_up_weapon(g, player, sprite, dropped)
        }
        _ => panic!("P_SpecialThing: Unknown gettable thing"),
    };
    let Some(sound) = picked else {
        return;
    };
    if flags.intersects(MobjFlags::COUNTITEM) {
        g.world.roster[player].itemcount += 1;
    }
    remove_mobj(g, special);
    g.world.roster[player].bonuscount += BONUSADD;
    if player == PlayerRef::from_index(g.rules.consoleplayer) {
        s_start_sound(g, SoundOrigin::None, sound);
    }
}
pub fn kill_mobj(g: &mut Sim, source: MobjRef, target: MobjRef) {
    g.world.thinkers[target]
        .flags
        .remove(MobjFlags::SHOOTABLE | MobjFlags::FLOAT | MobjFlags::SKULLFLY);
    if g.world.thinkers[target].type_0 != MobjKind::Skull {
        g.world.thinkers[target].flags.remove(MobjFlags::NOGRAVITY);
    }
    g.world.thinkers[target].flags |= MobjFlags::CORPSE | MobjFlags::DROPOFF;
    g.world.thinkers[target].height >>= 2;
    if !source.is_none() && !g.world.thinkers[source].player.is_none() {
        if g.world.thinkers[target]
            .flags
            .intersects(MobjFlags::COUNTKILL)
        {
            g.world.roster[g.world.thinkers[source].player].killcount += 1;
        }
        if !g.world.thinkers[target].player.is_none() {
            g.world.roster[g.world.thinkers[source].player].frags
                [g.world.thinkers[target].player.index()] += 1;
        }
    } else if !g.rules.netgame
        && g.world.thinkers[target]
            .flags
            .intersects(MobjFlags::COUNTKILL)
    {
        g.world.roster.players[0_usize].killcount += 1;
    }
    if !g.world.thinkers[target].player.is_none() {
        if source.is_none() {
            g.world.roster[g.world.thinkers[target].player].frags
                [g.world.thinkers[target].player.index()] += 1;
        }
        g.world.thinkers[target].flags.remove(MobjFlags::SOLID);
        g.world.roster[g.world.thinkers[target].player].playerstate = PlayerState::Dead;
        drop_weapon(g, g.world.thinkers[target].player);
        if g.world.thinkers[target].player == PlayerRef::from_index(g.rules.consoleplayer) {
            // the game ticker closes the automap after this tic
            g.requests.stop_automap = true;
        }
    }
    if g.world.thinkers[target].health < -g.info[g.world.thinkers[target].info].spawnhealth
        && g.info[g.world.thinkers[target].info].xdeathstate != 0
    {
        set_mobj_state(g, target, g.info[g.world.thinkers[target].info].xdeathstate);
    } else {
        set_mobj_state(g, target, g.info[g.world.thinkers[target].info].deathstate);
    }
    g.world.thinkers[target].tics -= p_random(g) & 3;
    if g.world.thinkers[target].tics < 1 {
        g.world.thinkers[target].tics = 1;
    }
    if g.doomstat.gameversion == GameVersion::Chex {
        return;
    }
    let item: MobjKind = match g.world.thinkers[target].type_0 {
        MobjKind::Wolfss | MobjKind::Possessed => MobjKind::Clip,
        MobjKind::Shotguy => MobjKind::Shotgun,
        MobjKind::Chainguy => MobjKind::Chaingun,
        _ => return,
    };
    let mo: MobjRef = spawn_mobj(
        g,
        g.world.thinkers[target].x,
        g.world.thinkers[target].y,
        Fixed(ONFLOORZ),
        item,
    );
    g.world.thinkers[mo].flags |= MobjFlags::DROPPED;
}
pub fn damage_mobj(
    g: &mut Sim,
    target: MobjRef,
    inflictor: MobjRef,
    source: MobjRef,
    mut damage: i32,
) {
    if !g.world.thinkers[target]
        .flags
        .intersects(MobjFlags::SHOOTABLE)
    {
        return;
    }
    if g.world.thinkers[target].health <= 0 {
        return;
    }
    if g.world.thinkers[target]
        .flags
        .intersects(MobjFlags::SKULLFLY)
    {
        g.world.thinkers[target].momz = Fixed(0);
        g.world.thinkers[target].momy = g.world.thinkers[target].momz;
        g.world.thinkers[target].momx = g.world.thinkers[target].momy;
    }
    let player: PlayerRef = g.world.thinkers[target].player;
    if !player.is_none() && g.rules.gameskill == Skill::Baby {
        damage >>= 1;
    }
    if !inflictor.is_none()
        && !g.world.thinkers[target].flags.intersects(MobjFlags::NOCLIP)
        && (source.is_none()
            || g.world.thinkers[source].player.is_none()
            || g.world.roster[g.world.thinkers[source].player].readyweapon != WeaponType::Chainsaw)
    {
        let mut ang: Angle = point_to_angle2(
            g.world.thinkers[inflictor].x,
            g.world.thinkers[inflictor].y,
            g.world.thinkers[target].x,
            g.world.thinkers[target].y,
        );
        let mut thrust: Fixed =
            Fixed(damage * (FRACUNIT >> 3) * 100 / g.info[g.world.thinkers[target].info].mass);
        if damage < 40
            && damage > g.world.thinkers[target].health
            && g.world.thinkers[target].z - g.world.thinkers[inflictor].z > 64 * FRACUNIT
            && p_random(g) & 1 != 0
        {
            ang = ang.wrapping_add(ANG180);
            thrust *= 4;
        }
        g.world.thinkers[target].momx += thrust * ang.cos();
        g.world.thinkers[target].momy += thrust * ang.sin();
    }
    if !player.is_none() {
        if g.world.level[g.world.level[g.world.thinkers[target].subsector].sector].special
            == SectorSpecial::DAMAGE_20_AND_EXIT
            && damage >= g.world.thinkers[target].health
        {
            damage = g.world.thinkers[target].health - 1;
        }
        if damage < 1000
            && (g.world.roster[player]
                .cheats
                .intersects(CheatFlags::GODMODE)
                || g.world.roster[player].powers[PowerType::Invulnerability] != 0)
        {
            return;
        }
        if g.world.roster[player].armortype != 0 {
            let mut saved: i32;
            if g.world.roster[player].armortype == 1 {
                saved = damage / 3;
            } else {
                saved = damage / 2;
            }
            if g.world.roster[player].armorpoints <= saved {
                saved = g.world.roster[player].armorpoints;
                g.world.roster[player].armortype = 0;
            }
            g.world.roster[player].armorpoints -= saved;
            damage -= saved;
        }
        g.world.roster[player].health -= damage;
        if g.world.roster[player].health < 0 {
            g.world.roster[player].health = 0;
        }
        g.world.roster[player].attacker = source;
        g.world.roster[player].damagecount += damage;
        if g.world.roster[player].damagecount > 100 {
            g.world.roster[player].damagecount = 100;
        }
    }
    g.world.thinkers[target].health -= damage;
    if g.world.thinkers[target].health <= 0 {
        kill_mobj(g, source, target);
        return;
    }
    if p_random(g) < g.info[g.world.thinkers[target].info].painchance
        && !g.world.thinkers[target]
            .flags
            .intersects(MobjFlags::SKULLFLY)
    {
        g.world.thinkers[target].flags |= MobjFlags::JUSTHIT;
        set_mobj_state(g, target, g.info[g.world.thinkers[target].info].painstate);
    }
    g.world.thinkers[target].reactiontime = 0;
    if (g.world.thinkers[target].threshold == 0
        || g.world.thinkers[target].type_0 == MobjKind::Vile)
        && !source.is_none()
        && source != target
        && g.world.thinkers[source].type_0 != MobjKind::Vile
    {
        g.world.thinkers[target].target = source;
        g.world.thinkers[target].threshold = BASETHRESHOLD;
        if g.world.thinkers[target].state
            == StateRef::from_index(g.info[g.world.thinkers[target].info].spawnstate)
            && g.info[g.world.thinkers[target].info].seestate != S_NULL
        {
            set_mobj_state(g, target, g.info[g.world.thinkers[target].info].seestate);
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
