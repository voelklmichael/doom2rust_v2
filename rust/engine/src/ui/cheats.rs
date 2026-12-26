//! Cheat codes (C: m_cheat.c, st_stuff.c).
use crate::game::GameState;
use crate::prelude::*;
use doom_sim::edition::Edition;
use doom_sim::pickups::give_power;
use doom_sim::player::Armor;
use doom_sim::sim::Sim;
use doom_sim::world::World;

/// A cheat code and how much of it has been typed.
pub struct Cheat {
    code: &'static [u8],
    /// How many characters of the player's choice follow the code, at most 2.
    parameters: usize,
    /// How many characters of the code and the parameters have been typed.
    typed: usize,
    parameter: [u8; 2],
}

impl Cheat {
    pub const fn new(code: &'static str) -> Self {
        Self::with_parameters(code, 0)
    }

    const fn with_parameters(code: &'static str, parameters: usize) -> Self {
        Self {
            code: code.as_bytes(),
            parameters,
            typed: 0,
            parameter: [0; 2],
        }
    }

    /// Feeds the next character; its parameters if that completes the cheat.
    ///
    /// A wrong character starts the code over, and does not count as the first one itself.
    pub fn check(&mut self, character: u8) -> Option<[u8; 2]> {
        match self.code.get(self.typed) {
            Some(&expected) if character != expected => self.typed = 0,
            Some(_) => self.typed += 1,
            None => {
                self.parameter[self.typed - self.code.len()] = character;
                self.typed += 1;
            }
        }
        if self.typed < self.code.len() + self.parameters {
            return None;
        }
        self.typed = 0;
        Some(self.parameter)
    }
}

/// What a cheat code does.
#[derive(Copy, Clone, PartialEq, Eq)]
enum Effect {
    God,
    Weapons,
    WeaponsAndKeys,
    Music,
    /// Walking through walls, in Doom and in Doom II.
    NoClip,
    NoClip2,
    Power(PowerType),
    ListPowers,
    Chainsaw,
    Position,
    Level,
}

type Code = (Cheat, Effect);

/// The cheat codes, apart from the one of the automap.
///
/// In `first` and in `last`, a character that completes a code is not fed to those behind it.
pub struct Cheats {
    first: [Code; 6],
    powers: [Code; 6],
    last: [Code; 3],
    level: Code,
}

impl Cheats {
    pub const fn new() -> Self {
        Self {
            first: [
                (Cheat::new("iddqd"), Effect::God),
                (Cheat::new("idfa"), Effect::Weapons),
                (Cheat::new("idkfa"), Effect::WeaponsAndKeys),
                (Cheat::with_parameters("idmus", 2), Effect::Music),
                (Cheat::new("idspispopd"), Effect::NoClip),
                (Cheat::new("idclip"), Effect::NoClip2),
            ],
            powers: [
                (
                    Cheat::new("idbeholdv"),
                    Effect::Power(PowerType::Invulnerability),
                ),
                (Cheat::new("idbeholds"), Effect::Power(PowerType::Strength)),
                (
                    Cheat::new("idbeholdi"),
                    Effect::Power(PowerType::Invisibility),
                ),
                (Cheat::new("idbeholdr"), Effect::Power(PowerType::Ironfeet)),
                (Cheat::new("idbeholda"), Effect::Power(PowerType::Allmap)),
                (Cheat::new("idbeholdl"), Effect::Power(PowerType::Infrared)),
            ],
            last: [
                (Cheat::new("idbehold"), Effect::ListPowers),
                (Cheat::new("idchoppers"), Effect::Chainsaw),
                (Cheat::new("idmypos"), Effect::Position),
            ],
            level: (Cheat::with_parameters("idclev", 2), Effect::Level),
        }
    }

    /// Feeds a character; what it completes, with the parameters. Only the codes for the level work on
    /// nightmare.
    fn check(&mut self, typed: u8, nightmare: bool, doom2: bool) -> Option<(Effect, [u8; 2])> {
        let feed = |(cheat, effect): &mut Code| Some((*effect, cheat.check(typed)?));
        let mut complete = None;
        if !nightmare {
            let other_noclip = if doom2 {
                Effect::NoClip
            } else {
                Effect::NoClip2
            };
            complete = self
                .first
                .iter_mut()
                .filter(|(_, effect)| *effect != other_noclip)
                .find_map(feed);
            for code in &mut self.powers {
                complete = feed(code).or(complete);
            }
            complete = self.last.iter_mut().find_map(feed).or(complete);
        }
        feed(&mut self.level).or(complete)
    }
}

/// Feeds a character that was typed in a level to the cheats, and does what it completes. Returns whether it
/// completed one.
pub fn type_cheat(g: &mut GameState, typed: u8) -> bool {
    if g.rules.netgame {
        return false;
    }
    let nightmare = g.rules.skill == Skill::Nightmare;
    let doom2 = g.edition.mission.base() != GameMission::Doom;
    let Some((effect, parameter)) = g.ui.cheats.check(typed, nightmare, doom2) else {
        return false;
    };
    let console = PlayerRef(g.rules.console_player);
    let player = &mut g.world.roster[console];
    let message = match effect {
        Effect::God => {
            if toggle(player, CheatFlags::GOD_MODE) {
                heal(&mut g.world, console);
                "Degreelessness Mode On"
            } else {
                "Degreelessness Mode Off"
            }
        }
        Effect::Weapons => {
            give_weapons(player);
            "Ammo (no keys) Added"
        }
        Effect::WeaponsAndKeys => {
            give_weapons(player);
            player.cards.fill(true);
            "Very Happy Ammo Added"
        }
        // Versions before Ultimate Doom can pick a track of Doom II that the WAD lacks.
        Effect::Music => match chosen_music(parameter, &g.edition)
            .filter(|music| g.wad.has(&format!("d_{}", music.lump_name())))
        {
            Some(music) => {
                g.cues.music(music, true);
                "Music Change"
            }
            None => "IMPOSSIBLE SELECTION",
        },
        Effect::NoClip | Effect::NoClip2 => {
            if toggle(player, CheatFlags::NO_CLIP) {
                "No Clipping Mode ON"
            } else {
                "No Clipping Mode OFF"
            }
        }
        Effect::Power(power) => {
            toggle_power(&mut g.sim(), console, power);
            "Power-up Toggled"
        }
        Effect::ListPowers => "inVuln, Str, Inviso, Rad, Allmap, or Lite-amp",
        Effect::Chainsaw => {
            player.owned_weapons[WeaponType::Chainsaw] = true;
            player.powers[PowerType::Invulnerability] = 1;
            "... doesn't suck - GM"
        }
        Effect::Position => {
            let position = position_of(g.world.player_mobj(console));
            g.world.roster[console].message = Some(position.into());
            return true;
        }
        Effect::Level => {
            let Some((episode, map)) = chosen_level(parameter, &g.edition) else {
                return true;
            };
            let skill = g.rules.skill;
            g.flow.new_game(skill, episode, map);
            "Changing Level..."
        }
    };
    g.world.roster[console].message = Some(message.into());
    true
}

/// Full health for the player and their body.
fn heal(world: &mut World, player: PlayerRef) {
    let player = &mut world.roster[player];
    player.health = 100;
    if let Some(mobj) = world.thinkers.get_mut(player.mo) {
        mobj.health = 100;
    }
}

/// Where a thing is and looks, as "idmypos" tells it.
fn position_of(Mobj { angle, x, y, .. }: &Mobj) -> String {
    format!("ang=0x{:x};x,y=(0x{x:x},0x{y:x})", angle.0)
}

/// Turns a cheat on or off; true if it is on now.
fn toggle(player: &mut Player, cheat: CheatFlags) -> bool {
    player.cheats ^= cheat;
    player.cheats.intersects(cheat)
}

/// Gives a power, or takes it away.
fn toggle_power(g: &mut Sim, player: PlayerRef, power: PowerType) {
    match &mut g.world[player].powers[power] {
        0 => {
            give_power(g, player, power);
        }
        left if power == PowerType::Strength => *left = 0,
        // It runs out in the next tic.
        left => *left = 1,
    }
}

/// All weapons, full ammo and blue armor.
fn give_weapons(player: &mut Player) {
    player.armor = Some(Armor::Blue);
    player.armor_points = Armor::Blue.points();
    player.owned_weapons.fill(true);
    player.ammo = player.max_ammo;
}

/// The music for the two digits of "idmus".
///
/// They count from 0 in Doom II, and are an episode and a map in Doom; but versions before Ultimate Doom
/// take them for a number in Doom II as well.
fn chosen_music([tens, ones]: [u8; 2], edition: &Edition) -> Option<Music> {
    let digit = |character: u8, first: u8| character as i32 - first as i32;
    let doom2 = edition.mode == GameMode::Commercial;
    let (first, number, last) = if doom2 || edition.version < GameVersion::Ultimate {
        let number = digit(tens, b'0') * 10 + digit(ones, b'0') - 1;
        (Music::Runnin, number, 34)
    } else {
        let number = digit(tens, b'1') * 9 + digit(ones, b'1');
        (Music::E1m1, number, 31)
    };
    if (0..=last).contains(&number) {
        first.plus(number as usize)
    } else {
        None
    }
}

/// The episode and the map for the two digits of "idclev", if the game has them.
fn chosen_level([tens, ones]: [u8; 2], edition: &Edition) -> Option<(usize, usize)> {
    let digit = |character: u8| character as i32 - b'0' as i32;
    let (mut episode, map) = if edition.mode == GameMode::Commercial {
        (1, digit(tens) * 10 + digit(ones))
    } else {
        (digit(tens), digit(ones))
    };
    if edition.version == GameVersion::Chex {
        episode = 1;
    }
    let (last_episode, last_map) = match edition.mode {
        GameMode::Shareware => (1, 9),
        GameMode::Registered => (3, 9),
        GameMode::Retail => (4, 9),
        GameMode::Commercial => (1, 40),
    };
    let exists = (1..=last_episode).contains(&episode) && (1..=last_map).contains(&map);
    exists.then_some((episode as usize, map as usize))
}
