//! Object interaction: pickups, damage, kills (C: p_inter.c).
use crate::game::random::play_random;
use crate::play::mobj::{remove_mobj, set_mobj_state, spawn_on_floor};
use crate::play::player::Armor;
use crate::play::player::Card;
use crate::play::rules::GameRules;
use crate::play::sim::Sim;
use crate::play::weapons::drop_weapon;
use crate::play::world::World;
use crate::prelude::*;
use crate::render::view::point_to_angle2;
use crate::sound::channels::{SoundOrigin, start_sound};

/// The ammo in a clip, and what a player can carry without a backpack.
const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];
pub const MAXAMMO: [i32; 4] = [200, 50, 300, 50];
/// How long powers last.
const INVULNTICS: i32 = 30 * TICRATE;
const INVISTICS: i32 = 60 * TICRATE;
const INFRATICS: i32 = 120 * TICRATE;
const IRONTICS: i32 = 60 * TICRATE;
/// What medikits heal up to, and what bonuses can add.
const MAXHEALTH: i32 = 100;
const MAX_WITH_BONUS: i32 = 200;
const SOULSPHERE_HEALTH: i32 = 100;
const MEGASPHERE_HEALTH: i32 = 200;
/// The two kinds of armor.
/// How long a monster stays angry at who hurt it.
const BASETHRESHOLD: i32 = 100;
/// How long the screen flashes for something picked up.
const BONUSADD: i32 = 6;

impl Player {
    /// Adds ammo: so many clips, or half of one for 0. False if there is no room for more.
    /// Someone without a good weapon in hand switches to the one the ammo is for.
    fn give_ammo(&mut self, rules: &GameRules, ammo: AmmoType, clips: i32) -> bool {
        if self.ammo[ammo] == self.max_ammo[ammo] {
            return false;
        }
        let mut amount = if clips == 0 {
            CLIPAMMO[ammo] / 2
        } else {
            clips * CLIPAMMO[ammo]
        };
        if matches!(rules.skill, Skill::Baby | Skill::Nightmare) {
            amount *= 2;
        }
        let before = self.ammo[ammo];
        self.ammo[ammo] = (before + amount).min(self.max_ammo[ammo]);
        if before != 0 {
            return true;
        }
        let owns = |weapon| self.owned_weapons[weapon];
        let better = match (ammo, self.ready_weapon) {
            (AmmoType::Clip, WeaponType::Fist) if owns(WeaponType::Chaingun) => {
                WeaponType::Chaingun
            }
            (AmmoType::Clip, WeaponType::Fist) => WeaponType::Pistol,
            (AmmoType::Shell, WeaponType::Fist | WeaponType::Pistol)
                if owns(WeaponType::Shotgun) =>
            {
                WeaponType::Shotgun
            }
            (AmmoType::Cell, WeaponType::Fist | WeaponType::Pistol) if owns(WeaponType::Plasma) => {
                WeaponType::Plasma
            }
            (AmmoType::Misl, WeaponType::Fist) if owns(WeaponType::Missile) => WeaponType::Missile,
            _ => return true,
        };
        self.pending_weapon = Some(better);
        true
    }
    fn give_weapon(&mut self, weapon: WeaponType) {
        self.owned_weapons[weapon] = true;
        self.pending_weapon = Some(weapon);
    }
    /// False if the player has a better armor already.
    fn give_armor(&mut self, armor: Armor) -> bool {
        if self.armor_points >= armor.points() {
            return false;
        }
        self.armor = Some(armor);
        self.armor_points = armor.points();
        true
    }
    /// What the armor leaves of the damage.
    fn absorb(&mut self, damage: i32) -> i32 {
        let mut saved = match self.armor {
            None => return damage,
            Some(Armor::Green) => damage / 3,
            Some(Armor::Blue) => damage / 2,
        };
        if self.armor_points <= saved {
            // the armor is used up
            saved = self.armor_points;
            self.armor = None;
        }
        self.armor_points -= saved;
        damage - saved
    }
}

/// Changes the health of a player, which the body knows as well.
fn set_health(world: &mut World, player: PlayerRef, health: i32) {
    world[player].health = health;
    world.player_mobj_mut(player).health = health;
}
/// Heals a player; false if there is nothing to heal.
fn give_body(world: &mut World, player: PlayerRef, amount: i32) -> bool {
    let health = world[player].health;
    let is_hurt = health < MAXHEALTH;
    if is_hurt {
        set_health(world, player, (health + amount).min(MAXHEALTH));
    }
    is_hurt
}
/// False if the player has the power already, and it does not run out.
pub fn give_power(g: &mut Sim, player: PlayerRef, power: PowerType) -> bool {
    let tics = match power {
        PowerType::Invulnerability => INVULNTICS,
        PowerType::Invisibility => {
            g.world.player_mobj_mut(player).flags |= MobjFlags::SHADOW;
            INVISTICS
        }
        PowerType::Infrared => INFRATICS,
        PowerType::Ironfeet => IRONTICS,
        PowerType::Strength => {
            give_body(g.world, player, 100);
            1
        }
        PowerType::Allmap if g.world[player].powers[power] != 0 => return false,
        PowerType::Allmap => 1,
    };
    g.world[player].powers[power] = tics;
    true
}

/// The `pick_up_*` functions return the message and the sound, or `None` if the thing stays.
/// An empty message leaves the one that is shown.
type PickedUp = Option<(&'static str, Sfx)>;

fn pick_up_health_or_armor(g: &mut Sim, player: PlayerRef, sprite: SpriteNum) -> PickedUp {
    let world = &mut *g.world;
    let p = &mut world[player];
    let picked = match sprite {
        SpriteNum::Arm1 if p.give_armor(Armor::Green) => ("Picked up the armor.", Sfx::Itemup),
        SpriteNum::Arm2 if p.give_armor(Armor::Blue) => ("Picked up the MegaArmor!", Sfx::Itemup),
        SpriteNum::Bon1 => {
            let health = (p.health + 1).min(MAX_WITH_BONUS);
            set_health(world, player, health);
            ("Picked up a health bonus.", Sfx::Itemup)
        }
        SpriteNum::Bon2 => {
            p.armor_points = (p.armor_points + 1).min(MAX_WITH_BONUS);
            p.armor.get_or_insert(Armor::Green);
            ("Picked up an armor bonus.", Sfx::Itemup)
        }
        SpriteNum::Soul => {
            let health = (p.health + SOULSPHERE_HEALTH).min(MAX_WITH_BONUS);
            set_health(world, player, health);
            ("Supercharge!", Sfx::Getpow)
        }
        SpriteNum::Mega if g.edition.mode == GameMode::Commercial => {
            p.give_armor(Armor::Blue);
            set_health(world, player, MEGASPHERE_HEALTH);
            ("MegaSphere!", Sfx::Getpow)
        }
        SpriteNum::Stim if give_body(world, player, 10) => ("Picked up a stimpack.", Sfx::Itemup),
        SpriteNum::Medi if give_body(world, player, 25) => {
            // vanilla bug, kept: looks at the health after the medikit
            let message = if world[player].health < 25 {
                "Picked up a medikit that you REALLY need!"
            } else {
                "Picked up a medikit."
            };
            (message, Sfx::Itemup)
        }
        _ => return None,
    };
    Some(picked)
}

/// Keys show their message only the first time and stay for the others in a net game.
fn pick_up_key(g: &mut Sim, player: PlayerRef, sprite: SpriteNum) -> PickedUp {
    let (card, message) = match sprite {
        SpriteNum::Bkey => (Card::Bluecard, "Picked up a blue keycard."),
        SpriteNum::Ykey => (Card::Yellowcard, "Picked up a yellow keycard."),
        SpriteNum::Rkey => (Card::Redcard, "Picked up a red keycard."),
        SpriteNum::Bsku => (Card::Blueskull, "Picked up a blue skull key."),
        SpriteNum::Ysku => (Card::Yellowskull, "Picked up a yellow skull key."),
        SpriteNum::Rsku => (Card::Redskull, "Picked up a red skull key."),
        _ => unreachable!("not a key: {sprite:?}"),
    };
    let p = &mut g.world[player];
    let is_new = !p.cards[card];
    if is_new {
        p.message = Some(message.into());
        p.bonus_count = BONUSADD;
        p.cards[card] = true;
    }
    if g.rules.netgame {
        return None;
    }
    Some((if is_new { message } else { "" }, Sfx::Itemup))
}

fn pick_up_power(g: &mut Sim, player: PlayerRef, sprite: SpriteNum) -> PickedUp {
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
    let p = &mut g.world[player];
    if power == PowerType::Strength && p.ready_weapon != WeaponType::Fist {
        p.pending_weapon = Some(WeaponType::Fist);
    }
    Some((message, Sfx::Getpow))
}

fn pick_up_ammo(g: &mut Sim, player: PlayerRef, sprite: SpriteNum, dropped: bool) -> PickedUp {
    // the number of clips; 0 is half of one
    let (ammo, clips, message) = match sprite {
        SpriteNum::Clip if dropped => (AmmoType::Clip, 0, "Picked up a clip."),
        SpriteNum::Clip => (AmmoType::Clip, 1, "Picked up a clip."),
        SpriteNum::Ammo => (AmmoType::Clip, 5, "Picked up a box of bullets."),
        SpriteNum::Rock => (AmmoType::Misl, 1, "Picked up a rocket."),
        SpriteNum::Brok => (AmmoType::Misl, 5, "Picked up a box of rockets."),
        SpriteNum::Cell => (AmmoType::Cell, 1, "Picked up an energy cell."),
        SpriteNum::Celp => (AmmoType::Cell, 5, "Picked up an energy cell pack."),
        SpriteNum::Shel => (AmmoType::Shell, 1, "Picked up 4 shotgun shells."),
        SpriteNum::Sbox => (AmmoType::Shell, 5, "Picked up a box of shotgun shells."),
        _ => unreachable!("not ammo: {sprite:?}"),
    };
    let gave = g.world[player].give_ammo(g.rules, ammo, clips);
    gave.then_some((message, Sfx::Itemup))
}

/// A backpack doubles what can be carried, once, and holds a clip of each ammo.
fn pick_up_backpack(g: &mut Sim, player: PlayerRef) -> PickedUp {
    let p = &mut g.world[player];
    if !p.backpack {
        p.max_ammo = p.max_ammo.map(|max| max * 2);
        p.backpack = true;
    }
    for ammo in AmmoType::ALL {
        p.give_ammo(g.rules, ammo, 1);
    }
    Some(("Picked up a backpack full of ammo!", Sfx::Itemup))
}

fn pick_up_weapon(g: &mut Sim, player: PlayerRef, sprite: SpriteNum, dropped: bool) -> PickedUp {
    // only the guns that monsters drop hold less ammo then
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
    let rules = g.rules;
    let p = &mut g.world[player];
    let is_new = !p.owned_weapons[weapon];
    let ammo = weapon.info().ammo;
    if rules.netgame && rules.deathmatch != 2 && !dropped {
        // the weapon stays for the others
        if is_new {
            p.bonus_count += BONUSADD;
            if let Some(ammo) = ammo {
                p.give_ammo(rules, ammo, if rules.deathmatch != 0 { 5 } else { 2 });
            }
            p.give_weapon(weapon);
            if player.0 == rules.console_player {
                start_sound(g, SoundOrigin::None, Sfx::Wpnup);
            }
        }
        return None;
    }
    let clips = if dropped { 1 } else { 2 };
    let gave_ammo = ammo.is_some_and(|ammo| p.give_ammo(rules, ammo, clips));
    if is_new {
        p.give_weapon(weapon);
    }
    (is_new || gave_ammo).then_some((message, Sfx::Wpnup))
}

/// A player walks over something to pick up.
pub fn touch_special_thing(g: &mut Sim, special: MobjRef, toucher: MobjRef) {
    let (thing, body) = (&g.world[special], &g.world[toucher]);
    let above = thing.z - body.z;
    if above > body.height || above < -Fixed::from_int(8) || body.health <= 0 {
        return;
    }
    let player = body.player.expect("only players pick things up");
    let sprite = thing.sprite;
    let dropped = thing.has(MobjFlags::DROPPED);
    let counts = thing.has(MobjFlags::COUNTITEM);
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
    let Some((message, sound)) = picked else {
        return;
    };
    let p = &mut g.world[player];
    if !message.is_empty() {
        p.message = Some(message.into());
    }
    if counts {
        p.item_count += 1;
    }
    p.bonus_count += BONUSADD;
    remove_mobj(g, special);
    if player.0 == g.rules.console_player {
        start_sound(g, SoundOrigin::None, sound);
    }
}

/// Counts a kill for the player who did it. Alone, a player gets the credit for all monsters.
fn count_kill(g: &mut Sim, source: Option<MobjRef>, victim: &Mobj) {
    let killer = source.and_then(|source| g.world[source].player);
    let roster = &mut g.world.roster;
    let is_monster = victim.has(MobjFlags::COUNTKILL);
    if let Some(killer) = killer {
        let killer = &mut roster[killer];
        killer.kill_count += is_monster as i32;
        if let Some(player) = victim.player {
            killer.frags[player.0] += 1;
        }
    } else if !g.rules.netgame && is_monster {
        roster.players[0].kill_count += 1;
    }
    if let Some(player) = victim.player
        && source.is_none()
    {
        roster[player].frags[player.0] += 1;
    }
}
fn kill_mobj(g: &mut Sim, source: Option<MobjRef>, target: MobjRef) {
    let thing = &mut g.world[target];
    let info = thing.info();
    thing
        .flags
        .remove(MobjFlags::SHOOTABLE | MobjFlags::FLOAT | MobjFlags::SKULLFLY);
    if thing.kind != MobjKind::Skull {
        thing.flags.remove(MobjFlags::NOGRAVITY);
    }
    thing.flags |= MobjFlags::CORPSE | MobjFlags::DROPOFF;
    thing.height >>= 2;
    let victim = *thing;
    count_kill(g, source, &victim);
    if let Some(player) = victim.player {
        g.world[target].flags.remove(MobjFlags::SOLID);
        g.world[player].player_state = PlayerState::Dead;
        drop_weapon(g, player);
        if player.0 == g.rules.console_player {
            // the game ticker closes the automap after this tic
            g.requests.stop_automap = true;
        }
    }
    let is_gibbed = victim.health < -info.spawn_health && info.gib_state.is_some();
    let state = if is_gibbed {
        info.gib_state
    } else {
        info.death_state
    };
    set_mobj_state(g, target, state);
    let tics = play_random(g) & 3;
    let thing = &mut g.world[target];
    thing.shorten_state(tics);
    let (x, y) = (thing.x, thing.y);

    let item = match victim.kind {
        _ if g.edition.version == GameVersion::Chex => return,
        MobjKind::Wolfss | MobjKind::Possessed => MobjKind::Clip,
        MobjKind::Shotguy => MobjKind::Shotgun,
        MobjKind::Chainguy => MobjKind::Chaingun,
        _ => return,
    };
    let item = spawn_on_floor(g, x, y, item);
    g.world[item].flags |= MobjFlags::DROPPED;
}

/// Pushes `target` away from what hit it.
fn push_back(g: &mut Sim, target: MobjRef, inflictor: MobjRef, damage: i32) {
    let (thing, from) = (&g.world[target], &g.world[inflictor]);
    let mut angle = point_to_angle2(from.x, from.y, thing.x, thing.y);
    let mut thrust = FRACUNIT / 8 * 100 * damage / thing.info().mass;
    if damage < 40
        && damage > thing.health
        && thing.z - from.z > Fixed::from_int(64)
        && play_random(g) & 1 != 0
    {
        // sometimes falls forward from a height
        angle = angle + ANG180;
        thrust *= 4;
    }
    g.world[target].push(angle, thrust);
}
/// The damage that is left for a player after cheats, powers and armor; `None` if it is prevented.
fn hurt_player(
    world: &mut World,
    player: PlayerRef,
    source: Option<MobjRef>,
    mut damage: i32,
) -> Option<i32> {
    let body = world.player_mobj(player);
    let sector = world.level.sector_at(body.subsector);
    if sector.special == SectorSpecial::DAMAGE_20_AND_EXIT {
        // this sector ends the level, the player must survive until then
        damage = damage.min(body.health - 1);
    }
    let p = &mut world[player];
    let is_protected =
        p.cheats.intersects(CheatFlags::GODMODE) || p.powers[PowerType::Invulnerability] != 0;
    if is_protected && damage < 1000 {
        return None;
    }
    let damage = p.absorb(damage);
    p.health = (p.health - damage).max(0);
    p.attacker = source;
    p.damage_count = (p.damage_count + damage).min(100);
    Some(damage)
}
/// Hurts `target`. `inflictor` is what hit it (the attacker or a missile) and `source` who is to blame; both are
/// none for damage by the level.
pub fn damage_mobj(
    g: &mut Sim,
    target: MobjRef,
    inflictor: Option<MobjRef>,
    source: Option<MobjRef>,
    mut damage: i32,
) {
    let thing = &mut g.world[target];
    if !thing.has(MobjFlags::SHOOTABLE) || thing.health <= 0 {
        return;
    }
    if thing.has(MobjFlags::SKULLFLY) {
        thing.stop();
    }
    let player = thing.player;
    let is_pushed = !thing.has(MobjFlags::NOCLIP);
    if player.is_some() && g.rules.skill == Skill::Baby {
        damage >>= 1;
    }
    let attacker = source.and_then(|source| g.world[source].player);
    // a chainsaw does not push its victims away
    let is_sawed = attacker.is_some_and(|p| g.world[p].ready_weapon == WeaponType::Chainsaw);
    if let Some(inflictor) = inflictor
        && is_pushed
        && !is_sawed
    {
        push_back(g, target, inflictor, damage);
    }
    if let Some(player) = player {
        match hurt_player(g.world, player, source, damage) {
            Some(left) => damage = left,
            None => return,
        }
    }
    let thing = &mut g.world[target];
    let info = thing.info();
    thing.health -= damage;
    if thing.health <= 0 {
        kill_mobj(g, source, target);
        return;
    }
    if play_random(g) < info.pain_chance && !g.world[target].has(MobjFlags::SKULLFLY) {
        g.world[target].flags |= MobjFlags::JUSTHIT;
        set_mobj_state(g, target, info.pain_state);
    }
    g.world[target].reaction_time = 0;
    let Some(source) = source else {
        return;
    };
    // turns against the attacker, unless it is still angry at someone else
    let is_vile = g.world[source].kind == MobjKind::Vile;
    let thing = &mut g.world[target];
    let is_free = thing.threshold == 0 || thing.kind == MobjKind::Vile;
    if !is_free || source == target || is_vile {
        return;
    }
    thing.target = Some(source);
    thing.threshold = BASETHRESHOLD;
    if thing.state == info.spawn_state && info.see_state.is_some() {
        set_mobj_state(g, target, info.see_state);
    }
}
