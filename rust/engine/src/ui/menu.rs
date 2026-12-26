//! Main menu, load/save menus, options and message dialogs (C: m_menu.c).
//!
//! The menus are constant tables. [`MenuState`] has what changes; it returns a [`Request`] for what the rest
//! of the game has to do, and [`respond_menu`] does it.
use crate::game::GameState;
use crate::game::exit::quit;
use crate::game::flow::GameAction;
use crate::game::savegame::{read_description, save_game_file};
use crate::host::Host;
use crate::prelude::*;
use crate::sound::channels::play_cues;
use crate::ui::menu_items::{
    Action, DEFAULT_SKILL_ITEM, ItemKind, LINE_HEIGHT, Menu, MenuId, Setting,
};
use crate::ui::quit_messages::{DOOM1_MESSAGES, DOOM2_MESSAGES};
use crate::ui::title::start_title;
use crate::ui::view::chosen_size;
use doom_input::controls::{
    JOY_MENU, KEY_MENU_ABORT, KEY_MENU_ACTIVATE, KEY_MENU_BACK, KEY_MENU_CONFIRM, KEY_MENU_DETAIL,
    KEY_MENU_DOWN, KEY_MENU_END_GAME, KEY_MENU_FORWARD, KEY_MENU_GAMMA, KEY_MENU_HELP,
    KEY_MENU_LARGER_VIEW, KEY_MENU_LEFT, KEY_MENU_LOAD, KEY_MENU_MESSAGES, KEY_MENU_QUICK_LOAD,
    KEY_MENU_QUICK_SAVE, KEY_MENU_QUIT, KEY_MENU_RIGHT, KEY_MENU_SAVE, KEY_MENU_SCREENSHOT,
    KEY_MENU_SMALLER_VIEW, KEY_MENU_UP, KEY_MENU_VOLUME,
};
use doom_pictures::canvas::Canvas;
use doom_pictures::font::Font;
use doom_sim::cues::Cues;
use doom_sim::edition::Edition;
use doom_sim::rules::GameRules;
use doom_wad::Wad;

const TEXT_LINE_HEIGHT: i32 = 12;
const SKULL_OFFSET: (i32, i32) = (-32, -5);
const SAVE_SLOTS: usize = 6;

/// Characters of a savegame description that the menu has room for.
const SAVE_NAME_LENGTH: usize = 24;

/// Lines and questions longer than this are cut off, as by the 80 byte buffers of vanilla.
const MESSAGE_LENGTH: usize = 79;

/// What the player wants from the rest of the game.
enum Request {
    NewGame {
        skill: Skill,
        episode: usize,
    },
    /// Loads the game of this slot.
    Load(usize),
    Save {
        slot: usize,
        description: String,
    },
    EndGame,
    Quit,
    ScreenShot,
    /// The size of the view has changed.
    ResizeView,
    /// The detail of the view has changed.
    ChangeDetail,
    /// Messages were switched on or off.
    AnnounceMessages,
    NextGamma,
}

/// A question that is answered with yes or no.
#[derive(Copy, Clone, PartialEq, Eq)]
enum Question {
    /// Save to this slot?
    QuickSave(usize),
    /// Load from this slot?
    QuickLoad(usize),
    Nightmare,
    EndGame,
    Quit,
}

/// A text in the middle of the screen, until a key is pressed.
struct Message {
    text: String,
    question: Option<Question>,
}

/// The slot F6 saves to and F9 loads from.
#[derive(Copy, Clone, PartialEq, Eq)]
enum QuickSlot {
    /// F6 has not been used yet.
    Unset,
    /// F6 opened the save menu; the slot saved to there becomes the quicksave slot.
    Picking,
    Slot(usize),
}

/// The description of a savegame while it is typed.
struct Typing {
    slot: usize,
    text: String,
}

/// Movement of the mouse along one axis that has not moved the cursor yet.
struct MouseTravel(i32);

impl MouseTravel {
    /// How far the mouse moves for one step of the cursor.
    const STEP: i32 = 30;

    /// Adds `distance`; `back` or `forward` if that makes a step.
    fn step(&mut self, distance: i32, back: u8, forward: u8) -> Option<u8> {
        self.0 += distance;
        let key = if self.0 < -Self::STEP {
            back
        } else if self.0 > Self::STEP {
            forward
        } else {
            return None;
        };
        self.0 = 0;
        Some(key)
    }
}

/// What the menu needs of the rest of the game.
struct Surroundings<'a> {
    rules: &'a GameRules,
    edition: &'a Edition,
    /// The help key takes a screenshot.
    is_devparm: bool,
    /// A game is being played, not a demo.
    is_user_game: bool,
    in_level: bool,
    is_demo: bool,
    gametic: i32,
    /// The keys for the size of the view zoom the automap or are typed into a message.
    size_keys_taken: bool,
    font: &'a Font,
    wad: &'a Wad,
    host: &'a mut dyn Host,
    cues: &'a mut Cues,
}

pub struct MenuState {
    open: bool,
    current: MenuId,
    /// The item with the cursor.
    item: usize,
    /// The item that had the cursor when each menu was left.
    last_items: [usize; MenuId::COUNT],
    message: Option<Message>,

    /// 0 is a view of 3 blocks, 8 fills the screen.
    screen_size: i32,
    low_detail: bool,
    show_messages: bool,
    mouse_sensitivity: i32,
    sfx_volume: i32,
    music_volume: i32,

    /// The episode for the new game.
    episode: usize,
    /// The descriptions of the savegames, as last read from the files.
    saves: [Option<String>; SAVE_SLOTS],
    quick_slot: QuickSlot,
    typing: Option<Typing>,

    mouse_x: MouseTravel,
    mouse_y: MouseTravel,
    /// Mouse and joystick do nothing until these tics.
    mouse_wait: i32,
    joystick_wait: i32,

    /// Which of the two pictures of the skull is shown, and for how many more tics.
    second_skull: bool,
    skull_tics: i32,
    /// The last frame drawn was a help screen.
    help_drawn: bool,
}

impl MenuState {
    pub const fn new() -> Self {
        let mut last_items = [0; MenuId::COUNT];
        last_items[MenuId::Skill as usize] = DEFAULT_SKILL_ITEM;
        Self {
            open: false,
            current: MenuId::Main,
            item: 0,
            last_items,
            message: None,
            screen_size: 7,
            low_detail: false,
            show_messages: true,
            mouse_sensitivity: 5,
            sfx_volume: 8,
            music_volume: 8,
            episode: 1,
            saves: [const { None }; SAVE_SLOTS],
            quick_slot: QuickSlot::Unset,
            typing: None,
            mouse_x: MouseTravel(0),
            mouse_y: MouseTravel(0),
            mouse_wait: 0,
            joystick_wait: 0,
            second_skull: false,
            skull_tics: 10,
            help_drawn: false,
        }
    }

    /// Is a menu or a message shown? It stops a single player game.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Did the last frame show a help screen, which covers the status bar?
    pub fn help_drawn(&self) -> bool {
        self.help_drawn
    }

    /// The width of the view, in blocks of 32 pixels; with 11 it takes the place of the status bar too.
    pub fn view_blocks(&self) -> i32 {
        self.screen_size + 3
    }

    pub fn is_low_detail(&self) -> bool {
        self.low_detail
    }

    pub fn show_messages(&self) -> bool {
        self.show_messages
    }

    /// `distance` of the mouse with the chosen sensitivity.
    pub fn scale_mouse(&self, distance: i32) -> i32 {
        distance * (self.mouse_sensitivity + 5) / 10
    }

    /// Sets both volumes to those of the menu.
    pub fn cue_volumes(&self, cues: &mut Cues) {
        self.cue_volume(Setting::SfxVolume, cues);
        self.cue_volume(Setting::MusicVolume, cues);
    }

    fn cue_volume(&self, setting: Setting, cues: &mut Cues) {
        match setting {
            Setting::SfxVolume => cues.set_sfx_volume(self.sfx_volume * 8),
            Setting::MusicVolume => cues.set_music_volume(self.music_volume * 8),
            Setting::ScreenSize | Setting::MouseSensitivity => {}
        }
    }

    /// Opens the main menu, unless a menu is open.
    pub fn open(&mut self) {
        if !self.open {
            self.open = true;
            self.switch_to(MenuId::Main);
        }
    }

    fn close(&mut self) {
        self.open = false;
    }

    /// Shows `menu` with the cursor where it was last.
    fn switch_to(&mut self, menu: MenuId) {
        self.current = menu;
        self.item = self.last_items[menu as usize];
    }

    /// Remembers where the cursor is in the current menu.
    fn keep_item(&mut self) {
        self.last_items[self.current as usize] = self.item;
    }

    fn show(&mut self, text: &str, question: Option<Question>) {
        self.message = Some(Message {
            text: text.to_string(),
            question,
        });
        self.open = true;
    }

    fn tell(&mut self, text: &str) {
        self.show(text, None);
    }

    fn ask(&mut self, text: &str, question: Question) {
        self.show(text, Some(question));
    }

    /// Moves the skull, once for each tic that is built.
    pub fn tick(&mut self) {
        self.skull_tics -= 1;
        if self.skull_tics <= 0 {
            self.second_skull = !self.second_skull;
            self.skull_tics = 8;
        }
    }

    fn setting(&mut self, setting: Setting) -> &mut i32 {
        match setting {
            Setting::ScreenSize => &mut self.screen_size,
            Setting::MouseSensitivity => &mut self.mouse_sensitivity,
            Setting::SfxVolume => &mut self.sfx_volume,
            Setting::MusicVolume => &mut self.music_volume,
        }
    }
}

/// Saving and loading.
impl MenuState {
    fn read_descriptions(&mut self, around: &mut Surroundings) {
        self.saves = core::array::from_fn(|slot| {
            let file = around.host.read_file(&save_game_file(slot))?;
            let description = read_description(&file)?;
            Some(description.chars().take(SAVE_NAME_LENGTH).collect())
        });
    }

    fn description(&self, slot: usize) -> &str {
        self.saves[slot].as_deref().unwrap_or("empty slot")
    }

    fn open_load_menu(&mut self, around: &mut Surroundings) {
        if around.rules.netgame {
            self.tell("you can't do load while in a net game!\n\npress a key.");
            return;
        }
        self.switch_to(MenuId::Load);
        self.read_descriptions(around);
    }

    fn open_save_menu(&mut self, around: &mut Surroundings) {
        if !around.is_user_game {
            self.tell("you can't save if you aren't playing!\n\npress a key.");
        } else if around.in_level {
            self.switch_to(MenuId::Save);
            self.read_descriptions(around);
        }
    }

    fn quick_save(&mut self, around: &mut Surroundings) {
        if !around.is_user_game {
            around.cues.start(Sfx::Oof);
            return;
        }
        if !around.in_level {
            return;
        }
        let QuickSlot::Slot(slot) = self.quick_slot else {
            self.open();
            self.read_descriptions(around);
            self.switch_to(MenuId::Save);
            self.quick_slot = QuickSlot::Picking;
            return;
        };
        let mut text = format!(
            "quicksave over your game named\n\n'{}'?\n\npress y or n.",
            self.description(slot)
        );
        text.truncate(text.floor_char_boundary(MESSAGE_LENGTH));
        self.ask(&text, Question::QuickSave(slot));
    }

    fn quick_load(&mut self, around: &Surroundings) {
        if around.rules.netgame {
            self.tell("you can't quickload during a netgame!\n\npress a key.");
            return;
        }
        let QuickSlot::Slot(slot) = self.quick_slot else {
            self.tell("you haven't picked a quicksave slot yet!\n\npress a key.");
            return;
        };
        let mut text = format!(
            "do you want to quickload the game named\n\n'{}'?\n\npress y or n.",
            self.description(slot)
        );
        text.truncate(text.floor_char_boundary(MESSAGE_LENGTH));
        self.ask(&text, Question::QuickLoad(slot));
    }

    fn save(&mut self, slot: usize) -> Request {
        self.close();
        if self.quick_slot == QuickSlot::Picking {
            self.quick_slot = QuickSlot::Slot(slot);
        }
        Request::Save {
            slot,
            description: self.description(slot).to_string(),
        }
    }

    fn load(&mut self, slot: usize) -> Request {
        self.close();
        Request::Load(slot)
    }

    /// A key pressed while the description of a savegame is typed.
    fn type_description(
        &mut self,
        mut typing: Typing,
        key: u8,
        font: &Font,
        wad: &Wad,
    ) -> Option<Request> {
        let Typing { slot, text } = &mut typing;
        match key {
            KEY_ESCAPE => return None,
            KEY_ENTER => {
                let slot = *slot;
                let done = !text.is_empty();
                self.saves[slot] = Some(typing.text);
                return done.then(|| self.save(slot));
            }
            KEY_BACKSPACE => {
                text.pop();
            }
            _ => {
                let character = key.to_ascii_uppercase();
                // space or a character of the font
                if (b' '..=b'_').contains(&character)
                    && text.len() < SAVE_NAME_LENGTH - 1
                    && font.text_width(wad, text) < (SAVE_NAME_LENGTH as i32 - 2) * 8
                {
                    text.push(char::from(character));
                }
            }
        }
        self.typing = Some(typing);
        None
    }
}

/// What the items and the answers do.
impl MenuState {
    fn press(&mut self, action: Action, around: &mut Surroundings) -> Option<Request> {
        match action {
            Action::NewGame => {
                if around.rules.netgame && !around.is_demo {
                    self.tell(
                        "you can't start a new game\nwhile in a network game.\n\npress a key.",
                    );
                } else if around.edition.mode == GameMode::Commercial
                    || around.edition.version == GameVersion::Chex
                {
                    self.switch_to(MenuId::Skill);
                } else {
                    self.switch_to(MenuId::Episode);
                }
            }
            Action::Episode(episode) => self.choose_episode(episode, around),
            Action::Skill(Skill::Nightmare) => self.ask(
                "are you sure? this skill level\nisn't even remotely fair.\n\npress y or n.",
                Question::Nightmare,
            ),
            Action::Skill(skill) => return Some(self.start_game(skill)),
            Action::Options => self.switch_to(MenuId::Options),
            Action::LoadGame => self.open_load_menu(around),
            Action::LoadSlot(slot) => return Some(self.load(slot)),
            Action::SaveGame => self.open_save_menu(around),
            Action::SaveSlot(slot) => {
                self.typing = Some(Typing {
                    slot,
                    text: self.saves[slot].clone().unwrap_or_default(),
                });
            }
            Action::ReadThis => self.switch_to(MenuId::Help1),
            Action::NextHelp => {
                let two_pages = around.edition.version <= GameVersion::Doom1_9
                    && around.edition.mode != GameMode::Commercial;
                self.switch_to(if two_pages {
                    MenuId::Help2
                } else {
                    MenuId::Main
                });
            }
            Action::LeaveHelp => self.switch_to(MenuId::Main),
            Action::EndGame => self.ask_end_game(around),
            Action::Quit => self.ask_quit(around),
            Action::ToggleMessages => return Some(self.toggle_messages()),
            Action::ToggleDetail => return Some(self.toggle_detail()),
            Action::SoundVolume => self.switch_to(MenuId::Sound),
        }
        None
    }

    fn choose_episode(&mut self, mut episode: usize, around: &mut Surroundings) {
        let mode = around.edition.mode;
        if mode == GameMode::Shareware && episode != 1 {
            self.tell(
                "this is the shareware version of doom.\n\nyou need to order the entire trilogy.\n\npress a key.",
            );
            self.switch_to(MenuId::Help1);
            return;
        }
        if mode == GameMode::Registered && episode > 3 {
            around
                .host
                .eprint("M_Episode: 4th episode requires UltimateDOOM\n");
            episode = 1;
        }
        self.episode = episode;
        self.switch_to(MenuId::Skill);
    }

    fn start_game(&mut self, skill: Skill) -> Request {
        self.close();
        Request::NewGame {
            skill,
            episode: self.episode,
        }
    }

    fn ask_end_game(&mut self, around: &mut Surroundings) {
        if !around.is_user_game {
            around.cues.start(Sfx::Oof);
        } else if around.rules.netgame {
            self.tell("you can't end a netgame!\n\npress a key.");
        } else {
            self.ask(
                "are you sure you want to end the game?\n\npress y or n.",
                Question::EndGame,
            );
        }
    }

    fn ask_quit(&mut self, around: &Surroundings) {
        let goodbyes = if around.edition.mission.base() == GameMission::Doom {
            &DOOM1_MESSAGES
        } else {
            &DOOM2_MESSAGES
        };
        let goodbye = goodbyes[around.gametic as usize % goodbyes.len()];
        self.ask(
            &format!("{goodbye}\n\n(press y to quit to dos.)"),
            Question::Quit,
        );
    }

    fn toggle_messages(&mut self) -> Request {
        self.show_messages = !self.show_messages;
        Request::AnnounceMessages
    }

    fn toggle_detail(&mut self) -> Request {
        self.low_detail = !self.low_detail;
        Request::ChangeDetail
    }

    /// Moves a slider by one step.
    fn slide(&mut self, setting: Setting, up: bool, cues: &mut Cues) -> Option<Request> {
        let value = self.setting(setting);
        *value = if up {
            (*value + 1).min(setting.max())
        } else {
            (*value - 1).max(0)
        };
        self.cue_volume(setting, cues);
        (setting == Setting::ScreenSize).then_some(Request::ResizeView)
    }

    /// The answer to a question is yes.
    fn confirm(&mut self, question: Question, around: &mut Surroundings) -> Request {
        match question {
            Question::QuickSave(slot) => {
                around.cues.start(Sfx::Swtchx);
                self.save(slot)
            }
            Question::QuickLoad(slot) => {
                around.cues.start(Sfx::Swtchx);
                self.load(slot)
            }
            Question::Nightmare => self.start_game(Skill::Nightmare),
            Question::EndGame => {
                self.keep_item();
                Request::EndGame
            }
            Question::Quit => {
                if !around.rules.netgame {
                    let sounds = if around.edition.mode == GameMode::Commercial {
                        &QUIT_SOUNDS_COMMERCIAL
                    } else {
                        &QUIT_SOUNDS
                    };
                    let sound = sounds[(around.gametic >> 2) as usize % sounds.len()];
                    around.cues.start(sound);
                }
                Request::Quit
            }
        }
    }
}

/// What became of a key.
enum Reaction {
    /// The menu has no use for it.
    Ignored,
    Used(Option<Request>),
}

impl Reaction {
    const DONE: Reaction = Reaction::Used(None);
}

/// Keys.
impl MenuState {
    /// The menu key that a joystick event stands for.
    fn joystick_key(&mut self, buttons: u32, x: i32, y: i32, now: i32) -> Option<u8> {
        if self.joystick_wait >= now {
            return None;
        }
        let (key, wait) = if JOY_MENU.is_some_and(|button| buttons & 1 << button != 0) {
            (KEY_MENU_ACTIVATE, 5)
        } else if buttons & 2 != 0 {
            (KEY_MENU_BACK, 5)
        } else if buttons & 1 != 0 {
            (KEY_MENU_FORWARD, 5)
        } else if x > 0 {
            (KEY_MENU_RIGHT, 2)
        } else if x < 0 {
            (KEY_MENU_LEFT, 2)
        } else if y > 0 {
            (KEY_MENU_DOWN, 5)
        } else if y < 0 {
            (KEY_MENU_UP, 5)
        } else {
            return None;
        };
        self.joystick_wait = now + wait;
        Some(key)
    }

    /// The menu key that a movement or a button of the mouse stands for.
    fn mouse_key(&mut self, buttons: u32, dx: i32, dy: i32, now: i32) -> Option<u8> {
        if self.mouse_wait >= now {
            return None;
        }
        let vertical = self.mouse_y.step(dy, KEY_MENU_DOWN, KEY_MENU_UP);
        let horizontal = self.mouse_x.step(dx, KEY_MENU_LEFT, KEY_MENU_RIGHT);
        let (key, wait) = if buttons & 2 != 0 {
            (KEY_MENU_BACK, 15)
        } else if buttons & 1 != 0 {
            (KEY_MENU_FORWARD, 15)
        } else {
            (horizontal.or(vertical)?, 5)
        };
        self.mouse_wait = now + wait;
        Some(key)
    }

    /// The window was closed: asks whether to quit, and the second time quits.
    fn close_window(&mut self, around: &mut Surroundings) -> Option<Request> {
        let asked = self.message.as_ref().and_then(|message| message.question);
        if self.open && asked == Some(Question::Quit) {
            return Some(self.confirm(Question::Quit, around));
        }
        around.cues.start(Sfx::Swtchn);
        self.ask_quit(around);
        None
    }

    /// A key pressed; `typed` is the character of the key, or 0 for mouse and joystick.
    fn key(&mut self, key: u8, typed: u8, around: &mut Surroundings) -> Reaction {
        if let Some(typing) = self.typing.take() {
            return Reaction::Used(self.type_description(typing, key, around.font, around.wad));
        }
        if let Some(message) = &self.message {
            let question = message.question;
            return self.answer(question, key, around);
        }
        if around.is_devparm && key == KEY_MENU_HELP || KEY_MENU_SCREENSHOT == Some(key) {
            return Reaction::Used(Some(Request::ScreenShot));
        }
        if self.open {
            self.navigate(key, typed, around)
        } else {
            self.shortcut(key, around)
        }
    }

    /// A key pressed while a message is shown.
    fn answer(
        &mut self,
        question: Option<Question>,
        key: u8,
        around: &mut Surroundings,
    ) -> Reaction {
        let answers = matches!(key, b' ' | KEY_ESCAPE | KEY_MENU_CONFIRM | KEY_MENU_ABORT);
        if question.is_some() && !answers {
            return Reaction::Ignored;
        }
        self.message = None;
        let request = match question {
            Some(question) if key == KEY_MENU_CONFIRM => Some(self.confirm(question, around)),
            _ => None,
        };
        self.close();
        around.cues.start(Sfx::Swtchx);
        Reaction::Used(request)
    }

    /// Opens the menu at `menu`, with its first item chosen.
    fn open_at(&mut self, menu: MenuId) {
        self.open();
        self.current = menu;
        self.item = 0;
    }

    /// Makes the view larger or smaller, unless something else uses the keys for it.
    fn resize_view(&mut self, larger: bool, around: &mut Surroundings) -> Reaction {
        if around.size_keys_taken {
            return Reaction::Ignored;
        }
        let request = self.slide(Setting::ScreenSize, larger, around.cues);
        around.cues.start(Sfx::Stnmov);
        Reaction::Used(request)
    }

    /// The function keys and the like, while no menu is open.
    fn shortcut(&mut self, key: u8, around: &mut Surroundings) -> Reaction {
        let mut request = None;
        match key {
            KEY_MENU_SMALLER_VIEW | KEY_MENU_LARGER_VIEW => {
                return self.resize_view(key == KEY_MENU_LARGER_VIEW, around);
            }
            KEY_MENU_HELP => {
                self.open_at(if around.edition.mode == GameMode::Retail {
                    MenuId::Help2
                } else {
                    MenuId::Help1
                });
                around.cues.start(Sfx::Swtchn);
            }
            KEY_MENU_SAVE => {
                self.open();
                around.cues.start(Sfx::Swtchn);
                self.open_save_menu(around);
            }
            KEY_MENU_LOAD => {
                self.open();
                around.cues.start(Sfx::Swtchn);
                self.open_load_menu(around);
            }
            KEY_MENU_VOLUME => {
                self.open_at(MenuId::Sound);
                around.cues.start(Sfx::Swtchn);
            }
            KEY_MENU_DETAIL => {
                request = Some(self.toggle_detail());
                around.cues.start(Sfx::Swtchn);
            }
            KEY_MENU_QUICK_SAVE => {
                around.cues.start(Sfx::Swtchn);
                self.quick_save(around);
            }
            KEY_MENU_END_GAME => {
                around.cues.start(Sfx::Swtchn);
                self.ask_end_game(around);
            }
            KEY_MENU_MESSAGES => {
                request = Some(self.toggle_messages());
                around.cues.start(Sfx::Swtchn);
            }
            KEY_MENU_QUICK_LOAD => {
                around.cues.start(Sfx::Swtchn);
                self.quick_load(around);
            }
            KEY_MENU_QUIT => {
                around.cues.start(Sfx::Swtchn);
                self.ask_quit(around);
            }
            KEY_MENU_GAMMA => request = Some(Request::NextGamma),
            KEY_MENU_ACTIVATE => {
                self.open();
                around.cues.start(Sfx::Swtchn);
            }
            _ => return Reaction::Ignored,
        }
        Reaction::Used(request)
    }

    /// A key pressed while a menu is open.
    fn navigate(&mut self, key: u8, typed: u8, around: &mut Surroundings) -> Reaction {
        let menu = self.current.menu(around.edition);
        match key {
            KEY_MENU_DOWN => self.move_cursor(menu, 1, around.cues),
            KEY_MENU_UP => self.move_cursor(menu, menu.items.len() - 1, around.cues),
            KEY_MENU_LEFT | KEY_MENU_RIGHT => {
                if let ItemKind::Slider(setting) = menu.items[self.item].kind {
                    around.cues.start(Sfx::Stnmov);
                    return Reaction::Used(self.slide(setting, key == KEY_MENU_RIGHT, around.cues));
                }
            }
            KEY_MENU_FORWARD => return Reaction::Used(self.select(menu, around)),
            KEY_MENU_ACTIVATE => {
                self.keep_item();
                self.close();
                around.cues.start(Sfx::Swtchx);
            }
            KEY_MENU_BACK => {
                self.keep_item();
                if let Some(previous) = menu.previous {
                    self.switch_to(previous);
                    around.cues.start(Sfx::Swtchn);
                }
            }
            _ if typed != 0 || is_lock_key(key) => {
                if !self.jump_to_hotkey(menu, typed, around.cues) {
                    return Reaction::Ignored;
                }
            }
            _ => return Reaction::Ignored,
        }
        Reaction::DONE
    }

    /// Moves the cursor by `step` items, wrapping around, until it is not on a spacer.
    fn move_cursor(&mut self, menu: &Menu, step: usize, cues: &mut Cues) {
        loop {
            self.item = (self.item + step) % menu.items.len();
            cues.start(Sfx::Pstop);
            if menu.items[self.item].kind != ItemKind::Spacer {
                break;
            }
        }
    }

    /// Moves the cursor to the next item with the letter `typed`, wrapping around.
    fn jump_to_hotkey(&mut self, menu: &Menu, typed: u8, cues: &mut Cues) -> bool {
        let found = (self.item + 1..menu.items.len())
            .chain(0..=self.item)
            .find(|&item| menu.items[item].hotkey == typed);
        if let Some(item) = found {
            self.item = item;
            cues.start(Sfx::Pstop);
        }
        found.is_some()
    }

    fn select(&mut self, menu: &Menu, around: &mut Surroundings) -> Option<Request> {
        match menu.items[self.item].kind {
            ItemKind::Spacer => None,
            ItemKind::Button(Action::LoadSlot(slot)) if self.saves[slot].is_none() => None,
            ItemKind::Slider(setting) => {
                self.keep_item();
                let request = self.slide(setting, true, around.cues);
                around.cues.start(Sfx::Stnmov);
                request
            }
            ItemKind::Button(action) => {
                self.keep_item();
                let request = self.press(action, around);
                around.cues.start(Sfx::Pistol);
                request
            }
        }
    }
}

/// Is it a key that can be on without being typed?
fn is_lock_key(key: u8) -> bool {
    matches!(
        key,
        KEY_PAUSE | KEY_CAPS_LOCK | KEY_SCROLL_LOCK | KEY_NUM_LOCK
    )
}

/// Drawing.
impl MenuState {
    pub fn draw(&mut self, canvas: &mut Canvas, font: &Font, edition: &Edition) {
        self.help_drawn = false;
        if let Some(message) = &self.message {
            message.draw(canvas, font);
        } else if self.open {
            self.help_drawn = matches!(self.current, MenuId::Help1 | MenuId::Help2);
            self.draw_menu(self.current.menu(edition), canvas, font);
        }
    }

    fn draw_menu(&mut self, menu: &Menu, canvas: &mut Canvas, font: &Font) {
        for &(x, y, picture) in menu.titles {
            canvas.draw_named(x, y, picture);
        }
        let x = menu.x;
        for (y, item) in (menu.y..).step_by(LINE_HEIGHT as usize).zip(menu.items) {
            match item.kind {
                ItemKind::Slider(setting) => {
                    let value = *self.setting(setting);
                    draw_slider(canvas, x, y + LINE_HEIGHT, setting.max(), value);
                }
                ItemKind::Button(Action::ToggleDetail) => {
                    let picture = if self.low_detail {
                        "M_GDLOW"
                    } else {
                        "M_GDHIGH"
                    };
                    canvas.draw_named(x + 175, y, picture);
                }
                ItemKind::Button(Action::ToggleMessages) => {
                    let picture = if self.show_messages {
                        "M_MSGON"
                    } else {
                        "M_MSGOFF"
                    };
                    canvas.draw_named(x + 120, y, picture);
                }
                ItemKind::Button(Action::LoadSlot(slot) | Action::SaveSlot(slot)) => {
                    self.draw_slot(canvas, font, x, y, slot);
                }
                ItemKind::Button(_) | ItemKind::Spacer => {}
            }
            if let Some(picture) = item.picture {
                canvas.draw_named(x, y, picture);
            }
        }
        let skull = if self.second_skull {
            "M_SKULL2"
        } else {
            "M_SKULL1"
        };
        let y = menu.y + self.item as i32 * LINE_HEIGHT;
        canvas.draw_named(x + SKULL_OFFSET.0, y + SKULL_OFFSET.1, skull);
    }

    /// Draws the description of a savegame in its frame.
    fn draw_slot(&self, canvas: &mut Canvas, font: &Font, x: i32, y: i32, slot: usize) {
        canvas.draw_named(x - 8, y + 7, "M_LSLEFT");
        for i in 0..24 {
            canvas.draw_named(x + 8 * i, y + 7, "M_LSCNTR");
        }
        canvas.draw_named(x + 8 * 24, y + 7, "M_LSRGHT");
        let (text, cursor) = match &self.typing {
            Some(typing) if typing.slot == slot => (typing.text.as_str(), "_"),
            _ => (self.description(slot), ""),
        };
        font.draw(
            canvas,
            (x, y),
            TEXT_LINE_HEIGHT,
            text.bytes().chain(cursor.bytes()),
        );
    }
}

impl Message {
    fn draw(&self, canvas: &mut Canvas, font: &Font) {
        let mut y = SCREEN_HEIGHT / 2 - font.text_height(canvas.wad, &self.text) / 2;
        for line in self.text.split_terminator('\n') {
            let line = &line[..line.floor_char_boundary(MESSAGE_LENGTH)];
            let x = SCREEN_WIDTH / 2 - font.text_width(canvas.wad, line) / 2;
            font.draw(canvas, (x, y), TEXT_LINE_HEIGHT, line.bytes());
            y += font.line_height(canvas.wad);
        }
    }
}

/// Draws a slider that goes from 0 to `max`.
fn draw_slider(canvas: &mut Canvas, x: i32, y: i32, max: i32, value: i32) {
    const STEP: i32 = 8;
    canvas.draw_named(x, y, "M_THERML");
    for i in 1..=max + 1 {
        canvas.draw_named(x + STEP * i, y, "M_THERMM");
    }
    canvas.draw_named(x + STEP * (max + 2), y, "M_THERMR");
    canvas.draw_named(x + STEP * (value + 1), y, "M_THERMO");
}

/// Lets the menu react to an event; false if it has no use for it.
pub fn respond_menu(g: &mut GameState, event: &Event) -> bool {
    if g.config.test_controls {
        let quits = matches!(
            *event,
            Event::Quit
                | Event::KeyDown {
                    key: KEY_MENU_ACTIVATE | KEY_MENU_QUIT,
                    ..
                }
        );
        if quits {
            quit(g);
        }
        return quits;
    }
    let now = g.time();
    let menu = &mut g.ui.menu;
    let mut around = Surroundings {
        rules: &g.rules,
        edition: &g.edition,
        is_devparm: g.config.is_devparm,
        is_user_game: g.flow.is_user_game,
        in_level: g.flow.state == Showing::Level,
        is_demo: g.demo.is_playing(),
        gametic: g.world.gametic,
        size_keys_taken: g.ui.automap.is_active() || g.ui.hud.is_chatting(),
        font: &g.ui.font,
        wad: &g.wad,
        host: &mut *g.host,
        cues: &mut g.cues,
    };
    let (key, typed) = match *event {
        Event::Quit => {
            if let Some(request) = menu.close_window(&mut around) {
                carry_out(g, request);
            }
            return true;
        }
        Event::KeyDown { key, typed } => (Some(key), typed),
        Event::Joystick { buttons, x, y, .. } => (menu.joystick_key(buttons, x, y, now), 0),
        Event::Mouse { buttons, dx, dy } => (menu.mouse_key(buttons, dx, dy, now), 0),
        Event::KeyUp { .. } => (None, 0),
    };
    let Some(key) = key else {
        return false;
    };
    match menu.key(key, typed, &mut around) {
        Reaction::Ignored => false,
        Reaction::Used(request) => {
            if let Some(request) = request {
                carry_out(g, request);
            }
            true
        }
    }
}

/// Does what the player asked for in the menu.
fn carry_out(g: &mut GameState, request: Request) {
    let menu = &g.ui.menu;
    let player = &mut g.world.roster.players[g.rules.console_player];
    match request {
        Request::NewGame { skill, episode } => {
            g.flow.new_game(skill, episode, 1);
        }
        Request::Load(slot) => {
            let file = save_game_file(slot);
            g.flow.action = Some(GameAction::LoadGame(file));
        }
        Request::Save { slot, description } => g.flow.save_game(slot, &description),
        Request::EndGame => start_title(g),
        Request::Quit => {
            // The quit sound has to get to the host, and be heard before the program ends: vanilla
            // waits for 105 frames of a 70 Hz screen. A host with a virtual clock does not wait.
            if !g.rules.netgame {
                play_cues(g);
                g.host.sleep_ms(105 * 1000 / 70);
            }
            quit(g)
        }
        Request::ScreenShot => g.flow.action = Some(GameAction::Screenshot),
        Request::ResizeView => g.renderer.new_size = Some(chosen_size(menu)),
        Request::ChangeDetail => {
            g.renderer.new_size = Some(chosen_size(menu));
            let detail = if menu.low_detail {
                "Low detail"
            } else {
                "High detail"
            };
            player.message = Some(detail.into());
        }
        Request::AnnounceMessages => {
            let state = if menu.show_messages {
                "Messages ON"
            } else {
                "Messages OFF"
            };
            player.message = Some(state.into());
            g.ui.hud.force_message();
        }
        Request::NextGamma => {
            let gamma = (g.video.gamma + 1) % GAMMA_MESSAGES.len();
            g.video.gamma = gamma;
            player.message = Some(GAMMA_MESSAGES[gamma].into());
            g.video.set_palette(g.wad.data_of("PLAYPAL"));
        }
    }
}

/// Draws the menu or the message over the frame.
pub fn draw_menu(g: &mut GameState) {
    let mut canvas = g.video.canvas(&g.wad);
    g.ui.menu.draw(&mut canvas, &g.ui.font, &g.edition);
}

const GAMMA_MESSAGES: [&str; 5] = [
    "Gamma correction OFF",
    "Gamma correction level 1",
    "Gamma correction level 2",
    "Gamma correction level 3",
    "Gamma correction level 4",
];

const QUIT_SOUNDS: [Sfx; 8] = [
    Sfx::Pldeth,
    Sfx::Dmpain,
    Sfx::Popain,
    Sfx::Slop,
    Sfx::Telept,
    Sfx::Posit1,
    Sfx::Posit3,
    Sfx::Sgtatk,
];

const QUIT_SOUNDS_COMMERCIAL: [Sfx; 8] = [
    Sfx::Vilact,
    Sfx::Getpow,
    Sfx::Boscub,
    Sfx::Slop,
    Sfx::Skeswg,
    Sfx::Kntdth,
    Sfx::Bspact,
    Sfx::Sgtatk,
];

const KEY_CAPS_LOCK: u8 = 0x80 + 0x3a;
const KEY_NUM_LOCK: u8 = 0x80 + 0x45;
const KEY_SCROLL_LOCK: u8 = 0x80 + 0x46;
