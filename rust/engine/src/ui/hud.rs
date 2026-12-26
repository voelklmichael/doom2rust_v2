//! Heads-up display: messages, chat and level title (C: hu_stuff.c).
use crate::game::GameState;
use crate::game::controls::{KEY_MESSAGE_REFRESH, KEY_MULTI_MSG};
use crate::prelude::*;
use crate::ui::text::{TextLine, ToggledLine, erase_rows};
use alloc::collections::VecDeque;
use doom_pictures::canvas::Canvas;
use doom_pictures::font::Font;
use doom_sim::cues::Cues;
use doom_sim::edition::Edition;
use doom_sim::roster::RosterState;
use doom_sim::rules::GameRules;

const MESSAGE_TICS: i32 = 4 * TICRATE;
/// Chat to all players starts with this character, chat to one player with his number from 1 on.
const BROADCAST: u8 = 5;
/// Chat characters that can wait to be sent.
const CHAT_QUEUE_LENGTH: usize = 127;

pub struct Hud {
    /// Name of the level, shown on the automap.
    title: TextLine,
    message: ToggledLine,
    message_tics: i32,
    /// The next message is shown even if messages are off, and even if the shown one is locked.
    forced: bool,
    /// The shown message stays until its time is over.
    locked: bool,

    /// What the player types.
    chat: ToggledLine,
    /// The alt key is down: digits send a whole sentence.
    alt_down: bool,
    /// Characters that still have to be sent, one in each tic.
    outgoing: VecDeque<u8>,
    /// How often the player tried to chat with himself.
    monologues: u32,
    /// Whom each of the other players writes to, and what he has written so far.
    recipients: [u8; MAX_PLAYERS],
    incoming: [String; MAX_PLAYERS],
}

impl Hud {
    pub const fn new() -> Self {
        Self {
            title: TextLine::new(),
            message: ToggledLine::new(),
            message_tics: 0,
            forced: false,
            locked: false,
            chat: ToggledLine::new(),
            alt_down: false,
            outgoing: VecDeque::new(),
            monologues: 0,
            recipients: [0; MAX_PLAYERS],
            incoming: [const { String::new() }; MAX_PLAYERS],
        }
    }

    /// Clears everything for a new level with the name `title`.
    pub fn start(&mut self, title: &str, line_height: i32) {
        self.forced = false;
        self.locked = false;
        self.message.start((0, 0));
        self.title.start((0, 167 - line_height));
        self.title.set_text("", title);
        self.chat.start((0, line_height + 1));
        self.incoming.iter_mut().for_each(String::clear);
    }

    /// Is the player typing a message? Then most keys are part of it.
    pub fn is_chatting(&self) -> bool {
        self.chat.is_shown()
    }

    /// Shows the next message even if messages are off.
    pub fn force_message(&mut self) {
        self.forced = true;
    }

    pub fn draw(&self, canvas: &mut Canvas, font: &Font, automap: bool) {
        self.message.draw(canvas, font, "");
        self.chat.draw(canvas, font, "_");
        if automap {
            self.title.draw(canvas, font, "");
        }
    }

    pub fn tick(
        &mut self,
        roster: &mut RosterState,
        rules: &GameRules,
        mode: GameMode,
        show_messages: bool,
        cues: &mut Cues,
    ) {
        if self.message_tics != 0 {
            self.message_tics -= 1;
            if self.message_tics == 0 {
                self.message.hide();
                self.locked = false;
            }
        }
        if self.forced || show_messages && !self.locked {
            let message = roster.players[rules.console_player].message.take();
            if let Some(message) = message {
                self.show_message("", &message);
                self.locked = core::mem::take(&mut self.forced);
            }
        }
        if rules.netgame {
            for i in 0..MAX_PLAYERS {
                if !roster.in_game[i] || i == rules.console_player {
                    continue;
                }
                let character = core::mem::take(&mut roster.players[i].cmd.chat_char);
                if character != 0 && self.receive(i, character, rules.console_player) {
                    let commercial = mode == GameMode::Commercial;
                    cues.start(if commercial { Sfx::Radio } else { Sfx::Tink });
                }
            }
        }
    }

    fn show_message(&mut self, sender: &str, text: &str) {
        self.message.line.set_text(sender, text);
        self.message.show();
        self.message_tics = MESSAGE_TICS;
    }

    /// Takes a chat character of another player; true if it completes a message to this player.
    fn receive(&mut self, sender: usize, character: u8, console: usize) -> bool {
        if character <= BROADCAST {
            self.recipients[sender] = character;
            return false;
        }
        if character != KEY_ENTER {
            type_character(&mut self.incoming[sender], character);
            return false;
        }
        let text = core::mem::take(&mut self.incoming[sender]);
        let recipient = self.recipients[sender];
        if text.is_empty() || recipient != BROADCAST && usize::from(recipient) != console + 1 {
            return false;
        }
        self.show_message(PLAYER_NAMES[sender], &text);
        self.locked = true;
        true
    }

    /// The next chat character to be sent, 0 if there is none.
    pub fn next_chat_character(&mut self) -> u8 {
        self.outgoing.pop_front().unwrap_or(0)
    }

    fn send(&mut self, character: u8, player: &mut Player) {
        if self.outgoing.len() == CHAT_QUEUE_LENGTH {
            player.message = Some("[Message unsent]".into());
        } else {
            self.outgoing.push_back(character);
        }
    }

    /// Reacts to an event; false if the HUD has no use for it.
    pub fn respond(&mut self, event: &Event, roster: &mut RosterState, rules: &GameRules) -> bool {
        let (key, typed) = match *event {
            Event::KeyDown { key: KEY_ALT, .. } => {
                self.alt_down = true;
                return false;
            }
            Event::KeyUp { key: KEY_ALT } => {
                self.alt_down = false;
                return false;
            }
            Event::KeyDown { key, typed } if key != KEY_SHIFT => (key, typed),
            _ => return false,
        };
        if !self.is_chatting() {
            if key == KEY_MESSAGE_REFRESH {
                self.message.show();
                self.message_tics = MESSAGE_TICS;
                return true;
            }
            return rules.netgame && self.start_chat(typed, roster, rules.console_player);
        }
        let player = &mut roster.players[rules.console_player];
        if self.alt_down {
            return self.send_sentence(key, player);
        }
        self.type_chat(typed, player)
    }

    /// Opens the chat if `typed` is one of the keys for it.
    fn start_chat(&mut self, typed: u8, roster: &mut RosterState, console: usize) -> bool {
        let in_game = roster.in_game;
        let recipient = if typed == KEY_MULTI_MSG {
            BROADCAST
        } else {
            let Some(i) = CHAT_KEYS.iter().position(|&key| key == typed) else {
                return false;
            };
            // With two players there is nobody to choose from.
            if in_game.iter().filter(|&&playing| playing).count() <= 2 {
                return false;
            }
            if i == console {
                self.monologues += 1;
                let answer = match self.monologues {
                    0..3 => "You mumble to yourself",
                    3..6 => "Who's there?",
                    6..9 => "You scare yourself",
                    9..32 => "You start to rave",
                    _ => "You've lost it...",
                };
                roster.players[console].message = Some(answer.into());
                return false;
            }
            if !in_game[i] {
                return false;
            }
            i as u8 + 1
        };
        self.chat.line.clear();
        self.chat.show();
        self.send(recipient, &mut roster.players[console]);
        true
    }

    /// Sends one of the prepared sentences and ends the chat.
    fn send_sentence(&mut self, key: u8, player: &mut Player) -> bool {
        let Some(&sentence) = key
            .checked_sub(b'0')
            .and_then(|digit| SENTENCES.get(usize::from(digit)))
        else {
            return false;
        };
        // The first enter ends what has been typed so far.
        self.send(KEY_ENTER, player);
        for character in sentence.bytes() {
            self.send(character, player);
        }
        self.send(KEY_ENTER, player);
        self.chat.hide();
        player.message = Some(sentence.into());
        true
    }

    /// A character typed into the chat.
    fn type_chat(&mut self, typed: u8, player: &mut Player) -> bool {
        match typed {
            KEY_ENTER => {
                self.send(typed, player);
                self.chat.hide();
                let text = self.chat.line.text();
                if !text.is_empty() {
                    player.message = Some(text.to_string().into());
                }
                true
            }
            KEY_ESCAPE => {
                self.chat.hide();
                false
            }
            _ => {
                let used = self.chat.line.edit(|text| type_character(text, typed));
                if used {
                    self.send(typed, player);
                }
                used
            }
        }
    }
}

/// Adds `character` to `text`, or takes the last one away if it is a backspace; false if it is neither
/// a backspace nor a character of the font.
fn type_character(text: &mut String, character: u8) -> bool {
    let character = character.to_ascii_uppercase();
    match character {
        b' '..=b'_' => {
            if text.len() < TextLine::MAX_LENGTH {
                text.push(char::from(character));
            }
        }
        KEY_BACKSPACE => {
            text.pop();
        }
        _ => return false,
    }
    true
}

/// Takes the text of the last frame off the border of the view.
pub fn erase_hud(g: &mut GameState) {
    let view = &g.renderer.window;
    let border = &g.renderer.border;
    let hud = &mut g.ui.hud;
    // Only a small view has a border. The automap covers everything.
    let can_erase = !g.ui.automap.is_active() && view.left != 0;
    let line_height = g.ui.font.line_height(&g.wad) + 1;
    let mut canvas = g.video.canvas(&g.wad);
    let mut erase = |line: &TextLine| {
        if can_erase {
            erase_rows(view, border, &mut canvas, line.top(), line_height);
        }
    };
    hud.message.fade(&mut erase);
    hud.chat.fade(&mut erase);
    hud.title.fade(&mut erase);
}

pub fn start_hud(g: &mut GameState) {
    let line_height = g.ui.font.line_height(&g.wad);
    let title = level_title(&g.rules, &g.edition);
    g.ui.hud.start(title, line_height);
}

fn level_title(rules: &GameRules, edition: &Edition) -> &'static str {
    let map = rules.map - 1;
    if edition.version == GameVersion::Chex {
        return TITLES[map];
    }
    match edition.mission.base() {
        GameMission::Doom => TITLES[(rules.episode - 1) * 9 + map],
        GameMission::Doom2 => COMMERCIAL_TITLES[map],
        GameMission::PackPlut => COMMERCIAL_TITLES[32 + map],
        GameMission::PackTnt => COMMERCIAL_TITLES[64 + map],
        _ => "Unknown level",
    }
}

/// The keys that start a chat with one of the players.
const CHAT_KEYS: [u8; MAX_PLAYERS] = *b"gibr";
pub const PLAYER_NAMES: [&str; MAX_PLAYERS] = ["Green: ", "Indigo: ", "Brown: ", "Red: "];
/// What alt and a digit say.
static SENTENCES: [&str; 10] = [
    "No",
    "I'm ready to kick butt!",
    "I'm OK.",
    "I'm not looking too good!",
    "Help!",
    "You suck!",
    "Next time, scumbag...",
    "Come here!",
    "I'll take care of it.",
    "Yes",
];
static TITLES: [&str; 45] = [
    "E1M1: Hangar",
    "E1M2: Nuclear Plant",
    "E1M3: Toxin Refinery",
    "E1M4: Command Control",
    "E1M5: Phobos Lab",
    "E1M6: Central Processing",
    "E1M7: Computer Station",
    "E1M8: Phobos Anomaly",
    "E1M9: Military Base",
    "E2M1: Deimos Anomaly",
    "E2M2: Containment Area",
    "E2M3: Refinery",
    "E2M4: Deimos Lab",
    "E2M5: Command Center",
    "E2M6: Halls of the Damned",
    "E2M7: Spawning Vats",
    "E2M8: Tower of Babel",
    "E2M9: Fortress of Mystery",
    "E3M1: Hell Keep",
    "E3M2: Slough of Despair",
    "E3M3: Pandemonium",
    "E3M4: House of Pain",
    "E3M5: Unholy Cathedral",
    "E3M6: Mt. Erebus",
    "E3M7: Limbo",
    "E3M8: Dis",
    "E3M9: Warrens",
    "E4M1: Hell Beneath",
    "E4M2: Perfect Hatred",
    "E4M3: Sever The Wicked",
    "E4M4: Unruly Evil",
    "E4M5: They Will Repent",
    "E4M6: Against Thee Wickedly",
    "E4M7: And Hell Followed",
    "E4M8: Unto The Cruel",
    "E4M9: Fear",
    "NEWLEVEL",
    "NEWLEVEL",
    "NEWLEVEL",
    "NEWLEVEL",
    "NEWLEVEL",
    "NEWLEVEL",
    "NEWLEVEL",
    "NEWLEVEL",
    "NEWLEVEL",
];
/// Doom II, Plutonia, TNT: 32 levels each. Level 33 of the BFG edition of Doom II gets the first name of
/// Plutonia.
static COMMERCIAL_TITLES: [&str; 96] = [
    "level 1: entryway",
    "level 2: underhalls",
    "level 3: the gantlet",
    "level 4: the focus",
    "level 5: the waste tunnels",
    "level 6: the crusher",
    "level 7: dead simple",
    "level 8: tricks and traps",
    "level 9: the pit",
    "level 10: refueling base",
    "level 11: 'o' of destruction!",
    "level 12: the factory",
    "level 13: downtown",
    "level 14: the inmost dens",
    "level 15: industrial zone",
    "level 16: suburbs",
    "level 17: tenements",
    "level 18: the courtyard",
    "level 19: the citadel",
    "level 20: gotcha!",
    "level 21: nirvana",
    "level 22: the catacombs",
    "level 23: barrels o' fun",
    "level 24: the chasm",
    "level 25: bloodfalls",
    "level 26: the abandoned mines",
    "level 27: monster condo",
    "level 28: the spirit world",
    "level 29: the living end",
    "level 30: icon of sin",
    "level 31: wolfenstein",
    "level 32: grosse",
    "level 1: congo",
    "level 2: well of souls",
    "level 3: aztec",
    "level 4: caged",
    "level 5: ghost town",
    "level 6: baron's lair",
    "level 7: caughtyard",
    "level 8: realm",
    "level 9: abattoire",
    "level 10: onslaught",
    "level 11: hunted",
    "level 12: speed",
    "level 13: the crypt",
    "level 14: genesis",
    "level 15: the twilight",
    "level 16: the omen",
    "level 17: compound",
    "level 18: neurosphere",
    "level 19: nme",
    "level 20: the death domain",
    "level 21: slayer",
    "level 22: impossible mission",
    "level 23: tombstone",
    "level 24: the final frontier",
    "level 25: the temple of darkness",
    "level 26: bunker",
    "level 27: anti-christ",
    "level 28: the sewers",
    "level 29: odyssey of noises",
    "level 30: the gateway of hell",
    "level 31: cyberden",
    "level 32: go 2 it",
    "level 1: system control",
    "level 2: human bbq",
    "level 3: power control",
    "level 4: wormhole",
    "level 5: hanger",
    "level 6: open season",
    "level 7: prison",
    "level 8: metal",
    "level 9: stronghold",
    "level 10: redemption",
    "level 11: storage facility",
    "level 12: crater",
    "level 13: nukage processing",
    "level 14: steel works",
    "level 15: dead zone",
    "level 16: deepest reaches",
    "level 17: processing area",
    "level 18: mill",
    "level 19: shipping/respawning",
    "level 20: central processing",
    "level 21: administration center",
    "level 22: habitat",
    "level 23: lunar mining project",
    "level 24: quarry",
    "level 25: baron's den",
    "level 26: ballistyx",
    "level 27: mount pain",
    "level 28: heck",
    "level 29: river styx",
    "level 30: last call",
    "level 31: pharaoh",
    "level 32: caribbean",
];
