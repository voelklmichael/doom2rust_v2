//! What is held down on the keyboard, the mouse and the joystick, and the commands made from it.
use crate::game::GameState;
use crate::game::controls::*;
use crate::game::main_loop::BACKUP_TICS;
use crate::prelude::*;
use doom_sim::command::BT_CHANGE;
use doom_sim::command::BT_WEAPON_SHIFT;
use doom_sim::edition::Edition;
use doom_sim::roster::RosterState;
use doom_sim::rules::GameRules;

/// The turn of one tic: normal, fast, and slow for the first tics that a key is held.
const TURN: i16 = 640;
const FAST_TURN: i16 = 1280;
const SLOW_TURN: i16 = 320;
const SLOW_TURN_TICS: i32 = 6;
/// Two clicks belong together if they are not farther apart than this.
const DOUBLE_CLICK_TICS: i32 = 20;

/// The weapons in the order of their number keys, each with the weapon that the key stands for.
const WEAPON_ORDER: [(WeaponType, WeaponType); 9] = [
    (WeaponType::Fist, WeaponType::Fist),
    (WeaponType::Chainsaw, WeaponType::Fist),
    (WeaponType::Pistol, WeaponType::Pistol),
    (WeaponType::Shotgun, WeaponType::Shotgun),
    (WeaponType::Supershotgun, WeaponType::Shotgun),
    (WeaponType::Chaingun, WeaponType::Chaingun),
    (WeaponType::Missile, WeaponType::Missile),
    (WeaponType::Plasma, WeaponType::Plasma),
    (WeaponType::Bfg, WeaponType::Bfg),
];

#[derive(Clone, Copy)]
enum WeaponChange {
    Previous,
    Next,
}

/// What a pointing device asks the player to do.
#[derive(Clone, Copy, Debug)]
pub struct Steer {
    /// The direction to turn to.
    pub heading: Angle,
    pub pace: SteerPace,
    pub attack: bool,
    pub open: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SteerPace {
    Stand,
    Walk,
    Run,
}

/// How far a player who is steered turns in one tic.
const STEER_TURN: i32 = 4096;
/// Up to which difference to the heading (in 65536ths of a turn) one walks and shoots.
const WALK_DEVIATION: i32 = 0x2000;
const SHOOT_DEVIATION: i32 = 0x400;

/// How far a player goes in one tic.
#[derive(Clone, Copy)]
struct Pace {
    forward: i32,
    side: i32,
}
impl Pace {
    fn scale(&mut self, percent: i32) {
        self.forward = self.forward * percent / 100;
        self.side = self.side * percent / 100;
    }
}

struct DoubleClick {
    is_pressed: bool,
    clicks: i32,
    /// Tics since the button was last pressed or released.
    tics: i32,
}
impl DoubleClick {
    const fn new() -> Self {
        Self {
            is_pressed: false,
            clicks: 0,
            tics: 0,
        }
    }
    /// Whether this is the second press of a double click.
    fn update(&mut self, is_pressed: bool, tics: i32) -> bool {
        if is_pressed != self.is_pressed && self.tics > 1 {
            self.is_pressed = is_pressed;
            if is_pressed {
                self.clicks += 1;
            }
            if self.clicks == 2 {
                self.clicks = 0;
                return true;
            }
            self.tics = 0;
        } else {
            self.tics += tics;
            if self.tics > DOUBLE_CLICK_TICS {
                self.clicks = 0;
                self.is_pressed = false;
            }
        }
        false
    }
}

/// Where the joystick is held: negative is left or forward.
#[derive(Clone, Copy, Default)]
struct Joystick {
    x: i32,
    y: i32,
    strafe: i32,
}

pub struct InputState {
    pub steer: Option<Steer>,
    /// By key code.
    keys: [bool; 256],
    mouse_buttons: [bool; 8],
    joystick_buttons: [bool; 20],
    /// How far the mouse was moved since the last command: to the right, and forward.
    mouse: (i32, i32),
    joystick: Joystick,
    weapon_change: Option<WeaponChange>,
    /// For how long a turn is held.
    turn_tics: i32,
    /// Double clicking on one of these buttons uses, like the use key.
    forward_clicks: DoubleClick,
    strafe_clicks: DoubleClick,
    walk: Pace,
    run: Pace,
    /// What rounding took from the last turn, while turns are made in steps.
    turn_remainder: i16,
}

/// Presses and releases buttons; returns the weapon change asked for by one that is newly pressed.
fn update_buttons(
    buttons: &mut [bool],
    pressed: u32,
    previous: Option<usize>,
    next: Option<usize>,
) -> Option<WeaponChange> {
    let mut change = None;
    for (i, button) in buttons.iter_mut().enumerate() {
        let was_pressed = core::mem::replace(button, pressed & 1 << i != 0);
        if *button && !was_pressed {
            if Some(i) == previous {
                change = Some(WeaponChange::Previous);
            } else if Some(i) == next {
                change = Some(WeaponChange::Next);
            }
        }
    }
    change
}

impl InputState {
    pub const fn new() -> Self {
        Self {
            steer: None,
            keys: [false; 256],
            mouse_buttons: [false; 8],
            joystick_buttons: [false; 20],
            mouse: (0, 0),
            joystick: Joystick {
                x: 0,
                y: 0,
                strafe: 0,
            },
            weapon_change: None,
            turn_tics: 0,
            forward_clicks: DoubleClick::new(),
            strafe_clicks: DoubleClick::new(),
            walk: Pace {
                forward: 0x19,
                side: 0x18,
            },
            run: Pace {
                forward: 0x32,
                side: 0x28,
            },
            turn_remainder: 0,
        }
    }

    /// Makes the player faster or slower.
    pub fn scale_pace(&mut self, percent: i32) {
        self.walk.scale(percent);
        self.run.scale(percent);
    }

    /// Forgets what is held down, as a level starts.
    pub fn release_all(&mut self) {
        self.keys.fill(false);
        self.mouse_buttons.fill(false);
        self.joystick_buttons.fill(false);
        self.mouse = (0, 0);
        self.joystick = Joystick::default();
    }

    pub fn is_down(&self, key: u8) -> bool {
        self.keys[key as usize]
    }
    /// Whether the mouse button is down that a control is bound to.
    fn is_mouse_down(&self, button: Option<usize>) -> bool {
        button.is_some_and(|b| self.mouse_buttons[b])
    }
    /// Whether the joystick button is down that a control is bound to.
    fn is_joystick_down(&self, button: Option<usize>) -> bool {
        button.is_some_and(|b| self.joystick_buttons[b])
    }

    pub fn press_key(&mut self, key: u8) {
        self.keys[key as usize] = true;
        if Some(key) == KEY_PREVIOUS_WEAPON {
            self.weapon_change = Some(WeaponChange::Previous);
        } else if Some(key) == KEY_NEXT_WEAPON {
            self.weapon_change = Some(WeaponChange::Next);
        }
    }
    pub fn release_key(&mut self, key: u8) {
        self.keys[key as usize] = false;
    }
    pub fn move_mouse(&mut self, buttons: u32, dx: i32, dy: i32) {
        let change = update_buttons(
            &mut self.mouse_buttons,
            buttons,
            MOUSE_PREVIOUS_WEAPON,
            MOUSE_NEXT_WEAPON,
        );
        self.weapon_change = change.or(self.weapon_change);
        self.mouse = (dx, dy);
    }
    pub fn move_joystick(&mut self, buttons: u32, x: i32, y: i32, strafe: i32) {
        let change = update_buttons(
            &mut self.joystick_buttons,
            buttons,
            JOY_PREVIOUS_WEAPON,
            JOY_NEXT_WEAPON,
        );
        self.weapon_change = change.or(self.weapon_change);
        self.joystick = Joystick { x, y, strafe };
    }

    fn is_strafing(&self) -> bool {
        self.is_down(KEY_STRAFE)
            || self.is_mouse_down(MOUSE_STRAFE)
            || self.is_joystick_down(JOY_STRAFE)
    }

    /// Sets how a command moves and turns, for a step of this many tics.
    fn add_movement(&mut self, command: &mut TicCommand, tics: i32) {
        /// -1, 0 or 1 for each of two opposite directions that is held.
        fn direction(negative: bool, positive: bool) -> i32 {
            positive as i32 - negative as i32
        }
        let is_running = self.is_down(KEY_SPEED) || self.is_joystick_down(JOY_SPEED);
        let pace = if is_running { self.run } else { self.walk };
        let Joystick { x, y, strafe } = self.joystick;

        // Keys and joystick add up to twice the speed, as in vanilla.
        let (left, right) = (self.is_down(KEY_LEFT), self.is_down(KEY_RIGHT));
        let turn = direction(left, right) + direction(x < 0, x > 0);
        if left || right || x != 0 {
            self.turn_tics += tics;
        } else {
            self.turn_tics = 0;
        }
        let turn_speed = if self.turn_tics < SLOW_TURN_TICS {
            SLOW_TURN
        } else if is_running {
            FAST_TURN
        } else {
            TURN
        };

        let is_left = self.is_down(KEY_STRAFE_LEFT)
            || self.is_joystick_down(JOY_STRAFE_LEFT)
            || self.is_mouse_down(MOUSE_STRAFE_LEFT)
            || strafe < 0;
        let is_right = self.is_down(KEY_STRAFE_RIGHT)
            || self.is_joystick_down(JOY_STRAFE_RIGHT)
            || self.is_mouse_down(MOUSE_STRAFE_RIGHT)
            || strafe > 0;
        let ahead = direction(self.is_down(KEY_DOWN), self.is_down(KEY_UP))
            + direction(y > 0, y < 0)
            + direction(
                self.is_mouse_down(MOUSE_BACKWARD),
                self.is_mouse_down(MOUSE_FORWARD),
            );
        let (mouse_x, mouse_y) = core::mem::take(&mut self.mouse);
        let forward = ahead * pace.forward + mouse_y;
        let mut side = direction(is_left, is_right) * pace.side;
        if self.is_strafing() {
            side += turn * pace.side + mouse_x * 2;
        } else {
            let turn = (turn as i16).wrapping_mul(turn_speed);
            command.angle_turn = 0_i16.wrapping_sub(turn).wrapping_sub((mouse_x * 8) as i16);
        }

        // Nobody is faster than running straight ahead.
        let limit = self.run.forward;
        command.forward_move = forward.min(limit).max(-limit) as i8;
        command.side_move = side.min(limit).max(-limit) as i8;
    }

    /// Turns the player, whose body looks in the direction `facing`, to where they are steered; once they look
    /// there they walk and shoot.
    fn add_steering(&self, command: &mut TicCommand, facing: Angle) {
        let Some(steer) = self.steer else {
            return;
        };
        let turn = (steer.heading - facing).0 as i32 >> 16;
        command.angle_turn = turn.clamp(-STEER_TURN, STEER_TURN) as i16;
        if turn.abs() < WALK_DEVIATION {
            command.forward_move = match steer.pace {
                SteerPace::Stand => 0,
                SteerPace::Walk => self.walk.forward as i8,
                SteerPace::Run => self.run.forward as i8,
            };
        }
        if steer.attack && turn.abs() < SHOOT_DEVIATION {
            command.buttons |= BT_ATTACK;
        }
        if steer.open {
            command.buttons |= BT_USE;
        }
    }

    /// Fire, use, and what the number keys stand for.
    fn add_buttons(&mut self, command: &mut TicCommand, tics: i32) {
        if self.is_down(KEY_FIRE)
            || self.is_mouse_down(MOUSE_FIRE)
            || self.is_joystick_down(JOY_FIRE)
        {
            command.buttons |= BT_ATTACK;
        }
        if self.is_down(KEY_USE) || self.is_joystick_down(JOY_USE) || self.is_mouse_down(MOUSE_USE)
        {
            command.buttons |= BT_USE;
            self.forward_clicks.clicks = 0;
        }
        let forward = self.is_mouse_down(MOUSE_FORWARD);
        let strafe = self.is_mouse_down(MOUSE_STRAFE) || self.is_joystick_down(JOY_STRAFE);
        if self.forward_clicks.update(forward, tics) {
            command.buttons |= BT_USE;
        }
        if self.strafe_clicks.update(strafe, tics) {
            command.buttons |= BT_USE;
        }
    }

    /// The number of the weapon whose key is held.
    fn weapon_key(&self) -> Option<u8> {
        let weapon = KEY_WEAPONS.iter().position(|&key| self.is_down(key));
        weapon.map(|number| number as u8)
    }

    /// Lets a command turn only as far as a demo can store, and keeps the rest for the next one.
    fn turn_in_steps(&mut self, command: &mut TicCommand) {
        let wanted = command.angle_turn.wrapping_add(self.turn_remainder);
        command.angle_turn = wanted.wrapping_add(128) & !0xff;
        self.turn_remainder = wanted.wrapping_sub(command.angle_turn);
    }
}

fn is_selectable(player: &Player, edition: &Edition, weapon: WeaponType) -> bool {
    let is_in_game = match weapon {
        WeaponType::Supershotgun => edition.mission.base() != GameMission::Doom,
        WeaponType::Plasma | WeaponType::Bfg => {
            edition.mission != GameMission::Doom || edition.mode != GameMode::Shareware
        }
        // The key for the fist selects the chainsaw, except for a berserk player.
        WeaponType::Fist => {
            !player.owned_weapons[WeaponType::Chainsaw] || player.powers[PowerType::Strength] != 0
        }
        _ => true,
    };
    is_in_game && player.owned_weapons[weapon]
}

/// The weapon key for the weapon before or after the current one.
fn changed_weapon(
    roster: &RosterState,
    rules: &GameRules,
    edition: &Edition,
    change: WeaponChange,
) -> WeaponType {
    let player = &roster.players[rules.console_player];
    let current = player.pending_weapon.unwrap_or(player.ready_weapon);
    let start = WEAPON_ORDER
        .iter()
        .position(|&(weapon, _)| weapon == current)
        .unwrap_or(0);
    let count = WEAPON_ORDER.len();
    let (_, key) = (1..count)
        .map(|distance| match change {
            WeaponChange::Next => WEAPON_ORDER[(start + distance) % count],
            WeaponChange::Previous => WEAPON_ORDER[(start + count - distance) % count],
        })
        .find(|&(weapon, _)| is_selectable(player, edition, weapon))
        .unwrap_or(WEAPON_ORDER[start]);
    key
}

/// The command of this player for the tic with number `make_tic`.
pub fn build_command(g: &mut GameState, make_tic: i32) -> TicCommand {
    let tics = g.main_loop.ticdup;
    let mut command = TicCommand {
        consistency: g.flow.consistency[g.rules.console_player][(make_tic % BACKUP_TICS) as usize],
        chat_char: g.ui.hud.next_chat_character(),
        ..TicCommand::zeroed()
    };
    g.input.add_movement(&mut command, tics);
    g.input.add_buttons(&mut command, tics);
    let player = &g.world.roster.players[g.rules.console_player];
    if g.flow.state == Showing::Level
        && let Some(body) = g.world.thinkers.get(player.mo)
    {
        g.input.add_steering(&mut command, body.angle);
    }

    let change = g.input.weapon_change.take();
    let weapon = match change {
        Some(change) if g.flow.state == Showing::Level => {
            Some(changed_weapon(&g.world.roster, &g.rules, &g.edition, change) as u8)
        }
        _ => g.input.weapon_key(),
    };
    if let Some(weapon) = weapon {
        command.buttons |= BT_CHANGE | weapon << BT_WEAPON_SHIFT;
    }

    if let Some(buttons) = g.flow.take_special_buttons() {
        command.buttons = buttons;
    }
    if g.demo.turns_in_steps {
        g.input.turn_in_steps(&mut command);
    }
    command
}
