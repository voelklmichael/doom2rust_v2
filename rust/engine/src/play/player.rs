//! Player movement, view bobbing and per-tic player thinking (C: p_user.c).
use crate::math::tables::FINESINE;
use crate::play::mobj::set_mobj_state;
use crate::play::movement::use_lines;
use crate::play::sim::Sim;
use crate::play::specials::player_in_special_sector;
use crate::play::weapons::move_psprites;
use crate::play::world::World;
use crate::render::draw::Light;
use crate::render::view::point_to_angle2;
use crate::types::*;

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
        self.viewheight += self.deltaviewheight;
        if self.viewheight > VIEWHEIGHT {
            self.viewheight = VIEWHEIGHT;
            self.deltaviewheight = Fixed(0);
        }
        if self.viewheight < VIEWHEIGHT / 2 {
            self.viewheight = VIEWHEIGHT / 2;
            if self.deltaviewheight <= Fixed(0) {
                self.deltaviewheight = Fixed(1);
            }
        }
        if self.deltaviewheight != Fixed(0) {
            self.deltaviewheight += FRACUNIT / 4;
            if self.deltaviewheight == Fixed(0) {
                self.deltaviewheight = Fixed(1);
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
        let owns = |weapon| self.weaponowned[weapon];
        match number {
            0 => {
                // with the saw in hand and berserk, the key changes to the fist
                let wants_fist = self.readyweapon == WeaponType::Chainsaw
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
                && self.readyweapon != WeaponType::Supershotgun =>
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
        if self.weaponowned[weapon] && weapon != self.readyweapon && !is_missing {
            self.pendingweapon = Some(weapon);
        }
    }
}

/// Finds the height of the eyes, which bob while the player walks.
fn calc_height(world: &mut World, player: PlayerRef) {
    let Mobj {
        z,
        ceilingz,
        momx,
        momy,
        ..
    } = *world.player_mobj(player);
    let onground = world.user.onground;
    let angle = ((FINEANGLES / 20 * world.thinkers.leveltime) & FINEMASK) as usize;
    let p = &mut world[player];
    p.bob = (momx * momx + momy * momy).sar(2).min(MAXBOB);
    if p.cheats.intersects(CheatFlags::NOMOMENTUM) || !onground {
        // vanilla bug, kept: the ceiling does not limit the view here
        p.viewz = z + p.viewheight;
        return;
    }
    if p.playerstate == PlayerState::Live {
        p.settle_view();
    }
    let bob = p.bob / 2 * FINESINE[angle];
    p.viewz = (z + p.viewheight + bob).min(ceilingz - CEILING_DISTANCE);
}
fn is_on_ground(world: &World, player: PlayerRef) -> bool {
    let body = world.player_mobj(player);
    body.z <= body.floorz
}
/// Turns and pushes the player as their command says.
fn move_player(g: &mut Sim, player: PlayerRef) {
    /// The speed for one step of a command's movement.
    const STEP: i32 = 2048;
    let onground = is_on_ground(g.world, player);
    g.world.user.onground = onground;
    let Ticcmd {
        forwardmove,
        sidemove,
        angleturn,
        ..
    } = g.world[player].cmd;
    let mo = g.world[player].mobj();
    let body = &mut g.world[mo];
    body.angle = body.angle + Angle(((angleturn as i32) << 16) as u32);
    if onground {
        if forwardmove != 0 {
            body.push(body.angle, Fixed(forwardmove as i32 * STEP));
        }
        if sidemove != 0 {
            body.push(body.angle - ANG90, Fixed(sidemove as i32 * STEP));
        }
    }
    if (forwardmove != 0 || sidemove != 0) && body.state == Some(StateId::Play) {
        set_mobj_state(g, mo, Some(StateId::PlayRun1));
    }
}
/// A dead player falls down, looks at the killer, and waits for the use key.
fn death_think(g: &mut Sim, player: PlayerRef) {
    move_psprites(g, player);
    let p = &mut g.world[player];
    p.viewheight = (p.viewheight - FRACUNIT).max(DEAD_VIEWHEIGHT);
    p.deltaviewheight = Fixed(0);
    g.world.user.onground = is_on_ground(g.world, player);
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
    if fades && p.damagecount != 0 {
        // the red fades once the killer is in view
        p.damagecount -= 1;
    }
    if p.cmd.buttons & BT_USE != 0 {
        p.playerstate = PlayerState::Reborn;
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
        cmd.angleturn = 0;
        cmd.forwardmove = 100;
        cmd.sidemove = 0;
    }
    if g.world[player].playerstate == PlayerState::Dead {
        death_think(g, player);
        return;
    }
    let body = &mut g.world[mo];
    if body.reactiontime != 0 {
        // just teleported
        body.reactiontime -= 1;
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
        p.usedown = false;
    } else if !p.usedown {
        use_lines(g, player);
        g.world[player].usedown = true;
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
    if p.damagecount != 0 {
        p.damagecount -= 1;
    }
    if p.bonuscount != 0 {
        p.bonuscount -= 1;
    }
    p.fixed_light = p.power_light();
    if had_shadow && p.powers[PowerType::Invisibility] == 0 {
        let mo = p.mobj();
        world[mo].flags.remove(MobjFlags::SHADOW);
    }
}

pub struct UserMovement {
    /// Whether the player who moved last stands on the ground.
    pub onground: bool,
}
impl UserMovement {
    pub const fn new() -> Self {
        Self { onground: false }
    }
}
