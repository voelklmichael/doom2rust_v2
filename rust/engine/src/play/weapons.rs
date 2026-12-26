//! Player weapon sprites and weapon actions (C: p_pspr.c).
use crate::game::random::{play_random, random_difference};
use crate::math::fixed::{FINE_ANGLES, FINE_MASK};
use crate::math::tables::FINESINE;
use crate::play::damage::damage_mobj;
use crate::play::missiles::{AIM_RANGE, aim_angles, spawn_player_missile};
use crate::play::mobj::set_mobj_state;
use crate::play::monsters::noise_alert;
use crate::play::player::{PlayerSprite, PlayerSpriteSlot};
use crate::play::shooting::{MISSILE_RANGE, aim_line_attack, line_attack};
use crate::play::sim::Sim;
use crate::play::spawning::spawn_mobj;
use crate::prelude::*;
use crate::render::view::point_to_angle2;
use crate::sound::channels::mobj_sound;

/// The height of a weapon that is up, and of one that is out of sight.
const WEAPON_TOP: Fixed = Fixed::from_int(32);
const WEAPON_BOTTOM: Fixed = Fixed::from_int(128);
/// How fast weapons go up and down.
const WEAPON_SPEED: Fixed = Fixed::from_int(6);
const BFG_CELLS_PER_SHOT: i32 = 40;

/// Shows a state of a weapon or its flash and runs its action, and goes on at once from states without
/// a duration.
fn set_weapon_sprite(
    g: &mut Sim,
    player: PlayerRef,
    slot: PlayerSpriteSlot,
    mut state: Option<StateId>,
) {
    loop {
        let sprite = &mut g.world[player].sprites[slot];
        sprite.state = state;
        let Some(info) = state.map(StateId::info) else {
            return;
        };
        sprite.tics = info.tics;
        info.action.call_weapon(g, player);
        // the action may have changed or ended the state
        let sprite = &g.world[player].sprites[slot];
        let Some(now) = sprite.state else {
            return;
        };
        if sprite.tics != 0 {
            return;
        }
        state = now.info().next;
    }
}
fn set_weapon_state(g: &mut Sim, player: PlayerRef, state: StateId) {
    set_weapon_sprite(g, player, PlayerSpriteSlot::Weapon, Some(state));
}
/// Raises the weapon the player changes to, or the one they had.
fn bring_up_weapon(g: &mut Sim, player: PlayerRef) {
    let p = &mut g.world[player];
    let weapon = p.pending_weapon.take().unwrap_or(p.ready_weapon);
    p.sprites[PlayerSpriteSlot::Weapon].sy = WEAPON_BOTTOM;
    if weapon == WeaponType::Chainsaw {
        let body = p.mobj();
        mobj_sound(g, body, Sfx::Sawup);
    }
    set_weapon_state(g, player, weapon.info().up_state);
}
/// Lowers the weapon, to change it or because the player is dead.
pub fn drop_weapon(g: &mut Sim, player: PlayerRef) {
    let weapon = g.world[player].ready_weapon;
    set_weapon_state(g, player, weapon.info().down_state);
}

/// The best weapon there is ammo for.
fn best_weapon(player: &Player, mode: GameMode) -> WeaponType {
    let has =
        |weapon, ammo, more_than| player.owned_weapons[weapon] && player.ammo[ammo] > more_than;
    let has_cell_weapons = mode != GameMode::Shareware;
    if has_cell_weapons && has(WeaponType::Plasma, AmmoType::Cell, 0) {
        WeaponType::Plasma
    } else if mode == GameMode::Commercial && has(WeaponType::Supershotgun, AmmoType::Shell, 2) {
        WeaponType::Supershotgun
    } else if has(WeaponType::Chaingun, AmmoType::Clip, 0) {
        WeaponType::Chaingun
    } else if has(WeaponType::Shotgun, AmmoType::Shell, 0) {
        WeaponType::Shotgun
    } else if player.ammo[AmmoType::Clip] != 0 {
        WeaponType::Pistol
    } else if player.owned_weapons[WeaponType::Chainsaw] {
        WeaponType::Chainsaw
    } else if has(WeaponType::Missile, AmmoType::Misl, 0) {
        WeaponType::Missile
    } else if has_cell_weapons && has(WeaponType::Bfg, AmmoType::Cell, 40) {
        WeaponType::Bfg
    } else {
        WeaponType::Fist
    }
}
/// Whether there is enough ammo for a shot. If not, the player changes to another weapon.
pub fn check_ammo(g: &mut Sim, player: PlayerRef) -> bool {
    let p = &mut g.world[player];
    let needed = match p.ready_weapon {
        WeaponType::Bfg => BFG_CELLS_PER_SHOT,
        WeaponType::Supershotgun => 2,
        _ => 1,
    };
    let ammo = p.ready_weapon.info().ammo;
    if ammo.is_none_or(|ammo| p.ammo[ammo] >= needed) {
        return true;
    }
    p.pending_weapon = Some(best_weapon(p, g.edition.mode));
    drop_weapon(g, player);
    false
}
fn fire_weapon(g: &mut Sim, player: PlayerRef) {
    if !check_ammo(g, player) {
        return;
    }
    let p = &g.world[player];
    let (body, weapon) = (p.mobj(), p.ready_weapon);
    set_mobj_state(g, body, Some(StateId::PlayAtk1));
    set_weapon_state(g, player, weapon.info().attack_state);
    noise_alert(g, body, body);
}

/// The weapon is up: it can be fired or changed, and bobs while the player walks.
pub fn weapon_ready(g: &mut Sim, player: PlayerRef) {
    let body = g.world[player].mobj();
    if matches!(
        g.world[body].state,
        Some(StateId::PlayAtk1 | StateId::PlayAtk2)
    ) {
        set_mobj_state(g, body, Some(StateId::Play));
    }
    let p = &g.world[player];
    if p.ready_weapon == WeaponType::Chainsaw
        && p.sprites[PlayerSpriteSlot::Weapon].state == Some(StateId::Saw)
    {
        mobj_sound(g, body, Sfx::Sawidl);
    }
    let p = &mut g.world[player];
    if p.pending_weapon.is_some() || p.health == 0 {
        drop_weapon(g, player);
        return;
    }
    if p.cmd.buttons & BT_ATTACK == 0 {
        p.attack_down = false;
    } else if !p.attack_down || !matches!(p.ready_weapon, WeaponType::Missile | WeaponType::Bfg) {
        // these two do not fire again while the button is held down
        p.attack_down = true;
        fire_weapon(g, player);
        return;
    }
    let angle = ((128 * g.world.thinkers.level_time) & FINE_MASK) as usize;
    let p = &mut g.world[player];
    let bob = p.bob;
    let weapon = &mut p.sprites[PlayerSpriteSlot::Weapon];
    weapon.sx = FRACUNIT + bob * FINESINE[2048 + angle];
    weapon.sy = WEAPON_TOP + bob * FINESINE[angle % (FINE_ANGLES as usize / 2)];
}
/// Fires again if the button is still held down.
pub fn refire(g: &mut Sim, player: PlayerRef) {
    let p = &mut g.world[player];
    if p.cmd.buttons & BT_ATTACK != 0 && p.pending_weapon.is_none() && p.health != 0 {
        p.refire += 1;
        fire_weapon(g, player);
    } else {
        p.refire = 0;
        check_ammo(g, player);
    }
}
/// The weapon goes down; the next one comes up when it is out of sight.
pub fn lower(g: &mut Sim, player: PlayerRef) {
    let p = &mut g.world[player];
    let weapon = &mut p.sprites[PlayerSpriteSlot::Weapon];
    weapon.sy += WEAPON_SPEED;
    if weapon.sy < WEAPON_BOTTOM {
        return;
    }
    if p.player_state == PlayerState::Dead {
        weapon.sy = WEAPON_BOTTOM;
    } else if p.health == 0 {
        set_weapon_sprite(g, player, PlayerSpriteSlot::Weapon, None);
    } else {
        p.ready_weapon = p.pending_weapon.unwrap_or(p.ready_weapon);
        bring_up_weapon(g, player);
    }
}
pub fn raise(g: &mut Sim, player: PlayerRef) {
    let p = &mut g.world[player];
    let weapon = &mut p.sprites[PlayerSpriteSlot::Weapon];
    weapon.sy -= WEAPON_SPEED;
    if weapon.sy > WEAPON_TOP {
        return;
    }
    weapon.sy = WEAPON_TOP;
    let ready = p.ready_weapon.info().ready_state;
    set_weapon_state(g, player, ready);
}
pub fn gun_flash(g: &mut Sim, player: PlayerRef) {
    let p = &g.world[player];
    let (body, flash) = (p.mobj(), p.ready_weapon.info().flash_state);
    set_mobj_state(g, body, Some(StateId::PlayAtk2));
    set_weapon_sprite(g, player, PlayerSpriteSlot::Flash, flash);
}
/// A sound of the player.
pub fn sound(g: &mut Sim, player: PlayerRef, sfx: Sfx) {
    mobj_sound(g, g.world[player].mobj(), sfx);
}

/// An attack at close range, at somewhat random angles. Returns who was hit.
fn melee_attack(g: &mut Sim, body: MobjRef, range: Fixed, damage: i32) -> Option<MobjRef> {
    let angle = g.world[body].angle + Angle((random_difference(g) << 18) as u32);
    let aim = aim_line_attack(g, body, angle, range);
    line_attack(g, body, angle, range, aim.slope, damage);
    aim.target
}
fn angle_between(g: &Sim, from: MobjRef, to: MobjRef) -> Angle {
    let (from, to) = (&g.world[from], &g.world[to]);
    point_to_angle2(from.x, from.y, to.x, to.y)
}
pub fn punch(g: &mut Sim, player: PlayerRef) {
    let mut damage = (play_random(g) % 10 + 1) * 2;
    let p = &g.world[player];
    if p.powers[PowerType::Strength] != 0 {
        damage *= 10;
    }
    let body = p.mobj();
    if let Some(target) = melee_attack(g, body, MELEE_RANGE, damage) {
        mobj_sound(g, body, Sfx::Punch);
        g.world[body].angle = angle_between(g, body, target);
    }
}
pub fn saw(g: &mut Sim, player: PlayerRef) {
    /// How far the saw turns towards its victim, and how far it stays beside it.
    const TURN: Angle = Angle(ANG90.0 / 20);
    const BESIDE: Angle = Angle(ANG90.0 / 21);
    let damage = 2 * (play_random(g) % 10 + 1);
    let body = g.world[player].mobj();
    // a bit more than for a punch, so that the puff makes sparks
    let range = MELEE_RANGE + Fixed(1);
    let Some(target) = melee_attack(g, body, range, damage) else {
        mobj_sound(g, body, Sfx::Sawful);
        return;
    };
    mobj_sound(g, body, Sfx::Sawhit);
    let exact = angle_between(g, body, target);
    let thing = &mut g.world[body];
    let delta = exact - thing.angle;
    thing.angle = if delta > ANG180 {
        if delta.signed() < -TURN.signed() {
            exact + BESIDE
        } else {
            thing.angle - TURN
        }
    } else if delta > TURN {
        exact - BESIDE
    } else {
        thing.angle + TURN
    };
    // the saw pulls the player forward
    thing.flags |= MobjFlags::JUST_ATTACKED;
}

fn decrease_ammo(player: &mut Player, amount: i32) {
    if let Some(ammo) = player.ready_weapon.info().ammo {
        player.ammo[ammo] -= amount;
    } else {
        // vanilla bug, kept: writes behind the array, which hits the next one
        player.max_ammo[AmmoType::Shell] -= amount;
    }
}
fn launch(g: &mut Sim, player: PlayerRef, kind: MobjKind, ammo: i32) {
    let p = &mut g.world[player];
    decrease_ammo(p, ammo);
    let body = p.mobj();
    spawn_player_missile(g, body, kind);
}
pub fn fire_missile(g: &mut Sim, player: PlayerRef) {
    launch(g, player, MobjKind::Rocket, 1);
}
pub fn fire_bfg(g: &mut Sim, player: PlayerRef) {
    launch(g, player, MobjKind::Bfg, BFG_CELLS_PER_SHOT);
}
pub fn fire_plasma(g: &mut Sim, player: PlayerRef) {
    let flash = g.world[player].ready_weapon.info().flash_state;
    let n = play_random(g) as usize & 1;
    set_weapon_sprite(
        g,
        player,
        PlayerSpriteSlot::Flash,
        flash.map(|flash| flash.plus(n)),
    );
    launch(g, player, MobjKind::Plasma, 1);
}

/// Aims at what is ahead or a bit to the side.
fn aim_bullets(g: &mut Sim, body: MobjRef) {
    for angle in aim_angles(g.world[body].angle) {
        let aim = aim_line_attack(g, body, angle, AIM_RANGE);
        g.world.weapons.bullet_slope = aim.slope;
        if aim.target.is_some() {
            return;
        }
    }
}
/// What all guns do before their bullets fly. Returns the player's body.
fn prepare_shot(g: &mut Sim, player: PlayerRef, ammo: i32, flash: Option<StateId>) -> MobjRef {
    let body = g.world[player].mobj();
    set_mobj_state(g, body, Some(StateId::PlayAtk2));
    decrease_ammo(&mut g.world[player], ammo);
    set_weapon_sprite(g, player, PlayerSpriteSlot::Flash, flash);
    aim_bullets(g, body);
    body
}
/// Fires a bullet; its direction varies unless it is `accurate`.
fn gun_shot(g: &mut Sim, body: MobjRef, accurate: bool) {
    let damage = 5 * (play_random(g) % 3 + 1);
    let mut angle = g.world[body].angle;
    if !accurate {
        angle += Angle((random_difference(g) << 18) as u32);
    }
    let slope = g.world.weapons.bullet_slope;
    line_attack(g, body, angle, MISSILE_RANGE, slope, damage);
}
pub fn fire_pistol(g: &mut Sim, player: PlayerRef) {
    sound(g, player, Sfx::Pistol);
    let flash = g.world[player].ready_weapon.info().flash_state;
    let body = prepare_shot(g, player, 1, flash);
    let is_first = g.world[player].refire == 0;
    gun_shot(g, body, is_first);
}
pub fn fire_shotgun(g: &mut Sim, player: PlayerRef) {
    sound(g, player, Sfx::Shotgn);
    let flash = g.world[player].ready_weapon.info().flash_state;
    let body = prepare_shot(g, player, 1, flash);
    for _ in 0..7 {
        gun_shot(g, body, false);
    }
}
pub fn fire_shotgun2(g: &mut Sim, player: PlayerRef) {
    sound(g, player, Sfx::Dshtgn);
    let flash = g.world[player].ready_weapon.info().flash_state;
    let body = prepare_shot(g, player, 2, flash);
    for _ in 0..20 {
        let damage = 5 * (play_random(g) % 3 + 1);
        let angle = g.world[body].angle + Angle((random_difference(g) << 19) as u32);
        let slope = g.world.weapons.bullet_slope + Fixed(random_difference(g) << 5);
        line_attack(g, body, angle, MISSILE_RANGE, slope, damage);
    }
}
pub fn fire_chaingun(g: &mut Sim, player: PlayerRef) {
    sound(g, player, Sfx::Pistol);
    let p = &g.world[player];
    let info = p.ready_weapon.info();
    if info.ammo.is_some_and(|ammo| p.ammo[ammo] == 0) {
        return;
    }
    // the two barrels have different flashes
    let second = p.sprites[PlayerSpriteSlot::Weapon].state != Some(StateId::Chain1);
    let flash = info.flash_state.map(|flash| flash.plus(second as usize));
    let body = prepare_shot(g, player, 1, flash);
    let is_first = g.world[player].refire == 0;
    gun_shot(g, body, is_first);
}
/// When the BFG's ball explodes, its shooter hits all they see with 40 rays.
pub fn bfg_spray(g: &mut Sim, mo: MobjRef) {
    let angle = g.world[mo].angle;
    let Some(shooter) = g.world.thinkers.target_of(mo) else {
        return;
    };
    for i in 0..40 {
        let angle = angle - ANG90 / 2 + ANG90 / 40 * i;
        let Some(victim) = aim_line_attack(g, shooter, angle, AIM_RANGE).target else {
            continue;
        };
        let Mobj {
            x, y, z, height, ..
        } = g.world[victim];
        spawn_mobj(g, x, y, z + height.sar(2), MobjKind::Extrabfg);
        let damage: i32 = (0..15).map(|_| (play_random(g) & 7) + 1).sum();
        damage_mobj(g, victim, Some(shooter), Some(shooter), damage);
    }
}

/// Gives a player who enters a level the weapon in hand.
pub fn set_up_weapon_sprites(g: &mut Sim, player: PlayerRef) {
    let p = &mut g.world[player];
    for sprite in &mut p.sprites {
        sprite.state = None;
    }
    p.pending_weapon = Some(p.ready_weapon);
    bring_up_weapon(g, player);
}
/// Runs the weapon and its flash for one tic.
pub fn move_weapon_sprites(g: &mut Sim, player: PlayerRef) {
    for slot in [PlayerSpriteSlot::Weapon, PlayerSpriteSlot::Flash] {
        let sprite = &mut g.world[player].sprites[slot];
        if let Some(state) = sprite.state.filter(|_| sprite.tics != -1) {
            sprite.tics -= 1;
            if sprite.tics == 0 {
                set_weapon_sprite(g, player, slot, state.info().next);
            }
        }
    }
    let sprites = &mut g.world[player].sprites;
    let PlayerSprite { sx, sy, .. } = sprites[PlayerSpriteSlot::Weapon];
    let flash = &mut sprites[PlayerSpriteSlot::Flash];
    flash.sx = sx;
    flash.sy = sy;
}

pub struct Weapons {
    /// The slope of the bullets that are fired at the moment.
    pub bullet_slope: Fixed,
}
impl Weapons {
    pub const fn new() -> Self {
        Self {
            bullet_slope: Fixed(0),
        }
    }
}
