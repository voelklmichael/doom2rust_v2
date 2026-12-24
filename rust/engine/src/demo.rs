//! Demos: the commands of all players, recorded to a file or played back from a lump.
use crate::d_main::advance_demo;
use crate::error::DoomError;
use crate::g_game::{back_to_one_player, init_new};
use crate::game::GameState;
use crate::i_system::{i_error, i_quit};
use crate::i_timer::get_time;
use crate::m_controls::KEY_DEMO_QUIT;
use crate::prelude::*;
use crate::types::*;

/// Follows on the last command.
const MARKER: u8 = 0x80;
/// The version of demos that store the turns in two bytes.
const LONG_TURNS_VERSION: u8 = 111;
/// Version, skill, episode, map, deathmatch, respawn, fast, no monsters, player, and who is there.
const HEADER_LENGTH: usize = 13;
/// Vanilla ends a recording when it gets this long.
const MAX_LENGTH: usize = 0x20000;

pub struct DemoState {
    recording: Option<Recording>,
    playback: Option<Playback>,
    /// Turns are stored in two bytes instead of one.
    long_turns: bool,
    /// Commands turn in the steps that a demo can store.
    pub turns_in_steps: bool,
    /// The demo is one of a net game.
    pub is_net_game: bool,
    /// The program ends after the demo.
    pub is_single: bool,
    /// The demo is played as fast as possible, to measure the speed.
    pub is_timed: bool,
    start_time: i32,
}
struct Recording {
    file: String,
    data: Vec<u8>,
}
struct Playback {
    data: Vec<u8>,
    position: usize,
}

impl DemoState {
    pub const fn new() -> Self {
        Self {
            recording: None,
            playback: None,
            long_turns: false,
            turns_in_steps: false,
            is_net_game: false,
            is_single: false,
            is_timed: false,
            start_time: 0,
        }
    }
    pub fn is_playing(&self) -> bool {
        self.playback.is_some()
    }
    pub fn is_recording(&self) -> bool {
        self.recording.is_some()
    }
    pub fn stop_playing(&mut self) {
        self.playback = None;
    }
}

impl Playback {
    /// Replaces what a demo stores of a command; false at the end of the demo.
    fn next(&mut self, command: &mut Ticcmd, long_turns: bool) -> bool {
        let length = if long_turns { 5 } else { 4 };
        let rest = &self.data[self.position..];
        if rest.first() == Some(&MARKER) || rest.len() < length {
            return false;
        }
        decode(&rest[..length], command);
        self.position += length;
        true
    }
}

fn encode(command: &Ticcmd, long_turns: bool) -> Vec<u8> {
    let forward = command.forwardmove.cast_unsigned();
    let side = command.sidemove.cast_unsigned();
    let [low, high] = command.angleturn.to_le_bytes();
    if long_turns {
        vec![forward, side, low, high, command.buttons]
    } else {
        vec![forward, side, high, command.buttons]
    }
}
fn decode(bytes: &[u8], command: &mut Ticcmd) {
    let (forward, side, turn, buttons) = match *bytes {
        [forward, side, high, buttons] => (forward, side, [0, high], buttons),
        [forward, side, low, high, buttons] => (forward, side, [low, high], buttons),
        _ => return,
    };
    command.forwardmove = forward.cast_signed();
    command.sidemove = side.cast_signed();
    command.angleturn = i16::from_le_bytes(turn);
    command.buttons = buttons;
}

/// The version that the demos of a game have; Doom 1.2 does not write any.
fn version_code(version: GameVersion) -> Result<u8, DoomError> {
    match version {
        GameVersion::Doom1_2 => Err(DoomError::NoDemoVersion),
        GameVersion::Doom1_666 => Ok(106),
        GameVersion::Doom1_7 => Ok(107),
        GameVersion::Doom1_8 => Ok(108),
        _ => Ok(109),
    }
}
fn version_description(version: u8) -> String {
    let name = match version {
        0..=4 => "v1.0/v1.1/v1.2",
        104 => "v1.4",
        105 => "v1.5",
        106 => "v1.6/v1.666",
        107 => "v1.7/v1.7a",
        108 => "v1.8",
        109 => "v1.9",
        _ => return format!("{}.{} (unknown)", version / 100, version % 100),
    };
    name.to_string()
}

/// Records the game from now on.
pub fn start_recording(g: &mut GameState, name: &str) -> Result<(), DoomError> {
    let long_turns = g.config.longtics;
    let version = if long_turns {
        LONG_TURNS_VERSION
    } else {
        version_code(g.doomstat.gameversion)?
    };
    let rules = &g.rules;
    let mut data = vec![
        version,
        rules.gameskill as u8,
        rules.gameepisode as u8,
        rules.gamemap as u8,
        rules.deathmatch,
        rules.respawn_option as u8,
        rules.fast_option as u8,
        rules.no_monsters as u8,
        rules.consoleplayer as u8,
    ];
    data.extend(g.world.roster.playeringame.map(|in_game| in_game as u8));
    g.demo.long_turns = long_turns;
    g.demo.turns_in_steps = !long_turns;
    g.demo.recording = Some(Recording {
        file: format!("{name}.lmp"),
        data,
    });
    Ok(())
}

/// Records the command of a player, and changes it to what the demo has stored.
pub fn record_command(g: &mut GameState, player: usize) {
    if g.input.gamekeydown[KEY_DEMO_QUIT] {
        stop_demo(g);
    }
    let Some(recording) = &mut g.demo.recording else {
        return;
    };
    let command = &mut g.world.roster.players[player].cmd;
    let bytes = encode(command, g.demo.long_turns);
    // a very high -turbo makes a command look like the end of the demo
    if recording.data.len() + 16 > MAX_LENGTH || bytes[0] == MARKER {
        stop_demo(g);
        return;
    }
    decode(&bytes, command);
    recording.data.extend(bytes);
}

/// Starts the game of a demo.
pub fn play_demo(g: &mut GameState, lump: &str) -> Result<(), DoomError> {
    let data = g.w_wad.lump_vec_name(lump);
    let Some(&header) = data.first_chunk::<HEADER_LENGTH>() else {
        return Err(DoomError::BadDemo(lump.to_string()));
    };
    let [
        version,
        skill,
        episode,
        map,
        deathmatch,
        respawn,
        fast,
        no_monsters,
        player,
        in_game @ ..,
    ] = header;
    let expected = version_code(g.doomstat.gameversion)?;
    if version == expected {
        g.demo.long_turns = false;
    } else if version == LONG_TURNS_VERSION {
        g.demo.long_turns = true;
    } else {
        host_print!(
            g,
            "Demo is from a different game version!\n(read {}, should be {})\n\n*** You may need to upgrade your version of Doom to v1.9. ***\n    See: https://www.doomworld.com/classicdoom/info/patches.php\n    This appears to be {}.",
            version,
            expected,
            version_description(version)
        );
    }
    let (Some(&skill), 0..4) = (Skill::ALL.get(skill as usize), player) else {
        return Err(DoomError::BadDemo(lump.to_string()));
    };
    g.rules.deathmatch = deathmatch;
    g.rules.respawn_option = respawn != 0;
    g.rules.fast_option = fast != 0;
    g.rules.no_monsters = no_monsters != 0;
    g.rules.consoleplayer = player as usize;
    g.world.roster.playeringame = in_game.map(|b| b != 0);
    if g.world.roster.playeringame[1] {
        g.rules.netgame = true;
        g.demo.is_net_game = true;
    }
    init_new(g, skill, episode as usize, map as usize)?;
    g.demo.start_time = get_time(&mut *g.host, &mut g.i_timer);
    g.g_game.usergame = false;
    g.demo.playback = Some(Playback {
        data,
        position: HEADER_LENGTH,
    });
    Ok(())
}

/// Replaces the command of a player by the next one of the demo.
pub fn read_command(g: &mut GameState, player: usize) {
    let long_turns = g.demo.long_turns;
    let command = &mut g.world.roster.players[player].cmd;
    if let Some(playback) = &mut g.demo.playback
        && !playback.next(command, long_turns)
    {
        stop_demo(g);
    }
}

/// Ends the demo that is played or recorded, if there is one. After a recording, or when the speed
/// was measured, the program ends.
pub fn stop_demo(g: &mut GameState) {
    if core::mem::take(&mut g.demo.is_timed) {
        let tics = g.world.gametic;
        let real_tics = get_time(&mut *g.host, &mut g.i_timer) - g.demo.start_time;
        let fps = (tics as f32 * TICRATE as f32 / real_tics as f32) as f64;
        g.demo.stop_playing();
        i_error(
            g,
            &format!("timed {tics} gametics in {real_tics} realtics ({fps:.6} fps)"),
        );
    }
    if g.demo.is_playing() {
        back_to_one_player(g);
        if g.demo.is_single {
            i_quit(g);
        } else {
            advance_demo(&mut g.d_main);
        }
    } else if let Some(mut recording) = g.demo.recording.take() {
        recording.data.push(MARKER);
        g.host.write_file(&recording.file, &recording.data);
        i_error(g, &format!("Demo {} recorded", recording.file));
    }
}
