//! Player movement, view bobbing and per-tic player thinking (C: p_user.c).
use crate::game::command::BT_CHANGE;
use crate::game::command::BT_WEAPONSHIFT;
use crate::math::fixed::FINEANGLES;
use crate::math::fixed::FINEMASK;
use crate::math::tables::FINESINE;
use crate::play::mobj::set_mobj_state;
use crate::play::movement::use_lines;
use crate::play::player::VIEWHEIGHT;
use crate::play::sim::Sim;
use crate::play::specials::player_in_special_sector;
use crate::play::weapons::move_psprites;
use crate::play::world::World;
use crate::prelude::*;
use crate::render::draw::Light;
use crate::render::view::point_to_angle2;

const BT_WEAPONMASK: u8 = 56;
/// The colormap that shows everything in inverted gray.
const MAXBOB: Fixed = Fixed::from_int(16);
const ANG5: Angle = Angle(ANG90.0 / 18);
/// How close the eyes get to the ceiling.
const CEILING_DISTANCE: Fixed = Fixed::from_int(4);
/// The height of the eyes of a dead player.
const DEAD_VIEWHEIGHT: Fixed = Fixed::from_int(6);

impl Player {
    /// Moves the eyes up or down to their normal height, after a step or a fall.
    fn settle_view(&mut self) {
        self.view_height += self.view_height_change;
        if self.view_height > VIEWHEIGHT {
            self.view_height = VIEWHEIGHT;
            self.view_height_change = Fixed(0);
        }
        if self.view_height < VIEWHEIGHT / 2 {
            self.view_height = VIEWHEIGHT / 2;
            if self.view_height_change <= Fixed(0) {
                self.view_height_change = Fixed(1);
            }
        }
        if self.view_height_change != Fixed(0) {
            self.view_height_change += FRACUNIT / 4;
            if self.view_height_change == Fixed(0) {
                self.view_height_change = Fixed(1);
            }
        }
    }
    /// Whether the effect of a power is visible: it blinks before it ends.
    pub fn shows_power(&self, power: PowerType) -> bool {
        let tics = self.powers[power];
        tics > 4 * 32 || tics & 8 != 0
    }
    /// The light in which the player sees everything because of a power, if one has this effect.
    fn power_light(&self) -> Option<Light> {
        let (power, light) = if self.powers[PowerType::Invulnerability] != 0 {
            (PowerType::Invulnerability, Light::INVERSE)
        } else {
            (PowerType::Infrared, Light::NEARLY_FULL)
        };
        self.shows_power(power).then_some(light)
    }
    /// The weapon of a number key, which may stand for two weapons.
    fn weapon_for_number(&self, number: u8, gamemode: GameMode) -> WeaponType {
        let owns = |weapon| self.owned_weapons[weapon];
        match number {
            0 => {
                // with the saw in hand and berserk, the key changes to the fist
                let wants_fist = self.ready_weapon == WeaponType::Chainsaw
                    && self.powers[PowerType::Strength] != 0;
                if owns(WeaponType::Chainsaw) && !wants_fist {
                    WeaponType::Chainsaw
                } else {
                    WeaponType::Fist
                }
            }
            1 => WeaponType::Pistol,
            2 if gamemode == GameMode::Commercial
                && owns(WeaponType::Supershotgun)
                && self.ready_weapon != WeaponType::Supershotgun =>
            {
                WeaponType::Supershotgun
            }
            2 => WeaponType::Shotgun,
            3 => WeaponType::Chaingun,
            4 => WeaponType::Missile,
            5 => WeaponType::Plasma,
            6 => WeaponType::Bfg,
            _ => WeaponType::Chainsaw,
        }
    }
    fn change_weapon(&mut self, number: u8, gamemode: GameMode) {
        let weapon = self.weapon_for_number(number, gamemode);
        let is_missing = gamemode == GameMode::Shareware
            && matches!(weapon, WeaponType::Plasma | WeaponType::Bfg);
        if self.owned_weapons[weapon] && weapon != self.ready_weapon && !is_missing {
            self.pending_weapon = Some(weapon);
        }
    }
}

/// Finds the height of the eyes, which bob while the player walks.
fn calc_height(world: &mut World, player: PlayerRef) {
    let Mobj {
        z,
        ceiling_z,
        mom_x,
        mom_y,
        ..
    } = *world.player_mobj(player);
    let on_ground = world.user.on_ground;
    let angle = ((FINEANGLES / 20 * world.thinkers.level_time) & FINEMASK) as usize;
    let p = &mut world[player];
    p.bob = (mom_x * mom_x + mom_y * mom_y).sar(2).min(MAXBOB);
    if p.cheats.intersects(CheatFlags::NOMOMENTUM) || !on_ground {
        // vanilla bug, kept: the ceiling does not limit the view here
        p.view_z = z + p.view_height;
        return;
    }
    if p.player_state == PlayerState::Live {
        p.settle_view();
    }
    let bob = p.bob / 2 * FINESINE[angle];
    p.view_z = (z + p.view_height + bob).min(ceiling_z - CEILING_DISTANCE);
}
fn is_on_ground(world: &World, player: PlayerRef) -> bool {
    let body = world.player_mobj(player);
    body.z <= body.floor_z
}
/// Turns and pushes the player as their command says.
fn move_player(g: &mut Sim, player: PlayerRef) {
    /// The speed for one step of a command's movement.
    const STEP: i32 = 2048;
    let on_ground = is_on_ground(g.world, player);
    g.world.user.on_ground = on_ground;
    let Ticcmd {
        forward_move,
        side_move,
        angle_turn,
        ..
    } = g.world[player].cmd;
    let mo = g.world[player].mobj();
    let body = &mut g.world[mo];
    body.angle = body.angle + Angle(((angle_turn as i32) << 16) as u32);
    if on_ground {
        if forward_move != 0 {
            body.push(body.angle, Fixed(forward_move as i32 * STEP));
        }
        if side_move != 0 {
            body.push(body.angle - ANG90, Fixed(side_move as i32 * STEP));
        }
    }
    if (forward_move != 0 || side_move != 0) && body.state == Some(StateId::Play) {
        set_mobj_state(g, mo, Some(StateId::PlayRun1));
    }
}
/// A dead player falls down, looks at the killer, and waits for the use key.
fn death_think(g: &mut Sim, player: PlayerRef) {
    move_psprites(g, player);
    let p = &mut g.world[player];
    p.view_height = (p.view_height - FRACUNIT).max(DEAD_VIEWHEIGHT);
    p.view_height_change = Fixed(0);
    g.world.user.on_ground = is_on_ground(g.world, player);
    calc_height(g.world, player);

    let p = &g.world[player];
    let (mo, attacker) = (p.mobj(), p.attacker);
    let killer = g.world.thinkers.get(attacker.filter(|&other| other != mo));
    let mut fades = true;
    if let Some(killer) = killer {
        let body = &g.world[mo];
        let exact = point_to_angle2(body.x, body.y, killer.x, killer.y);
        let delta = exact - body.angle;
        fades = delta < ANG5 || delta > -ANG5;
        let angle = if fades {
            exact
        } else if delta < ANG180 {
            body.angle + ANG5
        } else {
            body.angle - ANG5
        };
        g.world[mo].angle = angle;
    }
    let p = &mut g.world[player];
    if fades && p.damage_count != 0 {
        // the red fades once the killer is in view
        p.damage_count -= 1;
    }
    if p.cmd.buttons & BT_USE != 0 {
        p.player_state = PlayerState::Reborn;
    }
}

/// Runs a player for one tic.
pub fn player_think(g: &mut Sim, player: PlayerRef) {
    let mo = g.world[player].mobj();
    let noclip = g.world[player].cheats.intersects(CheatFlags::NOCLIP);
    let body = &mut g.world[mo];
    body.flags.set(MobjFlags::NOCLIP, noclip);
    if body.has(MobjFlags::JUSTATTACKED) {
        // the chainsaw pulls the player forward
        body.flags.remove(MobjFlags::JUSTATTACKED);
        let cmd = &mut g.world[player].cmd;
        cmd.angle_turn = 0;
        cmd.forward_move = 100;
        cmd.side_move = 0;
    }
    if g.world[player].player_state == PlayerState::Dead {
        death_think(g, player);
        return;
    }
    let body = &mut g.world[mo];
    if body.reaction_time != 0 {
        // just teleported
        body.reaction_time -= 1;
    } else {
        move_player(g, player);
    }
    calc_height(g.world, player);
    let sector = g.world.level.sector_at(g.world[mo].subsector);
    if sector.special != SectorSpecial::NONE {
        player_in_special_sector(g, player);
    }

    let gamemode = g.edition.mode;
    let p = &mut g.world[player];
    if p.cmd.buttons & BT_SPECIAL != 0 {
        p.cmd.buttons = 0;
    }
    let buttons = p.cmd.buttons;
    if buttons & BT_CHANGE != 0 {
        p.change_weapon((buttons & BT_WEAPONMASK) >> BT_WEAPONSHIFT, gamemode);
    }
    if buttons & BT_USE == 0 {
        p.use_down = false;
    } else if !p.use_down {
        use_lines(g, player);
        g.world[player].use_down = true;
    }
    move_psprites(g, player);
    count_down(g.world, player);
}
/// Counts the tics of powers and of screen flashes.
fn count_down(world: &mut World, player: PlayerRef) {
    let p = &mut world[player];
    let had_shadow = p.powers[PowerType::Invisibility] != 0;
    if p.powers[PowerType::Strength] != 0 {
        // this one stays; it counts up since the red of the screen fades with time
        p.powers[PowerType::Strength] += 1;
    }
    for power in [
        PowerType::Invulnerability,
        PowerType::Invisibility,
        PowerType::Infrared,
        PowerType::Ironfeet,
    ] {
        if p.powers[power] != 0 {
            p.powers[power] -= 1;
        }
    }
    if p.damage_count != 0 {
        p.damage_count -= 1;
    }
    if p.bonus_count != 0 {
        p.bonus_count -= 1;
    }
    p.fixed_light = p.power_light();
    if had_shadow && p.powers[PowerType::Invisibility] == 0 {
        let mo = p.mobj();
        world[mo].flags.remove(MobjFlags::SHADOW);
    }
}

pub struct UserMovement {
    /// Whether the player who moved last stands on the ground.
    pub on_ground: bool,
}
impl UserMovement {
    pub const fn new() -> Self {
        Self { on_ground: false }
    }
}
